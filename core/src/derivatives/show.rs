//! 答えの見せ方: 式の LaTeX と、説明の地の文に書く形

use crate::exact::latex::{to_latex, Style};
use crate::exact::term::Term;

/// 名前の LaTeX（`phi` → `\varphi`、`u1` → `u_{1}`）
pub(super) fn name_latex(name: &str) -> String {
    let n = crate::expand::pretty_name(name);
    let (head, sub) = n.split_once('_').map_or((n.as_str(), ""), |(h, s)| (h, s));
    let head = if head == "phi" { r"\varphi".to_string() } else if head.chars().count() > 1 { format!("\\{head}") } else { head.to_string() };
    if sub.is_empty() { head } else { format!("{head}_{{{sub}}}") }
}

/// 式の、地の文に書く形（長くて書けなければ None）
pub(crate) fn term_text(t: &Term) -> Option<String> {
    words(&to_latex(t, &Style { decimal: false, input: false }))
}

fn group(s: &str) -> Option<(&str, &str)> {
    let s = s.trim_start();
    if !s.starts_with('{') {
        let c = s.chars().next()?;
        return Some((&s[..c.len_utf8()], &s[c.len_utf8()..]));
    }
    let mut depth = 0;
    for (k, c) in s.char_indices() {
        match c {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return Some((&s[1..k], &s[k + 1..]));
        }
    }
    None
}

pub(crate) fn raised(s: &str) -> Option<String> {
    const UP: &str = "⁰¹²³⁴⁵⁶⁷⁸⁹";
    s.chars().map(|c| match c {
        '-' | '−' => Some('⁻'),
        'n' => Some('ⁿ'),
        'T' => Some('ᵀ'),
        c => UP.chars().nth(c.to_digit(10)? as usize),
    }).collect()
}

/// 分数の上下・根号の中を、要るときだけ括弧で囲む
fn wrapped(s: &str, tight: bool) -> String {
    // 分母の 4M は、3/4M だと (3/4)M とも読めるので囲む
    let product = s.chars().filter(|c| c.is_alphabetic()).count() > 1 || (s.starts_with(|c: char| c.is_ascii_digit()) && s.chars().any(char::is_alphabetic));
    let one = s.chars().all(|c| c.is_alphanumeric() || "′πφδεψ⁰¹²³⁴⁵⁶⁷⁸⁹".contains(c)) && !(tight && product);
    if one { s.into() } else { format!("({s})") }
}

/// 座標の θ・φ の文字を、命令の形の名前に
pub(super) fn greek(t: &Term) -> Term {
    let mut names = Vec::new();
    crate::exact::solve::collect_syms(t, &mut names);
    names.sort();
    names.dedup();
    names.iter().fold(t.clone(), |t, n| {
        let l = crate::exact::boolean::name_latex(n);
        if l == *n { t } else { crate::exact::diff::subst(&t, n, &Term::Sym(format!("{{{l}}}"))) }
    })
}

/// LaTeX の式を、地の文の形に（分数・根号・指数・積分・ギリシャ文字）。知らない命令があれば None
pub(crate) fn words(latex: &str) -> Option<String> {
    let mut out = String::new();
    let mut s = latex;
    while let Some(c) = s.chars().next() {
        let Some(command) = s.strip_prefix('\\') else {
            s = &s[c.len_utf8()..];
            match c {
                '-' => out.push('−'),
                '^' => {
                    let (e, rest) = group(s)?;
                    let e = words(e)?;
                    out.push_str(&raised(&e).unwrap_or_else(|| format!("^{}", wrapped(&e, true))));
                    s = rest;
                }
                '_' => {
                    let (e, rest) = group(s)?;
                    let e = words(e)?;
                    out.push_str(&if e.chars().count() == 1 { format!("_{e}") } else { format!("_{{{e}}}") });
                    s = rest;
                }
                '{' | '}' | ' ' => {}
                '\'' => out.push('′'),
                ',' => out.push_str(", "),
                c => out.push(c),
            }
            continue;
        };
        let end = command.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(command.len());
        if end == 0 {
            // \, \; \! \  の間
            s = &command[command.chars().next()?.len_utf8()..];
            if !out.ends_with(' ') {
                out.push(' ');
            }
            continue;
        }
        let name = &command[..end];
        s = command[end..].trim_start();
        let greek = crate::expand::screen_name(name);
        match name {
            "left" | "right" | "displaystyle" => {}
            "frac" => {
                let (a, rest) = group(s)?;
                let (b, rest) = group(rest)?;
                out.push_str(&format!("{}/{}", wrapped(&words(a)?, false), wrapped(&words(b)?, true)));
                s = rest;
                if s.chars().next().is_some_and(|c| c.is_alphanumeric() || c == '\\') && !s.starts_with("\\right") {
                    out.push(' ');
                }
            }
            "sqrt" => {
                let (a, rest) = group(s)?;
                out.push('√');
                out.push_str(&wrapped(&words(a)?, true));
                s = rest;
            }
            "operatorname" | "mathrm" | "mathsf" | "text" => {
                let (a, rest) = group(s)?;
                out.push_str(a);
                s = rest;
            }
            "int" => {
                // ∫[a, b]
                let mut ends = [String::new(), String::new()];
                for _ in 0..2 {
                    let k = usize::from(s.starts_with('^'));
                    if let Some(rest) = s.strip_prefix(['_', '^']) {
                        let (e, rest) = group(rest)?;
                        ends[k] = words(e)?;
                        s = rest;
                    }
                }
                out.push_str(&format!("∫[{}, {}] ", ends[0], ends[1]));
            }
            "sin" | "cos" | "tan" | "ln" | "log" | "exp" | "sinh" | "cosh" | "tanh" | "det" | "tr" | "arctan" => {
                if out.ends_with(|c: char| c.is_alphanumeric()) {
                    out.push(' ');
                }
                out.push_str(name);
                if !s.starts_with(['^', '(', '\\', '{']) || s.starts_with("\\frac") {
                    out.push(' ');
                }
            }
            "cdot" => out.push('·'),
            "infty" => out.push('∞'),
            "varphi" => out.push('φ'),
            _ if greek != name => out.push_str(&greek),
            _ => return None,
        }
    }
    let out = out.replace("′′′", "‴").replace("′′", "″");
    let s = out.split_whitespace().collect::<Vec<_>>().join(" ");
    (s.chars().count() <= 160).then_some(s)
}
