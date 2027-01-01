//! 条件の行の、言葉と宣言: 「A は対称行列」「Q は直交行列」・$A\succ0$・$A,B\in M_n(\mathbb R)$・$n\in\mathbb N$ を、等式の条件に直す。
//!
//! 正定値の A は、正則な L で $A=L^\top L$ と書ける（コレスキー分解）ので、その L に替えて計算する。半正定値なら L は正則でなくてよい

/// 条件の行の読み
#[derive(Default, Debug, PartialEq)]
pub(crate) struct Said {
    /// 等式の条件
    pub rows: Vec<String>,
    /// 正定値（真）・半正定値（偽）の行列
    pub definite: Vec<(String, bool)>,
    /// 宣言した行列の大きさ（数で書いてあるとき）
    pub sizes: Vec<String>,
}

fn capital(n: &str) -> bool {
    n.len() == 1 && n.starts_with(|c: char| c.is_ascii_uppercase())
}

/// 名前の並び `A,B`・`A と B`
fn names(t: &str) -> Option<Vec<String>> {
    let v: Vec<String> = t.replace('と', ",").split([',', '、']).map(|n| n.trim().to_string()).collect();
    v.iter().all(|n| capital(n)).then_some(v)
}

/// 「A は対称行列」・`{invertible} (A)`・`A≻0`
fn worded(line: &str) -> Option<Said> {
    let t = line.trim().trim_end_matches('。');
    let mut out = Said::default();
    if let Some(n) = t.strip_prefix("{invertible}").map(|r| r.trim().trim_matches(['(', ')']).trim()).filter(|n| capital(n)) {
        out.rows.push(format!("@det {n}≠0"));
        return Some(out);
    }
    for (sign, strict) in [('≻', true), ('≽', false)] {
        if let Some((n, _)) = t.split_once(sign).filter(|(n, z)| capital(n.trim()) && matches!(z.trim(), "0" | "O")) {
            out.definite.push((n.trim().to_string(), strict));
            return Some(out);
        }
    }
    let (left, word) = t.split_once('は')?;
    let all = names(left)?;
    let mut word: String = word.chars().filter(|c| !c.is_whitespace()).collect();
    for end in ["とする", "である", "です"] {
        word = word.trim_end_matches(end).to_string();
    }
    let word = word.trim_start_matches("n次の").trim_start_matches("n次").trim_start_matches('実').trim_end_matches("行列");
    for n in all {
        match word {
            "対称" => out.rows.push(format!("{n}^(T)={n}")),
            "交代" | "反対称" | "歪対称" => out.rows.push(format!("{n}^(T)=-{n}")),
            "直交" => out.rows.push(format!("{n}^(T){n}=I")),
            "回転" => out.rows.extend([format!("{n}^(T){n}=I"), format!("@det {n}=1")]),
            "正則" | "可逆" => out.rows.push(format!("@det {n}≠0")),
            "射影" | "べき等" | "冪等" | "ベキ等" => out.rows.push(format!("{n}^(2)={n}")),
            "直交射影" => out.rows.extend([format!("{n}^(2)={n}"), format!("{n}^(T)={n}")]),
            "べき零" | "冪零" | "ベキ零" => out.rows.push(format!("{n}^(k)=O")),
            "正定値" | "正定値対称" => out.definite.push((n, true)),
            "半正定値" | "半正定値対称" => out.definite.push((n, false)),
            _ => return None,
        }
    }
    Some(out)
}

/// 宣言の行 `A,B∈M_(n)(ℝ),c∈ℝ`。集合ごとに分けて読む
fn declared(line: &str) -> Option<Said> {
    let mut out = Said::default();
    let mut waiting: Vec<&str> = Vec::new();
    for part in crate::views::set_of_sets::split(line, |c| c == ',') {
        waiting.push(part);
        if part.contains('∈') {
            let one = one(&waiting.join(","))?;
            waiting.clear();
            out.rows.extend(one.rows);
            out.sizes.extend(one.sizes);
        }
    }
    waiting.is_empty().then_some(out)
}

/// 集合 1 つの宣言 `Q∈O(n)`・`n∈ℕ`・`{vec_x}∈ℝ^(2)`
fn one(line: &str) -> Option<Said> {
    let mut out = Said::default();
    if let Some(v) = crate::matrix_letters::conditions(line) {
        for (size, rows) in v {
            out.rows.extend(rows);
            if size.bytes().all(|b| b.is_ascii_digit()) {
                out.sizes.push(size);
            }
        }
        return Some(out);
    }
    let t: String = line.chars().filter(|c| !matches!(c, ' ' | '{' | '}')).collect();
    let (left, right) = t.split_once('∈')?;
    let plain = |n: &str| n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) || crate::parser::is_greek_letter(n) || n.starts_with("vec_");
    if !left.split(',').all(plain) {
        return None;
    }
    if matches!(right, "ℕ" | "ℤ" | "ℚ" | "ℝ") {
        return Some(out);
    }
    let size = right.strip_prefix("ℝ^").map(|n| n.trim_matches(['(', ')']).to_string()).or_else(|| right.split('×').all(|f| matches!(f, "[-∞,∞]" | "ℝ")).then(|| right.split('×').count().to_string()))?;
    if size.bytes().all(|b| b.is_ascii_digit()) {
        out.sizes.push(size);
    }
    Some(out)
}

pub(crate) fn said(line: &str) -> Option<Said> {
    if line.contains('∈') { declared(line) } else { worded(line) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_become_equations() {
        let rows = |l: &str| said(l).map(|s| s.rows.join(";"));
        assert_eq!(rows("A は対称行列").as_deref(), Some("A^(T)=A"));
        assert_eq!(rows("A, B は直交行列である").as_deref(), Some("A^(T)A=I;B^(T)B=I"));
        assert_eq!(rows("{invertible} (P)").as_deref(), Some("@det P≠0"));
        assert_eq!(said("A≻0").unwrap().definite, [("A".to_string(), true)]);
        assert_eq!(said("B は半正定値").unwrap().definite, [("B".to_string(), false)]);
        assert_eq!(rows("n∈ℕ").as_deref(), Some(""));
        assert_eq!(rows("A,B∈M_(n)(ℝ),c∈ℝ").as_deref(), Some(""));
        assert_eq!(rows("A∈GL_(n)(ℝ),c∈ℝ").as_deref(), Some("@det A≠0"));
        assert_eq!(rows("A は良い行列"), None);
        assert_eq!(rows("A=B"), None);
    }
}
