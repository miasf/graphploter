//! 文字を含む極限の、例外の値。
//!
//! 文字 x を含んだまま計算した $\lim_{n\to\infty}f_n(x)$ は、主な項の係数が 0 になる x では成り立たないことがある
//! （$\frac{nx^2}{nx^2+1}\to1$ は $x=0$ だけ 0、$\lim_{t\to x}\frac1t=\frac1x$ は $x=0$ だけ値なし）。
//! 分母・根号・対数の中身・限りなく大きくなる指数の、主な項の係数を取り出し、その零点を全部挙げて、そこだけ別に計算する。
//!
//! 挙げきれたとき（[`points`]）、残りの x では、分母の主な項が 0 にならず、根号と対数の中身が正なので、
//! 文字のままの計算が正しい。知らない関数があれば、挙げきれない（None）。

use super::pointwise::LETTER;
use super::State;
use crate::eval::Params;
use crate::exact::limit::{limit, Lim, Point};
use crate::exact::term::{mul, pow, Term};
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Constant, Expr, Formula, Rel, SetE};

/// 極限の変数の、計算の中での名前（端 0 へ右から、または ∞ へ）
const STEP: &str = "#h";

/// 主な項の係数への求め
enum Need {
    /// 0 でない
    Nonzero(Expr),
    /// 正
    Positive(Expr),
}

struct Walk<'a> {
    params: &'a Params,
    to: Point,
    /// 番号を動く極限か（$x^n$ の底は負でもよい）
    whole: bool,
    needs: Vec<Need>,
}

/// 極限 `whole`（[`LETTER`] を含む）の答えが変わりうる x の値を、範囲 `set` の中で全部。挙げきれなければ None
pub(super) fn points(whole: &Expr, set: &SetE, params: &Params) -> Option<Vec<Expr>> {
    let Expr::Binder { op, var, args, body } = whole else { return None };
    if !matches!(op.as_str(), "lim" | "seqlim") || var == LETTER {
        return None;
    }
    let to = args.first()?;
    let endless = to.infinity_sign();
    let step = Expr::Var(STEP.into());
    let (at, point) = match endless {
        Some(1) => (step, Point::PlusInf),
        Some(_) => (Expr::Neg(Box::new(step)), Point::PlusInf),
        None => (Expr::Bin(BinOp::Add, Box::new(to.clone()), Box::new(step)), Point::Finite(Term::int(0))),
    };
    // 定義した関数 g(1+te^{iθ}) は、式に開いてから
    let body = crate::judge::induction::opened(body).substitute(&|v| (v == var).then(|| at.clone()));
    let whole = endless == Some(1) && matches!(var.as_str(), "n" | "k" | "m" | "j" | "l" | "N" | "M");
    let mut w = Walk { params, to: point, whole, needs: Vec::new() };
    crate::exact::with_work_limit(crate::exact::DEFAULT_WORK / 5, || w.walk(&body)).0?;
    zeros(w.needs, set, params)
}

/// 定積分・和 `whole` の値が無くなりうる x の値を、範囲 `set` の中で全部。中の分母が 0 になる所（番号の文字も、端の間の実数として調べる）
pub(super) fn inside(whole: &Expr, set: &SetE, params: &Params) -> Option<Vec<Expr>> {
    fn walk(e: &Expr, ends: &mut Vec<(String, SetE)>, set: &SetE, params: &Params, needs: &mut Vec<Need>) -> Option<()> {
        if !e.uses_var(LETTER) {
            return Some(());
        }
        // 割る式が、どの x・どの積分の文字でも 0 にならないか
        let mut apart = |b: &Expr, ends: &[(String, SetE)]| -> Option<()> {
            let used: Vec<&(String, SetE)> = ends.iter().filter(|r| b.uses_var(&r.0)).collect();
            if !b.uses_var(LETTER) {
                return Some(());
            }
            if used.is_empty() {
                needs.push(Need::Nonzero(b.clone()));
                return Some(());
            }
            [Rel::Gt, Rel::Lt]
                .into_iter()
                .any(|r| {
                    let row = Formula::Chain(Chain { exprs: vec![b.clone(), Expr::Num(0.0)], rels: vec![r], pos: vec![0; 2] });
                    let row = used.iter().fold(row, |f, (v, s)| Formula::Quant { exists: false, var: v.clone(), range: Some(Box::new(s.clone())), body: Box::new(f) });
                    crate::judge::told_on(LETTER, set, row, params) == Some(true)
                })
                .then_some(())
        };
        match e {
            Expr::Bin(op, a, b) => {
                if *op == BinOp::Div || *op == BinOp::Pow && matches!(&**b, Expr::Num(k) if *k < 0.0) || *op == BinOp::Pow && matches!(&**b, Expr::Neg(k) if matches!(**k, Expr::Num(_))) {
                    apart(if *op == BinOp::Div { b } else { a }, ends)?;
                }
                walk(a, ends, set, params, needs)?;
                walk(b, ends, set, params, needs)
            }
            Expr::Binder { op, var, args, body } if matches!(op.as_str(), "int" | "sum" | "prod") && args.len() == 2 => {
                ends.push((var.clone(), SetE::Interval { lo: args[0].clone(), hi: args[1].clone(), lo_open: args[0].infinity_sign().is_some(), hi_open: args[1].infinity_sign().is_some() }));
                walk(body, ends, set, params, needs)?;
                ends.pop();
                Some(())
            }
            Expr::Neg(a) => walk(a, ends, set, params, needs),
            Expr::Call(_, args) => args.iter().try_for_each(|a| walk(a, ends, set, params, needs)),
            Expr::Var(_) => Some(()),
            _ => None,
        }
    }
    let mut needs = Vec::new();
    walk(&crate::judge::induction::opened(whole), &mut Vec::new(), set, params, &mut needs)?;
    zeros(needs, set, params)
}

