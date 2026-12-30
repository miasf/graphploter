//! 1 つだけの波括弧 $\{x\}$ の読み（文書 42 の D2）。小数部分と 1 要素の集合は同じ字なので、画面は、集合と決まらないものを `@fracpart(x)` で送る。
//! **相手で決める**読み分けは、ここだけに置く。
//!
//! - 文の中の位置で集合と決まるもの（[`open`]）: ∪∩∖△・⊆⊂⊊⊇⊃⊋ の相手、∅・並べた集合・数の集合との等号、集合の名前や集合との ×、∈ の右、
//!   集合の集合の ∈ の左、閉包・内部・冪集合・逆像の中、大文字の名前の番号つきの定義 $A_n=\{n\}$、⋃・⋂ の中身
//! - 集合しか受けない所に渡された文（[`as_set`]・[`zero`]）: 部分空間・代数・関数の引数を読む所が、もう集合と知っているとき
//! - どれでもなければ小数部分（画面が「小数部分と読みました」と書く。`ellipsis.rs`）
//!
//! 画面の側（新しく打った行の `bracesAreSets`）は、波括弧だけの行も集合にする。ここは、保存した行の文でも同じ答えにするための段

use crate::views::set_of_sets::{bare, matching};

const NAME: &str = "@fracpart";
/// 相手がいつも集合の記号
const SETS: &str = "∪∩∖△⊆⊂⊊⊇⊃⊋⊈⊄⊉⊅";

/// `@fracpart(x)` だけの文を `⦃x⦄` に。ほかの文は None
pub(crate) fn as_set(text: &str) -> Option<String> {
    let t = text.trim();
    let r = t.strip_prefix(NAME)?.trim_start();
    (matching(r) == Some(r.len().checked_sub(1)?)).then(|| format!("⦃{}⦄", r[1..r.len() - 1].trim()))
}

/// $\{0\}$ か（0 はベクトル $\mathbf 0$・$(0,0)$・零行列 $O$ でも）
pub(crate) fn zero(text: &str) -> bool {
    let t: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let own = t.strip_prefix(NAME).and_then(|r| r.strip_prefix('(')?.strip_suffix(')')).or_else(|| t.strip_prefix('⦃')?.strip_suffix('⦄'));
    own.is_some_and(|i| matches!(i, "0" | "{vec_0}" | "O") || i.strip_prefix('(').and_then(|i| i.strip_suffix(')')).is_some_and(|i| i.contains(',') && i.split(',').all(|v| v == "0")))
}

/// 文の中の `@fracpart(…)` の、始まり・終わり（どちらも文字の境目の位置）
fn places(line: &str) -> Vec<(usize, usize)> {
    line.match_indices(NAME)
        .filter_map(|(k, _)| {
            let rest = &line[k + NAME.len()..];
            let lead = rest.len() - rest.trim_start().len();
            let end = rest[lead..].starts_with('(').then(|| matching(&rest[lead..]))??;
            Some((k, k + NAME.len() + lead + end + 1))
        })
        .collect()
}

/// 波括弧の並びに直した文。`set` は、位置（文・始まり・終わり）が集合か
pub(crate) fn placed(line: &str, set: impl Fn(&str, usize, usize) -> bool) -> Option<String> {
    let mut out = line.to_string();
    let mut changed = false;
    // 後ろから替えるので、前の位置は変わらない。替えた相手（{1}∪{2}={3}）も見るので、増えなくなるまで
    loop {
        let hit = places(&out).into_iter().rev().find(|&(a, b)| set(&out, a, b));
        let Some((a, b)) = hit else { break };
        let Some(own) = as_set(&out[a..b]) else { break };
        out.replace_range(a..b, &own);
        changed = true;
    }
    changed.then_some(out)
}

/// 集合の記号だけで見る読み（`equals` なら、等号の相手も。束の行は、等号の両側が集合）
pub(crate) fn beside_sets(line: &str, equals: bool) -> Option<String> {
    placed(line, |t, a, b| {
        let set = |c: Option<char>| c.is_some_and(|c| SETS.contains(c) || equals && "=≠".contains(c));
        set(t[..a].trim_end().chars().next_back()) || set(t[b..].trim_start().chars().next())
    })
}

