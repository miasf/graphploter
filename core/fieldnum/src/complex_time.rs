//! 複素の時間 $t\in\mathbb C$ の微分方程式 $\mathbf w'=\mathbf f(t,\mathbf w)$（右辺は正則）を、経路 $t=\gamma(s)$ に沿って解く。
//!
//! 点ごとに解のテイラー級数を作り、収束する円の中だけを使って次の点へ移る（解析接続そのもの）。だから、特異点の近くでは円が小さくなって
//! 刻みが縮み、特異点に当たれば進めない（[`Why::Singular`]）。同じ円の中では、経路の形によらず同じ値になる。
//!
//! - 右辺は命令の列 [`Op`]（式から作るのは使う側）。多価なのは対数だけで（√・累乗は $e^{p\ln u}$ に直してもらう）、対数の枝は、
//!   前の円の級数の値にいちばん近いものを選ぶので、経路に沿って続く
//! - 級数の係数の比から、いちばん近い特異点の位置と指数が分かる（[`Flow::singular`]）。近づいて測り直し、まわりを 1 周して値が戻るかを見る

pub use crate::pde1::Cx;
use crate::pde1::Num;
use std::f64::consts::TAU;

/// 級数の次数
pub const ORDER: usize = 30;
/// 1 歩で捨てる項の大きさ
const TINY: f64 = 1e-17;
/// 円がこれより小さければ、特異点に当たったとみる（位置の大きさとの比）
const STUCK: f64 = 1e-8;
/// 経路を半分にする深さの上限
const DEEP: usize = 48;

const ZERO: Cx = Cx { re: 0.0, im: 0.0 };
const ONE: Cx = Cx { re: 1.0, im: 0.0 };

/// 右辺の計算 1 つ。番号は前の命令の結果
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Op {
    Const(Cx),
    /// 時間 t
    Time,
    /// 未知関数の k 番目
    Value(usize),
    Add(usize, usize),
    Sub(usize, usize),
    Mul(usize, usize),
    Div(usize, usize),
    Neg(usize),
    Exp(usize),
    Ln(usize),
}

/// 複素数の指数関数
pub fn exp(z: Cx) -> Cx {
    let r = z.re.exp();
    Cx::new(r * z.im.cos(), r * z.im.sin())
}

/// 主値の対数（負の実数では虚部 π）
pub fn ln(z: Cx) -> Cx {
    let im = if z.im == 0.0 { 0.0 } else { z.im };
    Cx::new(z.re.hypot(z.im).ln(), im.atan2(z.re))
}

fn finite(z: Cx) -> bool {
    z.re.is_finite() && z.im.is_finite()
}

fn times(z: Cx, k: f64) -> Cx {
    Cx::new(z.re * k, z.im * k)
}

fn inverse(z: Cx) -> Cx {
    ONE / z
}

/// 級数の値
fn sum(c: &[Cx], h: Cx) -> Cx {
    c.iter().rev().fold(ZERO, |s, c| s * h + *c)
}

/// 経路の途中の様子
#[derive(Debug, Clone, PartialEq)]
pub struct State {
    pub t: Cx,
    pub w: Vec<Cx>,
    /// 対数の命令ごとの、続けた値（まだ無ければ主値から）
    logs: Vec<Option<Cx>>,
}

/// 点のまわりの級数
#[derive(Debug, Clone)]
struct Disc {
    center: Cx,
    w: Vec<Vec<Cx>>,
    logs: Vec<Option<Vec<Cx>>>,
    /// 使ってよい半径
    reach: f64,
}

impl Disc {
    fn at(&self, t: Cx) -> State {
        let h = t - self.center;
        State { t, w: self.w.iter().map(|c| sum(c, h)).collect(), logs: self.logs.iter().map(|c| c.as_ref().map(|c| sum(c, h))).collect() }
    }
}

/// 進めなくなったわけ
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// 解の値の決まらない点（特異点）に当たる
    Singular,
    /// 経路がつながっていない・経路の値が無い
    Broken,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stop {
    /// 進めた所の終わりの、経路の番号（0〜1）と時間
    pub s: f64,
    pub t: Cx,
    pub why: Why,
}

/// 経路に沿った点 1 つ
#[derive(Debug, Clone)]
pub struct Sample {
    pub s: f64,
    pub t: Cx,
    pub w: Vec<Cx>,
}

