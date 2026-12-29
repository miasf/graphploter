//! 続いた値の乱数 1 つの量 $Y=g(X)$ の密度と分布関数を、値へ来る元の全部から（$X^2-2X$・$\sin X$・$X^3-3X$ など、外から順にはほどけない式）。
//!
//! - 密度 $f_Y(y)=\sum_{g(x)=y}\frac{f_X(x)}{\lvert g'(x)\rvert}$: $g(x)=y$ を $x$ の式に解ければ、枝ごとの式（2 次式など）。解けなければ、
//!   $g$ を単調な区間に分けて戻す（[`Folded`]）
//! - $P(Y\le y)$: $g(x)\le y$ となる元の側の区間に入る確率
//!
//! 行の図（元の点と、来る点の個数）は `views/fibres/line.rs`

use super::expect::nodes;
use super::*;
use crate::logic::{Lit, Op};
use crate::solve::RootCond;
use crate::views::fibres::folded::Folded;
use crate::views::fibres::line::Law;

/// 表から引く値の種類: 密度・$P(Y\le y)$
pub(super) const DENSITY: usize = 24;
pub(super) const BELOW: usize = 25;
/// 乱数の文字（利用者は書けない名前）
const X: &str = "#fold";

/// 分けた $g$ と、元の側の分布
pub(in crate::views) struct Fold {
    map: Folded,
    law: Law,
}

impl Fold {
    pub fn at(&self, kind: usize, y: f64) -> f64 {
        if y.is_nan() {
            return f64::NAN;
        }
        if kind == DENSITY {
            self.law.at(&self.map, y)
        } else if self.map.top() <= y {
            // 裾を切った分の丸めを残さない
            1.0
        } else {
            self.map.below(y).iter().map(|p| self.law.share(p.0, p.1)).sum::<f64>().clamp(0.0, 1.0)
        }
    }
}

/// 式 `e` が、名前のある続いた値の乱数 1 つの式なら、その節・$g$・分布
fn single(e: &Expr) -> Option<(Expr, Expr, Law)> {
    let list = nodes(e)?;
    let [node] = list.as_slice() else { return None };
    let (d, _) = law_of_node(node).filter(|(d, _)| !d.discrete())?;
    let g = e.rewrite(&|x: &Expr| (x == node).then(|| Expr::Var(X.into())));
    if random(&g) {
        return None;
    }
    let law = match d {
        Dist::Uniform { a, b } => Law::Even(a, b),
        _ => {
            let below = cdf(node, Expr::Var(X.into()), false)?;
            Law::Named(d, Program::compile_with(&below, &[X], &Params::new()).ok()?)
        }
    };
    Some((node.clone(), g, law))
}

/// 表の番号
fn table_for(e: &Expr, params: &Params) -> Option<Result<u64, String>> {
    let (_, g, law) = single(e)?;
    let (a, b) = law.span()?;
    let key = timing::digest(&[&"folding", &print_of(&[e], params)]);
    Some(table_of(&key, || Ok(Table::Fold(Fold { map: Folded::of(&g, X, params, a, b)?, law }))))
}

fn looked_up(kind: usize, id: u64, v: &Expr) -> Expr {
    rand_node(vec![num(kind as f64), num(id as f64), v.clone(), num(0.0), num(0.0), num(0.0), num(0.0)])
}

/// 量 `e` の、値 `v` での密度。乱数が 1 つでない・分布の裾が重いなら None
pub(super) fn density(e: &Expr, v: &Expr, params: &Params) -> Option<Result<Expr, String>> {
    let (node, g, _) = single(e)?;
    if let Some(f) = solved(&node, &g, v, params) {
        return Some(Ok(f));
    }
    Some(table_for(e, params)?.map(|id| looked_up(DENSITY, id, v)))
}

/// $g(x)=v$ を解いた枝の、密度の和
fn solved(node: &Expr, g: &Expr, v: &Expr, params: &Params) -> Option<Expr> {
    // 値の式に乱数の文字は出ない
    let value = "#value";
    let roots = crate::logic::solve_for(&Lit { l: g.clone(), op: Op::Eq, r: Expr::Var(value.into()) }, X, params)?;
    let slope = crate::diff::diff(g, X).ok()?;
    let mut out: Option<Expr> = None;
    for r in roots {
        let x = r.value?;
        let mut term = div(super::density::of_node(node, &x, params)?, call(Func::Abs, vec![slope.substitute(&|n: &str| (n == X).then(|| x.clone()))]));
        for (e, c) in r.conds {
            // 折り返しの値（√ の中が 0）では、傾きが 0
            term = match c {
                RootCond::Ge0 | RootCond::Gt0 => when(sub(e, num(f64::MIN_POSITIVE)), term, num(0.0)),
                RootCond::Ne0 | RootCond::Eq0 => return None,
            };
        }
        out = Some(match out {
            Some(o) => add(o, term),
            None => term,
        });
    }
    out.map(|e| e.substitute(&|n: &str| (n == value).then(|| v.clone())))
}

