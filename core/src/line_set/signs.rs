//! 式 1 つの符号で、数直線を点と区間に分ける（文書 26 の 2.4）。
//!
//! 順に: (1) 有理数の係数の多項式・分数式は厳密な根、(2) 積・商・累乗・√ などは部分の符号の組み合わせ、(3) |u|・⌊u⌋・min などは
//! u の符号の変わる所で分けて、折れ目の無い式に直す、(4) 残りは、値の無い所で分けた区間の中で、区間演算と高階の微分
//! （$g^{(k)}$ が 0 にならない小区間では、$g^{(k-1)}$ の零点は 1 つまで。k から順に下りると、接する零点も見落とさない）。
//! どれでも決まらない所は [`Sign::Unknown`]（呼び出し側が「ほかにもあるかもしれません」と知らせる）

use crate::eval::{as_real, Params, Program};
use crate::exact::num::{rat_of_literal, sign as rat_sign, Rat};
use crate::exact::poly::Poly;
use crate::exact::{roots, Budget};
use crate::functions::Func;
use crate::interval::{Dec, Interval};
use crate::parser::{BinOp, Constant, Expr};
use num_complex::Complex64;
use std::cell::Cell;
use std::collections::VecDeque;

const EPS: f64 = f64::EPSILON;
/// 1 行の計算の時間の目安（ミリ秒。過ぎたら、調べた所までで区切る）
const BUDGET_MS: f64 = 100.0;

thread_local! {
    /// 今のスレッドの、1 つの集合に使う時間（ms）
    static BUDGET: Cell<f64> = const { Cell::new(BUDGET_MS) };
}

/// 1 つの集合に使う時間を替える（None で元に戻す）。計算機が重くて時間が足りないときの答えを、テストで確かめるため
pub fn set_budget_ms(ms: Option<f64>) {
    BUDGET.with(|b| b.set(ms.unwrap_or(BUDGET_MS)));
}

fn budget_ms() -> f64 {
    BUDGET.with(Cell::get)
}
/// テスト（`mesh::set_fixed_timing`）で、時間の代わりに区切る小区間の数
const FIXED_CELLS: usize = 20_000;
/// 微分する回数の上限（これより高い次数で接する零点は、値の計算で決める）
const MAX_ORDER: usize = 6;
/// もう 1 回微分する式の、節の数の上限
const MAX_NODES: usize = 150;
/// 厳密に解く多項式の次数の上限（超えたら区間演算の道）
const MAX_DEGREE: i64 = 60;

/// 式の値の種類
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sign {
    /// 値が無い（√ の中が負・分母が 0）
    Undef,
    Neg,
    Zero,
    Pos,
    /// 決められなかった
    Unknown,
}

use Sign::*;

impl Sign {
    fn of(v: f64) -> Sign {
        if v.is_nan() {
            Undef
        } else if v < 0.0 {
            Neg
        } else if v > 0.0 {
            Pos
        } else {
            Zero
        }
    }

    fn flip(self) -> Sign {
        match self {
            Neg => Pos,
            Pos => Neg,
            s => s,
        }
    }

    fn times(self, o: Sign) -> Sign {
        match (self, o) {
            (Undef, _) | (_, Undef) => Undef,
            (Zero, _) | (_, Zero) => Zero,
            (Unknown, _) | (_, Unknown) => Unknown,
            (a, b) if a == b => Pos,
            _ => Neg,
        }
    }
}

/// 閉区間 [xs[0], xs[last]] を点 `xs` で分けたときの、点の上の値 `at` と、点の間の開区間の上の値 `gaps`（`xs` より 1 つ少ない）
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Cut<T> {
    pub xs: Vec<f64>,
    pub at: Vec<T>,
    pub gaps: Vec<T>,
}

impl<T: Copy + PartialEq> Cut<T> {
    pub fn uniform(lo: f64, hi: f64, v: T) -> Cut<T> {
        if lo < hi {
            Cut { xs: vec![lo, hi], at: vec![v; 2], gaps: vec![v] }
        } else {
            Cut { xs: vec![lo], at: vec![v], gaps: Vec::new() }
        }
    }

    pub fn map<U: Copy + PartialEq>(&self, f: impl Fn(T) -> U) -> Cut<U> {
        Cut { xs: self.xs.clone(), at: self.at.iter().map(|&v| f(v)).collect(), gaps: self.gaps.iter().map(|&v| f(v)).collect() }.simplified()
    }

    /// 両側と同じ値の点（端の 2 つを除く）を取る
    pub fn simplified(self) -> Cut<T> {
        let n = self.xs.len();
        if n < 3 {
            return self;
        }
        let mut out = Cut { xs: vec![self.xs[0]], at: vec![self.at[0]], gaps: vec![self.gaps[0]] };
        for i in 1..n {
            if i + 1 < n && self.at[i] == self.gaps[i] && self.gaps[i] == self.gaps[i - 1] {
                continue;
            }
            out.xs.push(self.xs[i]);
            out.at.push(self.at[i]);
            if i + 1 < n {
                out.gaps.push(self.gaps[i]);
            }
        }
        out
    }

    /// i 番目の点の前の開区間の値（1 つ目の点の前には無い）
    fn before(&self, i: usize) -> Option<T> {
        if i == 0 { None } else { self.gaps.get(i - 1).or(self.gaps.last()).copied() }
    }

    /// i 番目から n 個の点を 1 点にまとめた値（n = 0 なら前の開区間の値。前の開区間と違う値を先に取る）
    fn pick(&self, i: usize, n: usize, gap: Option<T>) -> T {
        let group = &self.at[i..i + n];
        group.iter().copied().find(|v| Some(*v) != gap).or(group.first().copied()).or(gap).unwrap_or(self.at[0])
    }

    /// 同じ範囲の 2 つを合わせる。`tol(x)` より近い点は同じ点とみなす（√2 と x² = 2 の根のように、丸めだけが違う点）
    pub fn combine<U: Copy + PartialEq, V: Copy + PartialEq>(&self, o: &Cut<U>, tol: impl Fn(f64) -> f64, f: impl Fn(T, U) -> V) -> Cut<V> {
        let mut out = Cut { xs: Vec::new(), at: Vec::new(), gaps: Vec::new() };
        // 使い終わった点の数
        let (mut i, mut j) = (0, 0);
        loop {
            let (a, b) = (self.xs.get(i).copied(), o.xs.get(j).copied());
            let x = match (a, b) {
                (None, None) => break,
                (Some(a), Some(b)) => a.min(b),
                (Some(x), None) | (None, Some(x)) => x,
            };
            let reach = x + tol(x);
            // 点の前の開区間の値と、同じ点とみなす点の並び
            let (ga, gb) = (self.before(i), o.before(j));
            let (na, nb) = (self.xs[i..].iter().take_while(|v| **v <= reach).count(), o.xs[j..].iter().take_while(|v| **v <= reach).count());
            if let (Some(ga), Some(gb)) = (ga, gb) {
                out.gaps.push(f(ga, gb));
            }
            out.at.push(f(self.pick(i, na, ga), o.pick(j, nb, gb)));
            let near = |c: &[f64]| c.iter().copied().reduce(shorter);
            // 両端の点は動かさない。丸めの違う点は、短い小数で書けるほうに寄せる
            out.xs.push(if i == 0 {
                self.xs[0]
            } else if i + na >= self.xs.len() {
                self.xs[self.xs.len() - 1]
            } else {
                match (near(&self.xs[i..i + na]), near(&o.xs[j..j + nb])) {
                    (Some(p), Some(q)) => shorter(p, q),
                    (Some(p), None) | (None, Some(p)) => p,
                    _ => x,
                }
            });
            i += na;
            j += nb;
        }
        out.simplified()
    }
}

