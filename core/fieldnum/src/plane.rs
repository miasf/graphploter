//! 平面の点の図形（文書 25 の FV12）: 凸包・三角形分割（ドロネー）・いちばん近い点の領分（ボロノイ）・最小全域木。
//!
//! - **どちら側か（[`orient`]）・円の中か（[`in_circle`]）は、いつも正しい符号**: 倍精度の計算の誤差の範囲で決まらないときは、
//!   座標（倍精度の数 = 分母が 2 の累乗の有理数）を桁の限りの無い整数にして決め直す。だから、格子の点（同じ円に 4 点）・一直線の点・
//!   ほぼ一直線の点でも、作りが壊れない
//! - 十進で書いた座標 (0.1, 0.3), (0.2, 0.6), (0.3, 0.9) は倍精度では一直線からわずかに外れる。書いたとおりに判定するため、
//!   先に全部の座標を同じ 10 の累乗倍して整数にする（[`tidy`]。整数に直せない座標が 1 つでもあれば、倍精度の値のまま）
//! - 三角形分割は点を 1 つずつ足す（[`Delaunay::step`]。途中で止めて続きから進められ、途中の状態も、足した点の正しい三角形分割）。
//!   足す順は、間引いた点から（全体の形が先に見える）、その中では近い点が続くように（[`order`]）

/// 点
pub type P2 = [f64; 2];

// ---------------------------------------------------------------------------
// 正しい符号の判定
// ---------------------------------------------------------------------------

/// 桁の限りの無い整数（大きさは小さい桁から 32 bit ずつ。0 は空）
#[derive(Clone, Debug, Default)]
struct Big {
    neg: bool,
    mag: Vec<u32>,
}

impl Big {
    /// m × 2^s
    fn shifted(neg: bool, m: u64, s: usize) -> Big {
        let mut mag = vec![0; s / 32];
        let wide = (m as u128) << (s % 32);
        mag.extend((0..4).map(|k| (wide >> (32 * k)) as u32));
        Big { neg, mag }.trimmed()
    }

    fn trimmed(mut self) -> Big {
        while self.mag.last() == Some(&0) {
            self.mag.pop();
        }
        self
    }

    fn sign(&self) -> i32 {
        if self.mag.is_empty() {
            0
        } else if self.neg {
            -1
        } else {
            1
        }
    }

    fn less(a: &[u32], b: &[u32]) -> bool {
        a.len() < b.len() || a.len() == b.len() && a.iter().rev().lt(b.iter().rev())
    }

    fn add(&self, o: &Big) -> Big {
        let (a, b) = if Big::less(&self.mag, &o.mag) { (o, self) } else { (self, o) };
        let mut mag = Vec::with_capacity(a.mag.len() + 1);
        let mut carry = 0i64;
        for (k, &x) in a.mag.iter().enumerate() {
            let y = b.mag.get(k).copied().unwrap_or(0) as i64;
            let v = x as i64 + if a.neg == b.neg { y } else { -y } + carry;
            mag.push(v as u32);
            carry = v >> 32;
        }
        mag.push(carry as u32);
        Big { neg: a.neg, mag }.trimmed()
    }

    fn sub(&self, o: &Big) -> Big {
        self.add(&Big { neg: !o.neg, mag: o.mag.clone() })
    }

    fn mul(&self, o: &Big) -> Big {
        let mut mag = vec![0u32; self.mag.len() + o.mag.len()];
        for (i, &x) in self.mag.iter().enumerate() {
            let mut carry = 0u64;
            for (j, &y) in o.mag.iter().enumerate() {
                let v = x as u64 * y as u64 + mag[i + j] as u64 + carry;
                mag[i + j] = v as u32;
                carry = v >> 32;
            }
            mag[i + o.mag.len()] = carry as u32;
        }
        Big { neg: self.neg != o.neg, mag }.trimmed()
    }
}

/// ± m × 2^e（m は奇数か 0）
fn parts(v: f64) -> (bool, u64, i32) {
    let bits = v.to_bits();
    let (e, f) = ((bits >> 52 & 0x7ff) as i32, bits & ((1 << 52) - 1));
    let (m, e) = if e == 0 { (f, -1074) } else { (f | 1 << 52, e - 1075) };
    let z = if m == 0 { 0 } else { m.trailing_zeros() };
    (v < 0.0, m >> z, e + z as i32)
}

/// 座標の全部を同じ 2 の累乗倍した整数（小さければ i128 の計算で済む）
enum Whole<const N: usize> {
    Small([i128; N]),
    Large(Box<[Big; N]>),
}

fn whole<const N: usize>(v: [f64; N], bits: i32) -> Whole<N> {
    let p = v.map(parts);
    let low = p.iter().filter(|p| p.1 != 0).map(|p| p.2).min().unwrap_or(0);
    if p.iter().all(|p| p.1 == 0 || p.2 - low + (64 - p.1.leading_zeros() as i32) <= bits) {
        return Whole::Small(p.map(|(neg, m, e)| if m == 0 { 0 } else { ((m as i128) << (e - low)) * if neg { -1 } else { 1 } }));
    }
    Whole::Large(Box::new(p.map(|(neg, m, e)| if m == 0 { Big::default() } else { Big::shifted(neg, m, (e - low) as usize) })))
}

const EPS: f64 = f64::EPSILON / 2.0;
/// 積が小さすぎて桁が落ちうる大きさ（これより小さければ、正確に決め直す）
const TINY: f64 = 1e-280;

