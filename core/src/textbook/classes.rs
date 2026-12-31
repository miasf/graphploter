//! 下付きの無い同値類 $[(1,3)]=[(2,4)]$（文書 34 の NS6 の B）。`x∼y⇔…` の関係がほかの行で定義してあれば、角括弧をガウス記号 `@gauss(…)`・
//! 点の並び `[(1,3)]` でなく、その関係の類 `@class((1,3),∼)` と読む。等しいかの答えは `views/quotient/classes.rs`。
//!
//! - 類と読む所: 角括弧どうしの `=`・`≠`、`∈` の右、集合の演算の中、組 1 つだけの行と定義 `C=[(1,3)]`
//! - 数の角括弧 `[0.5]=[1.5]` は、数の関係 `a∼b⇔…` があり、座標（x, y, z）を使わないときだけ。$[x]=[y]$ のグラフは床関数のまま
//! - 関係が 2 つ以上当てはまれば、下付きで書いてもらう
//!
//! `≈` は近似の記号でもあるので、`x≈y⇔…` の行があるシートでだけ、関係の記号 [`crate::parser::DEFINED_APPROX`] に替える

use super::{Read, Sheet};
use crate::parser::DEFINED_APPROX;
use crate::views::set_of_sets::{matching, split};

/// 関係 1 つ: 記号と、点の成分の数
struct Relation {
    sign: String,
    parts: usize,
}

/// 順序でない関係の定義の行の全部
fn relations(sheet: &Sheet) -> Vec<Relation> {
    let mut out: Vec<Relation> = Vec::new();
    for l in sheet.lines.iter().filter(|l| l.contains('⇔')) {
        if let Some((sign, left, ..)) = crate::parser::relation_head(l) {
            if !["≼", "≺", "≽", "≻"].contains(&sign.as_str()) && !out.iter().any(|r| r.sign == sign) {
                out.push(Relation { sign, parts: left.len() });
            }
        }
    }
    // 組を並べた関係 R は、商 X/R の行があるときだけ（下付きで書けば、いつも読む）
    for l in &sheet.lines {
        for (k, _) in l.match_indices(crate::views::quotient::FINITE) {
            let Some((_, rel)) = matching(&l[k + crate::views::quotient::FINITE.len() - 1..]).and_then(|e| super::memberships::sides(&l[k..k + crate::views::quotient::FINITE.len() + e], sheet)) else { continue };
            if let Some(p) = super::pair_classes::pairs(&rel, sheet).filter(|_| !out.iter().any(|r| r.sign == rel)) {
                let parts = p.first().map_or(1, |p| tuple(&p.0).unwrap_or(1));
                out.push(Relation { sign: rel, parts });
            }
        }
    }
    out
}

/// `x≈y⇔…` が定義してあるシートの `≈`
pub(super) fn approx(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    if !line.contains('≈') {
        return Ok(None);
    }
    let new = |l: &str| l.replace('≈', &DEFINED_APPROX.to_string());
    let defined = sheet.lines.iter().any(|l| l.contains('≈') && l.contains('⇔') && (crate::parser::relation_head(&new(l)).is_some_and(|h| h.0 == DEFINED_APPROX.to_string()) || super::sequences::defines(&new(l))));
    Ok(defined.then(|| new(line)))
}

/// 行の中の角括弧 1 つ（始まりと終わりの位置・中身・もう類か）
pub(super) struct Bracket {
    pub from: usize,
    pub to: usize,
    pub inner: String,
    pub class: bool,
}

/// 要素が 1 つの角括弧の全部（入れ子の中は見ない）
pub(super) fn brackets(line: &str) -> Vec<Bracket> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(k) = line[at..].find(['[', '@']).map(|k| k + at) {
        let rest = &line[k..];
        let head = ["@gauss(", "@class(", "["].into_iter().find(|h| rest.starts_with(h));
        let Some(end) = head.and_then(|h| matching(&rest[h.len() - 1..]).map(|e| h.len() - 1 + e)) else {
            at = k + 1;
            continue;
        };
        let head = head.unwrap_or_default();
        let inner = rest[head.len()..end].trim();
        // 像 f[A]・添字の付いた類・区間・並びは、ちがう
        let image = head == "[" && line[..k].trim_end().ends_with(|c: char| c.is_alphanumeric() || c == '}' || c == ')');
        let closed = head != "[" || rest[end..].starts_with(']');
        if !image && closed && (head == "@class(" || split(inner, |c| ",;∣…".contains(c)).len() == 1) && !inner.is_empty() {
            let to = k + end + 1;
            out.push(Bracket { from: k, to, inner: inner.into(), class: head == "@class(" });
            at = to;
        } else {
            at = k + head.len();
        }
    }
    out
}

