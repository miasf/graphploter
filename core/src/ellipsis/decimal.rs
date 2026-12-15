//! 循環小数（計画 `docs/plan-ellipsis.md` = 文書 19 の EL7・D17）。
//!
//! 小数のすぐ後ろの …（`0.333…`・`1.2333…`）と、小数のすぐ後ろの上線（LaTeX の `0.\overline{142857}`・`0.1\overline{6}`。
//! `latex.ts` は上線を `conj(…)` にするので、計算エンジンの文字では `0. conj(142857)`・`0.1 conj(6)`）を、
//! 字句の段で分数 `(p/q)` の字句に置き換える。分数の字句にするので、値は分数の値（f64 の割り算 1 回）、
//! 厳密値は今の道がそのまま既約分数を出す。
//!
//! くり返しの探し方（EL7 の「やること」）: 小数点の後の桁 $d_1 \dots d_n$ の終わりで、長さ $q$ のくり返しが 2 回以上
//! （$q = 1$ なら 3 桁以上）続く最小の $q$ を探す。くり返しは左へ伸ばせるだけ伸ばし、残りを前の桁 $s$ 個とする。値は
//! $\frac{\text{前の桁とくり返し 1 回の数} - \text{前の桁の数}}{10^s(10^q - 1)}$。読めなければ D17 の誤り（近似値にしない）。
//!
//! 上線の形は、小数の字句（小数点を含む数字だけ）のすぐ後ろの `conj(数字だけ)` に限る（`0.5 conj(z)`・`2 conj(3)` は今のまま共役）。

use crate::ellipsis::{record, Reading, Shape};
use crate::parser::{ParseError, Tok, Token};
use dashu::integer::{IBig, UBig};
use dashu::rational::RBig;

/// くり返しの読めない小数の誤りの文（D17）
pub const UNREADABLE: &str =
    "くり返す桁が読めません（循環小数なら 0.333… のように、くり返す桁を 2 回以上（1 桁なら 3 回以上）書いてください。近似の値なら … を消してください）";

/// 小数点の後の桁の終わりのくり返し（前の桁の数 $s$、くり返しの長さ $q$）。無ければ None
pub fn find_period(frac: &str) -> Option<(usize, usize)> {
    let d = frac.as_bytes();
    let n = d.len();
    for q in 1..=n / 2 {
        let need = if q == 1 { 3 } else { 2 * q };
        if n < need || !(n - need + q..n).all(|i| d[i] == d[i - q]) {
            continue;
        }
        // くり返しを左へ伸ばせるだけ伸ばす（0.142857142857… の前の桁は 0 個）
        let mut start = n - need;
        while start > 0 && d[start - 1] == d[start - 1 + q] {
            start -= 1;
        }
        return Some((start, q));
    }
    None
}

/// 整数の部分 `int`・小数点の後の前の桁 `prefix`・くり返す桁 `period` の値（既約分数）
pub fn value(int: &str, prefix: &str, period: &str) -> RBig {
    let num = |s: &str| -> UBig { if s.is_empty() { UBig::ZERO } else { s.parse().unwrap_or(UBig::ZERO) } };
    let head = format!("{int}{prefix}");
    let top = num(&format!("{head}{period}")) - num(&head);
    let ten = UBig::from(10u8);
    let bottom = ten.pow(prefix.len()) * (ten.pow(period.len()) - UBig::ONE);
    RBig::from_parts(IBig::from(top), bottom)
}

/// 読み方の文の LaTeX（`1.2\overline{3} = \frac{37}{30}`）
fn reading(int: &str, prefix: &str, period: &str, r: &RBig) -> Reading {
    let int = if int.is_empty() { "0" } else { int };
    let value = if *r.denominator() == UBig::ONE { r.numerator().to_string() } else { format!(r"\frac{{{}}}{{{}}}", r.numerator(), r.denominator()) };
    Reading { shape: Shape::Decimal, latex: format!(r"{int}.{prefix}\overline{{{period}}} = {value}"), rewritten: value }
}

/// 分数の字句（分母が 1 なら数 1 つ、それ以外は `(p/q)`）
fn fraction_tokens(r: &RBig, pos: usize) -> Vec<Token> {
    let p = Tok::Num(r.numerator().to_f64().value());
    if *r.denominator() == UBig::ONE {
        return vec![Token { tok: p, pos }];
    }
    let q = Tok::Num(r.denominator().to_f64().value());
    [Tok::LParen, p, Tok::Slash, q, Tok::RParen].into_iter().map(|tok| Token { tok, pos }).collect()
}