/// 名前が、集合を決めた行の名前か（`family` なら、集合の集合）
fn named(name: &str, sheet: &[String], family: bool) -> bool {
    sheet.iter().filter_map(|l| l.split_once('=')).any(|(a, b)| {
        let b = bare(b.trim());
        a.trim() == name && (b.starts_with('⦃') && (!family || nested(b)) || family && b.starts_with("{cal_P}") || !family && (b.contains(['∪', '∩', '∖']) || matches!(b, "ℝ" | "ℤ" | "ℕ" | "ℚ" | "ℂ")))
    })
}

/// 集合の名前の和・差・倍か（`A-B`・`2A+1`）
fn summed(text: &str, sheet: &[String]) -> bool {
    let parts: Vec<&str> = crate::views::set_of_sets::split(text, |c| matches!(c, '+' | '-' | '−')).into_iter().map(str::trim).filter(|p| !p.is_empty()).collect();
    let digits = |p: &str| p.len() - p.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.').len();
    let own = |p: &str| named(p[digits(p)..].trim_start(), sheet, false);
    let made = text.trim().starts_with(['-', '−']) || parts.len() > 1 || parts.iter().any(|p| digits(p) > 0);
    made && parts.iter().any(|p| own(p)) && parts.iter().all(|p| own(p) || digits(p) == p.len())
}

/// 集合の境界・内部・閉包か（$\partial A$・$\operatorname{int}A$・$\overline A$。∂ と int は、大文字の名前なら集合にしか付かない）
fn operated(text: &str, sheet: &[String]) -> bool {
    let t = text.trim();
    let given = |n: &str| n.starts_with(char::is_uppercase) && sheet.iter().any(|l| l.split_once('=').is_some_and(|(a, _)| a.trim() == n));
    if let Some(r) = ["∂", "@interior", "@ext", "@boundary"].iter().find_map(|h| t.strip_prefix(h)) {
        return given(bare(r.trim()));
    }
    ["conj", "@cl"].iter().find_map(|h| t.strip_prefix(h)).is_some_and(|r| r.trim().starts_with('(') && named(bare(r.trim()), sheet, false))
}

/// 集合を並べた集合か
fn nested(t: &str) -> bool {
    t.strip_prefix('⦃').is_some_and(|i| i.contains(['⦃', '∅']))
}

/// `text` の頭か終わりの、名前 1 つ
fn word(text: &str, first: bool) -> &str {
    let part = |c: char| c.is_alphanumeric() || matches!(c, '_' | '{' | '}');
    if first {
        let t = text.trim_start();
        &t[..t.find(|c| !part(c)).unwrap_or(t.len())]
    } else {
        let t = text.trim_end();
        &t[t.rfind(|c| !part(c)).map_or(0, |k| k + t[k..].chars().next().map_or(1, char::len_utf8))..]
    }
}

/// 位置で集合と決まるか
fn position(line: &str, a: usize, b: usize, sheet: &[String]) -> bool {
    let (left, right) = (line[..a].trim_end(), line[b..].trim_start());
    let (before, after) = (left.chars().next_back(), right.chars().next());
    let beside = |c: Option<char>| c.is_some_and(|c| SETS.contains(c));
    if beside(before) || beside(after) || matches!(before, Some('∈' | '∉')) || matches!(after, Some('∋')) {
        return true;
    }
    // ∅・波括弧の並びとの等号（数の等式 {2.5}=0.5・{a}={b} は小数部分のまま）
    let plain = |t: &str| t.trim_matches([' ', '(', ')']) == "∅" || bare(t.trim()).starts_with('⦃') && bare(t.trim()).ends_with('⦄');
    // B={1} の行があるときの {1}=B
    let set = |t: &str| plain(t) || named(t.trim(), sheet, false) || summed(t, sheet) || operated(t, sheet);
    let whole = |side: &str| !side.contains(['=', '≠', '<', '>', '≤', '≥', ',']);
    if matches!(after, Some('=' | '≠')) && left.is_empty() {
        let other = &right[after.map_or(0, char::len_utf8)..];
        if whole(other) && set(other) {
            return true;
        }
    }
    if matches!(before, Some('=' | '≠')) && right.is_empty() {
        let other = &left[..left.len() - before.map_or(0, char::len_utf8)];
        if whole(other) && (plain(other) || summed(other, sheet) || operated(other, sheet)) {
            return true;
        }
        // A_(n)={n}: 大文字の名前の番号つきの集合
        if before == Some('=') && other.trim().starts_with(|c: char| c.is_ascii_uppercase()) && other.trim().chars().nth(1) == Some('_') && other.trim_end().ends_with(')') && !other.contains(' ') {
            return true;
        }
    }
    // {1}∈T: T が集合の集合
    if matches!(after, Some('∈' | '∉')) {
        let of = right[after.map_or(0, char::len_utf8)..].trim_start();
        return named(word(of, true), sheet, true) || nested(bare(of)) || of.starts_with("{cal_P}");
    }
    // A×{3}: 相手が集合の名前か、波括弧の並び
    if after == Some('×') && (right['×'.len_utf8()..].trim_start().starts_with('⦃') || named(word(&right['×'.len_utf8()..], true), sheet, false)) {
        return true;
    }
    if before == Some('×') && (left[..left.len() - '×'.len_utf8()].trim_end().ends_with('⦄') || named(word(&left[..left.len() - '×'.len_utf8()], false), sheet, false)) {
        return true;
    }
    // 集合を受ける命令の中身の全部
    let call = left.strip_suffix('(').map(str::trim_end).filter(|_| after == Some(')'));
    if call.is_some_and(|c| ["@cl", "@interior", "@ext", "{cal_P}", "{wp}", "^(-1)", "∂"].iter().any(|n| c.ends_with(n))) {
        return true;
    }
    // ⋃_n {n}
    if before == Some(')') {
        let open = left.match_indices('(').map(|m| m.0).find(|&k| matching(&left[k..]) == Some(left.len() - k - 1));
        return open.is_some_and(|k| ["@bigcup", "@bigcap"].iter().any(|n| left[..k].trim_end().ends_with(n)));
    }
    false
}