/// 2 つの数のうち、短い 10 進で書けるほう
fn shorter(a: f64, b: f64) -> f64 {
    if format!("{b}").len() < format!("{a}").len() { b } else { a }
}

/// 1 点の値と、その計算の誤差の見積もり
#[derive(Debug, Clone, Copy)]
pub(crate) struct Val {
    pub v: f64,
    pub err: f64,
}

/// 有理数の係数の分数式（`bad` は、0 になると値の無い式の積）
struct Frac {
    num: Poly,
    den: Poly,
    bad: Poly,
}

/// 小区間の、中身の決まったもの
type Piece = Cut<Sign>;

/// 変数 1 つの式の符号を調べる道具（1 行の計算の間、時間を数える）
pub(crate) struct Solver<'a> {
    pub var: &'a str,
    pub params: &'a Params,
    /// 表示範囲の大きさの目安（零点の位置の許し）
    pub size: f64,
    /// これより遠くは粗くしか調べない（数直線全体の像のとき。そうでなければ ∞）
    pub near: f64,
    cells: Cell<usize>,
    /// 今の仕事を区切る時刻と、小区間の数（区間が分かれるときは、残りを等しく分ける）
    limit: Cell<(f64, usize)>,
    /// 区間演算で「無い」と言えない式（特殊関数など）を、標本で調べた
    pub sampled: Cell<bool>,
    /// 時間で区切った所がある（決まらなかった符号は、時間が足りなかっただけかもしれない）
    pub hurried: Cell<bool>,
}