/// 経路に沿った解
#[derive(Debug, Clone)]
pub struct Trip {
    pub samples: Vec<Sample>,
    /// 円の中心の様子（特異点を探す種）
    pub centers: Vec<State>,
    pub end: State,
    pub stop: Option<Stop>,
}

/// 特異点のまわりを 1 周したときの様子
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    /// 値が戻り、大きさが限りなく大きくなる（位数）
    Pole(u32),
    /// 値が変わる。何周で戻るか（12 周までに戻らなければ None）と、1 周でいつも掛かる数
    Branch { turns: Option<u32>, factor: Option<Cx> },
    /// 値は戻るが、極の形でない
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Singularity {
    pub at: Cx,
    pub kind: Kind,
    /// $w\sim(t-p)^{\alpha}$ の指数の見積もり
    pub power: f64,
}

/// 微分方程式
#[derive(Debug, Clone)]
pub struct Flow {
    ops: Vec<Op>,
    /// 未知関数ごとの、導関数の値の命令
    outs: Vec<usize>,
}

impl Flow {
    pub fn new(ops: Vec<Op>, outs: Vec<usize>) -> Flow {
        Flow { ops, outs }
    }

    pub fn begin(&self, t: Cx, w: &[Cx]) -> State {
        State { t, w: w.to_vec(), logs: vec![None; self.ops.len()] }
    }

    /// 点のまわりの級数。割り算の下・対数の中が 0 なら None
    fn disc(&self, s: &State) -> Option<Disc> {
        let n = ORDER;
        let mut c: Vec<Vec<Cx>> = vec![Vec::with_capacity(n + 1); self.ops.len()];
        let mut w: Vec<Vec<Cx>> = s.w.iter().map(|v| vec![*v]).collect();
        for k in 0..n {
            for (i, op) in self.ops.iter().enumerate() {
                let conv = |a: usize, b: usize, from: usize, to: usize| (from..=to).fold(ZERO, |t, j| t + c[a][j] * c[b][k - j]);
                let v = match *op {
                    Op::Const(v) => if k == 0 { v } else { ZERO },
                    Op::Time => match k {
                        0 => s.t,
                        1 => ONE,
                        _ => ZERO,
                    },
                    Op::Value(j) => w[j][k],
                    Op::Add(a, b) => c[a][k] + c[b][k],
                    Op::Sub(a, b) => c[a][k] - c[b][k],
                    Op::Neg(a) => -c[a][k],
                    Op::Mul(a, b) => conv(a, b, 0, k),
                    Op::Div(a, b) => {
                        if c[b][0] == ZERO {
                            return None;
                        }
                        let t = (0..k).fold(c[a][k], |t, j| t - c[i][j] * c[b][k - j]);
                        t / c[b][0]
                    }
                    Op::Exp(a) => if k == 0 { exp(c[a][0]) } else { times((1..=k).fold(ZERO, |t, j| t + times(c[a][j], j as f64) * c[i][k - j]), 1.0 / k as f64) },
                    Op::Ln(a) => {
                        if c[a][0] == ZERO {
                            return None;
                        }
                        if k == 0 {
                            let main = ln(c[a][0]);
                            // 前の円の値にいちばん近い枝
                            let turns = s.logs[i].map_or(0.0, |l| ((l.im - main.im) / TAU).round());
                            Cx::new(main.re, main.im + TAU * turns)
                        } else {
                            let t = times((1..k).fold(ZERO, |t, j| t + times(c[i][j], j as f64) * c[a][k - j]), 1.0 / k as f64);
                            (c[a][k] - t) / c[a][0]
                        }
                    }
                };
                if !finite(v) {
                    return None;
                }
                c[i].push(v);
            }
            for (j, o) in self.outs.iter().enumerate() {
                let v = times(c[*o][k], 1.0 / (k + 1) as f64);
                w[j].push(v);
            }
        }
        let logs: Vec<Option<Vec<Cx>>> = self.ops.iter().zip(&c).map(|(o, c)| matches!(o, Op::Ln(_)).then(|| c.clone())).collect();
        // 終わりの 2 項が、値の大きさの TINY 倍になる所まで
        let scale = s.w.iter().map(|v| v.abs()).fold(1.0, f64::max);
        let mut reach = 1e6 * (1.0 + s.t.abs());
        for c in w.iter().chain(logs.iter().flatten()) {
            for k in c.len() - 2..c.len() {
                let size = c[k].abs();
                if size > 0.0 {
                    reach = reach.min((TINY * scale / size).powf(1.0 / k as f64));
                }
            }
        }
        Some(Disc { center: s.t, w, logs, reach })
    }

