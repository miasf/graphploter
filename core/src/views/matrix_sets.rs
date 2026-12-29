//! 行列の集合 {[[a, b], [0, a]] ∣ a, b ∈ ℝ} と、成分が 4 つ以上の点の集合（文書 26 の SN21・SN20）。
//!
//! - r×c の行列は、成分を行の順に並べた r·c 個の組とみなす。所属 `⟦1,2;0,1⟧∈G`・⊆・= は、その組の集合の判定
//! - 図は、動く成分の平面・空間に描く。動く文字がそのまま成分になっていれば、その成分だけで決まる（ほかの成分は、その文字の式）。
//!   そうでなければ、違う式の成分を全部並べる。どの成分が横・縦かは説明に出す
//! - 描く道は今までの集合の行。動く成分だけにした集合を、名前 1 つ `⟪…⟫`（[`super::setmath`]）で運ぶ
//! - 動く成分・点の成分が 4 つなら、次元を 4 にした表示の切り口で描く。次元が足りなければ、誤りでなく説明にする
//! - テストは `core/tests/set_of_sets.rs`

use super::set_of_sets::{bare, braced, conjuncts, name_of, outside, split, OPERATIONS};
use super::{Claim, Known, Row, Shaped};
use std::collections::BTreeMap;

use crate::diff;
use crate::groebner::Rat;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};
use crate::scene::{Layer, Role, Scene};

/// 引き受けた行の種類
const LABEL: &str = "行列の集合";
/// 運ぶ名前の頭（`⟪行列:…⟫`）
pub(super) const MARK: &str = "行列:";
/// 比べる 2 つの集合を運ぶ名前の頭（`⟪行列比べ:0⏎左⏎右⟫`。番号は、どちらの集合か）
pub(super) const PAIR: &str = "行列比べ:";

/// 行列の集合（成分を行の順に並べた組の集合）
#[derive(Debug, Clone)]
struct Matrices {
    rows: usize,
    cols: usize,
    set: SetE,
    /// 書いた形ごとの成分の式と条件（図の成分を選ぶため）。有限個を並べたものは要素ごと
    forms: Vec<Form>,
}

#[derive(Debug, Clone)]
struct Form {
    items: Vec<Expr>,
    cond: Formula,
    /// 動く文字
    moving: Vec<String>,
}

const COORDS: [&str; 4] = ["x", "y", "z", "w"];

// ---------------------------------------------------------------------------
// 文を見る
// ---------------------------------------------------------------------------

/// r×c の行列の全体 `ℝ^(2×2)`・`M_2(ℝ)`・`M_(2,3)(ℝ)` の大きさ
pub(crate) fn whole(text: &str) -> Option<(usize, usize)> {
    let t: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let sizes = |s: &str, at: char| -> Option<(usize, usize)> {
        let mut it = s.split(at).map(|v| v.parse::<usize>().ok().filter(|n| (1..=9).contains(n)));
        Some((it.next()??, it.next()??)).filter(|_| it.next().is_none())
    };
    if let Some(inner) = t.strip_prefix("ℝ^(").and_then(|r| r.strip_suffix(')')) {
        return sizes(inner, '×');
    }
    let inner = t.strip_prefix("M_")?.strip_suffix("(ℝ)")?;
    let inner = inner.strip_prefix('(').and_then(|r| r.strip_suffix(')')).unwrap_or(inner);
    sizes(inner, ',').or_else(|| inner.parse().ok().filter(|n| (1..=9).contains(n)).map(|n| (n, n)))
}

/// 行列の集合と決めた名前か
fn named(name: &str) -> bool {
    crate::expand::current_defs().views.get(name).is_some_and(|c| c.label == LABEL)
}

/// 式の中に行列の値の名前があるか
fn uses_matrix(text: &str) -> bool {
    let defs = crate::expand::current_defs();
    let toks = crate::parser::tokenize(text).unwrap_or_default();
    toks.iter().any(|t| matches!(&t.tok, crate::parser::Tok::Var(v) if matches!(defs.get(v), Some(crate::expand::Def::Value(Expr::Matrix { .. })))))
}

/// 文が、行列の集合か
fn is_matrices(text: &str) -> bool {
    let t = bare(text);
    let ops = split(t, |c| OPERATIONS.contains(&c));
    if ops.len() > 1 {
        return ops.iter().any(|o| is_matrices(o));
    }
    if name_of(t).is_some_and(|n| named(&n)) {
        return true;
    }
    let Some(inner) = braced(t) else { return false };
    match split(inner, |c| c == '∣').as_slice() {
        [list] => split(list, |c| c == ',').iter().all(|i| i.contains('⟦')),
        [head, cond] => {
            let shown = head.split_once('∈').map(|(_, s)| whole(s).is_some());
            // 行列の値 1 つの式（det ⟦…⟧ など数になる式は、読んだ後で外す）
            shown.unwrap_or(false) || head.contains('⟦') || uses_matrix(head) || name_of(head).is_some_and(|n| conjuncts(cond).iter().any(|c| c.split_once('∈').is_some_and(|(v, s)| v.trim() == n && whole(s).is_some())))
        }
        _ => false,
    }
}

fn maybe(text: &str) -> bool {
    text.contains('⟦') || text.contains('×') || text.contains("M_") || text.contains('⦃') || crate::expand::current_defs().views.iter().any(|c| c.label == LABEL)
}

// ---------------------------------------------------------------------------
// 読む
// ---------------------------------------------------------------------------

fn quoted(text: &str) -> String {
    text.replace('⦃', "{").replace('⦄', "}").trim().to_string()
}

/// 式を展開した行列（大きさと成分）
fn matrix(e: &Expr) -> Result<Option<(usize, usize, Vec<Expr>)>, String> {
    Ok(match (crate::expand::expand(e, &crate::expand::sliders())?, e) {
        (Expr::Matrix { rows, cols, items }, _) => Some((rows, cols, items.iter().map(tidy).collect())),
        // 1 列・1 行の行列は、展開すると組になる
        (Expr::Tuple(v), Expr::Matrix { rows, cols, .. }) if *rows == 1 || *cols == 1 => Some((*rows, *cols, v.iter().map(tidy).collect())),
        _ => None,
    })
}

