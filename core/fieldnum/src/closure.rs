//! 写像の繰り返しで増える写しの閉包（文書 25 の FV6）: 同じ写しの見分けと、語の長さの順の数え上げ。
//!
//! - 語は、もとの図形（長さ 0）から始めて、写像か逆を 1 つずつ**外側に**掛けて増やす（幅優先）。前に出た写しと同じなら数えない
//! - 同じ写しか: 1 次の写像（[`Affine`]）と 1 次分数（[`Moebius`]）は係数で、ほか（[`Gen::Other`]）は決めた検査点の写り先で比べる
//! - 時計は読まない。使う側が [`Closure::step`] を 1 つずつ呼び、好きな所で止めて、続きから進める
//! - 図形の下ごしらえ: 三角形の集まりの縁 [`outline`]、折れ線を減らす [`thin`]、縁の中を塗る三角形 [`fill`]

use std::collections::{BTreeMap, HashMap};

pub type V2 = [f64; 2];
pub type V3 = [f64; 3];

/// 同じ写しとみなす、係数・写り先の相対の差（計算の丸めはこれよりずっと小さい）
const SAME: f64 = 1e-9;

// ---------------------------------------------------------------------------
// 写像
// ---------------------------------------------------------------------------

/// 1 次の写像 $p \mapsto Mp + b$（平面の写像は z をそのまま残す）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Affine {
    pub m: [V3; 3],
    pub b: V3,
}

impl Affine {
    pub const ID: Affine = Affine { m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], b: [0.0; 3] };

    pub fn at(&self, p: V3) -> V3 {
        [0, 1, 2].map(|i| self.m[i][0] * p[0] + self.m[i][1] * p[1] + self.m[i][2] * p[2] + self.b[i])
    }

    /// 合成 $p \mapsto$ self(g(p))
    pub fn after(&self, g: &Affine) -> Affine {
        let m = [0, 1, 2].map(|i| [0, 1, 2].map(|j| (0..3).map(|k| self.m[i][k] * g.m[k][j]).sum()));
        Affine { m, b: self.at(g.b) }
    }

    pub fn det(&self) -> f64 {
        let m = &self.m;
        m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1]) - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0]) + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
    }

    /// 逆（潰れる写像なら `None`）
    pub fn inverse(&self) -> Option<Affine> {
        let (m, d) = (&self.m, self.det());
        // 行ごとの長さの積に比べて行列式が丸めの大きさなら、潰れている
        let size: f64 = m.iter().map(|r| r.iter().map(|v| v * v).sum::<f64>().sqrt()).product();
        if !d.is_finite() || d.abs() <= 1e-13 * size {
            return None;
        }
        let c = |i: usize, j: usize| {
            let (a, b) = ((i + 1) % 3, (i + 2) % 3);
            let (p, q) = ((j + 1) % 3, (j + 2) % 3);
            (m[a][p] * m[b][q] - m[a][q] * m[b][p]) / d
        };
        let inv = Affine { m: [0, 1, 2].map(|i| [0, 1, 2].map(|j| c(j, i))), b: [0.0; 3] };
        let b = inv.at(self.b).map(|v| 0.0 - v);
        Some(Affine { b, ..inv })
    }
}

fn mul(a: V2, b: V2) -> V2 {
    [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
}

fn add(a: V2, b: V2) -> V2 {
    [a[0] + b[0], a[1] + b[1]]
}

fn quot(a: V2, b: V2) -> V2 {
    let d = b[0] * b[0] + b[1] * b[1];
    [(a[0] * b[0] + a[1] * b[1]) / d, (a[1] * b[0] - a[0] * b[1]) / d]
}

/// 複素数の平方根（主値）
fn root(z: V2) -> V2 {
    let r = z[0].hypot(z[1]);
    let re = ((r + z[0]) / 2.0).max(0.0).sqrt();
    let im = ((r - z[0]) / 2.0).max(0.0).sqrt();
    [re, if z[1] < 0.0 { -im } else { im }]
}

/// 1 次分数 $z \mapsto \frac{az+b}{cz+d}$（`bar` なら z の代わりに $\bar z$）。係数は $ad - bc = 1$ にそろえる（残る違いは全体の符号だけ）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moebius {
    pub m: [V2; 4],
    pub bar: bool,
}

impl Moebius {
    pub const ID: Moebius = Moebius { m: [[1.0, 0.0], [0.0; 2], [0.0; 2], [1.0, 0.0]], bar: false };

    /// 係数 a, b, c, d から（定数になるなら `None`）
    pub fn new(m: [V2; 4], bar: bool) -> Option<Moebius> {
        let [a, b, c, d] = m;
        let (ad, bc) = (mul(a, d), mul(b, c));
        let det = [ad[0] - bc[0], ad[1] - bc[1]];
        let size = ad[0].hypot(ad[1]) + bc[0].hypot(bc[1]);
        if !size.is_finite() || det[0].hypot(det[1]) <= 1e-13 * size {
            return None;
        }
        // 整数の行列（行列式 1）は、整数のまま
        let m = if det == [1.0, 0.0] { m } else { m.map(|v| quot(v, root(det))) };
        Some(Moebius { m, bar })
    }

    pub fn at(&self, z: V2) -> V2 {
        let z = if self.bar { [z[0], -z[1]] } else { z };
        let [a, b, c, d] = self.m;
        quot(add(mul(a, z), b), add(mul(c, z), d))
    }

