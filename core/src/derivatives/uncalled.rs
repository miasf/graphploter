//! 引数を書かない添字の偏微分 $r_u\times r_v$・$f_xg_y-f_yg_x$ に、関数の行の引数を補う（$r_u(u,v)$ と同じ式。後の段が微分に開く）。
//!
//! - 関数を決める行 $h(x,y)=f_xg_y$ の右辺: 補う引数が全部、決める関数の引数のとき
//! - 等号の無い行 $\lvert r_u\times r_v\rvert$・$\iint\lvert r_u\times r_v\rvert\,du\,dv$: 座標 x, y, z のほかの引数のある関数だけ
//! - 等式の行 $u_t=u_{xx}$ は、偏微分の文（`views/partials.rs`）・時間発展の読みのまま。$f_{\dots}$ を決めた行・スライダーがあれば、そちら

use super::{definition, function};
use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::Sheet;

pub(super) fn read(line: &str, sheet: &Sheet) -> Option<String> {
    // 終結式の引数 f_x は、式の名前のまま
    if !line.contains("_(") || line.contains("@resultant(") {
        return None;
    }
    let defined = definition(line, sheet);
    let own = match defined {
        Some((head, _)) => Some(crate::parser::definition_head(&format!("{head}=0"))?.1),
        None if line.contains(['=', '⇔', '⦃', '∈']) => return None,
        None => None,
    };
    let body = defined.map_or(line, |d| d.1);
    let s = Scan::new(body)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(f)) = s.tok(k) else { continue };
        if s.tok(k + 1) != Some(&Tok::Sub) || s.tok(k + 2) != Some(&Tok::LParen) {
            continue;
        }
        let Some((args, _)) = function(sheet, f).filter(|(a, _)| (2..=6).contains(&a.len())) else { continue };
        let Some(e) = s.close(k + 2) else { continue };
        let by = (k + 3..e).all(|j| matches!(s.tok(j), Some(Tok::Var(v)) if args.contains(v)));
        let fits = match &own {
            Some(own) => args.iter().all(|a| own.contains(a)),
            None => args.iter().any(|a| crate::equation::coord_index(a).is_none()),
        };
        // S_u と一緒に、引数の文字を番号つきの点 u_i（分割の点）に使う行は、リーマン和の読み
        let numbered = (0..s.len_tokens()).any(|j| s.tok(j + 1) == Some(&Tok::Sub) && matches!(s.tok(j), Some(Tok::Var(v)) if args.contains(v)));
        // f_x(1,2)・f_x' は、引数がある
        if !by || numbered || e == k + 3 || !fits || matches!(s.tok(e + 1), Some(Tok::LParen | Tok::Prime | Tok::Sub)) {
            continue;
        }
        let name = s.chars(s.start(k), s.end(e)).replace(' ', "");
        if sheet.params.keys().any(|p| p.starts_with(&format!("{f}_"))) || sheet.lines.iter().any(|l| l.trim() != line.trim() && l.replace(' ', "").starts_with(&format!("{name}="))) {
            continue;
        }
        out += &s.chars(from, s.end(e));
        out += &format!("({})", args.iter().map(|a| crate::views::written(a)).collect::<Vec<_>>().join(","));
        // f_x g_y: 並べた積の印を書く（(f_x)(g_y) の後ろの括弧は、点と読まれる）
        if matches!(s.tok(e + 1), Some(Tok::Var(_) | Tok::Num(_) | Tok::Func(_) | Tok::Op(_) | Tok::Const(_))) {
            out.push('*');
        }
        from = s.end(e);
    }
    (from > 0).then(|| {
        let new = out + &s.chars(from, s.len());
        defined.map_or(new.clone(), |(head, _)| format!("{head}={new}"))
    })
}