/// 向き: a → b の左に c があれば 1、右なら −1、一直線なら 0
pub fn orient(a: P2, b: P2, c: P2) -> i32 {
    let l = (a[0] - c[0]) * (b[1] - c[1]);
    let r = (a[1] - c[1]) * (b[0] - c[0]);
    let det = l - r;
    let size = l.abs() + r.abs();
    if size > TINY && det.is_finite() && det.abs() > (3.0 + 16.0 * EPS) * EPS * size {
        return if det > 0.0 { 1 } else { -1 };
    }
    match whole([a[0], a[1], b[0], b[1], c[0], c[1]], 61) {
        Whole::Small([ax, ay, bx, by, cx, cy]) => ((ax - cx) * (by - cy) - (ay - cy) * (bx - cx)).signum() as i32,
        Whole::Large(v) => {
            let [ax, ay, bx, by, cx, cy] = *v;
            ax.sub(&cx).mul(&by.sub(&cy)).sub(&ay.sub(&cy).mul(&bx.sub(&cx))).sign()
        }
    }
}

/// 左回りの三角形 a b c の外接円の中に d があれば 1、外なら −1、円の上なら 0
pub fn in_circle(a: P2, b: P2, c: P2, d: P2) -> i32 {
    let [(ax, ay), (bx, by), (cx, cy)] = [a, b, c].map(|p| (p[0] - d[0], p[1] - d[1]));
    let (bc, cb) = (bx * cy, cx * by);
    let (ca, ac) = (cx * ay, ax * cy);
    let (ab, ba) = (ax * by, bx * ay);
    let [al, bl, cl] = [ax * ax + ay * ay, bx * bx + by * by, cx * cx + cy * cy];
    let det = al * (bc - cb) + bl * (ca - ac) + cl * (ab - ba);
    let size = al * (bc.abs() + cb.abs()) + bl * (ca.abs() + ac.abs()) + cl * (ab.abs() + ba.abs());
    if size > TINY && det.is_finite() && det.abs() > (10.0 + 96.0 * EPS) * EPS * size {
        return if det > 0.0 { 1 } else { -1 };
    }
    match whole([a[0], a[1], b[0], b[1], c[0], c[1], d[0], d[1]], 29) {
        Whole::Small([ax, ay, bx, by, cx, cy, dx, dy]) => {
            let [(ax, ay), (bx, by), (cx, cy)] = [(ax - dx, ay - dy), (bx - dx, by - dy), (cx - dx, cy - dy)];
            let l = |x: i128, y: i128| x * x + y * y;
            (l(ax, ay) * (bx * cy - cx * by) + l(bx, by) * (cx * ay - ax * cy) + l(cx, cy) * (ax * by - bx * ay)).signum() as i32
        }
        Whole::Large(v) => {
            let [ax, ay, bx, by, cx, cy, dx, dy] = *v;
            let [(ax, ay), (bx, by), (cx, cy)] = [(ax.sub(&dx), ay.sub(&dy)), (bx.sub(&dx), by.sub(&dy)), (cx.sub(&dx), cy.sub(&dy))];
            let l = |x: &Big, y: &Big| x.mul(x).add(&y.mul(y));
            let m = |ax: &Big, ay: &Big, bx: &Big, by: &Big| ax.mul(by).sub(&bx.mul(ay));
            l(&ax, &ay).mul(&m(&bx, &by, &cx, &cy)).add(&l(&bx, &by).mul(&m(&cx, &cy, &ax, &ay))).add(&l(&cx, &cy).mul(&m(&ax, &ay, &bx, &by))).sign()
        }
    }
}

/// 数を十進で書いた（いちばん短い）m × 10^e
fn decimal(v: f64) -> Option<(i64, i32)> {
    if v == 0.0 {
        return Some((0, 0));
    }
    let text = format!("{v:e}");
    let (m, e) = text.split_once('e')?;
    let e: i32 = e.parse().ok()?;
    let digits: String = m.chars().filter(|c| *c != '.').collect();
    let after = m.split_once('.').map_or(0, |(_, f)| f.len() as i32);
    Some((digits.parse().ok()?, e - after))
}

/// 判定に使う座標: 全部を同じ 10 の累乗倍して、倍精度で正確な整数にしたもの（直せなければ、もとのまま）。形も並びも変わらない
fn tidy(points: &[P2]) -> Vec<P2> {
    // −0 は 0 に
    let plain = || points.iter().map(|p| p.map(|v| v + 0.0)).collect();
    // 整数だけなら、そのままで正確
    if points.iter().flatten().all(|v| v.fract() == 0.0 && v.abs() < 9e15) {
        return plain();
    }
    let mut all = Vec::with_capacity(2 * points.len());
    let mut low = 0;
    for v in points.iter().flatten() {
        match decimal(*v) {
            // 16 桁を超える数は、書いた数でなく計算した数
            Some((m, e)) if m.abs() < 1_000_000_000_000_000 && e >= -30 => {
                low = low.min(e);
                all.push((m, e));
            }
            _ => return plain(),
        }
    }
    let scaled = all.iter().map(|&(m, e)| {
        let v = if m == 0 { 0 } else { 10i64.checked_pow((e - low) as u32)?.checked_mul(m)? };
        (v.abs() < 1 << 53).then_some(v as f64)
    });
    match scaled.collect::<Option<Vec<f64>>>() {
        Some(v) => v.chunks_exact(2).map(|p| [p[0], p[1]]).collect(),
        None => plain(),
    }
}

// ---------------------------------------------------------------------------
// 凸包
// ---------------------------------------------------------------------------

