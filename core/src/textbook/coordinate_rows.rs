//! 座標を式で決めた行 $x=r\cos\theta,\ y=r\sin\theta$ の下の $\frac{\partial(x,y)}{\partial(r,\theta)}$・$\frac{\partial x}{\partial r}$ と、
//! 記号で書いたフーリエ変換 $\mathcal F[f](\xi)$。
//!
//! | 書き方 | 直した文 |
//! |---|---|
//! | $\frac{\partial(x,y)}{\partial(r,\theta)}$（$x=\dots$・$y=\dots$ の行があるとき） | 分子に、その行の右辺を入れた関数行列式 |
//! | $\frac{\partial x}{\partial r}$（同じ） | $\frac{\partial}{\partial r}(r\cos\theta)$ |
//! | $\mathcal F[f](\xi)$ | $\int_{-\infty}^\infty f(x)e^{-2\pi ix\xi}\,dx$ |
//! | $\mathcal F[f](\omega)$・$\mathcal F[f](k)$ | $\int_{-\infty}^\infty f(x)e^{-i\omega x}\,dx$ |
//!
//! 引数のある $x(r,\theta)=\dots$ の行は [`crate::views::coordinate_functions`]。変換の約束は、行に注で書く。$\mathcal F$ を行で決めた一覧では、
//! 何もしない

use crate::eval::Params;
use crate::views::set_of_sets::{matching, split};

const COORDINATES: [&str; 3] = ["x", "y", "z"];
const TRANSFORM: &str = "{cal_F}";

/// 座標の行 `x=r cos theta` の右辺。座標を使わず、座標でない文字のある式だけ
fn sides(src: &str) -> Vec<(&'static str, String)> {
    let read = |name: &'static str| {
        let mut found = src.lines().filter_map(|l| {
            let (left, right) = l.split_once('=')?;
            let names = (left.trim() == name && !right.contains(['=', '<', '>', '≤', '≥', '≠', '∣', '∈'])).then(|| crate::generic::Scan::new(right))??.names();
            // 円柱座標の z=z
            if name == "z" && right.trim() == "z" {
                return Some("z".to_string());
            }
            (!names.is_empty() && !names.iter().any(|n| COORDINATES.contains(&n.as_str()))).then(|| right.trim().to_string())
        });
        // 同じ座標の行が 2 本あれば、どちらか決められない
        found.next().filter(|_| found.next().is_none()).map(|r| (name, r))
    };
    COORDINATES.into_iter().filter_map(read).collect()
}

/// 文字 `v` が式 `e` にあるか
fn uses(e: &str, v: &str) -> bool {
    crate::generic::Scan::new(e).is_some_and(|s| s.names().iter().any(|n| n == v))
}

fn plain(v: &str) -> String {
    v.trim().trim_matches(['{', '}']).to_string()
}

