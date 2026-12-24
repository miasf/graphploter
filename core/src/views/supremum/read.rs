//! 行から「どの集合の、上の側か下の側か」を読む。どれも同じ [`Ask`] になるので、絵も同じになる。
//!
//! - $\sup S$・$\sup\{\dots\}$・$b=\sup S$（inf・max・min も）は、今までの順序の行の読み（[`order::line_of`]）のまま
//! - 下に範囲・条件を書いた $\sup_{x\in[0,1]}f(x)$・$\sup_{n\in\mathbb N}a_n$ は、集合 $\{f(x)\mid x\in[0,1]\}$ として
//! - 定義どおりの「上界の中の最小」$\min\{b\mid\forall s\in S,\ s\le b\}$・$\min\operatorname{ub}(S)$ は、$S$ の上限として。
//!   見分けるのは文字の並びでなく、「どの元 $E(s)$ も $b$ 以下」という文の形（名前・向き・$\Rightarrow$ の書き方によらない）
//! - 上限の定義の文 $(\forall s\in S,\ s\le b)\land(\forall\varepsilon>0,\ \exists s\in S,\ s>b-\varepsilon)$ は、$S$ と、書いた $b$ として
//!   （$b$ が上限でなければ、どちらの条件が崩れるかが見える）

use crate::functions::Func;
use crate::parser::{Expr, Formula, OrderOp, Rel, SetE};
use crate::relation::order::{self, Line, Order};
use crate::views::Row;

/// 見せるもの
pub(super) struct Ask {
    pub set: SetE,
    /// 上の側（sup・max）か
    pub up: bool,
    pub order: Order,
    /// 定義の文に書いた b（無ければ、上限そのもの）
    pub claimed: Option<Expr>,
    /// 順序の行（今までの道は点 1 つを描く）なら、種類の文と、決める名前。端の丸を描き分けるため、この機能だけで描く
    pub own: Option<(String, Option<String>)>,
}

pub(super) fn read(row: &Row) -> Result<Option<Ask>, String> {
    let lookup = crate::expand::set_def;
    if let Some((Line::Value(op, set, rel), name)) = order::line_of(row.source) {
        let (_, text) = order::line_extent(&Line::Value(op.clone(), set.clone(), rel.clone()), row.params)?;
        let up = matches!(op.as_str(), "supof" | "maxof");
        let own = Some((text, name));
        return Ok(Some(match of_bounds(&set, &op).filter(|_| rel.is_none()) {
            Some((set, up)) => Ask { set, up, order: order::order_of(None, &lookup)?, claimed: None, own },
            None => Ask { set, up, order: order::order_of(rel.as_deref(), &lookup)?, claimed: None, own },
        }));
    }
    let natural = Order::Natural { flip: false };
    if let Some((set, up)) = under(row) {
        return Ok(Some(Ask { set, up, order: natural, claimed: None, own: None }));
    }
    if !["@forall", "@exists"].iter().all(|q| row.source.contains(q)) {
        return Ok(None);
    }
    let Ok(f) = crate::parser::parse_formula(row.source, &crate::expand::names()) else { return Ok(None) };
    Ok(definition(&f).map(|(set, b, up)| Ask { set, up, order: natural, claimed: Some(b), own: None }))
}

// ---------------------------------------------------------------------------
// 下に範囲・条件を書いた上限
// ---------------------------------------------------------------------------

