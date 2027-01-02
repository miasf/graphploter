//! 上の行で決めた文字 $e$・$i$: 離心率 $e=\sqrt{1-\frac{b^2}{a^2}}$、電流 $i=\frac VR$。
//!
//! 字句に分ける所は、$e$・$i$ をいつもネイピア数・虚数単位と読む。ほかの行が $e=\dots$ と決めていれば、それを使う行の $e$ は決めた文字なので、
//! 一覧で使っていない文字に置き替えてから読み、答えの文では元の名前に戻す。
//!
//! 置き替えるのは、どの行の $e$・$i$ も決めた文字と読めるときだけ: $e^x$・$e^{i\theta}$ のある一覧、複素数の記号のある一覧、
//! $e=\lim(1+\frac1n)^n$ のようにネイピア数そのものを書いた行、置換の単位元 $e=(1\ 2)$ の一覧では、今までどおりに読む

use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::{Constant, Rel, Tok};
use std::cell::RefCell;

/// 代わりに使う文字（名前・画面の字）。数の文字として読まれるものだけ
const SPARE: [(&str, char); 4] = [("tau", 'τ'), ("nu", 'ν'), ("delta", 'δ'), ("kappa", 'κ')];

thread_local! {
    /// 置き替えた文字: 代わりの名前・画面の字・元の字
    static NAMED: RefCell<Vec<(&'static str, char, char)>> = const { RefCell::new(Vec::new()) };
}

fn letter(c: &Constant) -> Option<char> {
    match c {
        Constant::E => Some('e'),
        Constant::I => Some('i'),
        _ => None,
    }
}

/// 行 `e=…` の右辺（`e` を含まない、数の式）
fn defined(line: &str, c: char) -> Option<String> {
    let t = line.trim();
    if !t.starts_with(c) || t.contains(['⟦', '⦃', '[', ',', ';', '…', '∈', '⇒', '⇔', '<', '>', '\'', '≠']) || ["@lim(", "@sum(", "@forall", "@exists"].iter().any(|w| t.contains(w)) {
        return None;
    }
    let s = Scan::new(t)?;
    let own = |k: usize| matches!(s.tok(k), Some(Tok::Const(x)) if letter(x) == Some(c));
    if !own(0) || s.tok(1) != Some(&Tok::Rel(Rel::Eq)) {
        return None;
    }
    let plain = (2..s.len_tokens()).all(|k| !own(k) && !matches!(s.tok(k), Some(Tok::Rel(_)))
        // 巡回置換 (1 2)
        && !(matches!(s.tok(k), Some(Tok::Num(_))) && matches!(s.tok(k + 1), Some(Tok::Num(_)))));
    let right = s.from(2).trim().to_string();
    // e=2.718 は、ネイピア数の近似値
    let napier = c == 'e' && right.parse::<f64>().is_ok_and(|v| (v - std::f64::consts::E).abs() < 0.05);
    (plain && !right.is_empty() && !napier).then_some(right)
}

/// 行の中の $c$ が、どれも決めた文字と読めるか（出てこなければ読める）
fn plain(line: &str, c: char) -> bool {
    if c == 'i' && (line.contains('ℂ') || ["conj(", "Re ", "Re(", "Im ", "Im(", "arg(", "arg ", "@res", "{d_z}", "{Arg}", "{Log}"].iter().any(|w| line.contains(w))) {
        return false;
    }
    let Some(s) = Scan::new(line) else { return !line.contains(c) };
    (0..s.len_tokens()).all(|k| match s.tok(k) {
        // 束縛した番号 i は、変数の字句になる
        Some(Tok::Var(n)) => n.chars().ne([c]),
        Some(Tok::Const(x)) if letter(x) == Some(c) => match s.tok(k + 1) {
            // e^2 は決めた文字の 2 乗。e^x・e^(-t) はネイピア数
            Some(Tok::Caret) => {
                let (from, to) = match s.tok(k + 2) {
                    Some(Tok::LParen) => match s.close(k + 2) {
                        Some(e) => (k + 3, e),
                        None => return false,
                    },
                    _ => (k + 2, k + 3),
                };
                c == 'i' || to == from + 1 && matches!(s.tok(from), Some(Tok::Num(v)) if v.fract() == 0.0)
            }
            Some(Tok::LParen | Tok::Prime | Tok::Sub) => c == 'i' && s.tok(k + 1) == Some(&Tok::LParen),
            _ => true,
        },
        _ => true,
    })
}

/// 行の中の $c$ を `by` に（前に名前があれば、関数の呼び出しに見えないように * をはさむ）
fn put(line: &str, c: char, by: &str) -> String {
    let Some(s) = Scan::new(line) else { return line.to_string() };
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        if matches!(s.tok(k), Some(Tok::Const(x)) if letter(x) == Some(c)) {
            out += &s.chars(from, s.start(k));
            if by.starts_with('(') && k > 0 && matches!(s.tok(k - 1), Some(Tok::Var(_) | Tok::Const(_))) {
                out.push('*');
            }
            out += by;
            from = s.start(k) + 1;
        }
    }
    out + &s.chars(from, s.len())
}

