//! 式の中の逆関数 $f^{-1}(3)$・$g(g^{-1}(x))$・$(f^{-1})'(2)$（文書 36 の RG9）。
//!
//! 逆関数は「$f(y)=x$ を満たす y」なので、条件で決める写像の行 `y=f⁻¹(x):⇔f(y)=x` と同じ。その行を 1 つ足し、使っている所を名前に替えて、
//! ほかの写像と同じ道（1 つに決まる・2 つ以上ある・無い x がある・決められない）へ渡す。だから $f(x)=x^2$ の $f^{-1}(4)$ は、黙って 2 を選ばず
//! 「1 つに決まりません」になる。条件で決めた写像 `y=g(x):⇔φ` の逆は、同じ φ を y を引数にして読むだけ。
//!
//! 前からある読みは変えない: `y=f^(-1)(x)` の行（$f(y)=x$ の曲線）と、集合の逆像 `f^(-1)(B)`・`f^(-1)[0,1]`。

use super::{read, Scan};
use crate::eval::Params;
use crate::parser::Tok;

/// 逆関数の名前の印（利用者の書けない字。`f` の逆は `fᵢₙᵥ`）。見せる名前は [`crate::expand::pretty_name`] が $f^{-1}$ に
pub(crate) const MARK: &str = "ᵢₙᵥ";

/// 逆関数のありそうな行か（字の並びだけの早い見分け）
pub(super) fn maybe(line: &str) -> bool {
    line.contains("^(-1)")
}

/// 字句 `k` が `f^(-1)` の f なら、その後の字句の番号
fn power(s: &Scan, k: usize) -> Option<usize> {
    let Some(Tok::Var(_)) = s.tok(k) else { return None };
    let end = s.close(k + 2)?;
    (s.tok(k + 2) == Some(&Tok::LParen) && end == k + 5 && s.chars(s.end(k), s.end(end)).split_whitespace().collect::<String>() == "^(-1)").then_some(end + 1)
}

/// 引数が集合か（`{1,2}`・区間・大文字の名前と、その像 `f(A)`・`A∩B`）。逆像はそのままの読みで
fn set(arg: &str) -> bool {
    let a = arg.trim();
    let capital = |n: &str| n.chars().next().is_some_and(char::is_uppercase) && n.chars().skip(1).all(|c| c == '_' || c.is_ascii_digit());
    a.contains(['⦃', '[', '∪', '∩', '∅', '∖']) || capital(a) || Scan::new(a).is_some_and(|s| s.names().iter().any(|n| capital(n)))
}

/// 丸括弧の 2 つの数 `(1,4)` か: 値が数の関数の逆像なら、開区間（文書 42 の ST3）
fn pair(arg: &str) -> bool {
    let a = arg.trim();
    let whole = crate::views::set_of_sets::matching(a).is_some_and(|e| e + 1 == a.len()) && a.starts_with('(');
    whole && crate::views::split_args(&a[1..a.len() - 1]).is_some_and(|v| v.len() == 2)
}

/// `y=f^(-1)(x)` の形（片側がそれだけで、もう片側が座標の文字）か、`f^(-1)(x)=(x-1)/2` の形（引数が文字の、左辺の全体）か
fn curve(s: &Scan, k: usize, end: usize) -> bool {
    let n = s.len_tokens();
    let eq = |j: usize| s.tok(j) == Some(&Tok::Rel(crate::parser::Rel::Eq));
    let coordinate = |j: usize| matches!(s.tok(j), Some(Tok::Var(v)) if matches!(v.as_str(), "x" | "y" | "z"));
    k == 0 && eq(end + 1) && coordinate(end - 1) && s.chars(s.start(end - 2), s.end(end - 2)).trim() == "(" || k == 2 && coordinate(0) && eq(1) && end + 1 == n || k == 0 && end + 3 == n && eq(end + 1) && coordinate(end + 2)
}

