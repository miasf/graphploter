//! 点の写像 $F(P_1,\dots,P_k)$ の補助線を、**写像の性質だけ**から決める（文書 33 の TS5）。
//!
//! 書き方は見ない。$F$ を箱として、引数の点をずらして計算し、どの点についても成り立つ性質を探す。だから、専用の名前 `mid(A,B)`・
//! 自作の $M(A,B)=\frac{A+B}2$・成分で書いた定義は、同じ $F$ なら必ず同じ線になる。
//!
//! 1. 1 次の写像 $F=\sum w_iP_i$（重みが数）: 重みの和が 1 なら、線分・三角形（頂点から向かいの辺への線つき）・平行四辺形・多角形。
//!    1 でなければ、残りの重みを原点に持たせる（$A+B$ は $O$ を頂点にした平行四辺形）
//! 2. 1 次で重みが行列: 1 点の周りの回転と拡大。ほかは、もとの点から結ぶ
//! 3. 1 次でない写像: 垂線の足・線対称・外心・垂心・内心・2 直線の交点・直線の上の点。足りない点に原点を足したものも
//!    （射影 $\frac{u\cdot v}{v\cdot v}v$ は、$u$ から直線 $Ov$ への垂線の足）

use crate::scene::P3;

/// 線の端
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum End {
    /// 引数の点の番号
    In(usize),
    /// 写した点
    Out,
    Origin,
    At(P3),
}

/// 見つけた図形
#[derive(Debug, Clone, Default)]
pub struct Found {
    /// 図形の辺
    pub links: Vec<(End, End)>,
    /// うすい補助線（中線・延長・半径）
    pub faint: Vec<(End, End)>,
    /// 円と角の弧（点の列）
    pub paths: Vec<Vec<P3>>,
    /// 直角の印: 角と、2 つの向き
    pub right: Vec<(P3, P3, P3)>,
}

/// 点の写像（値の無い所は None）
pub type Map<'a> = &'a dyn Fn(&[P3]) -> Option<P3>;

pub fn add(a: P3, b: P3) -> P3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn mul(k: f64, a: P3) -> P3 {
    [k * a[0], k * a[1], k * a[2]]
}

pub fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn len(a: P3) -> f64 {
    dot(a, a).sqrt()
}

fn cross(a: P3, b: P3) -> P3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// 直線 ab の上の、p からの垂線の足（a = b なら a）
fn foot(p: P3, a: P3, b: P3) -> P3 {
    let d = sub(b, a);
    let n = dot(d, d);
    if n > 0.0 { add(a, mul(dot(sub(p, a), d) / n, d)) } else { a }
}

/// p が直線 ab の上にあるか（`size` は図の大きさ）
fn on_line(p: P3, a: P3, b: P3, size: f64) -> bool {
    len(sub(b, a)) > 1e-6 * size && len(sub(p, foot(p, a, b))) <= 1e-6 * size
}

/// 決まった並びの、−1〜1 の数（毎回同じ）
fn jitter(k: usize) -> f64 {
    let v = (k as f64 + 1.0) * 0.754_877_666_246_692_7;
    2.0 * (v - v.floor()) - 1.0
}

const ZERO: P3 = [0.0; 3];

struct Probe<'a> {
    f: Map<'a>,
    /// 成分の数（2 か 3）
    dims: usize,
    at: &'a [P3],
    /// 点をずらす大きさ
    size: f64,
    /// いちばん遠い点の、原点からの距離
    far: f64,
}

impl Probe<'_> {
    /// 引数の点を、点ごとに違う向きへずらした組
    fn moved(&self, round: usize) -> Vec<P3> {
        let each = |i: usize, c: usize| if c < self.dims { self.size * jitter(17 * round + 5 * i + 3 * c + round * i) } else { 0.0 };
        self.at.iter().enumerate().map(|(i, p)| add(*p, [each(i, 0), each(i, 1), each(i, 2)])).collect()
    }

    fn close(&self, a: P3, b: P3) -> bool {
        len(sub(a, b)) <= 1e-7 * (self.size + self.far + len(a) + len(b))
    }
}

/// 1 次の写像 $F=c+\sum W_iP_i$（$W_i$ は列の並び）
struct Linear {
    c: P3,
    w: Vec<[P3; 3]>,
}

