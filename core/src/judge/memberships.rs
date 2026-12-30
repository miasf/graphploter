//! 条件で書いた関係の所属 $(x,y)\in R$・$R=\{(x,y)\in\mathbb N^2\mid x\mid y\}$ を、条件の文に開く。
//!
//! $x\in\mathbb N$ を動く文の中の $x\in\mathbb N$ は、いつも成り立つので外す。残るのは $x\mid y$ だけになり、
//! 割り切ることの決まりなど、関係を集合にしないで書いた文と同じ道が使える。意味は変わらない

use crate::parser::{Expr, Formula, SetE};

/// 開いた文。開く所が無ければ None
pub(super) fn unfolded(f: &Formula) -> Option<Formula> {
    let mut changed = false;
    let out = walk(f, &mut Vec::new(), &mut changed, 0);
    changed.then_some(out)
}

type Bound = Vec<(String, Option<SetE>)>;

fn walk(f: &Formula, bound: &mut Bound, changed: &mut bool, depth: usize) -> Formula {
    let mut go = |g: &Formula| walk(g, bound, changed, depth);
    match f {
        Formula::Quant { exists, var, range, body } => {
            bound.push((var.clone(), range.as_deref().cloned()));
            let body = walk(body, bound, changed, depth);
            bound.pop();
            Formula::Quant { exists: *exists, var: var.clone(), range: range.clone(), body: Box::new(body) }
        }
        Formula::Not(a) => match go(a) {
            Formula::True => Formula::False,
            Formula::False => Formula::True,
            a => Formula::Not(Box::new(a)),
        },
        Formula::And(v) => {
            let parts: Vec<Formula> = v.iter().map(go).filter(|p| *p != Formula::True).collect();
            joined(parts)
        }
        Formula::Or(v) => {
            let parts: Vec<Formula> = v.iter().map(go).collect();
            if parts.contains(&Formula::True) { Formula::True } else { Formula::Or(parts) }
        }
        Formula::Implies(a, b) => {
            let (a, b) = (go(a), go(b));
            match (a, b) {
                (_, Formula::True) => Formula::True,
                (Formula::True, b) => b,
                (a, b) => Formula::Implies(Box::new(a), Box::new(b)),
            }
        }
        Formula::Iff(a, b) => Formula::Iff(Box::new(go(a)), Box::new(go(b))),
        Formula::In(p, s) => member(p, s, bound, changed, depth).unwrap_or_else(|| f.clone()),
        f => f.clone(),
    }
}

fn joined(mut parts: Vec<Formula>) -> Formula {
    match parts.len() {
        0 => Formula::True,
        1 => parts.remove(0),
        _ => Formula::And(parts),
    }
}

/// 所属 1 つ
fn member(p: &Expr, s: &SetE, bound: &mut Bound, changed: &mut bool, depth: usize) -> Option<Formula> {
    // 動く文字の範囲そのもの
    if let Expr::Var(v) = p {
        if bound.iter().rev().find(|b| b.0 == *v).is_some_and(|b| b.1.as_ref() == Some(s)) {
            *changed = true;
            return Some(Formula::True);
        }
    }
    if depth > 6 {
        return None;
    }
    let open = match (p, s) {
        (Expr::Tuple(v), SetE::Product(sets)) if v.len() == sets.len() => Formula::And(v.iter().zip(sets).map(|(p, s)| Formula::In(p.clone(), s.clone())).collect()),
        (_, SetE::Named(n)) => Formula::In(p.clone(), crate::expand::set_def(n).filter(|d| matches!(d, SetE::Builder { .. }))?),
        (Expr::Tuple(_), SetE::Builder { .. }) => crate::logic::member(p, s, &crate::expand::set_def).ok()?,
        _ => return None,
    };
    if open == *f_in(p, s) {
        return None;
    }
    let out = walk(&open, bound, changed, depth + 1);
    *changed = true;
    Some(out)
}

fn f_in(p: &Expr, s: &SetE) -> Box<Formula> {
    Box::new(Formula::In(p.clone(), s.clone()))
}

/// 外の文字の入った像の形の集合 $\{x+n\mid n\in\mathbb Z\}$（$x$ は外の ∀・∃ の文字）への所属を、$\exists n\in\mathbb Z\,(y=x+n)$ に。
///
/// 集合だけを見ると、$x$ が外の文字か、集合の中で動く文字かは分からない（座標の名前は動く文字と読む）。文の中では、条件で宣言していない
/// 外の文字は外の文字なので、集合を離れて読む前に、∃ に直しておく。直す所が無ければ None
pub(super) fn drawn(f: &Formula) -> Option<Formula> {
    let mut changed = false;
    let out = pull(f, &mut Vec::new(), &mut changed, false);
    changed.then_some(out)
}

