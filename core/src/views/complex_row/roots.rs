//! $f(z)=w$ となる点を、範囲の中で全部探す（文書 44 の CN8）。
//!
//! - **正則な関数**: $f-w$ を、極の無い関数どうしの分数 $N/D$ に直す（[`split`]）。極が無いので、$N$ が範囲の縁を 1 周する間に 0 のまわりを
//!   回る数は、中の解の数（重複度込み）にちょうど等しい（偏角の原理）。範囲を 4 つに割りながら数え、1 個になったらニュートン法で詰める（[`Hunt`]）。
//!   見つけた解の重複度の和と、縁で数えた数を最後に照らし合わせる
//! - **√・ln・$\bar z$ などが外側にある関数**: $\sqrt u=w$ を $u=w^2$ のように 1 枚ずつ外す（[`peel`]）。主値が $w$ にならない候補（$\sqrt u=-1$）は捨てる。
//!   $\lvert u\rvert=r$・$\operatorname{Re}u=r$ のように点の並びにならないものは断る
//! - どちらでもない関数: 格子の点からのニュートン法。数え漏れは確かめられないと答える

use crate::branch::carry;
use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use num_complex::Complex64 as C;
use std::f64::consts::TAU;

/// 複素数の変数の名前（式には書けない）
pub const Z: &str = "@z";
const ZERO: C = C::new(0.0, 0.0);
const ONE: C = C::new(1.0, 0.0);
/// 並べる解の数。これより多ければ、個数だけを答える
const LISTED: i64 = 2000;
/// 1 つの頼みで計算する点の数の上限
const BUDGET: usize = 4_000_000;
/// 分数に直した式の大きさの上限
const NODES: usize = 20_000;

pub type Rect = [f64; 4];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Root {
    pub at: C,
    /// 重複度。0 は、言えない（正則でない・分岐点）
    pub order: u32,
    /// 範囲の縁の上
    pub edge: bool,
}

