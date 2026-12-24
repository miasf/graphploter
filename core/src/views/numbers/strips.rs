//! 実数の全体を伸ばして足した複素数の集合 $\mathbb R+i\mathbb R$・$\mathbb R+i\mathbb Z$・$1+i\mathbb R$（文書 34 の NS4）: 式の集合
//! `⦃x+i*y∣x∈ℝ,y∈ℝ⦄` に書き直して、複素数の集合の道（`views/complex_sets.rs`）に渡す。
//!
//! 読むのは、項が「係数 · 数の集合」か数の和で、ℝ があるか、ℚ と、ほかの集合があり、どれかの係数か数が虚数単位を含むもの。
//! どちらも無い $\mathbb Z+i\mathbb Z$ は平面の格子（`scaled.rs`）。成分がどちらも数の集合で、ℚ のあるものの図は、直積の図（[`product`]）

use super::scaled::{separates, terms};
use crate::parser::{uses_i, Tok};
use crate::views::{matching, Claim, Known};

const SETS: [char; 4] = ['ℝ', 'ℚ', 'ℤ', 'ℕ'];
/// 式の集合の文字（座標の名前なので、スライダーと重ならない）
const NAMES: [&str; 4] = ["x", "y", "u", "v"];

/// 和 1 つを式の集合に（ほかの書き方なら None）
fn builder(text: &str) -> Option<String> {
    if !text.contains(['ℝ', 'ℚ']) || text.contains(|c| separates(c) || "ℂ⦃⟨".contains(c)) {
        return None;
    }
    let (mut value, mut ranges, mut complex) = (Vec::new(), Vec::new(), false);
    for (minus, t) in terms(text)? {
        let sign = if minus { "-1*" } else { "" };
        let spots: Vec<(usize, char)> = t.char_indices().filter(|(_, c)| SETS.contains(c)).collect();
        let front = match spots.as_slice() {
            [] => t.as_str(),
            // 集合の文字の後ろに何も無いもの（ℝ^(2)・ℝ_{>0} は、別の集合）
            [(at, c)] if at + c.len_utf8() == t.len() => t[..*at].trim().trim_end_matches(['*', '·']).trim(),
            _ => return None,
        };
        let name = spots.first().map(|(_, c)| {
            let n = NAMES.get(ranges.len());
            ranges.extend(n.map(|n| format!("{n}∈{c}")));
            n
        });
        let factor = if front.is_empty() { "1".to_string() } else { front.to_string() };
        let e = crate::parser::parse_with(&factor, &crate::expand::names()).ok()?;
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        // 座標の文字が入った式は、数の集合ではない
        if names.iter().any(|n| crate::equation::coord_index(n).is_some() || crate::equation::is_param_var(n) && !crate::expand::is_slider(n)) {
            return None;
        }
        // f(ℝ)・sin ℝ は像で、倍ではない
        if spots.len() == 1 && matches!(crate::parser::tokenize(front).ok()?.into_iter().rfind(|t| t.tok != Tok::Eof).map(|t| t.tok), Some(Tok::Var(v)) if crate::expand::function_sides(&v).is_some()) {
            return None;
        }
        complex |= uses_i(&e);
        value.push(match name {
            Some(n) => format!("{sign}({factor})*{}", n?),
            None => format!("{sign}({factor})"),
        });
    }
    (complex && (text.contains('ℝ') || ranges.len() > 1)).then(|| format!("⦃{}∣{}⦄", value.join("+"), ranges.join(",")))
}

/// 文の中の和 `ℝ+iℝ` を、式の集合に書き直した文（無ければ None）
pub(super) fn opened(text: &str) -> Option<String> {
    if !text.contains(['ℝ', 'ℚ']) || !text.contains('i') {
        return None;
    }
    let chars: Vec<char> = text.chars().collect();
    let mut found = false;
    let out = open(&chars, &mut found);
    found.then_some(out)
}

