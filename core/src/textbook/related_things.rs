//! 決めた関係 $A\sim B\iff\det A=\det B$ を、行列・集合・関数に使う行。
//!
//! 関係は 2 つの数の組として持ち、点は `generic/related.rs` が条件の文に入れる。行列・集合・関数は、そのどちらでもないので、
//! 条件の文の文字をその名前に替えて、いつもの文として判定する。
//!
//! | 書き方 | 読み |
//! |---|---|
//! | $A\sim B$（$A,B$ は行列か集合） | 条件の文字を $A,B$ に替えた文 |
//! | $p\sim q$（$p,q$ は関数の名前） | 同じ。条件の $f'=g'$・$f-g\in\mathbb R$ は、どの点でも・ある定数と、の文にする |
//! | $[A]=[B]$・$B\in[A]$ | $A\sim B$。$[A]=[B]$ は、同値関係だと条件の形から言えるときだけ |

use super::classes::brackets;
use super::memberships::point_of;
use super::{Read, Sheet};
use crate::generic::body::{written, Scan};
use crate::generic::related::{left_edge, right_edge};
use crate::parser::Tok;
use crate::views::set_of_sets::{bare, name_of, outside};

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Matrix,
    Set,
    Function,
}

impl Kind {
    fn said(self) -> &'static str {
        match self {
            Kind::Matrix => "行列",
            Kind::Set => "集合",
            Kind::Function => "関数",
        }
    }
}

/// 関係の行: 記号・左右の文字・条件
struct Given {
    sign: String,
    x: String,
    y: String,
    body: String,
}

fn given(sheet: &Sheet) -> Vec<Given> {
    let mut out: Vec<Given> = Vec::new();
    for l in sheet.lines.iter().filter(|l| l.contains('⇔')) {
        if let Some((sign, l, r, body)) = crate::parser::relation_head(l) {
            if l.len() == 1 && !out.iter().any(|g| g.sign == sign) {
                out.push(Given { sign, x: l[0].clone(), y: r[0].clone(), body });
            }
        }
    }
    out
}

/// 2 行以上か、2 列以上で 1 行でない `⟦1,2;3,4⟧` があるか（縦に 1 列だけのものは点）
fn table(text: &str) -> bool {
    text.split('⟦').skip(1).any(|r| r.split('⟧').next().is_some_and(|r| r.contains(';') && r.contains(',')))
}

fn kind_at(text: &str, sheet: &Sheet, depth: usize) -> Option<Kind> {
    let t = bare(text).trim();
    let s = Scan::new(t)?;
    if let Some(n) = name_of(t) {
        if sheet.params.contains_key(&n) {
            return None;
        }
        if sheet.functions().contains_key(&n) {
            return Some(Kind::Function);
        }
        let row = sheet.lines.iter().filter_map(|l| l.split_once('=')).find(|(h, _)| name_of(h).as_ref() == Some(&n))?.1;
        return if depth == 0 { None } else { kind_at(row, sheet, depth - 1) };
    }
    if t.starts_with('⦃') || matches!(t, "ℕ" | "ℤ" | "ℚ" | "ℝ" | "ℂ") {
        return Some(Kind::Set);
    }
    // 区間は、行の右辺のとき（関係の横の [p] は類）
    if depth < 3 && t.starts_with(['[', '(']) && matches!((s.close(0), s.tok(0)), (Some(e), _) if e + 1 == s.len_tokens()) && t.starts_with('[') {
        return Some(Kind::Set);
    }
    let known = |k: Kind| s.names().iter().any(|n| kind_at(n, sheet, depth.saturating_sub(1)) == Some(k)) && depth > 0;
    if t.contains(['∪', '∩', '∖']) && (t.contains('⦃') || known(Kind::Set)) {
        return Some(Kind::Set);
    }
    // 行列の式。@det・@tr の値は数、並びの式は点
    if ["@det", "@tr", "@rank", "@norm", "abs", "@dot"].iter().any(|w| t.contains(w)) {
        return None;
    }
    (table(t) || known(Kind::Matrix)).then_some(Kind::Matrix)
}

