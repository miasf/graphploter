//! 別の行で決めた経路の上の積分 $\int_C\bar z\,dz$・$\int_Cx\,ds$（$C(t)=(1+i)t,\ 0\le t\le1$）。経路を決める行の点の式と範囲を、
//! 積分の行の `@intset(C; …)`・`@intset((x,y),(x,y)∈C; …)` に入れて、範囲を書いた形 `@intset(点,範囲; …)` に直す。
//!
//! 経路の行の書き方（どれも同じ経路）:
//!
//! - $C(t)=(1+i)t,\ 0\le t\le1$・$\gamma\colon[0,1]\to\mathbb C,\ \gamma(t)=\dots$（範囲つきの関数 `C(t)=@cases(式,範囲)`）
//! - $C(t)=(1+i)t$ と、別の行の範囲 $0\le t\le1$（画面が一緒に渡す。`web/src/lib/views/quotientRows.ts`）
//! - $C\colon z=(1+i)t,\ 0\le t\le1$・$C\colon\mathbf r(t)=(t,t^2),\ 0\le t\le1$
//! - $C=\{(1+i)t\mid0\le t\le1\}$
//!
//! 商 $\mathbb C/\Lambda$ の道 $\gamma(t)=[it]$（$[\ ]$ は類）の上の $\int_\gamma c\,dz$ は、持ち上げた道 $it$ で計算する。
//!
//! 曲面 $S(u,v)=(u,v,3u),\ 0\le u\le1,\ 0\le v\le1$ の上の $\iint_S1\,dS$ も同じ（[`surface`]）。
//!
//! 範囲がどこにも無い $\gamma(t)=e^{it}$ は、今までどおり $0\le t\le2\pi$（`expand.rs` の `complex_path`）

use super::{Read, Sheet};
use crate::views::set_of_sets::{bare, braced, matching, name_of, split};

/// `a<=t<=b` の形の範囲なら、動く文字
fn range_letter(text: &str) -> Option<String> {
    let parts: Vec<&str> = text.split("<=").flat_map(|p| p.split('<')).map(str::trim).collect();
    let [lo, t, hi] = parts.as_slice() else { return None };
    let t = name_of(t)?;
    let plain = |e: &str| !e.is_empty() && !e.contains(['>', '=', '∈', '∣', ';']) && crate::parser::parse(e).is_ok_and(|e| !e.uses_var(&t));
    (!matches!(t.as_str(), "x" | "y" | "z") && plain(lo) && plain(hi)).then(|| t.clone())
}

/// 範囲つきの値 `@cases(式,範囲)` の式と範囲。組なら成分ごとに同じ範囲
fn ranged(body: &str) -> Option<(String, String)> {
    let t = bare(body);
    if let Some(r) = t.strip_prefix("@cases").filter(|r| matching(r) == Some(r.len() - 1)) {
        let inner = &r[1..r.len() - 1];
        let [value, range] = split(inner, |c| c == ',')[..] else { return None };
        return (!inner.contains(';') && range_letter(range).is_some()).then(|| (value.to_string(), range.to_string()));
    }
    let inner = t.strip_prefix('(').filter(|_| matching(t) == Some(t.len() - 1)).map(|r| &r[..r.len() - 1])?;
    let parts: Vec<(String, String)> = split(inner, |c| c == ',').into_iter().map(ranged).collect::<Option<_>>()?;
    let range = parts.first()?.1.clone();
    parts.iter().all(|p| p.1 == range).then(|| (format!("({})", parts.iter().map(|p| p.0.as_str()).collect::<Vec<_>>().join(",")), range))
}

/// 組 `(a, b)` の成分
fn components(point: &str) -> Option<Vec<&str>> {
    let t = bare(point);
    let parts = split(t.strip_prefix('(').filter(|_| matching(t) == Some(t.len() - 1)).map(|r| &r[..r.len() - 1])?, |c| c == ',');
    (parts.len() > 1).then_some(parts)
}

