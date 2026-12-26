//! 関係の同値類どうしの等しさ `@class((1,3),∼)=@class((2,4),∼)`（文書 34 の NS6 の B）。下付きの無い $[(1,3)]=[(2,4)]$ は、
//! `textbook/classes.rs` がこの形にする。
//!
//! - $\sim$ が同値関係と示せれば（式の形・全数・3 つの法則の文）、$[p]=[q]$ は $p\sim q$ と同じ
//! - 示せなければ、定義のとおり $\{r\mid p\sim r\}$ と $\{r\mid q\sim r\}$ が同じ集合かを、$\forall r\,(p\sim r\iff q\sim r)$ で決める。
//!   同値関係でないとき（$ad=bc$ を平面の全部で考えたもの）も、書いたとおりの集合の答えになる
//! - ∀・∃・⇒ の中の類の等しさは、同値関係と示せたときだけ $p\sim q$ に書き直す
//! - 標本に反例が無いだけでは、同値関係と言わない
//! - 類を集合の演算でつないだ主張 $[p]\cap[q]=\varnothing$ は、点ごとの文 $\neg\exists r\,(p\sim r\land q\sim r)$ に直して、文の判定に渡す

use super::super::set_of_sets::{bare, matching, outside, split};
use super::super::{Row, Shaped};
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};
use crate::eval::Params;
use crate::relation::class::{inside, related, relation_of, settled};
use crate::relation::judge::{prove, Grade, REFLEXIVE, SYMMETRIC, TRANSITIVE};
use crate::relation::{sign_text, Relation};
use crate::scene::Scene;

const HEAD: &str = "@class(";

/// 類 1 つの文: 点・関係・終わりの位置
fn class_at(text: &str) -> Option<(&str, &str, usize)> {
    let end = HEAD.len() - 1 + matching(text.strip_prefix(HEAD).map(|_| &text[HEAD.len() - 1..])?)?;
    let inner = &text[HEAD.len()..end];
    let at = inner.rfind(',')?;
    let rel = inner[at + 1..].trim();
    crate::expand::relation_names().iter().any(|n| n == rel).then_some((inner[..at].trim(), rel, end + 1))
}

/// 行の中の、類どうしの等しさ `類=類`・`類≠類` 1 つ
struct Equal<'a> {
    from: usize,
    to: usize,
    p: &'a str,
    q: &'a str,
    rel: &'a str,
    not: bool,
}

fn equalities(text: &str) -> Vec<Equal<'_>> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(k) = text[at..].find(HEAD).map(|k| k + at) {
        at = k + HEAD.len();
        let Some((p, rel, end)) = class_at(&text[k..]) else { continue };
        let rest = text[k + end..].trim_start();
        let Some(sign) = rest.chars().next().filter(|c| matches!(c, '=' | '≠')) else { continue };
        let right = rest[sign.len_utf8()..].trim_start();
        let start = text.len() - right.len();
        let Some((q, other, end)) = class_at(right).filter(|c| c.1 == rel) else { continue };
        debug_assert_eq!(other, rel);
        out.push(Equal { from: k, to: start + end, p, q, rel, not: sign == '≠' });
        // 鎖 [a]=[b]=[c] の真ん中は、次の等しさの左
        at = start;
    }
    out
}

pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    if !row.source.contains(HEAD) {
        return Ok(Shaped::No);
    }
    let all = equalities(row.source);
    // 同値類は、同じか交わらないかのどちらか: [p]∩[q]=∅ は [p]≠[q]
    if let Some(e) = apart(row.source).filter(|e| relation_of(e.rel).is_ok_and(|r| lawful(&r, row.params).whole == Some(true))) {
        return chain(row, &[e]).map(|kind| Shaped::Scene(Scene::new(kind)));
    }
    let sets = !outside(row.source, |c| "∪∩∖⊆⊂⊇⊃⊄⊈∅".contains(c)).is_empty();
    let (Some(first), Some(last), false) = (all.first(), all.last(), sets) else { return Ok(pointwise(row.source).map_or(Shaped::No, Shaped::Rewrite)) };
    super::super::note_sliders(row.source, row.params);
    if row.source[..first.from].trim().is_empty() && row.source[last.to..].trim().is_empty() && all.windows(2).all(|w| w[1].from < w[0].to) {
        return chain(row, &all).map(|kind| Shaped::Scene(Scene::new(kind)));
    }
    // 文の中
    let mut out = String::new();
    let mut from = 0;
    for e in &all {
        if e.from < from {
            return Err("文の中の [a] = [b] = [c] は、[a] = [b] ∧ [b] = [c] のように分けて書いてください".into());
        }
        let r = relation_of(e.rel)?;
        if lawful(&r, row.params).whole != Some(true) {
            return Err(format!("関係 {0} が同値関係だと確かめられないので、文の中の [ ] の等しさを {0} に直せません", sign_text(e.rel)));
        }
        out.push_str(&row.source[from..e.from]);
        out.push_str(&format!("{}({}{}{})", if e.not { "¬" } else { "" }, e.p, e.rel, e.q));
        from = e.to;
    }
    out.push_str(&row.source[from..]);
    Ok(Shaped::Rewrite(out))
}

