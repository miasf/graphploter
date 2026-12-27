//! 微分幾何の記号の、ふつうの文字での書き方。
//!
//! - $X(x,y)=(-y,x)$ のようにベクトル場を決めてあれば、$L_X\omega$・$L_XY$・$L_Xg$ の $L_X$ はリー微分 $\mathcal L_X$（$L$・$L_X$ を自分で決めていないときだけ）
//! - $f(x,y)$ が 2 変数以上の関数のときの $\delta f$（点を書かない）は、0 形式の余微分なので 0（ディラックの $\delta$ と $f$ の積ではない）

use super::{Read, Sheet};
use crate::generic::Scan;
use crate::parser::Tok;

/// ほかの行で決めたベクトル場 $X(x,y)=(\dots)$・$X=-y\,\partial_x+x\,\partial_y$ か
fn field(name: &str, sheet: &Sheet) -> bool {
    let tuple = |r: &str| Scan::new(r.trim()).is_some_and(|s| s.tok(0) == Some(&Tok::LParen) && s.close(0) == Some(s.len_tokens() - 1) && s.arguments(0, s.len_tokens() - 1).len() > 1);
    crate::derivatives::function(sheet, name).is_some_and(|(args, r)| args.len() > 1 && tuple(&r))
        || sheet.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, r)| crate::views::unwritten(h.trim()) == name && (r.contains("@pdiff(") || r.contains('∂'))))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains("L_") && !line.contains("{delta}") && !line.contains("scr_L") {
        return Ok(None);
    }
    // 汎関数微分 δJ/δu・変分 δJ[u;h] の δ は、関数の余微分ではない
    let variation = line.contains("/({delta}") || line.contains("/ ({delta}");
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let n = s.len_tokens();
    let many = |f: &str| crate::derivatives::function(sheet, f).is_some_and(|(a, _)| a.len() > 1);
    let others = |at: usize| (0..n).any(|j| j != at && s.tok(j + 1) != Some(&Tok::LParen) && !(j > 0 && s.tok(j - 1) == Some(&Tok::Var("delta".into()))) && matches!(s.tok(j), Some(Tok::Var(f)) if many(f)));
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    while k < n {
        let lie = match s.tok(k) {
            Some(Tok::Var(v)) if (v == "L" || v == "scr_L") && s.tok(k + 1) == Some(&Tok::Sub) && s.close(k + 2) == Some(k + 4) => if let Some(Tok::Var(x)) = s.tok(k + 3) { Some((x.clone(), k + 4)) } else { None },
            Some(Tok::Var(v)) => v.strip_prefix("L_").map(|x| (x.to_string(), k)),
            _ => None,
        };
        let lie = lie.filter(|(x, to)| {
            let own = ["L".to_string(), "scr_L".into(), format!("L_{x}")].iter().any(|l| crate::derivatives::taken(sheet, l));
            !own && field(x, sheet) && !matches!(s.tok(to + 1), None | Some(Tok::Rel(_)))
        });
        // δ のすぐ右の、点を書かない関数の名前
        // δf=f のように、ほかにも点を書かない関数があれば、比べる段に任せる
        let zero = !variation && !others(k + 1) && s.tok(k) == Some(&Tok::Var("delta".into())) && !sheet.params.contains_key("delta") && s.tok(k + 2) != Some(&Tok::LParen) && !(k > 0 && matches!(s.tok(k - 1), Some(Tok::Var(d)) if d == "d"))
            && matches!(s.tok(k + 1), Some(Tok::Var(f)) if crate::derivatives::function(sheet, f).is_some_and(|(a, r)| a.len() > 1 && !r.contains("@int(")));
        let (text, to) = match (lie, zero) {
            (Some((x, to)), _) => (format!(" {{cal_L}}_({}) ", crate::views::written(&x)), to),
            (None, true) => {
                notes.push("δ は余微分と読みました（関数は 0 形式なので、δf = 0）".into());
                ("(0)".to_string(), k + 1)
            }
            _ => {
                k += 1;
                continue;
            }
        };
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&text);
        from = s.end(to);
        k = to + 1;
    }
    Ok((from > 0).then(|| out + &s.chars(from, s.len())))
}