    /// 今の点での、導関数の値
    pub fn slope(&self, s: &State) -> Option<Vec<Cx>> {
        self.disc(s).map(|d| d.w.iter().map(|c| c[1]).collect())
    }

    /// 経路 `path`（番号 0〜1）に沿って解く。`s.t` は経路の始めの点。点は `n` 等分（刻みは、その間を自分で縮める）
    pub fn along(&self, s: &State, path: &dyn Fn(f64) -> Cx, n: usize) -> Trip {
        let mut out = Trip { samples: vec![Sample { s: 0.0, t: s.t, w: s.w.clone() }], centers: Vec::new(), end: s.clone(), stop: None };
        let mut disc = match self.disc(s) {
            Some(d) => d,
            None => {
                out.stop = Some(Stop { s: 0.0, t: s.t, why: Why::Singular });
                return out;
            }
        };
        out.centers.push(s.clone());
        let mut here = 0.0;
        for k in 1..=n {
            let target = k as f64 / n as f64;
            // 進む先（番号）の積み上げ。届かなければ、間を半分にする
            let mut todo = vec![(target, 0)];
            while let Some((to, deep)) = todo.pop() {
                let (p, mid) = (path(to), path(0.5 * (here + to)));
                let fits = |d: &Disc| (p - d.center).abs() <= d.reach && (mid - d.center).abs() <= d.reach;
                let ok = finite(p) && finite(mid);
                if ok && !fits(&disc) && disc.center != out.end.t {
                    match self.disc(&out.end) {
                        Some(d) => {
                            disc = d;
                            out.centers.push(out.end.clone());
                        }
                        None => {
                            out.stop = Some(Stop { s: here, t: out.end.t, why: Why::Singular });
                            return out;
                        }
                    }
                }
                if ok && disc.reach <= STUCK * (1.0 + out.end.t.abs()) {
                    out.stop = Some(Stop { s: here, t: out.end.t, why: Why::Singular });
                    return out;
                }
                if ok && fits(&disc) {
                    out.end = disc.at(p);
                    here = to;
                    if !out.end.w.iter().all(|v| finite(*v)) {
                        out.stop = Some(Stop { s: here, t: p, why: Why::Singular });
                        return out;
                    }
                    // 間に縮めた所の点も、描く線に入れる
                    out.samples.push(Sample { s: to, t: p, w: out.end.w.clone() });
                    continue;
                }
                if deep >= DEEP {
                    out.stop = Some(Stop { s: here, t: out.end.t, why: Why::Broken });
                    return out;
                }
                todo.push((to, deep + 1));
                todo.push((0.5 * (here + to), deep + 1));
            }
        }
        out
    }

    /// まっすぐ `to` へ
    pub fn straight(&self, s: &State, to: Cx) -> Result<State, Stop> {
        let from = s.t;
        let trip = self.along(s, &|u| if u >= 1.0 { to } else { from + times(to - from, u) }, 1);
        trip.stop.map_or(Ok(trip.end), Err)
    }

