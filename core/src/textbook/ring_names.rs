//! 名前を付けた数の環 $R=\mathbb Z$・イデアル $I=4\mathbb Z$ を使う行を、$\mathbb Z$・$4\mathbb Z$ と書いた行と同じに読む。
//!
//! | 書き方 | 読み |
//! |---|---|
//! | $R/I$（$R=\mathbb Z$、$I=4\mathbb Z$） | $\mathbb Z/4\mathbb Z$ |
//! | $a\sim b\iff a-b\in I$ | $a-b\in4\mathbb Z$（類 $[3]$ の計算ができる） |
//! | $\{a\in R\mid\exists b\in R,\ ab=1\}$ | $R$ の所に $\mathbb Z$ |
//! | $R^\times$・$\mathbb Z^\times$ | 掛けて 1 になる相手のある元の全部。$\mathbb Z$ は $\{-1,1\}$、$\mathbb Q$・$\mathbb R$・$\mathbb C$ は 0 のほか |
//!
//! 図を描く行・ふつうの所属の行は、名前のまま（今までの道）

use super::{Read, Sheet};
use crate::generic::Scan;
use crate::parser::Tok;
use crate::views::set_of_sets::{bare, name_of};

const RINGS: [&str; 4] = ["ℤ", "ℚ", "ℝ", "ℂ"];

/// 環・イデアルの行の、名前と右辺（`ℤ`・`4ℤ`）
fn given(line: &str) -> Option<(String, String)> {
    let (h, r) = line.split_once('=')?;
    let r = bare(r).trim();
    let multiple = r.strip_suffix('ℤ').is_some_and(|n| !n.is_empty() && n.trim().bytes().all(|b| b.is_ascii_digit()));
    (RINGS.contains(&r) || multiple).then(|| name_of(h).map(|n| (n, r.to_string()))).flatten()
}

/// 単元の全部
fn units(ring: &str) -> Option<String> {
    match ring {
        "ℤ" => Some("⦃-1,1⦄".into()),
        "ℚ" | "ℝ" | "ℂ" => Some(format!("({ring}∖⦃0⦄)")),
        _ => None,
    }
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    if given(line).is_some() {
        return Ok(None);
    }
    // 同じ名前の別の定義 A={…} があれば、A=ℂ の行は、等しいかを聞く主張
    let twice = |n: &(String, String)| sheet.lines.iter().any(|l| given(l).is_none() && l.split_once('=').is_some_and(|(h, _)| name_of(h).as_ref() == Some(&n.0)));
    let names: Vec<(String, String)> = sheet.lines.iter().filter_map(|l| given(l)).filter(|n| !sheet.params.contains_key(&n.0) && !twice(n)).collect();
    let mut now = line.trim().to_string();
    let used: Vec<&(String, String)> = Scan::new(line).map_or_else(Vec::new, |s| names.iter().filter(|n| s.uses(&n.0).next().is_some()).collect());
    let quotient = |s: &Scan| (0..s.len_tokens()).any(|k| s.tok(k) == Some(&Tok::Slash) && k > 0 && matches!((s.tok(k - 1), s.tok(k + 1)), (Some(Tok::Var(a)), Some(Tok::Var(b))) if used.iter().any(|n| n.0 == *a) && used.iter().any(|n| n.0 == *b)));
    let asks = !used.is_empty() && (line.contains("^(×)") || line.contains("@exists(") && line.contains('⦃') || line.contains('⇔') && line.contains('∼') || Scan::new(line).is_some_and(|s| quotient(&s)));
    if asks {
        let Some(s) = Scan::new(line) else { return Ok(None) };
        let (mut out, mut from) = (String::new(), 0);
        for k in 0..s.len_tokens() {
            let Some(Tok::Var(v)) = s.tok(k) else { continue };
            if let Some((_, r)) = used.iter().find(|n| n.0 == *v) {
                out.push_str(&s.chars(from, s.start(k)));
                out.push_str(r);
                from = s.end(k);
            }
        }
        out.push_str(&s.chars(from, s.len()));
        now = out;
    }
    for r in RINGS {
        if let Some(u) = units(r) {
            now = now.replace(&format!("{r}^(×)"), &u);
        }
    }
    if now == line.trim() {
        return Ok(None);
    }
    super::depends(&now, used.iter().map(|n| n.0.clone()).collect());
    Ok(Some(now))
}