fn kind(text: &str, sheet: &Sheet) -> Option<Kind> {
    kind_at(text, sheet, 3)
}

/// `body` の文字 `x`・`y` を、いちどに `p`・`q` に
fn put(body: &str, x: &str, p: &str, y: &str, q: &str) -> Option<String> {
    let s = Scan::new(body)?;
    let shown = |t: &str| name_of(t).map_or_else(|| if t.starts_with('⦃') && crate::views::set_of_sets::matching(t) == Some(t.len() - '⦄'.len_utf8()) { t.to_string() } else { format!("({t})") }, |n| written(&n));
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        let new = if v == x { shown(p) } else if v == y { shown(q) } else { continue };
        out += &s.chars(from, s.start(k));
        if out.ends_with(char::is_alphabetic) {
            out.push(' ');
        }
        out += &new;
        from = s.end(k);
    }
    Some(out + &s.chars(from, s.len()))
}

/// 条件の文字を、名前に替えた文。束縛の文字と同じ名前なら None
fn applied(g: &Given, p: &str, q: &str, kind: Kind) -> Option<String> {
    let bound = Scan::new(&g.body)?.bound(&|_| false);
    if [p, q].iter().filter_map(|t| Scan::new(t)).any(|s| s.names().iter().any(|n| bound.contains(n))) {
        return None;
    }
    let body = if kind == Kind::Function { pointwise(g).unwrap_or_else(|| g.body.clone()) } else { g.body.clone() };
    put(&body, &g.x, bare(p).trim(), &g.y, bare(q).trim())
}

/// 関数の条件 $f'=g'$・$f-g\in\mathbb R$（引数を書かないもの）を、どの点でも、の文に
fn pointwise(g: &Given) -> Option<String> {
    let s = Scan::new(&g.body)?;
    if g.body.contains(['@', '⦃', '∧', '∨', '¬', '⇒', '⇔']) {
        return None;
    }
    let point = ["t", "s", "r"].into_iter().find(|v| s.uses(v).next().is_none())?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        if !matches!(s.tok(k), Some(Tok::Var(v)) if *v == g.x || *v == g.y) {
            continue;
        }
        let e = s.after_primes(k);
        if s.tok(e) == Some(&Tok::LParen) {
            return None;
        }
        out += &format!("{}({point})", s.chars(from, s.end(e - 1)));
        from = s.end(e - 1);
    }
    let all = out + &s.chars(from, s.len());
    for field in ["ℝ", "ℂ"] {
        if let Some(l) = all.trim().strip_suffix(field).and_then(|l| l.trim_end().strip_suffix('∈')) {
            return Some(format!("@exists(c∈{field}) @forall({point}∈ℝ) {l}=c"));
        }
    }
    all.contains(['=', '<', '>']).then(|| format!("@forall({point}∈ℝ) {all}"))
}

/// 条件の形から、同値関係と言えるか: $u(x)=u(y)$ と、それを ∀・∧ でつないだもの・差が定数・差の大きさや違う所の測度が 0
fn equivalence(g: &Given) -> bool {
    if super::point_classes::form(&g.body, &g.x, &g.y).is_some_and(|f| f.holds) {
        return true;
    }
    let body = if g.body.contains('(') { g.body.clone() } else { pointwise(g).unwrap_or_else(|| g.body.clone()) };
    same_value(&body, &g.x, &g.y)
}