/// 行の全体か、`b = …` の右辺が、$\sup_{x\in A}f(x)$ の形
fn under(row: &Row) -> Option<(SetE, bool)> {
    if !["sup", "inf", "max", "min"].iter().any(|n| row.source.contains(n)) {
        return None;
    }
    let chains = crate::parser::parse_system_with(row.source, &crate::expand::names()).ok()?;
    let [c] = chains.as_slice() else { return None };
    let e = match (c.exprs.as_slice(), c.rels.as_slice()) {
        ([e], []) => e,
        ([Expr::Var(b), e], [Rel::Eq]) if crate::expand::definable(b) && crate::equation::coord_index(b).is_none() => e,
        _ => return None,
    };
    let is_up = |op: &str| op.ends_with("sup") || op.ends_with("max");
    let of = |e: &Expr| if let Expr::Cond(f) = e { if let Formula::Set(s) = &**f { Some(s.clone()) } else { None } } else { None };
    let (set, up) = match e {
        Expr::Op { op, args } if matches!(op.as_str(), "supof" | "infof" | "maxof" | "minof") => {
            let set = of(args.first()?)?;
            of_bounds(&set, op).unwrap_or((set, matches!(op.as_str(), "supof" | "maxof")))
        }
        // max{1, 3, 2} は、数を並べた最大の式で届く
        Expr::Call(f @ (Func::Max | Func::Min), _) => {
            let mut items = Vec::new();
            listed(e, *f, &mut items);
            (SetE::Finite(items), *f == Func::Max)
        }
        Expr::Op { op, args } if op.starts_with("choice") => {
            let [Expr::Var(v), on, body] = args.as_slice() else { return None };
            (image(body, &[(v.clone(), Some(of(on)?))], None), is_up(op))
        }
        Expr::Binder { op, var, args, body } if matches!(op.as_str(), "sup" | "inf" | "max" | "min") => {
            let (lo, hi, ends) = match args.as_slice() {
                [lo, hi] => (lo, hi, 0),
                [lo, hi, Expr::Num(k)] => (lo, hi, *k as u8),
                _ => return None,
            };
            let on = SetE::Interval { lo: lo.clone(), hi: hi.clone(), lo_open: ends & 1 != 0, hi_open: ends & 2 != 0 };
            (image(body, &[(var.clone(), Some(on))], None), is_up(op))
        }
        _ => return None,
    };
    // 座標で変わる上限は、数直線の上の 1 点ではない
    let mut free = Vec::new();
    Formula::Set(set.clone()).collect_vars(&mut free);
    let moving = free.iter().any(|v| crate::equation::coord_index(v).is_some() && !row.params.contains_key(v) && !crate::expand::is_defined(v));
    (!moving).then_some((set, up))
}

/// 入れ子の最大（最小）の、引数の全部
fn listed(e: &Expr, f: Func, out: &mut Vec<Expr>) {
    match e {
        Expr::Call(g, args) if *g == f => args.iter().for_each(|a| listed(a, f, out)),
        e => out.push(e.clone()),
    }
}

/// 値の集合 $\{E\mid v\in A,\ \dots\}$。$E$ が動く文字そのものなら $A$
fn image(e: &Expr, vars: &[(String, Option<SetE>)], cond: Option<Formula>) -> SetE {
    if let ([(v, Some(on))], None) = (vars, &cond) {
        if matches!(e, Expr::Var(w) if w == v) {
            return on.clone();
        }
    }
    let mut parts: Vec<Formula> = vars.iter().map(|(v, on)| Formula::In(Expr::Var(v.clone()), on.clone().unwrap_or(SetE::Numbers('ℝ')))).collect();
    parts.extend(cond);
    SetE::Builder { point: e.clone(), cond: Box::new(if parts.len() == 1 { parts.remove(0) } else { Formula::And(parts) }) }
}

// ---------------------------------------------------------------------------
// 上界の集合の最小
// ---------------------------------------------------------------------------

/// `op`（最小・下限なら上界の集合、最大・上限なら下界の集合）の相手が、ある集合 S の上界（下界）の全部なら、S と、上の側か
fn of_bounds(set: &SetE, op: &str) -> Option<(SetE, bool)> {
    let least = matches!(op, "minof" | "infof");
    let (s, up) = bounds_of(set, 0)?;
    (up == least).then_some((s, up))
}

/// 上界（下界）の全部を集めた集合なら、もとの集合と、上界か
fn bounds_of(set: &SetE, depth: usize) -> Option<(SetE, bool)> {
    match set {
        SetE::Order(op @ (OrderOp::Ub | OrderOp::Lb), s, None) => Some(((**s).clone(), op.upward())),
        SetE::Named(n) if depth < 8 => bounds_of(&crate::expand::set_def(n)?, depth + 1),
        SetE::Builder { point: Expr::Var(b), cond } => {
            let mut parts = Vec::new();
            crate::relation::conjuncts(cond, &mut parts);
            parts.retain(|p| !matches!(p, Formula::In(Expr::Var(v), SetE::Numbers('ℝ')) if v == b));
            let [f] = parts.as_slice() else { return None };
            // {b ∣ b ∈ ub(S)}
            if let Formula::In(Expr::Var(v), s) = f {
                return if v == b { bounds_of(s, depth + 1) } else { None };
            }
            let (s, at, up) = bounded(f)?;
            let mut inside = Vec::new();
            Formula::Set(s.clone()).collect_vars(&mut inside);
            (at == Expr::Var(b.clone()) && !inside.contains(b)).then_some((s, up))
        }
        _ => None,
    }
}

