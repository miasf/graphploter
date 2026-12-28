//! 番号を条件で決めた最大・最小・上限・下限 $\max_{1\le i<j\le n}\lvert a_i-a_j\rvert$・$\min_{1\le a,b\le4,\ a\mid b}\frac ab$。
//!
//! 前は、番号を 2 つ以上動かすか、条件を足すと、番号を実数として動かして、黙って違う値になった（$\min_{j\le k}(-1)^{j+k}$ が 1 など）。
//! Σ の番号と同じく整数として並べる。整数と読むのは次のとき:
//!
//! - 動く名前の全部が $i$〜$n$・$N$ で、条件の中で大小を比べている（1 つの名前を数で挟んだ $\max_{1\le k\le n}$ は、画面の変換がもう整数にする）
//! - 条件に、割り切る・合同・最大公約数・最小公倍数・素数の条件がある（どの名前でも）
//!
//! ほかの名前（$\max_{x+y=1}xy$・$\max_{a+b=1}ab$）は、今までどおり実数

use crate::expand::IndexSet;
use crate::functions::Func;
use crate::parser::{Expr, Formula, Rel, SetE};

/// 動く名前 `vars` を整数にする条件を足した条件。整数と読まなければ None
pub(crate) fn whole(vars: &[String], cond: &Formula) -> Option<Formula> {
    let mut parts = Vec::new();
    crate::relation::conjuncts(cond, &mut parts);
    // 動く範囲を集合で書いたもの（v ∈ S）は、書いたとおり
    if parts.iter().any(|p| matches!(p, Formula::In(..) | Formula::Set(_))) {
        return None;
    }
    let letter = |v: &String| {
        let head = v.trim_end_matches(|c: char| c.is_ascii_digit());
        head.len() == 1 && head.starts_with(|c: char| ('i'..='n').contains(&c) || c == 'N')
    };
    let compared = |v: &String| {
        parts.iter().any(|p| matches!(p, Formula::Chain(c) if c.rels.iter().any(|r| *r != Rel::Eq) && c.exprs.iter().any(|e| matches!(e, Expr::Var(n) if n == v) || *v == "i" && matches!(e, Expr::Const(crate::parser::Constant::I)))))
    };
    let named = vars.iter().all(|v| letter(v) && compared(v));
    (named || parts.iter().any(arithmetic)).then(|| {
        let own = vars.iter().map(|v| Formula::In(Expr::Var(v.clone()), SetE::Numbers('ℤ')));
        Formula::And(own.chain(parts.iter().cloned()).collect())
    })
}

/// 整数の言葉だけで書く条件か（余りの等式は、法が 2 以上の整数で、余りも整数のとき。$x\bmod1=\frac12$ は実数の条件）
fn arithmetic(f: &Formula) -> bool {
    let whole = |e: &Expr| matches!(e, Expr::Num(v) if v.fract() == 0.0);
    let modulo = |e: &Expr| matches!(e, Expr::Call(Func::Mod, a) if a.last().is_none_or(|m| !matches!(m, Expr::Num(v) if v.fract() != 0.0 || *v == 1.0)));
    let pair = |a: &Expr, b: &Expr| modulo(a) && whole(b) || modulo(b) && whole(a);
    let own = std::cell::Cell::new(false);
    f.rewrite_exprs(&|e| {
        own.set(own.get() || matches!(e, Expr::Call(Func::Gcd | Func::Lcm | Func::IsPrime, _)));
        None
    });
    own.get() || match f {
        Formula::Chain(c) => c.rels.iter().enumerate().any(|(k, r)| *r == Rel::Eq && pair(&c.exprs[k], &c.exprs[k + 1])),
        Formula::Ne(a, b) => pair(a, b),
        Formula::Not(a) => arithmetic(a),
        Formula::And(v) | Formula::Or(v) => v.iter().any(arithmetic),
        _ => false,
    }
}

/// 整数の番号の組を並べて、それぞれを入れた項（[`whole`] が足した条件のあるものだけ）。並べられなければ None
pub(super) fn terms(point: &Expr, cond: &Formula, params: &crate::eval::Params, most: usize) -> Option<Vec<Expr>> {
    let Formula::And(parts) = cond else { return None };
    let names: Vec<String> = parts
        .iter()
        .map_while(|p| match p {
            Formula::In(Expr::Var(v), SetE::Numbers('ℤ')) if v.ends_with('′') => Some(v.clone()),
            _ => None,
        })
        .collect();
    if names.is_empty() {
        return None;
    }
    let vars = Expr::Tuple(names.iter().map(|v| Expr::Var(v.clone())).collect());
    let vars = if let [v] = names.as_slice() { Expr::Var(v.clone()) } else { vars };
    let (order, IndexSet::Values(values)) = crate::expand::index_set_for(true, &vars, cond, None, params).ok()? else { return None };
    if values.is_empty() || values.len() > most {
        return None;
    }
    Some(values.iter().map(|p| point.substitute(&|n: &str| order.iter().position(|v| v == n).map(|k| Expr::Num(p[k])))).collect())
}

/// [`whole`] が整数の番号にした集合の最大・最小か
pub(crate) fn listing(args: &[Expr]) -> bool {
    let [Expr::Cond(f)] = args else { return false };
    matches!(&**f, Formula::Set(SetE::Builder { cond, .. }) if matches!(&**cond, Formula::And(parts) if matches!(parts.first(), Some(Formula::In(Expr::Var(v), SetE::Numbers('ℤ'))) if v.ends_with('′'))))
}