impl<'a> Solver<'a> {
    pub fn new(var: &'a str, params: &'a Params, size: f64) -> Solver<'a> {
        Solver { var, params, size, near: f64::INFINITY, cells: Cell::new(0), limit: Cell::new((crate::timing::now_ms() + budget_ms(), FIXED_CELLS)), sampled: Cell::new(false), hurried: Cell::new(false) }
    }

    /// 1 行の中で何度も解くときの、短い時間の道具（決まらない所は、呼ぶ側が標本で補う。文書 26 の SN11）
    pub fn brief(var: &'a str, params: &'a Params, size: f64) -> Solver<'a> {
        let s = Solver::new(var, params, size);
        s.limit.set((crate::timing::now_ms() + 0.2 * budget_ms(), FIXED_CELLS / 5));
        s
    }

    /// 仕事を 1 つ数える。区切る時なら true
    pub fn out_of_time(&self) -> bool {
        let n = self.cells.get() + 1;
        self.cells.set(n);
        if crate::mesh::fixed_timing() || n % 16 == 0 { self.late() } else { false }
    }

    pub fn late(&self) -> bool {
        let (time, cells) = self.limit.get();
        let late = if crate::mesh::fixed_timing() { self.cells.get() > cells } else { crate::timing::now_ms() > time };
        if late {
            self.hurried.set(true);
            crate::timing::note_cut();
        }
        late
    }

    /// 残りの時間の 1/n だけを使って `f` をする（(−1, 0) と (0, 1) のように分かれた区間の、初めの 1 つが全部を使わないように）
    fn share<T>(&self, n: usize, f: impl FnOnce() -> T) -> T {
        let outer = self.limit.get();
        let (now, used) = (crate::timing::now_ms(), self.cells.get());
        self.limit.set((now + (outer.0 - now) / n as f64, used + outer.1.saturating_sub(used) / n));
        let out = f();
        self.limit.set(outer);
        out
    }

    /// 同じ点とみなす幅
    pub fn tol(&self, x: f64) -> f64 {
        1e-12 * x.abs() + 1e-15 * self.size
    }

    pub fn program(&self, e: &Expr) -> Option<Program> {
        Program::compile_with(e, &[self.var], self.params).ok()
    }

    // ---------------------------------------------------------------- 1 点の値

    /// 式の値と誤差の見積もり。引き算の答えが誤差より小さければ、ちょうど 0 にする（$\sin\pi$・$\sqrt2^2-2$ を 0 と読む）。値が無ければ NaN
    pub fn value(&self, e: &Expr, x: f64) -> Val {
        let none = Val { v: f64::NAN, err: 0.0 };
        // 誤差そのものが大きい（極の近くの tan）ときは、0 とは言えない: `scale` に比べて小さい誤差だけ
        let snap = |v: f64, err: f64, scale: f64| if v.is_finite() && v.abs() <= 4.0 * err && err <= 1e-6 * scale { Val { v: 0.0, err: 0.0 } } else { Val { v, err } };
        match e {
            Expr::Num(v) => Val { v: *v, err: 0.0 },
            Expr::Const(Constant::Pi) => Val { v: std::f64::consts::PI, err: EPS },
            Expr::Const(Constant::E) => Val { v: std::f64::consts::E, err: EPS },
            Expr::Var(n) if n == self.var => Val { v: x, err: if x.fract() == 0.0 { 0.0 } else { EPS * x.abs() } },
            Expr::Neg(a) => {
                let a = self.value(a, x);
                Val { v: -a.v, err: a.err }
            }
            Expr::Bin(op, a, b) => {
                let (a, b) = (self.value(a, x), self.value(b, x));
                if a.v.is_nan() || b.v.is_nan() {
                    return none;
                }
                match op {
                    BinOp::Add | BinOp::Sub => {
                        let v = if *op == BinOp::Add { a.v + b.v } else { a.v - b.v };
                        // 整数どうしの和は丸めが無い
                        let whole = a.v.fract() == 0.0 && b.v.fract() == 0.0 && v.abs() < 9e15;
                        snap(v, a.err + b.err + if whole { 0.0 } else { EPS * a.v.abs().max(b.v.abs()) }, a.v.abs().max(b.v.abs()))
                    }
                    BinOp::Mul => {
                        let v = a.v * b.v;
                        let whole = a.v.fract() == 0.0 && b.v.fract() == 0.0 && v.abs() < 9e15;
                        if v.is_nan() { none } else { Val { v, err: a.v.abs() * b.err + b.v.abs() * a.err + if whole { 0.0 } else { EPS * v.abs() } } }
                    }
                    BinOp::Div => {
                        if b.v == 0.0 {
                            return none;
                        }
                        let v = a.v / b.v;
                        let whole = a.err == 0.0 && b.err == 0.0 && v.fract() == 0.0;
                        Val { v, err: a.err / b.v.abs() + v.abs() * b.err / b.v.abs() + if whole { 0.0 } else { EPS * v.abs() } }
                    }
                    BinOp::Pow => {
                        let int = b.err == 0.0 && b.v.fract() == 0.0;
                        if (a.v < 0.0 && !int) || (a.v == 0.0 && b.v < 0.0) {
                            return none;
                        }
                        let v = if int && b.v.abs() <= 1024.0 { a.v.powi(b.v as i32) } else { a.v.powf(b.v) };
                        let whole = int && b.v >= 0.0 && a.err == 0.0 && a.v.fract() == 0.0 && v.abs() < 9e15;
                        let rel = if a.v == 0.0 { 0.0 } else { b.v.abs() * a.err / a.v.abs() + a.v.abs().ln().abs() * b.err };
                        Val { v, err: v.abs() * (rel + if whole { 0.0 } else { 2.0 * EPS }) }
                    }
                }
            }
            Expr::Call(f, args) if !args.is_empty() => {
                let vals: Vec<Val> = args.iter().map(|a| self.value(a, x)).collect();
                if vals.iter().any(|v| v.v.is_nan()) {
                    return none;
                }
                let a = vals[0];
                // 丸めの関数: 整数との差が誤差の中なら、その整数とみなす
                let whole = |v: Val| {
                    let r = v.v.round();
                    if (v.v - r).abs() <= 4.0 * v.err { r } else { v.v }
                };
                let exact = |v: f64| Val { v, err: 0.0 };
                match (f, vals.as_slice()) {
                    (Func::Floor, _) => exact(whole(a).floor()),
                    (Func::Ceil, _) => exact(whole(a).ceil()),
                    (Func::Round, _) => {
                        let h = whole(Val { v: a.v + 0.5, err: a.err + EPS * a.v.abs() }) - 0.5;
                        exact(h.round())
                    }
                    (Func::Sign, _) => exact(if a.v == 0.0 { 0.0 } else { a.v.signum() }),
                    (Func::Heaviside, _) => exact(if a.v == 0.0 { 0.5 } else { 0.5 + 0.5 * a.v.signum() }),
                    (Func::Abs, _) => Val { v: a.v.abs(), err: a.err },
                    (Func::Min | Func::Max, [_, rest @ ..]) => {
                        rest.iter().fold(a, |p, &q| if (q.v < p.v) == (*f == Func::Min) && q.v != p.v { q } else { p })
                    }
                    (Func::Mod, [p, q]) => {
                        if q.v == 0.0 {
                            return none;
                        }
                        let w = Val { v: p.v / q.v, err: (p.err + (p.v / q.v).abs() * q.err) / q.v.abs() + if p.err == 0.0 && q.err == 0.0 { 0.0 } else { EPS * (p.v / q.v).abs() } };
                        if whole(w).fract() == 0.0 && (w.v.fract() != 0.0 || w.v.abs() < 9e15) {
                            exact(0.0)
                        } else {
                            Val { v: crate::functions::real_mod(p.v, q.v), err: p.err + w.v.abs() * q.err }
                        }
                    }
                    _ => {
                        let at = |d: f64| {
                            if let ([v], Some(g)) = (vals.as_slice(), real_function(*f)) {
                                return g(v.v + d * v.err);
                            }
                            let z: Vec<Complex64> = vals.iter().map(|v| Complex64::new(v.v + d * v.err, 0.0)).collect();
                            let r = f.call(&z);
                            if r.im == 0.0 { r.re } else { f64::NAN }
                        };
                        let (v, lo, hi) = (at(0.0), at(-1.0), at(1.0));
                        // 定義域の端が丸めではみ出した（acos(1 + 10⁻¹⁶)）
                        let v = if v.is_nan() { [lo, hi].into_iter().find(|v| !v.is_nan()).unwrap_or(v) } else { v };
                        let spread = [lo, hi].into_iter().map(|w| (w - v).abs()).filter(|d| d.is_finite()).fold(0.0, f64::max);
                        if v.is_nan() { none } else { snap(v, spread + if v.fract() == 0.0 { 0.0 } else { EPS * v.abs() }, v.abs().max(1.0)) }
                    }
                }
            }
            // 積分・Σ など: そのまま計算する
            _ => match self.program(e) {
                Some(p) => {
                    let v = self.eval(&p, &[x])[0];
                    Val { v, err: 1e-13 * v.abs() }
                }
                None => none,
            },
        }
    }

    /// 0 でない数の積・商・累乗・指数関数が、小さすぎて 0 に丸まる所が式の中にあるか
    fn vanished(&self, e: &Expr, x: f64) -> bool {
        let v = |e: &Expr| self.value(e, x).v;
        match e {
            Expr::Neg(a) => self.vanished(a, x),
            Expr::Bin(op, a, b) => {
                let lost = match op {
                    BinOp::Mul => v(a) != 0.0 && v(b) != 0.0 && v(e) == 0.0,
                    BinOp::Div | BinOp::Pow => v(a) != 0.0 && v(b).is_finite() && v(e) == 0.0,
                    _ => false,
                };
                lost || self.vanished(a, x) || self.vanished(b, x)
            }
            Expr::Call(f, args) => (*f == Func::Exp && v(e) == 0.0) || args.iter().any(|a| self.vanished(a, x)),
            _ => false,
        }
    }

    pub fn sign_at(&self, e: &Expr, x: f64) -> Sign {
        Sign::of(self.value(e, x).v)
    }

    pub fn eval(&self, p: &Program, xs: &[f64]) -> Vec<f64> {
        let mut out = vec![Complex64::default(); xs.len()];
        p.eval_batch(&[xs], &mut out);
        out.into_iter().map(as_real).collect()
    }

    /// 有理数の係数の多項式・分数式か（符号を根からすぐに決められる）
    pub fn is_fraction(&self, e: &Expr) -> bool {
        self.fraction(e).is_some()
    }

    // ---------------------------------------------------------------- 符号

    /// 式の符号で [lo, hi] を分ける
    pub fn signs(&self, e: &Expr, lo: f64, hi: f64) -> Piece {
        if !(lo < hi) || !e.uses_var(self.var) {
            return Cut::uniform(lo, hi, self.sign_at(e, lo));
        }
        if self.late() {
            return self.ends(Cut::uniform(lo, hi, Unknown), e);
        }
        if let Some(s) = self.fraction(e).and_then(|f| self.fraction_signs(&f, lo, hi)) {
            return s;
        }
        let tol = |x: f64| self.tol(x);
        let whole = |b: &Expr| if b.uses_var(self.var) { None } else { Some(self.value(b, 0.0)).filter(|v| v.v.is_finite()) };
        match e {
            Expr::Neg(a) => return self.signs(a, lo, hi).map(Sign::flip),
            Expr::Bin(BinOp::Mul, a, b) => return self.signs(a, lo, hi).combine(&self.signs(b, lo, hi), tol, Sign::times),
            Expr::Bin(BinOp::Div, a, b) => {
                let below = self.signs(b, lo, hi).map(|s| if s == Zero { Undef } else { s });
                return self.signs(a, lo, hi).combine(&below, tol, Sign::times);
            }
            Expr::Bin(BinOp::Pow, a, b) => {
                if let Some(n) = whole(b) {
                    let int = n.err == 0.0 && n.v.fract() == 0.0;
                    return self.signs(a, lo, hi).map(|s| match s {
                        Undef | Unknown => s,
                        Zero if n.v < 0.0 => Undef,
                        _ if n.v == 0.0 => Pos,
                        Neg if !int => Undef,
                        Neg if n.v % 2.0 == 0.0 => Pos,
                        s => s,
                    });
                }
                if whole(a).is_some_and(|a| a.v > 0.0) {
                    return self.domain(b, lo, hi);
                }
            }
            Expr::Call(f, args) => match (f, args.as_slice()) {
                (Func::Sqrt, [u]) => return self.signs(u, lo, hi).map(|s| if s == Neg { Undef } else { s }),
                (Func::Exp | Func::Cosh, [u]) => return self.domain(u, lo, hi),
                (Func::Abs, [u]) => return self.signs(u, lo, hi).map(|s| if s == Neg { Pos } else { s }),
                (Func::Sign | Func::Atan | Func::Tanh | Func::Sinh | Func::Asinh, [u]) => return self.signs(u, lo, hi),
                (Func::Surd, [u, n]) if whole(n).is_some_and(|n| n.v.rem_euclid(2.0) == 1.0) => return self.signs(u, lo, hi),
                (Func::Ln | Func::Log10, [u]) => {
                    let above = self.signs(u, lo, hi).map(|s| if matches!(s, Neg | Zero) { Undef } else { s });
                    let one = Expr::Bin(BinOp::Sub, Box::new(u.clone()), Box::new(Expr::Num(1.0)));
                    return above.combine(&self.signs(&one, lo, hi), tol, |a, s| if a == Undef { Undef } else { s });
                }
                _ => {}
            },
            _ => {}
        }
        if let Some(node) = self.bent(e) {
            let (parts, edges) = self.split(e, &node, lo, hi);
            let list = parts.into_iter().map(|(a, b, p)| match p {
                Ok(e) => self.signs(&e, a, b),
                Err(s) => Cut::uniform(a, b, s),
            });
            // 境目の点の値は、もとの式で決める（⌊x⌋ の跳ぶ所は、左右のどちらの式とも違うことがある）
            return self.stitch(list.collect(), &|x| edges.contains(&x).then(|| self.sign_at(e, x))).simplified();
        }
        // 折れ目の無い式: 値のある区間ごとに調べる
        let dom = self.domain(e, lo, hi);
        let mut list = Vec::new();
        for (k, &g) in dom.gaps.iter().enumerate() {
            let (p, q) = (dom.xs[k], dom.xs[k + 1]);
            list.push(if g == Pos { self.share(dom.gaps.len() - k, || self.smooth(e, p, q)) } else { Cut::uniform(p, q, g) });
        }
        let at = |x: f64| {
            let k = dom.xs.iter().position(|&d| d == x)?;
            Some(if dom.at[k] == Pos { self.sign_at(e, x) } else { dom.at[k] })
        };
        self.stitch(list, &at).simplified()
    }

    /// 両端の点の値を計算し直す
    fn ends(&self, mut c: Piece, e: &Expr) -> Piece {
        let n = c.xs.len() - 1;
        c.at[0] = self.sign_at(e, c.xs[0]);
        c.at[n] = self.sign_at(e, c.xs[n]);
        c
    }

    /// 続いた区間の並びを 1 つにつなぐ。つなぎ目と両端の点の値は `at`（None なら、左右の値の強いほう: 不明 → 0 → 値なし → ほか）
    fn stitch(&self, list: Vec<Piece>, at: &dyn Fn(f64) -> Option<Sign>) -> Piece {
        let mut out: Piece = Cut { xs: Vec::new(), at: Vec::new(), gaps: Vec::new() };
        for c in list {
            let joined = out.xs.last() == c.xs.first();
            if joined {
                let k = out.at.len() - 1;
                let (a, b) = (out.at[k], c.at[0]);
                out.at[k] = [Unknown, Zero, Undef].into_iter().find(|s| a == *s || b == *s).unwrap_or(a);
            }
            let from = usize::from(joined);
            out.xs.extend_from_slice(&c.xs[from..]);
            out.at.extend_from_slice(&c.at[from..]);
            out.gaps.extend_from_slice(&c.gaps);
        }
        for (x, s) in out.xs.iter().zip(out.at.iter_mut()) {
            if let Some(v) = at(*x) {
                *s = v;
            }
        }
        out
    }

    // ---------------------------------------------------------------- 多項式・分数式

    fn rational(&self, e: &Expr) -> Option<Rat> {
        match e {
            Expr::Num(v) => rat_of_literal(*v),
            _ => None,
        }
    }

    /// 有理数の係数の分数式に読む。√・π などがあれば None
    fn fraction(&self, e: &Expr) -> Option<Frac> {
        let one = || Poly::constant(Rat::ONE);
        let small = |p: Poly| (p.deg() <= MAX_DEGREE).then_some(p);
        Some(match e {
            Expr::Num(_) => Frac { num: Poly::constant(self.rational(e)?), den: one(), bad: one() },
            Expr::Var(n) if n == self.var => Frac { num: Poly::x(), den: one(), bad: one() },
            Expr::Neg(a) => {
                let a = self.fraction(a)?;
                Frac { num: a.num.scale(&-Rat::ONE), ..a }
            }
            Expr::Bin(BinOp::Pow, a, b) => {
                let n = self.fraction(b)?;
                if n.num.deg() > 0 || n.den.deg() > 0 {
                    return None;
                }
                // 1/0 乗
                let below = n.den.eval(&Rat::ZERO);
                if below.is_zero() {
                    return None;
                }
                let n = (n.num.eval(&Rat::ZERO) / below).to_f64().value();
                if n.fract() != 0.0 || n.abs() > MAX_DEGREE as f64 {
                    return None;
                }
                let a = self.fraction(a)?;
                let k = n.abs() as u32;
                if (a.num.deg().max(a.den.deg()).max(1)) * i64::from(k) > MAX_DEGREE {
                    return None;
                }
                let (p, q) = (a.num.pow(k), a.den.pow(k));
                if n < 0.0 { Frac { num: q, den: p, bad: small(a.bad.mul(&a.num))? } } else { Frac { num: p, den: q, bad: a.bad } }
            }
            Expr::Bin(op, a, b) => {
                let (a, b) = (self.fraction(a)?, self.fraction(b)?);
                let bad = small(a.bad.mul(&b.bad))?;
                match op {
                    BinOp::Add | BinOp::Sub => {
                        let (p, q) = (a.num.mul(&b.den), b.num.mul(&a.den));
                        Frac { num: small(if *op == BinOp::Add { p.add(&q) } else { p.sub(&q) })?, den: small(a.den.mul(&b.den))?, bad }
                    }
                    BinOp::Mul => Frac { num: small(a.num.mul(&b.num))?, den: small(a.den.mul(&b.den))?, bad },
                    _ => Frac { num: small(a.num.mul(&b.den))?, den: small(a.den.mul(&b.num))?, bad: small(bad.mul(&b.num))? },
                }
            }
            _ => return None,
        })
    }

    fn fraction_signs(&self, f: &Frac, lo: f64, hi: f64) -> Option<Piece> {
        let tol = |x: f64| self.tol(x);
        let mut out = self.poly_signs(&f.num, lo, hi)?;
        if f.den.deg() > 0 || f.den.lc() < Rat::ZERO {
            out = out.combine(&self.poly_signs(&f.den, lo, hi)?, tol, Sign::times);
        }
        if f.bad.is_zero() {
            return Some(Cut::uniform(lo, hi, Undef));
        }
        if f.bad.deg() > 0 {
            out = out.combine(&self.poly_signs(&f.bad, lo, hi)?, tol, |s, b| if b == Zero { Undef } else { s });
        }
        Some(out)
    }

    fn poly_signs(&self, p: &Poly, lo: f64, hi: f64) -> Option<Piece> {
        if p.is_zero() {
            return Some(Cut::uniform(lo, hi, Zero));
        }
        let sign = |x: f64| -> Option<Sign> { Some(Sign::of(f64::from(rat_sign(&p.eval(&rat_of_literal(x)?))))) };
        let budget = Budget::new(20_000_000);
        let mut xs = vec![lo];
        let mut at = vec![sign(lo)?];
        for r in roots::real_roots_f64(p, &budget).ok()? {
            let k = xs.len() - 1;
            if (r - lo).abs() <= self.tol(lo) {
                at[0] = Zero;
            } else if r > lo && r < hi && (hi - r) > self.tol(hi) && r - xs[k] > 0.0 {
                xs.push(r + 0.0);
                at.push(Zero);
            } else if (r - hi).abs() <= self.tol(hi) {
                xs.push(hi);
                at.push(Zero);
                break;
            }
        }
        if *xs.last()? != hi {
            xs.push(hi);
            at.push(sign(hi)?);
        }
        let gaps = xs.windows(2).map(|w| sign(0.5 * w[0] + 0.5 * w[1])).collect::<Option<Vec<_>>>()?;
        Some(Cut { xs, at, gaps }.simplified())
    }

    // ---------------------------------------------------------------- 折れる関数・跳ぶ関数

    /// 折れ目・跳びのある関数のうち、いちばん内側のもの
    pub fn bent(&self, e: &Expr) -> Option<Expr> {
        if !e.uses_var(self.var) {
            return None;
        }
        match e {
            Expr::Neg(a) => self.bent(a),
            Expr::Bin(_, a, b) => self.bent(a).or_else(|| self.bent(b)),
            Expr::Call(f, args) => args.iter().find_map(|a| self.bent(a)).or_else(|| {
                matches!(f, Func::Abs | Func::Sign | Func::Heaviside | Func::Floor | Func::Ceil | Func::Round | Func::Mod | Func::Min | Func::Max | Func::Piece)
                    .then(|| e.clone())
            }),
            _ => None,
        }
    }

    /// 折れる関数 `node` を、折れ目・跳びの間ごとに折れ目の無い式へ置き換える。戻り値は（区間と式。決まらない・値の無い所は Err）と、境目の点
    #[allow(clippy::type_complexity)]
    pub fn split(&self, e: &Expr, node: &Expr, lo: f64, hi: f64) -> (Vec<(f64, f64, Result<Expr, Sign>)>, Vec<f64>) {
        let sub = |a: &Expr, b: &Expr| Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()));
        let bin = |op: BinOp, a: &Expr, b: &Expr| Expr::Bin(op, Box::new(a.clone()), Box::new(b.clone()));
        let Expr::Call(f, args) = node else { return (vec![(lo, hi, Err(Unknown))], Vec::new()) };
        if *f == Func::Piece {
            return self.split_cases(e, node, args, lo, hi);
        }
        let first = &args[0];
        // 置き換える式（区間の真ん中の点と、分ける式の符号から）
        let (cut, with): (Piece, Box<dyn Fn(f64, Sign) -> Expr>) = match (f, args.as_slice()) {
            (Func::Abs, [u]) => (self.signs(u, lo, hi), Box::new(move |_, s| if s == Neg { Expr::Neg(Box::new(u.clone())) } else { u.clone() })),
            (Func::Sign, [u]) => (self.signs(u, lo, hi), Box::new(|_, s| Expr::Num(if s == Neg { -1.0 } else if s == Zero { 0.0 } else { 1.0 }))),
            (Func::Heaviside, [u]) => (self.signs(u, lo, hi), Box::new(|_, s| Expr::Num(if s == Neg { 0.0 } else if s == Zero { 0.5 } else { 1.0 }))),
            (Func::Min | Func::Max, [_]) => (Cut::uniform(lo, hi, Pos), Box::new(|_, _| first.clone())),
            (Func::Min | Func::Max, [a, rest @ ..]) => {
                let b = if let [b] = rest { b.clone() } else { Expr::Call(*f, rest.to_vec()) };
                let small = *f == Func::Min;
                (self.signs(&sub(a, &b), lo, hi), Box::new(move |_, s| if (s == Neg) == small { a.clone() } else { b.clone() }))
            }
            (Func::Mod, [a, b]) => {
                let w = bin(BinOp::Div, a, b);
                let cut = self.crossings(&w, lo, hi);
                (cut, Box::new(move |x, _| {
                    let k = self.value(&bin(BinOp::Div, a, b), x).v.floor();
                    sub(a, &bin(BinOp::Mul, b, &Expr::Num(k)))
                }))
            }
            (Func::Floor | Func::Ceil | Func::Round, [u]) => {
                let w = if *f == Func::Round { bin(BinOp::Add, u, &Expr::Num(0.5)) } else { u.clone() };
                let cut = self.crossings(&w, lo, hi);
                (cut, Box::new(move |x, _| {
                    let v = self.value(u, x).v;
                    Expr::Num(match f {
                        Func::Floor => v.floor(),
                        Func::Ceil => v.ceil(),
                        _ => v.round(),
                    })
                }))
            }
            _ => return (vec![(lo, hi, Err(Unknown))], Vec::new()),
        };
        let mut out = Vec::with_capacity(cut.gaps.len());
        for (k, &g) in cut.gaps.iter().enumerate() {
            let (a, b) = (cut.xs[k], cut.xs[k + 1]);
            let part = if matches!(g, Undef | Unknown) { Err(g) } else { Ok(replace(e, node, &with(0.5 * a + 0.5 * b, g))) };
            out.push((a, b, part));
        }
        (out, cut.xs)
    }

    /// 場合分け `[条件の数, 狭い不等号の印, 余白…, 値]…` を、条件の変わる点の間ごとの式に（標本では、幅の狭い場合
    /// $\mathbf1_{(0,1/10)}$ を見落とすので、余白の符号から決める）
    #[allow(clippy::type_complexity)]
    fn split_cases(&self, e: &Expr, node: &Expr, args: &[Expr], lo: f64, hi: f64) -> (Vec<(f64, f64, Result<Expr, Sign>)>, Vec<f64>) {
        let stuck = || (vec![(lo, hi, Err(Unknown))], Vec::new());
        let mut list: Vec<(Vec<(Piece, bool)>, &Expr)> = Vec::new();
        let mut k = 0;
        while k + 2 < args.len() {
            let (Expr::Num(n), Expr::Num(strict)) = (&args[k], &args[k + 1]) else { return stuck() };
            let (n, strict) = (*n as usize, *strict as u64);
            let Some(value) = args.get(k + 2 + n) else { return stuck() };
            let margins = args[k + 2..k + 2 + n].iter().enumerate().map(|(j, m)| (self.signs(m, lo, hi), strict >> j & 1 == 1)).collect();
            list.push((margins, value));
            k += n + 3;
        }
        let mut xs: Vec<f64> = list.iter().flat_map(|(m, _)| m.iter().flat_map(|(c, _)| c.xs.iter().copied())).filter(|x| *x > lo && *x < hi).chain([lo, hi]).collect();
        xs.sort_by(f64::total_cmp);
        xs.dedup();
        let mut out = Vec::with_capacity(xs.len());
        for w in xs.windows(2) {
            let mid = 0.5 * w[0] + 0.5 * w[1];
            let sign = |c: &Piece| c.gaps.iter().enumerate().find(|(k, _)| c.xs[*k] <= mid && mid <= c.xs[k + 1]).map_or(Unknown, |(_, g)| *g);
            let mut part = Err(Undef);
            for (margins, value) in &list {
                let holds = |(c, strict): &(Piece, bool)| match sign(c) {
                    Pos => Some(true),
                    Zero => Some(!strict),
                    Neg | Undef => Some(false),
                    Unknown => None,
                };
                let all: Vec<Option<bool>> = margins.iter().map(holds).collect();
                if all.iter().all(|h| *h == Some(true)) {
                    let undefined = matches!(value, Expr::Num(v) if v.is_nan());
                    part = if undefined { Err(Undef) } else { Ok(replace(e, node, value)) };
                    break;
                }
                if !all.contains(&Some(false)) {
                    part = Err(Unknown);
                    break;
                }
            }
            out.push((w[0], w[1], part));
        }
        (out, xs)
    }

    /// w が整数になる点で分ける（間の値は Pos。値の無い所は Undef）
    pub fn crossings(&self, w: &Expr, lo: f64, hi: f64) -> Piece {
        // w = αx + β なら、整数を数え上げる
        if let Some(f) = self.fraction(w).filter(|f| f.num.deg() <= 1 && f.den.deg() == 0 && f.bad.deg() == 0) {
            let d = f.den.lc();
            let c = |k: usize| f.num.0.get(k).cloned().unwrap_or(Rat::ZERO) / &d;
            let (alpha, beta) = (c(1), c(0));
            let (a, b) = (self.value(w, lo).v, self.value(w, hi).v);
            let (n0, n1) = (a.min(b).ceil(), a.max(b).floor());
            if alpha != Rat::ZERO && n1 - n0 < 1e6 {
                let mut xs = vec![lo];
                let mut at = vec![if a.fract() == 0.0 { Zero } else { Pos }];
                let mut inner: Vec<f64> = Vec::new();
                let mut n = n0;
                while n <= n1 {
                    if let Some(r) = rat_of_literal(n) {
                        inner.push(((r - &beta) / &alpha).to_f64().value() + 0.0);
                    }
                    n += 1.0;
                }
                inner.sort_by(f64::total_cmp);
                for x in inner.into_iter().filter(|x| *x > lo && *x < hi) {
                    xs.push(x);
                    at.push(Zero);
                }
                xs.push(hi);
                at.push(if b.fract() == 0.0 { Zero } else { Pos });
                return Cut { gaps: vec![Pos; xs.len() - 1], xs, at };
            }
        }
        let pi_w = Expr::Bin(BinOp::Mul, Box::new(Expr::Const(Constant::Pi)), Box::new(w.clone()));
        self.signs(&Expr::Call(Func::Sin, vec![pi_w]), lo, hi).map(|s| if s == Neg { Pos } else { s })
    }

    // ---------------------------------------------------------------- 値のある所

    /// 式の値のある所を Pos、無い所を Undef にする
    pub fn domain(&self, e: &Expr, lo: f64, hi: f64) -> Piece {
        let mut out = Cut::uniform(lo, hi, Pos);
        self.restrict(e, lo, hi, &mut out);
        out
    }

    fn restrict(&self, e: &Expr, lo: f64, hi: f64, out: &mut Piece) {
        if !e.uses_var(self.var) {
            if self.value(e, lo).v.is_nan() {
                *out = Cut::uniform(lo, hi, Undef);
            }
            return;
        }
        // $(-1)^x$・$(-2)^x$ は、ほとんどの x で実数の値が無いが、整数の x にはある。「値の無い区間」と言うと、その点の値まで無いことになる
        // （$\{n\in\mathbb Z\mid(-1)^n=1\}$ が空集合になっていた）
        if let Expr::Bin(BinOp::Pow, a, b) = e {
            if b.uses_var(self.var) && !a.uses_var(self.var) && self.value(a, lo).v <= 0.0 {
                *out = out.combine(&Cut::uniform(lo, hi, Unknown), |x| self.tol(x), |a, _| if a == Undef { Undef } else { Unknown });
                return;
            }
        }
        let mut need = |u: &Expr, ok: &dyn Fn(Sign) -> bool| {
            let s = self.signs(u, lo, hi).map(|s| if s == Unknown { Unknown } else if ok(s) { Pos } else { Undef });
            *out = out.combine(&s, |x| self.tol(x), |a, b| if a == Undef || b == Undef { Undef } else if a == Unknown || b == Unknown { Unknown } else { Pos });
        };
        let square = |u: &Expr| {
            // 1 − u²
            Expr::Bin(BinOp::Sub, Box::new(Expr::Num(1.0)), Box::new(Expr::Bin(BinOp::Pow, Box::new(u.clone()), Box::new(Expr::Num(2.0)))))
        };
        match e {
            Expr::Bin(BinOp::Div, _, b) => need(b, &|s| matches!(s, Neg | Pos)),
            Expr::Bin(BinOp::Pow, a, b) => {
                if b.uses_var(self.var) {
                    need(a, &|s| s == Pos);
                } else {
                    let n = self.value(b, lo);
                    let int = n.err == 0.0 && n.v.fract() == 0.0;
                    need(a, &|s| match s {
                        Neg => int,
                        Zero => n.v >= 0.0,
                        s => s == Pos,
                    });
                }
            }
            Expr::Call(f, args) => match (f, args.as_slice()) {
                (Func::Sqrt, [u]) => need(u, &|s| matches!(s, Zero | Pos)),
                (Func::Ln | Func::Log10, [u]) => need(u, &|s| s == Pos),
                (Func::Tan | Func::Sec, [u]) => need(&Expr::Call(Func::Cos, vec![u.clone()]), &|s| matches!(s, Neg | Pos)),
                (Func::Cot | Func::Csc, [u]) => need(&Expr::Call(Func::Sin, vec![u.clone()]), &|s| matches!(s, Neg | Pos)),
                (Func::Asin | Func::Acos, [u]) => need(&square(u), &|s| matches!(s, Zero | Pos)),
                (Func::Atanh, [u]) => need(&square(u), &|s| s == Pos),
                (Func::Acosh, [u]) => {
                    let g = Expr::Bin(BinOp::Sub, Box::new(u.clone()), Box::new(Expr::Num(1.0)));
                    need(&g, &|s| matches!(s, Zero | Pos))
                }
                (Func::Surd, [u, n]) if !n.uses_var(self.var) && self.value(n, lo).v.rem_euclid(2.0) != 1.0 => need(u, &|s| matches!(s, Zero | Pos)),
                (Func::Mod, [_, b]) => need(b, &|s| matches!(s, Neg | Pos)),
                _ => {}
            },
            _ => {}
        }
        match e {
            Expr::Neg(a) => self.restrict(a, lo, hi, out),
            Expr::Bin(_, a, b) => {
                self.restrict(a, lo, hi, out);
                self.restrict(b, lo, hi, out);
            }
            Expr::Call(_, args) => args.iter().for_each(|a| self.restrict(a, lo, hi, out)),
            _ => {}
        }
    }

    // ---------------------------------------------------------------- なめらかな式

    /// 開区間 (p, q) で値があって折れ目の無い式の符号（端の点の値は呼び出し側が決める）
    fn smooth(&self, e: &Expr, p: f64, q: f64) -> Piece {
        // いつも 0（sin² + cos² = 1）: なめらかな式の零点は、いつも 0 でなければ離れているので、ばらばらの点で 0 なら全体で 0。
        // 遠くの点は、0 に近づく式（t e^(−t)）が丸めで 0 になるので使わない
        let (mut a, mut b) = (p.max(-self.near), q.min(self.near));
        if a >= b {
            (a, b) = if p > 0.0 { (p, q.min(p + self.size)) } else { (p.max(q - self.size), q) };
        }
        let inner = |t: f64| a + (b - a) * t;
        // 小さすぎて 0 に丸まった値（原点から遠い山 e^(−(x − 300)²) の、原点の近く）は、0 の証拠にしない
        let spots = [0.5, 0.123, 0.271, 0.382, 0.617, 0.749, 0.891, 0.967].map(inner);
        if spots.iter().all(|&x| self.sign_at(e, x) == Zero) && !spots.iter().any(|&x| self.vanished(e, x)) {
            return Cut::uniform(p, q, Zero);
        }
        let Some(first) = self.program(e) else { return Cut::uniform(p, q, Unknown) };
        if !first.supports_interval() {
            return self.by_samples(e, &first, p, q);
        }
        let mut ders: Vec<(Expr, Program)> = vec![(e.clone(), first)];
        let mut full = false;
        let mut queue: VecDeque<(f64, f64)> = VecDeque::from([(p, q)]);
        let mut done: Vec<Piece> = Vec::new();
        let mut left: Vec<(f64, f64)> = Vec::new();
        let mut late = false;
        while let Some((l, r)) = queue.pop_front() {
            late |= self.out_of_time();
            if late {
                left.push((l, r));
                continue;
            }
            let cell = [Interval::new(l, r)];
            let v = ders[0].1.eval_interval_dec(&cell);
            if !v.is_empty() && v.dec >= Dec::Def && !v.may_contain_zero() {
                done.push(Cut::uniform(l, r, if v.lo > 0.0 { Pos } else { Neg }));
                continue;
            }
            if v.dec >= Dec::Dac {
                // 0 にならない導関数を探す（小さい区間ほど高い階まで）
                let orders = if r - l > 0.1 * self.size || l.abs().min(r.abs()) >= self.near { 2 } else { MAX_ORDER };
                let mut found = None;
                let mut apart = None;
                for k in 1..=orders {
                    // 高階の導関数は式が何倍にも長くなる: 微分そのものに時間がかかる前に止める
                    if ders.len() <= k && !full && k > 1 && nodes(&ders[k - 1].0) > MAX_NODES {
                        full = true;
                    }
                    if ders.len() <= k && !full {
                        match crate::diff::diff(&ders[k - 1].0, self.var).ok().and_then(|d| self.program(&d).map(|p| (d, p))) {
                            Some((d, p)) if p.supports_interval() && p.op_count() < 300 => ders.push((d, p)),
                            _ => full = true,
                        }
                    }
                    let Some(d) = ders.get(k) else { break };
                    let v = d.1.eval_interval_dec(&cell);
                    if v.dec < Dec::Dac {
                        break;
                    }
                    if !v.may_contain_zero() {
                        found = Some(k);
                        break;
                    }
                    // 平均値の定理: |g(x)| ≥ |g(m)| − (幅の半分)·max|g'|。同じ変数が何度も出る式の、区間演算の広がりを抑える
                    if k == 1 {
                        let m = 0.5 * l + 0.5 * r;
                        let g = self.value(e, m);
                        if g.v.abs() > 4.0 * g.err + 1.001 * (0.5 * (r - l)) * v.lo.abs().max(v.hi.abs()) {
                            apart = Some(Sign::of(g.v));
                            break;
                        }
                    }
                }
                if let Some(s) = apart {
                    done.push(Cut::uniform(l, r, s));
                    continue;
                }
                if let Some(c) = found.and_then(|k| self.isolated(&ders[..=k], l, r)) {
                    done.push(c);
                    continue;
                }
            }
            let m = 0.5 * l + 0.5 * r;
            // 値の無くなる端のすぐ近く（tan の極など）は、区間演算がいつまでも答えない
            let margin = 1e-8 * (1.0 + m.abs());
            let edge = v.dec < Dec::Def && (r <= p + margin || l >= q - margin);
            // 値の幅が、1 点での区間演算の幅（足した丸めの分）と同じくらい: 分けても決まらない（遠くの e^(−t²)）
            let at = ders[0].1.eval_interval_dec(&[Interval::new(m, m)]);
            let mut faint = r - l <= self.size && v.bounded() && at.bounded() && at.may_contain_zero() && v.lo.abs().max(v.hi.abs()) <= 2.0 * (at.hi - at.lo);
            // 桁落ちで、両端も真ん中も丸めの分しか値が無い（遠くの (eᵗ + e⁻ᵗ)² − (eᵗ − e⁻ᵗ)²）
            faint |= r - l <= 1e-2 * self.size && v.dec >= Dec::Dac && [l, m, r].iter().all(|&x| self.sign_at(e, x) == Zero);
            let far = l.abs().min(r.abs()) >= self.near && r - l <= l.abs().max(r.abs()) / 16.0;
            if far || edge || faint || !(l < m && m < r) || r - l <= 1e-15 * self.size + 4.0 * EPS * m.abs() {
                left.push((l, r));
            } else {
                queue.push_back((l, m));
                queue.push_back((m, r));
            }
        }
        // 決まらなかった所を、続いたかたまりにまとめる
        left.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut groups: Vec<(f64, f64)> = Vec::new();
        for (l, r) in left {
            match groups.last_mut() {
                Some(g) if g.1 == l => g.1 = r,
                _ => groups.push((l, r)),
            }
        }
        done.extend(groups.into_iter().map(|(l, r)| self.unsettled(e, l, r, p, q)));
        done.sort_by(|a, b| a.xs[0].total_cmp(&b.xs[0]));
        self.stitch(done, &|_| None).simplified()
    }

    /// 区間 [l, r] の零点（`ders` の終わりの導関数は、[l, r] で 0 にならない）。
    /// 零点の間の値が丸めで 0 になる（$\cosh x^5 - 1$ の 0 の近く）なら、零点の場所が決まらないので None
    fn isolated(&self, ders: &[(Expr, Program)], l: f64, r: f64) -> Option<Piece> {
        let mut cuts: Vec<f64> = Vec::new();
        for (e, p) in ders[..ders.len() - 1].iter().rev() {
            // `cuts` は 1 つ上の導関数の零点。その間では e は単調
            let mut xs = vec![l];
            xs.extend(cuts.iter().copied().filter(|x| *x > l && *x < r));
            xs.push(r);
            let s: Vec<Sign> = xs.iter().map(|&x| self.sign_at(e, x)).collect();
            let mut found: Vec<f64> = Vec::new();
            for k in 0..xs.len() {
                if s[k] == Zero {
                    found.push(xs[k]);
                }
                if k + 1 < xs.len() && matches!((s[k], s[k + 1]), (Neg, Pos) | (Pos, Neg)) {
                    found.push(self.bisect(p, xs[k], xs[k + 1], s[k] == Neg));
                }
            }
            found.dedup();
            cuts = found;
        }
        let e = &ders[0].0;
        let mut xs = vec![l];
        xs.extend(cuts.iter().copied().filter(|x| *x > l && *x < r));
        xs.push(r);
        let at: Vec<Sign> = xs.iter().map(|x| if cuts.contains(x) { Zero } else { self.sign_at(e, *x) }).collect();
        let mids: Vec<f64> = xs.windows(2).map(|w| 0.5 * w[0] + 0.5 * w[1]).collect();
        let gaps: Vec<Sign> = self.eval(&ders[0].1, &mids).into_iter().map(Sign::of).collect();
        (r - l < 1e-9 * self.size || gaps.iter().all(|g| matches!(g, Neg | Pos))).then_some(Cut { xs, at, gaps })
    }

    /// 符号の変わる所（`rising` なら負から正）。小さい区間に 9 等分しながら詰め、いちばん短い小数に寄せる
    fn bisect(&self, p: &Program, l: f64, r: f64, rising: bool) -> f64 {
        let (mut l, mut r) = (l, r);
        for _ in 0..40 {
            if r - l <= 2.0 * EPS * l.abs().max(r.abs()) || r - l <= 1e-17 * self.size {
                break;
            }
            let xs: Vec<f64> = (1..9).map(|k| l + (r - l) * f64::from(k) / 9.0).filter(|x| *x > l && *x < r).collect();
            if xs.is_empty() {
                break;
            }
            let v = self.eval(p, &xs);
            // 初めて右の側の符号になる点の手前まで
            let k = v.iter().position(|v| if rising { *v >= 0.0 } else { *v <= 0.0 }).unwrap_or(xs.len());
            let (a, b) = (if k > 0 { xs[k - 1] } else { l }, if k < xs.len() { xs[k] } else { r });
            if k < xs.len() && v[k] == 0.0 {
                (l, r) = (b, b);
                break;
            }
            (l, r) = (a, b);
        }
        let pad = 2.0 * EPS * l.abs().max(r.abs());
        crate::boundary::shortest(l - pad, r + pad)
    }

    /// 区間演算で決まらずに残った [l, r]（(p, q) の中）
    fn unsettled(&self, e: &Expr, l: f64, r: f64, p: f64, q: f64) -> Piece {
        let far = l.abs().max(r.abs()) > self.near && r - l > 1e-6 * l.abs().max(r.abs());
        if far {
            return Cut::uniform(l, r, Unknown);
        }
        // 端（値の無くなる点）に近づく標本
        let toward = |end: f64, other: f64| (0..40).map(move |i| end + (other - end) * 0.7_f64.powi(i + 1)).filter(move |x| *x != end);
        let mut xs: Vec<f64> = (1..12).map(|k| l + (r - l) * f64::from(k) / 12.0).collect();
        if l == p {
            xs.extend(toward(l, r));
        }
        if r == q {
            xs.extend(toward(r, l));
        }
        xs.retain(|x| *x > l && *x < r);
        xs.extend([l, r].iter().filter(|x| **x != p && **x != q));
        let mut seen: Vec<Sign> = Vec::new();
        let mut lost = false;
        for s in xs.iter().map(|&x| self.sign_at(e, x)) {
            if matches!(s, Neg | Pos) && !seen.contains(&s) {
                seen.push(s);
            }
            lost |= s == Undef;
        }
        let narrow = r - l <= 1e-2 * self.size.min(q - p) || r - l <= 1e-6 * self.size;
        if l == p || r == q {
            return match seen.as_slice() {
                [s] if narrow => Cut::uniform(l, r, *s),
                [] if narrow && !lost => Cut::uniform(l, r, Zero),
                _ => Cut::uniform(l, r, Unknown),
            };
        }
        if !narrow {
            return Cut::uniform(l, r, Unknown);
        }
        // 高い次数で接する零点: かたまりの中の 1 点とみなす
        let (sl, sr) = (self.sign_at(e, l), self.sign_at(e, r));
        if seen.len() == 1 && xs.iter().all(|&x| self.sign_at(e, x) != Zero) {
            return Cut::uniform(l, r, seen[0]);
        }
        let mid = crate::boundary::shortest(l + 0.25 * (r - l), r - 0.25 * (r - l));
        let side = |s: Sign, other: Sign| if matches!(s, Neg | Pos) { s } else { other };
        let (a, b) = (side(sl, side(sr, Pos)), side(sr, side(sl, Pos)));
        Cut { xs: vec![l, mid, r], at: vec![a, Zero, b], gaps: vec![a, b] }
    }

    /// 区間演算の使えない式（特殊関数・積分）: 標本の符号の変わり目と、|値| の小さくなる所。見落としうるので `sampled` を立てる
    fn by_samples(&self, e: &Expr, prog: &Program, p: f64, q: f64) -> Piece {
        self.sampled.set(true);
        const N: usize = 1024;
        let xs: Vec<f64> = (0..N).map(|k| p + (q - p) * (k as f64 + 0.5) / N as f64).collect();
        let v = self.eval(prog, &xs);
        let mut cuts: Vec<(f64, Sign)> = Vec::new();
        for k in 0..N - 1 {
            let (a, b) = (v[k], v[k + 1]);
            if a == 0.0 {
                cuts.push((xs[k], Zero));
            } else if a.is_nan() != b.is_nan() {
                let (mut l, mut r) = (xs[k], xs[k + 1]);
                for _ in 0..60 {
                    let m = 0.5 * (l + r);
                    if self.eval(prog, &[m])[0].is_nan() == a.is_nan() { l = m } else { r = m }
                }
                cuts.push((crate::boundary::shortest(l, r), self.sign_at(e, 0.5 * (l + r))));
            } else if a * b < 0.0 {
                let x = self.bisect(prog, xs[k], xs[k + 1], a < 0.0);
                let near = self.eval(prog, &[x - 1e-9 * self.size, x + 1e-9 * self.size]);
                // 近づいても値が小さくならなければ、跳び・極
                let jump = near.iter().any(|w| w.abs() > 0.5 * a.abs().min(b.abs()));
                cuts.push((x, if jump { self.sign_at(e, x) } else { Zero }));
            } else if k > 0 && v[k - 1].abs() > a.abs() && a.abs() < b.abs() && v[k - 1] * a > 0.0 {
                // 接する零点の候補（黄金分割の代わりに 3 等分）
                let (mut l, mut r) = (xs[k - 1], xs[k + 1]);
                for _ in 0..80 {
                    let (m1, m2) = (l + (r - l) / 3.0, r - (r - l) / 3.0);
                    let w = self.eval(prog, &[m1, m2]);
                    if w[0].abs() < w[1].abs() { r = m2 } else { l = m1 }
                }
                let x = crate::boundary::shortest(l, r);
                if self.sign_at(e, x) == Zero {
                    cuts.push((x, Zero));
                }
            }
        }
        let mut out: Piece = Cut { xs: vec![p], at: vec![self.sign_at(e, p)], gaps: Vec::new() };
        for (x, s) in cuts.into_iter().chain([(q, self.sign_at(e, q))]) {
            let last = out.xs[out.xs.len() - 1];
            if x <= last {
                continue;
            }
            out.gaps.push(self.sign_at(e, 0.5 * (last + x)));
            out.xs.push(x);
            out.at.push(s);
        }
        out.simplified()
    }
}

