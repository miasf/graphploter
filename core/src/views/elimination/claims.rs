//! 分解の定義の行（文書 37 の LN3）: 行列 $A$ がほかの行で決まっているとき、まだ決めていない $L$・$U$ などを決める。
//!
//! | 行 | 決まる名前 |
//! |---|---|
//! | $A=LU$・$PA=LU$ | $L,U$（$P$ も）。$L_1U_1$ のような番号つきも、$A$・$P$ の名前は何でも |
//! | $A=LDL^{\mathsf T}$ | $L,D$ |
//! | $A=CR$ | $C,R$ |
//! | $(P,L,U)=\operatorname{plu}(A)$・$(L,U)=\operatorname{lu}(A)$・$(L,D)=\operatorname{ldl}(A)$・$(C,R)=\operatorname{cr}(A)$ | 名前は何でも。$A$ は式でもよい |
//!
//! 決まった名前は、ふつうの定義の行 `L=@elimpart(0,A)` に書き直すので、式・厳密値・ほかの機能でそのまま使える。
//! 名前が全部決まっていれば、$A$ の 2 度目の定義ではなく、成り立つかを答える等式。一部だけ決まっていれば引き受けない

use super::values::Split;
use crate::views::{unwritten, Claim, Known};

/// 分解の行
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Line {
    pub how: Split,
    /// 決める名前（[`Split::names`] の順。計算エンジンの文の書き方 `L_1`）
    pub names: Vec<String>,
    /// もとの行列の文（`A`・`A_1`・`B+C`）
    pub source: String,
    /// もとの行列が名前だけの書き方（`A=LU`）か
    pub written: bool,
}

/// 並べて書いた名前（`PA`・`L_1U_1`・`{Lambda}`）と、終わりの転置 `^(T)`
fn letters(text: &str) -> Option<(Vec<String>, bool)> {
    let chars: Vec<char> = text.chars().filter(|c| !c.is_whitespace()).collect();
    let (mut out, mut k) = (Vec::new(), 0);
    while k < chars.len() {
        if chars[k] == '^' {
            let rest: String = chars[k..].iter().collect();
            return matches!(rest.as_str(), "^(T)" | "^T" | "^(top)" | "^({top})").then_some((out, true));
        }
        let mut name = String::new();
        if chars[k] == '{' {
            let end = k + chars[k..].iter().position(|c| *c == '}')?;
            name.extend(&chars[k..=end]);
            k = end + 1;
        } else if chars[k].is_ascii_alphabetic() {
            name.push(chars[k]);
            k += 1;
        } else {
            return None;
        }
        if chars.get(k) == Some(&'_') {
            let digits: String = chars[k + 1..].iter().take_while(|c| c.is_ascii_digit()).collect();
            if digits.is_empty() {
                return None;
            }
            name.push('_');
            name += &digits;
            k += 1 + digits.len();
        }
        out.push(name);
    }
    Some((out, false))
}

/// 名前の頭の字（`L_1` → `L`）
fn initial(name: &str) -> &str {
    name.split('_').next().unwrap_or(name)
}

pub(super) fn read(text: &str) -> Option<Line> {
    let (left, right) = text.split_once('=')?;
    let (left, right) = (left.trim(), right.trim());
    if right.contains('=') || right.len() > 200 {
        return None;
    }
    // (P,L,U)={plu}(A)
    if let Some(inner) = left.strip_prefix('(').and_then(|l| l.strip_suffix(')')) {
        let h = crate::views::head(right)?;
        let how = Split::of_command(&h.name)?;
        let [arg] = &h.args?[..] else { return None };
        let names: Vec<String> = inner.split(',').map(|n| letters(n).and_then(|(v, t)| if t { None } else { <[String; 1]>::try_from(v).ok() }).map(|[n]| n)).collect::<Option<_>>()?;
        return (names.len() == how.names().len() && distinct(&names)).then(|| Line { how, names, source: arg.text.trim().into(), written: false });
    }
    let ((l, false), (r, turned)) = (letters(left)?, letters(right)?) else { return None };
    let heads: Vec<&str> = r.iter().map(|n| initial(n)).collect();
    let (how, names, source) = match (l.as_slice(), heads.as_slice(), turned) {
        ([a], ["L", "U"], false) => (Split::Lu, vec![r[0].clone(), r[1].clone()], a),
        ([p, a], ["L", "U"], false) => (Split::Plu, vec![p.clone(), r[0].clone(), r[1].clone()], a),
        ([a], ["L", "D", "L"], true) if r[0] == r[2] => (Split::Ldl, vec![r[0].clone(), r[1].clone()], a),
        ([a], ["C", "R"], false) => (Split::Cr, vec![r[0].clone(), r[1].clone()], a),
        _ => return None,
    };
    (distinct(&names) && !names.contains(source)).then(|| Line { how, names, source: source.clone(), written: true })
}