    /// 様子 `s` からいちばん近い特異点（係数の比が決まるとき。近づいて測り直したものだけ）
    pub fn singular(&self, s: &State) -> Option<Singularity> {
        let mut here = s.clone();
        let mut p = nearest(&self.disc(&here)?)?;
        let first = (p - here.t).abs();
        let mut steps = 0;
        loop {
            steps += 1;
            here = self.straight(&here, here.t + times(p - here.t, 0.6)).ok()?;
            let next = nearest(&self.disc(&here)?)?;
            let moved = (next - p).abs();
            p = next;
            if (p - here.t).abs() > 2.0 * first || steps > 60 {
                return None;
            }
            if moved <= 1e-10 * (1.0 + p.abs()) && (p - here.t).abs() <= 2e-2 * first {
                break;
            }
        }
        let gap = p - here.t;
        let d = self.disc(&here)?;
        let c = leading(&d)?;
        let k = c.len() - 1;
        // w の係数の比から、指数
        let power = (k as f64 - 1.0) - ((c[k] / c[k - 1]) * gap).re * k as f64;
        // まわりを回る
        let center = p;
        let turn = |s: &State| -> Option<State> {
            let from = s.t - center;
            let trip = self.along(s, &|u| if u >= 1.0 { center + from } else { center + from * exp(Cx::new(0.0, TAU * u)) }, 24);
            trip.stop.is_none().then_some(trip.end)
        };
        let same = |a: &State, b: &State| a.w.iter().zip(&b.w).all(|(x, y)| (*x - *y).abs() <= 1e-6 * (1e-3 + x.abs() + y.abs()));
        let once = turn(&here)?;
        let kind = if same(&once, &here) {
            let order = -power;
            if order > 0.5 && (order - order.round()).abs() < 1e-3 { Kind::Pole(order.round() as u32) } else { Kind::Other }
        } else {
            let mut now = once.clone();
            let mut turns = None;
            for k in 2..=12 {
                now = turn(&now)?;
                if same(&now, &here) {
                    turns = Some(k);
                    break;
                }
            }
            let ratio = once.w[0] / here.w[0];
            let twice = turn(&once).map(|t| t.w[0] / once.w[0]);
            // 1 周ごとに同じ数が掛かるときだけ（√(1+t) + 1 のような形では、掛け算にならない）
            let far = self.straight(&here, here.t + times(p - here.t, 0.5)).ok().and_then(|n| turn(&n).map(|m| m.w[0] / n.w[0]));
            let fixed = |r: Option<Cx>| r.is_some_and(|r| (r - ratio).abs() <= 1e-6);
            Kind::Branch { turns, factor: (finite(ratio) && fixed(twice) && fixed(far)).then_some(ratio) }
        };
        Some(Singularity { at: tidy(p), kind, power })
    }

    /// 経路の円の中心から見つかった特異点（重なりは 1 つ。経路の近くから順でなく、見つけた順）
    pub fn found(&self, trip: &Trip) -> Vec<Singularity> {
        let mut out: Vec<Singularity> = Vec::new();
        let step = trip.centers.len().div_ceil(40).max(1);
        for s in trip.centers.iter().step_by(step) {
            // もう見つけた点が、この円のいちばん近い特異点なら、調べ直さない
            let Some(p) = self.disc(s).as_ref().and_then(nearest) else { continue };
            if out.iter().any(|q| (q.at - p).abs() <= 1e-3 * (p - s.t).abs()) {
                continue;
            }
            if let Some(f) = self.singular(s) {
                if !out.iter().any(|q| (q.at - f.at).abs() <= 1e-6 * (1.0 + f.at.abs())) {
                    out.push(f);
                }
            }
        }
        out
    }
}

/// 丸めの誤差だけの成分を 0 に
fn tidy(p: Cx) -> Cx {
    let small = 1e-9 * (1.0 + p.abs());
    let near = |v: f64| if (v - v.round()).abs() < small { v.round() + 0.0 } else { v };
    Cx::new(near(p.re), near(p.im))
}

/// 終わりのほうの係数がいちばん大きい未知関数の係数（多項式になっているものは除く）
fn leading(d: &Disc) -> Option<&Vec<Cx>> {
    // 特異点があれば、どの成分にも同じ位置で出る。指数を言うのは 1 つ目の成分なので、そちらを先に
    d.w.iter().find(|c| c[c.len() - 3..].iter().all(|v| v.abs() > 0.0))
}

/// 係数の比から、いちばん近い特異点の位置: $c_k/c_{k-1}=\frac{k-1-\alpha}{k\,p}$ なので $k r_k-(k-1)r_{k-1}=1/p$
fn nearest(d: &Disc) -> Option<Cx> {
    let c = leading(d)?;
    let ratio = |k: usize| times(c[k] / c[k - 1], k as f64);
    let guess = |k: usize| inverse(ratio(k) - ratio(k - 1));
    let n = c.len() - 1;
    let (a, b) = (guess(n), guess(n - 1));
    let ok = finite(a) && finite(b) && (a - b).abs() <= 0.1 * a.abs() && a.abs() < 1e4 * (1.0 + d.center.abs());
    ok.then(|| d.center + a)
}