/// `名前(t)` の形の左辺なら、名前と文字。文字の添字の付いた名前 $C_R(t)$（文では `C_(R)(t)`）は、積分の下の `{C_R}` と同じ名前に
fn head(left: &str) -> Option<(String, String)> {
    let left = left.trim();
    let open = left.match_indices('(').map(|(k, _)| k).find(|k| matching(&left[*k..]) == Some(left.len() - k - 1))?;
    let name = left[..open].trim();
    let name = match name.strip_suffix(')').and_then(|n| n.split_once("_(")) {
        Some((base, sub)) => name_of(&format!("{{{}_{}}}", base.trim().trim_matches(['{', '}']), sub.trim().trim_matches(['{', '}'])))?,
        None => name_of(name)?,
    };
    Some((name, name_of(&left[open + 1..left.len() - 1])?))
}

/// 範囲を書いていない、文字の添字の付いた経路 $C_\varepsilon(t)=\varepsilon e^{it}$ が、$0\le t\le2\pi$ で 1 周して戻るか（数の添字の名前は `complex_path` が見る）
fn turns(point: &str, t: &str, sheet: &Sheet) -> bool {
    let at = |v: f64| {
        let mut params = sheet.params.clone();
        params.insert(t.into(), num_complex::Complex64::new(v, 0.0));
        crate::expand::isolated(|| crate::equation::eval_constant_complex(point, &params)).ok()
    };
    matches!((at(0.0), at(std::f64::consts::TAU), at(1.0)), (Some(a), Some(b), Some(c)) if (a - b).norm() <= 1e-9 * (1.0 + a.norm()) && (a - c).norm() > 1e-9)
}

/// 式の後ろの、括弧に入れた範囲 `z=4e^(it)(0<=t<=2 pi)` の、式と範囲
fn inside_brackets(text: &str) -> Option<(&str, &str)> {
    let t = text.trim_end();
    let (open, _) = t.match_indices('(').find(|(k, _)| matching(&t[*k..]) == Some(t.len() - k - 1))?;
    let range = &t[open + 1..t.len() - 1];
    range_letter(range).map(|_| (t[..open].trim_end(), range))
}

/// 名前 `name` の経路の、点の式・範囲・範囲を別の行から取ったか
fn declared(name: &str, sheet: &Sheet) -> Option<(String, String, bool)> {
    let same = |l: &str| name_of(l).as_deref() == Some(name);
    for l in &sheet.lines {
        let Some((left, right)) = l.split_once('=') else { continue };
        if left.ends_with(['<', '>']) {
            continue;
        }
        if let Some((_, t)) = head(left).filter(|h| h.0 == name) {
            if let Some((point, range)) = ranged(right) {
                return (range_letter(&range).as_deref() == Some(t.as_str())).then_some((point, range, false));
            }
            let Some(range) = sheet.lines.iter().find(|r| range_letter(r).as_deref() == Some(t.as_str())) else {
                return (left.contains("_(") && turns(right, &t, sheet)).then(|| (right.trim().to_string(), format!("0<={t}<=2 pi"), false));
            };
            return Some((right.trim().to_string(), range.trim().to_string(), true));
        }
        let Some(inner) = same(left).then(|| braced(bare(right))).flatten() else { continue };
        let [point, conds] = split(inner, |c| c == '∣')[..] else { continue };
        let conds = split(conds, |c| c == ',');
        // C: z = (1+i)t (0 ≤ t ≤ 1) の、括弧に入れた範囲
        let conds = match conds.as_slice() {
            [one] if one.contains('=') => inside_brackets(one).map_or(conds.clone(), |(rule, range)| vec![rule, range]),
            _ => conds,
        };
        // {(1+i)t | 0 ≤ t ≤ 1}
        if let [range] = conds.as_slice() {
            let t = range_letter(range)?;
            let moves = crate::parser::parse(point).is_ok_and(|e| e.uses_var(&t));
            return (moves && components(point).is_none()).then(|| (point.to_string(), range.to_string(), false));
        }
        // C: z = (1+i)t, 0 ≤ t ≤ 1 ・ C: r(t) = (t, t²), 0 ≤ t ≤ 1
        let [rule, range] = conds[..] else { continue };
        let (Some(t), Some((own, body))) = (range_letter(range), rule.split_once('=')) else { continue };
        let own = head(own).filter(|h| h.1 == t).map(|h| h.0).or_else(|| name_of(own))?;
        if matches!(own.as_str(), "z" | "r" | "vec_r") {
            return Some((body.trim().to_string(), range.to_string(), false));
        }
    }
    None
}

