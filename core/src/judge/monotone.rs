//! 単調の文 $\forall x\forall y\,(x<y\Rightarrow g(x)<g(y))$ を、導関数の符号で（文書 36 の RG9）。
//!
//! 2 点の値を比べる文は、値が根の節（式で解けない写像。`relation/implicit.rs`）だと代数では決まらない。全体が数直線・区間で、g がそのどこでも
//! 微分できると形から分かるとき（[`smooth`]）、平均値の定理から、$\forall x\ g'(x)>0$ が真なら狭い意味で増える・$\forall x\ g'(x)\ge0$ が真なら広い意味で増える。
//! 逆向きの符号なら偽。符号の文は、これまでの判定（`judge`）へ。

use super::{remembered, Answer};
use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};
use crate::relation::implicit;

/// 全体が、数直線か区間か
fn line(s: Option<&SetE>) -> bool {
    matches!(s, None | Some(SetE::Numbers('ℝ') | SetE::Interval { .. }))
}

pub(super) fn quant(v: &str, range: Option<&SetE>, body: Formula) -> Formula {
    Formula::Quant { exists: false, var: v.into(), range: range.map(|s| Box::new(s.clone())), body: Box::new(body) }
}

pub(super) fn chain(l: Expr, r: Rel, m: Expr) -> Formula {
    Formula::Chain(Chain { exprs: vec![l, m], rels: vec![r], pos: vec![0; 2] })
}

pub(super) fn told(f: &Formula, params: &Params) -> Option<bool> {
    match remembered(f, params)?.answer {
        Answer::Known(t, _) => Some(t),
        // 限られた区間の不等式は、区間を分けて
        Answer::Open { .. } => super::compact::holds(f, params).then_some(true),
    }
}

/// どこでも連続と、形から分かるか: 滑らかな式と、その絶対値の和・差・積・自然数乗
fn continuous(e: &Expr, v: &str, params: &Params) -> bool {
    let go = |e: &Expr| continuous(e, v, params);
    match e {
        Expr::Call(Func::Abs, a) => a.iter().all(go),
        Expr::Neg(a) => go(a),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => go(a) && go(b),
        Expr::Bin(BinOp::Pow, a, k) if matches!(**k, Expr::Num(k) if k >= 0.0 && k.fract() == 0.0) => go(a),
        _ => smooth(e, v, None, params),
    }
}

