//! 番号つきの集合の極限 $\lim_{n\to\infty}A_n$ と、その略記 $A_\infty$（2026-12-24 の利用者の頼み）。
//!
//! 集合の列の極限は、上極限 $\bigcap_n\bigcup_{k\ge n}A_k$ と下極限 $\bigcup_n\bigcap_{k\ge n}A_k$ が同じ集合になるときの、その集合。
//! 番号に $\infty$ を代入した集合ではない（$A_n=[0,1-\frac1n]$ の極限は $[0,1)$ で、1 は入らない）。
//!
//! - 行と定義の文の `@lim(n,∞) A_(n)` は数の極限と同じ文で届くので、中身が集合なら [`OP`] に書き直す。数・点の列の極限は変えない
//! - `{A_infty}` は、名前 $A$ が番号つきの集合で、$A_\infty$ をほかの行もスライダーも決めていないときだけ、この極限と読む
//! - 段を重ねて作る列 $C_{n+1}=\frac13C_n\cup\dots$ は、初めの 2 段の包含が決まれば、どの段も同じ向きに変わる（右辺が ∖ などを使わないとき）
//!   ので、$\bigcap_nC_n$ か $\bigcup_nC_n$ に直す
//! - 集合に直すのは解析器（`parser/notation.rs`）と [`settled`]。上極限と下極限が違えば「極限はありません」と言う

use std::cell::RefCell;

use crate::eval::Params;
use crate::parser::{Expr, SetE};

/// 集合の極限の命令 `@limset(n,∞) A_(n)`
pub(crate) const OP: &str = "limset";
const PLAIN: &str = "@lim(";

thread_local! {
    /// 今の行を読む間に見つけた、極限の無い列の誤り
    static NONE: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// 行を読む。極限の無い列に当たって読めなかったのなら、その誤りを言う（読み手は集合と読めないと次の読み方へ進み、別の誤りになる）
pub(crate) fn explained<T>(read: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    NONE.with(|n| n.borrow_mut().take());
    let out = read();
    match NONE.with(|n| n.borrow_mut().take()) {
        Some(why) => out.map_err(|_| why),
        None => out,
    }
}

fn word(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '{' | '}')
}

/// `{A_infty}` の A
fn endless_name(word: &str) -> Option<&str> {
    let name = word.strip_prefix('{')?.strip_suffix('}')?;
    let name = name.strip_suffix("_infty").or_else(|| name.strip_suffix("_∞"))?;
    (!name.is_empty()).then_some(name)
}

/// 文の頭が集合か: 波括弧・端が 2 つの角括弧の区間・番号つきの集合の名前（括弧で包んだものも）
fn starts_with_set(text: &str, family: &dyn Fn(&str) -> bool) -> bool {
    let t = text.trim_start();
    if t.starts_with('⦃') || t.starts_with("@big") {
        return true;
    }
    if let Some(inner) = t.strip_prefix('(') {
        return starts_with_set(inner, family);
    }
    if t.starts_with('[') {
        // [a, b]・[a, b)
        let mut depth = 0i32;
        let mut commas = 0;
        for c in t.chars() {
            match c {
                '(' | '[' | '⦃' => depth += 1,
                ')' | ']' | '⦄' => depth -= 1,
                ',' if depth == 1 => commas += 1,
                _ => {}
            }
            if depth == 0 {
                break;
            }
        }
        return commas == 1;
    }
    let name: String = t.chars().take_while(|c| word(*c)).collect();
    // 名前の後の `_(` まで読んでいる
    name.strip_suffix('_').is_some_and(|n| t[name.len()..].starts_with('(') && family(&crate::expand::set_def_name(n)))
}