fn open(chars: &[char], found: &mut bool) -> String {
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    while k <= chars.len() {
        if k < chars.len() && !separates(chars[k]) {
            k = if "([⦃⟦".contains(chars[k]) { matching(chars, k).map_or(k + 1, |end| end + 1) } else { k + 1 };
            continue;
        }
        out.push_str(&piece(&chars[from..k.min(chars.len())], found));
        out.extend(chars.get(k));
        k += 1;
        from = k;
    }
    out
}

fn piece(chars: &[char], found: &mut bool) -> String {
    let text: String = chars.iter().collect();
    if !text.contains(['ℝ', 'ℚ']) {
        return text;
    }
    if let Some(t) = builder(&text) {
        *found = true;
        return t;
    }
    let (mut out, mut k) = (String::new(), 0);
    while k < chars.len() {
        match if "([⦃⟦".contains(chars[k]) { matching(chars, k) } else { None } {
            Some(end) => {
                out.push(chars[k]);
                out.push_str(&open(&chars[k + 1..end], found));
                out.push(chars[end]);
                k = end + 1;
            }
            None => {
                out.push(chars[k]);
                k += 1;
            }
        }
    }
    out
}

/// 定義の行 `A=ℝ+iℝ` を引き受ける
pub(super) fn claim(line: &str, known: &Known) -> Option<Claim> {
    let (left, right) = line.split_once('=')?;
    let name = crate::expand::set_def_name(left);
    if name.is_empty() || known.params.contains_key(&name) || !crate::expand::definable(&name) || !crate::expand::set_name_form(&name) {
        return None;
    }
    let t = opened(right)?;
    let mut c = Claim::new("数の集合", line, &[&name]);
    c.instead = Some(format!("{left}={t}"));
    Some(c)
}

/// 複素数の集合の行（定義の行も）で、実部と虚部が別々の数の集合を動き、ℚ があるもの {a + bi ∣ a, b ∈ ℚ} を、直積の行 `ℚ×ℚ` に
pub(super) fn product(text: &str) -> Option<String> {
    // 名前だけの行は、その定義から
    let name = crate::views::unwritten(text);
    let named = !text.contains('⦃') && crate::expand::is_set_name(&name) && crate::expand::set_def_written(&name).is_some_and(|s| format!("{s:?}").contains("Numbers('ℚ')"));
    if !named && !(text.contains('ℚ') && text.contains('⦃') && text.contains(['i', 'ℂ'])) {
        return None;
    }
    let (head, set) = match text.split_once('=') {
        Some((left, right)) if !left.contains('⦃') => (format!("{left}="), right),
        _ => (String::new(), text),
    };
    let [a, b] = crate::views::complex_sets::number_sides(set)?;
    [a, b].contains(&'ℚ').then(|| format!("{head}{a}×{b}"))
}

#[cfg(test)]
mod tests {
    use super::opened;

    #[test]
    fn sums_with_the_real_line() {
        assert_eq!(opened("ℝ+iℝ").as_deref(), Some("⦃(1)*x+(i)*y∣x∈ℝ,y∈ℝ⦄"));
        assert_eq!(opened("ℤ-2iℝ").as_deref(), Some("⦃(1)*x+-1*(2i)*y∣x∈ℤ,y∈ℝ⦄"));
        assert_eq!(opened("ℚ+iℚ").as_deref(), Some("⦃(1)*x+(i)*y∣x∈ℚ,y∈ℚ⦄"));
        assert_eq!(opened("2+i∈1+iℝ").as_deref(), Some("2+i∈⦃(1)+(i)*x∣x∈ℝ⦄"));
        for text in ["ℝ", "ℝ∪iℝ^(2)", "ℝ^(2)", "x∈ℝ,i>0", "ℤ+iℤ", "iℚ", "f(x)=i"] {
            assert_eq!(opened(text), None, "{text}");
        }
    }
}
