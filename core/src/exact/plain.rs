//! 厳密値を、説明の地の文に書く形（√2・(1+√5)/2・2√2・ln 2・π/3）にする（文書 33 の TI13）。
//!
//! 並べ方・約分は [`super::latex::to_latex`] が決めた形のまま、出てくる命令（分数・根号・ln・π）だけを文字に直す。
//! ほかの命令の入った式・長い式は None（呼ぶ側は小数だけを書く）

use super::latex::{to_latex, Style};
use super::term::Term;

/// これより長い式は、文の中では読みにくいので書かない
const LONGEST: usize = 14;

/// 数の式の文。地の文に書けない形なら None
pub fn text(t: &Term) -> Option<String> {
    let latex = to_latex(t, &Style { decimal: false, input: false });
    let (s, rest) = run(&latex)?;
    (rest.is_empty() && s.chars().count() <= LONGEST).then_some(s)
}

/// 閉じ括弧か終わりまで読む（読んだ文と、残り）
fn run(mut s: &str) -> Option<(String, &str)> {
    let mut out = String::new();
    while let Some(c) = s.chars().next() {
        if c == '}' {
            break;
        }
        let Some(command) = s.strip_prefix('\\') else {
            s = &s[c.len_utf8()..];
            match c {
                '-' => out.push('−'),
                '^' => {
                    let (e, rest) = group(s)?;
                    out.push_str(&raised(&e)?);
                    s = rest;
                }
                '0'..='9' | 'a'..='z' | '+' | '.' | '(' | ')' => out.push(c),
                ' ' => {}
                _ => return None,
            }
            continue;
        };
        let name = &command[..command.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(command.len())];
        s = command[name.len()..].trim_start();
        match name {
            "frac" => {
                let (a, rest) = group(s)?;
                let (b, rest) = group(rest)?;
                // −(1+√5)/2 の − は分数の外にある
                out.push_str(&format!("{}/{}", wrapped(&a, false), wrapped(&b, true)));
                s = rest;
                // 分数の後ろに続く因子（1/2 √3 など）は、どこまでが分母か分からない
                if s.chars().next().is_some_and(|c| !matches!(c, '+' | '-' | '}' | ')')) {
                    return None;
                }
            }
            "sqrt" => {
                let mut mark = '√';
                if let Some(rest) = s.strip_prefix('[') {
                    let (n, rest) = rest.split_once(']')?;
                    mark = match n {
                        "3" => '∛',
                        "4" => '∜',
                        _ => return None,
                    };
                    s = rest;
                }
                let (a, rest) = group(s)?;
                out.push(mark);
                out.push_str(&wrapped(&a, true));
                s = rest;
            }
            "pi" => out.push('π'),
            "ln" => {
                if out.ends_with(|c: char| c.is_ascii_digit()) {
                    out.push(' ');
                }
                out.push_str("ln ");
            }
            "left" | "right" => {}
            _ => return None,
        }
    }
    Some((out, s))
}

/// 波括弧の中身と、その後ろ
fn group(s: &str) -> Option<(String, &str)> {
    let (inner, rest) = run(s.strip_prefix('{')?)?;
    Some((inner, rest.strip_prefix('}')?))
}

/// 和（分母なら積も）は括弧でくくる
fn wrapped(s: &str, tight: bool) -> String {
    let mut depth = 0;
    let sum = s.char_indices().any(|(k, c)| {
        depth += i32::from(c == '(') - i32::from(c == ')');
        k > 0 && depth == 0 && matches!(c, '+' | '−')
    });
    let number = s.chars().all(|c| c.is_ascii_digit());
    if sum || tight && !number && s.chars().count() > 1 { format!("({s})") } else { s.into() }
}

/// 肩の数
fn raised(s: &str) -> Option<String> {
    s.chars().map(|c| if c == '−' { Some('⁻') } else { "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(c.to_digit(10)? as usize) }).collect()
}

#[cfg(test)]
mod tests {
    use crate::eval::Params;

    fn text(src: &str) -> Option<String> {
        super::text(&crate::exact::evaluate_term(src, &Params::new()).unwrap().0)
    }

    #[test]
    fn numbers_are_written_as_plain_text() {
        for (src, want) in [
            ("3", "3"),
            ("-1/3", "−1/3"),
            ("sqrt(2)", "√2"),
            ("-sqrt(2)", "−√2"),
            ("sqrt(8)", "2√2"),
            ("sqrt(2)/2", "√2/2"),
            ("(1+sqrt(5))/2", "(1+√5)/2"),
            ("ln(2)", "ln 2"),
            ("2ln(3)", "2 ln 3"),
            ("pi/3", "π/3"),
            ("e^2", "e²"),
            ("2^(1/3)", "∛2"),
        ] {
            assert_eq!(text(src).as_deref(), Some(want), "{src}");
        }
        // √ の中の和は、√ の後ろの括弧だけでくくる
        assert_eq!(text("sqrt(5-2sqrt(2))/4").as_deref(), Some("√(5−2√2)/4"));
        // 地の文に書けない形
        assert_eq!(text("zeta(3)"), None);
        assert_eq!(text("sin(pi/7)"), None);
    }
}