/// 書き直した文（変わらなければ None）
fn rewritten(text: &str, family: &dyn Fn(&str) -> bool, taken: &dyn Fn(&str) -> bool) -> Option<String> {
    let mut out = String::new();
    let mut rest = text;
    let mut changed = false;
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix(PLAIN) {
            let end = after.find(')').unwrap_or(after.len());
            let far = after[..end].split_once(',').is_some_and(|(_, to)| matches!(to.trim(), "∞" | "infty"));
            if far && end < after.len() && starts_with_set(&after[end + 1..], family) {
                out.push_str(&format!("@{OP}({})", &after[..end]));
                rest = &after[end + 1..];
                changed = true;
                continue;
            }
            out.push_str(PLAIN);
            rest = after;
            continue;
        }
        let c = rest.chars().next()?;
        let free = !out.ends_with(word);
        if let Some(close) = rest.find('}').filter(|_| c == '{' && free) {
            let name = &rest[..close + 1];
            // 左辺の A_∞ = … は、自分で決める行
            let defines = out.trim().is_empty() && rest[close + 1..].trim_start().starts_with('=');
            if let Some(a) = endless_name(name).filter(|a| !defines && family(&crate::expand::set_def_name(a)) && !taken(&crate::expand::set_def_name(name))) {
                let shown = if a.chars().count() > 1 && !a.chars().all(char::is_alphanumeric) { format!("{{{a}}}") } else { a.to_string() };
                let whole = |t: &str, end: bool| t.trim().is_empty() || if end { t.trim_start().starts_with('=') } else { t.trim_end().ends_with('=') };
                let limit = format!("@{OP}(n,∞) {shown}_(n)");
                let alone = whole(&out, false) && whole(&rest[close + 1..], true);
                let held = out.trim_end().ends_with('(') && rest[close + 1..].trim_start().starts_with(')');
                out.push_str(&if alone || held { limit } else { format!("({limit})") });
                rest = &rest[close + 1..];
                changed = true;
                continue;
            }
        }
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    changed.then_some(out)
}

fn candidate(text: &str) -> bool {
    text.contains(PLAIN) || text.contains("_infty}") || text.contains("_∞}")
}

/// 番号つきの集合の定義の行 `A_(n)=[0,1/n]`・`C_(n+1)=…` の名前（定義の表ができる前に、文だけで見る）
fn numbered(line: &str) -> Option<String> {
    let (head, body) = line.split_once('=')?;
    let (name, index) = head.trim().split_once("_(")?;
    if !index.trim_end().ends_with(')') || !name.trim().chars().all(word) || name.contains("infty") {
        return None;
    }
    let set = starts_with_set(body, &|_| false) || body.contains(['∪', '∩', '∖', '△', '×']);
    set.then(|| crate::expand::set_def_name(name.trim()))
}

/// 定義の行（変わらなければ None）
pub(crate) fn definitions(lines: &[&str], params: &Params) -> Option<Vec<String>> {
    if !lines.iter().any(|l| candidate(l)) {
        return None;
    }
    let families: Vec<String> = lines.iter().filter_map(|l| numbered(l)).collect();
    let heads: Vec<String> = lines.iter().filter_map(|l| l.split_once('=')).map(|(h, _)| crate::expand::set_def_name(h)).collect();
    let taken = |n: &str| params.contains_key(n) || heads.iter().any(|h| h == n);
    let mut changed = false;
    let out = lines
        .iter()
        .map(|l| match rewritten(l, &|n| families.iter().any(|f| f == n), &taken) {
            Some(t) => {
                changed = true;
                t
            }
            None => l.to_string(),
        })
        .collect();
    changed.then_some(out)
}

/// 名前が、番号つきの集合か（点の列 $(0,\frac1n)$ は、点の極限のまま）
fn is_family(name: &str) -> bool {
    match crate::expand::seq_def(name) {
        Some(s) => s.single_step().is_some_and(|(_, _, body)| matches!(body, Expr::List(v, ..) if v.len() == 2)),
        None => crate::views::measure::numbered_set(name, &Expr::Num(1.0)).is_some(),
    }
}

/// 行の文（変わらなければ None）
pub(crate) fn row(source: &str, params: &Params) -> Option<String> {
    if !candidate(source) && !source.contains(&format!("@{OP}(")) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let heads: Vec<String> = defs.views.lines().iter().filter_map(|l| l.split_once('=')).map(|(h, _)| crate::expand::set_def_name(h)).collect();
    let taken = |n: &str| params.contains_key(n) || heads.iter().any(|h| h == n);
    let first = rewritten(source, &is_family, &taken);
    // 書いた記号を極限と読んだことを、黙っていない
    if first.is_some() && (source.contains("_infty}") || source.contains("_∞}")) {
        crate::expand::add_note("A_∞ のような集合の ∞ の添字は、極限 lim A_n の略記と読みました");
    }
    let text = first.as_deref().unwrap_or(source);
    stacked(text, params).or(first)
}