fn same_value(body: &str, x: &str, y: &str) -> bool {
    let body = bare(body).trim();
    let tight = |t: &str| t.split_whitespace().collect::<String>();
    // ∀ を外しても、∀ の中が 1 つずつ同値関係なら全部でも同値関係。∃c f=g+c は足し算の群
    if let Some(r) = body.strip_prefix("@forall(") {
        let Some(e) = Scan::new(body).and_then(|s| s.close(1).map(|e| s.chars(s.end(e), s.len()))) else { return false };
        return !r.is_empty() && same_value(&e, x, y);
    }
    if let Some(r) = body.strip_prefix("@exists(") {
        // 範囲を書かない ∃c は実数の全体
        let Some(head) = r.split(')').next() else { return false };
        let (c, over) = head.split_once('∈').unwrap_or((head, "ℝ"));
        if !matches!(over.trim(), "ℝ" | "ℂ" | "ℤ" | "ℚ") {
            return false;
        }
        let Some(e) = Scan::new(body).and_then(|s| s.close(1).map(|e| s.chars(s.end(e), s.len()))) else { return false };
        let mut e = e.trim().to_string();
        let c = &c.trim().to_string();
        while e.starts_with("@forall(") {
            let Some(rest) = Scan::new(&e).and_then(|s| s.close(1).map(|k| s.chars(s.end(k), s.len()))) else { return false };
            e = rest.trim().to_string();
        }
        let Some((l, r)) = e.split_once('=') else { return false };
        let (l, r, c) = (tight(l), tight(r), tight(c));
        let shift = |a: &str, b: &str| b.strip_suffix(&format!("+{c}")).is_some_and(|b| put(a, x, y, y, x).map(|t| tight(&t)).as_deref() == Some(b));
        // f(x)−g(x)=c
        let apart = r == c && l.split_once('-').is_some_and(|(a, b)| put(a, x, y, y, x).map(|t| tight(&t)).as_deref() == Some(b));
        return shift(&l, &r) || shift(&r, &l) || apart;
    }
    let parts = crate::views::set_of_sets::split(body, |c| c == '∧');
    if parts.len() > 1 {
        return parts.iter().all(|p| same_value(p, x, y));
    }
    let eq = outside(body, |c| matches!(c, '=' | '<' | '>' | '≠' | '∨' | '¬' | '⇒' | '⇔'));
    let [(at, sign @ ('=' | '⇔'))] = eq[..] else { return false };
    let (l, r) = (&body[..at], &body[at + sign.len_utf8()..]);
    let uses = |t: &str, v: &str| Scan::new(t).is_some_and(|s| s.uses(v).next().is_some());
    if uses(l, x) && !uses(l, y) && !uses(r, x) {
        return put(l, x, y, y, x).map(|t| tight(&t)) == Some(tight(r));
    }
    // 比の極限が 1
    if tight(r) == "1" && tight(l).starts_with("@lim(") {
        let l = tight(l);
        let ratio = l.find(")((").and_then(|k| l[k + 2..].strip_suffix(')')).and_then(|t| t.split_once(")/("));
        return ratio.is_some_and(|(a, b)| put(a.trim_start_matches('('), x, y, y, x).map(|t| tight(&t)).as_deref() == Some(b.strip_suffix(')').unwrap_or(b)));
    }
    if tight(r) != "0" {
        return false;
    }
    // 違う所の測度が 0・差の絶対値の積分が 0・差の長さが 0
    let l = tight(l);
    let inner = |open: &str, sign: char, close: &str| {
        l.split_once(open).and_then(|(_, r)| r.rsplit_once(close)).and_then(|(m, _)| m.split_once(sign)).is_some_and(|(a, b)| uses(a, x) && !uses(a, y) && put(a, x, y, y, x).map(|t| tight(&t)).as_deref() == Some(b.trim_end_matches(')')))
    };
    let differ = l.contains("(⦃") && {
        let cond = l.rsplit_once("⦄").map(|c| c.0).and_then(|c| c.rsplit(['∣', '∧']).next().map(bare).map(str::to_string));
        cond.is_some_and(|c| c.split_once('≠').is_some_and(|(a, b)| put(a, x, y, y, x).map(|t| tight(&t)).as_deref() == Some(b)))
    };
    differ || l.starts_with("@int(") && !l.contains("⦃") && integrand(&l).is_some_and(|(a, b)| put(&a, x, y, y, x).map(|t| tight(&t)) == Some(b)) || l.starts_with("@norm(") && inner("@norm(", '-', ")")
}

