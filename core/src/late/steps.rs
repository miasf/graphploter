//! 漸化式 $x_{n+1}=g(x_n)$ の数列の単調さ $\forall n\in\mathbb N\ x_{n+1}\le x_n$（$x_{n+1}=\frac12\left(x_n+\frac2{x_n}\right)$ など）。
//!
//! 初項 $x_1$ と $g$ の不動点 $L\le x_1$ の間 $I=[L,x_1]$ で、$L\le g(u)\le u$ を示せれば真（$g(I)\subseteq I$ になるので、どの項も $I$ の中。増える向きも同じ）。
//! 示せなくても偽とは言わない。偽は、初めの数項に反例があるとき（分数のまま計算する）

use super::{chain, unwrapped, Ask, Found};
use crate::exact::num::Rat;
use crate::functions::Func;
use crate::parser::{Expr, Formula, Rel, SetE};

/// 反例を探す項の数（分数の桁は 1 項ごとに 2 倍になりうる）
const TERMS: i64 = 6;

/// 番号 `n` の項 `name_{n+s}` の s
fn place(e: &Expr, n: &str) -> Option<(String, i64)> {
    let Expr::Index { name, index } = e else { return None };
    match crate::judge::index_form(index, n)? {
        (1, s) => Some((name.clone(), s)),
        _ => None,
    }
}

/// 不動点の候補（有理数か、有理数の平方根）
fn fixed(g: &Expr, u: &str, ask: &Ask) -> Vec<Expr> {
    let gap = crate::diff::sub(g.clone(), Expr::Var(u.into()));
    let Ok(p) = crate::eval::Program::compile_with(&gap, &[u], ask.params) else { return Vec::new() };
    let at = |v: f64| {
        let mut out = [num_complex::Complex64::default()];
        let x = [v];
        p.eval_batch(&[&x], &mut out);
        (out[0].im == 0.0 && out[0].re.is_finite()).then_some(out[0].re)
    };
    let nice = |v: f64| (1..=24).find_map(|d| { let n = (v * f64::from(d)).round(); ((v * f64::from(d) - n).abs() < 1e-9).then(|| crate::diff::div(Expr::Num(n), Expr::Num(f64::from(d)))) });
    let mut out = Vec::new();
    let grid: Vec<f64> = (-400..=400).map(|k| f64::from(k) * 0.05 + 0.0123).collect();
    for w in grid.windows(2) {
        let (Some(a), Some(b)) = (at(w[0]), at(w[1])) else { continue };
        if a * b > 0.0 {
            continue;
        }
        let (mut lo, mut hi) = (w[0], w[1]);
        for _ in 0..80 {
            let m = (lo + hi) / 2.0;
            match at(m) {
                Some(v) if (v > 0.0) == (a > 0.0) => lo = m,
                Some(_) => hi = m,
                None => break,
            }
        }
        // 極をまたいだ符号の変わり目は、不動点でない
        if at(lo).is_none_or(|v| v.abs() > 1e-6) {
            continue;
        }
        let root = nice(lo).or_else(|| nice(lo * lo).map(|q| { let r = Expr::Call(Func::Sqrt, vec![q]); if lo < 0.0 { crate::diff::neg(r) } else { r } }));
        out.extend(root);
    }
    out.truncate(4);
    out
}

/// 右辺で前の項を分母に持つ漸化式（ほかの段では、分数の桁が増えて長くかかる）だけを、先に
pub(super) fn with_division(ask: &Ask) -> Option<Found> {
    let (_, body) = unwrapped(ask.formula?);
    let Formula::Chain(c) = body else { return None };
    let Expr::Index { name, .. } = c.exprs.first()? else { return None };
    let defs = crate::expand::current_defs();
    let (_, _, body) = defs.seq(name)?.single_step()?;
    let divided = super::any(body, &|e| matches!(e, Expr::Bin(crate::parser::BinOp::Div, _, b) if super::any(b, &|e| matches!(e, Expr::Index { name: n, .. } if n == name))));
    if !divided {
        return None;
    }
    drop(defs);
    monotone(ask)
}

