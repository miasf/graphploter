//! 行から、写像と元の集合を読む。
//!
//! | 行 | 段 |
//! |---|---|
//! | $g(X)$・$\{g(x)\mid x\in X\}$・$\{x+y\mid x\in A,\ y\in B\}$（元が有限個） | 元 → 像 |
//! | $n(y)=\lvert\{x\in X\mid g(x)=y\}\rvert$・$W(y)=\sum_{x\in X,\,g(x)=y}w(x)$ | 元 → 像（重みは $w$） |
//! | $S\circ R$・$R\circ S$・$\{(x,z)\mid\exists y,\ (x,y)\in R\land(y,z)\in S\}$ | $x$ → $y$ → $z$ |
//! | $X_3$（$X_{n+1}=f(X_n)\cup g(X_n)$） | $X_0$ → … → $X_3$ |
//! | $\{x^2\mid x\in[-1,3]\}$・$h(y)=\sum_{x\in[-1,3],\,g(x)=y}\dots$ | 区間からの写像（`line.rs`） |

use super::board::{Board, Link, Node, Weights};
use crate::eval::Params;
use crate::expand::set_def;
use crate::parser::{Expr, Formula, Rel, SetE};
use crate::views::setmath::{self, Num};
use crate::views::{families, Row};

/// 段の数・点の数の目安（図が読めなくなる所で、文だけにする）
const MOST: usize = 400;

/// 写像: 元の集合の文字・条件と、値の式
#[derive(Debug, Clone)]
pub(super) struct Map {
    pub names: Vec<String>,
    /// 元の集合（文字の条件）
    pub cond: Formula,
    /// 値（成分ごと）
    pub value: Expr,
    /// 元の重み（$W(y)=\sum w(x)$ の $w$）
    pub weight: Option<Expr>,
}

/// 行の図の元になるもの
pub(super) enum Found {
    /// 有限個の元からの写像
    Finite(Map),
    /// 区間 1 つからの写像
    Interval(Map, SetE),
    /// 関係の合成（先の関係, 後の関係）
    Compose(SetE, SetE),
    /// 集合の漸化式の段（名前, 番号）
    Stage(String, i64),
}

/// 名前をたどった集合
fn opened(s: &SetE) -> Option<SetE> {
    let mut s = s.clone();
    for _ in 0..32 {
        let SetE::Named(n) = &s else { return Some(s) };
        crate::expand::note_used(n);
        s = set_def(n)?;
    }
    None
}

/// 元の集合の文字の範囲が、並べた集合か（区間なら、その集合）
enum Range {
    Listed,
    Span(SetE),
}

/// 文字 `n` の範囲（∈ の条件から）
fn range(n: &str, parts: &[Formula]) -> Option<Range> {
    let own = |p: &Expr| matches!(p, Expr::Var(v) if v == n);
    let mut found = None;
    for f in parts {
        let Formula::In(p, s) = f else { continue };
        let inside = matches!(p, Expr::Tuple(v) if v.iter().any(own));
        if !own(p) && !inside {
            continue;
        }
        match opened(s)? {
            SetE::Finite(_) => return Some(Range::Listed),
            SetE::Product(v) if inside && v.iter().all(|s| matches!(opened(s), Some(SetE::Finite(_)))) => return Some(Range::Listed),
            s @ SetE::Interval { .. } if own(p) => found = Some(Range::Span(s)),
            SetE::Builder { .. } if own(p) || inside => {
                // {x ∈ X ∣ …}: 並べられるか
                let v = crate::views::set_size::elements(s, &crate::expand::sliders())?;
                return (!v.is_empty()).then_some(Range::Listed);
            }
            _ => {}
        }
    }
    // 整数の範囲 k ∈ ℤ, 0 ≤ k < 7
    let whole = parts.iter().any(|f| matches!(f, Formula::In(p, SetE::Numbers('ℤ' | 'ℕ')) if own(p)));
    if whole {
        return Some(Range::Listed);
    }
    found
}