/// 閉じた折れ線が点 `p` を回る回数（線の上なら None）
pub fn winding(line: &[Cx], p: Cx) -> Option<i64> {
    let mut total = 0.0;
    let size = line.iter().map(|z| (*z - p).abs()).fold(0.0, f64::max);
    for k in 0..line.len() {
        let (a, b) = (line[k] - p, line[(k + 1) % line.len()] - p);
        if a.abs() <= 1e-9 * size || b.abs() <= 1e-9 * size {
            return None;
        }
        let q = b / a;
        let turn = q.im.atan2(q.re);
        // 1 本の線で半周するのは、点を通る線
        if turn.abs() > 3.1415 {
            return None;
        }
        total += turn;
    }
    let n = (total / TAU).round();
    ((total / TAU - n).abs() < 1e-6).then_some(n as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(re: f64, im: f64) -> Cx {
        Cx::new(re, im)
    }

    fn near(a: Cx, b: Cx, tol: f64) {
        assert!((a - b).abs() <= tol * (1.0 + b.abs()), "{a:?} と {b:?}");
    }

    /// w' = w²
    fn square() -> Flow {
        Flow::new(vec![Op::Value(0), Op::Mul(0, 0)], vec![1])
    }

    /// w' = 1/(2w)
    fn root() -> Flow {
        Flow::new(vec![Op::Const(c(0.5, 0.0)), Op::Value(0), Op::Div(0, 1)], vec![2])
    }

    fn arc(center: Cx, from: Cx, angle: f64) -> impl Fn(f64) -> Cx {
        move |u| center + (from - center) * exp(c(0.0, angle * u))
    }

    #[test]
    fn a_pole_does_not_care_which_side_the_path_passes() {
        let f = square();
        let s = f.begin(ZERO, &[ONE]);
        for angle in [std::f64::consts::PI, -std::f64::consts::PI] {
            let t = f.along(&s, &arc(ONE, ZERO, angle), 100);
            assert!(t.stop.is_none());
            // 1/(1−2) = −1
            near(t.end.w[0], c(-1.0, 0.0), 1e-12);
            // 途中も解の式と同じ
            for p in &t.samples {
                near(p.w[0], inverse(ONE - p.t), 1e-12);
            }
            let found = f.found(&t);
            assert_eq!(found.len(), 1, "{found:?}");
            assert_eq!((found[0].at, found[0].kind), (ONE, Kind::Pole(1)));
        }
        // まっすぐ行けば、特異点に当たる
        let stop = f.straight(&s, c(2.0, 0.0)).unwrap_err();
        assert_eq!(stop.why, Why::Singular);
        near(stop.t, ONE, 1e-4);
    }

    #[test]
    fn a_square_root_changes_its_sign_after_one_turn() {
        let f = root();
        let s = f.begin(ZERO, &[ONE]);
        let one = f.along(&s, &arc(c(-1.0, 0.0), ZERO, TAU), 200);
        near(one.end.w[0], c(-1.0, 0.0), 1e-12);
        let two = f.along(&s, &arc(c(-1.0, 0.0), ZERO, 2.0 * TAU), 200);
        near(two.end.w[0], ONE, 1e-12);
        let found = f.found(&one);
        assert_eq!(found.len(), 1);
        near(found[0].at, c(-1.0, 0.0), 1e-9);
        assert!((found[0].power - 0.5).abs() < 1e-3);
        let Kind::Branch { turns: Some(2), factor: Some(k) } = found[0].kind else { panic!("{found:?}") };
        near(k, c(-1.0, 0.0), 1e-6);
    }

    #[test]
    fn tangent_has_many_poles() {
        // w' = 1 + w²
        let f = Flow::new(vec![Op::Const(ONE), Op::Value(0), Op::Mul(1, 1), Op::Add(0, 2)], vec![3]);
        let s = f.begin(ZERO, &[ZERO]);
        let half = std::f64::consts::FRAC_PI_2;
        let t = f.along(&s, &arc(c(half, 0.0), ZERO, -std::f64::consts::PI), 100);
        // tan π = 0
        assert!(t.end.w[0].abs() < 1e-12);
        let found = f.found(&t);
        assert!(found.iter().any(|p| (p.at - c(half, 0.0)).abs() < 1e-8 && p.kind == Kind::Pole(1)), "{found:?}");
        // tan i = i tanh 1
        near(f.straight(&s, c(0.0, 1.0)).unwrap().w[0], c(0.0, 1f64.tanh()), 1e-13);
    }

    #[test]
    fn a_second_order_equation_and_an_entire_one() {
        // w'' = −w: cos t
        let f = Flow::new(vec![Op::Value(0), Op::Value(1), Op::Neg(0)], vec![1, 2]);
        let s = f.begin(ZERO, &[ONE, ZERO]);
        let end = f.straight(&s, c(0.0, 1.0)).unwrap();
        near(end.w[0], c(1f64.cosh(), 0.0), 1e-13);
        near(end.w[1], c(0.0, -(1f64.sinh())), 1e-13);
        let trip = f.along(&s, &arc(c(1.0, 0.0), ZERO, TAU), 50);
        near(trip.end.w[0], ONE, 1e-12);
        assert!(f.found(&trip).is_empty());
        // w' = w を遠くまで
        let g = Flow::new(vec![Op::Value(0)], vec![0]);
        near(g.straight(&g.begin(ZERO, &[ONE]), c(3.0, 4.0)).unwrap().w[0], exp(c(3.0, 4.0)), 1e-12);
    }

    #[test]
    fn a_logarithm_never_comes_back() {
        // w' = 1/(1+t): ln(1+t)
        let f = Flow::new(vec![Op::Const(ONE), Op::Time, Op::Add(0, 1), Op::Div(0, 2)], vec![3]);
        let s = f.begin(ZERO, &[ZERO]);
        let t = f.along(&s, &arc(c(-1.0, 0.0), ZERO, TAU), 60);
        near(t.end.w[0], c(0.0, TAU), 1e-12);
        assert_eq!(f.found(&t)[0].kind, Kind::Branch { turns: None, factor: None });
        // 右辺に対数: w' = ln(1+t)/(1+t) = (ln²(1+t)/2)'。1 周で −2π²
        let g = Flow::new(vec![Op::Const(ONE), Op::Time, Op::Add(0, 1), Op::Ln(2), Op::Div(3, 2)], vec![4]);
        let t = g.along(&g.begin(ZERO, &[ZERO]), &arc(c(-1.0, 0.0), ZERO, TAU), 60);
        near(t.end.w[0], c(-0.5 * TAU * TAU, 0.0), 1e-11);
    }

    #[test]
    fn other_orders_and_roots() {
        // w' = 2 w^(3/2) = 2 e^{1.5 ln w}: 1/(1−t)²
        let f = Flow::new(vec![Op::Value(0), Op::Ln(0), Op::Const(c(1.5, 0.0)), Op::Mul(2, 1), Op::Exp(3), Op::Const(c(2.0, 0.0)), Op::Mul(5, 4)], vec![6]);
        let t = f.along(&f.begin(ZERO, &[ONE]), &arc(ONE, ZERO, std::f64::consts::PI), 60);
        near(t.end.w[0], ONE, 1e-11);
        assert_eq!(f.found(&t)[0].kind, Kind::Pole(2));
        // w' = 1/(3w²): ∛(1+t) は 3 周で戻る
        let f = Flow::new(vec![Op::Const(c(1.0 / 3.0, 0.0)), Op::Value(0), Op::Mul(1, 1), Op::Div(0, 2)], vec![3]);
        let t = f.along(&f.begin(ZERO, &[ONE]), &arc(c(-1.0, 0.0), ZERO, TAU), 60);
        near(t.end.w[0], exp(c(0.0, TAU / 3.0)), 1e-11);
        assert!(matches!(f.found(&t)[0].kind, Kind::Branch { turns: Some(3), factor: Some(_) }));
        // w² の無い定数の解に、特異点は無い
        let f = square();
        assert!(f.found(&f.along(&f.begin(ZERO, &[ZERO]), &|u| c(u, 0.0), 10)).is_empty());
    }

    #[test]
    fn a_broken_path_is_said() {
        let f = square();
        let t = f.along(&f.begin(ZERO, &[ONE]), &|u| if u < 0.5 { c(0.0, u) } else { c(0.0, u + 5.0) }, 16);
        assert_eq!(t.stop.map(|s| s.why), Some(Why::Broken));
    }

    #[test]
    fn winding_numbers() {
        let line: Vec<Cx> = (0..60).map(|k| exp(c(0.0, TAU * k as f64 / 60.0))).collect();
        assert_eq!(winding(&line, ZERO), Some(1));
        assert_eq!(winding(&line, c(2.0, 0.0)), Some(0));
        assert_eq!(winding(&line, ONE), None);
        assert_eq!(winding(&line.iter().rev().copied().collect::<Vec<_>>(), ZERO), Some(-1));
    }
}