/// 0・1 倍などを片付けた式
fn tidy(e: &Expr) -> Expr {
    match e {
        Expr::Neg(a) => match tidy(a) {
            Expr::Num(v) => Expr::Num(if v == 0.0 { 0.0 } else { -v }),
            Expr::Neg(a) => *a,
            a => Expr::Neg(Box::new(a)),
        },
        Expr::Bin(BinOp::Add, a, b) => match (tidy(a), tidy(b)) {
            (a, Expr::Neg(b)) => diff::sub(a, *b),
            (a, b) => diff::add(a, b),
        },
        Expr::Bin(BinOp::Sub, a, b) => match (tidy(a), tidy(b)) {
            (a, Expr::Neg(b)) => diff::add(a, *b),
            (Expr::Num(z), b) if z == 0.0 => tidy(&Expr::Neg(Box::new(b))),
            (a, b) => diff::sub(a, b),
        },
        Expr::Bin(BinOp::Mul, a, b) => match (tidy(a), tidy(b)) {
            (Expr::Num(m), a) | (a, Expr::Num(m)) if m == -1.0 => tidy(&Expr::Neg(Box::new(a))),
            (a, b) => diff::mul(a, b),
        },
        Expr::Bin(BinOp::Div, a, b) => diff::div(tidy(a), tidy(b)),
        e => e.clone(),
    }
}

/// 有理数の係数の多項式（文字ごとの次数 → 係数）
type Poly = BTreeMap<BTreeMap<String, u32>, Rat>;

fn poly(e: &Expr) -> Option<Poly> {
    let constant = |q: Rat| if q.is_zero() { Poly::new() } else { Poly::from([(BTreeMap::new(), q)]) };
    let sum = |a: Poly, b: &Poly, by: &Rat| -> Option<Poly> {
        let mut out = a;
        for (m, q) in b {
            let v = q.mul(by)?;
            let v = match out.get(m) {
                Some(o) => o.add(&v)?,
                None => v,
            };
            if v.is_zero() { out.remove(m) } else { out.insert(m.clone(), v) };
        }
        Some(out)
    };
    let times = |a: &Poly, b: &Poly| -> Option<Poly> {
        let mut out = Poly::new();
        for (m, p) in a {
            let mut part = Poly::new();
            for (n, q) in b {
                let mut k = m.clone();
                n.iter().for_each(|(v, d)| *k.entry(v.clone()).or_default() += d);
                part.insert(k, p.mul(q)?);
            }
            out = sum(out, &part, &Rat::one())?;
        }
        Some(out)
    };
    Some(match e {
        Expr::Num(v) => constant(Rat::from_f64(*v)?),
        Expr::Var(v) => Poly::from([(BTreeMap::from([(v.clone(), 1)]), Rat::one())]),
        Expr::Neg(a) => sum(Poly::new(), &poly(a)?, &Rat::one().neg())?,
        Expr::Bin(BinOp::Add, a, b) => sum(poly(a)?, &poly(b)?, &Rat::one())?,
        Expr::Bin(BinOp::Sub, a, b) => sum(poly(a)?, &poly(b)?, &Rat::one().neg())?,
        Expr::Bin(BinOp::Mul, a, b) => times(&poly(a)?, &poly(b)?)?,
        Expr::Bin(BinOp::Div, a, b) => match &**b {
            Expr::Num(d) if *d != 0.0 => times(&poly(a)?, &constant(Rat::one().div(&Rat::from_f64(*d)?)?))?,
            _ => return None,
        },
        Expr::Bin(BinOp::Pow, a, k) => match &**k {
            Expr::Num(k) if k.fract() == 0.0 && (0.0..=12.0).contains(k) => {
                let a = poly(a)?;
                (0..*k as usize).try_fold(constant(Rat::one()), |p, _| times(&p, &a))?
            }
            _ => return None,
        },
        _ => return None,
    })
}

/// 成分ごとの等式から、いつも成り立つものと、定数倍で同じものを省く（MᵀM = I の a² + b² = 1 が 2 本・0 = 0 が 2 本）
fn distinct(eqs: Vec<(Expr, Expr)>) -> Vec<Formula> {
    let mut seen: Vec<Poly> = Vec::new();
    let mut out = Vec::new();
    for (a, b) in eqs {
        if let Some(p) = poly(&diff::sub(a.clone(), b.clone())) {
            let Some(lead) = p.values().next().cloned() else { continue };
            let scaled: Option<Poly> = p.iter().map(|(m, q)| Some((m.clone(), q.div(&lead)?))).collect();
            if let Some(p) = scaled {
                if seen.contains(&p) {
                    continue;
                }
                seen.push(p);
            }
        }
        out.push(chain(a, Rel::Eq, b));
    }
    out
}

/// 行列の集合の文を読む。行列でなければ None
fn read(text: &str, depth: usize) -> Result<Option<Matrices>, String> {
    if depth > 32 {
        return Err("集合の定義が、自分自身を使っています".into());
    }
    let t = bare(text);
    for signs in [&['∪', '∖', '△'][..], &['∩'][..]] {
        let Some((k, c)) = outside(t, |c| signs.contains(&c)).last().copied() else { continue };
        let (Some(a), Some(b)) = (read(&t[..k], depth + 1)?, read(&t[k + c.len_utf8()..], depth + 1)?) else { return Ok(None) };
        same_size(&a, &b)?;
        let (x, y) = (Box::new(a.set), Box::new(b.set));
        let set = match c {
            '∪' => SetE::Union(x, y),
            '∖' => SetE::Diff(x, y),
            '△' => SetE::SymDiff(x, y),
            _ => SetE::Inter(x, y),
        };
        return Ok(Some(Matrices { set, forms: a.forms.into_iter().chain(b.forms).collect(), ..a }));
    }
    if let Some(name) = name_of(t) {
        let defs = crate::expand::current_defs();
        let Some(claim) = defs.views.get(&name).filter(|c| c.label == LABEL) else { return Ok(None) };
        crate::expand::note_used(claim.name());
        super::note_sliders(&claim.line, &crate::expand::sliders());
        return read(claim.line.split_once('=').map_or("", |s| s.1), depth + 1);
    }
    let Some(inner) = braced(t) else { return Ok(None) };
    let names = crate::expand::names();
    let parse = |s: &str| crate::parser::parse_with(s, &names).map_err(|e| format!("「{}」を読めません: {e}", quoted(s)));
    match split(inner, |c| c == '∣').as_slice() {
        [list] => {
            let mut size = None;
            let mut forms = Vec::new();
            for i in split(list, |c| c == ',') {
                let Some((r, c, items)) = matrix(&parse(i)?)? else { return Ok(None) };
                if size.is_some_and(|s| s != (r, c)) {
                    return Err("大きさの違う行列は、1 つの集合に並べられません".into());
                }
                size = Some((r, c));
                forms.push(Form { items, cond: Formula::True, moving: Vec::new() });
            }
            let Some((rows, cols)) = size else { return Ok(None) };
            let set = SetE::Finite(forms.iter().map(|f| crate::logic::tuple_of(f.items.clone())).collect());
            Ok(Some(Matrices { rows, cols, set, forms }))
        }
        [head, cond] => builder(head, cond, &parse),
        _ => Ok(None),
    }
}