/// 写像が、有限個の元からか、区間からか
fn sorted(m: Map) -> Option<Found> {
    let mut parts = Vec::new();
    crate::relation::conjuncts(&m.cond, &mut parts);
    let ranges: Vec<Range> = m.names.iter().map(|n| range(n, &parts)).collect::<Option<_>>()?;
    if ranges.iter().all(|r| matches!(r, Range::Listed)) {
        return Some(Found::Finite(m));
    }
    match ranges.as_slice() {
        [Range::Span(s)] if parts.len() == 1 && !matches!(m.value, Expr::Tuple(_)) => {
            let s = s.clone();
            Some(Found::Interval(m, s))
        }
        _ => None,
    }
}

/// 関係を 2 つつなぐ条件 $\exists y,\ (x,y)\in R\land(y,z)\in S$
fn joined(point: &Expr, cond: &Formula) -> Option<(SetE, SetE)> {
    let Expr::Tuple(ends) = point else { return None };
    let [Expr::Var(x), Expr::Var(z)] = ends.as_slice() else { return None };
    let Formula::Quant { exists: true, var: y, body, range } = cond else { return None };
    let mut parts = Vec::new();
    crate::relation::conjuncts(body, &mut parts);
    // y ∈ B は、どちらの関係の組にも入っているので、並べた集合の図では使わない形だけ
    if range.is_some() {
        return None;
    }
    let [Formula::In(Expr::Tuple(p), r), Formula::In(Expr::Tuple(q), s)] = parts.as_slice() else { return None };
    let is = |e: &Expr, n: &str| matches!(e, Expr::Var(v) if v == n);
    let pair = |p: &[Expr], a: &str, b: &str| p.len() == 2 && is(&p[0], a) && is(&p[1], b);
    if pair(p, x, y) && pair(q, y, z) {
        Some((r.clone(), s.clone()))
    } else if pair(q, x, y) && pair(p, y, z) {
        Some((s.clone(), r.clone()))
    } else {
        None
    }
}

fn listed_pairs(s: &SetE) -> bool {
    matches!(opened(s), Some(SetE::Finite(v)) if v.iter().all(|e| matches!(e, Expr::Tuple(p) if p.len() == 2))) || matches!(opened(s), Some(SetE::Builder { point: Expr::Tuple(p), .. }) if p.len() == 2)
}

fn of_set(s: &SetE) -> Option<Found> {
    match s {
        SetE::Image(f, a) => {
            let n = crate::expand::function_arity(f)?;
            crate::expand::note_used(f);
            let names: Vec<String> = (0..n).map(|k| format!("#fibre{k}")).collect();
            let vars: Vec<Expr> = names.iter().map(|v| Expr::Var(v.clone())).collect();
            let point = if n == 1 { vars[0].clone() } else { Expr::Tuple(vars.clone()) };
            sorted(Map { names, cond: Formula::In(point, (**a).clone()), value: Expr::Apply { name: f.clone(), primes: 0, args: vars }, weight: None })
        }
        SetE::Compose(s, r) => (listed_pairs(r) && listed_pairs(s)).then(|| Found::Compose((**r).clone(), (**s).clone())),
        SetE::Builder { point, cond } => {
            if let Some((r, s)) = joined(point, cond) {
                return (listed_pairs(&r) && listed_pairs(&s)).then_some(Found::Compose(r, s));
            }
            // 文字だけの組は、部分集合（写像ではない）
            if crate::bound::distinct_names(point).is_some() {
                return None;
            }
            let sliders = crate::expand::sliders();
            let names = crate::bound::names(point, cond, &|n| sliders.contains_key(n));
            if names.is_empty() {
                return None;
            }
            sorted(Map { names, cond: (**cond).clone(), value: point.clone(), weight: None })
        }
        _ => None,
    }
}

