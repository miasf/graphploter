//! 数と点の有限集合の商は、図も描く `quotients`（文書 36 の RG4）が先に読む。ここは残り: 集合を関係で割った商 $D/R$・$D/{\sim}$ と、代数をイデアルで割った商 $K/I$ の類の全部（文書 32 の BA6）を、教科書の定義
//! $\{\{y\in D\mid(x,y)\in R\}\mid x\in D\}$ の文に直す。集合の集合の道（`views/set_of_sets`）が、並び・個数・∈・= をそのまま答える。
//!
//! - 割る左は、波括弧で決めた集合の名前か、直に並べた波括弧。右は、組の集合の名前 `R=⦃(x,y)∣…⦄` か、`x∼y⇔…` の行のある記号
//! - $K/I$（`K` は代数の行の名前）の関係は $x\oplus_Ky\in I$。行の全体が `K/I`・`L=K/I` なら、代数の行として `crate::algebra` が読む
//! - 商は同値関係のときだけ意味を持つので、描く前に反射・対称・推移を全部の組で確かめる（[`divided`]）
//! - ℝ/ℤ・[0,1]/((0)∼(1)) のような、数の集合を割る商は今までどおり（`views/quotient.rs`）

use std::cell::RefCell;

use super::{Read, Sheet};
use crate::parser::Tok;
use crate::views::set_of_sets::{bare, braced, matching, name_of, split};

/// 直した商 1 つ
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Divided {
    /// 書いたままの商（`D/R`）と、関係の呼び名
    pub shown: String,
    pub relation: String,
    pub set: String,
    /// 関係の 2 つの文字と、その文
    pub vars: [String; 2],
    pub body: String,
}

thread_local! {
    /// 直した文の頭 `⦃⦃b∈D∣` と、中の商
    static DIVIDED: RefCell<Vec<(String, Divided)>> = const { RefCell::new(Vec::new()) };
}

/// 集合の文 `text` の全体が、直した商 `⦃⦃b∈D∣…⦄∣a∈D⦄` なら、その商。関係の文は、代数の演算を書き直した後のもの
pub(crate) fn divided(text: &str) -> Option<Divided> {
    DIVIDED.with(|d| {
        d.borrow().iter().find_map(|(head, made)| {
            let rest = text.strip_prefix(head.as_str())?;
            let inner = &text['⦃'.len_utf8()..];
            let body = rest[..matching(inner)? + '⦃'.len_utf8() - head.len()].to_string();
            Some(Divided { body, ..made.clone() })
        })
    })
}

pub(super) fn forget() {
    DIVIDED.with(|d| d.borrow_mut().clear());
}

/// 引数の無い定義の右辺
fn right<'a>(name: &str, sheet: &'a Sheet) -> Option<&'a str> {
    sheet.lines.iter().find_map(|l| l.split_once('=').filter(|(h, _)| name_of(h).is_some_and(|n| n == name)).map(|p| p.1.trim()))
}

/// 割られる集合の文（有限と分かる形だけ）。代数の名前なら、その台
fn dividend(text: &str, sheet: &Sheet, depth: usize) -> Option<(String, Option<String>)> {
    let t = bare(text);
    if braced(t).is_some() || t.starts_with("{cal_P}") {
        return Some((t.into(), None));
    }
    let name = name_of(t).filter(|n| !sheet.params.contains_key(n))?;
    let r = right(&name, sheet)?;
    if let Some(carrier) = crate::algebra::carrier_text(&name, sheet) {
        return Some((carrier, Some(t.into())));
    }
    let b = bare(r);
    let named = || depth < 8 && name_of(b).is_some() && dividend(b, sheet, depth + 1).is_some();
    (braced(b).is_some() || b.starts_with("{cal_P}") || named()).then(|| (t.into(), None))
}

/// 関係の文（`vars` を入れたもの）と、見せる名前
fn relation(text: &str, sheet: &Sheet, vars: &[String; 2]) -> Option<(String, String)> {
    let t = bare(text);
    let mut cs = t.chars();
    if let (Some(c), None) = (cs.next(), cs.next()) {
        if !c.is_alphanumeric() {
            let (_, l, r, body) = sheet.lines.iter().filter(|l| l.contains('⇔')).filter_map(|l| crate::parser::relation_head(l)).find(|h| h.0 == t)?;
            let ([l], [r]) = (&l[..], &r[..]) else { return None };
            return Some((crate::algebra::put(&body, &[l, r], vars)?, t.into()));
        }
    }
    let name = name_of(t).filter(|n| !sheet.params.contains_key(n))?;
    // x R y ⇔ … で決めた名前
    if let Some((_, l, r, body)) = sheet.lines.iter().filter(|l| l.contains('⇔')).filter_map(|l| crate::parser::relation_head(l)).find(|h| h.0 == name) {
        let ([l], [r]) = (&l[..], &r[..]) else { return None };
        return Some((crate::algebra::put(&body, &[l, r], vars)?, t.into()));
    }
    let inner = braced(bare(right(&name, sheet)?))?;
    let pair = |p: &str| super::classes::tuple(p) == Some(2);
    let sides = split(inner, |c| c == '∣');
    let ok = match &sides[..] {
        [list] => split(list, |c| c == ',').iter().all(|p| pair(p)),
        [head, _] => pair(head.split('∈').next().unwrap_or(head).trim()),
        _ => false,
    };
    ok.then(|| (format!("({},{})∈{t}", vars[0], vars[1]), t.into()))
}

