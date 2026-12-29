//! 平面の複素数の曲線 $f(z,w)=0$ の、原点の特異点のまわり: 値をずらした曲線 $f=c$ の縮む輪・偏角のそろった面・まつわり数の積分。
//!
//! 縮む輪（[`vanishing`]）は、曲線 $f=c$ を $w$ の円板の上の $n$ 枚の葉とみて作る（$n$ は $f(z,0)$ の $z=0$ での重なり）:
//!
//! 1. 葉が出会う所は $f=c,\ f_z=0$ の点。原点の近くの $f_z(\cdot,w)=0$ の根 $\zeta_i(w)$ だけを使った
//!    $P_c(w)=\prod_i\bigl(f(\zeta_i(w),w)-c\bigr)$ の零点なので、個数は対数微分の円周の積分で、位置は同時に全部の根を直す方法で求める
//! 2. $w=0$ から出会う所へ道を引き、葉をたどる。道 1 本につき、出会う葉どうしを結ぶ辺ができる
//! 3. 葉を頂点、道を辺にしたグラフの閉じた道が、曲線の上の閉じた輪。閉じた道の基の個数は（辺の数）−（葉の数）+ 1
//!
//! 重みのそろわない式で c が大きいと、ほかの所の分かれ目と混ざる。小さい c で作った輪を、$f$ の値だけが変わる向き（$\overline{\nabla f}$）に
//! 流して c まで運ぶ（[`Seed`]）。途中でほかの特異な値に当たれば、運べない
//!
//! $c\to0$ で出会う所が全部 $w=0$ に集まるので、どの輪も点に縮む。個数は、偏微分の交わりの重なり（ミルナー数 $\mu$）と一致する
//! はずだが、ここでは $\mu$ を使わない（呼ぶ側が突き合わせる）

use crate::links::{abs, abs2, add, div, mul, polar, scale, sub, Point, Poly2, C};

pub mod gauss;
pub mod page;
pub mod surface;

const TAU: f64 = std::f64::consts::TAU;
const ZERO: C = [0.0; 2];
const ONE: C = [1.0, 0.0];

fn value(c: &[C], x: C) -> (C, C) {
    let (mut v, mut d) = (ZERO, ZERO);
    for a in c.iter().rev() {
        d = add(mul(d, x), v);
        v = add(mul(v, x), *a);
    }
    (v, d)
}

/// 根の大きさの見当（係数の大きさの折れ線の傾きから。小さい順）
fn sizes(c: &[C]) -> Vec<f64> {
    let n = c.len() - 1;
    let l: Vec<f64> = c.iter().map(|v| abs(*v).ln()).collect();
    let mut out = Vec::with_capacity(n);
    let mut at = 0;
    while at < n {
        // 上から押さえる折れ線の、次の角
        let slope = |k: usize| (l[k] - l[at]) / (k - at) as f64;
        let to = (at + 1..=n).max_by(|a, b| slope(*a).total_cmp(&slope(*b)).then(a.cmp(b))).unwrap_or(n);
        out.extend(std::iter::repeat_n((-slope(to)).exp(), to - at));
        at = to;
    }
    out
}

/// 1 変数の多項式（係数は低い次数から）の根の全部。大きさの違う根も、それぞれの大きさに比べて正確に求める。`from` があれば、そこから始める
pub(crate) fn roots(c: &[C], from: Option<&[C]>) -> Vec<C> {
    let top = c.iter().map(|v| abs(*v)).fold(0.0, f64::max);
    let mut c = c;
    while c.len() > 1 && abs(c[c.len() - 1]) <= 1e-300_f64.max(1e-15 * top) {
        c = &c[..c.len() - 1];
    }
    let zeros = c.iter().take_while(|v| **v == ZERO).count();
    if zeros >= c.len() {
        return Vec::new();
    }
    let c = &c[zeros..];
    let n = c.len() - 1;
    let mut x: Vec<C> = match from.filter(|v| v.len() == n && zeros == 0) {
        Some(v) => v.to_vec(),
        None => sizes(c).into_iter().enumerate().map(|(k, r)| scale(polar(0.7 + TAU * k as f64 / n.max(1) as f64), r)).collect(),
    };
    together(&mut x, &|x| {
        let (v, d) = value(c, x);
        if v == ZERO { INSIDE } else { div(d, v) }
    }, 300);
    x.extend(std::iter::repeat_n(ZERO, zeros));
    x
}

/// もうちょうど零点の上にあるときの、対数微分の値
const INSIDE: C = [f64::INFINITY, 0.0];