/// `類∩類=∅`・`類∩類≠∅` を、類の等しさに
fn apart(text: &str) -> Option<Equal<'_>> {
    let (left, not) = match text.strip_suffix('∅')?.trim_end() {
        t if t.ends_with('=') => (t.strip_suffix('=')?, true),
        t => (t.strip_suffix('≠')?, false),
    };
    let left = left.trim_end();
    let (p, rel, end) = class_at(left)?;
    let right = left[end..].trim_start().strip_prefix('∩')?.trim_start();
    let (q, other, end) = class_at(right)?;
    (other == rel && end == right.len()).then_some(Equal { from: 0, to: text.len(), p, q, rel, not })
}

/// 類だけを集合の演算でつないだものどうしの主張 $[p]\cap[q]=\varnothing$・$[p]\subseteq[q]\cup[r]$ を、点ごとの文 $\forall r\,(\dots)$ に
fn pointwise(text: &str) -> Option<String> {
    let at = outside(text, |c| "=≠⊆⊂⊇⊃⊄⊈".contains(c));
    let [(k, c)] = at.as_slice() else { return None };
    let mut size = None;
    let (a, b) = (inside_text(&text[..*k], &mut size)?, inside_text(&text[k + c.len_utf8()..], &mut size)?);
    let letters = if size? == 1 { "@forall(x) " } else { "@forall(x) @forall(y) " };
    let some = letters.replace("forall", "exists");
    Some(match c {
        '=' => format!("{letters}({a}⇔{b})"),
        '≠' => format!("{some}¬({a}⇔{b})"),
        '⊆' | '⊂' => format!("{letters}({a}⇒{b})"),
        '⊇' | '⊃' => format!("{letters}({b}⇒{a})"),
        _ => format!("{some}({a}∧¬{b})"),
    })
}

/// 点 x（平面なら (x, y)）が、類を演算でつないだ集合 `text` に入る文
fn inside_text(text: &str, size: &mut Option<usize>) -> Option<String> {
    let t = bare(text);
    if t == "∅" {
        return Some("(0=1)".into());
    }
    for (signs, word) in [(['∪', '∖'], "∨"), (['∩', '∩'], "∧")] {
        if let Some((k, c)) = outside(t, |c| signs.contains(&c)).last() {
            let (a, b) = (inside_text(&t[..*k], size)?, inside_text(&t[k + c.len_utf8()..], size)?);
            return Some(if *c == '∖' { format!("({a}∧¬{b})") } else { format!("({a}{word}{b})") });
        }
    }
    let (p, rel, end) = class_at(t)?;
    let n = relation_of(rel).ok()?.right.vars.len();
    if end != t.len() || *size.get_or_insert(n) != n || ["x", "y"].iter().any(|v| crate::generic::uses(p, v)) {
        return None;
    }
    Some(if n == 1 { format!("(({p}){rel}x)") } else { format!("({p}{rel}(x,y))") })
}

/// 等しさの鎖の答え
fn chain(row: &Row, all: &[Equal]) -> Result<String, String> {
    let mut unsure = None;
    for e in all {
        let r = relation_of(e.rel)?;
        crate::expand::note_used(e.rel);
        let same = same(row, &r, e)?;
        let (p, q, sign) = (value_text(row, e.p), value_text(row, e.q), sign_text(e.rel));
        match same {
            None => unsure = Some(format!("真偽は決められません（[{p}] と [{q}] が同じ類かを、式から決められません）")),
            Some(s) if s == e.not => {
                let why = if s { format!("{p} {sign} {q} で、同じ類です") } else { format!("{p} {sign} {q} が成り立たないので、違う類です") };
                return Ok(format!("成り立たない（偽）: {why}"));
            }
            _ => {}
        }
    }
    Ok(unsure.unwrap_or_else(|| "成り立つ（真）".into()))
}

/// 名前・関数の値で書いた点は、成分の値で見せる
fn value_text(row: &Row, p: &str) -> String {
    let written = p.starts_with(|c: char| c == '(' || c == '-' || c.is_ascii_digit()) && !p.contains(crate::generic::MARK);
    match super::values(row, p, "点") {
        Ok((v, decimal)) if !written && v.len() > 1 => format!("({})", v.iter().map(|z| super::term_text(&z.0, decimal)).collect::<Vec<_>>().join(", ")),
        _ => point_text(p),
    }
}

