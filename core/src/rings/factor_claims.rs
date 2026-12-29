//! 多項式を動かす ∃ の文（割り切ることと、互いに素なことの定義の式のまま。検算 qa9）:
//! $\exists q\in\mathbb Q[x],\ x^5-1=(x-1)q$・$\exists f,g\in\mathbb F_3[x],\ (x^2+1)f+(x+1)g=1$。
//!
//! 等式が、動かす多項式の 1 次式 $\alpha_1q_1+\dots+\alpha_kq_k+\beta=0$ になるときだけ読む。体の上の多項式の環は単項イデアル整域なので、
//! 解があるのは $\gcd(\alpha_1,\dots,\alpha_k)\mid\beta$ のときだけ。$\mathbb Z[x]$ は、動かすのが 1 つのときだけ答える。
//! 1 次式かは、0・1・2・x を入れた値で確かめる（$q^2$・$fg$ があれば読まない）

use super::syntax::{parse, Node};
use crate::views::set_of_sets::matching;

/// 読んだ文
pub(super) struct Claim {
    /// 頭に ¬ がある
    pub not: bool,
    /// 動かす多項式の名前
    pub names: Vec<String>,
    /// 範囲の文 `ℚ @gauss(x)`（どれも同じ）
    pub place: String,
    pub left: Node,
    pub right: Node,
}

/// `¬ @exists(q∈ℚ @gauss(x)) … = …` を読む。範囲に角括弧の環が無ければ None
pub(super) fn read(line: &str) -> Option<Claim> {
    const HEAD: &str = "@exists";
    let t = line.trim();
    let (not, mut t) = t.strip_prefix('¬').map_or((false, t), |r| (true, r.trim_start()));
    let mut names: Vec<String> = Vec::new();
    let mut place = String::new();
    while let Some(rest) = t.strip_prefix(HEAD).filter(|r| r.starts_with('(')) {
        let end = matching(rest).filter(|_| rest.is_char_boundary(1))?;
        let (q, home) = rest[1..end].split_once('∈')?;
        let (q, home) = (crate::views::unwritten(q.trim()), home.trim().to_string());
        if !home.contains("@gauss(") || !place.is_empty() && place != home || names.contains(&q) {
            return None;
        }
        names.push(q);
        place = home;
        t = rest[end + 1..].trim();
    }
    let Node::Rel(mut sides, signs) = parse(t).filter(|_| !names.is_empty())? else { return None };
    if signs != ['='] {
        return None;
    }
    let right = sides.pop()?;
    let left = sides.pop()?;
    Some(Claim { not, names, place, left, right })
}

/// 動かす多項式に入れてみる値の並び: すべて 0・1 つだけ 1・全部 1・全部 2・全部 x
pub(super) fn trials(count: usize, x: &str) -> Vec<Vec<String>> {
    let all = |v: &str| vec![v.to_string(); count];
    let mut out = vec![all("0")];
    out.extend((0..count).map(|k| (0..count).map(|j| if j == k { "1" } else { "0" }.to_string()).collect()));
    out.extend([all("1"), all("2"), all(x)]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claims_are_read() {
        let c = read("@exists(q∈ℚ @gauss(x)) x^(3)-1=(x-1)q").unwrap();
        assert_eq!((c.not, c.names.as_slice(), c.place.as_str()), (false, &["q".to_string()][..], "ℚ @gauss(x)"));
        let c = read("¬ @exists(f∈ {vec_F}_3 @gauss(t)) @exists(g∈ {vec_F}_3 @gauss(t)) tf+(t+1)g=1").unwrap();
        assert_eq!((c.not, c.names.len()), (true, 2));
        for t in ["@exists(q∈ℚ) 2q=1", "@exists(q∈ℚ @gauss(x)) @exists(r∈ℤ @gauss(x)) q=r", "x^(2)=x", "@forall(q∈ℚ @gauss(x)) q=q"] {
            assert!(read(t).is_none(), "{t}");
        }
        assert_eq!(trials(2, "x"), [["0", "0"], ["1", "0"], ["0", "1"], ["1", "1"], ["2", "2"], ["x", "x"]]);
    }
}
