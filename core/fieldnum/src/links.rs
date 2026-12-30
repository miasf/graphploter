//! 複素数の多項式の零点 $f(z,w)=0$ と球面 $\lvert z\rvert^2+\lvert w\rvert^2=r^2$ の交わり（結び目・絡み目）と、平面の曲線の輪の長さ。
//!
//! - 輪の始めの点: 一般の向きの座標 $(z',w')$ に回してから（$f$ は $w'$ について先頭の係数が定数になる）、半直線 $\arg z'=\theta$ の上で根
//!   $w'_j$ を追い、球面を横切る所を探す
//! - 輪: 接線 $i\,\overline{\langle v,p\rangle}\,v$（$v=(f_w,-f_z)$）に沿って進み、ニュートン法で戻す。向きは、球の中の曲線 $f=0$ の縁としての向き
//! - 立体射影は球の縁の向きを保つので、絡み数の符号も決まる（複素直線 2 本の輪は $+1$）
//! - 絡み数は、折れ線の図の交わりを上・下に分けて数えた 2 つの数。食い違えば None（近すぎて決められない）

/// 複素数
pub type C = [f64; 2];
/// $\mathbb C^2$ の点
pub type Point = [C; 2];

pub(crate) fn add(a: C, b: C) -> C {
    [a[0] + b[0], a[1] + b[1]]
}
pub(crate) fn sub(a: C, b: C) -> C {
    [a[0] - b[0], a[1] - b[1]]
}
pub(crate) fn mul(a: C, b: C) -> C {
    [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
}
pub(crate) fn conj(a: C) -> C {
    [a[0], -a[1]]
}
pub(crate) fn scale(a: C, k: f64) -> C {
    [a[0] * k, a[1] * k]
}
pub(crate) fn abs2(a: C) -> f64 {
    a[0] * a[0] + a[1] * a[1]
}
pub(crate) fn abs(a: C) -> f64 {
    a[0].hypot(a[1])
}
pub(crate) fn div(a: C, b: C) -> C {
    scale(mul(a, conj(b)), 1.0 / abs2(b))
}
pub(crate) fn size2(p: Point) -> f64 {
    abs2(p[0]) + abs2(p[1])
}
pub(crate) fn polar(t: f64) -> C {
    [t.cos(), t.sin()]
}

/// 2 変数の複素数の多項式: `c[i][j]` は $z^iw^j$ の係数
#[derive(Debug, Clone)]
pub struct Poly2 {
    pub(crate) c: Vec<Vec<C>>,
}

impl Poly2 {
    /// 項（z の指数, w の指数, 係数）から
    pub fn new(terms: &[(usize, usize, C)]) -> Poly2 {
        let m = terms.iter().map(|t| t.0).max().unwrap_or(0) + 1;
        let n = terms.iter().map(|t| t.1).max().unwrap_or(0) + 1;
        let mut c = vec![vec![[0.0; 2]; n]; m];
        for (i, j, v) in terms {
            c[*i][*j] = add(c[*i][*j], *v);
        }
        Poly2 { c }
    }

    pub(crate) fn degree(&self) -> usize {
        self.c.iter().enumerate().flat_map(|(i, r)| r.iter().enumerate().filter(|(_, v)| **v != [0.0; 2]).map(move |(j, _)| i + j)).max().unwrap_or(0)
    }

    /// 値と 2 つの偏微分
    pub fn at(&self, p: Point) -> (C, Point) {
        let (mut f, mut fz, mut fw) = ([0.0; 2], [0.0; 2], [0.0; 2]);
        for row in self.c.iter().rev() {
            let (mut g, mut dg) = ([0.0; 2], [0.0; 2]);
            for v in row.iter().rev() {
                dg = add(mul(dg, p[1]), g);
                g = add(mul(g, p[1]), *v);
            }
            fz = add(mul(fz, p[0]), f);
            f = add(mul(f, p[0]), g);
            fw = add(mul(fw, p[0]), dg);
        }
        (f, [fz, fw])
    }

    /// $f(z,w)$ に $z=az'+bw'$、$w=cz'+dw'$ を入れた多項式
    pub(crate) fn turned(&self, m: [[C; 2]; 2]) -> Poly2 {
        let times = |p: &Vec<Vec<C>>, l: [C; 2]| {
            let n = p.len();
            let mut out = vec![vec![[0.0; 2]; n + 1]; n + 1];
            for i in 0..n {
                for j in 0..n {
                    out[i + 1][j] = add(out[i + 1][j], mul(p[i][j], l[0]));
                    out[i][j + 1] = add(out[i][j + 1], mul(p[i][j], l[1]));
                }
            }
            out
        };
        let d = self.degree();
        let mut total = vec![vec![[0.0; 2]; d + 1]; d + 1];
        let mut left = vec![vec![[1.0, 0.0]]];
        for (i, row) in self.c.iter().enumerate() {
            if i > 0 {
                left = times(&left, m[0]);
            }
            let mut now = left.clone();
            for (j, v) in row.iter().enumerate() {
                if j > 0 {
                    now = times(&now, m[1]);
                }
                if *v == [0.0; 2] {
                    continue;
                }
                for (a, r) in now.iter().enumerate() {
                    for (b, x) in r.iter().enumerate().filter(|(_, x)| **x != [0.0; 2]) {
                        total[a][b] = add(total[a][b], mul(*x, *v));
                    }
                }
            }
        }
        Poly2 { c: total }
    }
}

/// 1 変数の多項式（係数は低い次数から）の根の全部（ワイエルシュトラスの方法。`from` があれば、そこから始める）
fn roots(c: &[C], from: Option<&[C]>) -> Vec<C> {
    let n = c.len() - 1;
    let lead = c[n];
    let bound = 1.0 + c[..n].iter().map(|v| abs(*v) / abs(lead)).fold(0.0, f64::max);
    let mut x: Vec<C> = match from {
        Some(v) => v.to_vec(),
        None => (0..n).map(|k| scale(polar(0.4 + std::f64::consts::TAU * k as f64 / n as f64), bound * 0.7)).collect(),
    };
    for _ in 0..500 {
        let mut moved: f64 = 0.0;
        for k in 0..n {
            let v = c.iter().rev().fold([0.0; 2], |s, a| add(mul(s, x[k]), *a));
            let q = (0..n).filter(|j| *j != k).fold(lead, |s, j| {
                let d = sub(x[k], x[j]);
                mul(s, if abs2(d) < 1e-280 { [1e-12, 1e-12] } else { d })
            });
            let step = div(v, q);
            if !abs(step).is_finite() {
                continue;
            }
            x[k] = sub(x[k], step);
            moved = moved.max(abs(step));
        }
        if moved < 1e-14 * bound {
            break;
        }
    }
    x
}

/// 輪 1 つ（折れ線。最後の点は初めの点につながる）
pub type Loop = Vec<Point>;

/// 半直線の数（輪の始めの点を探す向き）
const RAYS: usize = 12;
/// 半直線の刻み
const ALONG: usize = 240;
/// 1 歩で接線が回ってよい角（ラジアン）
const TURN: f64 = 0.04;

/// 交わりの輪の全部。`stop` が真を返せばやめる（None）。球面が曲線に接している・特異点を通るときも None
pub fn link(f: &Poly2, r: f64, stop: &dyn Fn() -> bool) -> Option<Vec<Loop>> {
    link_with(f, r, &[], stop)
}

/// [`link`] に、始めの点の候補を足したもの（半直線の間に入る小さい輪を探す。交わりまで動かせない候補は捨てる）
pub fn link_with(f: &Poly2, r: f64, more: &[Point], stop: &dyn Fn() -> bool) -> Option<Vec<Loop>> {
    let d = f.degree();
    if d == 0 || !(r > 0.0) {
        return Some(Vec::new());
    }
    // 一般の向きの座標。w′^d の係数が、いちばん大きいもの
    let turns = [(0.61, 0.9), (0.37, 2.3), (1.13, 4.1), (0.83, 5.3)].map(|(a, b): (f64, f64)| {
        let (c, s) = ([a.cos(), 0.0], scale(polar(b), a.sin()));
        [[c, scale(conj(s), -1.0)], [s, c]]
    });
    let (m, g) = turns.map(|m| (m, f.turned(m))).into_iter().max_by(|a, b| abs(a.1.c[0][d]).total_cmp(&abs(b.1.c[0][d])))?;
    let back = |q: Point| -> Point { [add(mul(m[0][0], q[0]), mul(m[0][1], q[1])), add(mul(m[1][0], q[0]), mul(m[1][1], q[1]))] };
    let fibre = |z: C| -> Vec<C> { (0..=d).map(|j| (0..=d - j).rev().fold([0.0; 2], |s, i| add(mul(s, z), g.c[i][j]))).collect() };
    let mut seeds: Vec<Point> = Vec::new();
    for k in 0..RAYS {
        let way = polar(std::f64::consts::TAU * (k as f64 + 0.37) / RAYS as f64);
        let mut old: Option<Vec<C>> = None;
        for s in 0..=ALONG {
            let t = r * s as f64 / ALONG as f64;
            let z = scale(way, t);
            let found = roots(&fibre(z), None);
            // 前の根と、近いものどうしを組にする
            let now = match &old {
                None => found,
                Some(old) => {
                    let mut left = found;
                    old.iter()
                        .map(|a| {
                            let k = (0..left.len()).min_by(|x, y| abs2(sub(left[*x], *a)).total_cmp(&abs2(sub(left[*y], *a)))).unwrap_or(0);
                            left.swap_remove(k)
                        })
                        .collect()
                }
            };
            if let Some(old) = &old {
                let before = r * (s - 1) as f64 / ALONG as f64;
                for (a, b) in old.iter().zip(&now) {
                    let (ga, gb) = (before * before + abs2(*a) - r * r, t * t + abs2(*b) - r * r);
                    if (ga < 0.0) != (gb < 0.0) {
                        let u = ga / (ga - gb);
                        seeds.push(back([scale(way, before + u * (t - before)), add(scale(*a, 1.0 - u), scale(*b, u))]));
                    }
                }
            }
            old = Some(now);
        }
        if stop() {
            return None;
        }
    }
    let mut out: Vec<Loop> = Vec::new();
    for s in seeds {
        let p = onto(f, r, s)?;
        if out.iter().any(|l| near(l, p, 1e-3 * r)) {
            continue;
        }
        out.push(trace(f, r, p, stop)?);
    }
    for s in more {
        let Some(p) = onto(f, r, *s) else { continue };
        if !out.iter().any(|l| near(l, p, 1e-3 * r)) {
            out.push(trace(f, r, p, stop)?);
        }
        if stop() {
            return None;
        }
    }
    Some(out)
}

fn apart(a: Point, b: Point) -> f64 {
    size2([sub(a[0], b[0]), sub(a[1], b[1])]).sqrt()
}

/// 点 p が、輪の折れ線の近くにあるか
fn near(l: &Loop, p: Point, eps: f64) -> bool {
    let flat = |q: Point| [q[0][0], q[0][1], q[1][0], q[1][1]];
    let p = flat(p);
    (0..l.len()).any(|k| {
        let (a, b) = (flat(l[k]), flat(l[(k + 1) % l.len()]));
        let (mut ab, mut ap, mut bb) = (0.0, 0.0, 0.0);
        for i in 0..4 {
            ab += (b[i] - a[i]) * (p[i] - a[i]);
            bb += (b[i] - a[i]).powi(2);
        }
        let t = if bb > 0.0 { (ab / bb).clamp(0.0, 1.0) } else { 0.0 };
        for i in 0..4 {
            ap += (a[i] + t * (b[i] - a[i]) - p[i]).powi(2);
        }
        ap.sqrt() < eps
    })
}

/// 点を、曲線と球面の両方の上へ
pub(crate) fn onto(f: &Poly2, r: f64, mut p: Point) -> Option<Point> {
    for _ in 0..40 {
        let (v, g) = f.at(p);
        let gg = size2(g);
        if gg == 0.0 {
            return None;
        }
        // f = 0 へ
        let k = scale(v, -1.0 / gg);
        let a: Point = [mul(k, conj(g[0])), mul(k, conj(g[1]))];
        // 曲線に沿って、球面へ
        let t = [g[1], scale(g[0], -1.0)];
        let along = add(mul(t[0], conj(p[0])), mul(t[1], conj(p[1])));
        let l2 = abs2(along);
        let gap = (r * r - size2(p)) / 2.0 - (mul(a[0], conj(p[0]))[0] + mul(a[1], conj(p[1]))[0]);
        if l2 <= 1e-24 * gg * r * r {
            return None;
        }
        let k = scale(conj(along), gap / l2);
        let step: Point = [add(a[0], mul(k, t[0])), add(a[1], mul(k, t[1]))];
        p = [add(p[0], step[0]), add(p[1], step[1])];
        let moved = size2(step).sqrt();
        if !moved.is_finite() {
            return None;
        }
        if moved < 1e-13 * r {
            return Some(p);
        }
    }
    (abs(f.at(p).0) < 1e-9 * size2(f.at(p).1).sqrt() * r).then_some(p)
}

/// 輪の接線（長さ 1）。球の中の曲線の縁としての向き
fn tangent(f: &Poly2, p: Point) -> Option<Point> {
    let g = f.at(p).1;
    let t = [g[1], scale(g[0], -1.0)];
    let along = add(mul(t[0], conj(p[0])), mul(t[1], conj(p[1])));
    let k = mul([0.0, 1.0], conj(along));
    let v = [mul(k, t[0]), mul(k, t[1])];
    let l = size2(v).sqrt();
    (l > 0.0 && l.is_finite()).then(|| [scale(v[0], 1.0 / l), scale(v[1], 1.0 / l)])
}

fn trace(f: &Poly2, r: f64, start: Point, stop: &dyn Fn() -> bool) -> Option<Loop> {
    let dot = |a: Point, b: Point| (0..2).map(|k| a[k][0] * b[k][0] + a[k][1] * b[k][1]).sum::<f64>();
    let mut out = vec![start];
    let first = tangent(f, start)?;
    let (mut p, mut v) = (start, first);
    let mut h = 0.02 * r;
    let mut tries = 0u64;
    loop {
        tries += 1;
        if tries % 256 == 0 && stop() || h < 1e-9 * r {
            return None;
        }
        // 中点の方法で進めて戻す
        let go = |v: Point, h: f64| -> Point { [add(p[0], scale(v[0], h)), add(p[1], scale(v[1], h))] };
        let Some(next) = tangent(f, go(v, h / 2.0)).and_then(|mid| onto(f, r, go(mid, h))) else {
            h /= 2.0;
            continue;
        };
        let Some(w) = tangent(f, next).filter(|w| dot(*w, v) > TURN.cos() && (apart(next, p) - h).abs() < 0.1 * h) else {
            h /= 2.0;
            continue;
        };
        // 初めの点を通り過ぎるか
        let ahead = [sub(start[0], p[0]), sub(start[1], p[1])];
        let s = dot(ahead, v);
        if out.len() > 2 && s > 0.0 && s <= h * 1.5 && apart(start, p) < h * 1.5 && dot(first, v) > 0.9 && apart(go(v, s), start) < 0.1 * h {
            return Some(out);
        }
        out.push(next);
        (p, v) = (next, w);
        h = (h * 1.3).min(0.02 * r);
    }
}

/// 立体射影の極の候補（球面の半径 1 の点。初めは $(0,i)$）
const POLES: [Point; 6] = [
    [[0.0, 0.0], [0.0, 1.0]],
    [[0.0, 1.0], [0.0, 0.0]],
    [[0.5, 0.5], [0.5, 0.5]],
    [[0.6, 0.0], [0.0, 0.8]],
    [[0.1, -0.7], [0.5, -0.5]],
    [[-0.5, 0.1], [0.7, 0.5]],
];

/// 輪の全部の立体射影（極は、どの輪からも離れた点）。輪が原点の球面 $\lvert p\rvert=r$ の赤道にあれば、大きさは変わらない
pub fn projected(loops: &[Loop], r: f64) -> (Point, Vec<Vec<[f64; 3]>>) {
    let n = pole(loops, r);
    let at = [scale(n[0], r), scale(n[1], r)];
    (at, loops.iter().map(|l| l.iter().map(|p| flat(*p, n, r)).collect()).collect())
}

/// 立体射影の極の向き（長さ 1）: どの輪からも離れた候補の、初めのもの
pub fn pole(loops: &[Loop], r: f64) -> Point {
    let room = |pole: Point| {
        let l = size2(pole).sqrt();
        let at = [scale(pole[0], r / l), scale(pole[1], r / l)];
        loops.iter().flatten().map(|p| apart(*p, at)).fold(f64::INFINITY, f64::min) / r
    };
    let pole = POLES.into_iter().find(|p| room(*p) > 0.3).unwrap_or_else(|| POLES.into_iter().max_by(|a, b| room(*a).total_cmp(&room(*b))).unwrap_or(POLES[0]));
    let l = size2(pole).sqrt();
    [scale(pole[0], 1.0 / l), scale(pole[1], 1.0 / l)]
}

/// 半径 r の球面の点 p の、極 rn からの立体射影
pub fn flat(p: Point, n: Point, r: f64) -> [f64; 3] {
    // 極を (0, i) に回すユニタリの行列（向きを保つ）: w″ = i⟨p, n⟩、z″ = p·(n₂, −n₁)
    let turn = |p: Point| -> Point {
        let along = add(mul(p[0], conj(n[0])), mul(p[1], conj(n[1])));
        let side = sub(mul(p[0], n[1]), mul(p[1], n[0]));
        // 極が初めの候補なら、座標を変えない
        [mul(side, [0.0, -1.0]), mul(along, [0.0, 1.0])]
    };
    let q = turn(p);
    let k = r / (r - q[1][1]);
    [q[0][0] * k, q[0][1] * k, q[1][0] * k]
}

/// [`flat`] と同じ立体射影を、極と直交する 3 次元の空間（4 次元の中）の点のまま
pub fn leaned(p: Point, n: Point, r: f64) -> Point {
    let along = mul(p[0], conj(n[0]))[0] + mul(p[1], conj(n[1]))[0];
    let k = r / (r - along);
    [0, 1].map(|j| scale(sub(p[j], scale(n[j], along)), k))
}

/// 2 つの輪の絡み数。上を通る所だけ・下を通る所だけの 2 通りで数え、合わなければ None
pub fn linking(a: &[[f64; 3]], b: &[[f64; 3]]) -> Option<i64> {
    // 一般の向きから見る
    let look = |p: &[f64; 3]| {
        let (x, y, z) = (p[0], p[1], p[2]);
        let (c, s) = (0.7317_f64.cos(), 0.7317_f64.sin());
        let (x, y) = (c * x - s * y, s * x + c * y);
        let (c, s) = (0.4171_f64.cos(), 0.4171_f64.sin());
        [x, c * y - s * z, s * y + c * z]
    };
    let (a, b): (Vec<_>, Vec<_>) = (a.iter().map(look).collect(), b.iter().map(look).collect());
    let boxes = |l: &[[f64; 3]]| -> Vec<[f64; 4]> {
        (0..l.len()).map(|k| { let (p, q) = (l[k], l[(k + 1) % l.len()]); [p[0].min(q[0]), p[0].max(q[0]), p[1].min(q[1]), p[1].max(q[1])] }).collect()
    };
    let (ba, bb) = (boxes(&a), boxes(&b));
    let (mut over, mut under) = (0i64, 0i64);
    for i in 0..a.len() {
        let (p, q) = (a[i], a[(i + 1) % a.len()]);
        let u = [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
        for j in 0..b.len() {
            if ba[i][0] > bb[j][1] || ba[i][1] < bb[j][0] || ba[i][2] > bb[j][3] || ba[i][3] < bb[j][2] {
                continue;
            }
            let (s, t) = (b[j], b[(j + 1) % b.len()]);
            let v = [t[0] - s[0], t[1] - s[1], t[2] - s[2]];
            let cross = u[0] * v[1] - u[1] * v[0];
            if cross == 0.0 {
                continue;
            }
            let d = [s[0] - p[0], s[1] - p[1]];
            let (x, y) = ((d[0] * v[1] - d[1] * v[0]) / cross, (d[0] * u[1] - d[1] * u[0]) / cross);
            if !(0.0..1.0).contains(&x) || !(0.0..1.0).contains(&y) {
                continue;
            }
            // 上の線から下の線へ、反時計回りに回せば +1
            if p[2] + x * u[2] > s[2] + y * v[2] {
                over += if cross > 0.0 { 1 } else { -1 };
            } else {
                under += if cross < 0.0 { 1 } else { -1 };
            }
        }
    }
    (over == under).then_some(over)
}

/// 輪が、$z=0$ と $w=0$ のまわりを回る回数（軸を通るなら None）
pub fn windings(l: &Loop) -> [Option<i64>; 2] {
    [0, 1].map(|k| {
        let turns: Vec<f64> = (0..l.len()).map(|i| { let q = div(l[(i + 1) % l.len()][k], l[i][k]); q[1].atan2(q[0]) }).collect();
        // 軸のすぐ近くを通れば、1 歩の回りが大きくて決められない
        if turns.iter().any(|t| !(t.abs() < 1.0)) {
            return None;
        }
        let total: f64 = turns.iter().sum();
        Some((total / std::f64::consts::TAU).round() as i64)
    })
}

/// 平面の曲線 $F=0$ の、点 `start` を通る輪の長さと折れ線。`f` は値と勾配。輪にならずに `far` より離れれば None
pub fn ring(f: &dyn Fn([f64; 2]) -> (f64, [f64; 2]), start: [f64; 2], step: f64, far: f64, stop: &dyn Fn() -> bool) -> Option<(f64, Vec<[f64; 2]>)> {
    let fix = |mut p: [f64; 2]| -> Option<[f64; 2]> {
        for _ in 0..30 {
            let (v, g) = f(p);
            let gg = g[0] * g[0] + g[1] * g[1];
            if !(gg > 0.0) || !v.is_finite() {
                return None;
            }
            let d = [v * g[0] / gg, v * g[1] / gg];
            p = [p[0] - d[0], p[1] - d[1]];
            if d[0].hypot(d[1]) < 1e-15 * (p[0].hypot(p[1]) + step) {
                return Some(p);
            }
        }
        Some(p)
    };
    let along = |p: [f64; 2]| -> Option<[f64; 2]> {
        let g = f(p).1;
        let l = g[0].hypot(g[1]);
        (l > 0.0).then(|| [-g[1] / l, g[0] / l])
    };
    let start = fix(start)?;
    let first = along(start)?;
    let (mut p, mut v, mut h) = (start, first, step);
    let (mut out, mut length, mut tries) = (vec![start], 0.0, 0u64);
    // 弦の長さを、接線の回った角で弧の長さに直す
    let arc = |a: [f64; 2], b: [f64; 2], u: [f64; 2], v: [f64; 2]| {
        let half = (u[0] * v[1] - u[1] * v[0]).atan2(u[0] * v[0] + u[1] * v[1]).abs() / 2.0;
        (b[0] - a[0]).hypot(b[1] - a[1]) * if half > 1e-6 { half / half.sin() } else { 1.0 }
    };
    loop {
        tries += 1;
        if tries % 256 == 0 && stop() || h < 1e-7 * step {
            return None;
        }
        let ahead = [start[0] - p[0], start[1] - p[1]];
        let s = ahead[0] * v[0] + ahead[1] * v[1];
        if out.len() > 2 && s > 0.0 && ahead[0].hypot(ahead[1]) <= 1.2 * h && v[0] * first[0] + v[1] * first[1] > 0.9 {
            return Some((length + arc(p, start, v, first), out));
        }
        let go = |v: [f64; 2], h: f64| [p[0] + h * v[0], p[1] + h * v[1]];
        let next = along(go(v, h / 2.0)).and_then(|m| fix(go(m, h))).and_then(|q| Some((q, along(q)?)));
        match next {
            Some((q, w)) if w[0] * v[0] + w[1] * v[1] > (0.02_f64).cos() => {
                length += arc(p, q, v, w);
                out.push(q);
                (p, v) = (q, w);
                h = (h * 1.3).min(step);
            }
            _ => h /= 2.0,
        }
        if (p[0] - start[0]).hypot(p[1] - start[1]) > far {
            return None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(terms: &[(usize, usize, C)], r: f64) -> (Vec<Loop>, Vec<Vec<[f64; 3]>>) {
        let l = link(&Poly2::new(terms), r, &|| false).expect("たどれる");
        let p = projected(&l, r).1;
        (l, p)
    }

    fn gcd(a: usize, b: usize) -> usize {
        if b == 0 { a } else { gcd(b, a % b) }
    }

    #[test]
    fn torus_links() {
        // z^p + w^q = 0: 成分は gcd(p, q) 本、組ごとの絡み数は pq/gcd²
        for (p, q) in [(2, 3), (2, 2), (3, 3), (2, 4), (4, 6), (3, 5), (1, 2), (5, 5), (3, 2), (2, 7)] {
            for r in [1.0, 0.2, 2.5] {
                let (l, flat) = found(&[(p, 0, [1.0, 0.0]), (0, q, [1.0, 0.0])], r);
                let d = gcd(p, q);
                assert_eq!(l.len(), d, "{p},{q} r={r}");
                for a in 0..d {
                    assert_eq!(windings(&l[a]), [Some((q / d) as i64), Some((p / d) as i64)], "{p},{q}");
                    for b in 0..a {
                        assert_eq!(linking(&flat[a], &flat[b]), Some((p * q / d / d) as i64), "{p},{q} r={r}");
                        assert_eq!(linking(&flat[b], &flat[a]), Some((p * q / d / d) as i64));
                    }
                }
            }
        }
    }

    #[test]
    fn lines_through_the_pole_and_other_curves() {
        // zw = 0: 軸 2 本
        let (l, flat) = found(&[(1, 1, [1.0, 0.0])], 1.0);
        assert_eq!(l.len(), 2);
        assert_eq!(linking(&flat[0], &flat[1]), Some(1));
        // w(w − z²) = 0: 接する 2 本（交わりの重なり 2）
        let (l, flat) = found(&[(0, 2, [1.0, 0.0]), (2, 1, [-1.0, 0.0])], 0.7);
        assert_eq!(l.len(), 2);
        assert_eq!(linking(&flat[0], &flat[1]), Some(2));
        // w = 5 は球 r = 1 に当たらない
        assert_eq!(found(&[(0, 1, [1.0, 0.0]), (0, 0, [-5.0, 0.0])], 1.0).0.len(), 0);
        // w² = z²(z + 1) は、小さい球では 2 本、大きい球では 1 本
        let node = [(0, 2, [1.0, 0.0]), (3, 0, [-1.0, 0.0]), (2, 0, [-1.0, 0.0])];
        let (l, flat) = found(&node, 0.4);
        assert_eq!((l.len(), linking(&flat[0], &flat[1])), (2, Some(1)));
        assert_eq!(found(&node, 3.0).0.len(), 1);
    }

    #[test]
    fn every_point_is_on_both() {
        let f = Poly2::new(&[(2, 0, [1.0, 0.0]), (0, 3, [1.0, 0.0])]);
        for p in link(&f, 1.0, &|| false).unwrap().iter().flatten() {
            assert!(abs(f.at(*p).0) < 1e-10 && (size2(*p) - 1.0).abs() < 1e-10);
        }
    }

    #[test]
    fn lengths_of_rings() {
        let circle = |p: [f64; 2]| (p[0] * p[0] + p[1] * p[1] - 0.25, [2.0 * p[0], 2.0 * p[1]]);
        let (l, _) = ring(&circle, [0.5, 0.0], 0.01, 10.0, &|| false).unwrap();
        assert!((l - std::f64::consts::PI).abs() < 1e-6, "{l}");
        // 楕円 x² + 4y² = 1: 4E(3/4) = 4.844224110…
        let ellipse = |p: [f64; 2]| (p[0] * p[0] + 4.0 * p[1] * p[1] - 1.0, [2.0 * p[0], 8.0 * p[1]]);
        let (l, _) = ring(&ellipse, [1.0, 0.0], 0.01, 10.0, &|| false).unwrap();
        assert!((l - 4.844224110).abs() < 1e-6, "{l}");
        let line = |p: [f64; 2]| (p[1], [0.0, 1.0]);
        assert!(ring(&line, [0.0, 0.0], 0.01, 1.0, &|| false).is_none());
    }
}