/// 段を重ねて作る列の極限 `@limset(n,∞) C_(n)` を、終わりの無い ⋂・⋃ に
fn stacked(text: &str, params: &Params) -> Option<String> {
    let mark = format!("@{OP}(");
    let at = text.find(&mark)?;
    let (n, after) = text[at + mark.len()..].split_once(",∞)").or_else(|| text[at + mark.len()..].split_once(",infty)"))?;
    let name: String = after.trim_start().chars().take_while(|c| word(*c)).collect();
    let key = crate::expand::set_def_name(name.strip_suffix('_')?);
    let from = crate::views::families::monotone_steps(&key)?;
    let set = |k: i64| crate::views::measure::numbered_set(&key, &Expr::Num(k as f64));
    let (a, b) = (set(from)?, set(from + 1)?);
    let inside = |x: &SetE, y: &SetE| crate::claim::includes(x, y, params) == Some(true);
    let (op, sign, way) = if inside(&b, &a) {
        ("bigcap", "⋂", "縮んで")
    } else if inside(&a, &b) {
        ("bigcup", "⋃", "広がって")
    } else {
        return None;
    };
    crate::expand::add_note(&format!("段ごとに{way}いく列なので、極限は {sign} です"));
    Some(format!("{}@{op}({n}; {from}<={n}<=∞){after}", &text[..at]))
}

/// 上極限と下極限から、極限の集合（違えば誤り。同じかを決められなければ、上極限と注）
pub(crate) fn settled(upper: SetE, lower: SetE) -> Result<SetE, String> {
    let params = crate::expand::sliders();
    let open = |s: SetE| crate::views::measure::open_endless(&s, &params).unwrap_or(s);
    let (upper, lower) = (open(upper), open(lower));
    // 番号の類が 1 つで済む列は、2 つが同じ形になる
    if upper == lower {
        return Ok(upper);
    }
    // どちらかが決まらなければ、上極限の道が「決められません」と言う
    if upper.has_big() || lower.has_big() {
        return Ok(upper);
    }
    match crate::claim::includes(&upper, &lower, &params) {
        Some(true) => Ok(lower),
        Some(false) => {
            let why = "この集合の列に極限はありません。番号をいくら大きくしても、入ったり出たりし続ける点があります（上極限 lim sup と下極限 lim inf が違います）".to_string();
            NONE.with(|n| *n.borrow_mut() = Some(why.clone()));
            Err(why)
        }
        None => {
            crate::expand::add_note("上極限を描いています。下極限と同じになるか（極限があるか）は決められませんでした");
            Ok(upper)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_limits_of_sets_are_rewritten() {
        let family = |n: &str| n == "A" || n == "Dcal";
        let go = |t: &str| rewritten(t, &family, &|n| n == "Binfty").unwrap_or_else(|| "そのまま".into());
        for (text, want) in [
            ("@lim(n,∞) A_(n)", "@limset(n,∞) A_(n)"),
            ("B= @lim(n,∞) A_(n)", "B= @limset(n,∞) A_(n)"),
            ("@lim(k,∞) (A_(k)∩[0,1])", "@limset(k,∞) (A_(k)∩[0,1])"),
            ("@lim(n,∞) [0,1+((1)/(n))]", "@limset(n,∞) [0,1+((1)/(n))]"),
            ("@lim(n,∞) ⦃x∣x<n⦄", "@limset(n,∞) ⦃x∣x<n⦄"),
            ("{A_infty}", "@limset(n,∞) A_(n)"),
            ("{A_infty}=[0,1)", "そのまま"),
            ("B={A_infty}", "B=@limset(n,∞) A_(n)"),
            ("x∈ {A_infty}", "x∈ (@limset(n,∞) A_(n))"),
            ("abs( {A_infty} )", "abs( @limset(n,∞) A_(n) )"),
            // 数・点の列、有限の所での極限、集合でない名前
            ("@lim(n,∞) a_(n)", "そのまま"),
            ("@lim(n,∞) ((1)/(n))", "そのまま"),
            ("@lim(n,∞) (1/n,2)", "そのまま"),
            ("@lim(n,∞) {lambda} (A_(n))", "そのまま"),
            ("@lim(x,0) [x,1]", "そのまま"),
            ("{a_infty}+1", "そのまま"),
        ] {
            assert_eq!(go(text), want, "{text}");
        }
    }
}
