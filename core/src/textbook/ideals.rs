//! 整数の環のイデアルを括弧の数で書いた行 $(4)+(6)=(2)$・$(4)\cap(6)=(12)$・$(2)+(3)=\mathbb Z$・$(6)\subseteq(2)$・$(2)(3)=(6)$。
//!
//! $(n)$ を $n\mathbb Z$ に、積 $(a)(b)$ を $ab\mathbb Z$ に直すと、整数の集合の文になる。数の計算とも読める行 $(1)+(2)=(3)$ は、
//! 数として真なら数のまま（イデアルと読むのは、$\cap$・$\subseteq$・$\mathbb Z$ があるか、和があって数としては偽の行）

use crate::generic::Scan;
use crate::parser::{Rel, Tok};
use crate::views::set_of_sets::split;

pub(crate) const NOTE: &str = "(n) は、n の倍数の全体のイデアル nℤ と読みました（数の計算としては読んでいません）";

/// 括弧の整数の積 `(2)(3)`・`ℤ`・`4ℤ` を、`6ℤ` に。括弧の数があったか・その値も
fn factor(t: &str) -> Option<(String, Option<i64>)> {
    let t: String = t.chars().filter(|c| !c.is_whitespace()).collect();
    if let Some(k) = t.strip_suffix('ℤ') {
        return (k.is_empty() || k.bytes().all(|b| b.is_ascii_digit())).then_some((t, None));
    }
    let inner = t.strip_prefix('(')?.strip_suffix(')')?;
    let product = inner.split(')').enumerate().try_fold(1i64, |all, (k, p)| {
        let p = if k == 0 { p } else { p.trim_start_matches(['·', '*']).strip_prefix('(')? };
        let digits = p.strip_prefix('-').unwrap_or(p);
        (!digits.is_empty() && digits.len() < 10 && digits.bytes().all(|b| b.is_ascii_digit())).then(|| p.parse::<i64>().ok())??.checked_mul(all)
    })?;
    let set = match product.unsigned_abs() {
        0 => "⦃0⦄".to_string(),
        1 => "ℤ".to_string(),
        n => format!("{n}ℤ"),
    };
    Some((set, Some(product)))
}

/// 辺を直した文と、数として読んだ値（和だけの辺のとき）
fn side(t: &str) -> Option<(String, Option<i64>)> {
    let mut out = String::new();
    let mut sum = Some(0i64);
    for (k, meet) in split(t, |c| c == '∩').iter().enumerate() {
        if k > 0 {
            out.push('∩');
            sum = None;
        }
        let terms: Vec<(String, Option<i64>)> = split(meet, |c| c == '+').iter().map(|f| factor(f)).collect::<Option<_>>()?;
        sum = sum.and_then(|all| terms.iter().try_fold(all, |s, t| s.checked_add(t.1?)));
        let one = terms.iter().map(|t| t.0.as_str()).collect::<Vec<_>>().join("+");
        out += &if terms.len() > 1 && t.contains('∩') { format!("({one})") } else { one };
    }
    Some((out, sum))
}

/// イデアルの文なら、整数の集合の文に
pub(crate) fn read(line: &str) -> Option<String> {
    if !line.contains('(') || line.contains(['@', '⦃', '{', ',', '∣']) {
        return None;
    }
    let s = Scan::new(line)?;
    let at = s.find_outside(|t| matches!(t, Tok::Rel(Rel::Eq) | Tok::Sym('≠' | '⊆' | '⊂' | '⊇' | '⊊')))?;
    let sign = s.chars(s.start(at), s.end(at));
    let (l, r) = (side(&s.chars(0, s.start(at)))?, side(&s.from(at + 1))?);
    let marked = line.contains(['ℤ', '∩', '⊆', '⊂', '⊇', '⊊']);
    // 数の等式として真の行・和の無い行 (2)(3)=(7) は、数の計算
    let numbers = !marked && (!line.contains('+') || l.1 == r.1 || sign.trim() != "=");
    (!numbers).then(|| format!("{}{}{}", l.0, sign.trim(), r.0)).filter(|t| line.contains('(') && *t != line)
}

/// 行と一覧の、イデアルの文を開く
pub(crate) fn open(rows: &mut [String]) -> bool {
    let mut hit = false;
    for r in rows.iter_mut() {
        if let Some(t) = read(r) {
            *r = t;
            hit = true;
        }
    }
    hit
}

#[cfg(test)]
mod tests {
    use super::read;

    #[test]
    fn numbers_in_brackets_become_ideals() {
        let shown = |t: &str| read(t).unwrap_or_default();
        assert_eq!(shown("(4)+(6)=(2)"), "4ℤ+6ℤ=2ℤ");
        assert_eq!(shown("(4)∩(6)=(12)"), "4ℤ∩6ℤ=12ℤ");
        assert_eq!(shown("(2)+(3)=ℤ"), "2ℤ+3ℤ=ℤ");
        assert_eq!(shown("(2)+(3)=(1)"), "2ℤ+3ℤ=ℤ");
        assert_eq!(shown("(6)⊆(2)"), "6ℤ⊆2ℤ");
        assert_eq!(shown("(2)(3)=(2)∩(3)"), "6ℤ=2ℤ∩3ℤ");
        // 数の計算
        for t in ["(1)+(2)=(3)", "(2)(3)=(6)", "(2)=(3)", "(x)+(2)=(3)", "(1,2)+(3)=ℤ", "3+(4)=(6)"] {
            assert_eq!(shown(t), "", "{t}");
        }
    }
}