/// 数え漏れを確かめられなかった理由
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Doubt {
    /// 枝の切れ目か、正則でない所がある
    NotHolomorphic,
    /// $e^{1/z}$ のような、近くに解が限りなく集まりうる点がある
    Essential,
    /// 縁で値を計算できない（大きすぎる・無い）
    Values,
    /// 数と見つけた解が合わない・計算が長すぎる
    Mismatch,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Answer {
    /// 全部（縁で数えた個数と合った）
    All(Vec<Root>),
    /// 見つけたものだけ
    Some(Vec<Root>, Doubt),
    /// 多すぎるので、個数だけ
    Many(i64),
    /// どの点でも成り立つ
    Everywhere,
    /// 点の並びにならない（曲線・領域）
    Curve,
}

fn num(v: C) -> Expr {
    let i = |v: f64| Expr::Bin(BinOp::Mul, Box::new(real(v)), Box::new(Expr::Const(Constant::I)));
    if v.im == 0.0 { real(v.re) } else { bin(BinOp::Add, real(v.re), i(v.im)) }
}

fn real(v: f64) -> Expr {
    if v < 0.0 { Expr::Neg(Box::new(Expr::Num(-v))) } else { Expr::Num(v) }
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

fn is_num(e: &Expr, v: f64) -> bool {
    matches!(e, Expr::Num(n) if *n == v)
}

fn mul(a: Expr, b: Expr) -> Expr {
    match (is_num(&a, 1.0), is_num(&b, 1.0)) {
        (true, _) => b,
        (_, true) => a,
        _ => bin(BinOp::Mul, a, b),
    }
}

fn size(e: &Expr) -> usize {
    let n = std::cell::Cell::new(0usize);
    e.rewrite(&|_| {
        n.set(n.get() + 1);
        None
    });
    n.get()
}

fn finite(z: C) -> bool {
    z.re.is_finite() && z.im.is_finite()
}

fn uses(e: &Expr) -> bool {
    e.uses_var(Z)
}

/// z を使わない式の値
fn constant(e: &Expr, params: &Params) -> Option<C> {
    let p = Program::compile_with(e, &[], params).ok()?;
    let mut out = [ZERO];
    p.eval_batch(&[], &mut out);
    finite(out[0]).then_some(out[0])
}

/// $x+iy$ の形を 1 つの変数 [`Z`] にした式。x・y がほかの形で残れば None
pub fn in_z(e: &Expr, vars: [&str; 2]) -> Option<Expr> {
    let is = |e: &Expr, n: &str| matches!(e, Expr::Var(v) if v == n);
    let out = e.rewrite(&|x| match x {
        Expr::Bin(BinOp::Add, a, b) if is(a, vars[0]) => match &**b {
            Expr::Bin(BinOp::Mul, i, y) if matches!(**i, Expr::Const(Constant::I)) && is(y, vars[1]) => Some(Expr::Var(Z.into())),
            _ => None,
        },
        _ => None,
    });
    (!out.uses_var(vars[0]) && !out.uses_var(vars[1])).then_some(out)
}

/// 極の無い関数 2 つの分数 (N, D)。`holes` には、$e^{1/z}$ のように分数に直せない所の分母を集める。直せなければ None
fn split(e: &Expr, params: &Params, holes: &mut Vec<Expr>) -> Option<(Expr, Expr)> {
    let one = || Expr::Num(1.0);
    if !uses(e) {
        constant(e, params)?;
        return Some((e.clone(), one()));
    }
    let fits = |(n, d): (Expr, Expr)| (size(&n) + size(&d) <= NODES).then_some((n, d));
    match e {
        Expr::Var(_) => Some((e.clone(), one())),
        Expr::Neg(a) => split(a, params, holes).map(|(n, d)| (Expr::Neg(Box::new(n)), d)),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let ((p, q), (r, s)) = (split(a, params, holes)?, split(b, params, holes)?);
            fits(if q == s { (bin(*op, p, r), q) } else { (bin(*op, mul(p, s.clone()), mul(r, q.clone())), mul(q, s)) })
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            let ((p, q), (r, s)) = (split(a, params, holes)?, split(b, params, holes)?);
            fits((mul(p, r), mul(q, s)))
        }
        Expr::Bin(BinOp::Div, a, b) => {
            let ((p, q), (r, s)) = (split(a, params, holes)?, split(b, params, holes)?);
            fits((mul(p, s), mul(q, r)))
        }
        Expr::Bin(BinOp::Pow, a, b) if !uses(b) => {
            let n = constant(b, params)?;
            if n.im != 0.0 || n.re.fract() != 0.0 || n.re.abs() > 1e4 {
                return None;
            }
            let (p, q) = split(a, params, holes)?;
            let (p, q) = if n.re < 0.0 { (q, p) } else { (p, q) };
            let up = |e: Expr| match n.re.abs() {
                0.0 => one(),
                1.0 => e,
                k if !is_num(&e, 1.0) => bin(BinOp::Pow, e, Expr::Num(k)),
                _ => e,
            };
            Some((up(p), up(q)))
        }
        // a^z
        Expr::Bin(BinOp::Pow, a, b) if !uses(a) && constant(a, params)? != ZERO => {
            whole(b, params, holes)?;
            Some((e.clone(), one()))
        }
        Expr::Call(f, args) => {
            use Func::*;
            let at = args.last()?;
            if args[..args.len() - 1].iter().any(uses) {
                return None;
            }
            whole(at, params, holes)?;
            let call = |f: Func| Expr::Call(f, vec![at.clone()]);
            let index = |low: f64| args.len() == 2 && constant(&args[0], params).is_some_and(|n| n.im == 0.0 && n.re.fract() == 0.0 && n.re >= low);
            match (f, args.len()) {
                (Exp | Sin | Cos | Sinh | Cosh | Sinc | Erf | Erfc | Erfi | Dawson | FresnelS | FresnelC | SinInt | SinhInt | AiryAi | AiryBi | AiryAiPrime | AiryBiPrime, 1) => {
                    Some((e.clone(), one()))
                }
                (BesselJ | BesselI, 2) if index(f64::NEG_INFINITY) => Some((e.clone(), one())),
                (HermiteH | ChebyshevT | ChebyshevU | LegendreP | LaguerreL, 2) if index(0.0) => Some((e.clone(), one())),
                (Tan, 1) => Some((call(Sin), call(Cos))),
                (Cot, 1) => Some((call(Cos), call(Sin))),
                (Sec, 1) => Some((one(), call(Cos))),
                (Csc, 1) => Some((one(), call(Sin))),
                (Tanh, 1) => Some((call(Sinh), call(Cosh))),
                _ => None,
            }
        }
        _ => None,
    }
}

/// 引数 `e` が正則か。極があれば、その分母を `holes` に
fn whole(e: &Expr, params: &Params, holes: &mut Vec<Expr>) -> Option<()> {
    let (_, d) = split(e, params, holes)?;
    if uses(&d) {
        holes.push(d);
    }
    Some(())
}

/// 正則な関数と、その微分
struct Smooth {
    params: Params,
    exprs: Vec<Expr>,
    progs: Vec<Program>,
}

impl Smooth {
    fn new(e: &Expr, params: &Params) -> Option<Smooth> {
        let mut s = Smooth { params: params.clone(), exprs: vec![e.clone()], progs: Vec::new() };
        s.progs.push(s.compile(e)?);
        s.order(1)?;
        Some(s)
    }

    fn compile(&self, e: &Expr) -> Option<Program> {
        let z = bin(BinOp::Add, Expr::Var("@x".into()), bin(BinOp::Mul, Expr::Const(Constant::I), Expr::Var("@y".into())));
        let put = e.substitute(&|v| (v == Z).then(|| z.clone()));
        let p = Program::compile_with(&put, &["@x", "@y"], &self.params).ok()?;
        crate::expand::note_params(p.used_params());
        Some(p)
    }

    /// k 階の微分を用意する
    fn order(&mut self, k: usize) -> Option<()> {
        while self.progs.len() <= k {
            let d = crate::diff::diff(self.exprs.last()?, Z).ok().filter(|d| size(d) <= NODES)?;
            self.progs.push(self.compile(&d)?);
            self.exprs.push(d);
        }
        Some(())
    }

    fn at(&self, k: usize, zs: &[C]) -> Vec<C> {
        let (xs, ys): (Vec<f64>, Vec<f64>) = zs.iter().map(|z| (z.re, z.im)).unzip();
        let mut out = vec![ZERO; zs.len()];
        self.progs[k].eval_batch(&[&xs, &ys], &mut out);
        out
    }

    fn one(&self, k: usize, z: C) -> C {
        self.at(k, &[z])[0]
    }

    /// $f^{(k)}$ の零点を、z から
    fn newton(&self, k: usize, mut z: C, scale: f64) -> Option<C> {
        let start = z;
        for _ in 0..60 {
            let v = self.one(k, z);
            if v == ZERO {
                return Some(z);
            }
            let step = v / self.one(k + 1, z);
            if !finite(step) || (z - step - start).norm() > 4.0 * scale {
                return None;
            }
            z -= step;
            if step.norm() <= 4e-16 * (z.norm() + 1e-3 * scale) {
                return Some(z);
            }
        }
        // 丸めで最後の桁が揺れているだけなら、よい
        let last = self.one(k, z) / self.one(k + 1, z);
        (last.norm() <= 1e-11 * (z.norm() + scale)).then_some(z)
    }
}

enum Fail {
    /// 縁の上（すぐ近く）に零点
    Zero,
    Values,
    Budget,
}

struct Hunt<'a> {
    f: &'a mut Smooth,
    /// 範囲の大きさ
    scale: f64,
    used: usize,
    out: Vec<Root>,
}