    /// 合成 $z \mapsto$ self(g(z))
    pub fn after(&self, g: &Moebius) -> Moebius {
        let n = if self.bar { g.m.map(|v| [v[0], -v[1]]) } else { g.m };
        let [a, b, c, d] = self.m;
        let m = [add(mul(a, n[0]), mul(b, n[2])), add(mul(a, n[1]), mul(b, n[3])), add(mul(c, n[0]), mul(d, n[2])), add(mul(c, n[1]), mul(d, n[3]))];
        Moebius { m, bar: self.bar != g.bar }
    }

    pub fn inverse(&self) -> Moebius {
        let [a, b, c, d] = self.m;
        let neg = |v: V2| [0.0 - v[0], 0.0 - v[1]];
        let m = [d, neg(b), neg(c), a];
        // w = M(z̄) ⇔ z = conj(M⁻¹(w)) = conj(M⁻¹)(w̄)
        Moebius { m: if self.bar { m.map(|v| [v[0], -v[1]]) } else { m }, bar: self.bar }
    }
}

/// 使う写像 1 つ
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Gen {
    Affine(Affine),
    Moebius(Moebius),
    /// 式で計算する写像（使う側の番号。[`Rule::other`]）
    Other(usize),
}

/// 写し 1 枚の写像
#[derive(Debug, Clone, PartialEq)]
pub enum Image {
    Affine(Affine),
    Moebius(Moebius),
    /// 検査点の写り先（x, y, z を 3 つずつ。値の無い所は `NaN`）
    Sampled(Vec<f64>),
}

/// 写像の集まりと、同じ写しの見分け方。全部が 1 次か、全部が 1 次分数なら係数、混ざっているか [`Gen::Other`] があれば検査点
pub struct Rule<'a> {
    pub gens: Vec<Gen>,
    /// 逆の写像の番号（自分が自分の逆なら自分。無ければ `None`）
    pub inverse: Vec<Option<usize>>,
    /// もとの図形の中心と大きさ（検査点と、平行移動の差の目安）
    pub center: V3,
    pub radius: f64,
    /// 平面の図形か（検査点を z = 0 に取る）
    pub flat: bool,
    /// [`Gen::Other`] の写り先（番号, 点の並び → 写り先の並び）
    pub other: &'a dyn Fn(usize, &[V3]) -> Vec<V3>,
}

/// 検査点の、中心からの向きと大きさ（規則の無い数。特別な点を通りにくい）
const CHECKS: [V3; 8] = [
    [0.137, 0.291, 0.173],
    [-0.419, 0.233, -0.311],
    [0.367, -0.521, 0.239],
    [-0.283, -0.347, 0.457],
    [0.613, 0.443, -0.193],
    [-0.571, 0.661, 0.347],
    [0.239, -0.127, -0.589],
    [0.829, -0.353, 0.271],
];

/// 係数の重み（1 つの数にまとめて探すため。規則の無い数）
const WEIGHTS: [f64; 24] = [
    0.732, 0.418, 0.913, 0.271, 0.659, 0.547, 0.826, 0.349, 0.194, 0.973, 0.485, 0.612, 0.777, 0.133, 0.891, 0.366, 0.508, 0.247, 0.684, 0.955, 0.421, 0.593, 0.318, 0.862,
];

