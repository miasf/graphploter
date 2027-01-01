//! 番号の付いたデータ・値の式を、確率変数の平均に直して、[`super::claims`] の主張として答える。
//!
//! | 行 | 読み |
//! |---|---|
//! | $\sum_{i=1}^n(x_i-\bar x)^2\ge0$・$s_{xy}^2\le s_x^2s_y^2$・$\lvert r\rvert\le1$・回帰直線の $\sum x_i(y_i-ax_i-b)=0$ | データは、どの番号も同じ重みの分布。$\sum_if(x_i,y_i)=nE[f(x,y)]$・$\bar x=E[x]$（[`data`]） |
//! | $V[X]=\sum_i(x_i-m)^2p_i$・$E[X]=\sum_ix_iP(X=x_i)$ | $X$ が値 $x_i$ を確率 $p_i$ で取る。$\sum_ig(x_i)p_i=E[g(X)]$（[`weighted`]） |
//!
//! 名前で決めた量（$s^2=\dots$・$r=\frac{s_{xy}}{s_xs_y}$・$a=\dots$）は、その行の右辺に開く。等式のうち四則だけのものは、先に [`crate::textbook::samples`] が答える

use std::collections::{BTreeMap, BTreeSet};

use super::claims::{letter, Conditions, Question};
use super::tree::{random, Head, Node, Tree};
use super::Told;
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, Rel};
use crate::textbook::Sheet;

/// 名前の付いた量: 文字か $s_x$・$s_{xy}$
fn name(e: &Expr) -> Option<String> {
    match e {
        Expr::Var(n) => Some(n.clone()),
        Expr::Index { name, index } => {
            let mut v = Vec::new();
            index.collect_vars(&mut v);
            Some(format!("{name}_{}", v.concat()))
        }
        _ => None,
    }
}

fn product(a: Expr, b: Expr) -> Expr {
    Expr::Bin(BinOp::Mul, Box::new(a), Box::new(b))
}

/// 和 1 つ: 番号・上の端・中身
fn sum(e: &Expr) -> Option<(&str, Option<&str>, &Expr)> {
    match e {
        Expr::Binder { op, var, args, body } if op == "sum" => match args.as_slice() {
            [Expr::Num(a), Expr::Var(n)] if *a == 1.0 => Some((var, Some(n), body)),
            _ => None,
        },
        Expr::Op { op, args } if op == "sumset" => match args.as_slice() {
            [Expr::Var(i), Expr::Cond(c), body] if matches!(**c, Formula::True) => Some((i, None, body)),
            _ => None,
        },
        _ => None,
    }
}

fn walk(e: &Expr, f: &mut dyn FnMut(&Expr)) {
    f(e);
    match e {
        Expr::Neg(a) => walk(a, f),
        Expr::Bin(_, a, b) => {
            walk(a, f);
            walk(b, f);
        }
        Expr::Call(_, v) | Expr::Op { args: v, .. } => v.iter().for_each(|a| walk(a, f)),
        Expr::Binder { args, body, .. } => {
            args.iter().for_each(|a| walk(a, f));
            walk(body, f);
        }
        _ => {}
    }
}

/// 和の中で番号の付いた文字
fn indexed(e: &Expr, names: &mut BTreeSet<String>, counts: &mut BTreeSet<String>) {
    walk(e, &mut |e| {
        let Some((i, n, body)) = sum(e) else { return };
        counts.extend(n.map(String::from));
        walk(body, &mut |e| {
            if let Expr::Index { name, index } = e {
                if matches!(&**index, Expr::Var(k) if k == i) {
                    names.insert(name.clone());
                }
            }
        });
    });
}

/// 名前の決め方の行: 名前・右辺・2 乗で決めたか
struct Def {
    value: Expr,
    squared: bool,
}

/// 番号ごとに決めた $z_i=\frac{x_i-\bar x}s$: 番号と右辺
type Each = BTreeMap<String, (String, Expr)>;

struct Turn<'a> {
    each: &'a Each,
    tree: Tree,
    data: &'a BTreeSet<String>,
    defs: &'a BTreeMap<String, Def>,
    count: &'a str,
}