/// 零点の全部を同時に直す（アバースの方法）。`slope` は対数微分 $P'/P$
fn together(x: &mut [C], slope: &dyn Fn(C) -> C, most: usize) {
    let mut done = vec![false; x.len()];
    for _ in 0..most {
        for k in 0..x.len() {
            if done[k] {
                continue;
            }
            let own = slope(x[k]);
            if own == INSIDE {
                done[k] = true;
                continue;
            }
            let push = (0..x.len()).filter(|j| *j != k).fold(own, |s, j| {
                let d = sub(x[k], x[j]);
                if abs2(d) == 0.0 { s } else { sub(s, div(ONE, d)) }
            });
            let step = div(ONE, push);
            if !(step[0] + step[1]).is_finite() {
                x[k] = add(x[k], scale([0.31, 0.17], abs(x[k]).max(1e-12) * 1e-3));
                continue;
            }
            x[k] = sub(x[k], step);
            done[k] = abs(step) <= 1e-15 * abs(x[k]);
        }
        if done.iter().all(|d| *d) {
            break;
        }
    }
}

fn column(f: &Poly2, w: C) -> Vec<C> {
    f.c.iter().map(|r| r.iter().rev().fold(ZERO, |s, v| add(mul(s, w), *v))).collect()
}

fn slope_of(c: &[C]) -> Vec<C> {
    c.iter().enumerate().skip(1).map(|(k, v)| scale(*v, k as f64)).collect()
}

/// 縮む輪を作れないわけ
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Why {
    /// 原点が曲線の上に無い
    Off,
    /// 特異点が孤立していない（重なった成分がある）
    Loose,
    /// c が大きくて、ほかの特異な値に当たる。だいたいこの大きさまでなら作れる
    Large(f64),
    /// 数値の計算がそろわない・時間切れ
    Lost,
}

/// 縮む輪
#[derive(Debug, Clone)]
pub struct Vanishing {
    /// 葉の数と、葉の出会う所の数（重なりをこめて）
    pub sheets: usize,
    pub branches: usize,
    /// 輪（元の座標の点の列。最後の点は初めの点につながる）
    pub loops: Vec<Vec<Point>>,
    /// 葉が全部つながったか
    pub joined: bool,
}

/// 葉の数え方の土台: 座標を取り替えた式と、$f_z(\cdot,w)$ の近くの根の数
#[derive(Debug, Clone)]
struct Leaves {
    g: Poly2,
    m: [[C; 2]; 2],
    /// 葉の数
    n: usize,
    /// $w=0$ での出会いの重なり（$f=0$ と $f_z=0$ の交わりの重なり）
    order: usize,
    /// ほかの根と混ざらない半径
    reach: f64,
}

/// 原点の近くの $f_z(\cdot,w)$ の根。ほかの根と離れていなければ None
fn turning(g: &Poly2, w: C, n: usize) -> Option<Vec<C>> {
    let mut z = roots(&slope_of(&column(g, w)), None);
    z.sort_by(|a, b| abs2(*a).total_cmp(&abs2(*b)));
    if z.len() < n - 1 {
        return None;
    }
    if n >= 2 && z.len() > n - 1 && abs(z[n - 1]) < 1.6 * abs(z[n - 2]) {
        return None;
    }
    z.truncate(n - 1);
    Some(z)
}

/// $P_c$ の対数微分 $\sum f_w(\zeta_i,w)/(f(\zeta_i,w)-c)$
fn logarithmic(g: &Poly2, w: C, c: C, n: usize) -> Option<C> {
    let mut s = ZERO;
    for z in turning(g, w, n)? {
        let (v, d) = g.at([z, w]);
        let gap = sub(v, c);
        if gap == ZERO {
            return Some(INSIDE);
        }
        s = add(s, div(d[1], gap));
    }
    (s[0] + s[1]).is_finite().then_some(s)
}

/// 半径 r の円の中の、$P_c$ の零点の数
fn count(g: &Poly2, c: C, r: f64, n: usize) -> Option<usize> {
    let mut last = None;
    for steps in [64, 128, 256, 512] {
        let mut s = ZERO;
        for k in 0..steps {
            let w = scale(polar(TAU * (k as f64 + 0.31) / steps as f64), r);
            let v = logarithmic(g, w, c, n).filter(|v| *v != INSIDE)?;
            s = add(s, scale(mul(v, w), 1.0 / steps as f64));
        }
        let k = s[0].round();
        if (s[0] - k).abs() < 0.02 && s[1].abs() < 0.02 && k >= 0.0 {
            if last == Some(k) {
                return Some(k as usize);
            }
            last = Some(k);
        } else {
            last = None;
        }
    }
    None
}

impl Leaves {
    fn new(f: &Poly2) -> Result<Leaves, Why> {
        Leaves::some(f, 0)
    }