/// 凸包の頂点の番号（左回り。いちばん左の下から。辺の途中の点・重なった点は入れない）。
/// 点が無ければ空、全部が同じ点なら 1 個、全部が一直線なら両端の 2 個
pub fn hull(points: &[P2]) -> Vec<usize> {
    let p = tidy(points);
    let mut by: Vec<usize> = (0..p.len()).collect();
    by.sort_by(|&a, &b| p[a][0].total_cmp(&p[b][0]).then(p[a][1].total_cmp(&p[b][1])).then(a.cmp(&b)));
    by.dedup_by(|b, a| p[*a] == p[*b]);
    if by.len() < 3 {
        return by;
    }
    let mut out: Vec<usize> = Vec::new();
    // 下の縁を左から右へ、上の縁を右から左へ
    let mut half = |list: &mut dyn Iterator<Item = usize>| {
        let from = out.len();
        for k in list {
            while out.len() >= from + 2 && orient(p[out[out.len() - 2]], p[out[out.len() - 1]], p[k]) <= 0 {
                out.pop();
            }
            out.push(k);
        }
        out.pop();
    };
    half(&mut by.iter().copied());
    half(&mut by.iter().rev().copied());
    out
}

/// 多角形の面積（左回りなら正）
pub fn area(polygon: &[P2]) -> f64 {
    let Some(o) = polygon.first() else { return 0.0 };
    polygon.windows(2).map(|w| (w[0][0] - o[0]) * (w[1][1] - o[1]) - (w[0][1] - o[1]) * (w[1][0] - o[0])).sum::<f64>() / 2.0
}

/// 閉じた折れ線の長さ（2 点なら往復）
pub fn perimeter(polygon: &[P2]) -> f64 {
    (0..polygon.len()).map(|k| distance(polygon[k], polygon[(k + 1) % polygon.len()])).sum()
}

pub fn distance(a: P2, b: P2) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// 凸包の頂点 `hull` のうち、両隣とほとんど一直線（丸めの誤差ほどしか出っ張らない）ものの数
pub fn nearly_flat(points: &[P2], hull: &[usize]) -> usize {
    let p = tidy(points);
    let n = hull.len();
    let at = |k: usize| p[hull[k % n]];
    if n < 3 || p.iter().flatten().all(|v| v.fract() == 0.0) {
        return 0;
    }
    (0..n)
        .filter(|&k| {
            let (a, b, c) = (at(k + n - 1), at(k), at(k + 1));
            let twice = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            let size = [a, b, c].iter().flatten().fold(0.0f64, |m, v| m.max(v.abs()));
            twice.abs() <= 1e-14 * size * distance(a, c).max(distance(a, b))
        })
        .count()
}

// ---------------------------------------------------------------------------
// 三角形分割
// ---------------------------------------------------------------------------

/// 外（無限に遠い点）。外の辺 1 つずつに、この頂点を持つ三角形を置く
const FAR: u32 = u32::MAX;

/// ドロネー三角形分割。作った後 [`Delaunay::step`] を呼んで点を足す
#[derive(Debug, Clone, Default)]
pub struct Delaunay {
    /// 判定に使う座標（[`tidy`]）
    p: Vec<P2>,
    /// 足す順に並べた、違う点の番号（初めの 3 つは一直線でない）
    order: Vec<u32>,
    /// 足した数
    done: usize,
    /// 全部が一直線（か 2 点以下）
    flat: bool,
    /// 三角形の頂点（左回り）
    tri: Vec<[u32; 3]>,
    /// `near[t][e]`: 頂点 e の向かいの辺の、向こうの三角形
    near: Vec<[u32; 3]>,
    /// 近い三角形を探し始める所
    last: u32,
    /// 作業用: 三角形の印と、頂点から始まる新しい三角形
    mark: Vec<u32>,
    stamp: u32,
    start: Vec<u32>,
}

