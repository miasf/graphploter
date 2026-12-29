//! 番号に数を入れた場合分けの成分 `@cases(A_(1,3),1<=2,3<=2;1,1=3;0)` を、当てはまる場合だけにする。
//!
//! ブロック行列を成分の式で書くと（$i\le2,\ j\le2$ なら $A_{ij}$、ほかは 0）、当てはまらない場合の $A_{13}$ は無い成分になる。
//! 当てはまらない場合は読まない。条件に数でないものが残れば、その場合からはそのまま

use crate::generic::Scan;
use crate::parser::{Rel, Tok};
use crate::views::set_of_sets::split;

/// 数だけの条件 `(1)<=2` が成り立つか。数だけでなければ None
fn holds(condition: &str) -> Option<bool> {
    let s = Scan::new(condition)?;
    let plain = |t: &Tok| matches!(t, Tok::Num(_) | Tok::Func(_) | Tok::Plus | Tok::Minus | Tok::Star | Tok::Slash | Tok::Caret | Tok::LParen | Tok::RParen | Tok::Comma | Tok::Mod | Tok::Rel(_) | Tok::Sym('≠'));
    if !(0..s.len_tokens()).all(|k| s.tok(k).is_some_and(plain)) {
        return None;
    }
    let value = |text: &str| crate::expand::isolated(|| crate::equation::eval_constant_complex(text, &crate::eval::Params::new())).ok().filter(|v| v.im == 0.0 && v.re.is_finite()).map(|v| v.re);
    if let [l, r] = split(condition, |c| c == '≠')[..] {
        return Some(value(l)? != value(r)?);
    }
    let signs: Vec<usize> = (0..s.len_tokens()).filter(|k| matches!(s.tok(*k), Some(Tok::Rel(_))) && s.around(*k).is_empty()).collect();
    if signs.is_empty() {
        return None;
    }
    let mut from = 0;
    let mut values = Vec::new();
    for k in &signs {
        values.push(value(&s.chars(from, s.start(*k)))?);
        from = s.end(*k);
    }
    values.push(value(&s.chars(from, s.len()))?);
    Some(signs.iter().zip(values.windows(2)).all(|(k, v)| match s.tok(*k) {
        Some(Tok::Rel(Rel::Eq)) => v[0] == v[1],
        Some(Tok::Rel(Rel::Lt)) => v[0] < v[1],
        Some(Tok::Rel(Rel::Le)) => v[0] <= v[1],
        Some(Tok::Rel(Rel::Gt)) => v[0] > v[1],
        _ => v[0] >= v[1],
    }))
}

/// 場合の並び（括弧の中）から、当てはまらないと分かる場合を除いたもの。1 つに決まれば `Ok(その式)`
fn chosen(inner: &str) -> Option<Result<String, String>> {
    let clauses = split(inner, |c| c == ';');
    let mut kept: Vec<&str> = Vec::new();
    for c in &clauses {
        let parts = split(c, |c| c == ',');
        let (value, conditions) = parts.split_first()?;
        let truths: Vec<Option<bool>> = conditions.iter().map(|c| holds(c)).collect();
        if truths.contains(&Some(false)) {
            continue;
        }
        if kept.is_empty() && truths.iter().all(|t| *t == Some(true)) {
            return Some(Ok((*value).to_string()));
        }
        kept.push(c);
    }
    (!kept.is_empty() && kept.len() < clauses.len()).then(|| Err(kept.join(";")))
}

/// 文の中の場合分けを、当てはまる場合だけに
pub(super) fn settled(text: &str) -> String {
    if !text.contains("@cases") {
        return text.into();
    }
    let Some(s) = Scan::new(text) else { return text.into() };
    let mut out = String::new();
    let (mut from, mut k) = (0, 0);
    while k < s.len_tokens() {
        let end = matches!(s.tok(k), Some(Tok::Op(o)) if o == "cases").then(|| s.close(k + 1)).flatten();
        let Some(end) = end else {
            k += 1;
            continue;
        };
        let inner = settled(&s.chars(s.end(k + 1), s.start(end)));
        out += &s.chars(from, s.start(k));
        out += &match chosen(&inner) {
            Some(Ok(value)) => format!("({})", value.trim()),
            Some(Err(rest)) => format!("@cases({rest})"),
            None => format!("@cases({inner})"),
        };
        from = s.end(end);
        k = end + 1;
    }
    out + &s.chars(from, s.len())
}

#[cfg(test)]
mod tests {
    use super::settled;

    #[test]
    fn only_the_case_that_fits_is_left() {
        assert_eq!(settled("@cases(A_((1),(3)),(1)<=2,(3)<=2;1,(1)=(3);0)"), "(0)");
        assert_eq!(settled("2@cases(A_((1),(2)),(1)<=2,(2)<=2;1,(1)=(2);0)+1"), "2(A_((1),(2)))+1");
        assert_eq!(settled("@cases(5,(1)≠1;7,abs((1)-(2))=1;0)"), "(7)");
        // 数でない条件からは、そのまま
        assert_eq!(settled("@cases(5,(1)=2;7,a<(1);0)"), "@cases(7,a<(1);0)");
        assert_eq!(settled("@cases(5,a<(1);7,(2)=2;0)"), "@cases(5,a<(1);7,(2)=2;0)");
        // どの場合にも当てはまらない（値が無い）
        assert_eq!(settled("@cases(5,(1)=2)"), "@cases(5,(1)=2)");
    }
}