impl Turn<'_> {
    /// 番号ごとに決めた z の入った式を、もとのデータの文字の式に
    fn spread(&self, e: &Expr) -> Expr {
        e.substitute(&|z| {
            let (own, body) = self.each.get(z)?;
            Some(body.rewrite(&|e| match e {
                Expr::Index { name, index } if matches!(&**index, Expr::Var(k) if k == own) => Some(Expr::Var(name.clone())),
                _ => None,
            }))
        })
    }

    fn mean(&mut self, e: Expr) -> Expr {
        self.tree.nodes.push(Node { head: Head::Mean, parts: vec![e], event: Vec::new(), given: Default::default() });
        super::tree::point(self.tree.nodes.len() - 1)
    }

    /// データの式を、平均の式に。`open` は中にいる和の番号
    fn turn(&mut self, e: &Expr, open: &Option<String>, deep: usize) -> Option<Expr> {
        (deep < 40).then_some(())?;
        if let Some((i, n, body)) = sum(e) {
            if n.is_some_and(|n| n != self.count) {
                return None;
            }
            let body = self.turn(body, &Some(i.to_string()), deep + 1)?;
            let m = self.mean(body);
            return Some(product(Expr::Var(self.count.into()), m));
        }
        if let Some(n) = name(e) {
            if let (Expr::Index { name, index }, Some(i)) = (e, open) {
                if matches!(&**index, Expr::Var(k) if k == i) {
                    if let Some((own, body)) = self.each.get(name) {
                        let body = body.rewrite(&|e| match e {
                            Expr::Index { name, index } if matches!(&**index, Expr::Var(k) if k == own) => Some(Expr::Index { name: name.clone(), index: Box::new(Expr::Var(i.clone())) }),
                            _ => None,
                        });
                        return self.turn(&body, open, deep + 1);
                    }
                    return self.data.contains(name).then(|| Expr::Var(name.clone()));
                }
            }
            if let Some(d) = self.defs.get(&n) {
                let v = self.turn(&d.value, &None, deep + 1)?;
                return Some(if d.squared { Expr::Call(Func::Sqrt, vec![v]) } else { v });
            }
            if let Some(x) = n.strip_prefix("bar_").filter(|x| self.data.contains(*x) || self.each.contains_key(*x)) {
                let e = self.spread(&Expr::Var(x.into()));
                return Some(self.mean(e));
            }
            return (matches!(e, Expr::Var(_)) && !self.data.contains(&n) && Some(&n) != open.as_ref()).then(|| e.clone());
        }
        Some(match e {
            Expr::Num(_) | Expr::Const(_) => e.clone(),
            Expr::Neg(a) => Expr::Neg(Box::new(self.turn(a, open, deep + 1)?)),
            Expr::Bin(op, a, b) => Expr::Bin(*op, Box::new(self.turn(a, open, deep + 1)?), Box::new(self.turn(b, open, deep + 1)?)),
            Expr::Call(Func::Conj, v) => {
                let inner = self.spread(&v[0]);
                let mut all = Vec::new();
                inner.collect_vars(&mut all);
                all.iter().any(|n| self.data.contains(n)).then_some(())?;
                self.mean(inner)
            }
            Expr::Call(f, v) => Expr::Call(*f, v.iter().map(|a| self.turn(a, open, deep + 1)).collect::<Option<_>>()?),
            _ => return None,
        })
    }
}

fn answer(q: &Question) -> Option<String> {
    q.answer()
}

/// 関係 1 つの行か連なりを、関係の並びに（節は無い）
fn links(line: &str) -> Option<Vec<super::tree::Link>> {
    let mut tree = Tree::default();
    let links = tree.links(&crate::textbook::samples::apart(line))?;
    tree.nodes.is_empty().then_some(links)
}

