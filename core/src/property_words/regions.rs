//! 写像の像で決めた範囲 $D=\{T(u,v)\mid0\le u\le1,\ 0\le v\le1\}$ の上の積分を、変数変換の式に。
//!
//! $\iint_Df(x,y)\,dx\,dy=\int\!\!\int f(T(u,v))\,\lvert\det DT(u,v)\rvert\,du\,dv$。$T$ が 1 次式（係数は分数）で $\det DT\ne0$ なら、いつも 1 対 1 なので使える。
//! 1 次式でない $T$・動く範囲がほかの文字によるものは、ここでは直さない（数値の積分のまま）。

use super::*;
use crate::exact::num::Rat;

/// 範囲の条件 `lo<=u<=hi` の、文字と両端
fn bound(t: &str) -> Option<(String, String, String)> {
    let t = bare(t);
    let marks = outside(t, |c| matches!(c, '<' | '>'));
    let [(a, x), (b, y)] = marks[..] else { return None };
    let after = |k: usize| k + 1 + usize::from(t[k + 1..].starts_with('='));
    let (l, m, r) = (t[..a].trim(), t[after(a)..b].trim(), t[after(b)..].trim());
    let v = name_of(m)?;
    match (x, y) {
        ('<', '<') => Some((v, l.into(), r.into())),
        ('>', '>') => Some((v, r.into(), l.into())),
        _ => None,
    }
}

fn components(t: &str) -> Option<Vec<String>> {
    let t = t.trim();
    (t.starts_with('(') && matching(t) == Some(t.len() - 1)).then(|| split(&t[1..t.len() - 1], |c| c == ',').iter().map(|x| x.trim().to_string()).collect())
}

fn number(q: &Rat) -> String {
    if q.denominator().to_string() == "1" { q.numerator().to_string() } else { format!("(({})/({}))", q.numerator(), q.denominator()) }
}

fn determinant(m: &[Vec<Rat>]) -> Rat {
    if m.len() == 1 {
        return m[0][0].clone();
    }
    (0..m.len()).fold(Rat::ZERO, |sum, j| {
        let small: Vec<Vec<Rat>> = m[1..].iter().map(|r| r.iter().enumerate().filter(|(k, _)| *k != j).map(|(_, q)| q.clone()).collect()).collect();
        let term = m[0][j].clone() * determinant(&small);
        if j % 2 == 0 { sum + term } else { sum - term }
    })
}

/// `@intset((x,y),(x,y)∈D; {d_x},{d_y})(f)` を、D を決めた 1 次の写像で書き直す
pub(super) fn read(sheet: &mut Sheet, t: &str) -> Option<String> {
    let from = t.find("@intset(")?;
    let open = from + "@intset".len();
    let close = open + matching(&t[open..])?;
    let [head, kind] = split(&t[open + 1..close], |c| c == ';')[..] else { return None };
    // 微分形式の積分・線素の積分は、ほかの段で
    if !kind.contains("{d_") {
        return None;
    }
    let (point, set) = head.split_once('∈')?;
    // 点と、点の成分
    let [names, same] = split(point, |c| c == ',')[..] else { return None };
    let coords = components(names)?;
    if tight(names) != tight(same) || !coords.iter().all(|c| name_of(c).is_some()) {
        return None;
    }
    let body_open = close + 1;
    let rest = &t[body_open..];
    let lead = rest.len() - rest.trim_start().len();
    let end = lead + matching(&rest[lead..]).filter(|_| rest.trim_start().starts_with('('))?;
    let body = &rest[lead + 1..end];
    let inner = match name_of(set.trim()) {
        Some(n) => sheet.row(&n)?,
        None => set.trim().to_string(),
    };
    let inner = braced(inner.trim())?.to_string();
    let [image, cond] = split(&inner, |c| c == '∣')[..] else { return None };
    let ranges: Option<Vec<_>> = split(cond, |c| matches!(c, ',' | '∧')).iter().map(|c| bound(c)).collect();
    let ranges = ranges?;
    let n = coords.len();
    if ranges.len() != n || !ranges.iter().all(|(v, a, b)| sheet.page.free(v) && [a, b].iter().all(|e| clean(e) && Scan::new(e).is_some_and(|s| !s.names().iter().any(|w| ranges.iter().any(|r| r.0 == *w))))) {
        return None;
    }
    // T(u,v) か、組
    let map = match components(image) {
        Some(v) => v,
        None => {
            let (f, args) = image.trim().split_once('(')?;
            let (own, value) = sheet.page.function(&name_of(f)?)?;
            let args: Vec<String> = split(args.strip_suffix(')')?, |c| c == ',').iter().map(|a| a.trim().to_string()).collect();
            if own.len() != args.len() {
                return None;
            }
            components(&crate::algebra::substitute(&value, &own.iter().collect::<Vec<_>>(), &args)?)?
        }
    };
    // 座標のままの範囲
    if map.len() != n || map.iter().all(|m| name_of(m).is_some()) {
        return None;
    }
    // 偏微分係数が全部分数なら、1 次式
    let cells: Vec<String> = map.iter().map(|f| ranges.iter().map(|(v, ..)| format!("@diff({}) ({f})", crate::views::written(v))).collect::<Vec<_>>().join(",")).collect();
    let slopes = matrices::rational(sheet, &format!("⟦{}⟧", cells.join(";")))?;
    if slopes.len() != n || slopes.iter().any(|r| r.len() != n) {
        return None;
    }
    let det = determinant(&slopes);
    if det.is_zero() {
        return None;
    }
    let size = if det < Rat::ZERO { -det } else { det };
    let inside = crate::algebra::substitute(body, &coords.iter().collect::<Vec<_>>(), &map.iter().map(|m| format!("({m})")).collect::<Vec<_>>())?;
    let whole = ranges.iter().fold(format!("({inside})"), |f, (v, a, b)| format!("@int({},{a},{b})({f})", crate::views::written(v)));
    sheet.by(format!("変数変換: 範囲は 1 次の写像の像なので、∫ f(T(…)) |det DT| で計算（|det DT| = {}）", number(&size).replace(['(', ')'], "")));
    // 範囲の名前が D だと、後ろの DT(u,v) が D と T の積にも読めるので、J_T と書く
    let after = match image.trim().split_once('(').and_then(|(f, _)| name_of(f)) {
        Some(f) => rest[end + 1..].replace(&format!("D{}(", crate::views::written(&f)), &format!("J_({})(", crate::views::written(&f))),
        None => rest[end + 1..].to_string(),
    };
    Some(format!("{}({}*{whole}){after}", &t[..from], number(&size)))
}