/// 全体のどこでも微分できると、形から分かるか。割る式・対数の中は、符号の文で確かめる
pub(super) fn smooth(e: &Expr, v: &str, range: Option<&SetE>, params: &Params) -> bool {
    let go = |e: &Expr| smooth(e, v, range, params);
    let always = |l: &Expr, r: Rel| told(&quant(v, range, chain(l.clone(), r, Expr::Num(0.0))), params) == Some(true);
    if !e.uses_var(v) {
        return true;
    }
    match e {
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => true,
        Expr::Neg(a) => go(a),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => go(a) && go(b),
        Expr::Bin(BinOp::Div, a, b) => go(a) && go(b) && (always(b, Rel::Gt) || always(b, Rel::Lt)),
        Expr::Bin(BinOp::Pow, a, k) => match **k {
            Expr::Num(k) if k >= 0.0 && k.fract() == 0.0 => go(a),
            _ => matches!(**a, Expr::Num(a) if a > 0.0) && go(k) || matches!(**a, Expr::Const(crate::parser::Constant::E | crate::parser::Constant::Pi)) && go(k),
        },
        Expr::Call(Func::Exp | Func::Sin | Func::Cos | Func::Atan | Func::Sinh | Func::Cosh | Func::Tanh | Func::Erf | Func::Erfc, a) => a.iter().all(go),
        Expr::Call(Func::Tan, a) => a.iter().all(go) && always(&Expr::Call(Func::Cos, a.clone()), Rel::Gt),
        Expr::Call(Func::Ln | Func::Sqrt, a) => a.iter().all(go) && always(&a[0], Rel::Gt),
        // −1 < u < 1
        Expr::Call(Func::Asin | Func::Acos, a) => {
            let from = |up: bool| Expr::Bin(if up { BinOp::Add } else { BinOp::Sub }, Box::new(Expr::Num(1.0)), Box::new(a[0].clone()));
            a.iter().all(go) && always(&from(true), Rel::Gt) && always(&from(false), Rel::Gt)
        }
        // 端の動く積分: 中身と端がどこでも滑らか。無限の端は動かず、そこまでの積分が収束する
        Expr::Binder { op, var, args, body } if op == "int" && args.len() == 2 && var != v => {
            let fixed = |a: &Expr| a.infinity_sign().is_some();
            let settled = |lo: &Expr, hi: &Expr| {
                let part = Expr::Binder { op: op.clone(), var: var.clone(), args: vec![lo.clone(), hi.clone()], body: body.clone() };
                !body.uses_var(v) && matches!(crate::expand::expand(&part, params), Ok(Expr::Num(n)) if n.is_finite())
            };
            // 端の文字の範囲の中だけで滑らかな $\int_1^x\frac{dt}t$（$x>0$）。決まった端は、範囲の中か、そこから先の積分が収束する端（$\int_0^x\frac{\sin t}t\,dt$）
            let within = |lo: &Expr, hi: &Expr, settled: &dyn Fn(&Expr, &Expr) -> bool| {
                let c = match (lo, hi) {
                    (c, Expr::Var(w)) | (Expr::Var(w), c) if w == v && !c.uses_var(v) && !fixed(c) => c,
                    _ => return false,
                };
                let Some(SetE::Interval { lo: p, hi: q, lo_open, hi_open }) = range else { return false };
                let side = |a: &Expr, b: &Expr| crate::belongs::order(a, b, params);
                let (Some(low), Some(high)) = (side(p, c), side(c, q)) else { return false };
                let inside = (low < 0 || low == 0 && !lo_open) && (high < 0 || high == 0 && !hi_open);
                // 開いた端から始まる積分は、範囲の中の 1 点まで収束すればよい
                let middle = || {
                    let sum = |a: &Expr, d: f64| Expr::Bin(BinOp::Add, Box::new(a.clone()), Box::new(Expr::Num(d)));
                    match (fixed(p), fixed(q)) {
                        (false, false) => Some(Expr::Bin(BinOp::Div, Box::new(Expr::Bin(BinOp::Add, Box::new(p.clone()), Box::new(q.clone()))), Box::new(Expr::Num(2.0)))),
                        (false, true) => Some(sum(p, 1.0)),
                        (true, false) => Some(sum(q, -1.0)),
                        _ => None,
                    }
                };
                let edge = low == 0 && high < 0 || high == 0 && low < 0;
                (inside || edge && middle().is_some_and(|m| settled(c, &m))) && smooth(body, var, range, params)
            };
            // 上端で微分できるには、中身は連続なら足りる（$\int_0^x|t-1|dt$）
            (continuous(body, var, params) || within(&args[0], &args[1], &settled))
                && go(body)
                && (fixed(&args[0]) || go(&args[0])) && (fixed(&args[1]) || go(&args[1]))
                && (!fixed(&args[0]) || settled(&args[0], &Expr::Num(0.0))) && (!fixed(&args[1]) || settled(&Expr::Num(0.0), &args[1]))
        }
        // 値がいつもちょうど 1 つの根で、縦の傾き F_y が 0 にならない（陰関数の定理）
        Expr::Binder { op, var, body, .. } if op == implicit::OP && var == implicit::SURE => {
            let Ok(slope) = crate::diff::diff(body, var) else { return false };
            let positive = |r: Rel| told(&quant(var, None, chain(slope.clone(), r, Expr::Num(0.0))), params) == Some(true);
            !slope.uses_var(v) && (positive(Rel::Gt) || positive(Rel::Lt)) && smooth_body(body, v, var)
        }
        _ => false,
    }
}

/// $e^u$ を指数関数の形に（微分に $\ln e$ の因子を残さない）
pub(super) fn exponentials(e: &Expr) -> Expr {
    e.rewrite(&|x| match x {
        Expr::Bin(BinOp::Pow, a, k) if matches!(&**a, Expr::Const(crate::parser::Constant::E)) || matches!(&**a, Expr::Call(Func::Exp, v) if v.as_slice() == [Expr::Num(1.0)]) => {
            Some(Expr::Call(Func::Exp, vec![exponentials(k)]))
        }
        _ => None,
    })
}

/// 根の節の中身が、どこでも微分できる式（多項式・指数・三角関数）か
fn smooth_body(e: &Expr, v: &str, y: &str) -> bool {
    let go = |e: &Expr| smooth_body(e, v, y);
    match e {
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => true,
        Expr::Neg(a) => go(a),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => go(a) && go(b),
        Expr::Bin(BinOp::Pow, a, k) => match **k {
            Expr::Num(k) if k >= 0.0 && k.fract() == 0.0 => go(a),
            _ => false,
        },
        Expr::Call(Func::Exp | Func::Sin | Func::Cos | Func::Atan, a) => a.iter().all(go),
        e => !e.uses_var(v) && !e.uses_var(y),
    }
}