/// 行の中の逆関数を名前に替えた文と、使った関数の名前。`finite`: 有限の位相の行がある一覧（1 要素の集合の逆像 f⁻¹({2}) は、小数部分と同じ字で届く）
fn renamed(line: &str, known: &dyn Fn(&str) -> bool, points: &dyn Fn(&str) -> bool, finite: bool) -> Option<(String, Vec<String>)> {
    let s = Scan::new(line)?;
    let (mut out, mut from, mut used) = (String::new(), 0, Vec::new());
    for k in 0..s.len_tokens() {
        let (Some(Tok::Var(f)), Some(next)) = (s.tok(k), power(&s, k)) else { continue };
        if !known(f) {
            continue;
        }
        let (start, stop) = match s.tok(next) {
            Some(Tok::LParen) => {
                let end = s.close(next)?;
                let args = s.arguments(next, end);
                if args.len() != 1 || set(&args[0]) || pair(&args[0]) && !points(f) || finite && args[0].trim().starts_with("@fracpart") || curve(&s, k, end) {
                    continue;
                }
                (s.start(k), s.start(next))
            }
            // (f⁻¹)'(2)
            Some(Tok::RParen) if k > 0 && s.tok(k - 1) == Some(&Tok::LParen) && s.tok(next + 1) == Some(&Tok::Prime) => (s.start(k - 1), s.end(next)),
            _ => continue,
        };
        out.push_str(&s.chars(from, start));
        out.push_str(&format!(" {{{f}{MARK}}}"));
        from = stop;
        if !used.contains(f) {
            used.push(f.clone());
        }
    }
    out.push_str(&s.chars(from, s.len()));
    (!used.is_empty()).then_some((out, used))
}

/// 同じ逆関数の別の書き方を `f^(-1)(…)` にそろえた行: 括弧つき `(f^(-1))(3)`・名前だけの定義 `g=f^(-1)`・合成の逆 `(g∘f)^(-1)(x)`。
/// 合成は、足した定義 `gₒf(x)=g(f(x))`（`made` に入れる）の逆で
fn plain(line: &str, known: &dyn Fn(&str) -> bool, made: &mut Vec<String>) -> String {
    let Some(s) = Scan::new(line) else { return line.to_string() };
    let var = |k: usize| match s.tok(k) {
        Some(Tok::Var(v)) if known(v) => Some(v.as_str()),
        _ => None,
    };
    let n = s.len_tokens();
    // g=f^(-1)
    if let (Some(Tok::Var(g)), Some(Tok::Rel(crate::parser::Rel::Eq)), Some(f)) = (s.tok(0), s.tok(1), var(2)) {
        if power(&s, 2) == Some(n) && !matches!(g.as_str(), "x" | "y" | "z") {
            return format!("{}(x)= {{{f}}}^(-1)(x)", s.chars(0, s.end(0)));
        }
    }
    let (mut out, mut from) = (String::new(), 0);
    for k in 1..n {
        if s.tok(k - 1) != Some(&Tok::LParen) || s.start(k - 1) < from {
            continue;
        }
        let Some(f) = var(k) else { continue };
        // (f^(-1))(3)
        if power(&s, k).is_some_and(|e| s.tok(e) == Some(&Tok::RParen) && s.tok(e + 1) == Some(&Tok::LParen)) {
            out.push_str(&s.chars(from, s.start(k - 1)));
            out.push_str(&format!(" {{{f}}}^(-1)"));
            from = s.end(power(&s, k).unwrap_or(k));
            continue;
        }
        // (g∘f)^(-1)
        let Some(end) = s.close(k - 1) else { continue };
        let ring = |j: usize| s.chars(s.start(j), s.end(j)).trim() == "∘";
        let names: Vec<&str> = (k..end).step_by(2).map_while(&var).collect();
        if names.len() < 2 || (end - k) % 2 == 0 || names.len() != (end - k) / 2 + 1 || !(k + 1..end).step_by(2).all(ring) {
            continue;
        }
        let tail: String = s.chars(s.end(end), s.len()).chars().filter(|c| !c.is_whitespace()).take(5).collect();
        if tail != "^(-1)" {
            continue;
        }
        let name = names.join("ₒ");
        let body = names.iter().rev().fold("x".to_string(), |x, f| format!(" {{{f}}}({x})"));
        let rule = format!("{{{name}}}(x)={body}");
        if !made.contains(&rule) {
            made.push(rule);
        }
        out.push_str(&s.chars(from, s.start(k - 1)));
        out.push_str(&format!(" {{{name}}}"));
        from = s.end(end);
    }
    out.push_str(&s.chars(from, s.len()));
    out
}