pub(super) fn monotone(ask: &Ask) -> Option<Found> {
    let (names, body) = unwrapped(ask.formula?);
    let [(n, range)] = names.as_slice() else { return None };
    if !matches!(range, Some(SetE::Numbers('ℕ'))) {
        return None;
    }
    let Formula::Chain(c) = body else { return None };
    let ([l, r], [rel]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
    let ((name, p), (other, q)) = (place(l, n)?, place(r, n)?);
    if name != other || (p - q).abs() != 1 || p.min(q) != 0 || *rel == Rel::Eq {
        return None;
    }
    // 次の項が小さい向きか
    let down = matches!(rel, Rel::Lt | Rel::Le) == (p > q);
    let strict = matches!(rel, Rel::Lt | Rel::Gt);
    let u = "ϱ";
    let g = {
        let defs = crate::expand::current_defs();
        let (v, s, body) = defs.seq(&name)?.single_step()?;
        if s != 1 {
            return None;
        }
        let g = body.rewrite(&|e| match place(e, v) {
            Some((m, 0)) if m == name => Some(Expr::Var(u.into())),
            _ => None,
        });
        // 前の項だけで決まる式
        if g.uses_var(v) || super::any(&g, &|e| matches!(e, Expr::Index { .. } | Expr::Apply { .. } | Expr::Binder { .. } | Expr::Prime { .. })) || !g.uses_var(u) {
            return None;
        }
        g
    };
    let terms: Vec<Rat> = (1..=TERMS).map_while(|k| crate::judge::term(&name, k, ask.params)).collect();
    let first = terms.first()?.clone();
    for (k, w) in terms.windows(2).enumerate() {
        let ok = match (down, strict) {
            (true, false) => w[1] <= w[0],
            (true, true) => w[1] < w[0],
            (false, false) => w[1] >= w[0],
            (false, true) => w[1] > w[0],
        };
        if !ok {
            let text = super::series::fraction;
            let own = crate::expand::screen_name(&name);
            return Found::no(format!("反例: {n} = {}（{own}_{} = {}、{own}_{} = {}）", k + 1, k + 1, text(&w[0]), k + 2, text(&w[1])));
        }
    }
    let var = || Expr::Var(u.into());
    let order = |down: bool, strict: bool| match (down, strict) {
        (true, true) => Rel::Lt,
        (true, false) => Rel::Le,
        (false, true) => Rel::Gt,
        (false, false) => Rel::Ge,
    };
    let shown = |range: &SetE, body: Formula| crate::judge::tried(&Formula::Quant { exists: false, var: u.into(), range: Some(Box::new(range.clone())), body: Box::new(body) }, ask.params) == Some(true);
    for at in fixed(&g, u, ask) {
        for above in [true, false] {
            // 単調に不動点へ向かうので、初項と不動点の間だけを調べればよい。狭義なら、不動点そのものを除く
            if above != down {
                continue;
            }
            let start = crate::judge::literal::written(&first);
            let range = if above { SetE::Interval { lo: at.clone(), hi: start, lo_open: strict, hi_open: false } } else { SetE::Interval { lo: start, hi: at.clone(), lo_open: false, hi_open: strict } };
            let side = order(!above, strict);
            let start = chain(crate::judge::literal::written(&first), side, at.clone());
            if crate::belongs::holds(&start, ask.params) != Some(true) {
                continue;
            }
            if shown(&range, chain(g.clone(), order(down, strict), var())) && shown(&range, chain(g.clone(), side, at.clone())) {
                let limit = super::value_at(&at, &[], ask.params).map_or(String::new(), |v| format!("（≈ {}）", crate::critical::num_text(v)));
                return Found::yes(format!("漸化式の右辺 g は、初項と不動点{limit}の間の値を不動点の{}側に移し、そこでは g(u) {} u なので、どの番号でも成り立ちます", if above { "上" } else { "下" }, if down { "≤" } else { "≥" }));
            }
        }
    }
    None
}