impl Hunt<'_> {
    /// 四角の縁を左回りに 1 周する間に、値が 0 のまわりを回る数。となりの点へ動く間の向きの変わり方を、微分の大きさから 1 rad より小さく保つ
    fn wound(&mut self, r: Rect) -> Result<i64, Fail> {
        let corners = [C::new(r[0], r[2]), C::new(r[1], r[2]), C::new(r[1], r[3]), C::new(r[0], r[3])];
        let mut total = 0.0;
        for k in 0..4 {
            let (a, b) = (corners[k], corners[(k + 1) % 4]);
            let long = (b - a).norm();
            let point = |t: f64| a + (b - a) * t;
            let ts: Vec<f64> = (0..=32).map(|k| k as f64 / 32.0).collect();
            let mut now = self.sample(&ts, &point)?;
            let mut done = Vec::new();
            while !now.is_empty() {
                let mut mids = Vec::new();
                let mut open = Vec::new();
                for w in now.chunks_exact(2) {
                    let ((s, u, du), (t, v, dv)) = (w[0], w[1]);
                    let h = (t - s) * long;
                    let calm = du.norm() * h <= 0.6 * u.norm() && dv.norm() * h <= 0.6 * v.norm() && (v - u).norm() <= 0.8 * u.norm().min(v.norm());
                    if calm {
                        done.push((v / u).arg());
                    } else if h <= 1e-10 * self.scale || t - s < 1e-13 {
                        return Err(Fail::Zero);
                    } else {
                        mids.push(0.5 * (s + t));
                        open.push((w[0], w[1]));
                    }
                }
                let got = self.values(&mids, &point)?;
                now = open.into_iter().zip(got).flat_map(|((a, b), m)| [a, m, m, b]).collect();
            }
            total += done.iter().sum::<f64>();
        }
        Ok((total / TAU).round() as i64)
    }

    fn values(&mut self, ts: &[f64], point: &impl Fn(f64) -> C) -> Result<Vec<(f64, C, C)>, Fail> {
        self.used += ts.len();
        if self.used > BUDGET {
            return Err(Fail::Budget);
        }
        let zs: Vec<C> = ts.iter().map(|t| point(*t)).collect();
        let (v, d) = (self.f.at(0, &zs), self.f.at(1, &zs));
        if v.iter().chain(&d).any(|v| !finite(*v)) {
            return Err(Fail::Values);
        }
        Ok(ts.iter().zip(v).zip(d).map(|((t, v), d)| (*t, v, d)).collect())
    }

    /// 並びの、となりどうしの組（2 つずつ）
    fn sample(&mut self, ts: &[f64], point: &impl Fn(f64) -> C) -> Result<Vec<(f64, C, C)>, Fail> {
        let v = self.values(ts, point)?;
        Ok(v.windows(2).flat_map(|w| [w[0], w[1]]).collect())
    }

    /// 四角の中の n 個を、全部見つける
    fn search(&mut self, r: Rect, n: i64) -> Result<(), Fail> {
        if n <= 0 {
            // 極が無いので、負の数にはならない（なれば、値の計算がおかしい）
            return if n == 0 { Ok(()) } else { Err(Fail::Values) };
        }
        let (w, h) = (r[1] - r[0], r[3] - r[2]);
        let side = w.max(h);
        let middle = C::new(0.5 * (r[0] + r[1]), 0.5 * (r[2] + r[3]));
        if n == 1 || side <= 0.26 * self.scale {
            if let Some(z) = self.single(middle, n as usize, side, r) {
                self.out.push(Root { at: z, order: n as u32, edge: false });
                return Ok(());
            }
        }
        if side <= 1e-7 * self.scale {
            // 近すぎて分けられない n 個: 位置はどれも同じに見える
            self.out.push(Root { at: middle, order: n as u32, edge: false });
            return Ok(());
        }
        // 解が割る線に乗らないように、真ん中から少しずらし、乗ったらずらし直す
        for shift in [0.0137, -0.0291, 0.0613, -0.1077, 0.1531, -0.2113] {
            let at = |lo: f64, hi: f64, s: f64| lo + (hi - lo) * (0.5 + s);
            // 細長い四角は、長い方だけを割る
            let xs = if w < 0.4 * h { vec![r[0], r[1]] } else { vec![r[0], at(r[0], r[1], shift), r[1]] };
            let ys = if h < 0.4 * w { vec![r[2], r[3]] } else { vec![r[2], at(r[2], r[3], -0.83 * shift), r[3]] };
            let parts: Vec<Rect> = xs.windows(2).flat_map(|x| ys.windows(2).map(move |y| [x[0], x[1], y[0], y[1]])).collect();
            let mut counts = Vec::new();
            for p in &parts {
                match self.wound(*p) {
                    Ok(k) => counts.push(k),
                    Err(Fail::Zero) => break,
                    Err(e) => return Err(e),
                }
            }
            if counts.len() < parts.len() || counts.iter().sum::<i64>() != n {
                continue;
            }
            for (p, k) in parts.iter().zip(counts) {
                self.search(*p, k)?;
            }
            return Ok(());
        }
        Err(Fail::Zero)
    }

    /// 四角 `r` の中の n 個が、1 点に重なっているなら、その点。$f^{(n-1)}$ の零点で、$n-1$ 階までの微分がすべて 0 の所
    fn single(&mut self, from: C, n: usize, side: f64, r: Rect) -> Option<C> {
        if n > 40 {
            return None;
        }
        self.f.order(n)?;
        let slack = 1e-9 * self.scale;
        let z = self.f.newton(n - 1, from, side).filter(|z| z.re >= r[0] - slack && z.re <= r[1] + slack && z.im >= r[2] - slack && z.im <= r[3] + slack)?;
        if n == 1 {
            return Some(z);
        }
        let mut fact = 1.0;
        let c: Vec<f64> = (0..=n)
            .map(|k| {
                fact *= k.max(1) as f64;
                self.f.one(k, z).norm() / fact
            })
            .collect();
        // 係数 c_k ζ^k の並び。離れ ρ の n 個の解なら c_0 は ρⁿ cₙ ほど
        let unit = side.min(1.0);
        (c[n] > 0.0 && (0..n).all(|k| c[k] <= 1e-11 * c[n] * (unit.powi((n - k) as i32)).max(1e-4 * (1.0 + z.norm()).powi((n - k) as i32)))).then_some(z)
    }
}