fn same_size(a: &Matrices, b: &Matrices) -> Result<(), String> {
    if (a.rows, a.cols) == (b.rows, b.cols) {
        return Ok(());
    }
    Err(format!("行列の大きさが違います（{}×{} と {}×{}）", a.rows, a.cols, b.rows, b.cols))
}

/// {行列 ∣ 条件}・{M = 行列 ∣ 条件}・{M ∈ ℝ^(2×2) ∣ 条件}
fn builder(head: &str, cond: &str, parse: &dyn Fn(&str) -> Result<Expr, String>) -> Result<Option<Matrices>, String> {
    let mut conds: Vec<String> = conjuncts(cond).into_iter().map(String::from).collect();
    let mut head = head.trim().to_string();
    if let [(k, '∈')] = outside(&head, |c| c == '∈').as_slice() {
        conds.insert(0, head.clone());
        head = head[..*k].trim().to_string();
    }
    let sliders = crate::expand::sliders();
    let mut name = None;
    let mut found = None;
    if let [(k, _)] = outside(&head, |c| c == '=').as_slice() {
        name = name_of(&head[..*k]);
        head = head[k + 1..].trim().to_string();
    } else if let Some(n) = name_of(&head) {
        // 成分の文字は、書けない名前で作る
        if let Some(at) = conds.iter().position(|c| c.split_once('∈').is_some_and(|(v, s)| name_of(v).as_ref() == Some(&n) && whole(s).is_some())) {
            let (r, c) = conds[at].split_once('∈').and_then(|(_, s)| whole(s)).unwrap_or((1, 1));
            conds.remove(at);
            found = Some((r, c, (0..r * c).map(|k| Expr::Var(entry(n.as_str(), k / c, k % c))).collect::<Vec<_>>()));
            name = Some(n);
        }
    }
    let own = found.is_some();
    // 平面・空間の点 x を動かす像 {Ax ∣ x ∈ ℝ²} は、点の集合（文書 30 の NX2）
    if found.is_none() {
        let cond = crate::parser::parse_formula(&conds.join(","), &crate::expand::names());
        if cond.is_ok_and(|c| parse(&head).is_ok_and(|e| super::point_letters::uses_point(&e, &c))) {
            return Ok(None);
        }
    }
    let Some((rows, cols, items)) = (match found {
        Some(f) => Some(f),
        None => match matrix(&parse(&head)?) {
            // 番号の累乗 {Mᵏ ∣ k ∈ {0, 1, 2, 3}} は、番号を入れて並べる。行列にならない式（Mᵏ(1, 0) など）は今までの道
            Err(e) => match listed(&parse(&head)?, &conds)? {
                // Aᵏ⟦3; 1⟧ は点（文書 33 の TI10）
                None if head.contains('⟦') && !vector_at_one(&parse(&head)?) => return Err(e),
                found => return Ok(found),
            },
            Ok(m) => m,
        },
    }) else {
        return Ok(None);
    };
    let text = conds.join(" ∧ ");
    let formula = if conds.is_empty() {
        Formula::True
    } else {
        // a,b∈ℝ のカンマの並びは、分けた形に戻して読む
        let joined = conds.iter().map(|c| c.as_str()).collect::<Vec<_>>().join(",");
        crate::parser::parse_formula(&joined, &crate::expand::names()).map_err(|e| format!("条件「{}」を読めません: {e}", quoted(&text)))?
    };
    // 条件の中の M は、行列の値
    let value = Expr::Matrix { rows, cols, items: items.clone() };
    let formula = match &name {
        Some(n) => crate::logic::substitute(&formula, &|v: &str| (v == n).then(|| value.clone())),
        None => formula,
    };
    let formula = opened(&formula)?;
    // 動く文字: 条件が宣言した文字と、文字だけの成分で条件に出てくるもの（文書 26 の D9）と、スライダーでない文字
    let known = |e: &Expr| crate::expand::expand(e, &sliders).is_ok_and(|e| crate::eval::Program::compile_with(&e, &[], &sliders).is_ok());
    let mut moving = Vec::new();
    crate::bound::declared(&formula, &known, &mut moving);
    let mut seen = Vec::new();
    items.iter().for_each(|e| e.collect_vars(&mut seen));
    let mut used = Vec::new();
    formula.collect_vars(&mut used);
    let plain = items.iter().all(|e| matches!(e, Expr::Var(_)) || known(e));
    moving.retain(|v| seen.contains(v) || used.contains(v));
    for v in &seen {
        if !moving.contains(v) && (!sliders.contains_key(v) || (plain && items.contains(&Expr::Var(v.clone())) && used.contains(v) && !own)) {
            moving.push(v.clone());
        }
    }
    moving.sort();
    moving.dedup();
    let set = SetE::Builder { point: crate::logic::tuple_of(items.clone()), cond: Box::new(formula.clone()) };
    Ok(Some(Matrices { rows, cols, set, forms: vec![Form { items, cond: formula, moving }] }))
}

/// 決まっていない文字に 1 を入れると、縦か横のベクトルになる式か
fn vector_at_one(head: &Expr) -> bool {
    let sliders = crate::expand::sliders();
    let defs = crate::expand::current_defs();
    let at = head.substitute(&|n: &str| (!sliders.contains_key(n) && defs.get(n).is_none() && defs.seq(n).is_none()).then_some(Expr::Num(1.0)));
    match crate::expand::expand(&at, &sliders) {
        Ok(Expr::Tuple(_)) => true,
        Ok(Expr::Matrix { rows, cols, .. }) => rows == 1 || cols == 1,
        _ => false,
    }
}

/// 文字 1 つが有限個の値を動く {式 ∣ k ∈ S} の、行列の並び
fn listed(head: &Expr, conds: &[String]) -> Result<Option<Matrices>, String> {
    let sliders = crate::expand::sliders();
    let Ok(cond) = crate::parser::parse_formula(&conds.join(","), &crate::expand::names()) else { return Ok(None) };
    let known = |e: &Expr| crate::expand::expand(e, &sliders).is_ok_and(|e| crate::eval::Program::compile_with(&e, &[], &sliders).is_ok());
    let mut names = Vec::new();
    crate::bound::declared(&cond, &known, &mut names);
    names.dedup();
    let [k] = names.as_slice() else { return Ok(None) };
    let over = SetE::Builder { point: Expr::Var(k.clone()), cond: Box::new(cond) };
    let Some(values) = super::set_of_sets::finite_values(&over) else { return Ok(None) };
    let mut forms = Vec::new();
    let mut size = None;
    for v in &values {
        let Ok(Some((r, c, items))) = matrix(&head.substitute(&|n: &str| (n == k).then(|| v.clone()))) else { return Ok(None) };
        size = Some((r, c));
        forms.push(Form { items, cond: Formula::True, moving: Vec::new() });
    }
    Ok(size.map(|(rows, cols)| Matrices { rows, cols, set: SetE::Finite(forms.iter().map(|f| crate::logic::tuple_of(f.items.clone())).collect()), forms }))
}