/// 式 `e`（[`LETTER`] の式）に値が無いかもしれない x の値を、範囲 `set` の中で全部
pub(super) fn gaps(e: &Expr, set: &SetE, params: &Params) -> Option<Vec<Expr>> {
    let mut w = Walk { params, to: Point::PlusInf, whole: false, needs: Vec::new() };
    w.walk(&crate::judge::induction::opened(e))?;
    zeros(w.needs, set, params)
}

/// 文字 `var` の式が、`var` ≥ `from` のどの実数でも値を持つと示せるか
pub(crate) fn defined_from(e: &Expr, var: &str, from: i64, params: &Params) -> bool {
    let e = e.substitute(&|v| (v == var).then(|| Expr::Var(LETTER.into())));
    let lo = if from < 0 { Expr::Neg(Box::new(Expr::Num(-from as f64))) } else { Expr::Num(from as f64) };
    let set = SetE::Interval { lo, hi: Expr::Num(f64::INFINITY), lo_open: false, hi_open: true };
    gaps(&e, &set, params).is_some_and(|v| v.is_empty())
}

/// 数を入れた式の状態（決まらなければ None）
pub(super) fn state_at(e: &Expr, at: &Expr, params: &Params) -> Option<State> {
    let e = e.substitute(&|v| (v == LETTER).then(|| at.clone()));
    match super::eval::of_expr(&e, params, super::eval::WORK).0 {
        Ok(State::Value(v)) if !v.is_number() => None,
        Ok(State::Finite | State::Hits) | Err(_) => None,
        Ok(s) => Some(s),
    }
}

fn zeros(needs: Vec<Need>, set: &SetE, params: &Params) -> Option<Vec<Expr>> {
    let mut out: Vec<Expr> = Vec::new();
    for need in needs {
        let (c, positive) = match need {
            Need::Nonzero(c) => (c, false),
            Need::Positive(c) => (c, true),
        };
        let zero = |e: &Expr, r: Rel| Formula::Chain(Chain { exprs: vec![e.clone(), Expr::Num(0.0)], rels: vec![r], pos: vec![0; 2] });
        if positive && crate::judge::told_on(LETTER, set, zero(&c, Rel::Ge), params) != Some(true) {
            return None;
        }
        for r in crate::judge::real_zeros::solutions(LETTER, Some(set), &zero(&c, Rel::Eq), params)? {
            let at = r.exact?;
            if !out.contains(&at) {
                out.push(at);
            }
        }
    }
    Some(out)
}