/// 頭の続く ∀（`exists` なら ∃）の文字と範囲、中身
fn heads(f: &Formula, exists: bool) -> (Vec<(String, Option<SetE>)>, &Formula) {
    let mut vars = Vec::new();
    let mut g = f;
    while let Formula::Quant { exists: e, var, range, body } = g {
        if *e != exists {
            break;
        }
        vars.push((var.clone(), range.as_deref().cloned()));
        g = body;
    }
    (vars, g)
}

/// 「どの s でも E(s) ≤ b」（⇒ で書いた条件も）なら、集合 {E(s)}・b・上界か。b ≤ E(s) なら下界
fn bounded(f: &Formula) -> Option<(SetE, Expr, bool)> {
    let (vars, body) = heads(f, false);
    if vars.is_empty() {
        return None;
    }
    let (cond, body) = match body {
        Formula::Implies(a, b) => (Some((**a).clone()), &**b),
        g => (None, g),
    };
    // ∀s, s ∈ S ⇒ s ≤ b の範囲は S
    let (vars, cond) = match (vars.as_slice(), cond) {
        ([(v, None)], Some(Formula::In(Expr::Var(w), s))) if *v == w => (vec![(v.clone(), Some(s))], None),
        (_, c) => (vars, c),
    };
    let Formula::Chain(c) = body else { return None };
    let ([a, b], [rel]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
    let (small, big) = match rel {
        Rel::Le => (a, b),
        Rel::Ge => (b, a),
        _ => return None,
    };
    let moves = |e: &Expr| vars.iter().any(|(v, _)| e.uses_var(v));
    match (moves(small), moves(big)) {
        (true, false) => Some((image(small, &vars, cond), big.clone(), true)),
        (false, true) => Some((image(big, &vars, cond), small.clone(), false)),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 上限の定義の文
// ---------------------------------------------------------------------------

/// 上限の定義の文なら、集合・b・上の側か。「どの ε > 0 にも、b − ε を超える元がある」の部分は必ず要る
fn definition(f: &Formula) -> Option<(SetE, Expr, bool)> {
    let mut parts = Vec::new();
    crate::relation::conjuncts(f, &mut parts);
    if parts.len() > 2 {
        return None;
    }
    let close = parts.iter().find_map(approached)?;
    let agrees = |p: &Formula| approached(p).is_some() || bounded(p).is_some_and(|q| q.1 == close.1 && q.2 == close.2 && same(&q.0, &close.0));
    parts.iter().all(agrees).then_some(close)
}

/// 書き方の同じ集合か（動く文字の名前だけが違うものも）
fn same(a: &SetE, b: &SetE) -> bool {
    a == b || {
        let (SetE::Builder { point: p, cond: c }, SetE::Builder { point: q, cond: d }) = (a, b) else { return false };
        let vars = |e: &Expr| {
            let mut v = Vec::new();
            e.collect_vars(&mut v);
            v.sort();
            v.dedup();
            v
        };
        let (v, w) = (vars(p), vars(q));
        let ([v], [w]) = (v.as_slice(), w.as_slice()) else { return false };
        let to = |n: &str| (n == v).then(|| Expr::Var(w.clone()));
        p.substitute(&to) == *q && crate::logic::substitute(c, &to) == **d
    }
}

/// 「どの ε > 0 にも、E(s) > b − ε となる s がある」なら、集合 {E(s)}・b・上の側か（E(s) < b + ε なら下の側）
fn approached(f: &Formula) -> Option<(SetE, Expr, bool)> {
    let Formula::Quant { exists: false, var: eps, range, body } = f else { return None };
    let positive = |f: &Formula| match f {
        Formula::Chain(c) => match (c.exprs.as_slice(), c.rels.as_slice()) {
            ([Expr::Var(v), Expr::Num(z)], [Rel::Gt]) | ([Expr::Num(z), Expr::Var(v)], [Rel::Lt]) => v == eps && *z == 0.0,
            _ => false,
        },
        _ => false,
    };
    let body = match (range.as_deref(), &**body) {
        (Some(SetE::Interval { lo: Expr::Num(z), hi, lo_open: true, .. }), g) if *z == 0.0 && hi.infinity_sign() == Some(1) => g,
        (None | Some(SetE::Numbers('ℝ')), Formula::Implies(a, g)) if positive(a) => g,
        _ => return None,
    };
    let (vars, body) = heads(body, true);
    if vars.is_empty() {
        return None;
    }
    let mut parts = Vec::new();
    crate::relation::conjuncts(body, &mut parts);
    // ∃s (s ∈ S ∧ s > b − ε) の所属は、範囲に
    let at = parts.iter().position(|p| matches!(p, Formula::Chain(c) if c.exprs.iter().any(|e| e.uses_var(eps))))?;
    let Formula::Chain(c) = parts.remove(at) else { return None };
    let (vars, cond) = match (vars.as_slice(), parts.as_slice()) {
        (_, []) => (vars, None),
        ([(v, None)], [Formula::In(Expr::Var(w), s)]) if v == w => (vec![(v.clone(), Some(s.clone()))], None),
        _ => (vars, Some(Formula::And(parts))),
    };
    let mut found = None;
    for (k, rel) in c.rels.iter().enumerate() {
        let (big, small) = match rel {
            Rel::Gt | Rel::Ge => (&c.exprs[k], &c.exprs[k + 1]),
            Rel::Lt | Rel::Le => (&c.exprs[k + 1], &c.exprs[k]),
            Rel::Eq => return None,
        };
        match gap(big, small, eps, &vars) {
            Some((e, b, up)) => found = Some((image(&e, &vars, cond.clone()), b, up)),
            // b − ε < s ≤ b の右の部分は、上界の条件と同じことを言うだけ
            None if big.uses_var(eps) || small.uses_var(eps) => return None,
            None => {}
        }
    }
    found
}

/// 大きい側 − 小さい側を項に分けて、E(s) − b + ε（上の側）か b + ε − E(s)（下の側）なら、E・b・上の側か
fn gap(big: &Expr, small: &Expr, eps: &str, vars: &[(String, Option<SetE>)]) -> Option<(Expr, Expr, bool)> {
    let mut all = Vec::new();
    terms(big, true, &mut all);
    terms(small, false, &mut all);
    let at = all.iter().position(|(e, plus)| *plus && matches!(e, Expr::Var(v) if v == eps))?;
    all.remove(at);
    if all.iter().any(|(e, _)| e.uses_var(eps)) {
        return None;
    }
    let (own, rest): (Vec<_>, Vec<_>) = all.into_iter().partition(|(e, _)| vars.iter().any(|(v, _)| e.uses_var(v)));
    let up = own.first()?.1;
    Some((total(own, up), total(rest, !up), up))
}

/// 和の項（正の項か）
fn terms(e: &Expr, plus: bool, out: &mut Vec<(Expr, bool)>) {
    use crate::parser::BinOp;
    match e {
        Expr::Bin(BinOp::Add, a, b) => {
            terms(a, plus, out);
            terms(b, plus, out);
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            terms(a, plus, out);
            terms(b, !plus, out);
        }
        Expr::Neg(a) => terms(a, !plus, out),
        Expr::Num(v) if *v == 0.0 => {}
        e => out.push((e.clone(), plus)),
    }
}

/// 項の和（`plus` の符号の項を正に）
fn total(list: Vec<(Expr, bool)>, plus: bool) -> Expr {
    let mut sum: Option<Expr> = None;
    // 正の項を先に
    let (first, second): (Vec<_>, Vec<_>) = list.into_iter().partition(|t| t.1 == plus);
    for (e, _) in first {
        sum = Some(match sum {
            Some(s) => crate::diff::add(s, e),
            None => e,
        });
    }
    for (e, _) in second {
        sum = Some(match sum {
            Some(s) => crate::diff::sub(s, e),
            None => crate::diff::neg(e),
        });
    }
    sum.unwrap_or(Expr::Num(0.0))
}