    /// 葉がいちばん少ない座標の、`k` 番目（無くなれば Lost）
    fn some(f: &Poly2, k: usize) -> Result<Leaves, Why> {
        if abs(f.at([ZERO; 2]).0) > 0.0 {
            return Err(Why::Off);
        }
        // そのまま・文字の入れ替え・斜め（zw のように、軸を含む曲線）
        let ways: [[[C; 2]; 2]; 8] = [
            [[ONE, ZERO], [ZERO, ONE]],
            [[ZERO, ONE], [ONE, ZERO]],
            [[ONE, ONE], [ONE, [-1.0, 0.0]]],
            [[ONE, ZERO], [[0.7, 0.2], ONE]],
            [[ONE, ZERO], [[-0.4, 0.9], ONE]],
            [[ONE, [0.3, -0.5]], [[0.6, 0.35], ONE]],
            [[ONE, [-0.55, 0.2]], [[-0.25, -0.8], ONE]],
            [[[0.2, 0.7], ONE], [ONE, [0.45, -0.3]]],
        ];
        let mut found: Vec<(usize, [[C; 2]; 2], Poly2)> = Vec::new();
        for m in ways {
            let g = f.turned(m);
            let top = g.c.iter().flatten().map(|v| abs(*v)).fold(0.0, f64::max);
            if let Some(n) = g.c.iter().position(|r| abs(r[0]) > 1e-12 * top) {
                found.push((n, m, g));
            }
        }
        let least = found.iter().map(|b| b.0).min().ok_or(Why::Loose)?;
        let (n, m, mut g) = found.into_iter().filter(|b| b.0 == least).nth(k).ok_or(Why::Lost)?;
        // 展開の丸めで残った小さい数を消す
        let top = g.c.iter().flatten().map(|v| abs(*v)).fold(0.0, f64::max);
        g.c.iter_mut().flatten().for_each(|v| {
            if abs(*v) <= 1e-13 * top {
                *v = ZERO;
            }
        });
        if n < 2 {
            return Ok(Leaves { g, m, n, order: 0, reach: f64::INFINITY });
        }
        // 小さい円ほど正しい。同じ数が続く、いちばん大きい円まで
        let mut runs: Vec<(f64, Option<usize>)> = Vec::new();
        for k in -10..=16 {
            let r = 2f64.powi(k);
            // P₀ が恒等的に 0 なら（重なった成分）、対数微分が有限でない
            runs.push((r, count(&g, ZERO, r, n)));
        }
        let first = runs.windows(3).position(|t| t[0].1.is_some() && t[0].1 == t[1].1 && t[1].1 == t[2].1).ok_or(Why::Loose)?;
        let order = runs[first].1.unwrap_or(0);
        let reach = runs[first..].iter().take_while(|r| r.1 == Some(order)).last().map_or(0.0, |r| r.0);
        Ok(Leaves { g, m, n, order, reach })
    }

    fn back(&self, q: Point) -> Point {
        let m = self.m;
        [add(mul(m[0][0], q[0]), mul(m[0][1], q[1])), add(mul(m[1][0], q[0]), mul(m[1][1], q[1]))]
    }

    /// 出会う所の全部（重なりをこめて `order` 個）。c が大きければ None
    fn meetings(&self, c: C) -> Option<Vec<C>> {
        // 零点が全部入る、いちばん小さい円
        let mut r = self.reach;
        if count(&self.g, c, r, self.n) != Some(self.order) {
            return None;
        }
        while count(&self.g, c, 0.5 * r, self.n) == Some(self.order) {
            r *= 0.5;
        }
        let mut w: Vec<C> = (0..self.order).map(|k| scale(polar(0.43 + TAU * k as f64 / self.order as f64), 0.6 * r * (1.0 + 0.1 * (k % 3) as f64))).collect();
        together(&mut w, &|w| {
            logarithmic(&self.g, w, c, self.n).unwrap_or([f64::NAN; 2])
        }, 400);
        w.iter().all(|w| abs(*w) <= 1.01 * r).then_some(w)
    }
}

/// 偏微分の交わりの重なり（ミルナー数）を、葉の数と出会いの重なりから: $\mu=i(f,f_z)-n+1$
pub fn milnor_number(f: &Poly2) -> Result<usize, Why> {
    let l = Leaves::new(f)?;
    if l.n < 2 {
        return Ok(0);
    }
    (l.order + 1).checked_sub(l.n).ok_or(Why::Lost)
}

/// 近い点をまとめる（点, 重なり）
fn gathered(w: &[C]) -> Vec<(C, usize)> {
    let size = w.iter().map(|v| abs(*v)).fold(0.0, f64::max);
    let mut out: Vec<Vec<C>> = Vec::new();
    for v in w {
        match out.iter_mut().find(|g| abs(sub(g[0], *v)) < 1e-3 * size) {
            Some(g) => g.push(*v),
            None => out.push(vec![*v]),
        }
    }
    out.into_iter().map(|g| (scale(g.iter().fold(ZERO, |s, v| add(s, *v)), 1.0 / g.len() as f64), g.len())).collect()
}

/// 0 から p への道の、割合 t の点。曲がり k（0 ならまっすぐ）
fn along(p: C, k: f64, t: f64) -> C {
    mul(scale(p, t), [1.0, k * (1.0 - t)])
}

/// 道の刻み
const STEPS: usize = 48;

