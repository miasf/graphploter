//! 数列を元にする関係と集合（文書 34 の NS6 の D）: コーシー列の同値 $(a_n)\sim(b_n)\iff\lim_{n\to\infty}(a_n-b_n)=0$ と、有理数の列の集まり
//! $\mathbb Q^{\mathbb N}$。
//!
//! - 定義の行の右辺に、比べる 2 つの列の一般項を入れた文にする: `(c_(n))∼(1/n)` → `@lim(n,∞) (c_(n)-(1/n))=0`。右辺は極限でなくても
//!   （∀n a_n = b_n など）よい
//! - $(a_n)\in S^{\mathbb N}$ は $\forall n\in\mathbb N,\ a_n\in S$
//! - どの行をどう直したかは [`Role`] に残し、答えの足りない所（床関数の入った極限・有理数の列か）は `views/quotient/sequences.rs` が補う

use super::{Read, Sheet};
use crate::generic::Scan;
use crate::parser::Tok;
use crate::views::set_of_sets::{bare, matching, name_of, outside, split};

/// 行の役目（`views/quotient/sequences.rs` が読む）
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Role {
    /// 数列の関係の定義の行（記号）
    Definition(String),
    /// 数列の集まり $S^{\mathbb N}$ だけの行（S の文）
    Space(String),
    /// 2 つの列の関係に、一般項を入れた文
    Related,
    /// 列が $S^{\mathbb N}$ に入る文（一般項・番号の文字・S の文）
    Member { term: String, index: String, set: String },
}

/// 数列の関係 1 つ: 記号・左右の列の文字・番号の文字・右辺
struct Relation<'a> {
    sign: char,
    left: String,
    right: String,
    index: String,
    body: &'a str,
}

const SIGNS: [char; 4] = ['∼', '≋', '≅', '≃'];

/// `(a_(n))` なら、列と番号の文字
fn sequence(text: &str) -> Option<(String, String)> {
    let t = text.trim();
    let inner = t.strip_prefix('(').filter(|_| matching(t) == Some(t.len() - 1))?.strip_suffix(')')?.trim();
    let (name, index) = inner.split_once("_(")?;
    Some((name_of(name)?, name_of(index.strip_suffix(')')?)?))
}

/// 定義の行 `(a_(n))∼(b_(n))⇔文`
fn definition(line: &str) -> Option<Relation<'_>> {
    let (head, body) = line.split_once('⇔')?;
    let at = outside(head, |c| SIGNS.contains(&c));
    let [(k, sign)] = at.as_slice() else { return None };
    let ((left, index), (right, other)) = (sequence(&head[..*k])?, sequence(&head[k + sign.len_utf8()..])?);
    (left != right && index == other && !body.trim().is_empty()).then(|| Relation { sign: *sign, left, right, index, body: body.trim() })
}

/// 数列の関係の定義の行か
pub(super) fn defines(line: &str) -> bool {
    definition(line).is_some()
}

/// 式の一覧で一般項を決めた列 `a_(n)=…` の項 `a_(k)` を、式に開いた文と、使った列の名前。漸化式の列・決めていない列は残す
fn general(term: &str, sheet: &Sheet, used: &mut Vec<String>) -> String {
    let mut now = term.to_string();
    // 列が列を使う深さ
    for _ in 0..16 {
        let Some(s) = Scan::new(&now) else { return now };
        let hit = (0..s.len_tokens()).find_map(|k| {
            let Some(Tok::Var(v)) = s.tok(k) else { return None };
            let end = (s.tok(k + 1) == Some(&Tok::Sub)).then(|| s.close(k + 2)).flatten()?;
            let (index, right) = sheet.lines.iter().find_map(|l| {
                let (head, right) = l.split_once('=')?;
                let (name, index) = sequence(&format!("({head})"))?;
                let own = Scan::new(right)?.uses(&name).next().is_some();
                (name == *v && !own && outside(right, |c| "=,<>≤≥∈".contains(c)).is_empty()).then(|| (index, right.trim()))
            })?;
            let value = s.chars(s.end(k + 2), s.start(end));
            Some((k, end, v.clone(), at(right, Some(&index), value.trim())?))
        });
        let Some((k, end, name, value)) = hit else { return now };
        if !used.contains(&name) {
            used.push(name);
        }
        now = format!("{}({value}){}", s.until(k), s.from(end + 1));
    }
    now
}