impl Walk<'_> {
    fn walk(&mut self, e: &Expr) -> Option<()> {
        // 文字の無い部分は、どの x でも同じ
        if !e.uses_var(LETTER) {
            return Some(());
        }
        match e {
            Expr::Var(_) => Some(()),
            Expr::Neg(a) => self.walk(a),
            Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => {
                self.walk(a)?;
                self.walk(b)
            }
            Expr::Bin(BinOp::Div, a, b) => {
                self.walk(a)?;
                self.walk(b)?;
                self.nonzero(b)
            }
            Expr::Bin(BinOp::Pow, a, b) => {
                self.walk(a)?;
                self.walk(b)?;
                self.power(a, b)
            }
            // n 乗根 a^{1/n}
            Expr::Call(Func::Surd, args) if args.len() == 2 => {
                self.walk(&args[0])?;
                self.walk(&args[1])?;
                self.positive(&args[0])?;
                self.unbounded(&Expr::Bin(BinOp::Div, Box::new(Expr::Call(Func::Ln, vec![args[0].clone()])), Box::new(args[1].clone())))
            }
            Expr::Call(f, args) => {
                let [u] = args.as_slice() else { return None };
                self.walk(u)?;
                match f {
                    Func::Sin | Func::Cos | Func::Exp | Func::Sinh | Func::Cosh | Func::Tanh | Func::Atan | Func::Asinh | Func::Abs | Func::Conj | Func::Re | Func::Im => self.unbounded(u),
                    Func::Ln | Func::Log10 | Func::Sqrt => self.positive(u),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    fn power(&mut self, a: &Expr, b: &Expr) -> Option<()> {
        if matches!(a, Expr::Const(Constant::E)) || matches!(a, Expr::Num(q) if *q > 0.0) {
            return self.unbounded(b);
        }
        match b {
            Expr::Num(k) if k.fract() == 0.0 => return if *k > 0.0 { Some(()) } else { self.nonzero(a) },
            Expr::Neg(k) if matches!(&**k, Expr::Num(k) if k.fract() == 0.0) => return self.nonzero(a),
            _ => {}
        }
        // $x^n$ は、底が 0・±1 の所で変わる（間の範囲は、場合分けのほうで分かれている）
        if self.whole && !a.uses_var(STEP) && !b.uses_var(LETTER) {
            for c in [0.0, 1.0, -1.0] {
                self.needs.push(Need::Nonzero(Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(Expr::Num(c)))));
            }
            return Some(());
        }
        self.positive(a)?;
        self.unbounded(&Expr::Bin(BinOp::Mul, Box::new(b.clone()), Box::new(Expr::Call(Func::Ln, vec![a.clone()]))))
    }

    /// 主な項の係数と、その増え方（0 なら一定、正なら限りなく大きくなる）
    fn lead(&self, u: &Expr) -> Option<(Expr, i32)> {
        if !u.uses_var(STEP) {
            return Some((u.clone(), 0));
        }
        let defs = crate::expand::current_defs();
        let t = crate::exact::convert::Converter::new(&defs, self.params).with_letters(&[LETTER.to_string(), STEP.to_string()], &[], u).ok()?;
        // 0 へ近づくときは、大きくなる量は 1/h
        let up = if matches!(self.to, Point::PlusInf) { 1 } else { -1 };
        // 倍にした次数（$\sqrt n$ も）。合う次数だけが、0 でない有限の値になる（大きくなる向きは、係数の符号が分からず求まらないこともある）
        for k in (0i32..=8).chain((1..=8).map(|k| -k)) {
            let scaled = mul(vec![t.clone(), pow(Term::Sym(STEP.into()), Term::Num(crate::exact::num::Rat::from_parts_signed((-k * up).into(), 2.into())))]);
            if let Ok(Lim::Value(v)) = limit(&crate::exact::commands::expand(&scaled), STEP, &self.to, 1) {
                if !super::shown_zero(&v) {
                    return Some((crate::judge::closed::expr(&v)?, k.signum()));
                }
            }
        }
        None
    }

    fn nonzero(&mut self, u: &Expr) -> Option<()> {
        // 文字の無い分母は、どの x でも同じ
        if !u.uses_var(LETTER) {
            return Some(());
        }
        let (c, _) = self.lead(u)?;
        if c.uses_var(LETTER) {
            self.needs.push(Need::Nonzero(c));
        }
        Some(())
    }

    fn positive(&mut self, u: &Expr) -> Option<()> {
        let (c, _) = self.lead(u)?;
        if c.uses_var(LETTER) {
            self.needs.push(Need::Positive(c));
            return Some(());
        }
        let row = Formula::Chain(Chain { exprs: vec![c, Expr::Num(0.0)], rels: vec![Rel::Gt], pos: vec![0; 2] });
        (crate::belongs::holds(&row, self.params) == Some(true)).then_some(())
    }

    /// 指数や角度は、限りなく大きくなるときだけ、係数の 0 で様子が変わる
    fn unbounded(&mut self, u: &Expr) -> Option<()> {
        // 恒等的に 0 へ近づく速さが分からなくても、有界なら連続
        if u.uses_var(STEP) {
            let defs = crate::expand::current_defs();
            let t = crate::exact::convert::Converter::new(&defs, self.params).with_letters(&[LETTER.to_string(), STEP.to_string()], &[], u).ok()?;
            if matches!(limit(&t, STEP, &self.to, 1), Ok(Lim::Value(_))) {
                return Some(());
            }
            let (c, _) = self.lead(u)?;
            if c.uses_var(LETTER) {
                self.needs.push(Need::Nonzero(c));
            }
        }
        Some(())
    }
}