/// 引数 1 つの関数の右辺 $\lvert\{x\in X\mid g(x)=y\}\rvert$・$\sum_{x\in X,\,g(x)=y}w(x)$
fn of_count(arg: &str, body: &Expr) -> Option<Found> {
    let (names, cond, weight): (Vec<String>, Formula, Option<Expr>) = match body {
        Expr::Op { op, args } if op == "sumset" => {
            let [vars, Expr::Cond(c), w] = args.as_slice() else { return None };
            let names = crate::bound::distinct_names(vars)?.into_iter().map(String::from).collect();
            (names, (**c).clone(), (!matches!(w, Expr::Num(v) if *v == 1.0)).then(|| w.clone()))
        }
        e => {
            // 個数 |{…}| は、集合の入った節になる
            let found = std::cell::RefCell::new(None);
            e.rewrite(&|x| {
                if let Expr::Cond(f) = x {
                    if let Formula::Set(SetE::Builder { point, cond }) = &**f {
                        found.borrow_mut().get_or_insert((point.clone(), (**cond).clone()));
                    }
                }
                None
            });
            let (point, cond) = found.into_inner()?;
            // 個数だけの式（|…| + 1 などは、別の量）
            if !matches!(e, Expr::Op { .. } | Expr::Call(..)) {
                return None;
            }
            (crate::bound::distinct_names(&point)?.into_iter().map(String::from).collect(), cond, None)
        }
    };
    let mut parts = Vec::new();
    crate::relation::conjuncts(&cond, &mut parts);
    let is_arg = |e: &Expr| matches!(e, Expr::Var(v) if v == arg);
    let at = parts.iter().position(|f| matches!(f, Formula::Chain(c) if c.rels == [Rel::Eq] && (is_arg(&c.exprs[0]) != is_arg(&c.exprs[1]))))?;
    let Formula::Chain(c) = parts.remove(at) else { return None };
    let value = if is_arg(&c.exprs[0]) { c.exprs[1].clone() } else { c.exprs[0].clone() };
    if value.uses_var(arg) || parts.iter().any(|f| {
        let mut v = Vec::new();
        f.collect_vars(&mut v);
        v.iter().any(|n| n == arg)
    }) {
        return None;
    }
    // 区間からの写像の重み 1/|g′| は、密度としていつも出すので、重みは有限の元だけ
    sorted(Map { names, cond: Formula::And(parts), value, weight })
}

/// 行の文
pub(super) fn find(row: &Row) -> Option<Found> {
    let text = row.source.trim();
    if text.contains(['∀', '∃', '⇒', '⇔', '∼', '⊆', '⊂', '≠']) && !text.contains("@exists") {
        return None;
    }
    let names = crate::expand::names();
    if let Some((_, args)) = crate::parser::definition_head(text) {
        let [arg] = args.as_slice() else { return None };
        if !text.contains("sumset") && !text.contains('⦃') {
            return None;
        }
        let right = text.split_once('=')?.1;
        return of_count(arg, &crate::parser::parse_with(right, &names).ok()?);
    }
    // 名前を付けた集合の行 A = …
    let set = match text.split_once('=') {
        Some((l, r)) if crate::views::set_of_sets::name_of(l).is_some() => r.trim(),
        _ => text,
    };
    if let Some((name, k)) = stage(set, row) {
        return Some(Found::Stage(name, k));
    }
    if !set.contains(['⦃', '∘', '(', '[']) || set.starts_with('@') {
        return None;
    }
    let s = crate::parser::parse_set(set, &names).ok()?;
    of_set(&s)
}

/// 集合の漸化式の段 `X_3`・`X_(n)`（n はスライダー）
fn stage(text: &str, row: &Row) -> Option<(String, i64)> {
    let (name, index) = text.split_once('_')?;
    families::recursion(name.trim())?;
    let k = row.number(index.trim(), "番号").ok()?;
    (k.fract() == 0.0 && k.abs() < 1e6).then_some((name.trim().to_string(), k as i64))
}

// ---- 有限個の点の図に ----

/// 式の値（数・点）
fn values(e: &Expr) -> Option<Vec<Num>> {
    let sliders = crate::expand::sliders();
    match crate::expand::expand(e, &sliders).ok()? {
        Expr::Tuple(v) => v.iter().map(setmath::number).collect(),
        e => Some(vec![setmath::number(&e)?]),
    }
}