/// 極の無い関数 `n` の零点（範囲の縁の上も）
fn zeros(n: &Expr, rect: Rect, params: &Params) -> Answer {
    let doubt = |d| Answer::Some(Vec::new(), d);
    let Some(mut f) = Smooth::new(n, params) else { return doubt(Doubt::Mismatch) };
    let (w, h) = (rect[1] - rect[0], rect[3] - rect[2]);
    let scale = w.max(h);
    // どこでも 0
    let probe: Vec<C> = (0..12).map(|k| C::new(rect[0] + w * (0.0831 * k as f64 + 0.031), rect[2] + h * ((0.3819 * k as f64 + 0.117) % 1.0))).collect();
    if f.at(0, &probe).iter().zip(f.at(1, &probe)).all(|(v, d)| v.norm() <= 1e-13 && d.norm() <= 1e-13) {
        return Answer::Everywhere;
    }
    let mut hunt = Hunt { f: &mut f, scale, used: 0, out: Vec::new() };
    // 縁の上に解があれば、少し広げて数える（外へはみ出した解は、見つけてから除く）
    let mut why = Doubt::Mismatch;
    for grow in [0.0, 1.3e-4, 3.1e-4, 7.7e-4, 1.9e-3] {
        let e = grow * scale;
        let r = [rect[0] - e, rect[1] + 1.07 * e, rect[2] - 0.93 * e, rect[3] + 1.13 * e];
        let count = match hunt.wound(r) {
            Ok(k) => k,
            Err(Fail::Zero) => continue,
            Err(Fail::Values) => return doubt(Doubt::Values),
            Err(Fail::Budget) => return doubt(Doubt::Mismatch),
        };
        if count > LISTED {
            return Answer::Many(count);
        }
        hunt.out.clear();
        if let Err(e) = hunt.search(r, count) {
            why = if matches!(e, Fail::Values) { Doubt::Values } else { Doubt::Mismatch };
        }
        let mut out = std::mem::take(&mut hunt.out);
        let full = out.iter().map(|r| r.order as i64).sum::<i64>() == count;
        let near = 1e-9 * scale;
        let gap = |z: C| (z.re - rect[0]).min(rect[1] - z.re).min(z.im - rect[2]).min(rect[3] - z.im);
        out.retain(|r| gap(r.at) >= -near);
        for r in &mut out {
            r.edge = gap(r.at) <= near;
            // 軸の上の解の、丸めの誤差
            let tidy = |v: f64| if v.abs() <= 1e-14 * scale { 0.0 } else { v };
            r.at = C::new(tidy(r.at.re), tidy(r.at.im));
        }
        return if full { Answer::All(out) } else { Answer::Some(out, why) };
    }
    doubt(why)
}