/// 一覧 `src` と読む行 `rows` の、決めた $e$・$i$ を代わりの文字に。変わった一覧
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    let listed = |w: &str| src.contains(w) || rows.iter().any(|r| r.contains(w));
    let kept = NAMED.with(|n| n.borrow().iter().any(|(name, ..)| listed(&format!("{{{name}}}"))));
    if !kept {
        NAMED.with(|n| n.borrow_mut().clear());
    }
    let mut lines: Option<Vec<String>> = None;
    for c in ['e', 'i'] {
        let now: Vec<String> = lines.clone().unwrap_or_else(|| src.lines().map(String::from).collect());
        // 決める行そのものを読むときは、そのまま
        let given = |l: &&String| defined(l, c).is_some() && !rows.iter().any(|r| r.trim() == l.trim());
        let heads = now.iter().filter(given).count();
        if heads != 1 || !rows.iter().chain(&now).all(|l| plain(l, c)) || !rows.iter().any(|r| uses(r, c, &now)) {
            continue;
        }
        // 数だけの e=2 は、値を入れる（決める行そのものは残す）
        let value = now.iter().filter(given).find_map(|l| defined(l, c)).filter(|r| Scan::new(r).is_some_and(|s| s.names().is_empty()));
        if let Some(v) = value {
            let v = format!("({v})");
            lines = Some(now.iter().map(|l| if defined(l, c).is_some() { l.clone() } else { put(l, c, &v) }).collect());
            let told = match v.trim_matches(['(', ')']).parse::<f64>() {
                Ok(n) => format!("ほかの行で決めた数 {n}"),
                Err(_) => crate::meanings::constant(&v).map_or_else(|| "ほかの行で決めた数".into(), |n| format!("上の行で決めた数 {c} = {n}")),
            };
            for r in rows.iter_mut() {
                let new = put(r, c, &v);
                if new != *r {
                    let hint = if c == 'e' { "自然対数の底は exp(1)" } else { "虚数単位は √(−1)" };
                    crate::derivatives::told_ahead(&new, vec![format!("{c} は、{told} と読みました（{hint} と書いてください）")]);
                    *r = new;
                }
            }
            continue;
        }
        let taken = |n: &str| params.contains_key(n) || now.iter().chain(rows.iter()).any(|l| Scan::new(l).is_none_or(|s| s.names().iter().any(|m| m == n)));
        let Some((name, sign)) = SPARE.iter().find(|(n, _)| !taken(n) && !NAMED.with(|d| d.borrow().iter().any(|x| x.0 == *n))) else { continue };
        let by = format!("{{{name}}}");
        lines = Some(now.iter().map(|l| put(l, c, &by)).collect());
        rows.iter_mut().for_each(|r| *r = put(r, c, &by));
        NAMED.with(|n| n.borrow_mut().push((name, *sign, c)));
    }
    lines.map(|l| l.join("\n"))
}

/// 行 `row` が、文字 $c$ を（$c$ で決めた文字を通してでも）使うか
fn uses(row: &str, c: char, lines: &[String]) -> bool {
    let has = |l: &str| Scan::new(l).is_some_and(|s| (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Const(x)) if letter(x) == Some(c))));
    let mut seen: Vec<String> = Scan::new(row).map(|s| s.names()).unwrap_or_default();
    if has(row) {
        return true;
    }
    let mut left: Vec<&String> = lines.iter().filter(|l| l.trim() != row.trim()).collect();
    while let Some(k) = left.iter().position(|l| Scan::new(l).is_some_and(|s| s.names().iter().any(|n| seen.contains(n)))) {
        let l = left.remove(k);
        if has(l) {
            return true;
        }
        seen.extend(Scan::new(l).map(|s| s.names()).unwrap_or_default());
    }
    false
}

/// 答えの文の、代わりの文字を元の名前に戻す
pub(crate) fn shown(text: String) -> String {
    NAMED.with(|n| n.borrow().iter().fold(text, |t, (_, sign, c)| if t.contains(*sign) { t.replace(*sign, &c.to_string()) } else { t }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opened(lines: &[&str], row: &str) -> (Option<String>, String) {
        NAMED.with(|n| n.borrow_mut().clear());
        let mut rows = [row.to_string()];
        let out = open(&lines.join("\n"), &mut rows, &Params::new());
        (out, rows[0].clone())
    }

    #[test]
    fn a_defined_letter_is_not_the_constant() {
        let (src, row) = opened(&["e=((c)/(a))"], "a^(2)e^(2)=c^(2)");
        assert_eq!((src.as_deref(), row.as_str()), (Some("{tau}=((c)/(a))"), "a^(2){tau}^(2)=c^(2)"));
        assert_eq!(shown("τ = 2".into()), "e = 2");
        let (src, row) = opened(&["i=((V)/(R))", "P=Ri^(2)"], "P=((V^(2))/(R))");
        assert_eq!((src.as_deref(), row.as_str()), (Some("{tau}=((V)/(R))\nP=R{tau}^(2)"), "P=((V^(2))/(R))"));
    }

    #[test]
    fn a_number_is_put_in() {
        let (src, row) = opened(&["e=2", "c=3e"], "c+ae=7e^(2)");
        assert_eq!((src.as_deref(), row.as_str()), (Some("e=2\nc=3(2)"), "c+a*(2)=7(2)^(2)"));
    }

    #[test]
    fn the_constants_stay() {
        for (lines, row) in [
            (vec!["y=e^(x)"], "y'=y"),
            (vec!["e=2"], "e^(x)>0"),
            (vec!["e=(1 2)", "s=(1 2 3)"], "s^(3)=e"),
            (vec!["e=2.718"], "e>2"),
            (vec!["i=2"], "conj(z)=z+i"),
            (vec!["e=3"], "e=3"),
            (vec!["a=3"], "e>2"),
        ] {
            assert_eq!(opened(&lines, row), (None, row.to_string()), "{row}");
        }
    }
}