/// 全体から選ぶ行列 M の (i, j) 成分の名前
fn entry(name: &str, i: usize, j: usize) -> String {
    format!("{name}{}{}", i + 1, j + 1)
}

/// 条件の中の行列の等式を、成分ごとの等式に開き、行列の値の式（det・tr など）を計算する
fn opened(f: &Formula) -> Result<Formula, String> {
    let all = |v: &[Formula]| v.iter().map(opened).collect::<Result<Vec<_>, _>>();
    let one = |g: &Formula| opened(g).map(Box::new);
    Ok(match f {
        Formula::And(v) => Formula::And(all(v)?),
        Formula::Or(v) => Formula::Or(all(v)?),
        Formula::Not(g) => Formula::Not(one(g)?),
        Formula::Implies(a, b) => Formula::Implies(one(a)?, one(b)?),
        Formula::Iff(a, b) => Formula::Iff(one(a)?, one(b)?),
        Formula::Ne(a, b) => match pair(a, b)? {
            Some(eqs) => Formula::Not(Box::new(Formula::And(eqs))),
            None => f.clone(),
        },
        Formula::Chain(c) if c.exprs.iter().any(has_matrix) => {
            let mut out = Vec::new();
            for (k, r) in c.rels.iter().enumerate() {
                match pair(&c.exprs[k], &c.exprs[k + 1])? {
                    Some(eqs) if *r == Rel::Eq => out.extend(eqs),
                    Some(_) => return Err("行列どうしの大小は比べられません（= だけが使えます）".into()),
                    None => {
                        let value = |e: &Expr| crate::expand::expand(e, &crate::expand::sliders());
                        out.push(chain(value(&c.exprs[k])?, *r, value(&c.exprs[k + 1])?));
                    }
                }
            }
            Formula::And(out)
        }
        f => f.clone(),
    })
}

fn chain(a: Expr, r: Rel, b: Expr) -> Formula {
    Formula::Chain(Chain { exprs: vec![a, b], rels: vec![r], pos: vec![0, 0] })
}

fn has_matrix(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|x: &Expr| {
        found.set(found.get() || matches!(x, Expr::Matrix { .. }));
        None
    });
    found.get()
}

/// 行列どうし（片方は単位行列 I・E、零行列の 0 でもよい）の等式の、成分ごとの等式。どちらも行列でなければ None
fn pair(a: &Expr, b: &Expr) -> Result<Option<Vec<Formula>>, String> {
    let size = |e: &Expr| if has_matrix(e) { matrix(e) } else { Ok(None) };
    let (x, y) = (size(a)?, size(b)?);
    let ((r, c, x), other) = match (x, y) {
        (None, None) => return Ok(None),
        (Some(x), None) => (x, b),
        (None, Some(y)) => (y, a),
        (Some(x), Some(y)) => {
            if (x.0, x.1) != (y.0, y.1) {
                return Err(format!("行列の大きさが違います（{}×{} と {}×{}）", x.0, x.1, y.0, y.1));
            }
            return Ok(Some(distinct(x.2.into_iter().zip(y.2).collect())));
        }
    };
    let free = |n: &str| crate::expand::current_defs().get(n).is_none() && !crate::expand::sliders().contains_key(n);
    let want: Vec<Expr> = match other {
        Expr::Var(n) if matches!(n.as_str(), "I" | "E") && free(n) && r == c => (0..r * c).map(|k| Expr::Num(if k / c == k % c { 1.0 } else { 0.0 })).collect(),
        Expr::Num(v) if *v == 0.0 => vec![Expr::Num(0.0); r * c],
        e => match matrix(e)? {
            Some((p, q, items)) if (p, q) == (r, c) => items,
            _ => return Err(format!("{r}×{c} の行列と、行列でないもの（か大きさの違う行列）は比べられません")),
        },
    };
    Ok(Some(distinct(x.into_iter().zip(want).collect())))
}

// ---------------------------------------------------------------------------
// 図の成分を選ぶ
// ---------------------------------------------------------------------------

/// 図にする、動く成分だけの集合
struct Reduced {
    set: SetE,
    /// 横・縦・高さにした成分の番号（行の順）
    shown: Vec<usize>,
    /// 式の文つきの説明
    note: String,
}

/// 式の文（文字と数だけ。ほかは「式」）
fn expr_text(e: &Expr) -> String {
    match e {
        Expr::Var(v) => v.clone(),
        Expr::Num(v) => super::table::number_text(*v),
        Expr::Neg(a) => format!("−{}", expr_text(a)),
        Expr::Bin(op, a, b) => {
            let group = |x: &Expr| if matches!(x, Expr::Bin(BinOp::Add | BinOp::Sub, ..) | Expr::Neg(_)) { format!("({})", expr_text(x)) } else { expr_text(x) };
            match op {
                BinOp::Add => format!("{} + {}", expr_text(a), expr_text(b)),
                BinOp::Sub => format!("{} − {}", expr_text(a), group(b)),
                BinOp::Mul => format!("{}{}", group(a), group(b)),
                BinOp::Div => format!("{}/{}", group(a), group(b)),
                _ => "式".into(),
            }
        }
        Expr::Call(f, v) if v.len() == 1 => format!("{} {}", format!("{f:?}").to_lowercase(), expr_text(&v[0])),
        _ => "式".into(),
    }
}

/// 符号を除いて同じ式か
fn alike(a: &Expr, b: &Expr) -> bool {
    let strip = |e: &Expr| if let Expr::Neg(a) = e { (**a).clone() } else { e.clone() };
    strip(a) == strip(b)
}

impl Matrices {
    fn place(&self, k: usize) -> String {
        if self.cols == 1 || self.rows == 1 { format!("第 {} 成分", k + 1) } else { format!("({}, {}) 成分", k / self.cols + 1, k % self.cols + 1) }
    }