/// 名前 `name` の経路の、点の式・媒介変数・範囲の両端（[`super::declared_path`]）
pub(super) fn ends(name: &str, sheet: &Sheet) -> Option<(String, String, String, String)> {
    if let Some((point, range, _)) = declared(name, sheet) {
        let parts: Vec<&str> = range.split("<=").flat_map(|p| p.split('<')).map(str::trim).collect();
        let [lo, _, hi] = parts.as_slice() else { return None };
        return Some((point, range_letter(&range)?, lo.to_string(), hi.to_string()));
    }
    sheet.lines.iter().find_map(|l| {
        let (left, right) = l.split_once('=')?;
        let (_, t) = head(left).filter(|h| h.0 == name)?;
        turns(right, &t, sheet).then(|| (right.trim().to_string(), t, "0".to_string(), "2 pi".to_string()))
    })
}

/// 範囲つきの組 `(@cases(u,0<=u<=1,0<=v<=1), …)` の、点と条件の並び
fn bounded(body: &str) -> Option<(String, String)> {
    let part = |c: &str| {
        let r = bare(c).strip_prefix("@cases").filter(|r| matching(r) == Some(r.len() - 1))?;
        let inner = &r[1..r.len() - 1];
        let (value, conds) = split(inner, |c| c == ',').split_first().map(|(v, c)| (v.to_string(), c.join(",")))?;
        (!inner.contains(';') && !conds.is_empty()).then_some((value, conds))
    };
    if let Some((point, conds)) = part(body) {
        return components(&point).is_some().then_some((point, conds));
    }
    let parts: Vec<(String, String)> = components(body)?.into_iter().map(part).collect::<Option<_>>()?;
    let conds = parts.first()?.1.clone();
    parts.iter().all(|p| p.1 == conds).then(|| (format!("({})", parts.iter().map(|p| p.0.as_str()).collect::<Vec<_>>().join(",")), conds))
}

/// 名前 `name` の曲面 $S(u,v)=(x,y,z)$ の、点の式・範囲・範囲を別の行から取ったか。範囲が足りなければ、決めずに断る
fn surface(name: &str, sheet: &Sheet) -> Result<Option<(String, String, bool)>, String> {
    for l in &sheet.lines {
        let Some((left, right)) = l.split_once('=').filter(|(l, _)| !l.ends_with(['<', '>'])) else { continue };
        // S(u,v) = (…) ・ S: r(u,v) = (…), 0 ≤ u ≤ 1, 0 ≤ v ≤ 1
        let (head, body, own) = if name_of(left).as_deref() == Some(name) {
            let Some(inner) = braced(bare(right)) else { continue };
            let [_, conds] = split(inner, |c| c == '∣')[..] else { continue };
            let conds = split(conds, |c| c == ',');
            let Some((rule, more)) = conds.split_first() else { continue };
            let Some((head, body)) = rule.split_once('=') else { continue };
            (head.trim(), body.trim().to_string(), more.join(","))
        } else {
            (left.trim(), right.trim().to_string(), String::new())
        };
        let Some(open) = head.find('(').filter(|k| matching(&head[*k..]) == Some(head.len() - k - 1)) else { continue };
        let called = name_of(&head[..open]);
        if !(called.as_deref() == Some(name) || !own.is_empty() && matches!(called.as_deref(), Some("r" | "vec_r"))) {
            continue;
        }
        let letters: Vec<String> = split(&head[open + 1..head.len() - 1], |c| c == ',').into_iter().filter_map(name_of).collect();
        let [u, v] = letters.as_slice() else { continue };
        if let Some((point, conds)) = bounded(&body) {
            return Ok((components(&point).is_some_and(|c| c.len() == 3)).then_some((point, conds, false)));
        }
        if components(&body).is_none_or(|c| c.len() != 3) {
            continue;
        }
        if !own.is_empty() {
            return Ok(Some((body, own, false)));
        }
        let find = |t: &str| sheet.lines.iter().flat_map(|r| split(r, |c| c == ',')).find(|r| range_letter(r).as_deref() == Some(t));
        let (Some(a), Some(b)) = (find(u), find(v)) else {
            let shown = crate::contour::name_label(name);
            return Err(format!("曲面 {shown} の範囲が決まっていません。{shown}({u}, {v}) = … の後ろに「, 0 ≤ {u} ≤ 1, 0 ≤ {v} ≤ 1」のように続けるか、範囲の行を足してください"));
        };
        return Ok(Some((body, format!("{},{}", a.trim(), b.trim()), true)));
    }
    Ok(None)
}