/// 条件・像の形の集合を動く文を、集合の中の文字を動く文に: $\forall t\in\{e(x)\mid\varphi(x)\},\psi(t)$ は $\forall x\,(\varphi(x)\Rightarrow\psi(e(x)))$
pub(super) fn plain(f: &Formula, _: &crate::eval::Params) -> Option<Formula> {
    let mut changed = false;
    let out = pull(f, &mut Vec::new(), &mut changed, true);
    changed.then_some(out)
}

fn pull(f: &Formula, outer: &mut Vec<String>, changed: &mut bool, all: bool) -> Formula {
    let mut go = |g: &Formula| Box::new(pull(g, outer, changed, all));
    match f {
        Formula::Quant { exists, var, range, body } => {
            let set = range.as_deref().and_then(|s| parted(s, body, outer, all)).filter(|m| !matches!(m.point, Expr::Tuple(_)));
            if let Some(m) = set {
                *changed = true;
                let own = m.names.len();
                outer.extend(m.names.iter().map(|n| n.0.clone()));
                let body = pull(&crate::logic::substitute(body, &|n: &str| (n == var).then(|| m.point.clone())), outer, changed, all);
                outer.truncate(outer.len() - own);
                return m.over(*exists, |mut given| {
                    if *exists {
                        given.push(body);
                        return joined(given);
                    }
                    if given.is_empty() { body } else { Formula::Implies(Box::new(joined(given)), Box::new(body)) }
                });
            }
            // 条件の形の集合の共通部分・和・差は、∀t (t∈A∩B ⇒ φ) に
            if let Some(s) = range.as_deref().filter(|s| all && mixed(s) && crate::logic::arity(s, &crate::expand::set_def) == Ok(1)) {
                *changed = true;
                let inside = Formula::In(Expr::Var(var.clone()), s.clone());
                let body = if *exists { joined(vec![inside, (**body).clone()]) } else { Formula::Implies(Box::new(inside), body.clone()) };
                outer.push(var.clone());
                let body = pull(&body, outer, changed, all);
                outer.pop();
                return Formula::Quant { exists: *exists, var: var.clone(), range: None, body: Box::new(body) };
            }
            outer.push(var.clone());
            let body = pull(body, outer, changed, all);
            outer.pop();
            Formula::Quant { exists: *exists, var: var.clone(), range: range.clone(), body: Box::new(body) }
        }
        Formula::Not(a) => Formula::Not(go(a)),
        Formula::And(v) => Formula::And(v.iter().map(|g| *go(g)).collect()),
        Formula::Or(v) => Formula::Or(v.iter().map(|g| *go(g)).collect()),
        Formula::Xor(a, b) => Formula::Xor(go(a), go(b)),
        Formula::Iff(a, b) => Formula::Iff(go(a), go(b)),
        Formula::Implies(a, b) => Formula::Implies(go(a), go(b)),
        Formula::Nand(a, b) => Formula::Nand(go(a), go(b)),
        Formula::Nor(a, b) => Formula::Nor(go(a), go(b)),
        Formula::In(p, s) if all && mixed(s) => {
            let one = |s: &SetE| Formula::In(p.clone(), s.clone());
            let open = match s {
                SetE::Inter(a, b) => Formula::And(vec![one(a), one(b)]),
                SetE::Union(a, b) => Formula::Or(vec![one(a), one(b)]),
                SetE::Diff(a, b) => Formula::And(vec![one(a), Formula::Not(Box::new(one(b)))]),
                _ => return f.clone(),
            };
            *changed = true;
            pull(&open, outer, changed, all)
        }
        Formula::In(p, s) => match image(p, s, outer, all) {
            Some(g) => {
                *changed = true;
                g
            }
            None => f.clone(),
        },
        f => f.clone(),
    }
}

/// 条件の形の集合の入った、共通部分・和・差か
fn mixed(s: &SetE) -> bool {
    fn holds(s: &SetE) -> bool {
        match s {
            SetE::Builder { .. } => !crate::views::complex_sets::is_complex(s),
            SetE::Inter(a, b) | SetE::Union(a, b) | SetE::Diff(a, b) => holds(a) || holds(b),
            _ => false,
        }
    }
    matches!(s, SetE::Inter(..) | SetE::Union(..) | SetE::Diff(..)) && holds(s)
}

/// 像の形の集合の、中の文字（範囲つき）・要素の式・残りの条件
struct Image {
    names: Vec<(String, Option<SetE>)>,
    point: Expr,
    given: Vec<Formula>,
}

impl Image {
    fn over(self, exists: bool, body: impl FnOnce(Vec<Formula>) -> Formula) -> Formula {
        let inside = body(self.given);
        self.names.into_iter().rev().fold(inside, |body, (var, range)| Formula::Quant { exists, var, range: range.map(Box::new), body: Box::new(body) })
    }
}