/// 量 `q` の密度が、値 `c` に近づくと限りなく大きくなるか（折り返しの値。$X^2$ の 0・$\sin X$ の ±1）。
/// 距離を 1/100 にするたびに 3 倍より大きくなる（$1/\sqrt d$ なら 10 倍）ことを、3 つの距離で見る
pub(super) fn endless(x: &mut Expander, q: &Expr, c: f64) -> bool {
    [1.0, -1.0].iter().any(|side| {
        let mut before: Option<f64> = None;
        [1e-5, 1e-7, 1e-9].iter().all(|d| {
            let v = num(c + side * d * (1.0 + c.abs()));
            let f = super::density::joint(x, std::slice::from_ref(q), &[v]).ok().and_then(|e| constant(&e, x.params));
            let Some(f) = f.filter(|f| *f > 0.0) else { return false };
            before.replace(f).is_none_or(|b| f > 3.0 * b)
        })
    })
}

/// 座標の入った条件 1 つ $d(y)-g(X)\ge0$ の確率 $P(g(X)\le d(y))$・$P(g(X)\ge d(y))$。形が違えば None
pub(super) fn chance(event: &Expr, params: &Params) -> Option<Expr> {
    let margins = events_of(event)?;
    let [(margin, _)] = margins.as_slice() else { return None };
    // 足し算の項を、乱数だけの項と、乱数の無い項に分ける
    let mut terms = Vec::new();
    spread(margin, false, &mut terms);
    let (own, rest): (Vec<_>, Vec<_>) = terms.into_iter().partition(|t| random(&t.0));
    if own.iter().any(|t| !free_vars(&t.0, params).is_empty()) {
        return None;
    }
    let total = |v: &[(Expr, bool)], flip: bool| {
        v.iter().fold(None::<Expr>, |s, (e, minus)| {
            let e = if *minus != flip { Expr::Neg(Box::new(e.clone())) } else { e.clone() };
            Some(s.map_or(e.clone(), |s| add(s, e)))
        })
    };
    // S + d ≥ 0 は −S ≤ d
    let (back, d) = (total(&own, true)?, total(&rest, false).unwrap_or(num(0.0)));
    let id = table_for(&back, params)?.ok()?;
    Some(looked_up(BELOW, id, &d))
}

fn spread(e: &Expr, minus: bool, out: &mut Vec<(Expr, bool)>) {
    match e {
        Expr::Neg(a) => spread(a, !minus, out),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            spread(a, minus, out);
            spread(b, minus != (*op == BinOp::Sub), out);
        }
        e => out.push((e.clone(), minus)),
    }
}

/// 行が、乱数 1 つの量 $Y$・$X^2$ か、その密度・分布関数 $f_Y(x)$・$F_Y(x)$ なら、$g$ とその文字と分布（図に使う）
pub(in crate::views) fn folded_row(row: &Row) -> Option<(Expr, &'static str, Law)> {
    let defs = current_defs();
    let text = row.source;
    if text.contains(['∼', '∣', '⦃', '∈', '⇔', '⇒']) || !mentions(text, &defs.views) {
        return None;
    }
    // f_(Y)(x) の添字
    let c: Vec<char> = text.chars().collect();
    let sub = (matches!(c.first(), Some('f' | 'F')) && c.get(1) == Some(&'_') && c.get(2) == Some(&'(')).then(|| super::super::matching(&c, 2)).flatten();
    let e = match sub {
        Some(end) if !text.contains('=') => crate::parser::parse_with(&c[3..end].iter().collect::<String>(), &crate::expand::names()).ok()?,
        Some(_) => return None,
        None => quantity(text, &defs.views, row)?,
    };
    let all = all(|| crate::expand::expand(&e, row.params)).ok()?;
    if matches!(all, Expr::Tuple(_)) || !free_vars(&all, row.params).is_empty() {
        return None;
    }
    let (_, g, law) = single(&all)?;
    (g != Expr::Var(X.into())).then_some((g, X, law))
}