/// `@int(x,0,1)(abs(a-b))` の `a`・`b`
fn integrand(l: &str) -> Option<(String, String)> {
    let s = Scan::new(l)?;
    let k = (0..s.len_tokens()).find(|&k| s.tok(k) == Some(&Tok::Func(crate::functions::Func::Abs)))?;
    let e = s.close(k + 1)?;
    // 掛けている重みがあると、0 の所で決まらない
    let before = s.chars(0, s.start(k));
    if !before.ends_with(")(") && !before.ends_with(')') {
        return None;
    }
    let inside = s.chars(s.end(k + 1), s.start(e));
    let (a, b) = inside.split_once('-')?;
    Some((a.to_string(), b.to_string()))
}

/// 記号の字句
fn is_sign(t: Option<&Tok>, sign: &str) -> bool {
    match t {
        Some(Tok::Sym(c)) => sign.chars().eq([*c]),
        Some(Tok::Var(v)) => v == sign,
        _ => false,
    }
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if let Some(new) = ordered(line, sheet, notes) {
        return Ok(Some(new));
    }
    if !sheet.lines.iter().any(|l| l.contains('⇔')) || crate::parser::relation_head(line).is_some() {
        return Ok(None);
    }
    let known = given(sheet);
    if known.is_empty() {
        return Ok(None);
    }
    if let Some(new) = classes(line, sheet, &known, notes)? {
        return Ok(Some(new));
    }
    for g in known.iter().filter(|g| line.contains(g.sign.as_str())) {
        let Some(s) = Scan::new(line) else { return Ok(None) };
        for k in (1..s.len_tokens().saturating_sub(1)).filter(|&k| is_sign(s.tok(k), &g.sign)) {
            let logic = |t: &Tok| matches!(t, Tok::Rel(_) | Tok::Sym('∧' | '∨' | '¬' | '⇒' | '⇔' | '∈' | '∉' | '⊆')) || is_sign(Some(t), &g.sign);
            // 行の全部が関係 1 つ
            let alone = !line.trim_start().starts_with('@') && s.around(k).is_empty() && (0..s.len_tokens()).filter(|&j| s.around(j).is_empty() && s.tok(j).is_some_and(logic)).count() == 1;
            let (a, b) = if alone { (0, s.len_tokens()) } else { (left_edge(&s, k), right_edge(&s, k + 1)) };
            if a >= k || b <= k + 1 {
                continue;
            }
            let end = if alone { s.len() } else { s.end(b - 1) };
            let (p, q) = (s.chars(s.start(a), s.start(k)), s.chars(s.start(k + 1), end));
            // ∀・∃ で動く文字は、行の名前でない
            let moving = |t: &str| Scan::new(t).is_some_and(|t| t.names().iter().any(|n| ["forall", "exists", "unique"].iter().any(|q| line.contains(&format!("@{q}({}∈", written(n))))));
            if moving(&p) || moving(&q) {
                continue;
            }
            let (one, other) = (kind(&p, sheet), kind(&q, sheet));
            let Some(kind) = one.or(other) else { continue };
            let sign = crate::relation::sign_text(&g.sign);
            if one != other {
                let word = |k: Option<Kind>| k.map_or("行列・集合・関数のどれでもないもの", Kind::said);
                return Err(format!("{sign} の左は{}、右は{}です（同じ種類のものを比べてください）", word(one), word(other)));
            }
            let Some(new) = applied(g, &p, &q, kind) else { continue };
            let out = if alone { new } else { format!("{}({new}){}", s.chars(0, s.start(a)), s.chars(end, s.len())) };
            super::depends(&out, vec![g.sign.clone()]);
            return Ok(Some(out));
        }
    }
    Ok(None)
}