/// 正則な関数の方程式 $e=0$（`e` は [`Z`] の式）
fn holomorphic(e: &Expr, rect: Rect, params: &Params) -> Option<Answer> {
    let mut holes = Vec::new();
    let (n, d) = split(e, params, &mut holes)?;
    for h in &holes {
        match zeros(h, rect, params) {
            Answer::All(v) if v.is_empty() => {}
            _ => return Some(Answer::Some(Vec::new(), Doubt::Essential)),
        }
    }
    let answer = zeros(&n, rect, params);
    if !uses(&d) {
        return Some(answer);
    }
    // 分母も 0 になる点は、値が無い（(z² − 1)/(z − 1) = 2 の z = 1 は解でない）
    let keep = |v: Vec<Root>| -> Vec<Root> {
        let Some(den) = Smooth::new(&d, params) else { return v };
        let near = |z: C| {
            let (q, dq) = (den.one(0, z), den.one(1, z));
            q == ZERO || q.norm() <= 1e-9 * (1.0 + z.norm()) * dq.norm() || (q.norm() <= 1e-11 && dq.norm() <= 1e-5)
        };
        v.into_iter().filter(|r| !near(r.at)).collect()
    };
    Some(match answer {
        Answer::All(v) => Answer::All(keep(v)),
        Answer::Some(v, d) => Answer::Some(keep(v), d),
        a => a,
    })
}

/// $f(z)=w$ の外側を 1 枚外した、$u(z)=w'$ の並び。空なら解は無い
enum Peeled {
    Next(Vec<(Expr, C)>),
    Curve,
    No,
}