/// 中身が、書いた形で組と分かれば、成分の数
pub(super) fn tuple(inner: &str) -> Option<usize> {
    // (a,b] は区間
    let whole = inner.starts_with('(') && inner.ends_with(')') && matching(inner) == Some(inner.len() - 1);
    whole.then(|| split(&inner[1..inner.len() - 1], |c| c == ',').len()).filter(|n| *n > 1)
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains("@gauss(") && !line.contains('[') {
        return Ok(None);
    }
    let known = relations(sheet);
    if known.is_empty() || crate::parser::relation_head(line).is_some() {
        return Ok(None);
    }
    let all = brackets(line);
    if all.is_empty() {
        return Ok(None);
    }
    let before = |b: &Bracket| line[..b.from].trim_end().chars().last();
    let after = |b: &Bracket| line[b.to..].trim_start().chars().next();
    // 等式の両側が角括弧のもの
    let equal = |a: &Bracket, b: &Bracket| matches!(line[a.to..b.from].trim(), "=" | "≠") && before(a).is_none_or(edge) && after(b).is_none_or(edge);
    let mut hit = vec![false; all.len()];
    for k in 1..all.len() {
        if equal(&all[k - 1], &all[k]) {
            (hit[k - 1], hit[k]) = (true, true);
        }
    }
    let definition = line.split_once('=').is_some_and(|(l, _)| crate::views::set_of_sets::name_of(l).is_some());
    let point = |b: &Bracket| tuple(&b.inner).is_some_and(|n| known.iter().any(|r| r.parts == n));
    for (k, b) in all.iter().enumerate() {
        let (l, r) = (before(b), after(b));
        let set = |c: Option<char>| c.is_some_and(|c| "∪∩∖△⊆⊂⊇⊃".contains(c));
        let alone = r.is_none() && (l.is_none() || l == Some('=') && definition);
        // 数だけの行 [2] は、数の関係がただ 1 つなら、その類（座標を使う [x] のグラフは床関数のまま）
        let number = r.is_none() && l.is_none() && known.len() == 1 && known[0].parts == 1 && constant(&b.inner, sheet);
        // 組を並べた関係の類は有限集合なので、数の角括弧も、集合の演算・並べた集合との等式の中なら類
        let listed = known.len() == 1 && known[0].sign.starts_with(char::is_alphabetic) && {
            let (a, z) = (line[..b.from].trim_end(), line[b.to..].trim_start());
            set(l) || set(r) || ["=⦃", "= ⦃", "≠⦃", "≠ ⦃"].iter().any(|t| z.starts_with(t)) || ["⦄=", "⦄ =", "⦄≠", "⦄ ≠"].iter().any(|t| a.ends_with(t))
        };
        hit[k] |= number || listed || l.is_some_and(|c| "∈∉".contains(c)) || (set(l) || set(r) || alone) && point(b);
    }
    // 数の床関数の行: 座標を使うもの
    let bound = |n: &str| ["forall", "exists", "unique"].iter().any(|q| line.contains(&format!("@{q}({n}")));
    let floats = |b: &Bracket| ["x", "y", "z"].iter().any(|n| crate::generic::uses(&b.inner, n) && !bound(n));
    if !hit.contains(&true) || all.iter().zip(&hit).any(|(b, h)| *h && !b.class && floats(b)) {
        return Ok(None);
    }
    // 成分の数は、書いてある組から（名前だけ・関数の値なら、相手の角括弧から）
    let sizes: Vec<usize> = all.iter().zip(&hit).filter(|(b, h)| **h && !b.class).filter_map(|(b, _)| tuple(&b.inner)).collect();
    let fits: Vec<&Relation> = known.iter().filter(|r| sizes.iter().all(|n| *n == r.parts)).collect();
    let sign = match fits.as_slice() {
        _ if all.iter().zip(&hit).all(|(b, h)| b.class || !h) => return Ok(None),
        [] => return Ok(None),
        [r] => &r.sign,
        _ => {
            let list = fits.iter().map(|r| crate::relation::sign_text(&r.sign)).collect::<Vec<_>>().join("・");
            return Err(format!("関係が 2 つ以上定義してあるので、どれの同値類か決められません（{list}）。[…]_{{{}}} のように、下付きで書いてください", crate::relation::sign_text(&fits[0].sign)));
        }
    };
    // 数の角括弧は、数の関係のときだけ
    if sizes.is_empty() && fits[0].parts == 1 && all.iter().zip(&hit).any(|(b, h)| *h && b.inner.contains("abs(")) {
        return Ok(None);
    }
    let mut out = String::new();
    let mut from = 0;
    for (b, _) in all.iter().zip(&hit).filter(|(b, h)| **h && !b.class) {
        out.push_str(&line[from..b.from]);
        out.push_str(&format!("@class({},{sign})", b.inner));
        from = b.to;
    }
    out.push_str(&line[from..]);
    notes.push(format!("[ ] は、関係 {} の同値類と読みました", crate::relation::sign_text(sign)));
    Ok(Some(out))
}