/// 字句の文字（次の字句の手前まで。空白は除く）
fn text_of(chars: &[char], toks: &[Token], k: usize) -> String {
    let end = toks.get(k + 1).map_or(chars.len(), |t| t.pos);
    chars.get(toks[k].pos..end).unwrap_or(&[]).iter().filter(|c| !c.is_whitespace()).collect()
}

/// 小数の字句（小数点を 1 つ含む数字だけ）なら (整数の部分, 小数点の後の桁)
fn decimal_parts(text: &str) -> Option<(String, String)> {
    let (int, frac) = text.split_once('.')?;
    (int.chars().chain(frac.chars()).all(|c| c.is_ascii_digit())).then(|| (int.to_string(), frac.to_string()))
}

/// 循環小数の字句を分数の字句に置き換える（`parser::parse_with`・`parse_system_with` が … の位置を数える前に呼ぶ）
pub(crate) fn rewrite(src: &str, toks: &mut Vec<Token>) -> Result<(), ParseError> {
    let chars: Vec<char> = src.chars().collect();
    let mut k = 0;
    while k < toks.len() {
        if !matches!(toks[k].tok, Tok::Num(_)) {
            k += 1;
            continue;
        }
        let pos = toks[k].pos;
        // 0.333…: 数の字句と … の間に空白が無いときだけ（今の「小数のすぐ後ろの …」と同じ見分け）
        if matches!(toks.get(k + 1), Some(Token { tok: Tok::Ellipsis, .. })) {
            let dot = toks[k + 1].pos;
            let text: String = chars.get(pos..dot).unwrap_or(&[]).iter().collect();
            if let Some((int, frac)) = decimal_parts(&text) {
                let Some((s, q)) = find_period(&frac) else {
                    return Err(ParseError { message: UNREADABLE.into(), pos: dot });
                };
                let (prefix, period) = (&frac[..s], &frac[s..s + q]);
                let r = value(&int, prefix, period);
                record(reading(&int, prefix, period, &r));
                let new = fraction_tokens(&r, pos);
                let len = new.len();
                toks.splice(k..k + 2, new);
                k += len;
                continue;
            }
        }
        // 0.1 conj(6)（LaTeX の 0.1\overline{6}）
        let conj = matches!(
            toks.get(k + 1..k + 5),
            Some([Token { tok: Tok::Func(crate::functions::Func::Conj), .. }, Token { tok: Tok::LParen, .. }, Token { tok: Tok::Num(_), .. }, Token { tok: Tok::RParen, .. }])
        );
        if conj {
            let period = text_of(&chars, toks, k + 3);
            if let (Some((int, prefix)), true) = (decimal_parts(&text_of(&chars, toks, k)), !period.is_empty() && period.chars().all(|c| c.is_ascii_digit())) {
                let r = value(&int, &prefix, &period);
                record(reading(&int, &prefix, &period, &r));
                let new = fraction_tokens(&r, pos);
                let len = new.len();
                // 上線の後ろの …（0.\overline{3}\ldots）は同じ意味の重ね書きなので一緒に消す
                let end = if matches!(toks.get(k + 5), Some(Token { tok: Tok::Ellipsis, .. })) { k + 6 } else { k + 5 };
                toks.splice(k..end, new);
                k += len;
                continue;
            }
        }
        k += 1;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frac(int: &str, frac: &str) -> Option<String> {
        find_period(frac).map(|(s, q)| value(int, &frac[..s], &frac[s..s + q]).to_string())
    }

    #[test]
    fn periods() {
        assert_eq!(find_period("333"), Some((0, 1)));
        assert_eq!(find_period("1666"), Some((1, 1)));
        assert_eq!(find_period("142857142857"), Some((0, 6)));
        assert_eq!(find_period("12121"), Some((0, 2)));
        // 1 桁のくり返しは 3 桁以上、2 桁以上のくり返しは 2 回以上
        assert_eq!(find_period("3"), None);
        assert_eq!(find_period("33"), None);
        assert_eq!(find_period("14159"), None);
        assert_eq!(find_period("1212"), Some((0, 2)));
    }

    #[test]
    fn values() {
        assert_eq!(frac("0", "333").as_deref(), Some("1/3"));
        assert_eq!(frac("0", "999").as_deref(), Some("1"));
        assert_eq!(frac("1", "2333").as_deref(), Some("37/30"));
        assert_eq!(frac("", "1666").as_deref(), Some("1/6"));
        assert_eq!(frac("12", "0999").as_deref(), Some("121/10"));
        // 上線の形（前の桁とくり返しをそのまま）
        assert_eq!(value("0", "1", "0").to_string(), "1/10");
        assert_eq!(value("0", "", "09").to_string(), "1/11");
    }
}