/// 値を決めていないデータの主張
pub(super) fn data(t: &str, sheet: &Sheet) -> Told {
    if t.contains(['∼', '∀', '∃', '⦃', '⟦', '⇒', '∈', '[']) || t.contains("@forall") || sheet.others.iter().any(|l| l.contains('∼')) {
        return None;
    }
    let own = links(t)?;
    let others: Vec<(&str, Expr, Expr)> = sheet
        .others
        .iter()
        .map(|l| l.trim())
        .filter(|l| *l != t)
        .filter_map(|l| match links(l)?.as_slice() {
            [(a, Rel::Eq, b)] => Some((l, a.clone(), b.clone())),
            _ => None,
        })
        .collect();
    let (mut names, mut counts) = (BTreeSet::new(), BTreeSet::new());
    for (a, _, b) in &own {
        indexed(a, &mut names, &mut counts);
        indexed(b, &mut names, &mut counts);
    }
    for (_, a, b) in &others {
        indexed(a, &mut names, &mut counts);
        indexed(b, &mut names, &mut counts);
    }
    // $z_i=\frac{x_i-\bar x}s$
    let mut each: Each = BTreeMap::new();
    for (_, a, b) in &others {
        let Expr::Index { name, index } = a else { continue };
        let Expr::Var(i) = &**index else { continue };
        let mut inside = BTreeSet::new();
        walk(b, &mut |e| {
            if let Expr::Index { name, index } = e {
                if matches!(&**index, Expr::Var(k) if k == i) {
                    inside.insert(name.clone());
                }
            }
        });
        if !inside.is_empty() && !inside.contains(name) {
            names.extend(inside);
            each.insert(name.clone(), (i.clone(), b.clone()));
        }
    }
    names.retain(|n| !each.contains_key(n));
    // 点・並び・数列として決めた名前
    let given = |x: &String| sheet.others.iter().filter(|l| l.trim() != t).any(|l| l.split_once('=').is_some_and(|(h, _)| {
        let h = h.replace(' ', "");
        h == *x || h.strip_prefix(x.as_str()).is_some_and(|r| r.starts_with('_') || r.starts_with(|c: char| c.is_ascii_digit()))
    }));
    if names.iter().any(given) {
        return None;
    }
    let valued = |x: &str| sheet.params.contains_key(x) || crate::expand::is_defined(x);
    let listed = |x: &str| others.iter().any(|(_, a, _)| matches!(a, Expr::Index { name, .. } if name == x) || matches!(a, Expr::Var(n) if n == x));
    if names.is_empty() || counts.len() > 1 || names.iter().any(|x| x.chars().count() != 1 || !x.starts_with(|c: char| c.is_ascii_lowercase()) || valued(x) || listed(x)) {
        return None;
    }
    let count = counts.into_iter().next().unwrap_or("n".into());
    if valued(&count) {
        return None;
    }
    // 名前を決めた行（初めの 1 本）
    let head = |e: &Expr| match e {
        Expr::Bin(BinOp::Pow, a, k) if matches!(**k, Expr::Num(2.0)) => name(a).map(|n| (n, true)),
        e => name(e).map(|n| (n, false)),
    };
    let mut defs: BTreeMap<String, Def> = BTreeMap::new();
    let mut used = BTreeSet::new();
    for (_, a, b) in &others {
        let Some((n, squared)) = head(a) else { continue };
        if names.contains(&n) || each.keys().any(|z| n.split('_').next() == Some(z)) || n.starts_with("bar_") || defs.contains_key(&n) || matches!(b, Expr::Num(_)) {
            continue;
        }
        used.insert(n.split('_').next().unwrap_or(&n).to_string());
        defs.insert(n, Def { value: b.clone(), squared });
    }
    // 名前を初めて決めた行は、主張ではない
    let fresh = matches!(own.as_slice(), [(a, Rel::Eq, _)] if head(a).is_some_and(|(n, _)| !defs.contains_key(&n) && !n.starts_with("bar_")));
    let mut turn = Turn { each: &each, tree: Tree::default(), data: &names, defs: &defs, count: &count };
    let mut made = Vec::new();
    if fresh {
        let [(a, _, b)] = own.as_slice() else { return None };
        turn.turn(b, &None, 0)?;
        if turn.tree.nodes.is_empty() {
            return None;
        }
        let (n, squared) = head(a)?;
        // $a_{n+1}=S_{n+1}-S_n$ は、データ a の量でなく、数列 a の等式
        if n.split('_').next().is_some_and(|m| names.contains(m)) {
            return None;
        }
        return Some((format!("{}{} の定義（データ {} の量）", crate::expand::screen_name(n.split('_').next().unwrap_or(&n)), if squared { "²" } else { "" }, list(&names)), used.into_iter().collect()));
    }
    // 平均も名前の付いた量も無い等式は、数列の和の式（discrete/any_sequence.rs）
    let mut about = false;
    for e in own.iter().flat_map(|(a, _, b)| [a, b]) {
        walk(e, &mut |e| about |= matches!(e, Expr::Call(Func::Conj, _)) || name(e).is_some_and(|n| n.starts_with("bar_") || defs.contains_key(&n)) || matches!(e, Expr::Index { name, .. } if each.contains_key(name)));
        let Some((i, _, body)) = sum(e) else { continue };
        let _ = i;
        walk(body, &mut |e| about |= matches!(e, Expr::Index { name, .. } if each.contains_key(name)));
    }
    if !about && own.iter().all(|l| l.1 == Rel::Eq) {
        return None;
    }
    for (a, rel, b) in &own {
        made.push((turn.turn(a, &None, 0)?, *rel, turn.turn(b, &None, 0)?));
    }
    let mut tree = turn.tree;
    if tree.nodes.is_empty() {
        return None;
    }
    // 符号の条件 a>0
    let mut conditions = Conditions::default();
    for l in sheet.others.iter().filter(|l| l.trim() != t && !l.contains('=') && l.contains(['<', '>'])) {
        conditions.add(l, &mut tree);
    }
    let mut all = BTreeSet::new();
    for (a, _, b) in &made {
        tree.letters(a, &mut all);
        tree.letters(b, &mut all);
    }
    let variables: BTreeSet<String> = all.iter().filter(|n| names.contains(*n)).cloned().collect();
    let mut constants: BTreeSet<String> = all.iter().filter(|n| !names.contains(*n)).cloned().collect();
    constants.insert(count.clone());
    if variables.is_empty() || constants.iter().any(|n| !letter(n) || valued(n) && *n != count) {
        return None;
    }
    // 1 つの文字だけの $\bar x\ge3$・$\bar x=m$ は、条件のつもりかもしれない
    let free = constants.len() > 1;
    let who = format!("どの個数 {} の、どのデータ {}{} でも", crate::expand::screen_name(&count), list(&variables), if free { format!("・どの数 {}", constants.iter().filter(|n| **n != count).map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("、")) } else { String::new() });
    let q = Question { tree, links: made, conditions, variables, constants, values: BTreeMap::new(), laws: BTreeMap::new(), sample: None, unread: false, who, scope: String::new(), notes: String::new(), data: Some(count) };
    let kind = answer(&q)?;
    // 片側が数だけの式 $\bar x>3$ は、真のときと、0 との比べのときだけ
    let plain = |e: &Expr| matches!(e, Expr::Num(v) if *v != 0.0 && *v != 1.0);
    if !kind.starts_with("成り立つ") && own.iter().any(|(a, _, b)| plain(a) || plain(b)) {
        return None;
    }
    Some((kind, used.into_iter().collect()))
}