/// 点を足す順: 間引いた点の組（だんだん 2 倍に増える）の順に、組の中では平面を埋める曲線（ヒルベルト）の順
fn order(p: &[P2], ids: &mut [u32]) {
    let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    for q in ids.iter().map(|&k| p[k as usize]) {
        for c in 0..2 {
            lo[c] = lo[c].min(q[c]);
            hi[c] = hi[c].max(q[c]);
        }
    }
    // 半分にしてから引く（大きさが倍精度の端でも、無限大にならない）
    let size = (hi[0] / 2.0 - lo[0] / 2.0).max(hi[1] / 2.0 - lo[1] / 2.0);
    let n = ids.len() as u64;
    let rounds = 64 - (n / 64).leading_zeros();
    ids.sort_by_cached_key(|&k| {
        // 番号を混ぜた数の、下の桁の 0 の数が多い点ほど先
        let mut h = (k as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        h = (h ^ h >> 30).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        h ^= h >> 27;
        let round = rounds - h.trailing_zeros().min(rounds);
        let q = p[k as usize];
        let cell = |c: usize| (((q[c] / 2.0 - lo[c] / 2.0) / size * 65535.0) as u32).min(65535);
        (round, hilbert(cell(0), cell(1)), k)
    });
}

/// 65536 × 65536 の升目を通るヒルベルト曲線の上の位置
fn hilbert(mut x: u32, mut y: u32) -> u32 {
    let mut d = 0;
    let mut s = 1 << 15;
    while s > 0 {
        let (rx, ry) = ((x & s != 0) as u32, (y & s != 0) as u32);
        d += s * s * ((3 * rx) ^ ry);
        if ry == 0 {
            if rx == 1 {
                x = 65535 - x;
                y = 65535 - y;
            }
            std::mem::swap(&mut x, &mut y);
        }
        s >>= 1;
    }
    d
}

impl Delaunay {
    pub fn new(points: &[P2]) -> Delaunay {
        let p = tidy(points);
        let mut ids: Vec<u32> = (0..p.len() as u32).collect();
        ids.sort_by(|&a, &b| {
            let (u, v) = (p[a as usize], p[b as usize]);
            u[0].total_cmp(&v[0]).then(u[1].total_cmp(&v[1])).then(a.cmp(&b))
        });
        ids.dedup_by(|b, a| p[*a as usize] == p[*b as usize]);
        let at = |k: u32| p[k as usize];
        let corner = match ids.as_slice() {
            [a, .., b] => ids.iter().any(|&k| orient(at(*a), at(*b), at(k)) != 0),
            _ => false,
        };
        if corner {
            order(&p, &mut ids);
            let (a, b) = (ids[0], ids[1]);
            let k = (2..ids.len()).find(|&k| orient(at(a), at(b), at(ids[k])) != 0).unwrap_or(2);
            ids.swap(2, k);
        }
        // 一直線なら、端から順に並んだまま
        Delaunay { start: vec![0; p.len() + 1], p, order: ids, flat: !corner, ..Default::default() }
    }

    /// 点を `count` 個足す。全部を足し終えたら真
    pub fn step(&mut self, count: usize) -> bool {
        if self.flat {
            self.done = self.order.len();
            return true;
        }
        if self.done == 0 {
            let [a, mut b, mut c] = [self.order[0], self.order[1], self.order[2]];
            if orient(self.at(a), self.at(b), self.at(c)) < 0 {
                std::mem::swap(&mut b, &mut c);
            }
            // 0: 中の三角形、1〜3: その頂点の向かいの辺の外
            self.tri = vec![[a, b, c], [c, b, FAR], [a, c, FAR], [b, a, FAR]];
            self.near = vec![[1, 2, 3], [3, 2, 0], [1, 3, 0], [2, 1, 0]];
            self.mark = vec![0; 4];
            self.done = 3;
        }
        for _ in 0..count {
            let Some(&k) = self.order.get(self.done) else { return true };
            self.insert(k);
            self.done += 1;
        }
        self.done == self.order.len()
    }

    fn at(&self, k: u32) -> P2 {
        self.p[k as usize]
    }

    /// 三角形 t の外接円（外の三角形なら、辺の外側）に q が入っているか
    fn conflicts(&self, t: u32, q: P2) -> bool {
        let v = self.tri[t as usize];
        match v.iter().position(|&k| k == FAR) {
            None => in_circle(self.at(v[0]), self.at(v[1]), self.at(v[2]), q) > 0,
            Some(k) => {
                let (a, b) = (self.at(v[(k + 1) % 3]), self.at(v[(k + 2) % 3]));
                match orient(a, b, q) {
                    0 => {
                        let c = if a[0] != b[0] { 0 } else { 1 };
                        a[c].min(b[c]) < q[c] && q[c] < a[c].max(b[c])
                    }
                    s => s > 0,
                }
            }
        }
    }

    /// q を含む三角形（外なら、q が外側に見える辺の、外の三角形）
    fn locate(&self, q: P2) -> u32 {
        let mut t = self.last;
        if let Some(k) = self.tri[t as usize].iter().position(|&k| k == FAR) {
            t = self.near[t as usize][k];
        }
        'walk: loop {
            let v = self.tri[t as usize];
            if v.contains(&FAR) {
                return t;
            }
            for e in 0..3 {
                if orient(self.at(v[(e + 1) % 3]), self.at(v[(e + 2) % 3]), q) < 0 {
                    t = self.near[t as usize][e];
                    continue 'walk;
                }
            }
            return t;
        }
    }

    /// 点を 1 つ足す: 外接円に点が入る三角形を全部外して、空いた所の縁から点へ三角形を張る
    fn insert(&mut self, k: u32) {
        let q = self.at(k);
        self.stamp += 1;
        let first = self.locate(q);
        self.mark[first as usize] = self.stamp;
        let mut gone = vec![first];
        // 縁の辺（始まり, 終わり, 向こうの三角形）
        let mut rim: Vec<(u32, u32, u32)> = Vec::new();
        let mut i = 0;
        while i < gone.len() {
            let t = gone[i] as usize;
            i += 1;
            for e in 0..3 {
                let o = self.near[t][e];
                if self.mark[o as usize] == self.stamp {
                    continue;
                }
                if self.conflicts(o, q) {
                    self.mark[o as usize] = self.stamp;
                    gone.push(o);
                } else {
                    rim.push((self.tri[t][(e + 1) % 3], self.tri[t][(e + 2) % 3], o));
                }
            }
        }
        let far = self.p.len();
        let slot = |v: u32| if v == FAR { far } else { v as usize };
        let mut made = Vec::with_capacity(rim.len());
        for (i, &(u, v, o)) in rim.iter().enumerate() {
            let t = gone.get(i).copied().unwrap_or_else(|| {
                self.tri.push([0; 3]);
                self.near.push([0; 3]);
                self.mark.push(0);
                self.tri.len() as u32 - 1
            });
            self.tri[t as usize] = [u, v, k];
            self.near[t as usize][2] = o;
            let w = self.tri[o as usize];
            if let Some(e) = (0..3).find(|&e| w[(e + 1) % 3] == v && w[(e + 2) % 3] == u) {
                self.near[o as usize][e] = t;
            }
            self.start[slot(u)] = t;
            made.push(t);
        }
        for &t in &made {
            let next = self.start[slot(self.tri[t as usize][1])];
            self.near[t as usize][0] = next;
            self.near[next as usize][1] = t;
        }
        self.last = made[0];
    }

    /// 全部の点を足し終えたか
    pub fn finished(&self) -> bool {
        self.done == self.order.len()
    }

    /// 違う点の数（重なった点は 1 つに数える）
    pub fn distinct(&self) -> usize {
        self.order.len()
    }

    /// 足した点の番号（重なった点は、初めの番号だけ）
    pub fn sites(&self) -> &[u32] {
        &self.order[..self.done]
    }

    /// 全部の点が一直線に並ぶか（2 点以下も）。三角形は無い
    pub fn is_flat(&self) -> bool {
        self.flat
    }

    /// 三角形の頂点の番号（左回り）
    pub fn triangles(&self) -> Vec<[u32; 3]> {
        self.tri.iter().filter(|t| !t.contains(&FAR)).copied().collect()
    }

    /// 外の辺の数（= 外の縁の上の点の数。辺の途中の点も数える）
    pub fn rim(&self) -> usize {
        self.tri.iter().filter(|t| t.contains(&FAR)).count()
    }

    /// 点ごとに、外の縁の上か（領分が限りなく広がる点。一直線なら全部）
    pub fn outer(&self) -> Vec<bool> {
        let mut out = vec![false; self.p.len()];
        if self.flat {
            self.sites().iter().for_each(|&k| out[k as usize] = true);
        }
        for v in self.tri.iter().filter(|t| t.contains(&FAR)) {
            v.iter().filter(|k| **k != FAR).for_each(|&k| out[k as usize] = true);
        }
        out
    }

    /// 辺（小さい番号, 大きい番号）。一直線なら、隣どうし
    pub fn edges(&self) -> Vec<[u32; 2]> {
        if self.flat {
            return self.sites().windows(2).map(|w| [w[0].min(w[1]), w[0].max(w[1])]).collect();
        }
        let mut out = Vec::with_capacity(3 * self.done);
        for (t, v) in self.tri.iter().enumerate() {
            for e in 0..3 {
                let (a, b) = (v[(e + 1) % 3], v[(e + 2) % 3]);
                if a != FAR && b != FAR && (t as u32) < self.near[t][e] {
                    out.push([a.min(b), a.max(b)]);
                }
            }
        }
        out
    }

    /// 点ごとの、辺で結ばれた点（足していない点・重なった点は空）
    pub fn neighbors(&self) -> Vec<Vec<u32>> {
        let mut out = vec![Vec::new(); self.p.len()];
        for [a, b] in self.edges() {
            out[a as usize].push(b);
            out[b as usize].push(a);
        }
        out
    }

    /// 同じ円の上に、ほかの点を中に含まない 4 点以上があるか（あれば、三角形分割は 1 通りでない）
    pub fn tied(&self) -> bool {
        self.tri.iter().enumerate().any(|(t, v)| {
            !v.contains(&FAR)
                && (0..3).any(|e| {
                    let o = self.near[t][e];
                    let w = self.tri[o as usize];
                    let apex = w.iter().find(|k| !v.contains(k));
                    (t as u32) < o && !w.contains(&FAR) && apex.is_some_and(|&k| in_circle(self.at(v[0]), self.at(v[1]), self.at(v[2]), self.at(k)) == 0)
                })
        })
    }
}