/// 一覧の行 `src` と、これから読む行 `rows` の逆関数を名前に替え、その名前を決める条件の行を足す。無ければ None
pub(super) fn written(src: &str, rows: &[String], params: &Params) -> Option<(String, Vec<String>)> {
    let functions: Vec<String> = src.lines().chain(rows.iter().map(String::as_str)).filter_map(|l| crate::parser::definition_head(l.trim())).filter(|h| h.1.len() == 1).map(|h| h.0).collect();
    let mut made = Vec::new();
    let mut each = |l: &str| if maybe(l) { plain(l, &|f| functions.iter().any(|g| g == f), &mut made) } else { l.to_string() };
    let mut lines: Vec<String> = src.lines().map(&mut each).collect();
    let rows: Vec<String> = rows.iter().map(|r| each(r)).collect();
    lines.extend(made);
    renamed_all(&lines.join("\n"), &rows, params)
}

fn renamed_all(src: &str, rows: &[String], params: &Params) -> Option<(String, Vec<String>)> {
    let lines: Vec<&str> = src.lines().chain(rows.iter().map(String::as_str)).map(str::trim).collect();
    // 関数の名前 → 逆の条件の行
    let rule = |f: &str| -> Option<String> {
        lines.iter().find_map(|l| {
            let own = |arg: &str, value: &str, body: &str| format!("{}= {{{f}{MARK}}}({}):⇔{body}", crate::views::written(value), crate::views::written(arg));
            if super::maybe(l) {
                let m = read(l).filter(|m| m.name == f && m.args.len() == 1)?;
                return Some(own(&m.value, &m.args[0], &m.body));
            }
            let (name, args) = crate::parser::definition_head(l)?;
            let [x] = args.as_slice() else { return None };
            if name != f {
                return None;
            }
            let body = l.split_once('=')?.1;
            let names = Scan::new(body)?.names();
            let t = ["t", "s", "u", "v", "w"].into_iter().find(|t| t != x && !names.iter().any(|n| n == t))?;
            // 複素数の一次分数変換は、逆の式で（検算 q11）
            if let Some(inverse) = super::moebius::inverse(body, x, t, params) {
                return Some(format!("{{{f}{MARK}}}({t})={inverse}"));
            }
            Some(own(t, x, &format!("({})={t}", renamed(body, &|n| n != f, &|_| true, false).map_or(body.to_string(), |r| r.0))))
        })
    };
    let known = |f: &str| rule(f).is_some();
    // 値が点の関数（平面の曲線）か
    let points = |f: &str| lines.iter().any(|l| crate::parser::definition_head(l).is_some_and(|h| h.0 == f) && l.split_once('=').is_some_and(|(_, r)| pair(r)));
    let finite = lines.iter().any(|l| crate::views::finite_topology::is_row(l));
    let mut used: Vec<String> = Vec::new();
    let mut change = |l: &str| -> String {
        match if maybe(l) { renamed(l, &known, &points, finite) } else { None } {
            Some((t, names)) => {
                used.extend(names);
                t
            }
            None => l.to_string(),
        }
    };
    let mut out: Vec<String> = src.lines().map(&mut change).collect();
    let rows: Vec<String> = rows.iter().map(|r| change(r)).collect();
    if used.is_empty() {
        return None;
    }
    used.sort();
    used.dedup();
    out.extend(used.iter().filter_map(|f| rule(f)));
    Some((out.join("\n"), rows))
}