fn jacobian(line: &str, sides: &[(&'static str, String)], params: &Params) -> Option<String> {
    let mut now = line.to_string();
    let mut hit = false;
    let mut moving: Vec<String> = Vec::new();
    let right = |t: &str, vars: &[&str]| sides.iter().find(|s| s.0 == t.trim()).filter(|s| vars.iter().any(|v| uses(&s.1, &plain(v)))).map(|s| s.1.clone());
    let mut from = 0;
    while let Some(at) = now[from..].find("@jacobianof(").map(|k| k + from) {
        let open = at + "@jacobianof".len();
        from = open;
        let Some(end) = matching(&now[open..]).map(|e| e + open) else { break };
        let inner = now[open + 1..end].to_string();
        let parts = split(&inner, |c| c == ',');
        let Some((top, vars)) = parts.split_first() else { continue };
        let Some(items) = top.trim().strip_prefix('(').and_then(|t| t.strip_suffix(')')).map(|t| split(t, |c| c == ',')) else { continue };
        let opened: Vec<Option<String>> = items.iter().map(|t| right(t, vars)).collect();
        let same = sides.iter().any(|s| s.0 == "z" && s.1 == "z");
        if vars.iter().any(|v| COORDINATES.contains(&v.trim()) && !(same && v.trim() == "z")) || opened.iter().any(Option::is_none) {
            continue;
        }
        let new = format!("(({}),{})", opened.into_iter().flatten().collect::<Vec<_>>().join(","), vars.join(","));
        now.replace_range(open..=end, &new);
        moving.extend(vars.iter().map(|v| v.trim().to_string()));
        hit = true;
    }
    // ∂x/∂r
    let mut from = 0;
    while let Some(at) = now[from..].find("@diff(").map(|k| k + from) {
        let open = at + "@diff".len();
        from = open;
        let Some(end) = matching(&now[open..]).map(|e| e + open) else { break };
        let var = split(&now[open + 1..end], |c| c == ',').first().map(|v| plain(v)).unwrap_or_default();
        let rest = &now[end + 1..];
        let k = end + 1 + (rest.len() - rest.trim_start().len());
        let Some(name) = COORDINATES.into_iter().find(|c| now[k..].starts_with(c) && !now[k + 1..].starts_with(|c: char| c.is_alphanumeric() || matches!(c, '_' | '(' | '^' | '\''))) else { continue };
        // 時刻 t での微分は、動く点・微分方程式の行の読み（generic/dependent.rs）
        if COORDINATES.contains(&var.as_str()) || var == "t" {
            continue;
        }
        if let Some(r) = right(name, &[&var]) {
            now.replace_range(k..k + 1, &format!("({r})"));
            hit = true;
        }
    }
    // 関数行列式の等式は、変わる文字のどの値でも（右辺が r² だけのとき、r の方程式と読まない）
    if !moving.is_empty() && now.matches('=').count() == 1 && !now.contains(['∣', '∧', '∨', '⇒', '⇔']) && !["@forall(", "@exists(", "@at("].iter().any(|h| now.contains(h)) {
        let mut front = String::new();
        let mut done: Vec<String> = Vec::new();
        for v in sides.iter().flat_map(|s| crate::generic::Scan::new(&s.1).map(|s| s.names()).unwrap_or_default()) {
            let own = moving.iter().any(|m| plain(m) == v);
            if own && !done.contains(&v) && !params.contains_key(&v) {
                front += &format!("@forall({}) ", crate::views::written(&v));
                done.push(v);
            }
        }
        now = format!("{front}{now}");
    }
    hit.then_some(now)
}

/// 記号のフーリエ変換と、注
fn transform(line: &str, src: &str, params: &Params) -> Option<(String, String)> {
    let mut now = line.to_string();
    let mut told = None;
    let mut from = 0;
    while let Some(at) = now[from..].find(TRANSFORM).map(|k| k + from) {
        from = at + TRANSFORM.len();
        let rest = now[from..].trim_start();
        let (inverse, rest) = match rest.strip_prefix("^(-1)") {
            Some(r) => (true, r.trim_start()),
            None => (false, rest),
        };
        let open = now.len() - rest.len();
        if !rest.starts_with(['[', '(']) {
            continue;
        }
        let Some(end) = matching(rest).map(|e| e + open) else { continue };
        let after = now[end + 1..].trim_start();
        let next = now.len() - after.len();
        let Some(close) = after.starts_with('(').then(|| matching(after)).flatten().map(|e| e + next) else { continue };
        let (inner, at_value) = (now[open + 1..end].trim().to_string(), now[next + 1..close].trim().to_string());
        // 関数の名前だけなら f(x)
        let scan = crate::generic::Scan::new(&inner)?;
        let single = scan.len_tokens() == 1;
        let function = single && plain(&inner).starts_with("one_") || single && src.lines().filter_map(crate::parser::definition_head).any(|h| h.0 == plain(&inner) && h.1.len() == 1);
        let names = scan.names();
        let moving = ["x", "t", "xi", "omega", "k", "s"].into_iter().find(|v| names.iter().any(|n| n == v) && !params.contains_key(*v));
        let own = match moving {
            _ if function => if plain(&at_value) == "x" { "t" } else { "x" },
            Some(v) => v,
            None => continue,
        };
        // 変換の後の文字と、積分の文字が同じなら読めない
        if plain(&at_value) == own {
            continue;
        }
        let f = if function { format!("{inner}({})", crate::views::written(own)) } else { format!("({inner})") };
        // 約束: ω・k なら角振動数、ほかは振動数。逆変換は、変換の側の文字で決める
        let frequency = if inverse { own.to_string() } else { plain(&at_value) };
        let angular = matches!(frequency.as_str(), "omega" | "k");
        let v = crate::views::written(own);
        let (sign, scale) = (if inverse { "" } else { "-" }, if angular { "" } else { "2 pi " });
        let front = if inverse && angular { "((1)/(2 pi))*" } else { "" };
        let new = format!("({front}@int({v},-∞,∞)({f}*e^({sign}{scale}i*{v}*({at_value}))))");
        now.replace_range(at..=close, &new);
        from = at + new.len();
        told = Some(match (inverse, angular) {
            (false, false) => "ℱ[f](ξ) は ∫ f(x)e^{−2πixξ} dx と読みました（ω・k なら ∫ f(x)e^{−iωx} dx）",
            (false, true) => "ℱ[f](ω) は ∫ f(x)e^{−iωx} dx と読みました（ξ なら ∫ f(x)e^{−2πixξ} dx）",
            (true, false) => "ℱ⁻¹[g](x) は ∫ g(ξ)e^{2πixξ} dξ と読みました",
            (true, true) => "ℱ⁻¹[g](x) は (1/2π)∫ g(ω)e^{iωx} dω と読みました",
        });
    }
    told.map(|n| (now, n.to_string()))
}

/// 返すのは、書き直した一覧と注
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<(String, Option<String>)> {
    let ours = |t: &str| t.contains("@jacobianof((") || t.contains("@diff(") || t.contains(TRANSFORM);
    if !ours(src) && !rows.iter().any(|r| ours(r)) {
        return None;
    }
    let whole = src.lines().map(str::to_string).chain(rows.iter().cloned()).collect::<Vec<_>>().join("\n");
    let sides = sides(&whole);
    let sets = src.lines().any(|l| l.trim_start().strip_prefix(TRANSFORM).is_some_and(|r| r.trim_start().starts_with(['=', '⊆'])));
    if sides.is_empty() && (sets || !whole.contains(TRANSFORM)) {
        return None;
    }
    let one = |l: &str| -> Option<(String, Option<String>)> {
        let opened = if sides.is_empty() { None } else { jacobian(l, &sides, params) };
        let t = opened.as_deref().unwrap_or(l);
        match transform(t, src, params).filter(|_| !sets) {
            Some((t, n)) => Some((t, Some(n))),
            None => opened.clone().map(|t| (t, None)),
        }
    };
    let mut told = None;
    let mut changed = false;
    for r in rows.iter_mut() {
        if let Some((t, n)) = one(r) {
            *r = t;
            told = told.or(n);
            changed = true;
        }
    }
    let lines: Vec<String> = src.lines().map(|l| one(l).map(|x| x.0).inspect(|_| changed = true).unwrap_or_else(|| l.to_string())).collect();
    changed.then(|| (lines.join("\n"), told))
}