/// `order` は、外しても重複度が変わらないか
fn peel(e: &Expr, w: C, params: &Params, order: &mut bool) -> Peeled {
    let next = |e: &Expr, w: C| if finite(w) { Peeled::Next(vec![(e.clone(), w)]) } else { Peeled::Next(Vec::new()) };
    let value = |e: &Expr| constant(e, params);
    // 主値の値が w になるものだけ（丸めの誤差だけ軸から離れた数は、軸の上とみなす）
    let main = |f: &dyn Fn(C) -> Option<C>, u: C| -> Option<C> {
        let tidy = |a: f64, b: f64| if a.abs() <= 1e-13 * b.abs() { 0.0 } else { a };
        let u = C::new(tidy(u.re, u.im), tidy(u.im, u.re));
        f(u).is_some_and(|v| (v - w).norm() <= 1e-9 * (1.0 + w.norm())).then_some(u)
    };
    match e {
        Expr::Neg(a) => next(a, -w),
        Expr::Bin(BinOp::Add, a, b) if !uses(a) => value(a).map_or(Peeled::No, |c| next(b, w - c)),
        Expr::Bin(BinOp::Add, a, b) if !uses(b) => value(b).map_or(Peeled::No, |c| next(a, w - c)),
        Expr::Bin(BinOp::Sub, a, b) if !uses(a) => value(a).map_or(Peeled::No, |c| next(b, c - w)),
        Expr::Bin(BinOp::Sub, a, b) if !uses(b) => value(b).map_or(Peeled::No, |c| next(a, w + c)),
        Expr::Bin(BinOp::Mul, a, b) if !uses(a) || !uses(b) => {
            let (c, u) = if uses(b) { (a, b) } else { (b, a) };
            match value(c) {
                Some(c) if c != ZERO => next(u, w / c),
                _ => Peeled::No,
            }
        }
        Expr::Bin(BinOp::Div, a, b) if !uses(b) => value(b).map_or(Peeled::No, |c| next(a, w * c)),
        Expr::Bin(BinOp::Div, a, b) if !uses(a) => match value(a) {
            Some(c) if c != ZERO => if w == ZERO { Peeled::Next(Vec::new()) } else { next(b, c / w) },
            _ => Peeled::No,
        },
        Expr::Bin(BinOp::Pow, a, b) if !uses(b) => {
            let Some(p) = value(b).filter(|p| p.im == 0.0 && p.re != 0.0) else { return Peeled::No };
            let p = p.re;
            if w == ZERO {
                *order = false;
                return if p > 0.0 { next(a, ZERO) } else { Peeled::Next(Vec::new()) };
            }
            // u^p = w: 主値の偏角 arg u ∈ (−π, π] で p·arg u = arg w + 2πk
            if p.abs() > 1e3 {
                return Peeled::No;
            }
            let last = (p.abs() / 2.0).ceil() as i64 + 1;
            let mut list: Vec<C> = Vec::new();
            for k in -last..=last {
                let arg = (w.arg() + TAU * k as f64) / p;
                if arg > -std::f64::consts::PI - 1e-12 && arg <= std::f64::consts::PI + 1e-12 {
                    let u = C::from_polar(w.norm().powf(1.0 / p), arg);
                    let power = |u: C| Some(if u.im == 0.0 && u.re < 0.0 { C::from_polar((-u.re).powf(p), std::f64::consts::PI * p) } else { u.powf(p) });
                    if let Some(u) = main(&power, u).filter(|u| list.iter().all(|v| (v - u).norm() > 1e-9 * u.norm())) {
                        list.push(u);
                    }
                }
            }
            Peeled::Next(list.into_iter().map(|u| ((**a).clone(), u)).collect())
        }
        Expr::Call(f, args) if args.len() == 1 => {
            let u = &args[0];
            // Log は ln(u + 0i) と読んである
            let u = crate::contour::principal::argument(e).unwrap_or(u);
            let run = |f: Func| {
                move |u: C| {
                    let call = Expr::Call(f, vec![bin(BinOp::Add, Expr::Var("@x".into()), bin(BinOp::Mul, Expr::Const(Constant::I), Expr::Var("@y".into())))]);
                    let p = Program::compile_with(&call, &["@x", "@y"], &Params::default()).ok()?;
                    let mut out = [ZERO];
                    p.eval_batch(&[&[u.re], &[u.im]], &mut out);
                    Some(out[0])
                }
            };
            let back = match f {
                Func::Sqrt => w * w,
                Func::Ln => w.exp(),
                Func::Log10 => (w * std::f64::consts::LN_10).exp(),
                Func::Asin => w.sin(),
                Func::Acos => w.cos(),
                Func::Atan => w.tan(),
                Func::Asinh => w.sinh(),
                Func::Acosh => w.cosh(),
                Func::Atanh => w.tanh(),
                Func::Conj => {
                    *order = false;
                    return next(u, w.conj());
                }
                Func::Abs | Func::Re | Func::Im | Func::Arg => {
                    *order = false;
                    let flat = w.im.abs() <= 1e-13 * w.re.abs();
                    if !flat && w != ZERO || *f == Func::Abs && w.re < 0.0 || *f == Func::Arg && w.re.abs() > std::f64::consts::PI + 1e-12 {
                        return Peeled::Next(Vec::new());
                    }
                    return if *f == Func::Abs && w == ZERO { next(u, ZERO) } else { Peeled::Curve };
                }
                _ => return Peeled::No,
            };
            // 枝分かれの値になる点では、重複度を言えない
            let turning = match f {
                Func::Sqrt => back == ZERO,
                Func::Asin | Func::Acos | Func::Acosh => (back * back - ONE).norm() < 1e-12,
                Func::Asinh => (back * back + ONE).norm() < 1e-12,
                _ => false,
            };
            if turning {
                *order = false;
            }
            Peeled::Next(main(&run(*f), back).map(|b| (u.clone(), b)).into_iter().collect())
        }
        _ => Peeled::No,
    }
}