fn distinct(names: &[String]) -> bool {
    names.iter().enumerate().all(|(k, n)| !names[..k].contains(n))
}

/// 行の左辺が決める名前（`A=…`・`f(x)=…`。計算エンジンの書き方をそろえた `L1`）
fn defined(line: &str) -> Option<String> {
    let left = line.split_once('=')?.0.trim();
    let head = left.split('(').next()?.trim_end_matches('_').trim();
    match letters(head)?.0.as_slice() {
        [one] => Some(unwritten(one)),
        _ => None,
    }
}

pub(crate) fn claim(line: &str, known: &Known) -> Option<Claim> {
    let text = line.trim();
    if !(text.contains('=') && (text.contains("U") || text.contains("R") || text.contains('D') || text.starts_with('('))) {
        return None;
    }
    let read = read(text)?;
    let taken = |n: &str| known.params.contains_key(n) || known.claims.get(n).is_some() || known.lines.iter().any(|l| l.trim() != text && defined(l).as_deref() == Some(n));
    let names: Vec<String> = read.names.iter().map(|n| unwritten(n)).collect();
    let given = taken(&unwritten(&read.source));
    // 全部決まっていれば、A の 2 度目の定義ではなく、確かめる等式（名前を決めない行）
    if read.written && given && names.iter().all(|n| taken(n)) {
        return Some(Claim { instead: Some(String::new()), ..Claim::new("行列の等式", line, &[]) });
    }
    if names.iter().any(|n| taken(n)) || read.written && !given {
        return None;
    }
    let rows: Vec<String> = read.names.iter().enumerate().map(|(k, n)| format!("{n}=@elimpart({},{})", 10 * read.how.code() + k, read.source)).collect();
    Some(Claim {
        instead: Some(rows.join("\n")),
        ..Claim::new(
            match read.how {
                Split::Lu => "A = LU",
                Split::Plu => "PA = LU",
                Split::Ldl => "A = LDLᵀ",
                Split::Cr => "A = CR",
            },
            line,
            &names.iter().map(String::as_str).collect::<Vec<_>>(),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_are_read_by_their_shape() {
        let names = |t: &str| read(t).map(|l| (l.how, l.names.join(" "), l.source));
        assert_eq!(names("A=LU"), Some((Split::Lu, "L U".into(), "A".into())));
        assert_eq!(names("P_1B_2 = L_1U_1"), Some((Split::Plu, "P_1 L_1 U_1".into(), "B_2".into())));
        assert_eq!(names("Q S=LU"), Some((Split::Plu, "Q L U".into(), "S".into())));
        assert_eq!(names("G=LDL^(T)"), Some((Split::Ldl, "L D".into(), "G".into())));
        assert_eq!(names("A=C R"), Some((Split::Cr, "C R".into(), "A".into())));
        assert_eq!(names("(X,Y)= {lu} (A+B)"), Some((Split::Lu, "X Y".into(), "A+B".into())));
        for no in ["A=BU", "A=UL", "L=LU", "A=LL^(T)", "A=LDM^(T)", "PAQ=LU", "A=LU=B", "A=LDU", "LA=LU", "(X,X)={lu}(A)", "(X,Y)={plu}(A)", "A=2LU", "A=L+U", "f(x)=LU", "A=⟦1,2;3,4⟧"] {
            assert_eq!(names(no), None, "{no}");
        }
    }
}