fn linear(p: &Probe) -> Option<Linear> {
    let base = p.moved(0);
    let at = (p.f)(&base)?;
    let mut w = Vec::new();
    for i in 0..base.len() {
        let mut cols = [ZERO; 3];
        for (c, col) in cols.iter_mut().enumerate().take(p.dims) {
            let mut q = base.clone();
            q[i][c] += p.size;
            *col = mul(1.0 / p.size, sub((p.f)(&q)?, at));
        }
        w.push(cols);
    }
    let sum = |q: &[P3]| q.iter().zip(&w).fold(ZERO, |s, (p, m)| add(s, (0..3).fold(ZERO, |t, c| add(t, mul(p[c], m[c])))));
    let c = sub(at, sum(&base));
    for round in 1..4 {
        let q = p.moved(round);
        if !p.close((p.f)(&q)?, add(c, sum(&q))) {
            return None;
        }
    }
    Some(Linear { c, w })
}

/// 丸めの誤差のある重みを、近い整数に
fn snap(v: f64) -> f64 {
    if (v - v.round()).abs() < 1e-7 { v.round() } else { v }
}

/// 写像の補助線。`at` は引数の点、`out` はその値
pub fn recognize(f: Map, dims: usize, at: &[P3], out: P3) -> Found {
    let mut found = Found::default();
    if at.is_empty() {
        return found;
    }
    let wide = at.iter().map(|p| len(sub(*p, at[0]))).fold(0.0, f64::max);
    let p = Probe { f, dims, at, size: 1.0 + wide, far: at.iter().map(|p| len(*p)).fold(0.0, f64::max) };
    match linear(&p) {
        Some(l) => straight(&p, &l, out, &mut found),
        None => curved(&p, out, &mut found),
    }
    found
}

// ---------------------------------------------------------------------------
// 1 次の写像
// ---------------------------------------------------------------------------

fn straight(p: &Probe, l: &Linear, out: P3, found: &mut Found) {
    let scalar = |m: &[P3; 3]| {
        let k = m[0][0];
        (0..p.dims).all(|c| (0..p.dims).all(|r| (m[c][r] - if r == c { k } else { 0.0 }).abs() < 1e-7)).then(|| snap(k))
    };
    let weights: Option<Vec<f64>> = l.w.iter().map(scalar).collect();
    let still = p.close(l.c, ZERO);
    let Some(weights) = weights else { return turned(p, l, still, out, found) };
    let used: Vec<usize> = (0..weights.len()).filter(|&i| weights[i] != 0.0).collect();
    if !still {
        // 決まった分だけ動かした点 A+(1,0) は、もとの点から結ぶ
        return used.iter().for_each(|&i| found.links.push((End::In(i), End::Out)));
    }
    let rest = snap(1.0 - weights.iter().sum::<f64>());
    // 重みの和が 1 になるよう、残りを原点に
    let mut ends: Vec<(End, P3, f64)> = used.iter().map(|&i| (End::In(i), p.at[i], weights[i])).collect();
    if rest != 0.0 {
        ends.push((End::Origin, ZERO, rest));
    }
    let n = ends.len();
    if n < 2 {
        return;
    }
    if n == 2 {
        let (side, more) = extended((ends[0].0, ends[0].1), (ends[1].0, ends[1].1), out);
        found.links.push(side);
        found.links.extend(more);
    } else if let Some(r) = corner(&ends).filter(|_| n == 3) {
        // P + Q − R は、R の向かいの頂点
        for k in (0..3).filter(|k| *k != r) {
            found.links.extend([(ends[r].0, ends[k].0), (ends[k].0, End::Out)]);
        }
    } else if rest != 0.0 {
        combination(&ends[..n - 1], found);
    } else if n == 3 {
        triangle([ends[0], ends[1], ends[2]], found);
    } else {
        for i in 0..n {
            for j in i + 1..n {
                // 空間の 4 点は四面体の 6 辺、ほかは書いた順の多角形
                if p.dims == 3 && n == 4 || j == i + 1 || i == 0 && j == n - 1 {
                    found.links.push((ends[i].0, ends[j].0));
                }
            }
        }
        ends.iter().for_each(|e| found.faint.push((e.0, End::Out)));
    }
}