    fn reduced(&self) -> Reduced {
        let n = self.rows * self.cols;
        let axes = ["横", "縦", "高さ", "4 つ目"];
        let say = |shown: &[usize], items: Option<&Form>| {
            let one = |(k, at): (usize, &usize)| {
                let text = items.map_or(String::new(), |f| format!(" {}", expr_text(&f.items[*at])));
                format!("{}が {}{text}", axes.get(k).copied().unwrap_or("次"), self.place(*at))
            };
            shown.iter().enumerate().map(one).collect::<Vec<_>>().join("、")
        };
        // ベクトル（1 列・1 行）は、動かない成分も座標のまま
        if (self.rows == 1 || self.cols == 1) && n <= 4 {
            return Reduced { set: self.set.clone(), shown: (0..n).collect(), note: String::new() };
        }
        if let ([form], SetE::Builder { .. }) = (self.forms.as_slice(), &self.set) {
            let moves = |e: &Expr| form.moving.iter().any(|v| e.uses_var(v));
            let bare: Vec<usize> = (0..n).filter(|k| matches!(&form.items[*k], Expr::Var(v) if form.moving.contains(v)) && !form.items[..*k].contains(&form.items[*k])).collect();
            let covered = form.moving.iter().all(|v| bare.iter().any(|k| form.items[*k] == Expr::Var(v.clone())));
            let shown = if covered {
                bare
            } else {
                let mut kept: Vec<usize> = Vec::new();
                for k in (0..n).filter(|k| moves(&form.items[*k])) {
                    match kept.iter().position(|j| alike(&form.items[*j], &form.items[k])) {
                        // −sin t より sin t を選ぶ
                        Some(j) if matches!(form.items[kept[j]], Expr::Neg(_)) && !matches!(form.items[k], Expr::Neg(_)) => kept[j] = k,
                        Some(_) => {}
                        None => kept.push(k),
                    }
                }
                kept.sort_unstable();
                kept
            };
            let point: Vec<Expr> = shown.iter().map(|k| form.items[*k].clone()).collect();
            let rest: Vec<String> = (0..n).filter(|k| !shown.contains(k) && moves(&form.items[*k])).map(|k| format!("{}は {}", self.place(k), expr_text(&form.items[k]))).collect();
            let mut note = say(&shown, Some(form));
            if !rest.is_empty() {
                note.push_str(&format!("（{}）", rest.join("、")));
            }
            let set = if covered && (1..=4).contains(&shown.len()) {
                // 動く文字を座標の名前に替えれば、平面・空間の集合の書き方
                let to = |v: &str| point.iter().position(|e| *e == Expr::Var(v.into())).map(|k| Expr::Var(COORDS[k].into()));
                let coords = (0..point.len()).map(|k| Expr::Var(COORDS[k].into())).collect();
                SetE::Builder { point: crate::logic::tuple_of(coords), cond: Box::new(crate::logic::substitute(&form.cond, &to)) }
            } else if shown.is_empty() {
                SetE::Builder { point: form.items[0].clone(), cond: Box::new(form.cond.clone()) }
            } else {
                SetE::Builder { point: crate::logic::tuple_of(point), cond: Box::new(form.cond.clone()) }
            };
            return Reduced { set, shown, note };
        }
        // 並べた行列・演算: どれかで動くか、値の違う成分
        let first = &self.forms[0];
        let steady = |k: usize| self.forms.iter().all(|f| f.items[k] == first.items[k] && !f.moving.iter().any(|v| f.items[k].uses_var(v)));
        let mut shown: Vec<usize> = (0..n).filter(|k| !steady(*k)).collect();
        // いつも同じ値の成分は 1 つに
        let twin = |a: usize, b: usize| self.forms.iter().all(|f| f.items[a] == f.items[b]);
        // 並べた行列では、いつも符号だけ違う成分も
        let listed = matches!(self.set, SetE::Finite(_));
        let opposite = |a: usize, b: usize| listed && self.forms.iter().all(|f| tidy(&Expr::Neg(Box::new(f.items[a].clone()))) == f.items[b]);
        let mut kept: Vec<usize> = Vec::new();
        for k in shown {
            if !kept.iter().any(|j| twin(*j, k) || opposite(*j, k)) {
                kept.push(k);
            }
        }
        shown = kept;
        let note = say(&shown, None);
        let set = if let SetE::Finite(_) = &self.set {
            let pick = |f: &Form| if shown.is_empty() { f.items[0].clone() } else { crate::logic::tuple_of(shown.iter().map(|k| f.items[*k].clone()).collect()) };
            SetE::Finite(self.forms.iter().map(pick).collect())
        } else {
            let at = |k: usize| shown.iter().position(|j| *j == k || twin(*j, k)).filter(|j| *j < 4).map_or_else(|| first.items[k].clone(), |j| Expr::Var(COORDS[j].into()));
            let full = crate::logic::tuple_of((0..n).map(at).collect());
            let coords = (0..shown.len().min(4)).map(|k| Expr::Var(COORDS[k].into())).collect();
            SetE::Builder { point: crate::logic::tuple_of(coords), cond: Box::new(Formula::In(full, self.set.clone())) }
        };
        Reduced { set, shown, note }
    }
}

/// 名前 `⟪行列:…⟫` の中身の集合（[`super::setmath`] の計算から）
pub(super) fn plane(text: &str) -> Result<SetE, String> {
    let m = read(text, 0)?.ok_or("行列の集合の書き方が読めません")?;
    Ok(m.reduced().set)
}

/// 名前 `⟪行列比べ:0⏎左⏎右⟫` の中身: どちらかで動く成分だけにした、左か右の集合
pub(super) fn side(text: &str) -> Result<SetE, String> {
    let bad = "行列の集合の書き方が読めません";
    let parts: Vec<&str> = text.split(CUT).collect();
    let [which, left, right] = parts.as_slice() else { return Err(bad.into()) };
    let (a, b) = (read(left, 0)?.ok_or(bad)?, read(right, 0)?.ok_or(bad)?);
    let set = if *which == "0" { a.set.clone() } else { b.set.clone() };
    let both = Matrices { set: SetE::Union(Box::new(set.clone()), Box::new(set)), forms: a.forms.into_iter().chain(b.forms).collect(), ..b };
    Ok(both.reduced().set)
}

/// 運ぶ名前の中の区切り
const CUT: char = '\u{1}';

// ---------------------------------------------------------------------------
// 行
// ---------------------------------------------------------------------------

const RELATIONS: [char; 13] = ['∈', '∉', '⊆', '⊂', '⊊', '⊇', '⊃', '⊋', '⊄', '⊈', '=', '≠', '∋'];

