//! 写像の微分だけの行 $DF$・$DF(x,y)$・$D(G\circ F)$（点が決まっていない）: 点ごとに 1 次の写像なので、座標の入った行列と、
//! 向き $(h,k)$ を入れたときの値の式で答える。$DF$ の読みは [`crate::generic::maps`] が `J_(F)` に直してある。
//!
//! 点が数で決まっている行 $DF(1,2)$ は、今までどおり行列の列ベクトルの図

use std::collections::BTreeSet;

use super::calc::Calc;
use super::{answer, formula, show, with_definitions, Answer};
use crate::exact::term::Term;
use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::{Read, Sheet};

/// 行の全体が `J_(F)`・`J_(F)(…)` なら、F
fn matrix_of(line: &str) -> Option<String> {
    let s = Scan::new(line)?;
    let head = matches!(s.tok(0), Some(Tok::Var(j)) if j == "J") && s.tok(1) == Some(&Tok::Sub) && s.tok(2) == Some(&Tok::LParen) && s.tok(4) == Some(&Tok::RParen);
    let Some(Tok::Var(f)) = s.tok(3).filter(|_| head) else { return None };
    let called = s.tok(5) == Some(&Tok::LParen) && s.close(5) == Some(s.len_tokens() - 1);
    (called || s.len_tokens() == 5).then(|| f.clone())
}

/// 点の決まった $DF(p)$・$J_F(p)$ の行列を、厳密な成分で書いた文 `⟦2,-1;2,1⟧`（スライダーは文字のまま）。書けなければ None。
///
/// 場合分けの境目・折れ目の点では、偏微分は定義の極限（[`super::point`]）。写像の微分 $DF(p)$（`total`）はさらに、
/// $\frac{\lvert F(p+h)-F(p)-Ah\rvert}{\lvert h\rvert}\to0$ のときだけある。偏微分を並べた $J_F(p)$ があっても、$DF(p)$ は無いことがある
pub(crate) fn constant(f: &str, args: &[String], total: bool, sheet: &Sheet) -> Result<Option<String>, String> {
    let name = crate::views::written(f);
    let Some((letters, _)) = super::function(sheet, f).filter(|f| f.0.len() > 1) else { return Ok(None) };
    let entries = |rows: usize, items: &[Term]| {
        let cols = items.len() / rows.max(1);
        format!("⟦{}⟧", items.chunks(cols.max(1)).map(|r| r.iter().map(crate::exact::latex::to_engine).collect::<Vec<_>>().join(",")).collect::<Vec<_>>().join(";"))
    };
    let given = super::direction::components(args, letters.len(), sheet).or_else(|| if let [one] = args { super::direction::listed(one, letters.len()) } else { None });
    if let Some(at) = given {
        if let Some(rows) = super::point::partials(f, &at, sheet)? {
            let text = entries(rows.len(), &rows.concat());
            if total && (2..=3).contains(&at.len()) {
                let h: Vec<String> = ["h", "k", "l"][..at.len()].iter().map(|l| format!("{{step_{l}}}")).collect();
                let near: Vec<String> = at.iter().zip(&h).map(|(a, h)| format!("({a})+{h}")).collect();
                let zero = vec!["0"; at.len()].join(",");
                let one = rows.len() == 1;
                let change = format!("{name}({})-{name}({})-{}", near.join(","), at.join(","), if one { format!("({})", rows[0].iter().zip(&h).map(|(c, h)| format!("({})*{h}", crate::exact::latex::to_engine(c))).collect::<Vec<_>>().join("+")) } else { format!("{text}*({})", h.join(",")) });
                let size = h.iter().map(|h| format!("{h}^(2)")).collect::<Vec<_>>().join("+");
                let limit = format!("@mlim(({}),({zero})) ((abs({change}))/(sqrt({size})))", h.join(","));
                let seen = with_definitions(sheet, || crate::equation::eval_constant_with(&limit, sheet.params));
                let gone = match &seen {
                    Ok((v, _)) => v.is_nan() || v.abs() > 1e-6,
                    Err(e) => e.contains("存在しません") || e.contains("発散"),
                };
                if gone {
                    let shown = crate::expand::screen_name(f);
                    let p = at.iter().map(|a| super::point_text(a, sheet)).collect::<Vec<_>>().join(", ");
                    return Err(format!("({p}) では、写像の微分 D{shown}（フレシェ微分）はありません。偏微分を並べた行列 J_{shown}({p}) はありますが、それを A として |{shown}(p+h) − {shown}(p) − Ah| / |h| が 0 に近づきません"));
                }
            }
            return Ok(Some(text));
        }
    }
    Ok(with_definitions(sheet, || {
        let calc = Calc::new(sheet.params, BTreeSet::new());
        let t = calc.neat(&formula::read(&format!("J_({name})({})", args.join(",")), &calc).ok()?);
        let Term::Matrix(rows, _, items) = &t else { return None };
        (calc.letters(&t).iter().all(|l| sheet.params.contains_key(l)) && !t.has_division_by_zero()).then(|| entries(*rows, items))
    }))
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    if !line.contains("J_(") {
        return Ok(None);
    }
    let Some(f) = matrix_of(line) else { return Ok(None) };
    let Some((letters, _)) = super::function(sheet, &f) else { return Ok(None) };
    if letters.len() < 2 {
        return Ok(None);
    }
    let mut busy = vec![line.to_string()];
    let along: Vec<String> = (0..letters.len())
        .map(|_| {
            let seen: Vec<&str> = busy.iter().map(String::as_str).collect();
            let l = super::letter(sheet, &seen);
            busy.push(l.clone());
            l
        })
        .collect();
    Ok(with_definitions(sheet, || {
        let calc = Calc::new(sheet.params, BTreeSet::new());
        let matrix = calc.neat(&formula::read(line.trim(), &calc).ok()?);
        // 点が数なら、図のある今までの道
        if calc.letters(&matrix).is_empty() {
            return None;
        }
        let latex = calc.latex(&matrix);
        let map = formula::read(&format!("{}*({})", line.trim(), along.join(",")), &calc).ok();
        let map = map.and_then(|t| show::words(&calc.latex(&calc.neat(&t)))).map(|t| format!(" ({}) ↦ {t}", along.join(", "))).unwrap_or_default();
        Some(answer(Answer { kind: format!("写像の微分: 点ごとに 1 次の写像{map}（行列は右下）"), latex }))
    }))
}