/// 同じ点の番号（無ければ足す）
fn place(all: &mut Vec<Vec<Num>>, p: Vec<Num>) -> usize {
    let same = |q: &Vec<Num>| q.len() == p.len() && q.iter().zip(&p).all(|(a, b)| a.cmp(b).is_eq());
    if let Some(k) = all.iter().position(same) {
        return k;
    }
    all.push(p);
    all.len() - 1
}

/// 行き先の点を小さい順に並べ替え、矢印の番号も合わせる（番号が、元の並べ方で変わらないように）
fn ascending(to: Vec<Vec<Num>>, links: &mut [Link]) -> Vec<Vec<Num>> {
    let mut order: Vec<usize> = (0..to.len()).collect();
    order.sort_by(|a, b| to[*a].iter().zip(&to[*b]).map(|(x, y)| x.cmp(y)).find(|o| o.is_ne()).unwrap_or(std::cmp::Ordering::Equal));
    let mut rank = vec![0; to.len()];
    order.iter().enumerate().for_each(|(k, j)| rank[*j] = k);
    links.iter_mut().for_each(|l| l.to = rank[l.to]);
    order.into_iter().map(|k| to[k].clone()).collect()
}

fn many(n: usize) -> String {
    format!("点が {} 個あるので、矢印の図は描きません", crate::timing::count_text(n as f64))
}

fn elements(s: &SetE, params: &Params) -> Result<Vec<Vec<Num>>, String> {
    crate::views::set_size::elements(s, params).ok_or_else(|| "元をすべて並べられないので、矢印の図は描けません".into())
}

/// 写像の図。`weight` は、⚙ に書いた重み
pub(super) fn arrows(m: &Map, weight: Option<(&Expr, &str)>, params: &Params) -> Result<Board, String> {
    let vars: Vec<Expr> = m.names.iter().map(|n| Expr::Var(n.clone())).collect();
    let set = match (&m.cond, vars.as_slice()) {
        (Formula::In(p, s), [v]) if p == v => s.clone(),
        _ => SetE::Builder { point: if vars.len() == 1 { vars[0].clone() } else { Expr::Tuple(vars) }, cond: Box::new(m.cond.clone()) },
    };
    let from = elements(&set, params)?;
    if from.len() > MOST {
        return Err(many(from.len()));
    }
    let at = |e: &Expr, p: &[Num]| e.substitute(&|n: &str| m.names.iter().position(|v| v == n).and_then(|k| p.get(k)).map(Num::expr));
    let mut to: Vec<Vec<Num>> = Vec::new();
    let mut links = Vec::new();
    for (k, p) in from.iter().enumerate() {
        let v = values(&at(&m.value, p)).ok_or_else(|| format!("{} での値が決まりません", super::point_text(p)))?;
        links.push(Link { level: 0, from: k, to: place(&mut to, v), tone: 0 });
    }
    let to = ascending(to, &mut links);
    let weights = match (weight, &m.weight) {
        (Some((e, name)), _) => Some((e, name.to_string())),
        (None, Some(e)) => Some((e, super::shown(e, &m.names))),
        _ => None,
    };
    let weights = weights
        .map(|(e, name)| -> Result<Weights, String> {
            // ⚙ の重みの文字は、元の文字のほか、x・y・z でもよい（g(X) の元には文字が無い）
            let of = |p: &[Num]| -> Result<Num, String> {
                let e = at(e, p).substitute(&|n: &str| ["x", "y", "z"].iter().position(|v| *v == n).and_then(|k| p.get(k)).map(Num::expr));
                values(&e).filter(|v| v.len() == 1).map(|mut v| v.remove(0)).ok_or_else(|| format!("重み {name} の、{} での値が決まりません", super::point_text(p)))
            };
            Ok(Weights { of: from.iter().map(|p| of(p)).collect::<Result<_, _>>()?, name })
        })
        .transpose()?;
    Ok(Board {
        levels: vec![from.iter().map(|p| Node::of(p)).collect(), to.iter().map(|p| Node::of(p)).collect()],
        links,
        names: vec!["元の点".into(), "像".into()],
        pairs: Vec::new(),
        weights,
        even: true,
    })
}