fn crosses(a: &[C], b: &[C]) -> bool {
    let side = |p: C, q: C, r: C| (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
    // 初めの点（0）は、どの道も同じ
    a.windows(2).skip(1).any(|s| b.windows(2).skip(1).any(|t| side(s[0], s[1], t[0]) * side(s[0], s[1], t[1]) < 0.0 && side(t[0], t[1], s[0]) * side(t[0], t[1], s[1]) < 0.0))
}

/// 縮む輪の元: 向きを決めた小さい c の輪。同じ向きの、どの大きさの c にも運べる
#[derive(Debug, Clone)]
pub struct Seed {
    f: Poly2,
    /// 元の輪の c
    c: C,
    made: Vanishing,
    weights: Option<(f64, f64, f64)>,
    leaves: Vec<Leaves>,
}

impl Seed {
    /// 向き `way`（大きさ 1 の数）の元を作る。`stop` が真を返せばやめる
    pub fn new(f: &Poly2, way: C, stop: &dyn Fn() -> bool) -> Result<Seed, Why> {
        let weights = weights(f);
        let mut size = if weights.is_some() { 1e-6 } else { 0.25 };
        let mut last = Why::Lost;
        let mut leaves = Vec::new();
        while size > 1e-13 && !stop() {
            let c = scale(way, size);
            match near(f, c, &mut leaves, stop) {
                Ok(made) if made.joined => return Ok(Seed { f: f.clone(), c, made, weights, leaves }),
                Ok(_) => {}
                Err(why @ (Why::Off | Why::Loose)) => return Err(why),
                Err(why) => last = why,
            }
            size *= 0.25;
        }
        Err(last)
    }

    /// 大きさ `size` の c の輪
    pub fn at(&self, size: f64, stop: &dyn Fn() -> bool) -> Result<Vanishing, Why> {
        let from = abs(self.c);
        let mut out = self.made.clone();
        if let Some((a, b, d)) = self.weights {
            // f(t^a z, t^b w) = t^d f(z, w): どの c の輪も、相似に拡大したもの
            let t = (size / from).powf(1.0 / d);
            out.loops.iter_mut().flatten().for_each(|x| *x = [scale(x[0], t.powf(a)), scale(x[1], t.powf(b))]);
            return Ok(out);
        }
        let way = scale(self.c, 1.0 / from);
        // ずっと小さい c は、そこで直に作る（縮む向きに長く流すと、誤差が育つ）
        if size < 1e-2 * from {
            if let Ok(v) = near(&self.f, scale(way, size), &mut self.leaves.clone(), stop) {
                if v.joined {
                    return Ok(v);
                }
            }
        }
        let steps = ((size / from).ln().abs() / 0.12).ceil().max(1.0) as usize;
        let value = |k: usize| from * (size / from).powf(k as f64 / steps as f64);
        for l in &mut out.loops {
            for k in 0..steps {
                if stop() {
                    return Err(Why::Lost);
                }
                for p in l.iter_mut() {
                    *p = self.pushed(*p, scale(way, value(k)), scale(way, value(k + 1)), 0).ok_or(Why::Large(value(k)))?;
                }
                // 間の開いた所に、点を足す
                let size = l.iter().map(|p| abs(p[0]).max(abs(p[1]))).fold(0.0, f64::max);
                let mut more = Vec::with_capacity(l.len());
                for (i, p) in l.iter().enumerate() {
                    let q = l[(i + 1) % l.len()];
                    more.push(*p);
                    let gap = abs(sub(p[0], q[0])).max(abs(sub(p[1], q[1])));
                    if gap > 0.08 * size && l.len() < 4000 {
                        let middle = [scale(add(p[0], q[0]), 0.5), scale(add(p[1], q[1]), 0.5)];
                        more.extend(self.onto(middle, scale(way, value(k + 1)), gap));
                    }
                }
                *l = more;
            }
        }
        Ok(out)
    }

    /// 点を、f = c の上へ（$\overline{\nabla f}$ の向きに。`far` より動くなら None）
    fn onto(&self, start: Point, c: C, far: f64) -> Option<Point> {
        let mut p = start;
        for _ in 0..30 {
            let (v, g) = self.f.at(p);
            let gap = sub(c, v);
            if abs(gap) <= 1e-13 * abs(c) {
                break;
            }
            let k = scale(gap, 1.0 / (abs2(g[0]) + abs2(g[1])));
            p = [add(p[0], mul(k, crate::links::conj(g[0]))), add(p[1], mul(k, crate::links::conj(g[1])))];
            if !(abs(sub(p[0], start[0])).max(abs(sub(p[1], start[1]))) <= far) {
                return None;
            }
        }
        (abs(sub(self.f.at(p).0, c)) <= 1e-9 * abs(c)).then_some(p)
    }

    /// f = a の上の点を、f = b の上へ流す。大きく動く所は、値の間を半分に分けて
    fn pushed(&self, p: Point, a: C, b: C, depth: usize) -> Option<Point> {
        let size = abs(p[0]).max(abs(p[1]));
        let slope = |p: Point| { let g = self.f.at(p).1; (abs2(g[0]) + abs2(g[1])).sqrt() };
        // 傾きが、行った先でも大きく変わらなければ 1 歩で
        let (g, step) = (slope(p), abs(sub(b, a)));
        if step <= 0.12 * g * size {
            if let Some(q) = self.onto(p, b, 0.2 * size).filter(|q| (0.8..1.25).contains(&(slope(*q) / g))) {
                return Some(q);
            }
        }
        if depth > 8 {
            return None;
        }
        let middle = scale(add(a, b), 0.5);
        self.pushed(self.pushed(p, a, middle, depth + 1)?, middle, b, depth + 1)
    }
}

/// 値をずらした曲線 $f=c$（$c\ne0$）の、縮む輪の基。`stop` が真を返せばやめる
pub fn vanishing(f: &Poly2, c: C, stop: &dyn Fn() -> bool) -> Result<Vanishing, Why> {
    Seed::new(f, scale(c, 1.0 / abs(c)), stop)?.at(abs(c), stop)
}

/// 全部の項の重みがそろう式の、重み a, b と全体の重み d（$ai+bj=d$）
fn weights(f: &Poly2) -> Option<(f64, f64, f64)> {
    let keys: Vec<(f64, f64)> = f.c.iter().enumerate().flat_map(|(i, r)| r.iter().enumerate().filter(|(_, v)| **v != ZERO).map(move |(j, _)| (i as f64, j as f64))).collect();
    let first = *keys.first()?;
    let (a, b) = match keys.iter().find(|k| **k != first) {
        None => (1.0, 1.0),
        Some(k) => {
            // 指数の差は、左右の符号が逆
            let (x, y) = (k.0 - first.0, first.1 - k.1);
            if x * y <= 0.0 { return None } else { (y.abs(), x.abs()) }
        }
    };
    let d = a * first.0 + b * first.1;
    (d > 0.0 && keys.iter().all(|k| a * k.0 + b * k.1 == d)).then_some((a, b, d))
}

/// 小さい c の輪。葉のたどり方がうまくいかなければ、ほかの向きの座標で（`known` は、もう調べた座標）
fn near(f: &Poly2, c: C, known: &mut Vec<Leaves>, stop: &dyn Fn() -> bool) -> Result<Vanishing, Why> {
    let mut last = Why::Lost;
    for k in 0.. {
        if known.len() <= k {
            match Leaves::some(f, k) {
                Ok(l) => known.push(l),
                Err(why) => return Err(if k == 0 { why } else { last }),
            }
        }
        match lifted_loops(&known[k], c, stop) {
            Ok(v) if v.joined => return Ok(v),
            Ok(_) => {}
            Err(why) => last = why,
        }
        if stop() {
            break;
        }
    }
    Err(last)
}

fn lifted_loops(l: &Leaves, c: C, stop: &dyn Fn() -> bool) -> Result<Vanishing, Why> {
    if l.n < 2 {
        return Ok(Vanishing { sheets: l.n, branches: 0, loops: Vec::new(), joined: true });
    }
    let w = l.meetings(c).ok_or(Why::Lost)?;
    let start = l.base(c).ok_or(Why::Lost)?;
    let mut ends = gathered(&w);
    ends.sort_by(|a, b| {
        let turn = |p: C| { let t = p[1].atan2(p[0]); if t < -1e-9 { t + TAU } else { t } };
        turn(a.0).total_cmp(&turn(b.0))
    });
    // 道: ほかの出会う所に近づかず、ほかの道と交わらないもの
    let mut paths: Vec<(C, f64, Vec<C>)> = Vec::new();
    for (p, _) in &ends {
        let line = |k: f64| -> Vec<C> { (0..=STEPS).map(|s| along(*p, k, s as f64 / STEPS as f64)).collect() };
        let room = |v: &[C]| {
            ends.iter().filter(|(q, _)| q != p).flat_map(|(q, _)| v.iter().map(move |x| abs(sub(*x, *q)) / abs(*q))).fold(1.0, f64::min)
        };
        let good = [0.0, 0.2, -0.2, 0.45, -0.45, 0.8, -0.8, 1.3, -1.3].into_iter().map(|k| (k, line(k))).filter(|(_, v)| paths.iter().all(|q| !crosses(v, &q.2)));
        let (k, v) = good.map(|(k, v)| (room(&v), k, v)).reduce(|a, b| if a.0 >= 0.12 || a.0 >= b.0 { a } else { b }).map(|(_, k, v)| (k, v)).ok_or(Why::Lost)?;
        paths.push((*p, k, v));
    }
    // 道ごとの、葉をたどった点と、出会う葉の組
    struct Edge {
        path: usize,
        ends: [usize; 2],
        meet: Point,
    }
    let mut edges: Vec<Edge> = Vec::new();
    let mut lifts: Vec<Vec<Vec<Point>>> = Vec::new();
    for (k, (p, bend, _)) in paths.iter().enumerate() {
        if stop() {
            return Err(Why::Lost);
        }
        let lift = l.lifted(*p, *bend, c, &start).ok_or(Why::Lost)?;
        // 出会う z と、そこへ集まる葉の数
        let z: Vec<C> = turning(&l.g, *p, l.n).ok_or(Why::Lost)?;
        let size = abs(c);
        let mut here: Vec<C> = z.into_iter().filter(|z| abs(sub(l.g.at([*z, *p]).0, c)) < 1e-5 * size).collect();
        let last: Vec<C> = lift.iter().map(|v| v[v.len() - 1][0]).collect();
        let mut free: Vec<usize> = (0..l.n).collect();
        while let Some(z) = here.pop() {
            let near = last.iter().map(|v| abs(sub(*v, z))).fold(0.0, f64::max).max(abs(z));
            let same = here.iter().filter(|v| abs(sub(**v, z)) < 1e-3 * near).count();
            here.retain(|v| abs(sub(*v, z)) >= 1e-3 * near);
            free.sort_by(|a, b| abs2(sub(last[*b], z)).total_cmp(&abs2(sub(last[*a], z))));
            let group: Vec<usize> = (0..same + 2).map_while(|_| free.pop()).collect();
            if group.len() < same + 2 {
                return Err(Why::Lost);
            }
            edges.extend(group.windows(2).map(|g| Edge { path: k, ends: [g[0], g[1]], meet: [z, *p] }));
        }
        lifts.push(lift);
    }
    if edges.len() != l.order {
        return Err(Why::Lost);
    }
    // 辺を 1 本ずつ足し、もうつながっている葉を結ぶ辺ごとに、輪を 1 つ
    let piece = |e: &Edge, from: usize| -> Vec<Point> {
        let to = if e.ends[0] == from { e.ends[1] } else { e.ends[0] };
        let (a, b) = (&lifts[e.path][from], &lifts[e.path][to]);
        a.iter().copied().chain([e.meet]).chain(b.iter().rev().copied().take(b.len() - 1)).collect()
    };
    let mut loops = Vec::new();
    for (k, e) in edges.iter().enumerate() {
        // 新しい辺を好む、いちばん短い道
        let mut far = vec![f64::INFINITY; l.n];
        let mut by: Vec<Option<usize>> = vec![None; l.n];
        far[e.ends[1]] = 0.0;
        for _ in 0..l.n {
            for (j, d) in edges[..k].iter().enumerate() {
                let cost = 1.0 + 1e-4 * (k - j) as f64;
                for [a, b] in [d.ends, [d.ends[1], d.ends[0]]] {
                    if far[a] + cost < far[b] {
                        (far[b], by[b]) = (far[a] + cost, Some(j));
                    }
                }
            }
        }
        if far[e.ends[0]].is_infinite() {
            continue;
        }
        // e で ends[0] → ends[1]、そこから道を戻る
        let mut path = piece(e, e.ends[0]);
        let mut back: Vec<(usize, usize)> = Vec::new();
        let mut at = e.ends[0];
        while let Some(j) = by[at] {
            let d = &edges[j];
            let from = if d.ends[0] == at { d.ends[1] } else { d.ends[0] };
            back.push((j, from));
            at = from;
        }
        for (j, from) in back.into_iter().rev() {
            path.extend(piece(&edges[j], from));
        }
        loops.push(path.into_iter().map(|p| l.back(p)).collect());
    }
    let joined = loops.len() + l.n == edges.len() + 1;
    Ok(Vanishing { sheets: l.n, branches: l.order, loops, joined })
}

impl Leaves {
    /// $w=0$ の上の葉（原点の近くの n 個が先頭）と、残りの根。混ざれば None
    fn base(&self, c: C) -> Option<Vec<C>> {
        let mut p = column(&self.g, ZERO);
        p[0] = sub(p[0], c);
        let mut z = roots(&p, None);
        z.sort_by(|a, b| abs2(*a).total_cmp(&abs2(*b)));
        (z.len() >= self.n && (z.len() == self.n || abs(z[self.n]) > 1.4 * abs(z[self.n - 1]))).then_some(z)
    }

    /// 道に沿って葉をたどった点の列（葉ごと。最後の点は、出会う所のすぐ手前）
    fn lifted(&self, p: C, bend: f64, c: C, start: &[C]) -> Option<Vec<Vec<Point>>> {
        let mut now = start.to_vec();
        let mut out: Vec<Vec<Point>> = start[..self.n].iter().map(|z| vec![[*z, ZERO]]).collect();
        // 出会う所の近くは平方根の動きなので、細かく
        let place = |s: f64| 1.0 - (1.0 - s).powi(2);
        let last = 1.0 - 1e-3;
        let mut at = 0.0;
        for k in 1..=STEPS {
            let to = last * k as f64 / STEPS as f64;
            let mut h = to - at;
            while at < to {
                if h < 1e-9 {
                    return None;
                }
                let s = (at + h).min(to);
                let w = along(p, bend, place(s));
                let mut col = column(&self.g, w);
                col[0] = sub(col[0], c);
                let found = roots(&col, Some(&now));
                // どの根も、ほかの根との間に比べて少ししか動いていなければ、同じ葉
                let same = found.len() == now.len()
                    && (0..now.len()).all(|i| {
                        let gap = (0..now.len()).filter(|j| *j != i).map(|j| abs(sub(found[i], found[j])).min(abs(sub(now[i], now[j])))).fold(f64::INFINITY, f64::min);
                        abs(sub(found[i], now[i])) < 0.3 * gap
                    });
                if same {
                    now = found;
                    at = s;
                    h *= 1.5;
                } else {
                    h *= 0.5;
                }
            }
            let w = along(p, bend, place(to));
            out.iter_mut().zip(&now).for_each(|(o, z)| o.push([*z, w]));
        }
        Some(out)
    }
}

/// 原点を `at` に移した式 $f(z+a,w+b)$。`at` が曲線の上の点なら、丸めで残った定数は 0 に
pub fn moved(f: &Poly2, at: Point, on: bool) -> Poly2 {
    if at == [ZERO; 2] {
        return f.clone();
    }
    let choose = |n: usize, k: usize| (0..k).fold(1.0, |s, j| s * (n - j) as f64 / (j + 1) as f64);
    let power = |a: C, n: usize| (0..n).fold(ONE, |s, _| mul(s, a));
    let mut out = vec![vec![ZERO; f.c[0].len()]; f.c.len()];
    for (i, r) in f.c.iter().enumerate() {
        for (j, v) in r.iter().enumerate().filter(|(_, v)| **v != ZERO) {
            for a in 0..=i {
                for b in 0..=j {
                    let k = scale(mul(power(at[0], i - a), power(at[1], j - b)), choose(i, a) * choose(j, b));
                    out[a][b] = add(out[a][b], mul(*v, k));
                }
            }
        }
    }
    let top = out.iter().flatten().map(|v| abs(*v)).fold(0.0, f64::max);
    out.iter_mut().flatten().filter(|v| abs(**v) < 1e-13 * top).for_each(|v| *v = ZERO);
    if on {
        out[0][0] = ZERO;
    }
    Poly2 { c: out }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn real(t: &[(usize, usize, f64)]) -> Poly2 {
        Poly2::new(&t.iter().map(|(i, j, c)| (*i, *j, [*c, 0.0])).collect::<Vec<_>>())
    }

    #[test]
    fn roots_of_very_different_sizes() {
        // (x − 1e-6)(x − 1)(x − 1e5)
        let p = [-0.1, 100000.100001 + 1e-1 - 0.1, -(1e5 + 1.0 + 1e-6), 1.0].map(|v| [v, 0.0]);
        let mut x: Vec<f64> = roots(&p, None).iter().map(|v| v[0]).collect();
        x.sort_by(f64::total_cmp);
        assert!((x[0] / 1e-6 - 1.0).abs() < 1e-5 && (x[1] - 1.0).abs() < 1e-5 && (x[2] / 1e5 - 1.0).abs() < 1e-9, "{x:?}");
        // x²(x − 2)
        let x = roots(&[ZERO, ZERO, [-2.0, 0.0], ONE], None);
        assert_eq!(x.iter().filter(|v| **v == ZERO).count(), 2);
    }

    /// 手計算の μ（z^p + w^q は (p−1)(q−1)、D・E 型、節点の 3 次曲線）
    fn cases() -> Vec<(Poly2, usize)> {
        let mut v: Vec<(Poly2, usize)> = [(2, 2), (2, 3), (3, 2), (2, 4), (3, 3), (3, 4), (2, 7), (4, 4), (3, 5), (5, 4)].map(|(p, q)| (real(&[(p, 0, 1.0), (0, q, -1.0)]), (p - 1) * (q - 1))).into();
        v.push((real(&[(1, 1, 1.0)]), 1));
        // D₄: z²w + w³、D₅: z²w + w⁴、E₇: z³ + zw³
        v.push((real(&[(2, 1, 1.0), (0, 3, 1.0)]), 4));
        v.push((real(&[(2, 1, 1.0), (0, 4, 1.0)]), 5));
        v.push((real(&[(3, 0, 1.0), (1, 3, 1.0)]), 7));
        // 重みのそろわない式: 節点 w² = z² + z³、接する 2 本 (w − z²)(w − z² − z³)（重なり 3 → μ = 5）
        v.push((real(&[(0, 2, 1.0), (2, 0, -1.0), (3, 0, -1.0)]), 1));
        v.push((real(&[(0, 2, 1.0), (2, 1, -2.0), (3, 1, -1.0), (4, 0, 1.0), (5, 0, 1.0)]), 5));
        // なめらかな点
        v.push((real(&[(1, 0, 1.0), (0, 2, 1.0)]), 0));
        v
    }

    #[test]
    fn numbers_of_shrinking_loops() {
        for (f, mu) in cases() {
            assert_eq!(milnor_number(&f), Ok(mu), "{f:?}");
            for c in [[1e-3, 0.0], [-2e-3, 0.0], [3e-4, 8e-4]] {
                let v = vanishing(&f, c, &|| false).unwrap_or_else(|e| panic!("{f:?} c={c:?}: {e:?}"));
                assert!(v.joined, "{f:?} c={c:?}");
                assert_eq!(v.loops.len(), mu, "{f:?} c={c:?}");
                for l in &v.loops {
                    let size = l.iter().map(|p| abs(p[0]).max(abs(p[1]))).fold(0.0, f64::max);
                    for (k, p) in l.iter().enumerate() {
                        // 曲線の上にあり、つながっている
                        assert!(abs(sub(f.at(*p).0, c)) < 1e-6 * abs(c), "{f:?} c={c:?}: {p:?}");
                        let q = l[(k + 1) % l.len()];
                        assert!(abs(sub(p[0], q[0])).max(abs(sub(p[1], q[1]))) < 0.35 * size, "{f:?} c={c:?}: 切れている {k}/{}", l.len());
                    }
                }
            }
        }
    }

    #[test]
    fn loops_shrink_with_the_value() {
        // z² − w³ = c の輪の大きさは |c|^(1/3) の割合で縮む
        let f = real(&[(2, 0, 1.0), (0, 3, -1.0)]);
        let size = |c: f64| vanishing(&f, [c, 0.0], &|| false).unwrap().loops.iter().flatten().map(|p| abs(p[1])).fold(0.0, f64::max);
        let (a, b) = (size(1.0), size(1e-3));
        assert!((a - 1.0).abs() < 1e-6 && (b - 0.1).abs() < 1e-6, "{a} {b}");
        // z² + w² = c（c > 0）は、実の円
        let v = vanishing(&real(&[(2, 0, 1.0), (0, 2, 1.0)]), [0.25, 0.0], &|| false).unwrap();
        assert!(v.loops[0].iter().all(|p| p[0][1].abs() < 1e-8 && p[1][1].abs() < 1e-8 && (p[0][0].hypot(p[1][0]) - 0.5).abs() < 1e-8));
    }

    #[test]
    fn what_cannot_be_made() {
        assert_eq!(vanishing(&real(&[(2, 0, 1.0), (0, 0, -1.0)]), [0.1, 0.0], &|| false).unwrap_err(), Why::Off);
        // z² = 0・zw² = 0 は、孤立していない
        assert_eq!(vanishing(&real(&[(2, 0, 1.0)]), [0.1, 0.0], &|| false).unwrap_err(), Why::Loose);
        assert_eq!(vanishing(&real(&[(1, 2, 1.0)]), [0.1, 0.0], &|| false).unwrap_err(), Why::Loose);
        // 節点の 3 次曲線 w² = z² + z³ + c の、ほかの特異な値は −4/27 = −0.148…。負の c では、そこより先へ運べない
        let f = real(&[(0, 2, 1.0), (2, 0, -1.0), (3, 0, -1.0)]);
        let v = vanishing(&f, [-0.5, 0.0], &|| false);
        assert!(matches!(v, Err(Why::Large(t)) if (0.13..0.149).contains(&t)), "{v:?}");
        // 当たる手前と、当たらない向き
        for c in [[-0.14, 0.0], [3.0, 0.0], [0.0, 2.0]] {
            let v = vanishing(&f, c, &|| false).unwrap_or_else(|e| panic!("{c:?}: {e:?}"));
            assert!(v.loops.len() == 1 && v.loops[0].iter().all(|p| abs(sub(f.at(*p).0, c)) < 1e-8), "{c:?}");
        }
    }

    /// 流して運んだ輪は、その c で直に作った輪と同じだけの大きさで、曲線の上にある
    #[test]
    fn carried_loops_stay_on_the_curve() {
        let f = real(&[(2, 0, 1.0), (0, 3, -1.0), (1, 2, 0.4), (0, 4, 0.3)]);
        for size in [1e-9, 1e-4, 0.01, 0.1] {
            let v = vanishing(&f, [size, 0.0], &|| false).unwrap();
            let far = v.loops.iter().flatten().map(|p| abs(p[1])).fold(0.0, f64::max);
            assert_eq!(v.loops.len(), 2);
            assert!((far / size.powf(1.0 / 3.0) - 1.0).abs() < 0.6, "{size}: {far}");
        }
    }

    #[test]
    fn moving_the_origin() {
        // (z − 1)² − (w + 2)³ を (1, −2) へ
        let f = real(&[(2, 0, 1.0), (1, 0, -2.0), (0, 0, -7.0), (0, 1, -12.0), (0, 2, -6.0), (0, 3, -1.0)]);
        let g = moved(&f, [[1.0, 0.0], [-2.0, 0.0]], true);
        assert_eq!(milnor_number(&g), Ok(2));
    }
}