/// 重みが 1, 1, −1 なら、−1 の番号
fn corner(ends: &[(End, P3, f64)]) -> Option<usize> {
    let r = ends.iter().position(|e| e.2 == -1.0)?;
    ends.iter().enumerate().all(|(k, e)| k == r || e.2 == 1.0).then_some(r)
}

/// 直線 ab の上の点 `to` までの線: 辺 ab と、`to` が外にあれば、近い端から `to` まで
fn extended(a: (End, P3), b: (End, P3), to: P3) -> ((End, End), Option<(End, End)>) {
    let d = sub(b.1, a.1);
    let t = dot(sub(to, a.1), d);
    let near = if t < 0.0 {
        Some(a.0)
    } else if t > dot(d, d) {
        Some(b.0)
    } else {
        None
    };
    ((a.0, b.0), near.map(|n| (n, End::At(to))))
}

/// 三角形の 3 辺（一直線に並んだら、いちばん長い 1 本だけ）。三角形なら真
fn sides(v: [(End, P3); 3], found: &mut Found) -> bool {
    let pairs = [(v[0], v[1]), (v[1], v[2]), (v[2], v[0])];
    let long = |k: usize| len(sub(pairs[k].0 .1, pairs[k].1 .1));
    let top = (0..3).max_by(|&i, &j| long(i).total_cmp(&long(j))).unwrap_or(0);
    let flat = len(cross(sub(v[1].1, v[0].1), sub(v[2].1, v[0].1))) <= 1e-9 * long(top) * long(top);
    for (k, (a, b)) in pairs.iter().enumerate() {
        if !flat || k == top {
            found.links.push((a.0, b.0));
        }
    }
    !flat
}

/// 3 点に重みを付けた平均: 3 辺と、頂点から写した点を通って向かいの辺に着く線（重心なら中線）
fn triangle(e: [(End, P3, f64); 3], found: &mut Found) {
    if !sides(e.map(|x| (x.0, x.1)), found) {
        return;
    }
    let inner = e.iter().all(|x| x.2 > 0.0);
    for i in 0..3 {
        let (a, b) = (e[(i + 1) % 3], e[(i + 2) % 3]);
        let to = if inner { End::At(mul(1.0 / (a.2 + b.2), add(mul(a.2, a.1), mul(b.2, b.1)))) } else { End::Out };
        found.faint.push((e[i].0, to));
    }
}

/// 原点からのベクトルの 1 次結合 $w_1P_1+w_2P_2+\dots$: 伸ばしたベクトルと、2 つなら平行四辺形、3 つからは継ぎ足した折れ線
fn combination(ends: &[(End, P3, f64)], found: &mut Found) {
    let tips: Vec<P3> = ends.iter().map(|e| mul(e.2, e.1)).collect();
    for (e, t) in ends.iter().zip(&tips) {
        let (side, more) = extended((End::Origin, ZERO), (e.0, e.1), *t);
        found.links.push(side);
        found.links.extend(more);
    }
    if let [a, b] = tips[..] {
        found.links.extend([(End::At(a), End::Out), (End::At(b), End::Out)]);
        return;
    }
    let mut from = tips[0];
    for t in &tips[1..] {
        let to = add(from, *t);
        found.links.push((End::At(from), End::At(to)));
        from = to;
    }
}