impl Rule<'_> {
    /// 写像 1 つを点に当てる
    pub fn send(&self, gen: usize, points: &[V3]) -> Vec<V3> {
        match &self.gens[gen] {
            Gen::Affine(a) => points.iter().map(|p| a.at(*p)).collect(),
            Gen::Moebius(m) => points.iter().map(|p| lift(m, *p)).collect(),
            Gen::Other(k) => (self.other)(*k, points),
        }
    }

    fn start(&self) -> Image {
        if self.gens.iter().all(|g| matches!(g, Gen::Affine(_))) {
            Image::Affine(Affine::ID)
        } else if self.gens.iter().all(|g| matches!(g, Gen::Moebius(_))) {
            Image::Moebius(Moebius::ID)
        } else {
            let z = if self.flat { 0.0 } else { 1.0 };
            Image::Sampled(CHECKS.iter().flat_map(|c| [0, 1, 2].map(|k| self.center[k] + self.radius * c[k] * if k == 2 { z } else { 1.0 })).collect())
        }
    }

    /// 写しに写像を 1 つ掛ける。どの点も計算できない（遠くへ行き過ぎた・値が無い）なら `None`
    fn next(&self, gen: usize, image: &Image) -> Option<Image> {
        match (&self.gens[gen], image) {
            (Gen::Affine(g), Image::Affine(a)) => {
                let a = g.after(a);
                a.m.iter().flatten().chain(&a.b).all(|v| v.is_finite()).then_some(Image::Affine(a))
            }
            (Gen::Moebius(g), Image::Moebius(m)) => {
                let m = g.after(m);
                m.m.iter().flatten().all(|v| v.is_finite()).then_some(Image::Moebius(m))
            }
            (_, Image::Sampled(points)) => {
                let points: Vec<V3> = points.chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect();
                let out: Vec<f64> = self.send(gen, &points).into_iter().flat_map(|p| if p.iter().all(|v| v.is_finite()) { p } else { [f64::NAN; 3] }).collect();
                out.iter().any(|v| v.is_finite()).then_some(Image::Sampled(out))
            }
            _ => None,
        }
    }

    /// 比べる数の並びと、その 1 つずつの許す差
    fn numbers(&self, image: &Image) -> (Vec<f64>, Vec<f64>) {
        match image {
            Image::Affine(a) => {
                // 外側から掛けるので、丸めの差は列ごとの大きさに比例する
                let column = [0, 1, 2].map(|j| (0..3).fold(0.0f64, |m, i| m.max(a.m[i][j].abs())));
                let b = a.at(self.center);
                let far = b.iter().fold(0.0f64, |m, v| m.max(v.abs()));
                let shift = SAME * (far + self.radius * column.iter().fold(0.0, |m: f64, v| m.max(*v)));
                let v = a.m.iter().flatten().chain(&b).copied().collect();
                (v, (0..12).map(|k| if k < 9 { SAME * column[k % 3] } else { shift }).collect())
            }
            Image::Moebius(m) => {
                let column = [0, 1].map(|j| m.m[j].iter().chain(&m.m[j + 2]).fold(0.0f64, |a, v| a.max(v.abs())));
                (m.m.iter().flatten().copied().collect(), (0..8).map(|k| SAME * column[(k / 2) % 2]).collect())
            }
            Image::Sampled(p) => {
                let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
                for (k, v) in p.iter().enumerate().filter(|(_, v)| v.is_finite()) {
                    lo[k % 3] = lo[k % 3].min(*v);
                    hi[k % 3] = hi[k % 3].max(*v);
                }
                let spread = (0..3).fold(0.0f64, |m, k| m.max(hi[k] - lo[k]));
                (p.clone(), p.iter().map(|v| 1e-7 * spread + 1e-10 * v.abs()).collect())
            }
        }
    }

    /// 探すための 1 つの数と、許す差
    fn hash(&self, image: &Image) -> (f64, f64) {
        let (v, tol) = self.numbers(image);
        let sum = |v: &mut dyn Iterator<Item = (usize, f64)>| v.fold(0.0, |s, (k, x)| if x.is_finite() { s + WEIGHTS[k % 24] * x } else { s });
        if let Image::Moebius(m) = image {
            // 全体の符号を替えても同じ数（複素数の和の絶対値の 2 乗）
            let part = |r: usize| sum(&mut v.iter().enumerate().filter(|(k, _)| k % 2 == r).map(|(k, x)| (k / 2, *x)));
            let size = part(0).hypot(part(1));
            let e: f64 = 4.0 * tol.iter().sum::<f64>();
            return (size * size + if m.bar { 0.5 } else { 0.0 }, e * (2.0 * size + e) + 1e-12);
        }
        (sum(&mut v.iter().copied().enumerate()), 2.0 * tol.iter().filter(|t| t.is_finite()).sum::<f64>())
    }

    /// 同じ写しか
    fn same(&self, a: &Image, b: &Image) -> bool {
        if let (Image::Moebius(a), Image::Moebius(b)) = (a, b) {
            if a.bar != b.bar {
                return false;
            }
        }
        let ((u, s), (v, t)) = (self.numbers(a), self.numbers(b));
        let near = |sign: f64| u.iter().zip(&v).zip(s.iter().zip(&t)).all(|((x, y), (s, t))| (x.is_nan() && y.is_nan()) || (x - sign * y).abs() <= s.max(*t));
        near(1.0) || (matches!(a, Image::Moebius(_)) && near(-1.0))
    }

    /// 写像の番号 `gen` を続けて使っても同じ（自分が自分の逆・2 つの写像が互いに逆）かを、検査で決める
    pub fn undoes(&self, gen: usize, back: usize) -> bool {
        let start = self.start();
        self.next(gen, &start).and_then(|m| self.next(back, &m)).is_some_and(|m| self.same(&m, &start))
    }

    /// 語（外側から並べた写像の番号）で点を写す
    pub fn carry(&self, image: &Image, word: &[u16], points: &[V3]) -> Vec<V3> {
        match image {
            Image::Affine(a) => points.iter().map(|p| a.at(*p)).collect(),
            Image::Moebius(m) => points.iter().map(|p| lift(m, *p)).collect(),
            Image::Sampled(_) => word.iter().rev().fold(points.to_vec(), |p, g| self.send(*g as usize, &p)),
        }
    }
}

/// 1 次分数を x, y に当てる（z は残す）
fn lift(m: &Moebius, p: V3) -> V3 {
    let w = m.at([p[0], p[1]]);
    [w[0], w[1], p[2]]
}

// ---------------------------------------------------------------------------
// 数え上げ
// ---------------------------------------------------------------------------

/// 写し 1 枚
#[derive(Debug, Clone)]
pub struct Copy {
    pub image: Image,
    /// 1 つ前の写しと、最後に（いちばん外側に）使った写像の番号。もとの図形は自分自身と 0
    pub from: u32,
    pub last: u16,
    /// 語の長さ
    pub length: u32,
}

/// 写しの集まり（語の長さの順）
#[derive(Debug, Clone, Default)]
pub struct Closure {
    pub copies: Vec<Copy>,
    /// 語の長さごとの、終わりの番号（長さ n の写しは `ends[n-1]..ends[n]`）。最後の長さが途中なら、まだ入っていない
    pub ends: Vec<usize>,
    /// 次に広げる写し
    next: usize,
    /// 増えなくなったか
    pub closed: bool,
    /// 計算できなかった写し（遠くへ行き過ぎた・値が無い）の数
    pub lost: u64,
    /// 探すための表（まとめた数の順）
    table: BTreeMap<i64, Vec<u32>>,
    /// 逆の無い写像ごとの、写り先に出た写し（全部に 1 回ずつ出れば、有限の群）
    hits: Vec<std::collections::BTreeSet<u32>>,
}

/// 小数の大小と同じ順の整数
pub fn order(v: f64) -> i64 {
    let bits = v.to_bits() as i64;
    if bits < 0 { i64::MIN.wrapping_sub(bits) } else { bits }
}

impl Closure {
    pub fn new(rule: &Rule) -> Closure {
        let mut out = Closure { hits: vec![Default::default(); rule.gens.len()], ..Default::default() };
        out.push(rule, Copy { image: rule.start(), from: 0, last: 0, length: 0 });
        out.ends.push(1);
        out
    }