/// 関数の間の関係の定義の行（文字 f・g を、同じ引数で呼んでいるもの）。数の関係の図は無い
pub(crate) fn row(row: &crate::views::Row) -> Result<crate::views::Shaped, String> {
    use crate::views::Shaped;
    if !row.source.contains('⇔') {
        return Ok(Shaped::No);
    }
    let Some((sign, l, r, body)) = crate::parser::relation_head(row.source).filter(|h| h.1.len() == 1) else { return Ok(Shaped::No) };
    let (x, y) = (&l[0], &r[0]);
    if [x, y].iter().any(|v| matches!(v.as_str(), "x" | "y" | "z")) {
        return Ok(Shaped::No);
    }
    let Some(s) = Scan::new(&body) else { return Ok(Shaped::No) };
    let calls = |v: &str| -> Vec<String> { s.uses(v).filter(|&k| s.tok(k + 1) == Some(&Tok::LParen)).filter_map(|k| Some(s.chars(s.end(k + 1), s.start(s.close(k + 1)?)))).collect() };
    let (a, b) = (calls(x), calls(y));
    if a.is_empty() || a != b || a.len() != s.uses(x).count() {
        return Ok(Shaped::No);
    }
    Ok(Shaped::Scene(crate::scene::Scene::new(format!("{} の定義（関数の間の関係）", crate::relation::sign_text(&sign)))))
}

/// 関数の名前どうしの $f\le g$ は、どの点でも $f(x)\le g(x)$
fn ordered(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let (l, rel, r) = ["<=", ">=", "<", ">"].iter().find_map(|s| line.split_once(s).map(|(l, r)| (l.trim(), *s, r.trim())))?;
    let one = |t: &str| {
        let n = name_of(t).filter(|n| !sheet.params.contains_key(n))?;
        (sheet.functions().get(&n)?.0.len() == 1).then(|| written(&n))
    };
    let (f, g) = (one(l)?, one(r)?);
    notes.push("関数の大小は、どの点でも成り立つか".into());
    Some(format!("@forall(x∈ℝ) {f}(x){rel}{g}(x)"))
}

/// 行の全部が $[A]=[B]$・$[A]\ne[B]$・$B\in[A]$・$B\notin[A]$
fn classes(line: &str, sheet: &Sheet, known: &[Given], notes: &mut Vec<String>) -> Read {
    if !line.contains(['[', '@']) || !line.contains(['=', '≠', '∈', '∉']) {
        return Ok(None);
    }
    let all = brackets(line);
    let (Some(first), Some(last)) = (all.first(), all.last()) else { return Ok(None) };
    if all.len() > 2 || !line[last.to..].trim().is_empty() {
        return Ok(None);
    }
    let (p, own) = point_of(first);
    let (q, sign) = if all.len() == 2 {
        if !line[..first.from].trim().is_empty() {
            return Ok(None);
        }
        (point_of(last).0, line[first.to..last.from].trim())
    } else {
        let before = line[..first.from].trim();
        let Some(sign) = ["∈", "∉"].into_iter().find(|s| before.ends_with(s)) else { return Ok(None) };
        (before.trim_end_matches(['∈', '∉']).trim().to_string(), sign)
    };
    if !matches!(sign, "=" | "≠" | "∈" | "∉") {
        return Ok(None);
    }
    let (Some(kind), Some(other)) = (kind(&p, sheet), kind(&q, sheet)) else { return Ok(None) };
    let g = match (&own, known) {
        (Some(o), _) => known.iter().find(|g| g.sign == *o),
        (None, [one]) => Some(one),
        _ => None,
    };
    let Some(g) = g.filter(|_| kind == other) else { return Ok(None) };
    let shown = crate::relation::sign_text(&g.sign);
    if matches!(sign, "=" | "≠") && !equivalence(g) {
        return Err(format!("{shown} が同値関係かを、条件の形から確かめられません。[p] = [q] の代わりに p {shown} q と書けば、関係があるかを答えます"));
    }
    let Some(new) = applied(g, &p, &q, kind) else { return Ok(None) };
    notes.push(format!("[ ] は、関係 {shown} の同値類と読みました"));
    let out = if matches!(sign, "≠" | "∉") { format!("¬({new})") } else { new };
    super::depends(&out, vec![g.sign.clone()]);
    Ok(Some(out))
}