/// 重みが行列の 1 次の写像: 点 a の周りの回転（と拡大）なら、角の 2 辺と弧。ほかは、もとの点から結ぶ
fn turned(p: &Probe, l: &Linear, still: bool, out: P3, found: &mut Found) {
    for (q, a) in [(0, 1), (1, 0)] {
        if l.w.len() != 2 || !still {
            break;
        }
        let m = &l.w[q];
        let k = dot(m[0], m[0]);
        let near = |v: f64, w: f64| (v - w).abs() < 1e-7 * (1.0 + k);
        let each = |ok: &dyn Fn(usize, usize) -> bool| (0..p.dims).all(|c| (0..p.dims).all(|r| ok(c, r)));
        let similar = each(&|c, r| near(dot(m[c], m[r]), if r == c { k } else { 0.0 }));
        let around = each(&|c, r| near(l.w[a][c][r] + m[c][r], if r == c { 1.0 } else { 0.0 }));
        if !similar || !around {
            continue;
        }
        found.links.extend([(End::In(a), End::In(q)), (End::In(a), End::Out)]);
        let (u, v) = (sub(p.at[q], p.at[a]), sub(out, p.at[a]));
        // 裏返さない回転の角
        if p.dims == 2 && m[0][0] * m[1][1] > m[0][1] * m[1][0] && len(u) > 0.0 {
            let from = u[1].atan2(u[0]);
            let turn = (u[0] * v[1] - u[1] * v[0]).atan2(dot(u, v));
            let r = 0.25 * len(u).min(len(v));
            let point = |s: i32| {
                let t = from + turn * f64::from(s) / 24.0;
                add(p.at[a], [r * t.cos(), r * t.sin(), 0.0])
            };
            found.paths.push((0..=24).map(point).collect());
        }
        return;
    }
    for (i, m) in l.w.iter().enumerate() {
        if m.iter().any(|c| len(*c) > 1e-9) {
            found.links.push((End::In(i), End::Out));
        }
    }
}

// ---------------------------------------------------------------------------
// 1 次でない写像
// ---------------------------------------------------------------------------

/// 引数の点（終わりに原点）と、値の組の全部で成り立つか
type Always<'a> = &'a dyn Fn(&dyn Fn(&[P3], P3) -> bool) -> bool;

fn curved(p: &Probe, out: P3, found: &mut Found) {
    let k = p.at.len();
    let cases: Vec<(Vec<P3>, P3)> = (0..24)
        .filter_map(|r| {
            let mut q = p.moved(r);
            let v = (p.f)(&q)?;
            q.push(ZERO);
            Some((q, v))
        })
        .take(4)
        .collect();
    let end = |i: usize| if i == k { (End::Origin, ZERO) } else { (End::In(i), p.at[i]) };
    let always = |ok: &dyn Fn(&[P3], P3) -> bool| cases.len() == 4 && cases.iter().all(|(q, v)| ok(q, *v));
    // 引数の点だけで言えることを先に、原点を足して言えることを後に
    for top in [k, k + 1] {
        // 原点を足した回は、原点を使う組だけ
        let fresh = |v: &[usize]| top == k || v.contains(&k);
        if perpendicular(p, top, &fresh, &end, &always, found) || centers(p, top, &fresh, &end, &always, out, found) || along(p, top, &fresh, &end, &always, out, found) {
            return;
        }
    }
    (0..k).for_each(|i| found.links.push((End::In(i), End::Out)));
}

type Fresh<'a> = &'a dyn Fn(&[usize]) -> bool;
type Ends<'a> = &'a dyn Fn(usize) -> (End, P3);

/// 点 c から直線 ab への垂線の足・直線 ab についての対称点
fn perpendicular(p: &Probe, top: usize, fresh: Fresh, end: Ends, always: Always, found: &mut Found) -> bool {
    for a in 0..top {
        for b in a + 1..top {
            for c in (0..top).filter(|c| *c != a && *c != b && fresh(&[a, b, *c])) {
                let down = always(&|q, v| p.close(v, foot(q[c], q[a], q[b])));
                if !down && !always(&|q, v| p.close(mul(0.5, add(v, q[c])), foot(q[c], q[a], q[b]))) {
                    continue;
                }
                let (ea, eb, ec) = (end(a), end(b), end(c));
                let h = foot(ec.1, ea.1, eb.1);
                let (side, more) = extended(ea, eb, h);
                found.links.extend([side, (ec.0, End::Out)]);
                found.faint.extend(more);
                // 直角の印は、足から遠いほうの端の側に
                let (u, v) = (sub(ea.1, h), sub(eb.1, h));
                found.right.push((h, if len(u) > len(v) * (1.0 + 1e-9) { u } else { v }, sub(ec.1, h)));
                return true;
            }
        }
    }
    false
}