    fn push(&mut self, rule: &Rule, copy: Copy) -> u32 {
        let id = self.copies.len() as u32;
        self.table.entry(order(rule.hash(&copy.image).0)).or_default().push(id);
        self.copies.push(copy);
        id
    }

    fn find(&self, rule: &Rule, image: &Image) -> Option<u32> {
        let (h, e) = rule.hash(image);
        self.table.range(order(h - e)..=order(h + e)).flat_map(|(_, v)| v).copied().find(|&k| rule.same(image, &self.copies[k as usize].image))
    }

    /// 終わった語の長さ
    pub fn length(&self) -> usize {
        self.ends.len() - 1
    }

    /// 語の長さ n の、新しい写しの数
    pub fn fresh(&self, n: usize) -> usize {
        self.ends[n] - if n == 0 { 0 } else { self.ends[n - 1] }
    }

    /// 写しを 1 枚広げる（全部の写像を 1 回ずつ掛ける）。語の長さが 1 つ終わったら真
    pub fn step(&mut self, rule: &Rule) -> bool {
        if self.closed {
            return true;
        }
        let k = self.next;
        let (image, last, length) = (self.copies[k].image.clone(), self.copies[k].last as usize, self.copies[k].length);
        for g in 0..rule.gens.len() {
            // すぐ前の写像を戻すだけの語は、1 つ前の写し
            if length > 0 && rule.inverse[g].is_some_and(|b| b == last) {
                continue;
            }
            let Some(next) = rule.next(g, &image) else {
                self.lost += 1;
                continue;
            };
            let id = match self.find(rule, &next) {
                Some(id) => id,
                None => self.push(rule, Copy { image: next, from: k as u32, last: g as u16, length: length + 1 }),
            };
            if rule.inverse[g].is_none() {
                self.hits[g].insert(id);
            }
        }
        self.next += 1;
        let level = self.next == self.ends[self.ends.len() - 1];
        if level {
            if self.next == self.copies.len() {
                self.closed = true;
            } else {
                self.ends.push(self.copies.len());
            }
        }
        level
    }

    /// 閉じた写しの集まりが、写しの合成で群になっているか（逆の無い写像も、集まりの中では 1 対 1）
    pub fn is_group(&self, rule: &Rule) -> bool {
        self.closed && self.lost == 0 && rule.inverse.iter().zip(&self.hits).all(|(i, h)| i.is_some() || h.len() == self.copies.len())
    }

    /// 語（外側から）
    pub fn word(&self, mut k: usize) -> Vec<u16> {
        let mut out = Vec::new();
        while self.copies[k].length > 0 {
            out.push(self.copies[k].last);
            k = self.copies[k].from as usize;
        }
        out
    }
}

// ---------------------------------------------------------------------------
// 図形の下ごしらえ
// ---------------------------------------------------------------------------

/// 三角形の集まり（x, y を 3 頂点ずつ）の縁の折れ線（閉じたものは、始まりと終わりが同じ点）。1 つの三角形だけの辺をつなぐ
pub fn outline(triangles: &[[V2; 3]]) -> Vec<Vec<V2>> {
    let size = triangles.iter().flatten().flatten().fold(0.0f64, |m, v| m.max(v.abs()));
    let grid = (size * 1e-9).max(f64::MIN_POSITIVE);
    let key = |p: V2| ((p[0] / grid).round() as i64, (p[1] / grid).round() as i64);
    let mut ids: HashMap<(i64, i64), usize> = HashMap::new();
    let mut points: Vec<V2> = Vec::new();
    let mut edges: BTreeMap<(usize, usize), u32> = BTreeMap::new();
    for t in triangles {
        let v = t.map(|p| {
            *ids.entry(key(p)).or_insert_with(|| {
                points.push(p);
                points.len() - 1
            })
        });
        if v[0] == v[1] || v[1] == v[2] || v[2] == v[0] {
            continue;
        }
        for (a, b) in [(v[0], v[1]), (v[1], v[2]), (v[2], v[0])] {
            *edges.entry((a.min(b), a.max(b))).or_default() += 1;
        }
    }
    let mut next: Vec<Vec<usize>> = vec![Vec::new(); points.len()];
    for (&(a, b), _) in edges.iter().filter(|(_, n)| **n == 1) {
        next[a].push(b);
        next[b].push(a);
    }
    let mut out = Vec::new();
    for start in 0..points.len() {
        while let Some(to) = next[start].pop() {
            next[to].retain(|&k| k != start);
            let (mut run, mut at) = (vec![points[start], points[to]], to);
            while let Some(to) = next[at].pop() {
                next[to].retain(|&k| k != at);
                run.push(points[to]);
                at = to;
                if at == start {
                    break;
                }
            }
            out.push(run);
        }
    }
    out
}

/// 点 p と線分 ab の距離
pub fn from_segment(p: V3, a: V3, b: V3) -> f64 {
    let d = [0, 1, 2].map(|k| b[k] - a[k]);
    let len: f64 = d.iter().map(|v| v * v).sum();
    let t = if len > 0.0 { ((0..3).map(|k| (p[k] - a[k]) * d[k]).sum::<f64>() / len).clamp(0.0, 1.0) } else { 0.0 };
    (0..3).map(|k| (p[k] - a[k] - t * d[k]).powi(2)).sum::<f64>().sqrt()
}