/// 定義の行 `G=…`
fn definition(line: &str) -> Option<(String, &str)> {
    let (left, right) = line.split_once('=')?;
    let name = name_of(left)?;
    let right = right.trim();
    (crate::expand::definable(&name) && outside(right, |c| RELATIONS.contains(&c)).is_empty()).then_some((name, right))
}

pub fn row(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    let named_only = !text.contains(['⦃', '⟦', '×', '=']);
    if let Some(open) = named_only.then(|| wide_names(text)).flatten() {
        return tall(row, text, None, &open);
    }
    if !maybe(text) {
        return point_of(row, text).map_or(Ok(Shaped::No), |(set, k)| point_set(row, text, set, k));
    }
    let relations = outside(text, |c| RELATIONS.contains(&c) || "<>≤≥∧∨¬⇒⇔,;∣".contains(c));
    let twice = |name: &str, right: &str| crate::expand::current_defs().views.get(name).is_some_and(|c| c.label == LABEL && c.line != text) && name_of(right).is_some();
    let right = match definition(text).filter(|(n, r)| !row.params.contains_key(n) && !twice(n, r)) {
        Some((_, right)) => right,
        None if relations.is_empty() => text,
        None => match point_of(row, text) {
            Some((set, k)) => return point_set(row, text, set, k),
            None => return claimed(row, text, &relations),
        },
    };
    if !is_matrices(right) {
        let name = if relations.is_empty() { None } else { definition(text).map(|d| d.0) };
        return tall(row, text, name.as_deref(), right);
    }
    let Some(m) = read(right, 0)? else { return Ok(Shaped::No) };
    let r = m.reduced();
    crate::views::note_sliders(right, row.params);
    let what = if m.cols == 1 || m.rows == 1 { format!("成分 {} 個のベクトルの集合", m.rows * m.cols) } else { format!("{}×{} の行列の集合", m.rows, m.cols) };
    let need = r.shown.len();
    if need == 0 {
        let mut s = Scene::new(format!("{what}（動く成分が無いので、図にはしません）"));
        s.note("行列 ∈ 集合 の真偽は調べられます");
        return Ok(Shaped::Scene(s));
    }
    if need > row.space.dims || need > 4 {
        let how = if need == 4 { "。次元を 4 にしてください（切り口を描けます）" } else { "。点の図にはできません" };
        let mut s = Scene::new(format!("{what}（動く成分が {need} 個{how}）"));
        s.note("行列 ∈ 集合 の真偽は調べられます");
        return Ok(Shaped::Scene(s));
    }
    let note = if r.note.is_empty() { what } else { format!("{what}: {}", r.note) };
    let flat = if row.flat && need == 3 { "。2D 表示では、高さが 0 の切り口" } else { "" };
    let hidden = super::setmath::carried(&format!("{MARK}{right}"));
    let new = Row { source: &hidden, params: row.params, space: row.space, view: row.view, flat: row.flat, coarse: row.coarse, draw: row.draw, settings: row.settings };
    let note = format!("{note}{flat}");
    if need == 4 {
        crate::expand::add_note(&note);
        return raised(row, &r.set, &hidden);
    }
    Ok(match super::lines::read_row(&new, true)? {
        Shaped::Scene(mut s) => {
            s.note(note);
            Shaped::Scene(s)
        }
        _ => {
            crate::expand::add_note(&note);
            Shaped::Rewrite(hidden)
        }
    })
}

/// 主張の行 `⟦1,2;0,1⟧∈G`・`G⊆H`・`G=H`
fn claimed(row: &Row, text: &str, relations: &[(usize, char)]) -> Result<Shaped, String> {
    let [(k, c)] = relations else { return Ok(Shaped::No) };
    let (left, right) = (text[..*k].trim(), text[k + c.len_utf8()..].trim());
    if matches!(c, '∈' | '∉') {
        if !is_matrices(right) {
            return Ok(Shaped::No);
        }
        let Some(m) = read(right, 0)? else { return Ok(Shaped::No) };
        let e = crate::parser::parse_with(left, &crate::expand::names()).map_err(|e| e.to_string())?;
        let Some((r, q, items)) = matrix(&e)? else {
            return Err(format!("{} は {}×{} の行列の集合なので、∈ の左は行列で書いてください", quoted(right), m.rows, m.cols));
        };
        if (r, q) != (m.rows, m.cols) {
            let why = format!("成り立たない（偽）: 左は {r}×{q}、右は {}×{} の行列の集合です", m.rows, m.cols);
            return Ok(Shaped::Scene(Scene::new(if *c == '∈' { why } else { "成り立つ（真）".into() })));
        }
        let member = Formula::In(crate::logic::tuple_of(items), m.set);
        let member = if *c == '∈' { member } else { Formula::Not(Box::new(member)) };
        crate::equation::constant_membership(&member, row.params, row.space).unwrap_or_else(|| Err("∈ の左の行列の値が決まりません".into()))?;
        return Ok(Shaped::Scene(Scene::new(crate::expand::kind_label().unwrap_or_default())));
    }
    if !(is_matrices(left) && is_matrices(right)) || *c == '∋' {
        return Ok(Shaped::No);
    }
    let (Some(a), Some(b)) = (read(left, 0)?, read(right, 0)?) else { return Ok(Shaped::No) };
    same_size(&a, &b)?;
    // どちらかで動く成分だけを、今までの包含の主張で比べる（ほかの成分は同じ定数）
    let part = |k: usize| super::setmath::carried(&format!("{PAIR}{k}{CUT}{left}{CUT}{right}"));
    Ok(Shaped::Rewrite(format!("{}{c}{}", part(0), part(1))))
}

/// 有限個の点の集合の、数え上げの上限（直積は因子の積。重なりは数えない）。有限と決まらない集合は None
fn finite_count(set: &SetE, depth: usize) -> Option<f64> {
    let go = |s: &SetE| finite_count(s, depth + 1);
    match set {
        _ if depth > 32 => None,
        SetE::Finite(v) => Some(v.len() as f64),
        SetE::Named(n) => go(&crate::expand::set_def(n)?),
        SetE::Product(v) => v.iter().map(go).product(),
        SetE::Union(a, b) | SetE::SymDiff(a, b) => Some(go(a)? + go(b)?),
        SetE::Inter(a, b) => Some(go(a)?.min(go(b)?)),
        SetE::Diff(a, b) => go(b).and(go(a)),
        SetE::Builder { point, cond } => match &**cond {
            Formula::In(p, s) if p == point => go(s),
            _ => None,
        },
        _ => None,
    }
}