/// 単調の文 $\forall a,b\in X\ (a<b\Rightarrow g(a)\ rel\ g(b))$ の、範囲・小さいほうの文字・開いた式 $g$・関係
pub(super) fn shape<'a>(f: &'a Formula, params: &Params) -> Option<(Option<&'a SetE>, String, Expr, Rel)> {
    let Formula::Quant { exists: false, var: a, range: ra, body } = f else { return None };
    let Formula::Quant { exists: false, var: b, range: rb, body } = &**body else { return None };
    if ra != rb {
        return None;
    }
    let Formula::Implies(given, then) = &**body else { return None };
    let (Formula::Chain(p), Formula::Chain(q)) = (&**given, &**then) else { return None };
    let ([p0, p1], [prel], [q0, q1], [qrel]) = (&p.exprs[..], &p.rels[..], &q.exprs[..], &q.rels[..]) else { return None };
    // 小さいほうの文字
    let is = |e: &Expr, v: &str| matches!(e, Expr::Var(w) if w == v);
    let (small, large) = match prel {
        Rel::Lt if is(p0, a) && is(p1, b) => (a, b),
        Rel::Lt if is(p0, b) && is(p1, a) => (b, a),
        Rel::Gt if is(p0, a) && is(p1, b) => (b, a),
        Rel::Gt if is(p0, b) && is(p1, a) => (a, b),
        _ => return None,
    };
    // small の式 rel large の式 にそろえる
    let flip = |r: Rel| match r {
        Rel::Lt => Rel::Gt,
        Rel::Gt => Rel::Lt,
        Rel::Le => Rel::Ge,
        Rel::Ge => Rel::Le,
        Rel::Eq => Rel::Eq,
    };
    let (l, rel, m) = if q0.uses_var(small) && !q0.uses_var(large) { (q0, *qrel, q1) } else { (q1, flip(*qrel), q0) };
    if rel == Rel::Eq || l.uses_var(large) || m.uses_var(small) {
        return None;
    }
    let open = |e: &Expr| crate::expand::expand(e, params).ok().map(|e| exponentials(&e));
    let (l, m) = (open(l)?, open(m)?);
    if l.substitute(&|v: &str| (v == small).then(|| Expr::Var(large.clone()))) != m {
        return None;
    }
    Some((ra.as_deref(), small.clone(), l, rel))
}

/// 単調の文なら、導関数の符号から分かった真偽
pub(super) fn decide(f: &Formula, params: &Params) -> Option<bool> {
    let (range, small, l, rel) = shape(f, params)?;
    let small = small.as_str();
    // 式だけの写像は、今までの判定に任せる（それで決まらなければ `calculus`）
    if !line(range) || !format!("{l:?}").contains(implicit::OP) {
        return None;
    }
    let flip = |r: Rel| match r {
        Rel::Lt => Rel::Gt,
        Rel::Gt => Rel::Lt,
        Rel::Le => Rel::Ge,
        Rel::Ge => Rel::Le,
        Rel::Eq => Rel::Eq,
    };
    if !smooth(&l, small, range, params) {
        return None;
    }
    let slope = crate::diff::diff(&l, small).ok()?;
    // 値がそのまま根 F(x, y) = 0 なら、傾き −F_x/F_y の符号は、F_x と F_y の符号から
    let direct = |r: Rel| -> bool {
        let Expr::Binder { var, body, .. } = &l else { return false };
        let (Ok(fx), Ok(fy)) = (crate::diff::diff(body, small), crate::diff::diff(body, var)) else { return false };
        let every = |e: &Expr, r: Rel| told(&quant(small, range, quant(var, None, chain(e.clone(), r, Expr::Num(0.0)))), params) == Some(true);
        if every(&fy, Rel::Gt) { every(&fx, flip(r)) } else { every(&fy, Rel::Lt) && every(&fx, r) }
    };
    let signed = |r: Rel| direct(r) || told(&quant(small, range, chain(slope.clone(), r, Expr::Num(0.0))), params) == Some(true);
    match rel {
        Rel::Lt if signed(Rel::Gt) => Some(true),
        Rel::Gt if signed(Rel::Lt) => Some(true),
        Rel::Le if signed(Rel::Ge) => Some(true),
        Rel::Ge if signed(Rel::Le) => Some(true),
        // 広い意味で逆向きなら、狭い意味では成り立たない（区間に 2 点はある）
        Rel::Lt if signed(Rel::Le) => Some(false),
        Rel::Gt if signed(Rel::Ge) => Some(false),
        Rel::Le if signed(Rel::Lt) => Some(false),
        Rel::Ge if signed(Rel::Gt) => Some(false),
        _ => None,
    }
}