/// 折れ線から、外しても `tol` より離れない点を外す。閉じた折れ線は閉じたまま
pub fn thin(run: &[V3], tol: f64) -> Vec<V3> {
    if run.len() < 3 {
        return run.to_vec();
    }
    let mut keep = vec![false; run.len()];
    keep[0] = true;
    keep[run.len() - 1] = true;
    let mut stack = vec![(0, run.len() - 1)];
    // 閉じた線は、始まりからいちばん遠い点でも分ける
    if run[0] == run[run.len() - 1] {
        let far = (0..run.len()).max_by(|&i, &j| from_segment(run[i], run[0], run[0]).total_cmp(&from_segment(run[j], run[0], run[0]))).unwrap_or(0);
        keep[far] = true;
        stack = vec![(0, far), (far, run.len() - 1)];
    }
    while let Some((a, b)) = stack.pop() {
        if b < a + 2 {
            continue;
        }
        let (mut at, mut most) = (a, tol);
        for k in a + 1..b {
            let d = from_segment(run[k], run[a], run[b]);
            if d > most {
                (at, most) = (k, d);
            }
        }
        if at > a {
            keep[at] = true;
            stack.push((a, at));
            stack.push((at, b));
        }
    }
    run.iter().zip(&keep).filter(|(_, k)| **k).map(|(p, _)| *p).collect()
}

/// 縁の折れ線（穴があってもよい。中は縁を奇数回またぐ所）を塗る三角形。隣の三角形と辺をちょうど共有する（曲がる写像で写しても隙間ができない）
pub fn fill(loops: &[Vec<V2>]) -> Vec<[V2; 3]> {
    let strips = strips(loops);
    let ears = ears(loops);
    // 縁が自分に触れているときなど、耳を切り残したら帯で塗る
    let (a, b) = (area(&strips), area(&ears));
    if (a - b).abs() <= 1e-9 * a { ears } else { strips }
}

fn cross(a: V2, b: V2, c: V2) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

/// 点が閉じた折れ線の中か
fn within(p: V2, ring: &[V2]) -> bool {
    let mut inside = false;
    for (k, a) in ring.iter().enumerate() {
        let b = ring[(k + 1) % ring.len()];
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) {
            inside = !inside;
        }
    }
    inside
}

/// 耳を 1 つずつ切る。穴は、いちばん右の点から外側の縁へ橋を架けて、1 本の縁にしてから
fn ears(loops: &[Vec<V2>]) -> Vec<[V2; 3]> {
    let rings: Vec<Vec<V2>> = loops.iter().map(|l| if l.first() == l.last() { l[..l.len().saturating_sub(1)].to_vec() } else { l.clone() }).filter(|l| l.len() > 2).collect();
    let signed = |r: &[V2]| (1..r.len() - 1).map(|k| cross(r[0], r[k], r[k + 1])).sum::<f64>();
    // 辺の真ん中で、ほかの縁の中かを見る（頂点は、触れ合うことがある）
    let middle = |r: &[V2]| [(r[0][0] + r[1][0]) / 2.0, (r[0][1] + r[1][1]) / 2.0];
    let around: Vec<Vec<usize>> = (0..rings.len()).map(|i| (0..rings.len()).filter(|&j| j != i && within(middle(&rings[i]), &rings[j])).collect()).collect();
    let turned = |r: &[V2], left: bool| if (signed(r) > 0.0) == left { r.to_vec() } else { r.iter().rev().copied().collect() };
    let mut out = Vec::new();
    for i in (0..rings.len()).filter(|&i| around[i].len() % 2 == 0) {
        let mut ring = turned(&rings[i], true);
        let mut holes: Vec<Vec<V2>> = (0..rings.len()).filter(|&j| around[j].len() == around[i].len() + 1 && around[j].contains(&i)).map(|j| turned(&rings[j], false)).collect();
        let right = |r: &[V2]| (0..r.len()).max_by(|&a, &b| r[a][0].total_cmp(&r[b][0])).unwrap_or(0);
        holes.sort_by(|a, b| b[right(b)][0].total_cmp(&a[right(a)][0]));
        for h in holes {
            let k = right(&h);
            let Some(at) = bridge(&ring, h[k]) else { return Vec::new() };
            let mut joined = ring[..=at].to_vec();
            joined.extend(h[k..].iter().chain(&h[..=k]));
            joined.extend(&ring[at..]);
            ring = joined;
        }
        clip(ring, &mut out);
    }
    out
}

/// 縁の頂点のうち、点 p（縁の中。右には縁だけがある）から見えるものの番号
fn bridge(ring: &[V2], p: V2) -> Option<usize> {
    let n = ring.len();
    // p から右への線が初めに当たる辺
    let (x, k) = (0..n)
        .filter_map(|k| {
            let (a, b) = (ring[k], ring[(k + 1) % n]);
            // 中から右へ出る辺は上向き（先に架けた橋は、同じ所に両向きの辺がある）
            if a[1] > p[1] || b[1] <= p[1] {
                return None;
            }
            let x = a[0] + (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]);
            (x >= p[0]).then_some((x, k))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))?;
    let hit = [x, p[1]];
    let best = if ring[k][0] > ring[(k + 1) % n][0] { k } else { (k + 1) % n };
    // p・当たった点・辺の端の三角形の中に頂点があれば、そのうち右への線にいちばん近い向きのもの
    let q = ring[best];
    let side = cross(p, hit, q);
    let angle = |v: V2| ((v[1] - p[1]).abs() / (v[0] - p[0]).hypot(v[1] - p[1]), v[0]);
    (0..n)
        .filter(|&j| {
            let v = ring[j];
            let inner = [cross(p, hit, v), cross(hit, q, v), cross(q, p, v)].iter().all(|c| c * side >= 0.0);
            let corner = cross(ring[(j + n - 1) % n], v, ring[(j + 1) % n]) <= 0.0;
            // 同じ所に頂点が 2 つあれば、p の側に開いているほう
            let (u, w) = (cross(ring[(j + n - 1) % n], v, p) >= 0.0, cross(v, ring[(j + 1) % n], p) >= 0.0);
            let open = if corner { u || w } else { u && w };
            v != p && inner && open && (j == best || corner || v == q)
        })
        .min_by(|&a, &b| angle(ring[a]).0.total_cmp(&angle(ring[b]).0).then(angle(ring[a]).1.total_cmp(&angle(ring[b]).1)))
}