/// 列の一般項の、番号の文字（スライダー・ほかの行の名前でない文字が 1 つ）。文字の無い定数の列なら None
fn index_of(terms: &[&str], sheet: &Sheet) -> Result<Option<String>, String> {
    let mut found: Vec<String> = Vec::new();
    for t in terms {
        let Some(s) = Scan::new(t) else { return Err(format!("数列の一般項「{t}」を読めません")) };
        for (k, n) in s.names().into_iter().flat_map(|n| s.uses(&n).map(|k| (k, n.clone())).collect::<Vec<_>>()) {
            let called = matches!(s.tok(k + 1), Some(Tok::Sub | Tok::LParen));
            let known = sheet.params.contains_key(&n) || sheet.lines.iter().any(|l| l.split(['=', '(', '_']).next().is_some_and(|h| name_of(h).as_ref() == Some(&n)) && l.contains('='));
            if !called && !known && !found.contains(&n) {
                found.push(n);
            }
        }
    }
    match found.as_slice() {
        [] => Ok(None),
        [n] => Ok(Some(n.clone())),
        _ => Err(format!("数列の番号の文字を決められません（{}）", found.join("・"))),
    }
}

/// 文の中の番号の文字を、式に
fn at(term: &str, index: Option<&str>, value: &str) -> Option<String> {
    let s = Scan::new(term)?;
    let Some(index) = index else { return Some(term.into()) };
    let mut out = String::new();
    let mut from = 0;
    for k in s.uses(index) {
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&if value == index { value.to_string() } else { format!("({value})") });
        from = s.end(k);
    }
    out.push_str(&s.chars(from, s.len()));
    Some(out)
}

impl Relation<'_> {
    /// 右辺の `a_(k)`・`b_(k)` に、比べる列の一般項を入れた文
    fn filled(&self, a: &str, b: &str, index: Option<&str>) -> Option<String> {
        let s = Scan::new(self.body)?;
        let mut out = String::new();
        let (mut from, mut k) = (0, 0);
        while k < s.len_tokens() {
            let term = match s.tok(k) {
                Some(Tok::Var(v)) if *v == self.left => a,
                Some(Tok::Var(v)) if *v == self.right => b,
                _ => {
                    k += 1;
                    continue;
                }
            };
            if s.tok(k + 1) != Some(&Tok::Sub) {
                return None;
            }
            let end = s.close(k + 2)?;
            let value = s.chars(s.end(k + 2), s.start(end));
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(&format!("({})", at(term, index, value.trim())?));
            from = s.end(end);
            k = end + 1;
        }
        out.push_str(&s.chars(from, s.len()));
        Some(out)
    }

    /// 差の極限が 0（これは同値関係）か
    fn vanishing(&self) -> bool {
        let t: String = self.body.chars().filter(|c| !c.is_whitespace()).collect();
        let (a, b, n) = (&self.left, &self.right, &self.index);
        [(a, b), (b, a)].iter().any(|(a, b)| [format!("({a}_({n})-{b}_({n}))"), format!("abs({a}_({n})-{b}_({n}))")].iter().any(|d| t == format!("@lim({n},∞){d}=0")))
    }
}

