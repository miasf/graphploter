//! 境界の行列 $C_{k+1}\xrightarrow{B}C_k\xrightarrow{A}C_{k-1}$ から、$\ker A/\operatorname{im}B$ を整数のまま計算する。
//!
//! 自由な部分は $n-\operatorname{rank}A-\operatorname{rank}B$、有限の部分は B の対角の形の 1 より大きい成分
//! （$\mathbb Z^n/\ker A$ は自由なので、$\mathbb Z^n/\operatorname{im}B$ の有限の部分は $\ker A/\operatorname{im}B$ の有限の部分と同じ）

use super::groups::{diagonal, Ab, Mat};
use super::space::{bare, split};
use dashu::integer::IBig as Int;

/// 準同型: 整数の行列（列が元の像）か、0 の写像（大きさは相手から決める）
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Arrow {
    Zero,
    Matrix(Mat),
}

impl Arrow {
    /// 行列の文 `⟦-1,0;1,-1⟧`・`0`・`2`。整数でない成分があれば None
    pub fn read(text: &str, number: &dyn Fn(&str) -> Option<f64>) -> Option<Arrow> {
        let t = bare(text);
        let whole = |t: &str| {
            let v = t.trim().parse::<f64>().ok().or_else(|| number(t))?;
            (v.fract() == 0.0 && v.abs() < 9e15).then_some(Int::from(v as i64))
        };
        if let Some(inner) = t.strip_prefix('⟦').and_then(|t| t.strip_suffix('⟧')) {
            let rows: Mat = split(inner, |c| c == ';').iter().map(|r| split(r, |c| c == ',').into_iter().map(whole).collect::<Option<Vec<_>>>()).collect::<Option<_>>()?;
            return rows.iter().all(|r| r.len() == rows[0].len()).then_some(Arrow::Matrix(rows));
        }
        let v = whole(t)?;
        Some(if v == Int::ZERO { Arrow::Zero } else { Arrow::Matrix(vec![vec![v]]) })
    }

    pub fn rows(&self) -> Option<usize> {
        if let Arrow::Matrix(m) = self { Some(m.len()) } else { None }
    }

    pub fn cols(&self) -> Option<usize> {
        if let Arrow::Matrix(m) = self { Some(m[0].len()) } else { None }
    }

    pub fn rank(&self) -> usize {
        if let Arrow::Matrix(m) = self { diagonal(m.clone()).len() } else { 0 }
    }
}

/// $AB$（大きさが合わなければ None）
pub(crate) fn times(a: &Mat, b: &Mat) -> Option<Mat> {
    (a[0].len() == b.len()).then(|| a.iter().map(|r| (0..b[0].len()).map(|j| r.iter().zip(b).map(|(x, row)| x * &row[j]).fold(Int::ZERO, |s, v| s + v)).collect()).collect())
}

/// $\ker A/\operatorname{im}B$。どちらも 0 なら、大きさが分からない
pub(crate) fn quotient(a: &Arrow, b: &Arrow, names: [&str; 2]) -> Result<Ab, String> {
    if let (Arrow::Matrix(x), Arrow::Matrix(y)) = (a, b) {
        let Some(p) = times(x, y) else {
            return Err(format!("{} は {} 列、{} は {} 行なので、つなげません。{} の列の数と {} の行の数を同じにしてください", names[0], x[0].len(), names[1], y.len(), names[0], names[1]));
        };
        if p.iter().flatten().any(|v| *v != Int::ZERO) {
            return Err(format!("{0} {1} ≠ 0 なので、im {1} は ker {0} に入らず、ker {0}/im {1} は決まりません", names[0], names[1]));
        }
    }
    let n = a.cols().or(b.rows()).ok_or_else(|| format!("{}・{} のどちらも 0 なので、間の群の階数が分かりません。片方を行列で書いてください", names[0], names[1]))?;
    let d = if let Arrow::Matrix(m) = b { diagonal(m.clone()) } else { Vec::new() };
    Ok(Ab::of(n - a.rank() - d.len(), d))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::homotopy::groups::G;

    fn at(a: &str, b: &str) -> String {
        let read = |t: &str| Arrow::read(t, &|_| None).unwrap();
        quotient(&read(a), &read(b), ["A", "B"]).map_or_else(|e| e, |g| G::Ab(g).text())
    }

    #[test]
    fn homology_of_matrices() {
        // 円周・円板・射影平面・クラインの壺
        assert_eq!(at("⟦-1,0,1;1,-1,0;0,1,-1⟧", "0"), "ℤ");
        assert_eq!(at("⟦-1,0,1;1,-1,0;0,1,-1⟧", "⟦1;1;1⟧"), "0");
        assert_eq!(at("0", "⟦2⟧"), "ℤ/2ℤ");
        assert_eq!(at("⟦0,0⟧", "⟦0;2⟧"), "ℤ ⊕ ℤ/2ℤ");
        assert_eq!(at("⟦0,0⟧", "⟦2,0;0,3⟧"), "ℤ/6ℤ");
        assert!(at("⟦1,1⟧", "⟦1;1⟧").contains("≠ 0"));
        assert!(at("⟦1,1⟧", "⟦1⟧").contains("つなげません"));
        assert!(at("0", "0").contains("階数が分かりません"));
    }
}