/// 割り算の右の項の終わり（文字の位置）
fn term_after(text: &str) -> Option<usize> {
    let from = text.len() - text.trim_start().len();
    let t = &text[from..];
    match t.chars().next()? {
        '(' | '⦃' => matching(t).map(|e| from + e + t[e..].chars().next().map_or(1, char::len_utf8)),
        '{' => {
            let e = matching(t)?;
            Some(from + e + 1)
        }
        c if c.is_alphabetic() => Some(from + t.char_indices().find(|(_, c)| !c.is_alphanumeric() && *c != '_').map_or(t.len(), |p| p.0)),
        '∼' | '≈' | '≡' | '≃' | '≅' => Some(from + t.chars().next()?.len_utf8()),
        _ => None,
    }
}

/// 割り算の左の項の始まり
fn term_before(text: &str) -> Option<usize> {
    let t = text.trim_end();
    let last = t.chars().last()?;
    if matches!(last, ')' | '⦄' | '}') {
        // 対応する開き括弧
        let mut depth = 0;
        let open = t.char_indices().rev().find(|(_, c)| {
            depth += i32::from(matches!(c, ')' | '⦄' | '}')) - i32::from(matches!(c, '(' | '⦃' | '{'));
            depth == 0
        })?;
        let head = t[..open.0].trim_end();
        // {cal_P}(…) は、頭も
        return Some(if head.ends_with("{cal_P}") { head.len() - "{cal_P}".len() } else { open.0 });
    }
    let k = t.char_indices().rev().take_while(|(_, c)| c.is_alphanumeric() || *c == '_').last()?.0;
    t[k..].starts_with(char::is_alphabetic).then_some(k)
}

/// 行の全体が代数の商 `K/I`・`L=K/I` か
fn whole_algebra(line: &str, sheet: &Sheet) -> bool {
    let body = match line.split_once('=') {
        Some((l, r)) if name_of(l).is_some() => r,
        Some(_) => return false,
        None => line,
    };
    crate::algebra::quotient_sides(body).is_some_and(|(k, _)| crate::algebra::carrier_text(&k, sheet).is_some())
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    if !line.contains('/') || !sheet.lines.iter().any(|l| l.contains(['⇔', '⦃', '⊆']) || l.contains("ideals")) || whole_algebra(line, sheet) {
        return Ok(None);
    }
    let mut out = String::new();
    let mut rest = line;
    let mut hit = false;
    let mut algebras = Vec::new();
    while let Some(k) = rest.find('/') {
        let found = term_before(&rest[..k]).zip(term_after(&rest[k + 1..])).and_then(|(from, to)| {
            let (l, r) = (rest[from..k].trim(), rest[k + 1..k + 1 + to].trim());
            let made = division(l, r, sheet)?;
            // 分数の形 ((D)/(R)) の外の括弧はそのまま残る
            Some((from, k + 1 + to, made))
        });
        match found {
            Some((from, to, made)) => {
                out.push_str(&rest[..from]);
                out.push_str(&made);
                algebras.extend(name_of(&rest[from..k]));
                rest = &rest[to..];
                hit = true;
            }
            None => {
                out.push_str(&rest[..k + 1]);
                rest = &rest[k + 1..];
            }
        }
    }
    out.push_str(rest);
    if !hit {
        return Ok(None);
    }
    // 行の全体・右辺の全体が括弧でくくった集合なら、外す
    let done = match out.split_once('=') {
        Some((l, r)) if name_of(l).is_some() => format!("{l}={}", bare(r)),
        _ => bare(&out).to_string(),
    };
    // 代数 K の行は、文に残らないことがある
    super::depends(&done, algebras);
    Ok(Some(done))
}

/// `左/右` を定義の文に
fn division(left: &str, right: &str, sheet: &Sheet) -> Option<String> {
    let (set, algebra) = dividend(left, sheet, 0)?;
    // 式の一覧に無い文字
    let taken = |n: &str| sheet.params.contains_key(n) || sheet.lines.iter().any(|l| letters(l).iter().any(|x| x == n));
    let free: Vec<String> = "abcdpqsuvmnkghj".chars().map(String::from).filter(|c| !taken(c)).collect();
    let vars: [String; 2] = match &free[..] {
        [a, b, ..] => [a.clone(), b.clone()],
        // 全部使ってあれば、中だけの長い名前
        _ => ["{cosetleft}".into(), "{cosetright}".into()],
    };
    let (body, relation) = match &algebra {
        Some(k) => {
            let i = bare(right);
            (braced(i).is_some() || name_of(i).is_some()).then_some(())?;
            (format!("{}∈{i}", crate::algebra::difference_text(k, sheet, &vars)?), format!("x ⊕ y ∈ {i} "))
        }
        None => relation(right, sheet, &vars)?,
    };
    let text = format!("⦃⦃{1}∈{set}∣({body})⦄∣{0}∈{set}⦄", vars[0], vars[1]);
    let made = Divided { shown: format!("{}/{}", bare(left), bare(right)), relation, set, vars, body };
    DIVIDED.with(|d| {
        let mut d = d.borrow_mut();
        let head = text[..text.find('∣').unwrap_or(0) + '∣'.len_utf8()].to_string();
        if !d.iter().any(|x| x.0 == head) {
            d.push((head, made));
        }
    });
    Some(text)
}

/// 文の中の名前
fn letters(text: &str) -> Vec<String> {
    crate::parser::tokenize(text).map_or(Vec::new(), |t| t.into_iter().filter_map(|t| if let Tok::Var(v) = t.tok { Some(v) } else { None }).collect())
}