/// 名前の付いた集まり `S=ℚ^(ℕ)` も開いた、$S^{\mathbb N}$ の S
fn space(text: &str, sheet: &Sheet) -> Option<String> {
    let t = bare(text);
    let t = match name_of(t) {
        Some(n) => sheet.lines.iter().find_map(|l| l.split_once('=').filter(|(h, _)| name_of(h).as_ref() == Some(&n)).map(|(_, r)| bare(r)))?,
        None => t,
    };
    let base = t.strip_suffix("^(ℕ)")?.trim();
    (!base.is_empty() && outside(base, |c| "=<>∈∉+,".contains(c)).is_empty()).then(|| base.to_string())
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    // 数列の集まりの行 ℚ^(ℕ)・S=ℚ^(ℕ) と、所属 (a_(n))∈ℚ^(ℕ)
    if line.contains("^(ℕ)") || line.contains('∈') && sheet.lines.iter().any(|l| l.ends_with("^(ℕ)")) {
        let own = line.split_once('=').filter(|(h, _)| name_of(h).is_some()).map_or(line, |p| p.1);
        if let Some(base) = space(own, sheet).filter(|_| own.ends_with("^(ℕ)")) {
            super::play(line, Role::Space(base));
            return Ok(None);
        }
        if let [(k, c)] = outside(line, |c| "∈∉⇔⇒∧∨=∣".contains(c)).as_slice() {
            let left = line[..*k].trim();
            let base = Some(&line[k + c.len_utf8()..]).filter(|_| "∈∉".contains(*c)).and_then(|r| space(r, sheet));
            if let Some(set) = base {
                let whole = left.starts_with('(') && matching(left) == Some(left.len() - 1);
                if !whole || split(&left[1..left.len() - 1], |c| c == ',').len() > 1 {
                    return Err(format!("数列の集まり {set}^ℕ の元は、(a_n) のように、一般項を丸括弧で囲って書いてください"));
                }
                let term = left[1..left.len() - 1].trim();
                let index = index_of(&[term], sheet)?.unwrap_or_else(|| "n".into());
                let mut used: Vec<String> = name_of(&line[k + c.len_utf8()..]).into_iter().collect();
                let term = &general(term, sheet, &mut used);
                let not = if *c == '∉' { "¬" } else { "" };
                let text = format!("{not}(@forall({index}∈ℕ) {term}∈{set})");
                let text = if not.is_empty() { text[1..text.len() - 1].to_string() } else { text };
                super::depends(&text, used);
                super::play(&text, Role::Member { term: term.into(), index, set });
                return Ok(Some(text));
            }
        }
    }
    if !line.contains(SIGNS) && !line.contains("@gauss((") {
        return Ok(None);
    }
    let known: Vec<Relation> = sheet.lines.iter().filter_map(|l| definition(l)).collect();
    if known.is_empty() {
        return Ok(None);
    }
    if let Some(own) = definition(line) {
        super::play(line, Role::Definition(crate::relation::sign_text(&own.sign.to_string())));
        return Ok(None);
    }
    // 類の等しさ [(a_n)]=[(b_n)]: 差が 0 に近づく関係は同値関係
    let classes = |line: &str| -> Option<String> {
        let r = known.iter().find(|r| r.vanishing())?;
        let sides = split(line, |c| c == '=');
        let [a, b] = sides.as_slice() else { return None };
        let inner = |t: &str| t.trim().strip_prefix("@gauss").filter(|r| matching(r) == Some(r.len() - 1)).map(|r| r[1..r.len() - 1].trim().to_string());
        let (a, b) = (inner(a)?, inner(b)?);
        let whole = |t: &str| t.starts_with('(') && matching(t) == Some(t.len() - 1) && split(&t[1..t.len() - 1], |c| c == ',').len() == 1;
        (whole(&a) && whole(&b)).then(|| format!("{a}{}{b}", r.sign))
    };
    let opened = classes(line);
    let text = opened.as_deref().unwrap_or(line);
    let mut out = String::new();
    let mut from = 0;
    let mut used = Vec::new();
    for (k, sign) in text.char_indices().filter(|(_, c)| SIGNS.contains(c)) {
        let Some(r) = known.iter().find(|r| r.sign == sign) else { continue };
        let right = text[k + sign.len_utf8()..].trim_start();
        let left = text[from..k].trim_end();
        // すぐ左とすぐ右の、丸括弧で囲った一般項
        let Some(open) = left.char_indices().rev().find(|(j, c)| *c == '(' && matching(&left[*j..]) == Some(left.len() - j - 1)).map(|p| p.0) else { continue };
        let Some(end) = right.starts_with('(').then(|| matching(right)).flatten() else { continue };
        let (a, b) = (left[open + 1..left.len() - 1].trim(), right[1..end].trim());
        if split(a, |c| c == ',').len() > 1 || split(b, |c| c == ',').len() > 1 {
            continue;
        }
        let index = index_of(&[a, b], sheet)?;
        used.push(sign.to_string());
        let (a, b) = (&general(a, sheet, &mut used), &general(b, sheet, &mut used));
        let Some(made) = r.filled(a, b, index.as_deref()) else { return Err(format!("数列の関係 {} の右辺は、a_n・b_n を使って書いてください", crate::relation::sign_text(&sign.to_string()))) };
        let stop = text.len() - right.len() + end + 1;
        let alone = text[..from + open].trim().is_empty() && text[stop..].trim().is_empty();
        out.push_str(&text[from..from + open]);
        out.push_str(&if alone { made } else { format!("({made})") });
        from = stop;
    }
    if from == 0 {
        return Ok(None);
    }
    out.push_str(&text[from..]);
    super::depends(&out, used);
    super::play(&out, Role::Related);
    Ok(Some(out))
}