/// 関係の合成の図
pub(super) fn composed(r: &SetE, s: &SetE, params: &Params) -> Result<Board, String> {
    let (first, second) = (elements(r, params)?, elements(s, params)?);
    if first.len() + second.len() > MOST {
        return Err(many(first.len() + second.len()));
    }
    let mut levels: [Vec<Vec<Num>>; 3] = Default::default();
    let mut links = Vec::new();
    for (level, pairs) in [&first, &second].into_iter().enumerate() {
        for p in pairs.iter().filter(|p| p.len() == 2) {
            let from = place(&mut levels[level], vec![p[0].clone()]);
            let to = place(&mut levels[level + 1], vec![p[1].clone()]);
            links.push(Link { level, from, to, tone: level as u8 });
        }
    }
    // 成り立つ組（始めの元の順）
    let mut pairs: Vec<(usize, usize)> = Vec::new();
    for a in links.iter().filter(|l| l.level == 0) {
        for b in links.iter().filter(|l| l.level == 1 && l.from == a.to) {
            if !pairs.contains(&(a.from, b.to)) {
                pairs.push((a.from, b.to));
            }
        }
    }
    if pairs.is_empty() {
        return Err("つながる組がありません（合成は空集合）".into());
    }
    let key = |p: &(usize, usize)| [levels[0][p.0][0].v, levels[2][p.1][0].v];
    pairs.sort_by(|p, q| key(p).partial_cmp(&key(q)).unwrap_or(std::cmp::Ordering::Equal));
    Ok(Board {
        levels: levels.iter().map(|l| l.iter().map(|p| Node::of(p)).collect()).collect(),
        links,
        names: vec!["始めの点".into(), "間の点".into(), "終わりの点".into()],
        pairs,
        weights: None,
        even: false,
    })
}

/// 集合の漸化式の図
pub(super) fn stages(name: &str, last: i64, params: &Params) -> Result<Board, String> {
    let r = families::recursion(name).ok_or("漸化式の行がありません")?;
    let first = r.first().ok_or("初めの段が 1 つに決まらないので、道をたどれません")?;
    if last <= first {
        return Err("初めの段には、来る道がありません".into());
    }
    let start = setmath::read(&format!("{}_({first})", super::super::written(name))).map_err(|_| "初めの段を読めません".to_string())?;
    let mut levels: Vec<Vec<Vec<Num>>> = vec![elements(&start, params)?];
    let mut links = Vec::new();
    for k in first + 1..=last {
        let now = levels.last().cloned().unwrap_or_default();
        let level = levels.len() - 1;
        let mut next: Vec<Vec<Num>> = Vec::new();
        let mut steps: Vec<Link> = Vec::new();
        for (from, p) in now.iter().enumerate() {
            for (tone, part) in r.parts(k, &format!("⦃{}⦄", super::written(p)?))?.iter().enumerate() {
                let set = setmath::read_with_images(part)?;
                for q in elements(&set, params)? {
                    let to = place(&mut next, q);
                    let link = Link { level, from, to, tone: tone as u8 };
                    if !steps.contains(&link) {
                        steps.push(link);
                    }
                }
            }
        }
        if next.len() > MOST || links.len() > 4 * MOST {
            return Err(many(next.len()));
        }
        levels.push(ascending(next, &mut steps));
        links.extend(steps);
    }
    let pretty = crate::expand::pretty_name(name);
    Ok(Board {
        names: (first..=last).map(|k| format!("{pretty}_{k}")).collect(),
        levels: levels.iter().map(|l| l.iter().map(|p| Node::of(p)).collect()).collect(),
        links,
        pairs: Vec::new(),
        weights: None,
        even: false,
    })
}