/// $f(z)=w$ の解（`e` は [`Z`] の式。書けなければ None を渡す）。`map` は点ごとの $f$ の値
pub fn solve(e: Option<&Expr>, w: C, rect: Rect, params: &Params, map: &dyn Fn(&[C]) -> Vec<C>) -> Answer {
    match e.and_then(|e| exact(e, w, rect, params, 0)) {
        // 数えられなかった: 見つかるものだけでも並べる
        Some(Answer::Some(v, doubt)) if v.is_empty() => match scan(w, rect, map) {
            Answer::Some(v, _) => Answer::Some(v, doubt),
            _ => Answer::Some(v, doubt),
        },
        Some(a) => a,
        None => scan(w, rect, map),
    }
}

fn exact(e: &Expr, w: C, rect: Rect, params: &Params, depth: usize) -> Option<Answer> {
    if !uses(e) {
        let c = constant(e, params)?;
        return Some(if (c - w).norm() <= 1e-12 * (1.0 + w.norm()) { Answer::Everywhere } else { Answer::All(Vec::new()) });
    }
    if let Some(a) = holomorphic(&bin(BinOp::Sub, e.clone(), num(w)), rect, params) {
        return Some(a);
    }
    if depth > 50 {
        return None;
    }
    let mut order = true;
    let list = match peel(e, w, params, &mut order) {
        Peeled::Next(v) => v,
        Peeled::Curve => return Some(Answer::Curve),
        Peeled::No => return None,
    };
    let mut out: Vec<Root> = Vec::new();
    let mut doubt = None;
    for (u, w) in list {
        let found = match exact(&u, w, rect, params, depth + 1)? {
            Answer::All(v) => v,
            Answer::Some(v, d) => {
                doubt = Some(d);
                v
            }
            a => return Some(a),
        };
        for r in found {
            if out.iter().all(|q| (q.at - r.at).norm() > 1e-9 * (1.0 + r.at.norm())) {
                out.push(Root { order: if order { r.order } else { 0 }, ..r });
            }
        }
    }
    Some(match doubt {
        Some(d) => Answer::Some(out, d),
        None => Answer::All(out),
    })
}

