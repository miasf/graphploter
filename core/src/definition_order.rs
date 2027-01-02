//! 使う名前より先に書いた定義 $P=\frac{A+2B}3,\ A=(1,2),\ B=(4,8)$ の下の $P=(3,6)$。
//!
//! 定義は上から順に読むので、まだ決まっていない $A,B$ を使う $P$ の行は後回しになり、確かめるはずの $P=(3,6)$ が $P$ の定義になって、
//! どんな値を書いても「真」になった。確かめる行の名前を先に決めた行があれば、その行を、使う名前の行の後ろに移した一覧を読む

use crate::generic::{left_name, Scan};

/// 一覧 `src` と読む行 `rows` の、並べ直した一覧（直すことが無ければ None）
pub(crate) fn sorted(src: &str, rows: &[String]) -> Option<String> {
    let row = rows.first()?.trim();
    let name = left_name(row)?;
    let mut lines: Vec<&str> = src.lines().collect();
    let end = lines.iter().position(|l| l.trim() == row)?;
    let needs = |l: &str| l.split_once('=').and_then(|p| Scan::new(p.1)).map(|s| s.names()).unwrap_or_default();
    // 後ろの行で初めて決まる名前を使う行 i と、その名前を決める行 j
    let late = |lines: &[&str], i: usize| {
        let own = needs(lines[i]);
        (i + 1..end).rev().find(|&j| left_name(lines[j].trim()).is_some_and(|n| own.contains(&n) && !(0..i).any(|k| left_name(lines[k].trim()).is_some_and(|m| m == n)) && Some(&n) != left_name(lines[i].trim()).as_ref()))
    };
    let first = lines[..end].iter().position(|l| left_name(l.trim()).is_some_and(|n| n == name))?;
    late(&lines, first)?;
    // 互いに使い合う定義では止まらないので、回数を決めておく
    for _ in 0..end * end {
        let Some((i, j)) = (0..end).filter(|&i| left_name(lines[i].trim()).is_some()).find_map(|i| late(&lines, i).map(|j| (i, j))) else { return Some(lines.join("\n")) };
        let l = lines.remove(i);
        lines.insert(j, l);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn definitions_after_what_they_use() {
        let of = |src: &str, row: &str| sorted(src, &[row.to_string()]);
        assert_eq!(of("P=A+B\nA=(1,2)\nB=2C\nC=(2,4)\nP=(3,6)", "P=(3,6)").as_deref(), Some("A=(1,2)\nC=(2,4)\nB=2C\nP=A+B\nP=(3,6)"));
        assert_eq!(of("A=(1,2)\nB=(4,8)\nP=A+B\nP=(3,6)", "P=(3,6)"), None);
        assert_eq!(of("P=A+B\nA=P\nB=(4,8)\nP=(3,6)", "P=(3,6)"), None);
        assert_eq!(of("P=A+B\nA=(1,2)\n2P=(3,6)", "2P=(3,6)"), None);
    }
}