/// 外接円の中心と半径（一直線なら有限でない数）
pub fn circumcircle(a: P2, b: P2, c: P2) -> (P2, f64) {
    let ([bx, by], [cx, cy]) = ([b[0] - a[0], b[1] - a[1]], [c[0] - a[0], c[1] - a[1]]);
    let d = 2.0 * (bx * cy - by * cx);
    let (bl, cl) = (bx * bx + by * by, cx * cx + cy * cy);
    let (x, y) = ((cy * bl - by * cl) / d, (bx * cl - cx * bl) / d);
    ([a[0] + x, a[1] + y], x.hypot(y))
}

/// 最小全域木（全部の点をつなぐ、長さの合計がいちばん短い辺）。`edges` は三角形分割の辺（最小全域木はその中にある）
pub fn spanning_tree(points: &[P2], edges: &[[u32; 2]]) -> Vec<[u32; 2]> {
    fn root(up: &mut [u32], mut k: u32) -> u32 {
        while up[k as usize] != k {
            up[k as usize] = up[up[k as usize] as usize];
            k = up[k as usize];
        }
        k
    }
    let mut by: Vec<(f64, [u32; 2])> = edges.iter().map(|&[a, b]| (distance(points[a as usize], points[b as usize]), [a, b])).collect();
    by.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut up: Vec<u32> = (0..points.len() as u32).collect();
    let mut out = Vec::new();
    for (_, [a, b]) in by {
        let (u, v) = (root(&mut up, a), root(&mut up, b));
        if u != v {
            up[u as usize] = v;
            out.push([a, b]);
        }
    }
    out
}

// ---------------------------------------------------------------------------
// いちばん近い点の領分
// ---------------------------------------------------------------------------

/// 領分の縁の頂点 1 つ
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Corner {
    pub at: P2,
    /// この頂点から次の頂点までの辺の、向こう側の点（枠の辺なら `None`）
    pub beyond: Option<u32>,
}