/// 左回りの縁 1 本の耳を切る
fn clip(ring: Vec<V2>, out: &mut Vec<[V2; 3]>) {
    let n = ring.len();
    let (mut next, mut prev): (Vec<usize>, Vec<usize>) = ((0..n).map(|k| (k + 1) % n).collect(), (0..n).map(|k| (k + n - 1) % n).collect());
    let (mut at, mut left, mut idle) = (0, n, 0);
    while left > 2 && idle <= left {
        let (a, b, c) = (ring[prev[at]], ring[at], ring[next[at]]);
        let turn = cross(a, b, c);
        let blocked = || {
            let mut k = next[next[at]];
            while k != prev[at] {
                let v = ring[k];
                // へこんだ頂点だけが、耳の中に入れる
                if v != a && v != b && v != c && cross(ring[prev[k]], v, ring[next[k]]) <= 0.0 && cross(a, b, v) >= 0.0 && cross(b, c, v) >= 0.0 && cross(c, a, v) >= 0.0 {
                    return true;
                }
                k = next[k];
            }
            false
        };
        if turn == 0.0 || (turn > 0.0 && !blocked()) {
            if turn > 0.0 {
                out.push([a, b, c]);
            }
            let (p, q) = (prev[at], next[at]);
            next[p] = q;
            prev[q] = p;
            left -= 1;
            idle = 0;
            // 1 つおきに切ると、細長い三角形が 1 点に集まらない
            at = next[q];
        } else {
            idle += 1;
            at = next[at];
        }
    }
}

/// 頂点の高さごとの横の帯に分けた台形で塗る
fn strips(loops: &[Vec<V2>]) -> Vec<[V2; 3]> {
    let mut edges: Vec<(V2, V2)> = loops.iter().flat_map(|l| l.windows(2)).map(|e| if e[0][1] <= e[1][1] { (e[0], e[1]) } else { (e[1], e[0]) }).filter(|(a, b)| a[1] < b[1]).collect();
    edges.sort_by(|p, q| p.0[1].total_cmp(&q.0[1]));
    let mut ys: Vec<f64> = edges.iter().flat_map(|(a, b)| [a[1], b[1]]).collect();
    ys.sort_by(f64::total_cmp);
    ys.dedup();
    let mut out = Vec::new();
    for y in ys.windows(2) {
        let (lo, hi) = (y[0], y[1]);
        let x = |e: &(V2, V2), y: f64| {
            if y == e.0[1] {
                e.0[0]
            } else if y == e.1[1] {
                e.1[0]
            } else {
                e.0[0] + (e.1[0] - e.0[0]) * (y - e.0[1]) / (e.1[1] - e.0[1])
            }
        };
        let mut cross: Vec<(f64, f64)> = edges.iter().take_while(|e| e.0[1] <= lo).filter(|e| e.1[1] >= hi).map(|e| (x(e, lo), x(e, hi))).collect();
        cross.sort_by(|p, q| (p.0 + p.1).total_cmp(&(q.0 + q.1)));
        for pair in cross.chunks_exact(2) {
            let (l, r) = (pair[0], pair[1]);
            let (a, b, c, d) = ([l.0, lo], [r.0, lo], [r.1, hi], [l.1, hi]);
            if b[0] > a[0] {
                out.push([a, b, c]);
            }
            if c[0] > d[0] {
                out.push([a, c, d]);
            }
        }
    }
    out
}

