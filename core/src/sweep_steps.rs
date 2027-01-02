//! 範囲で重ねる等式 $F(\mathbf p,a)=0$ のうち、段の中身が座標にもよる式（$y=\lfloor\frac a{1+x^2}\rfloor$・$y=ax+\lfloor ax\rfloor$）。
//!
//! 動かす文字だけの段（$\lfloor a\rfloor$）は [`crate::sweep_poles::pieces`] が a の区間に分ける。中身 $h(\mathbf p,a)$ が座標にもよると、
//! 段の変わる $a$ が点ごとに違うので、a では分けられない。代わりに段の値 k で分ける: $\lfloor h\rfloor=k$ は $k\le h<k+1$ なので、
//! $F=0$ の重ねた集合は、k ごとの「$F_k(\mathbf p,a)=0$ かつ $k\le h(\mathbf p,a)<k+1$ となる a がある点」の和。
//!
//! - $F_k$ に a が残らなければ、$F_k=0$ の線（面）のうち $\min_ah<k+1$・$k\le\max_ah$ の所（h は a について連続なので、途中の値を全部取る）
//! - a が残るときは、h が a の 1 次式なら、k の段になる a の区間 $[A,B]$ が座標の式で書ける。$a=A+(B-A)s$（$0\le s\le1$）として s を動かす

use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::interval::Interval;
use crate::parser::{BinOp, Expr, Rel};
use crate::shadow::Relation;
use crate::sweep::{degree, sharp_maximum, sharp_minimum};

pub(crate) enum Steps {
    /// 段ごとの等式と条件（線・面）
    Lines(Vec<Vec<Relation>>),
    /// 0 以下の所が集合（塗り）。正確か
    Fill(Expr, bool),
}

/// 段の値をこれより多く調べる表示範囲では、分けない
const MOST: f64 = 400.0;
/// a を段の中の位置に置き換えた文字（利用者が打てない名前）
const PLACE: &str = "#place";