fn point_text(p: &str) -> String {
    let t = p.trim();
    if t.starts_with('(') && matching(t) == Some(t.len() - 1) {
        return format!("({})", split(&t[1..t.len() - 1], |c| c == ',').iter().map(|s| super::pretty(s)).collect::<Vec<_>>().join(", "));
    }
    super::pretty(t)
}

fn var(n: &str) -> Expr {
    Expr::Var(n.into())
}


/// 台の点を動かす ∀
fn every(letters: &[String], set: Option<&SetE>, body: Formula) -> Formula {
    let point: Vec<Expr> = letters.iter().map(|l| var(l)).collect();
    let quant = |v: &String, range: Option<SetE>, body: Formula| Formula::Quant { exists: false, var: v.clone(), range: range.map(Box::new), body: Box::new(body) };
    match set {
        Some(SetE::Product(v)) if v.len() == letters.len() => letters.iter().zip(v).rev().fold(body, |b, (l, s)| quant(l, Some(s.clone()), b)),
        Some(s) if letters.len() == 1 => quant(&letters[0], Some(s.clone()), body),
        s => {
            let body = match inside(&point, s) {
                Some(f) => Formula::Implies(Box::new(f), Box::new(body)),
                None => body,
            };
            letters.iter().rev().fold(body, |b, l| quant(l, None, b))
        }
    }
}

/// 割り切る条件 $\operatorname{mod}(e,n)=0$ を、同じ意味の $e/n\in\mathbb Z$ に（式の形の確かめが、差の式と読める）
fn as_multiples(f: &Formula) -> Formula {
    match f {
        // 割り切る 3 ∣ n は、いつも成り立つ 1 ≤ 3 と一緒に届く
        Formula::And(v) => {
            let sure = |f: &Formula| matches!(f, Formula::Chain(c) if matches!((c.exprs.as_slice(), c.rels.as_slice()), ([Expr::Num(a), Expr::Num(b)], [Rel::Le]) if a <= b));
            let mut left: Vec<Formula> = v.iter().filter(|f| !sure(f)).map(as_multiples).collect();
            if left.len() == 1 { left.remove(0) } else { Formula::And(left) }
        }
        Formula::Chain(c) => match (c.exprs.as_slice(), c.rels.as_slice()) {
            ([Expr::Call(Func::Mod, a), Expr::Num(0.0)], [Rel::Eq]) => match a.as_slice() {
                [e, n @ Expr::Num(v)] if *v != 0.0 => Formula::In(Expr::Bin(BinOp::Div, Box::new(e.clone()), Box::new(n.clone())), SetE::Numbers('ℤ')),
                _ => f.clone(),
            },
            _ => f.clone(),
        },
        f => f.clone(),
    }
}

/// 条件の中の整数のスライダー（$x\equiv y\pmod n$ の n）を、今の値にした関係
fn fixed(r: &Relation, params: &Params) -> Relation {
    let own = |n: &str| r.left.vars.iter().chain(&r.right.vars).any(|v| v == n);
    let value = |n: &str| params.get(n).filter(|v| !own(n) && v.im == 0.0 && v.re.fract() == 0.0).map(|v| Expr::Num(v.re));
    Relation { cond: crate::logic::substitute(&r.cond, &value), ..r.clone() }
}

/// 法則が成り立つか（示せたときだけ真、反例があるときだけ偽）
#[derive(Clone, Copy)]
pub(super) struct Lawful {
    /// 同値関係
    pub whole: Option<bool>,
    /// 対称律と推移律。このとき、自分と関係のある点（$b=0$ を除いた $ad=bc\land b,d\ne0$ など）の中では同値関係
    pub partial: Option<bool>,
}

/// 同値関係か（示せたときだけ真、反例があるときだけ偽）
pub(super) fn equivalence(r: &Relation, params: &Params) -> Option<bool> {
    lawful(r, params).whole
}