/// 直線 ab の上の点（もう 1 本の直線の上にもあれば、2 直線の交点）
fn along(p: &Probe, top: usize, fresh: Fresh, end: Ends, always: Always, out: P3, found: &mut Found) -> bool {
    let k = p.at.len();
    for a in 0..top {
        for b in (a + 1..top).filter(|b| fresh(&[a, *b])) {
            if !always(&|q, v| on_line(v, q[a], q[b], p.size)) {
                continue;
            }
            let mut draw = |i: usize, j: usize| {
                let (side, more) = extended(end(i), end(j), out);
                found.links.push(side);
                found.faint.extend(more);
            };
            draw(a, b);
            let others: Vec<usize> = (0..k).filter(|c| *c != a && *c != b).collect();
            match others[..] {
                [c, d] if always(&|q, v| on_line(v, q[c], q[d], p.size)) => draw(c, d),
                _ => others.iter().for_each(|c| found.links.push((End::In(*c), End::Out))),
            }
            return true;
        }
    }
    false
}

/// 三角形の外心・垂心・内心
fn centers(p: &Probe, top: usize, fresh: Fresh, end: Ends, always: Always, out: P3, found: &mut Found) -> bool {
    for a in 0..top {
        for b in a + 1..top {
            for c in (b + 1..top).filter(|c| fresh(&[a, b, *c])) {
                if center(p, [a, b, c], [end(a), end(b), end(c)], always, out, found) {
                    return true;
                }
            }
        }
    }
    false
}

fn center(p: &Probe, [a, b, c]: [usize; 3], ends: [(End, P3); 3], always: Always, out: P3, found: &mut Found) -> bool {
    let tol = 1e-6 * p.size;
    // 3 点の平面の中の、写した点を中心にした円
    let circle = |r: f64| -> Vec<P3> {
        let [x, y, z] = ends.map(|e| e.1);
        let normal = cross(sub(y, x), sub(z, x));
        let u = mul(1.0 / len(sub(y, x)), sub(y, x));
        let v = cross(mul(1.0 / len(normal), normal), u);
        (0..=96).map(|s| f64::from(s) * std::f64::consts::TAU / 96.0).map(|t| add(out, add(mul(r * t.cos(), u), mul(r * t.sin(), v)))).collect()
    };
    let area = |i: P3, j: P3, k: P3| len(cross(sub(j, i), sub(k, i)));
    let inside = |q: &[P3], v: P3| {
        let n = cross(sub(q[b], q[a]), sub(q[c], q[a]));
        dot(sub(v, q[a]), n).abs() <= tol * len(n)
    };
    let gap = |v: P3, a: P3, b: P3| len(sub(v, foot(v, a, b)));
    let same = |r: f64, s: f64, t: f64| (r - s).abs() <= tol && (r - t).abs() <= tol;
    let spokes = |found: &mut Found| ends.iter().for_each(|e| found.faint.push((e.0, End::Out)));
    if always(&|q, v| inside(q, v) && same(len(sub(v, q[a])), len(sub(v, q[b])), len(sub(v, q[c])))) {
        if sides(ends, found) {
            spokes(found);
            found.paths.push(circle(len(sub(out, ends[0].1))));
        }
        return true;
    }
    let level = |v: P3, i: P3, j: P3, k: P3| dot(sub(v, i), sub(j, k)).abs() <= tol * p.size;
    if always(&|q, v| inside(q, v) && level(v, q[a], q[b], q[c]) && level(v, q[b], q[c], q[a])) {
        if sides(ends, found) {
            for i in 0..3 {
                let (e, f, g) = (ends[i], ends[(i + 1) % 3], ends[(i + 2) % 3]);
                let h = foot(e.1, f.1, g.1);
                found.faint.extend(extended(f, g, h).1);
                let (line, more) = extended(e, (End::At(h), h), out);
                found.faint.push(line);
                found.faint.extend(more);
            }
        }
        return true;
    }
    // 3 辺から等しい距離で、三角形の中（外の傍心は入れない）
    let split = |q: &[P3], v: P3| area(v, q[a], q[b]) + area(v, q[b], q[c]) + area(v, q[c], q[a]) - area(q[a], q[b], q[c]);
    if always(&|q, v| same(gap(v, q[a], q[b]), gap(v, q[b], q[c]), gap(v, q[c], q[a])) && split(q, v).abs() <= tol * p.size) {
        if sides(ends, found) {
            spokes(found);
            found.paths.push(circle(gap(out, ends[0].1, ends[1].1)));
        }
        return true;
    }
    false
}
