//! 引数を略した導関数に、定義の行の引数を補う。
//!
//! | 行 | 読み |
//! |---|---|
//! | $\det((DF)^TDF)=1+u^2+v^2$（$F(u,v)=(u,v,uv)$） | `DF(u,v)`（式の中の ヤコビ行列。行全体が $DF$ なら、写像の微分の行のまま） |
//! | $\frac{\partial X}{\partial r}$（$X(r,\theta)=r\cos\theta$） | `@diff(r) X(r,theta)` |
//! | $\frac{\partial x}{\partial r}$（$x(r,\theta)=r\cos\theta$。座標の名前は定義にできないので、右辺を入れる） | `(@diff(r) (r cos(theta)))` |

use super::function;
use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::{Read, Sheet};

fn var(t: Option<&Tok>) -> Option<&str> {
    match t {
        Some(Tok::Var(v)) => Some(v),
        _ => None,
    }
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    let mixed = line.contains('D') && ["@det", "^(T)", "@tr", "@rank"].iter().any(|w| line.contains(w));
    // 点を別に書いた微分 ∂f/∂x|_{(1,2)}・(∂f/∂x)(1,2) は、点を入れる段が読む
    let placed = ["@at(", "@restrict(", "@falling(", "@argat("].iter().any(|w| line.contains(w));
    if placed || !mixed && !line.contains("@diff(") {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        // 名前の後ろに、引数・点・添字・肩（逆写像・合成）・プライムが無い
        let bare = |k: usize| !matches!(s.tok(k + 1), Some(Tok::LParen | Tok::LBracket | Tok::Prime | Tok::Sub | Tok::Caret | Tok::Rel(crate::parser::Rel::Eq)))
            && !matches!(s.tok(k + 1), Some(Tok::Op(o)) if o == "gauss" || o == "at");
        // 複素数の関数 f(z) の det Df は、複素数の行の読み（実の 2 変数のヤコビ行列式）
        let args = |f: &str| function(sheet, f).map(|f| f.0).filter(|a| !a.is_empty() && !matches!(a.as_slice(), [z] if z == "z" || z == "w"));
        let found = if mixed && var(s.tok(k)) == Some("D") {
            var(s.tok(k + 1)).filter(|_| bare(k + 1)).and_then(|f| args(f)).map(|a| (k + 1, format!("({})", a.join(",")), false))
        } else if matches!(s.tok(k), Some(Tok::Op(o)) if o == "diff") && s.tok(k + 1) == Some(&Tok::LParen) {
            s.close(k + 1).filter(|e| *e == k + 3).and_then(|e| {
                let by = var(s.tok(k + 2))?;
                let f = var(s.tok(e + 1)).filter(|f| *f != by)?;
                if crate::equation::coord_index(f).is_some() {
                    let (args, body) = crate::views::coordinate_functions::written(&sheet.lines, f).filter(|_| bare(e + 1) || s.tok(e + 2) == Some(&Tok::Rel(crate::parser::Rel::Eq)))?;
                    return args.iter().any(|a| a == by).then(|| (e + 1, format!("({} ({body}))", s.chars(s.start(k), s.end(e))), true));
                }
                if !bare(e + 1) {
                    return None;
                }
                // 1 変数の関数・座標だけの関数は、前からの読み
                let list = args(f)?;
                (list.len() > 1 && list.iter().any(|a| a == by) && list.iter().any(|a| crate::equation::coord_index(a).is_none())).then(|| (e + 1, format!("({})", list.join(",")), false))
            })
        } else {
            None
        };
        if let Some((at, text, instead)) = found {
            out += &s.chars(from, if instead { s.start(k) } else { s.end(at) });
            out += &text;
            from = s.end(at);
        }
    }
    Ok((from > 0).then(|| out + &s.chars(from, s.len())))
}