/// 商の道 `[点]`（式だけの行では切り捨ての `@gauss(点)` になる）の、持ち上げた点の式。道の全体が切り捨てだと階段で、積分の経路にならない
fn lifted(point: &str) -> Option<&str> {
    let r = bare(point).strip_prefix("@gauss")?;
    (r.starts_with('(') && matching(r) == Some(r.len() - 1)).then(|| r[1..r.len() - 1].trim())
}

/// 積分の記号の後ろの、括弧の中（被積分関数）が z によらないか
fn constant_integrand(after: &str) -> bool {
    let after = after.trim_start();
    let Some(end) = matching(after).filter(|_| after.starts_with('(')) else { return false };
    crate::parser::parse(&after[1..end]).is_ok_and(|e| !e.uses_var("z"))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains("@intset(") {
        return Ok(None);
    }
    let mut out = String::new();
    let mut rest = line;
    let mut changed = false;
    while let Some(k) = rest.find("@intset(") {
        let open = k + "@intset".len();
        out.push_str(&rest[..open]);
        rest = &rest[open..];
        let Some(end) = matching(rest) else { break };
        let parts = split(&rest[1..end], |c| c == ';');
        let [over, marks @ ..] = parts.as_slice() else { break };
        let places = split(over, |c| c == ',');
        let complex = marks.iter().any(|m| m.contains("d_z}"));
        let name = match places.as_slice() {
            [n] => name_of(n),
            [p, cond] => cond.split_once('∈').filter(|(l, _)| l.trim() == *p && matches!(*p, "(x,y)" | "(x,y,z)")).and_then(|(_, n)| name_of(n)),
            _ => None,
        };
        let over_surface = marks.iter().any(|m| m.contains("d_S}"));
        let found = match &name {
            Some(n) if over_surface => surface(n, sheet)?,
            Some(n) => declared(n, sheet),
            None => None,
        };
        let Some((point, range, apart)) = found else { continue };
        let shown = crate::contour::name_label(name.as_deref().unwrap_or_default());
        let point = match lifted(&point).filter(|_| complex) {
            Some(up) if constant_integrand(&rest[end + 1..]) => {
                notes.push(format!("{shown} は類の道なので、持ち上げた道 {up} で計算"));
                up.to_string()
            }
            Some(up) => {
                return Err(format!(
                    "{shown} は商の道（[ ] は類）です。被積分関数が z によるときは、格子でずらしても同じ値になる関数でないと積分が決まりません。持ち上げた道を {shown}(t) = {up} のように書いてください"
                ))
            }
            None => point,
        };
        let tuple = components(&point).is_some();
        // 複素積分の経路を実の組 (cos t, sin t) で書いた行は、x + iy に
        let point = match (complex && places.len() == 1 && tuple, tuple) {
            (true, _) => {
                let Some([x, y]) = components(&point).as_deref().and_then(|v| <[&str; 2]>::try_from(v).ok()) else { continue };
                format!("({x})+i*({y})")
            }
            (false, false) if places.len() == 2 => continue,
            _ => point,
        };
        out.push_str(&format!("({point},{range}; {})", marks.join("; ")));
        rest = &rest[end + 1..];
        changed = true;
        let pretty = range.replace("<=", " ≤ ").replace('<', " < ").replace("pi", "π");
        notes.push(format!("{} {shown} の範囲は {}{}", if over_surface { "曲面" } else { "経路" }, pretty.split_whitespace().collect::<Vec<_>>().join(" "), if apart { "（別の行の範囲）" } else { "" }));
    }
    out.push_str(rest);
    Ok(changed.then_some(out))
}
