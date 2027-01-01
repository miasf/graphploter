//! 極座標のコーシー・リーマンの式など、引数を略した偏微分 $\frac{\partial u}{\partial r}=\frac1r\frac{\partial v}{\partial\theta}$・$u_r=\frac1rv_\theta$ を、
//! 引数まで書いた形にそろえる。
//!
//! - 画面が 1 つの名前 `{v_theta}` にした添字の偏微分を、微分の式に
//! - 右辺に決めていない文字（$u(r,\theta)=r^n\cos n\theta$ の n）がある関数は、略した引数を補う
//!   （補わないと u が定数と読まれ、$\frac{\partial u}{\partial r}=0$ が「真」になっていた）

use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::{Read, Sheet};

struct Function {
    name: String,
    args: Vec<String>,
    /// 右辺に、値を決めていない文字があるか
    open: bool,
}

/// 2 変数以上の関数を決める行
fn functions(sheet: &Sheet, line: &str) -> Vec<Function> {
    sheet
        .lines
        .iter()
        .filter(|l| l.trim() != line)
        .filter_map(|l| {
            let s = Scan::new(l)?;
            let Some(Tok::Var(name)) = s.tok(0) else { return None };
            if s.tok(1) != Some(&Tok::LParen) {
                return None;
            }
            let end = s.close(1)?;
            let args: Vec<String> = (2..end).step_by(2).map(|k| if let Some(Tok::Var(v)) = s.tok(k) { Some(v.clone()) } else { None }).collect::<Option<_>>()?;
            if args.len() < 2 || s.tok(end + 1) != Some(&Tok::Rel(crate::parser::Rel::Eq)) {
                return None;
            }
            let right = Scan::new(&s.from(end + 2))?;
            let defined = |n: &str| sheet.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, _)| h.split('(').next().is_some_and(|h| crate::views::unwritten(h.trim()) == n)));
            let open = right.names().iter().any(|n| !args.contains(n) && !sheet.params.contains_key(n) && !defined(n));
            Some(Function { name: name.clone(), args, open })
        })
        .collect()
}

/// 添字の偏微分 $u_r$・$u_{rr}$・$u_{xy}$ の、微分する順の変数と、終わりの括弧の番号
fn subscripts(s: &Scan, k: usize, f: &Function) -> Option<(Vec<String>, usize)> {
    (s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen)).then_some(())?;
    let end = s.close(k + 2)?;
    (end > k + 3 && s.tok(end + 1) != Some(&Tok::LParen)).then_some(())?;
    let mut by = Vec::new();
    for j in k + 3..end {
        let Some(Tok::Var(v)) = s.tok(j) else { return None };
        if f.args.contains(v) {
            by.push(v.clone());
        } else {
            by.extend(v.chars().map(String::from));
        }
    }
    by.iter().all(|v| f.args.contains(v)).then_some((by, end))
}

fn told(line: &str, sheet: &Sheet) -> Option<String> {
    if !line.contains('=') || !(line.contains("@diff(") || line.contains('_')) || line.contains(['⇒', '⦃', '∈', ';']) {
        return None;
    }
    let s = Scan::new(line)?;
    let all = functions(sheet, line);
    if all.is_empty() {
        return None;
    }
    let written = crate::views::written;
    let call = |f: &Function| format!("{}({})", written(&f.name), f.args.iter().map(|a| written(a)).collect::<Vec<_>>().join(","));
    // 微分に続く略した名前が、決めていない文字のある関数のときだけ、ほかの所の略した名前も補う
    let bare = |k: usize| !matches!(s.tok(k + 1), Some(Tok::LParen | Tok::Sub | Tok::Prime)) && !(matches!(k.checked_sub(1).and_then(|j| s.tok(j)), Some(Tok::LParen)) && s.tok(k + 1) == Some(&Tok::RParen));
    let fill = (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(v)) if all.iter().any(|f| f.name == *v && f.open && subscripts(&s, k, f).is_some()))) || (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Op(o)) if o == "diff") && s.close(k + 1).is_some_and(|e| matches!(s.tok(e + 1), Some(Tok::Var(v)) if bare(e + 1) && all.iter().any(|f| f.open && f.name == *v && matches!(s.tok(k + 2), Some(Tok::Var(by)) if f.args.contains(by))))));
    // f(z)=u(x,y)+iv(x,y) の f'(z) は、z=x+iy の x での微分
    let parts: Vec<(String, String)> = sheet.lines.iter().filter(|l| l.trim() != line).filter_map(|l| {
        let (head, body) = l.split_once('=')?;
        let name = head.trim().strip_suffix("(z)")?.trim();
        let inner = Scan::new(body)?.names();
        (name.chars().count() == 1 && !inner.iter().any(|n| n == "z") && inner.iter().any(|n| all.iter().any(|f| f.name == *n && f.args == ["x", "y"]))).then(|| (name.to_string(), body.trim().to_string()))
    }).collect();
    // $u_xu_y$ の、前の因子との間の積の印（並べた括弧のままだと、値の組・関数の値と読む段がある）
    let times = |k: usize| {
        let product = match k.checked_sub(1).and_then(|j| s.tok(j)) {
            Some(Tok::Var(_) | Tok::Num(_)) => true,
            Some(Tok::RParen) => (0..k).find(|&o| s.close(o) == Some(k - 1)).is_some_and(|o| !matches!(o.checked_sub(1).and_then(|j| s.tok(j)), Some(Tok::Op(_) | Tok::Func(_)))),
            _ => false,
        };
        if product { "*" } else { "" }
    };
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        if s.start(k) < from {
            continue;
        }
        let slope = s.tok(k + 1) == Some(&Tok::Prime) && s.tok(k + 2) == Some(&Tok::LParen) && matches!(s.tok(k + 3), Some(Tok::Var(z)) if z == "z") && s.tok(k + 4) == Some(&Tok::RParen);
        if let Some((_, body)) = parts.iter().find(|p| slope && p.0 == *v) {
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(&format!("(@diff(x) ({body}))"));
            from = s.end(k + 4);
            continue;
        }
        // 決めていない文字のある関数は、添字の微分も同じ形に
        if let Some((f, by, end)) = all.iter().find(|f| f.name == *v && f.open).and_then(|f| subscripts(&s, k, f).map(|(by, end)| (f, by, end))) {
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(times(k));
            out.push_str(&by.iter().fold(call(f), |inner, x| format!("(@diff({}) ({inner}))", written(x))));
            from = s.end(end);
            continue;
        }
        let new = if let Some(f) = all.iter().find(|f| f.name == *v && f.open && fill && bare(k)) {
            format!("({})", call(f))
        } else {
            let Some((name, by)) = v.split_once('_') else { continue };
            let Some(f) = all.iter().find(|f| f.name == name && f.args.iter().any(|a| a == by)) else { continue };
            if sheet.params.contains_key(v) || matches!(s.tok(k + 1), Some(Tok::LParen)) {
                continue;
            }
            format!("(@diff({}) ({}))", written(by), call(f))
        };
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(times(k));
        out.push_str(&new);
        from = s.end(k);
    }
    (from > 0).then(|| out + &s.chars(from, s.len()))
}

pub(crate) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), sheet))
}
