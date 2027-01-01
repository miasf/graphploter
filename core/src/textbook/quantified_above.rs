//! 係数の文字の条件の下の、$x$ についての主張: $a>0$・$b^2-4ac<0$ の下の $\forall x\ ax^2+bx+c>0$（∀ を省いた $ax^2+bx+c>0$ も）、
//! $k^2<4\Leftrightarrow\forall x\ x^2+kx+1>0$。
//!
//! 値を決めていない文字に「どの実数でも」を補い、上の行を「ならば」の前に置いた文を、いつもの判定に渡す。上の行の条件を見ないで偽と言わないように、
//! 読めない条件の行があれば偽は答えない

use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::generic::Scan;
use crate::parser::Tok;

/// 決めていない 1 文字の名前（∀・∃ の文字を除く）。ほかの名前があれば None
fn letters(text: &str, sheet: &Sheet) -> Option<Vec<String>> {
    let s = Scan::new(text)?;
    let bound: Vec<&String> = (0..s.len_tokens()).filter(|k| matches!(s.tok(*k), Some(Tok::Op(o)) if o == "forall" || o == "exists")).filter_map(|k| if let Some(Tok::Var(v)) = s.tok(k + 2) { Some(v) } else { None }).collect();
    let mut out: Vec<String> = s.names().into_iter().filter(|n| !bound.contains(&n) && !sheet.params.contains_key(n)).collect();
    out.sort();
    out.dedup();
    let plain = |n: &String| n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) && !matches!(n.as_str(), "e" | "i" | "f" | "g" | "h" | "n" | "m") && !crate::expand::is_defined(n);
    out.iter().all(plain).then_some(out)
}

/// 四則と絶対値・根号と大小だけの文か
fn readable(text: &str) -> bool {
    let plain = text.replace("@forall(", "").replace("@exists(", "").replace("∈ℝ)", ")");
    !plain.contains(['@', ';', ',', '⦃', '⟦', '[', '∈', '∣', '\'', '_', '∞', '{']) && !super::given_equations::applied(&plain)
}

fn bounds(text: &str) -> bool {
    text.contains(['=', '<', '>', '≤', '≥', '≠'])
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), sheet, notes))
}

fn told(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let inner = t.contains("@forall(") || t.contains("@exists(");
    let order = t.contains(['<', '>', '≤', '≥', '≠']);
    if !inner && !order || !readable(t) || !bounds(t) {
        return None;
    }
    // 文字の指数 a^x の不等式は、いつもの判定では時間がかかって決まらない
    if t.split("^(").skip(1).any(|p| p.split(')').next().is_some_and(|e| e.contains(|c: char| c.is_ascii_lowercase()))) {
        return None;
    }
    let own = letters(t, sheet)?;
    let coordinate = |n: &String| matches!(n.as_str(), "x" | "y" | "z");
    let logic = t.contains(['⇒', '⇔']);
    if own.iter().all(coordinate) || !inner && !own.iter().any(coordinate) || inner && own.iter().any(coordinate) {
        return None;
    }
    let end = sheet.lines.iter().position(|l| l.trim() == t).unwrap_or(sheet.lines.len());
    // 係数の文字だけの条件
    let rows: Vec<(&str, Option<Vec<String>>)> = sheet.lines[..end].iter().map(|l| l.trim()).filter(|l| *l != t && bounds(l)).map(|l| (l, letters(l, sheet).filter(|v| readable(l) && !l.contains('@') && !v.is_empty() && !v.iter().any(coordinate)))).collect();
    let mut all = own.clone();
    let mut used = vec![false; rows.len()];
    while let Some(k) = (0..rows.len()).find(|&k| !used[k] && rows[k].1.as_ref().is_some_and(|v| v.iter().any(|n| all.contains(n)))) {
        used[k] = true;
        all.extend(rows[k].1.iter().flatten().cloned());
    }
    all.sort();
    all.dedup();
    // 座標の文字の条件 |z|<1 は、この段では使えない（複素数の条件かもしれない）。見ないで答えない
    let ranged = sheet.lines[..end].iter().map(|l| l.trim()).any(|l| l != t && l.contains(['<', '>', '≤', '≥', '≠', '∈']) && Scan::new(l).is_some_and(|s| s.names().iter().any(|n| coordinate(n) && all.contains(n))));
    if ranged {
        return None;
    }
    let given: Vec<&str> = rows.iter().zip(&used).filter(|(_, u)| **u).map(|(r, _)| r.0).collect();
    // 名前を決めただけの行 D=b²−4ac は、開く道で
    let names = |l: &&str| matches!(crate::parser::parse(l.split('=').next().unwrap_or("")), Ok(crate::parser::Expr::Var(_))) && !l.contains(['<', '>', '≤', '≥', '≠']);
    if given.iter().any(|l| names(l)) || all.len() > 6 || given.is_empty() && !logic {
        return None;
    }
    let unread = rows.iter().any(|(l, v)| v.is_none() && Scan::new(l).is_some_and(|s| s.names().iter().any(|n| all.contains(n) && !coordinate(n))));
    let heads: String = all.iter().map(|n| format!("@forall({n}∈ℝ) ")).collect();
    let judged = |text: &str| -> Option<(bool, String)> {
        let kind = crate::expand::isolated(|| crate::judge::statement_row(text, sheet.params)?.ok().map(|p| crate::expand::kind_label().unwrap_or_else(|| p.kind_label())))?;
        let truth = kind.starts_with("成り立つ（真）");
        (truth || kind.starts_with("成り立たない（偽）")).then_some((truth, kind))
    };
    let whole = if given.is_empty() { format!("{heads}({t})") } else { format!("{heads}({}⇒({t}))", given.iter().map(|g| format!("({g})")).collect::<Vec<_>>().join("∧")) };
    let (truth, kind) = judged(&whole)?;
    // $|z|=1$・$z\bar z=1$ は、座標の文字の入った条件なので上の `rows` に入らない。見ないで偽と言わない
    let sized = sheet.lines[..end].iter().map(|l| l.trim()).any(|l| l != t && l.contains('=') && ["abs(", "conj("].iter().any(|w| l.contains(w)) && Scan::new(l).is_some_and(|s| s.names().iter().any(|n| coordinate(n) && all.contains(n))));
    if !truth && (unread || sized) {
        return None;
    }
    // 満たす値の無い条件からは、何でも出てしまう
    if truth && !given.is_empty() && judged(&format!("{heads}({}⇒0=1)", given.iter().map(|g| format!("({g})")).collect::<Vec<_>>().join("∧"))).is_some_and(|f| f.0) {
        return None;
    }
    let what = format!("∀ が省かれていると読みました（どの実数 {} でも）", all.join("、"));
    // 片側が数だけの不等式は、x の範囲を決める行かもしれない
    let open = !inner && !logic && crate::views::set_of_sets::split(t, |c| "<>≤≥≠=".contains(c)).iter().any(|s| s.trim_start_matches('=').trim().parse::<f64>().is_ok());
    let kind = if open && !truth { kind.replacen("成り立たない（偽）", "いつでも成り立つ文ではない（偽）", 1) } else { kind };
    notes.push(match given.len() {
        0 => what,
        1 => format!("上の行を条件にしました。{what}"),
        k => format!("上の {k} 行を条件にしました。{what}"),
    });
    Some(answer(Answer { kind, latex: String::new() }))
}