/// 数の類 $[1]\cap[2]=\emptyset$・$[0]\cup[1]\cup[2]=\mathbb Z$・$[2]=\{5k+2\mid k\in\mathbb Z\}$ を、条件で書いた集合に。
/// 角括弧の隣が集合の記号か、相手が集合なら、数の床関数ではない
pub(super) fn as_sets(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains("@gauss(") || crate::parser::relation_head(line).is_some() {
        return Ok(None);
    }
    let mut rows = sheet.lines.iter().filter(|l| l.contains('⇔')).filter_map(|l| crate::parser::relation_head(l)).filter(|h| !["≼", "≺", "≽", "≻"].contains(&h.0.as_str()));
    let Some((sign, left, right, cond)) = rows.next() else { return Ok(None) };
    let ([a], [b], None) = (left.as_slice(), right.as_slice(), rows.next()) else { return Ok(None) };
    let is_set = |t: &str| {
        let t = t.trim();
        t.starts_with(['⦃', '∅', 'ℤ', 'ℝ', 'ℕ', 'ℚ']) || t.strip_suffix('ℤ').is_some_and(|k| !k.is_empty() && k.chars().all(|c| c.is_ascii_digit()))
    };
    let marks = crate::views::set_of_sets::outside(line, |c| "=≠⊆⊂⊇⊃".contains(c));
    let [(at, mark)] = marks[..] else { return Ok(None) };
    let sides = [line[..at].trim(), line[at + mark.len_utf8()..].trim()];
    let span = |t: &str| crate::views::set_of_sets::round(t).is_some_and(|e| e + 1 == t.len() && split(&t[1..e], |c| c == ',').len() == 2);
    let joined = |t: &str| !crate::views::set_of_sets::outside(t, |c| "∪∩∖△".contains(c)).is_empty() || t.starts_with("@bigcup(") || t.starts_with("@bigcap(");
    if !sides.iter().any(|t| is_set(t) || joined(t) || span(t)) {
        return Ok(None);
    }
    // 商 X/∼・類を並べた集合 {[1],[2]} の中の類は、集合の元。決めた集合の上の関係・点の関係の類は、数の全体ではない
    let squashed = line.replace(' ', "");
    let inside = squashed.match_indices("@gauss(").any(|(k, _)| squashed[..k].ends_with(['⦃', ',']));
    let small = sheet.lines.iter().filter_map(|l| l.split_once('=')).any(|(l, r)| crate::views::set_of_sets::name_of(l).is_some() && crate::views::set_of_sets::bare(r.trim()).starts_with('⦃'));
    let classes: Vec<Bracket> = brackets(line).into_iter().filter(|c| line[c.from..].starts_with("@gauss(")).collect();
    let vector = |c: &Bracket| c.inner.contains(',') || sheet.lines.iter().any(|l| match l.split_once('=') {
        Some((n, r)) => crate::views::set_of_sets::name_of(n).is_some_and(|n| crate::generic::uses(&c.inner, &n)) && r.contains(','),
        None => l.split_once('∈').is_some_and(|(n, r)| split(n, |c| c == ',').iter().any(|n| crate::generic::uses(&c.inner, n.trim())) && r.contains(['^', '×'])),
    });
    if squashed.contains(&format!("/({sign})")) || inside || small || classes.iter().any(vector) {
        return Ok(None);
    }
    // 整数の条件（割り切れる・合同）なら、整数の集合
    let whole = cond.contains('∣') || cond.contains("mod(");
    let mut out = String::new();
    let mut from = 0;
    for c in &classes {
        if ["x", "y", "z"].iter().any(|n| crate::generic::uses(&c.inner, n)) {
            return Ok(None);
        }
        let Some(t) = ["t", "s", "u", "v", "p"].into_iter().find(|n| !sheet.params.contains_key(*n) && !crate::generic::uses(&cond, n) && !crate::generic::uses(line, n)) else { return Ok(None) };
        // 右の文字を先に、書けない名前を通して入れる
        let made = super::index_sets::put(&cond, a, "{relp}").and_then(|c| super::index_sets::put(&c, b, "{relq}"));
        let Some(made) = made else { return Ok(None) };
        let made = made.replace("{relp}", &format!("({})", c.inner)).replace("{relq}", t);
        out.push_str(&line[from..c.from]);
        out.push_str(&if whole { format!("⦃{t}∣({t}∈ℤ)∧({made})⦄") } else { format!("⦃{t}∣{made}⦄") });
        from = c.to;
    }
    if from == 0 {
        return Ok(None);
    }
    let rest = line[from..].trim();
    match rest.strip_prefix(mark).map(str::trim).filter(|t| span(t)) {
        Some(t) => out.push_str(&format!("{mark}⦃q∣q∈({t})⦄")),
        None => out.push_str(&line[from..]),
    }
    notes.push(format!("[ ] は、関係 {} の同値類（{} の全体）と読みました", crate::relation::sign_text(&sign), if whole { "条件に合う整数" } else { "条件に合う数" }));
    Ok(Some(out))
}

/// 数とスライダーだけの式か
fn constant(inner: &str, sheet: &Sheet) -> bool {
    crate::parser::tokenize(inner).is_ok_and(|toks| {
        toks.iter().all(|t| match &t.tok {
            crate::parser::Tok::Var(v) => sheet.params.contains_key(v),
            crate::parser::Tok::Comma => false,
            _ => true,
        })
    })
}

/// 等式の外側に来てよい字
fn edge(c: char) -> bool {
    "=≠∧∨¬⇒⇔,()⊕∪∩∖".contains(c)
}