/// 格子の点からのニュートン法（横と縦の 2 つの方程式）。曲線の上に並ぶなら [`Answer::Curve`]
fn scan(w: C, rect: Rect, map: &dyn Fn(&[C]) -> Vec<C>) -> Answer {
    let (width, height) = (rect[1] - rect[0], rect[3] - rect[2]);
    let scale = width.max(height);
    let side = 48;
    let mut now: Vec<C> = (0..side * side)
        .map(|k| C::new(rect[0] + width * ((k % side) as f64 + 0.5) / side as f64, rect[2] + height * ((k / side) as f64 + 0.5) / side as f64))
        .collect();
    let d = 1e-6 * scale.min(1.0);
    const ROUNDS: usize = 80;
    let (mut found, mut flat): (Vec<(C, f64)>, bool) = (Vec::new(), false);
    for round in 0..ROUNDS {
        if now.is_empty() {
            break;
        }
        let shifted = |dz: C| map(&now.iter().map(|z| z + dz).collect::<Vec<_>>());
        let (v, xs, ys) = (shifted(ZERO), [shifted(C::new(d, 0.0)), shifted(C::new(-d, 0.0))], [shifted(C::new(0.0, d)), shifted(C::new(0.0, -d))]);
        let mut next = Vec::new();
        for (k, &z) in now.iter().enumerate() {
            let (fx, fy, v) = ((xs[0][k] - xs[1][k]) / (2.0 * d), (ys[0][k] - ys[1][k]) / (2.0 * d), v[k] - w);
            let det = fx.re * fy.im - fx.im * fy.re;
            let size = fx.norm_sqr() + fy.norm_sqr();
            let thin = det.abs() <= 1e-6 * size;
            let small = v.norm() <= 1e-11 * (1.0 + w.norm());
            // 1 つの向きにしか動かない所では、最小二乗の歩（曲線の解も見つける）
            let step = if thin && size > 0.0 {
                let g = C::new(fx.re * v.re + fx.im * v.im, fy.re * v.re + fy.im * v.im);
                g / size
            } else {
                C::new((v.re * fy.im - v.im * fy.re) / det, (fx.re * v.im - fx.im * v.re) / det)
            };
            // 着いた（重なった解のまわりでは値だけが先に小さくなるので、歩の大きさも見る。最後の回は値だけで）
            if small && (v == ZERO || !finite(step) || step.norm() <= 1e-9 * scale || round == ROUNDS - 1) {
                // 片方の向きに動かない所・値の動かない所は、孤立した点と言えない
                let inside = z.re >= rect[0] && z.re <= rect[1] && z.im >= rect[2] && z.im <= rect[3];
                if inside && found.iter().all(|(q, _)| (q - z).norm() > 1e-6 * scale) {
                    found.push((z, v.norm()));
                    // まわりがどこも平ら: 位数の高い解か、0 が領域に広がっているか。少し離れた輪の上の値で見分ける
                    flat |= if size > 1e-20 {
                        thin
                    } else {
                        let ring: Vec<C> = (0..12).map(|k| z + C::from_polar(0.02 * scale, 0.3 + TAU * k as f64 / 12.0)).collect();
                        map(&ring).iter().any(|v| (v - w).norm() <= 1e-11 * (1.0 + w.norm()))
                    };
                }
                continue;
            }
            if !finite(step) {
                continue;
            }
            let step = if step.norm() > 0.25 * scale { step * (0.25 * scale / step.norm()) } else { step };
            let to = z - step;
            if to.re > rect[0] - scale && to.re < rect[1] + scale && to.im > rect[2] - scale && to.im < rect[3] + scale {
                next.push(to);
            }
        }
        now = next;
    }
    if flat || found.len() > side * side / 6 {
        return Answer::Curve;
    }
    // 重なった解のまわりの、着ききらなかった点: 間の点でも値が 0 に見えるものどうしは 1 つの解。値の一番小さい点で代表する
    found.sort_by(|a, b| a.1.total_cmp(&b.1));
    let mut kept: Vec<C> = Vec::new();
    for (z, _) in found {
        let near: Vec<C> = kept.iter().copied().filter(|q| (q - z).norm() < 0.05 * scale).collect();
        let between = map(&near.iter().map(|q| (q + z) / 2.0).collect::<Vec<_>>());
        if between.iter().all(|v| (v - w).norm() > 1e-10 * (1.0 + w.norm())) {
            kept.push(z);
        }
    }
    kept.sort_by(|a, b| a.re.total_cmp(&b.re).then(a.im.total_cmp(&b.im)));
    Answer::Some(kept.into_iter().map(|at| Root { at, order: 0, edge: false }).collect(), Doubt::NotHolomorphic)
}

/// 枝分かれの起きる点: 場所の中身 u が枝分かれの値か ∞ になる点。全部は求められない場所があれば、2 つ目が偽
pub fn branch_points(c: &carry::Carrier, vars: [&str; 2], rect: Rect, params: &Params) -> (Vec<C>, bool) {
    let (mut out, mut full): (Vec<C>, bool) = (Vec::new(), true);
    for source in c.sources() {
        let Some((u, at)) = source.and_then(|(e, at)| Some((in_z(&e, vars)?, at))) else {
            full = false;
            continue;
        };
        let poles = bin(BinOp::Div, Expr::Num(1.0), u.clone());
        let asks = at.iter().map(|b| exact(&u, *b, rect, params, 0)).chain([exact(&poles, ZERO, rect, params, 0)]);
        for a in asks {
            match a {
                Some(Answer::All(v)) => {
                    for r in v {
                        if out.iter().all(|q| (q - r.at).norm() > 1e-9 * (1.0 + r.at.norm())) {
                            out.push(r.at);
                        }
                    }
                }
                _ => full = false,
            }
        }
    }
    (out, full)
}