/// 段の中身が座標にもよる式なら、段の値で分けた形。`view` は調べる座標の範囲（軸の順）
pub(crate) fn moving(f: &Expr, range: &(String, f64, f64), n: usize, axes: &[&str], params: &Params, view: [f64; 6]) -> Option<Steps> {
    let (name, lo, hi) = range;
    if !(lo < hi && lo.is_finite() && hi.is_finite()) {
        return None;
    }
    // 動かす文字を使う段が 1 種類で、その中身が座標も使う
    let mut found: Vec<(Func, Expr)> = Vec::new();
    crate::sweep_poles::stairs(f, &mut |g, e| {
        if e.uses_var(name) && !found.iter().any(|(h, b)| *h == g && b == e) {
            found.push((g, e.clone()));
        }
    });
    let [(func @ (Func::Floor | Func::Ceil), inner)] = found.as_slice() else { return None };
    if !axes.iter().any(|v| inner.uses_var(v)) {
        return None;
    }
    // ⌈h⌉ = −⌊−h⌋
    let up = *func == Func::Ceil;
    let h = if up { crate::diff::neg(inner.clone()) } else { inner.clone() };
    let fixed = |k: f64| {
        let value = Expr::Num(if up { -k } else { k });
        f.rewrite(&|e| matches!(e, Expr::Call(g, args) if g == func && args.first() == Some(inner)).then(|| value.clone()))
    };
    let mut boxes: Vec<Interval> = (0..axes.len()).map(|a| Interval::new(view[2 * a], view[2 * a + 1])).collect();
    boxes.push(Interval::new(*lo, *hi));
    let vars: Vec<&str> = axes.iter().copied().chain([name.as_str()]).collect();
    let reach = |e: &Expr| -> Option<(f64, f64)> { Program::compile_with(e, &vars, params).ok().map(|p| p.eval_interval(&boxes).iv).map(|r| (r.lo, r.hi)) };
    // 表示範囲の中で値 0 を取れる段だけ
    let (first, last) = reach(&h)?;
    let (mut first, mut last) = (first.floor(), last.floor());
    if !(first.is_finite() && last.is_finite() && last - first <= MOST) {
        // y = ⌊…⌋ の形なら、段は表示範囲の高さで決まる
        let (a, b) = alone(f, func, inner, &reach)?;
        let (a, b) = if up { (-b, -a) } else { (a, b) };
        (first, last) = (first.max(a.floor()), last.min(b.ceil()));
        if !(first.is_finite() && last.is_finite() && last - first <= MOST) {
            return None;
        }
    }
    let ks: Vec<f64> = (0..=(last - first).max(-1.0) as i64).map(|i| first + i as f64).filter(|k| reach(&fixed(*k)).is_none_or(|(a, b)| !(a > 0.0 || b < 0.0))).collect();
    if !fixed(0.0).uses_var(name) {
        let ends = (*lo, *hi);
        let (least, most) = (sharp_minimum(&h, name, ends, n, params).expr, sharp_maximum(&h, name, ends, n, params).expr);
        return Some(Steps::Lines(
            ks.into_iter().map(|k| vec![(fixed(k), Rel::Eq, Expr::Num(0.0)), (Expr::Num(k), Rel::Le, most.clone()), (least.clone(), Rel::Lt, Expr::Num(k + 1.0))]).collect(),
        ));
    }
    if degree(&h, name) != Some(1) {
        return None;
    }
    let bin = |op, a: &Expr, b: &Expr| Expr::Bin(op, Box::new(a.clone()), Box::new(b.clone()));
    let call = |g, a: Expr, b: Expr| Expr::Call(g, vec![a, b]);
    let at = |v: f64| h.substitute(&|s: &str| (s == name).then_some(Expr::Num(v)));
    let base = at(0.0);
    let slope = bin(BinOp::Sub, &at(1.0), &base);
    let (mut whole, mut exact): (Option<Expr>, bool) = (None, true);
    for k in ks {
        // 段が k になる a の両端
        let edge = |v: f64| bin(BinOp::Div, &bin(BinOp::Sub, &Expr::Num(v), &base), &slope);
        let (p, q) = (edge(k), edge(k + 1.0));
        let a = call(Func::Max, Expr::Num(*lo), call(Func::Min, p.clone(), q.clone()));
        let b = call(Func::Min, Expr::Num(*hi), call(Func::Max, p, q));
        let width = bin(BinOp::Sub, &b, &a);
        let place = bin(BinOp::Add, &a, &bin(BinOp::Mul, &width, &Expr::Var(PLACE.into())));
        let g = fixed(k).substitute(&|s: &str| (s == name).then(|| place.clone()));
        let (low, high) = (sharp_minimum(&g, PLACE, (0.0, 1.0), n, params), sharp_minimum(&crate::diff::neg(g.clone()), PLACE, (0.0, 1.0), n, params));
        exact &= low.exact && high.exact;
        let part = call(Func::Max, call(Func::Max, low.expr, high.expr), bin(BinOp::Sub, &a, &b));
        whole = Some(match whole {
            None => part,
            Some(w) => call(Func::Min, w, part),
        });
    }
    Some(Steps::Fill(whole.unwrap_or(Expr::Num(1.0)), exact))
}

/// $y-\lfloor h\rfloor$・$\lfloor h\rfloor-y$ の形なら、y の側の値の範囲
fn alone(f: &Expr, func: &Func, inner: &Expr, reach: &dyn Fn(&Expr) -> Option<(f64, f64)>) -> Option<(f64, f64)> {
    let Expr::Bin(BinOp::Sub, l, r) = f else { return None };
    let step = |e: &Expr| matches!(e, Expr::Call(g, args) if g == func && args.first() == Some(inner));
    let other = if step(l) { r } else if step(r) { l } else { return None };
    reach(other)
}