/// 三角形の面積の和
pub fn area(triangles: &[[V2; 3]]) -> f64 {
    triangles.iter().map(|[a, b, c]| ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])).abs() / 2.0).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn none(_: usize, _: &[V3]) -> Vec<V3> {
        panic!("式の写像は無い")
    }

    fn plane(a: f64, b: f64, c: f64, d: f64, p: f64, q: f64) -> Affine {
        Affine { m: [[a, b, 0.0], [c, d, 0.0], [0.0, 0.0, 1.0]], b: [p, q, 0.0] }
    }

    fn turn(t: f64) -> Affine {
        plane(t.cos(), -t.sin(), t.sin(), t.cos(), 0.0, 0.0)
    }

    /// 逆を足した規則
    fn affine(list: &[Affine]) -> Rule<'static> {
        let mut rule = Rule { gens: Vec::new(), inverse: Vec::new(), center: [0.7, 0.2, 0.0], radius: 0.5, flat: true, other: &none };
        for a in list {
            let k = rule.gens.len();
            rule.gens.push(Gen::Affine(*a));
            rule.inverse.push(Some(k + 1));
            rule.gens.push(Gen::Affine(a.inverse().unwrap()));
            rule.inverse.push(Some(k));
        }
        rule
    }

    fn run(rule: &Rule, length: usize) -> Closure {
        let mut c = Closure::new(rule);
        while !c.closed && c.length() < length {
            c.step(rule);
        }
        c
    }

    fn sizes(c: &Closure) -> Vec<usize> {
        (0..c.ends.len()).map(|n| c.fresh(n)).collect()
    }

    #[test]
    fn dihedral_groups_close() {
        // 正方形の対称: 1・r, r⁻¹, s・r², rs, r⁻¹s（= sr）・r²s
        let rule = affine(&[turn(std::f64::consts::FRAC_PI_2), plane(1.0, 0.0, 0.0, -1.0, 0.0, 0.0)]);
        let c = run(&rule, 99);
        assert!(c.closed && c.is_group(&rule));
        assert_eq!(sizes(&c), [1, 3, 3, 1]);
        // 6 角形: r^±1, s / r^±2, r^±1 s / r³, r^±2 s / r³ s
        let c = run(&affine(&[turn(std::f64::consts::FRAC_PI_3), plane(1.0, 0.0, 0.0, -1.0, 0.0, 0.0)]), 99);
        assert_eq!((sizes(&c), c.closed), (vec![1, 3, 4, 3, 1], true));
        // 1° の回転は 360 個で閉じる
        let c = run(&affine(&[turn(std::f64::consts::PI / 180.0)]), 999);
        assert_eq!((c.copies.len(), c.closed), (360, true));
    }

    #[test]
    fn cube_rotations_are_twenty_four() {
        let x = Affine { m: [[1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]], b: [0.0; 3] };
        let z = turn(std::f64::consts::FRAC_PI_2);
        let c = run(&affine(&[x, z]), 99);
        assert_eq!((c.copies.len(), c.closed), (24, true));
    }

    #[test]
    fn independent_shifts_grow_by_four_n() {
        // 0.1 と √2 のような丸めのある平行移動でも、行き方の違う同じ写しを 1 つに数える
        let c = run(&affine(&[plane(1.0, 0.0, 0.0, 1.0, 0.1, 0.0), plane(1.0, 0.0, 0.0, 1.0, 0.03, 2f64.sqrt())]), 40);
        assert!(!c.closed);
        assert_eq!(sizes(&c), (0..=40).map(|n| if n == 0 { 1 } else { 4 * n }).collect::<Vec<_>>());
    }

    #[test]
    fn stretching_maps_stay_different() {
        // (2x, y/2) と (x, 3y) は、縮んだ成分が小さくなっても混ざらない（ℤ² と同じ 4n 個）
        let c = run(&affine(&[plane(2.0, 0.0, 0.0, 0.5, 0.0, 0.0), plane(1.0, 0.0, 0.0, 3.0, 0.0, 0.0)]), 25);
        assert_eq!(c.fresh(25), 100);
        // 縮める写像だけでも、閉じたことにしない
        let c = run(&affine(&[plane(0.5, 0.0, 0.0, 0.5, 1.0, 0.0)]), 60);
        assert_eq!((c.copies.len(), c.closed), (121, false));
    }

    #[test]
    fn irrational_turns_never_close() {
        let c = run(&affine(&[turn(1.0)]), 3000);
        assert_eq!((c.copies.len(), c.closed), (6001, false));
    }

    #[test]
    fn modular_words_agree_with_integer_matrices() {
        // 生成元 T = (1 1; 0 1)・T⁻¹・S = (0 −1; 1 0)。整数の行列（符号は同一視）で数えた数
        let gens: [[i64; 4]; 3] = [[1, 1, 0, 1], [1, -1, 0, 1], [0, -1, 1, 0]];
        let normal = |m: [i64; 4]| if m.iter().find(|v| **v != 0).is_some_and(|v| *v < 0) { m.map(|v| -v) } else { m };
        let mut seen = std::collections::BTreeSet::from([[1i64, 0, 0, 1]]);
        let (mut level, mut counts) = (vec![[1i64, 0, 0, 1]], vec![1]);
        for _ in 0..14 {
            let mut next = Vec::new();
            for m in &level {
                for g in &gens {
                    let p = normal([g[0] * m[0] + g[1] * m[2], g[0] * m[1] + g[1] * m[3], g[2] * m[0] + g[3] * m[2], g[2] * m[1] + g[3] * m[3]]);
                    if seen.insert(p) {
                        next.push(p);
                    }
                }
            }
            counts.push(next.len());
            level = next;
        }
        let one = |m: [f64; 4]| Moebius::new(m.map(|v| [v, 0.0]), false).unwrap();
        let (t, s) = (one([1.0, 1.0, 0.0, 1.0]), one([0.0, -1.0, 1.0, 0.0]));
        let rule = Rule { gens: [t, t.inverse(), s].map(Gen::Moebius).to_vec(), inverse: vec![Some(1), Some(0), Some(2)], center: [0.0, 2.0, 0.0], radius: 1.0, flat: true, other: &none };
        assert_eq!(sizes(&run(&rule, 14)), counts);
        // 長さ 2: T²・T⁻²・TS・T⁻¹S・ST・ST⁻¹
        assert_eq!(counts[..3], [1, 3, 6]);
    }

    #[test]
    fn reflections_in_circles_are_moebius_with_a_bar() {
        // 単位円の反転 1/z̄ と、実軸の折り返し z̄: 4 個（合成は 1/z）
        let swap = Moebius::new([[0.0; 2], [1.0, 0.0], [1.0, 0.0], [0.0; 2]], true).unwrap();
        let flip = Moebius::new([[1.0, 0.0], [0.0; 2], [0.0; 2], [1.0, 0.0]], true).unwrap();
        let rule = Rule { gens: vec![Gen::Moebius(swap), Gen::Moebius(flip)], inverse: vec![Some(0), Some(1)], center: [0.3; 3], radius: 1.0, flat: true, other: &none };
        assert!(rule.undoes(0, 0) && rule.undoes(1, 1) && !rule.undoes(0, 1));
        let c = run(&rule, 9);
        assert_eq!(sizes(&c), [1, 2, 1]);
        let w = swap.at([3.0, 4.0]);
        assert!((w[0] - 0.12).abs() < 1e-15 && (w[1] - 0.16).abs() < 1e-15);
        // 逆: z ↦ (1+i) z̄ + 2 を戻す
        let g = Moebius::new([[1.0, 1.0], [2.0, 0.0], [0.0; 2], [1.0, 0.0]], true).unwrap();
        let p = g.inverse().at(g.at([0.3, -0.7]));
        assert!((p[0] - 0.3).abs() < 1e-14 && (p[1] + 0.7).abs() < 1e-14);
    }

    #[test]
    fn other_maps_are_told_apart_by_their_check_points() {
        // (x, y) ↦ (x, x² − y) は自分が自分の逆。(x, y) ↦ (−x, y) と合わせて 4 個
        let send = |k: usize, p: &[V3]| p.iter().map(|[x, y, z]| if k == 0 { [*x, x * x - y, *z] } else { [-x, *y, *z] }).collect::<Vec<_>>();
        let mut rule = Rule { gens: vec![Gen::Other(0), Gen::Other(1)], inverse: vec![None, None], center: [0.2, 0.1, 0.0], radius: 1.0, flat: true, other: &send };
        assert!(rule.undoes(0, 0));
        // 逆を知らなくても、閉じれば群と分かる
        let c = run(&rule, 9);
        assert_eq!((sizes(&c), c.is_group(&rule)), (vec![1, 2, 1], true));
        rule.inverse = vec![Some(0), Some(1)];
        assert_eq!(sizes(&run(&rule, 9)), [1, 2, 1]);
        // 潰す写像 (x, y) ↦ (x, 0): 2 個で閉じるが、群ではない
        let flat = Rule { gens: vec![Gen::Affine(plane(1.0, 0.0, 0.0, 0.0, 0.0, 0.0))], inverse: vec![None], center: [0.2, 0.1, 0.0], radius: 1.0, flat: true, other: &none };
        let c = run(&flat, 9);
        assert_eq!((c.copies.len(), c.closed, c.is_group(&flat)), (2, true, false));
    }

    #[test]
    fn words_are_read_from_the_outside() {
        let (r, t) = (turn(std::f64::consts::FRAC_PI_2), plane(1.0, 0.0, 0.0, 1.0, 5.0, 0.0));
        let rule = affine(&[r, t]);
        let c = run(&rule, 3);
        for k in 0..c.copies.len() {
            let w = c.word(k);
            assert_eq!(w.len(), c.copies[k].length as usize);
            let by_hand = w.iter().rev().fold([0.3, 0.4, 0.0], |p, g| rule.send(*g as usize, &[p])[0]);
            let p = rule.carry(&c.copies[k].image, &w, &[[0.3, 0.4, 0.0]])[0];
            assert!((0..2).all(|i| (p[i] - by_hand[i]).abs() < 1e-12));
        }
    }

    #[test]
    fn singular_maps_have_no_inverse() {
        assert!(plane(1.0, 2.0, 2.0, 4.0, 0.0, 0.0).inverse().is_none());
        assert!(Moebius::new([[1.0, 0.0], [2.0, 0.0], [2.0, 0.0], [4.0, 0.0]], false).is_none());
        // 小さく縮めるだけの写像は、潰れていない
        let small = plane(1e-9, 0.0, 0.0, 1e-9, 3.0, 0.0).inverse().unwrap();
        assert!((small.at([3.0 + 1e-9, 0.0, 0.0])[0] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn outlines_with_a_hole_are_filled_again() {
        // 4 × 4 のマスから真ん中の 2 × 2 を抜いた輪: 面積 12、縁は 2 本
        let mut mesh = Vec::new();
        for i in 0..4 {
            for j in 0..4 {
                if (1..3).contains(&i) && (1..3).contains(&j) {
                    continue;
                }
                let p = |a: i32, b: i32| [f64::from(i + a), f64::from(j + b)];
                mesh.push([p(0, 0), p(1, 0), p(1, 1)]);
                mesh.push([p(0, 0), p(1, 1), p(0, 1)]);
            }
        }
        let loops = outline(&mesh);
        assert_eq!(loops.len(), 2);
        assert!(loops.iter().all(|l| l[0] == l[l.len() - 1]));
        let thinned: Vec<Vec<V2>> = loops.iter().map(|l| thin(&l.iter().map(|p| [p[0], p[1], 0.0]).collect::<Vec<_>>(), 1e-9).iter().map(|p| [p[0], p[1]]).collect()).collect();
        assert!(thinned.iter().all(|l| l.len() <= 6), "{thinned:?}");
        assert_eq!(area(&fill(&thinned)), 12.0);
        // 穴 1 つの四角形 2 つ: 8 個の三角形（頂点 4 + 4 + 橋の 2）
        assert_eq!(ears(&thinned).len(), 8);
        // 穴の中の島・離れた形
        let square = |x: f64, y: f64, r: f64| vec![[x - r, y - r], [x + r, y - r], [x + r, y + r], [x - r, y + r], [x - r, y - r]];
        let nest = [square(0.0, 0.0, 4.0), square(0.0, 0.0, 3.0), square(0.0, 0.0, 1.0), square(9.0, 0.0, 1.0), square(-3.5, 3.5, 0.25)];
        // 64 − 36 + 4 + 4 − 1/4
        assert_eq!(area(&ears(&nest)), 35.75);
        // へこんだ星形: 2 つの塗り方の面積が同じ
        let star: Vec<V2> = (0..=40).map(|k| { let t = std::f64::consts::PI * f64::from(k % 40) / 20.0; let r = if k % 2 == 0 { 2.0 } else { 0.7 }; [r * t.cos(), r * t.sin()] }).collect();
        let star = [star];
        assert_eq!(ears(&star).len(), 38);
        assert!((area(&ears(&star)) - area(&strips(&star))).abs() < 1e-12);
    }
}