/// 集合 $\{e(x,n)\mid\varphi(n)\}$ を分ける。`all` でなければ、要素の式に外の文字が無いとき None（今までの道がそのまま読める）。
/// 中の文字が `near` の文字・外の文字と同じ名前なら、付け替える
fn parted(s: &SetE, near: &Formula, outer: &[String], all: bool) -> Option<Image> {
    let named;
    let s = match s {
        SetE::Named(n) if all => {
            named = crate::expand::set_def(n)?;
            &named
        }
        s => s,
    };
    let SetE::Builder { point, cond } = s else { return None };
    if matches!(point, Expr::Var(_)) && !all || crate::views::complex_sets::is_complex(s) {
        return None;
    }
    let mut elements = Vec::new();
    point.collect_vars(&mut elements);
    let mut parts = Vec::new();
    crate::relation::conjuncts(cond, &mut parts);
    let declared = |n: &str| parts.iter().any(|g| matches!(g, Formula::In(Expr::Var(v), _) if v == n));
    let fixed = |n: &String| crate::expand::is_slider(n) || crate::expand::is_defined(n);
    // 組の成分そのものの文字 {(x, y) ∣ …} は、集合の中で動く文字
    let component = |n: &String| match point {
        Expr::Tuple(v) => v.iter().any(|e| matches!(e, Expr::Var(m) if m == n)),
        e => matches!(e, Expr::Var(m) if m == n),
    };
    let own: Vec<String> = elements.iter().filter(|n| !fixed(n) && (declared(n) || !outer.contains(n) || all && component(n))).cloned().collect();
    if own.is_empty() || !all && (!own.iter().all(|n| declared(n)) || !elements.iter().any(|n| outer.contains(n) && !own.contains(n)) || elements.iter().any(|n| !own.contains(n) && component(n))) {
        return None;
    }
    // 条件だけに出る、外でない文字があれば、どこを動くか分からない
    let mut said = Vec::new();
    cond.collect_vars(&mut said);
    if said.iter().any(|n| !own.contains(n) && !fixed(n) && !outer.contains(n)) {
        return None;
    }
    let mut used = outer.to_vec();
    // 近くの文の中で束縛している文字とも、別の名前に
    let text = format!("{near:?}");
    used.extend(own.iter().filter(|n| text.contains(&format!("\"{n}\""))).cloned());
    used.extend(elements.iter().filter(|n| !own.contains(n)).cloned());
    let new: Vec<String> = own.iter().map(|n| {
        let mut new = n.clone();
        while used.contains(&new) {
            new.push('′');
        }
        used.push(new.clone());
        new
    }).collect();
    let at = |v: &str| own.iter().position(|n| n == v).map(|k| Expr::Var(new[k].clone()));
    let mut names: Vec<(String, Option<SetE>)> = new.iter().map(|n| (n.clone(), None)).collect();
    let mut given = Vec::new();
    let mut taken = vec![false; own.len()];
    for g in &parts {
        let spot = match g {
            Formula::In(Expr::Var(v), s) => own.iter().position(|n| n == v).filter(|k| !taken[*k]).map(|k| (k, s)),
            _ => None,
        };
        match spot {
            Some((k, s)) => {
                taken[k] = true;
                names[k].1 = Some(s.clone()).filter(|s| *s != SetE::Numbers('ℝ'));
            }
            None => given.push(crate::logic::substitute(g, &at)),
        }
    }
    Some(Image { names, point: point.substitute(&at), given })
}

/// 所属 $p\in\{e(x,n)\mid\varphi(n)\}$ の ∃ の文
fn image(p: &Expr, s: &SetE, outer: &[String], all: bool) -> Option<Formula> {
    // {t ∣ φ(t)} は、φ(p)
    if let (true, SetE::Builder { point: Expr::Var(v), cond }) = (all && !matches!(p, Expr::Tuple(_)) && !crate::views::complex_sets::is_complex(s), s) {
        return Some(crate::logic::substitute(cond, &|n: &str| (n == v).then(|| p.clone())));
    }
    let near = Formula::Chain(crate::parser::Chain { exprs: vec![p.clone()], rels: Vec::new(), pos: vec![0] });
    let m = parted(s, &near, outer, all)?;
    let pairs: Vec<(Expr, Expr)> = match (p, &m.point) {
        (Expr::Tuple(a), Expr::Tuple(b)) if a.len() == b.len() => a.iter().cloned().zip(b.iter().cloned()).collect(),
        (Expr::Tuple(_), _) | (_, Expr::Tuple(_)) => return None,
        (a, b) => vec![(a.clone(), b.clone())],
    };
    let mut same: Vec<Formula> = pairs.into_iter().map(|(a, b)| Formula::Chain(crate::parser::Chain { exprs: vec![a, b], rels: vec![crate::parser::Rel::Eq], pos: vec![0, 0] })).collect();
    Some(m.over(true, |given| {
        same.extend(given);
        joined(same)
    }))
}