fn list(names: &BTreeSet<String>) -> String {
    names.iter().map(|x| format!("{0}₁, …, {0}ₙ", crate::expand::screen_name(x))).collect::<Vec<_>>().join("、")
}

/// $X$ が値 $x_i$ を確率 $p_i$ で取るときの、定義の式
pub(super) fn weighted(t: &str, sheet: &Sheet) -> Told {
    if !t.contains("@sum") || t.contains(['⇒', '∣', '∼']) || sheet.others.iter().any(|l| l.contains('∼')) {
        return None;
    }
    // 1 つの確率変数と、同じ文字の小文字
    let scan = crate::generic::Scan::new(t)?;
    let big: BTreeSet<String> = scan.names().into_iter().filter(|n| random(n)).collect();
    let [x] = big.iter().collect::<Vec<_>>()[..] else { return None };
    let small = x.to_lowercase();
    if sheet.params.contains_key(x) || sheet.params.contains_key(&small) || crate::expand::is_defined(x) || crate::expand::is_defined(&small) {
        return None;
    }
    // P(X=x_i) は p_i
    let mut text = t.to_string();
    for i in ["i", "j", "k"] {
        text = text.replace(&format!("@prob(@cases(1,{x}={small}_({i});0))"), &format!("p_({i})"));
    }
    let mut tree = Tree::default();
    let own = tree.links(&text)?;
    (!tree.nodes.is_empty()).then_some(())?;
    let first = tree.nodes.len();
    let found = std::cell::Cell::new(0);
    let fail = std::cell::Cell::new(false);
    let nodes = std::cell::RefCell::new(Vec::new());
    let turned = |e: &Expr| {
        e.rewrite(&|e| {
            let (i, _, body) = sum(e)?;
            let inside = weight(body, i, &small, x);
            if inside.is_none() {
                fail.set(true);
            }
            let mut nodes = nodes.borrow_mut();
            nodes.push(Node { head: Head::Mean, parts: vec![inside?], event: Vec::new(), given: Default::default() });
            found.set(found.get() + 1);
            Some(super::tree::point(first + nodes.len() - 1))
        })
    };
    let links: Vec<super::tree::Link> = own.iter().map(|(a, r, b)| (turned(a), *r, turned(b))).collect();
    if fail.get() || found.get() == 0 {
        return None;
    }
    tree.nodes.extend(nodes.into_inner());
    let mut conditions = Conditions::default();
    for l in sheet.others.iter().filter(|l| l.trim() != t) {
        let words = crate::generic::Scan::new(l).map(|s| s.names()).unwrap_or_default();
        if words.contains(x) {
            let keep = tree.clone();
            if conditions.add(l, &mut tree).is_none() {
                tree = keep;
            }
        }
    }
    let mut all = BTreeSet::new();
    for (a, _, b) in &links {
        tree.letters(a, &mut all);
        tree.letters(b, &mut all);
    }
    for (_, _, e) in &conditions.bound {
        tree.letters(e, &mut all);
    }
    let constants: BTreeSet<String> = all.iter().filter(|n| *n != x).cloned().collect();
    // 決めていない m は、平均のことかもしれない
    if constants.iter().any(|n| !letter(n) || crate::expand::is_defined(n) || sheet.params.contains_key(n)) {
        return None;
    }
    let mut notes = format!("。{x} は、値 {small}ᵢ を確率 pᵢ で取ると読みました");
    let mut bound = conditions.bound.clone();
    for n in ["m", "mu"] {
        if constants.contains(n) && !bound.iter().any(|b| b.0 == n) {
            tree.nodes.push(Node { head: Head::Mean, parts: vec![Expr::Var(x.clone())], event: Vec::new(), given: Default::default() });
            bound.push((n.into(), 1, super::tree::point(tree.nodes.len() - 1)));
            notes += &format!("。{} は {x} の平均と読みました", crate::expand::screen_name(n));
        }
    }
    conditions.bound = bound;
    let q = Question { tree, links, conditions, variables: BTreeSet::from([x.clone()]), constants, values: BTreeMap::new(), laws: BTreeMap::new(), sample: None, unread: false, who: format!("どの確率変数 {x} でも"), scope: String::new(), notes, data: None };
    Some((answer(&q)?, Vec::new()))
}