/// 実数の関数としての値（複素数の式の tan は、極から 10⁻⁸ の所で値が無くなる）
fn real_function(f: Func) -> Option<fn(f64) -> f64> {
    Some(match f {
        Func::Sin => f64::sin,
        Func::Cos => f64::cos,
        Func::Tan => f64::tan,
        Func::Cot => |x| x.cos() / x.sin(),
        Func::Sec => |x| 1.0 / x.cos(),
        Func::Csc => |x| 1.0 / x.sin(),
        Func::Asin => f64::asin,
        Func::Acos => f64::acos,
        Func::Atan => f64::atan,
        Func::Sinh => f64::sinh,
        Func::Cosh => f64::cosh,
        Func::Tanh => f64::tanh,
        Func::Exp => f64::exp,
        Func::Ln => f64::ln,
        Func::Log10 => f64::log10,
        Func::Sqrt => f64::sqrt,
        _ => return None,
    })
}

/// 式の節の数
fn nodes(e: &Expr) -> usize {
    1 + match e {
        Expr::Neg(a) => nodes(a),
        Expr::Bin(_, a, b) => nodes(a) + nodes(b),
        Expr::Call(_, args) => args.iter().map(nodes).sum(),
        _ => 0,
    }
}

/// 式の中の `node` を `with` に置き換える
pub(crate) fn replace(e: &Expr, node: &Expr, with: &Expr) -> Expr {
    if e == node {
        return with.clone();
    }
    match e {
        Expr::Neg(a) => Expr::Neg(Box::new(replace(a, node, with))),
        Expr::Bin(op, a, b) => Expr::Bin(*op, Box::new(replace(a, node, with)), Box::new(replace(b, node, with))),
        Expr::Call(f, args) => Expr::Call(*f, args.iter().map(|a| replace(a, node, with)).collect()),
        e => e.clone(),
    }
}