/// 行の `@fracpart(…)` のうち、集合と決まるものを `⦃…⦄` に
pub(super) fn open(line: &str, sheet: &[String]) -> Option<String> {
    line.contains(NAME).then(|| placed(line, |t, a, b| position(t, a, b, sheet)))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_texts() {
        assert_eq!(as_set("@fracpart((0,0))").as_deref(), Some("⦃(0,0)⦄"));
        assert_eq!(as_set("⦃2⦄"), None);
        for t in ["⦃0⦄", "@fracpart(0)", "@fracpart ( 0 )", "⦃{vec_0}⦄", "@fracpart((0,0,0))", "@fracpart(O)"] {
            assert!(zero(t), "{t}");
        }
        for t in ["0", "⦃1⦄", "⦃0,0⦄", "@fracpart((0,1))", "@fracpart(0)+1", "∅"] {
            assert!(!zero(t), "{t}");
        }
    }

    #[test]
    fn positions() {
        let sheet: Vec<String> = ["A=⦃1,2⦄", "T=⦃∅,⦃1⦄⦄", "a=2"].map(String::from).to_vec();
        let read = |t: &str| open(t, &sheet).unwrap_or_else(|| t.to_string()).replace(' ', "");
        for (from, to) in [
            ("@fracpart(2) ⊆A", "⦃2⦄⊆A"),
            ("A× @fracpart(3)", "A×⦃3⦄"),
            ("@fracpart(3) ×A", "⦃3⦄×A"),
            ("@fracpart(1) ∈T", "⦃1⦄∈T"),
            ("@fracpart(2) ≠∅", "⦃2⦄≠∅"),
            ("@interior ( @fracpart(2) )", "@interior(⦃2⦄)"),
            ("A_(n)= @fracpart(n)", "A_(n)=⦃n⦄"),
            ("@bigcup(n; 1<=n<=3) @fracpart(n)", "@bigcup(n;1<=n<=3)⦃n⦄"),
            ("f^(-1)( @fracpart(4) )", "f^(-1)(⦃4⦄)"),
            ("@fracpart(1) ∪ @fracpart(2) =⦃1,2⦄", "⦃1⦄∪⦃2⦄=⦃1,2⦄"),
            ("A-A= @fracpart(1)", "A-A=⦃1⦄"),
            ("@fracpart(1) =2A+1", "⦃1⦄=2A+1"),
        ] {
            assert_eq!(read(from), to, "{from}");
        }
        // 小数部分のまま
        for t in ["y= @fracpart(x)", "a-1= @fracpart(3)", "@fracpart(2.5) =0.5", "@fracpart(a) = @fracpart(b)", "@fracpart(x) <1", "f(x)= @fracpart(x)", "a× @fracpart(3)", "@fracpart(1) ∈A", "a_(n)= @fracpart(n)", "f( @fracpart(2) )", "(n) @fracpart(x)"] {
            assert_eq!(read(t), t.replace(' ', ""), "{t}");
        }
    }
}