/// $g(x_i)p_i$ の $g(X)$
fn weight(body: &Expr, i: &str, small: &str, x: &str) -> Option<Expr> {
    let weighs = |e: &Expr| matches!(e, Expr::Index { name, index } if name == "p" && matches!(&**index, Expr::Var(k) if k == i));
    // 因子のうち、ちょうど 1 つが p_i
    fn factors(e: &Expr, out: &mut Vec<Expr>) {
        match e {
            Expr::Bin(BinOp::Mul, a, b) => {
                factors(a, out);
                factors(b, out);
            }
            e => out.push(e.clone()),
        }
    }
    let mut all = Vec::new();
    factors(body, &mut all);
    let (own, rest): (Vec<Expr>, Vec<Expr>) = all.into_iter().partition(|e| weighs(e));
    (own.len() == 1).then_some(())?;
    let out = rest.into_iter().reduce(product).unwrap_or(Expr::Num(1.0)).rewrite(&|e| match e {
        Expr::Index { name, index } if name == small && matches!(&**index, Expr::Var(k) if k == i) => Some(Expr::Var(x.into())),
        _ => None,
    });
    let bad = std::cell::Cell::new(false);
    walk(&out, &mut |e| bad.set(bad.get() || matches!(e, Expr::Index { .. }) || matches!(e, Expr::Var(n) if n == i)));
    (!bad.get()).then_some(out)
}