pub(super) fn lawful(r: &Relation, params: &Params) -> Lawful {
    let r = &fixed(r, params);
    let r = &Relation { cond: as_multiples(&r.cond), ..r.clone() };
    // 条件の形だけで言えるもの（$x-y\in\mathbb Q$ など。文書 42 の ST7）。左右の台が同じときだけ
    if let ([x], [y], true) = (r.left.vars.as_slice(), r.right.vars.as_slice(), r.left.set == r.right.set) {
        match crate::relation::forms::of(&r.cond, x, y) {
            Some(f) if f.holds => {
                let whole = f.total.then_some(true);
                return Lawful { whole, partial: Some(true) };
            }
            _ => {}
        }
    }
    let proofs = prove::prove(r, params);
    let finite = crate::relation::finite::judge(r, params, 200.0).filter(|v| v.carrier == 2);
    let known = |k: usize| {
        if proofs.verdicts[k].as_ref().is_some_and(|v| v.grade == Grade::Proved) {
            return Some(true);
        }
        match finite.as_ref()?.verdicts[k].grade {
            Grade::Proved => Some(true),
            Grade::Refuted => Some(false),
            _ => None,
        }
    };
    let n = r.left.vars.len();
    let point = |c: char| (0..n).map(|k| format!("{c}{}′", k + 1)).collect::<Vec<_>>();
    let (a, b, c) = (point('p'), point('q'), point('r'));
    let e = |v: &[String]| v.iter().map(|n| var(n)).collect::<Vec<_>>();
    let rel = |x: &[String], y: &[String]| related(r, &e(x), &e(y));
    let all = |v: &[&Vec<String>], body: Formula| v.iter().rev().fold(body, |b, l| every(l, r.left.set.as_ref(), b));
    let implies = |x: Formula, y: Formula| Formula::Implies(Box::new(x), Box::new(y));
    let law = |k: usize, f: &dyn Fn() -> Formula| known(k).or_else(|| crate::judge::truth(&f(), params));
    let both = |x: Option<bool>, y: Option<bool>| match (x, y) {
        (Some(false), _) | (_, Some(false)) => Some(false),
        (Some(true), Some(true)) => Some(true),
        _ => None,
    };
    let partial = both(
        law(SYMMETRIC, &|| all(&[&a, &b], implies(rel(&a, &b), rel(&b, &a)))),
        law(TRANSITIVE, &|| all(&[&a, &b, &c], implies(Formula::And(vec![rel(&a, &b), rel(&b, &c)]), rel(&a, &c)))),
    );
    Lawful { whole: both(law(REFLEXIVE, &|| all(&[&a], rel(&a, &a))), partial), partial }
}

/// 同じ類か
fn same(row: &Row, r: &Relation, e: &Equal) -> Result<Option<bool>, String> {
    let r = &fixed(r, row.params);
    let read = |t: &str| -> Result<Vec<Expr>, String> {
        let v = row.exprs(t)?;
        if v.len() != r.left.vars.len() {
            return Err(format!("[{}] の成分の数（{}）が、関係 {} の点の成分の数（{}）と違います", point_text(t), v.len(), sign_text(e.rel), r.left.vars.len()));
        }
        if let Some(err) = v.iter().find_map(|x| crate::eval::param_error_in(x, &[], row.params)) {
            return Err(err);
        }
        if inside(&v, r.left.set.as_ref()).and_then(|f| settled(&f, row.params)) == Some(false) {
            return Err(format!("{} は、関係 {} を決めた集合の元ではないので、類がありません", point_text(t), sign_text(e.rel)));
        }
        Ok(v)
    };
    let (p, q) = (read(e.p)?, read(e.q)?);
    let go = |a: &[Expr], b: &[Expr]| settled(&related(r, a, b), row.params);
    let lawful = lawful(r, row.params);
    if lawful.whole == Some(true) || lawful.partial == Some(true) && go(&p, &p) == Some(true) && go(&q, &q) == Some(true) {
        return Ok(go(&p, &q));
    }
    if lawful.partial == Some(true) && (go(&p, &p) == Some(false) || go(&q, &q) == Some(false)) {
        let none = if go(&p, &p) == Some(false) { e.p } else { e.q };
        crate::expand::add_note(&format!("{} は自分自身とも関係 {} が無いので、類は空集合です", point_text(none), sign_text(e.rel)));
    } else if lawful.whole == Some(false) {
        crate::expand::add_note(&format!("{} は同値関係ではないので、[p] = {{r ∣ p {0} r}} を集合として比べました", sign_text(e.rel)));
    }
    // p ∼ q でないのに q ∼ q なら、q は [q] にあって [p] に無い
    if go(&q, &q) == Some(true) && go(&p, &q) == Some(false) || go(&p, &p) == Some(true) && go(&q, &p) == Some(false) {
        return Ok(Some(false));
    }
    let letters: Vec<String> = (0..p.len()).map(|k| format!("r{}′", k + 1)).collect();
    let point: Vec<Expr> = letters.iter().map(|l| var(l)).collect();
    let body = Formula::Iff(Box::new(related(r, &p, &point)), Box::new(related(r, &q, &point)));
    Ok(crate::judge::truth(&every(&letters, r.right.set.as_ref(), body), row.params))
}