/// 有限個の点の集合の点（重なりは 1 つに）。値の決まらない成分があれば None
fn finite_points(set: &SetE, depth: usize) -> Option<Vec<Vec<f64>>> {
    let go = |s: &SetE| finite_points(s, depth + 1);
    let mut out = match set {
        _ if depth > 32 => return None,
        SetE::Finite(_) => super::setmath::points(set)?.into_iter().map(|p| p.iter().map(|v| v.v).collect()).collect(),
        SetE::Named(n) => go(&crate::expand::set_def(n)?)?,
        SetE::Product(v) => {
            let mut all: Vec<Vec<f64>> = vec![Vec::new()];
            for part in v {
                let part = go(part)?;
                all = all.iter().flat_map(|a| part.iter().map(move |b| [a.as_slice(), b].concat())).collect();
            }
            all
        }
        SetE::Union(a, b) => [go(a)?, go(b)?].concat(),
        SetE::SymDiff(a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            a.iter().filter(|p| !b.contains(p)).chain(b.iter().filter(|p| !a.contains(p))).cloned().collect()
        }
        SetE::Inter(a, b) => {
            let b = go(b)?;
            go(a)?.into_iter().filter(|p| b.contains(p)).collect()
        }
        SetE::Diff(a, b) => {
            let b = go(b)?;
            go(a)?.into_iter().filter(|p| !b.contains(p)).collect()
        }
        SetE::Builder { point, cond } => match &**cond {
            Formula::In(p, s) if p == point => go(s)?,
            _ => return None,
        },
        _ => return None,
    };
    let mut seen = std::collections::HashSet::new();
    out.retain(|p: &Vec<f64>| seen.insert(p.iter().map(|v| (v + 0.0).to_bits()).collect::<Vec<_>>()));
    Some(out)
}

/// 集合の名前と演算だけの行 `A`・`A∪B` で、成分が 4 個以上の点の集合なら、名前を定義の右辺に開いた文
fn wide_names(text: &str) -> Option<String> {
    let t = bare(text);
    let parts = split(t, |c| OPERATIONS.contains(&c));
    if !parts.iter().all(|p| name_of(bare(p)).is_some()) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let lines = defs.views.lines();
    // 直積の定義 A=(⦃…⦄×…) は「数直線の集合」の機能が引き受けるので、定義の表でなく行の文から
    fn open(name: &str, lines: &[&str], depth: usize) -> Option<String> {
        let right = lines.iter().find_map(|l| l.split_once('=').filter(|(n, _)| name_of(n).is_some_and(|n| n == name)).map(|p| p.1.trim()))?;
        let inner = bare(right);
        Some(format!("({})", if depth < 8 { name_of(inner).and_then(|n| open(&n, lines, depth + 1)).unwrap_or_else(|| right.into()) } else { right.into() }))
    }
    let mut out = String::new();
    let mut from = 0;
    for p in &parts {
        let at = p.as_ptr() as usize - t.as_ptr() as usize;
        out.push_str(&t[from..at]);
        out.push_str(&open(&name_of(bare(p))?, &lines, 0)?);
        from = at + p.len();
    }
    out.push_str(&t[from..]);
    let set = crate::parser::parse_set(&out, &crate::expand::names()).map(super::point_letters::open).ok()?;
    let wide = crate::logic::arity(&set, &crate::expand::set_def).is_ok_and(|k| k >= 4);
    if wide {
        parts.iter().filter_map(|p| name_of(bare(p))).for_each(|n| crate::expand::note_used(&n));
    }
    wide.then_some(out)
}

/// 成分が 4 個以上の点の集合を、その次元の表示で描く: 点の並びは影、条件の集合は、座標の組がその集合に入るという条件（切り口）、像はそのまま
fn raised(row: &Row, set: &SetE, text: &str) -> Result<Shaped, String> {
    let k = crate::logic::arity(set, &crate::expand::set_def)?;
    let count = finite_count(set, 0);
    if let Some(n) = count.filter(|n| *n > crate::basis::MAX_POINTS as f64) {
        return Err(crate::basis::too_many(n));
    }
    if matches!(set, SetE::Finite(_)) || count.is_some() {
        let points = finite_points(set, 0).ok_or("要素の値が決まりません")?;
        let mut s = Scene::new(format!("有限集合（{} 個。{k} 次元の点の射影）", points.len()));
        let at: Vec<_> = points.iter().map(|p| row.place(p)).collect();
        s.point(Layer::new(Role::Main, &at));
        return Ok(Shaped::Scene(s));
    }
    // 頭が文字だけの組でない像 {(cos s, sin s, …) ∣ …} は、今までの像の道
    fn image(s: &SetE, depth: usize) -> bool {
        match s {
            SetE::Builder { point, .. } => crate::bound::distinct_names(point).is_none(),
            SetE::Named(n) if depth < 32 => crate::expand::set_def(n).is_some_and(|s| image(&s, depth + 1)),
            SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => image(a, depth + 1) || image(b, depth + 1),
            _ => false,
        }
    }
    if image(set, 0) {
        return Ok(Shaped::Rewrite(text.into()));
    }
    let names: Vec<String> = (0..k).map(|i| COORDS.get(i).map_or_else(|| format!("w_{}", i - 2), |c| c.to_string())).collect();
    Ok(Shaped::Rewrite(format!("({})∈({text})", names.join(","))))
}

/// 点の名前の行 $x\in\{0,1\}^5$ の集合。x は値の決まっていない 1 文字で、集合の元の成分が 2 個以上のとき（1 個なら、座標 x の条件の帯）
fn point_of<'a>(row: &Row, text: &'a str) -> Option<(&'a str, usize)> {
    let (left, set) = text.split_once('∈')?;
    let name = left.trim();
    // x ∈ ℝ^n・(z, w) ∈ ℂ^2 は宣言（`numbered.rs`・`declare.rs`）
    if set.trim_start().starts_with(['ℝ', 'ℂ']) {
        return None;
    }
    // 1 文字の名前（i・e・π は値の決まった字）
    let letter = name.chars().count() == 1 && matches!(crate::generic::body::Scan::new(name)?.tok(0), Some(crate::parser::Tok::Var(_)));
    if !letter || row.params.contains_key(name) || crate::expand::is_defined(name) || !outside(set, |c| RELATIONS.contains(&c)).is_empty() {
        return None;
    }
    let parsed = crate::parser::parse_set(set, &crate::expand::names()).ok()?;
    // 書いた直積だけ。名前の集合 x∈C・条件で書いた曲線 P∈{(x,y) ∣ …}（円の上の点を選ぶ行）は、今までの道
    if !matches!(parsed, SetE::Product(_)) {
        return None;
    }
    crate::logic::arity(&parsed, &crate::expand::set_def).ok().filter(|k| *k >= 2).map(|k| (set, k))
}