/// 点 `site` の領分（`site` までの距離がいちばん小さい所）を、枠 `[左, 右, 下, 上]` で切った凸な多角形（左回り。枠に入らなければ空）。
/// `near` は三角形分割で結ばれた点（境目を作るのはこの点だけ）
pub fn cell(points: &[P2], site: u32, near: &[u32], frame: [f64; 4]) -> Vec<Corner> {
    let o = points[site as usize];
    // 点を原点にした座標で切る（遠くを拡大していても桁が残る）
    let [l, r, b, t] = [frame[0] - o[0], frame[1] - o[0], frame[2] - o[1], frame[3] - o[1]];
    let mut now: Vec<Corner> = [[l, b], [r, b], [r, t], [l, t]].iter().map(|&at| Corner { at, beyond: None }).collect();
    let mut next = Vec::new();
    for &k in near {
        let q = points[k as usize];
        let d = [q[0] - o[0], q[1] - o[1]];
        // 2 点の真ん中の線 x・d = |d|²/2 の、こちら側を残す
        let half = (d[0] * d[0] + d[1] * d[1]) / 2.0;
        let over = |p: P2| p[0] * d[0] + p[1] * d[1] - half;
        next.clear();
        for i in 0..now.len() {
            let (p, q) = (now[i], now[(i + 1) % now.len()]);
            let (u, v) = (over(p.at), over(q.at));
            let cut = || {
                let s = u / (u - v);
                [p.at[0] + s * (q.at[0] - p.at[0]), p.at[1] + s * (q.at[1] - p.at[1])]
            };
            if u < 0.0 {
                next.push(p);
                if v > 0.0 {
                    next.push(Corner { at: cut(), beyond: Some(k) });
                }
            } else if u == 0.0 {
                // ちょうど線の上の頂点: 次が外なら、ここから先の縁は線
                next.push(if v > 0.0 { Corner { beyond: Some(k), ..p } } else { p });
            } else if v < 0.0 {
                next.push(Corner { at: cut(), beyond: p.beyond });
            }
        }
        std::mem::swap(&mut now, &mut next);
    }
    // 枠の縁に触れるだけの、幅の無いものは無いのと同じ
    if now.len() < 3 {
        return Vec::new();
    }
    now.iter().map(|c| Corner { at: [c.at[0] + o[0], c.at[1] + o[1]], ..*c }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 0〜1 の乱数（種と番号から。splitmix64 の混ぜ方）
    fn unit(seed: u64, k: u64) -> f64 {
        let mut h = (seed << 32 | k).wrapping_add(1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        h = (h ^ h >> 30).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        h = (h ^ h >> 27).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((h ^ h >> 31) >> 11) as f64 / (1u64 << 53) as f64
    }

    fn random(n: usize, seed: u64) -> Vec<P2> {
        (0..n as u64).map(|k| [unit(seed, 2 * k), unit(seed, 2 * k + 1)]).collect()
    }

    fn grid(n: usize, step: f64) -> Vec<P2> {
        (0..n * n).map(|k| [(k % n) as f64 * step, (k / n) as f64 * step]).collect()
    }

    fn built(p: &[P2]) -> Delaunay {
        let mut d = Delaunay::new(p);
        while !d.step(7) {}
        assert!(d.finished());
        d
    }

    /// 三角形分割の決まりを全部確かめる: 左回り・外接円の中にほかの点が無い・オイラーの式・隣が互いを指す・面積の和が凸包
    fn check(p: &[P2]) -> Delaunay {
        let d = built(p);
        let q = tidy(p);
        let t = d.triangles();
        for (k, v) in d.tri.iter().enumerate() {
            for e in 0..3 {
                let o = d.near[k][e] as usize;
                let w = d.tri[o];
                assert!((0..3).any(|f| d.near[o][f] as usize == k && w[(f + 1) % 3] == v[(e + 2) % 3] && w[(f + 2) % 3] == v[(e + 1) % 3]));
            }
        }
        for v in &t {
            let [a, b, c] = v.map(|k| q[k as usize]);
            assert_eq!(orient(a, b, c), 1);
            if p.len() <= 400 {
                assert!(q.iter().all(|&x| in_circle(a, b, c, x) <= 0));
            }
        }
        if d.is_flat() {
            assert!(t.is_empty());
        } else {
            let (n, h) = (d.distinct(), d.rim());
            assert_eq!(t.len(), 2 * n - 2 - h);
            assert_eq!(d.edges().len(), 3 * n - 3 - h);
            let sum: f64 = t.iter().map(|v| area(&v.map(|k| q[k as usize]))).sum();
            let whole = area(&hull(p).iter().map(|&k| q[k]).collect::<Vec<_>>());
            // ほぼ一直線のときは、面積そのものが丸めの大きさ
            let size = q.iter().flatten().fold(0.0f64, |m, v| m.max(v.abs()));
            assert!((sum - whole).abs() <= 1e-9 * whole.abs() + 1e-15 * n as f64 * size * size, "{sum} {whole}");
        }
        d
    }

    #[test]
    fn signs_are_right_even_when_rounding_hides_them() {
        assert_eq!(orient([0.0, 0.0], [1.0, 0.0], [0.0, 1.0]), 1);
        assert_eq!(orient([0.0, 0.0], [1.0, 0.0], [2.0, -1.0]), -1);
        assert_eq!(orient([0.0, 0.0], [1.0, 1.0], [3.0, 3.0]), 0);
        // 対角線から 1 目盛りだけ外れた点（倍精度の引き算では、一直線に見える）
        let up = f64::from_bits(0.5f64.to_bits() + 1);
        assert_eq!(orient([12.0, 12.0], [24.0, 24.0], [0.5, up]), 1);
        assert_eq!(orient([12.0, 12.0], [24.0, 24.0], [up, 0.5]), -1);
        assert_eq!(orient([12.0, 12.0], [24.0, 24.0], [up, up]), 0);
        // 積が 0 に落ちる・無限大になる大きさ
        assert_eq!(orient([0.0, 0.0], [1e-300, 0.0], [0.0, 1e-300]), 1);
        assert_eq!(orient([0.0, 0.0], [1e300, 0.0], [0.0, 1e300]), 1);
        assert_eq!(orient([0.0, 0.0], [1e-320, 1e-320], [1e300, 1e300]), 0);
        // 単位正方形の 4 点は同じ円の上
        let [a, b, c] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]];
        assert_eq!(in_circle(a, b, c, [0.0, 1.0]), 0);
        assert_eq!(in_circle(a, b, c, [0.0, f64::from_bits(1f64.to_bits() - 1)]), 1);
        assert_eq!(in_circle(a, b, c, [0.0, f64::from_bits(1f64.to_bits() + 1)]), -1);
        assert_eq!(in_circle([0.0, 0.0], [1e-200, 0.0], [1e-200, 1e-200], [0.0, 1e-200]), 0);
        assert_eq!(in_circle([0.0, 0.0], [1e-200, 0.0], [1e-200, 1e-200], [0.0, 0.9e-200]), 1);
        // 半径 5・65 の円の上の格子の点（左回り）
        assert_eq!(in_circle([5.0, 0.0], [3.0, 4.0], [-4.0, 3.0], [0.0, -5.0]), 0);
        assert_eq!(in_circle([63.0, 16.0], [-33.0, 56.0], [-60.0, -25.0], [16.0, -63.0]), 0);
    }

    #[test]
    fn long_integers_agree_with_i128() {
        for k in 0..2000 {
            let v: Vec<f64> = (0..8).map(|j| (unit(7, 8 * k + j) * 9.0).floor() - 4.0).collect();
            let at = |i: usize| [v[2 * i], v[2 * i + 1]];
            // 遠くへずらした同じ形（引き算は正確。i128 には入らない大きさなので、長い整数の道を通る）
            let far = |i: usize| at(i).map(|x| x + 2f64.powi(50));
            let turned = orient(at(0), at(1), at(2));
            assert_eq!(turned, orient(far(0), far(1), far(2)));
            let b: Vec<Big> = v.iter().map(|x| Big::shifted(*x < 0.0, x.abs() as u64, 70)).collect();
            let minus = |i: usize, j: usize| b[i].sub(&b[j]);
            assert_eq!(turned, minus(0, 4).mul(&minus(3, 5)).sub(&minus(1, 5).mul(&minus(2, 4))).sign());
            assert_eq!(in_circle(at(0), at(1), at(2), at(3)), in_circle(far(0), far(1), far(2), far(3)));
        }
        // 桁上がり・桁下がり: (2^96 − 1)(2^96 + 1) = 2^192 − 1
        let one = Big::shifted(false, 1, 0);
        let p = Big::shifted(false, 1, 96);
        let q = p.sub(&one).mul(&p.add(&one));
        assert_eq!(q.sub(&Big::shifted(false, 1, 192)).add(&one).sign(), 0);
        assert_eq!(one.sub(&p).sign(), -1);
    }

    #[test]
    fn hull_of_small_sets() {
        assert_eq!(hull(&[]), [0usize; 0]);
        assert_eq!(hull(&[[2.0, 3.0]]), [0]);
        assert_eq!(hull(&[[2.0, 3.0], [2.0, 3.0]]), [0]);
        assert_eq!(hull(&[[2.0, 3.0], [0.0, 1.0]]), [1, 0]);
        // 一直線: 両端だけ
        assert_eq!(hull(&[[1.0, 1.0], [0.0, 0.0], [3.0, 3.0], [2.0, 2.0]]), [1, 2]);
        // 十進で書いた一直線（倍精度では、0.9 は 0.3 の 3 倍でない）
        assert_eq!(hull(&[[0.1, 0.3], [0.2, 0.6], [0.3, 0.9]]), [0, 2]);
        // 正方形と、中の点・辺の途中の点・重なった点
        let p = [[0.0, 0.0], [2.0, 0.0], [1.0, 1.0], [2.0, 2.0], [0.0, 2.0], [1.0, 0.0], [2.0, 2.0]];
        assert_eq!(hull(&p), [0, 1, 3, 4]);
        let q: Vec<P2> = hull(&p).iter().map(|&k| p[k]).collect();
        assert_eq!((area(&q), perimeter(&q)), (4.0, 8.0));
    }

    #[test]
    fn every_point_is_inside_the_hull() {
        for seed in 0..20 {
            let p = random(50, seed);
            let h = hull(&p);
            for k in 0..h.len() {
                assert!(p.iter().all(|&q| orient(p[h[k]], p[h[(k + 1) % h.len()]], q) >= 0));
            }
            assert_eq!(nearly_flat(&p, &h), 0);
        }
        // 1/3 と 1/7 の倍数の一直線は、丸めの分だけ折れる
        let p: Vec<P2> = (0..9).map(|k| [k as f64 / 3.0, k as f64 / 7.0]).collect();
        let h = hull(&p);
        assert!(h.len() > 2 && nearly_flat(&p, &h) > 0);
    }

    #[test]
    fn degenerate_points_do_not_break_it() {
        for p in [vec![], vec![[1.0, 2.0]], vec![[1.0, 2.0]; 5], vec![[0.0, 0.0], [1.0, 0.0]]] {
            let d = check(&p);
            assert!(d.is_flat() && d.edges().len() + 1 == d.distinct().max(1));
        }
        // 一直線の点: 隣どうしだけがつながる
        let d = check(&[[2.0, 2.0], [0.0, 0.0], [3.0, 3.0], [1.0, 1.0]]);
        assert_eq!(d.edges(), [[1, 3], [0, 3], [0, 2]]);
        // 一直線の 30 点と 1 点: 扇（辺の途中の点も頂点になる）
        let mut p: Vec<P2> = (0..30).map(|k| [k as f64, 0.0]).collect();
        p.push([7.0, 5.0]);
        assert_eq!(check(&p).triangles().len(), 29);
        // 重なった点は 1 つに数える
        let d = check(&[[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 0.0], [0.0, -0.0]]);
        assert_eq!((d.distinct(), d.triangles().len()), (3, 1));
        // 単位正方形: 三角形 2 つで、斜めの向きは決まらない
        let d = check(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
        assert!(d.triangles().len() == 2 && d.tied());
        assert!(!check(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.1], [0.0, 1.0]]).tied());
    }

    #[test]
    fn lattices_and_circles() {
        for power in ["", "e-1", "e-9", "e9"] {
            // 書いたとおりの十進の数（0.1 の 3 倍は 0.3。0.30000000000000004 でなく）
            let p: Vec<P2> = grid(20, 1.0).iter().map(|p| p.map(|v| format!("{v}{power}").parse().unwrap())).collect();
            let d = check(&p);
            // 19 × 19 の升が 2 つずつ
            assert_eq!((d.triangles().len(), d.rim(), d.tied()), (722, 76, true), "{power}");
        }
        // 計算した格子（わずかにずれている）
        check(&grid(20, 1.0 / 3.0));
        // 円の上の点（ほぼ同じ円）と、中心
        let mut p: Vec<P2> = (0..100).map(|k| (k as f64 * 0.0628).sin_cos().into()).collect();
        check(&p);
        p.push([0.0, 0.0]);
        check(&p);
        // ほぼ一直線・倍精度の目盛りの上の格子
        let p: Vec<P2> = (0..200).map(|k| [k as f64 / 3.0, k as f64 / 7.0]).collect();
        check(&p);
        let p: Vec<P2> = grid(10, f64::EPSILON).iter().map(|p| p.map(|v| 0.5 + v)).collect();
        assert_eq!(check(&p).triangles().len(), 162);
    }

    #[test]
    fn random_points_follow_euler() {
        for (n, seed) in [(4, 1), (10, 2), (50, 3), (200, 4), (400, 5), (10_000, 6)] {
            assert!(!check(&random(n, seed)).tied());
        }
        // 途中の状態も、足した点の三角形分割
        let p = random(300, 9);
        let mut d = Delaunay::new(&p);
        assert!(!d.step(100));
        let q: Vec<P2> = d.sites().iter().map(|&k| p[k as usize]).collect();
        assert_eq!(q.len(), 103);
        assert_eq!(built(&q).triangles().len(), d.triangles().len());
    }

    #[test]
    fn circles_and_trees() {
        // 辺が 3・4・5 の直角三角形
        assert_eq!(circumcircle([0.0, 0.0], [4.0, 0.0], [0.0, 3.0]), ([2.0, 1.5], 2.5));
        // 点 5 つ: 手で選んだ木
        let p = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [3.0, 1.0], [4.0, 3.0]];
        let mut t = spanning_tree(&p, &built(&p).edges());
        t.sort_unstable();
        assert_eq!(t, [[0, 1], [1, 2], [2, 3], [3, 4]]);
        // 全部の組から選んだ木と同じ長さ
        let p = random(60, 3);
        let all: Vec<[u32; 2]> = (0..60).flat_map(|a| (a + 1..60).map(move |b| [a, b])).collect();
        let sum = |t: Vec<[u32; 2]>| t.iter().map(|&[a, b]| distance(p[a as usize], p[b as usize])).sum::<f64>();
        let own = spanning_tree(&p, &built(&p).edges());
        assert_eq!(own.len(), 59);
        assert!((sum(own) - sum(spanning_tree(&p, &all))).abs() < 1e-12);
    }

    #[test]
    fn cells_fill_the_frame() {
        let frame = [-1.0, 2.0, -1.0, 2.0];
        let at = |c: &[Corner]| c.iter().map(|c| c.at).collect::<Vec<_>>();
        // 1 点: 枠の全部。2 点: 真ん中で半分ずつ
        assert!((area(&at(&cell(&[[0.3, 0.4]], 0, &[], frame))) - 9.0).abs() < 1e-12);
        let p = [[0.0, 0.0], [1.0, 0.0]];
        let c = cell(&p, 0, &[1], frame);
        assert_eq!(at(&c), [[-1.0, -1.0], [0.5, -1.0], [0.5, 2.0], [-1.0, 2.0]]);
        assert_eq!(c.iter().map(|c| c.beyond).collect::<Vec<_>>(), [None, Some(1), None, None]);
        // 枠の外の領分は空
        assert!(cell(&[[0.0, 0.0], [50.0, 0.0]], 1, &[0], frame).is_empty());
        let lines: Vec<P2> = (0..9).map(|k| [k as f64 * 0.1, k as f64 * 0.2]).collect();
        for p in [random(300, 11), grid(5, 0.25), lines] {
            let d = built(&p);
            let near = d.neighbors();
            let mut total = 0.0;
            for &s in d.sites() {
                let c = cell(&p, s, &near[s as usize], frame);
                total += area(&at(&c));
                for i in 0..c.len() {
                    let m = [0, 1].map(|j| (c[i].at[j] + c[(i + 1) % c.len()].at[j]) / 2.0);
                    let own = distance(m, p[s as usize]);
                    // 境目は 2 点から等しい距離で、どの点もそれより近くない
                    if let Some(o) = c[i].beyond {
                        assert!((own - distance(m, p[o as usize])).abs() < 1e-12);
                    }
                    assert!(p.iter().all(|&q| distance(m, q) >= own - 1e-12));
                }
            }
            assert!((total - 9.0).abs() < 1e-9, "{total}");
        }
    }

    /// 1 万点の時間を測る: `cargo test --release -- --ignored --nocapture ten_thousand`
    #[test]
    #[ignore = "時間だけを測る"]
    fn ten_thousand_points() {
        let round: Vec<P2> = (0..10_000).map(|k| (k as f64 * 6.28e-4).sin_cos().into()).collect();
        for (name, p) in [("乱数 1 万", random(10_000, 1)), ("整数の格子 1 万", grid(100, 1.0)), ("1/3 の格子 1 万", grid(100, 1.0 / 3.0)), ("円の上 1 万", round), ("乱数 100 万", random(1_000_000, 1))] {
            let t = std::time::Instant::now();
            let h = hull(&p).len();
            let a = t.elapsed();
            let mut d = Delaunay::new(&p);
            d.step(usize::MAX);
            let b = t.elapsed() - a;
            let near = d.neighbors();
            let c: usize = d.sites().iter().map(|&s| cell(&p, s, &near[s as usize], [0.0, 1.0, 0.0, 1.0]).len()).sum();
            println!("{name}: 凸包 {a:?}（{h}）・分割 {b:?}（{}）・領分 {:?}（{c}）", d.triangles().len(), t.elapsed() - a - b);
        }
    }
}