/// [`point_of`] の図: x の動く範囲の全体、つまりその集合
fn point_set(row: &Row, text: &str, set: &str, k: usize) -> Result<Shaped, String> {
    let shaped = if k < 4 { Shaped::No } else { tall(row, text, None, set)? };
    if !matches!(shaped, Shaped::No) {
        return Ok(shaped);
    }
    // 座標の組で書いた同じ集合 (x, y)∈[0,1]^2
    let names: Vec<String> = (0..k).map(|i| COORDS.get(i).map_or_else(|| format!("w_{}", i - 2), |c| c.to_string())).collect();
    Ok(Shaped::Rewrite(format!("({})∈({set})", names.join(","))))
}

/// 成分が 4 個以上の点の集合だけの行 {(x, y, z, w) ∣ …}・[0, 1]⁴ と、その定義の行（文書 26 の SN20）。次元が足りなければ、誤りでなく次元を上げる案内
fn tall(row: &Row, line: &str, name: Option<&str>, text: &str) -> Result<Shaped, String> {
    let marked = super::lines::marked(row.settings);
    // 保存した行の [0,1]^4 などは今までの読み
    // 最後の成分が点の色の値の頼み（積分の図）は、座標の数に数えない
    // （名前を付けた S = [0,1]^4 と、点の範囲 x ∈ [0,1]^4 は、今までは誤りだったので、印が無くても案内する）
    let boxed = name.is_some() || crate::generic::body::Scan::new(line).is_some_and(|s| s.outside(|t| *t == crate::parser::Tok::Sym('∈')));
    if !(text.contains('⦃') || marked || boxed) || crate::set_image::value_color() {
        return Ok(Shaped::No);
    }
    let Ok(raw) = crate::parser::parse_set(text, &crate::expand::names()) else { return Ok(Shaped::No) };
    // 点を 1 つの文字で書いた {x ∈ ℝ^5 ∣ …} は、平面の点どうしの関係ではない
    let single = matches!(&raw, SetE::Builder { point: Expr::Var(_), .. });
    let set = super::point_letters::open(raw);
    let Ok(k) = crate::logic::arity(&set, &crate::expand::set_def) else { return Ok(Shaped::No) };
    if k < 4 {
        return Ok(Shaped::No);
    }
    if k <= row.space.dims {
        if boxed && !(text.contains('⦃') || marked) {
            return Ok(Shaped::No);
        }
        let shaped = raised(row, &set, text)?;
        // 像は、書いたままの行で
        if matches!(&shaped, Shaped::Rewrite(t) if t == text) {
            return Ok(Shaped::No);
        }
        if let (Some(n), false) = (name, line == text) {
            crate::expand::mark_def_line(&crate::expand::set_def_name(n), None);
        }
        return Ok(shaped);
    }
    // 関係の定義の行（平面の点どうしの関係）は、今までの説明のまま。点を座標の名前で書いた S = {(x, y, z, w) ∣ …} と、
    // 成分に式のある P = {(i, i², k, −k) ∣ …} は、4 次元の図形
    // 書いた直積 X = [−1, 1]⁴ も（有限集合どうしの直積は、今までの説明）
    let product = matches!(&set, SetE::Product(_)) && finite_count(&set, 0).is_none();
    if name.is_some() && !(single && k > 4) && !product && !crate::relation::figure(&set) && !crate::relation::spelled(&set) {
        return Ok(Shaped::No);
    }
    let count = match finite_count(&set, 0) {
        Some(n) if n > crate::basis::MAX_POINTS as f64 => return Err(crate::basis::too_many(n)),
        Some(_) => finite_points(&set, 0).map_or_else(String::new, |v| format!("{} 個の点。", v.len())),
        None => String::new(),
    };
    let most = crate::numbered::MAX_DIMS;
    let how = if k > most { format!("図にできるのは {most} 次元までです") } else { format!("次元を {k} にしてください。切り口か射影を描けます") };
    let mut s = Scene::new(format!("成分が {k} 個の点の集合（{count}{how}）"));
    s.note("点 ∈ 集合 の真偽は、このままでも調べられます");
    if let Some(n) = name {
        crate::expand::mark_def_line(&crate::expand::set_def_name(n), Some(s.kind.clone()));
    }
    Ok(Shaped::Scene(s))
}

/// 点の文字 p を動かす像 $\{A^kp\mid p\in[0,1]^3\}$ の中身か。名前を付けても、名前の無い行（[`builder`]）と同じ点の集合
fn moves_points(head: &str, inner: &str) -> bool {
    let [_, cond] = split(inner, |c| c == '∣')[..] else { return false };
    let names = crate::expand::names();
    !head.contains('⟦')
        && crate::parser::parse_formula(&conjuncts(cond).join(","), &names).is_ok_and(|c| crate::parser::parse_with(head, &names).is_ok_and(|e| super::point_letters::uses_point(&e, &c)))
}

/// 定義の行 `G=⦃⟦a,b;0,a⟧∣…⦄`
pub fn claim(line: &str, known: &Known) -> Option<Claim> {
    let quick = line.contains('⦃') && (line.contains('⟦') || line.contains("M_") || line.contains('×')) || known.claims.iter().any(|c| c.label == LABEL);
    if !quick {
        return None;
    }
    let (name, right) = definition(line)?;
    if known.params.contains_key(&name) {
        return None;
    }
    let made = |t: &str| name_of(bare(t)).is_some_and(|n| known.claims.get(&n).is_some_and(|c| c.label == LABEL));
    let ops = split(bare(right), |c| OPERATIONS.contains(&c));
    // 頭が、行列の書き方そのものか（det ⟦…⟧ などの数は、行列の集合ではない）
    let written = |t: &str| {
        let t = bare(t);
        is_matrices(t) && braced(t).is_some_and(|i| {
            let head = split(i, |c| c == '∣')[0];
            let head = head.split_once('=').map_or(head, |h| h.1).trim();
            (!head.contains('⟦') || split(head, |c| c == ',').iter().all(|h| !h.contains('@'))) && !moves_points(head, i)
        })
    };
    (ops.iter().any(|o| made(o)) || ops.iter().all(|o| written(o))).then(|| {
        let mut c = Claim::new(LABEL, line, &[&name]);
        c.value = Some(|_, _, u| Err(format!("{0} は行列の集合なので、式の中では使えません（{0} だけの行か、行列 ∈ {0} で使ってください）", u.name)));
        c
    })
}
