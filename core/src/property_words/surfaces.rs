//! 曲面の行が 1 本だけの一覧の、名前を略した曲率の行（[`super::curves`] の続き）。
//!
//! | 行 | 読み |
//! |---|---|
//! | $h(x,y)=xy$ の下の $K=-\frac1{(1+x^2+y^2)^2}$・$H=\dots$（右辺に曲面の文字がある） | 曲面の曲率がその式か（どの点でも） |
//! | $K=\frac{h_{xx}h_{yy}-h_{xy}^2}{(1+h_x^2+h_y^2)^2}$ の下の $K(0,0)=-1$ | 上の行の式の、その点の値 |
//! | $K(0,0)=-1$・$EG-F^2=1+x^2+y^2$（$h(x,y)$ は数。$z=xy$ の行でもよい） | グラフ $(x,y,h(x,y))$ の量 |
//! | $X(u,v)=(\cos u\sin v,\sin u\sin v,\cos v)$ の下の $K=1$・$H=0$ | 曲面の曲率がその定数か。$H$ の符号は法線の向きで変わるので、大きさで比べる |
//!
//! グラフ $h(x,y)$ の下や、ほかの行が $K$ を使う一覧の $K=1$ は、定数を決める行のまま

use super::curves::{formula, Quantity};
use super::*;
use crate::parser::Tok;

fn quantity(n: &str) -> Option<Quantity> {
    match n {
        "K" => Some(Quantity::Gauss),
        "H" => Some(Quantity::Mean),
        _ => None,
    }
}

/// 名前 1 つの左辺 `K=…`・`H=…` の、名前と右辺
fn named(t: &str) -> Option<(&str, &str)> {
    let (h, r) = t.split_once('=')?;
    let h = h.trim();
    (quantity(h).is_some() && !r.contains(['=', '<', '>', '≤', '≥', '⦃', '⟦', '['])).then_some((h, r.trim()))
}

pub(super) fn about(l: &str) -> bool {
    named(l).is_some()
}

/// 名前の無いグラフの行 `z=xy` を、関数の行 `{zgraph}(x,y)=xy` に（曲率の行 `row` があり、ほかに 2 変数の行が無いとき）
pub(super) fn graph(row: &str, src: &str) -> Option<String> {
    let asks = named(row).is_some_and(|(_, r)| ["x", "y"].iter().any(|v| crate::generic::uses(r, v))) || ["K(", "H(", "EG", "LN"].iter().any(|w| row.contains(w)) && row.contains('=');
    if !asks || src.lines().any(|l| crate::parser::definition_head(l).is_some_and(|h| h.1.len() == 2)) {
        return None;
    }
    let mut found = src.lines().filter_map(|l| l.trim().strip_prefix("z=")).map(str::trim);
    let body = found.next().filter(|_| found.next().is_none())?;
    let fine = !body.contains(['=', '<', '>', '≤', '≥', '⦃', '⟦', '[', ';', '@']) && !crate::generic::uses(body, "z") && ["x", "y"].iter().any(|v| crate::generic::uses(body, v));
    fine.then(|| format!("{GRAPH}(x,y)={body}"))
}

/// 名前の無いグラフに付ける名前
const GRAPH: &str = "{zgraph}";

/// 2 変数の行が 1 本だけの曲面: 名前・引数・グラフか
fn only(sheet: &Sheet) -> Option<(String, Vec<String>, bool)> {
    let mut found: Vec<(String, Vec<String>, bool)> = Vec::new();
    for l in &sheet.page.lines {
        let Some((name, _)) = crate::parser::definition_head(l) else { continue };
        let Some((args, body)) = sheet.page.function(&name) else { continue };
        if args.len() != 2 || found.iter().any(|f| f.0 == name) {
            continue;
        }
        let b = body.trim();
        let parts = if b.starts_with('(') && matching(b) == Some(b.len() - 1) { split(&b[1..b.len() - 1], |c| c == ',').len() } else { 1 };
        if parts == 1 && quantity(&name).is_some() || parts == 2 || b.contains(['⦃', '⟦', '=']) {
            continue;
        }
        found.push((name, args.clone(), parts == 1));
    }
    if let [_] = found.as_slice() { found.pop() } else { None }
}

/// 式の中の、字句 1 つの文字 `args` を点 `at` に替える。偏導関数 `h_(xx)` には点を付ける
fn placed(text: &str, f: &str, args: &[String], at: &[String]) -> Option<String> {
    let s = Scan::new(text)?;
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    let point = at.join(",");
    while k < s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else {
            k += 1;
            continue;
        };
        if v == f && s.tok(k + 1) == Some(&Tok::Sub) {
            let e = s.close(k + 2)?;
            if s.tok(e + 1) != Some(&Tok::LParen) {
                out += &s.chars(from, s.end(e));
                out += &format!("({point})");
                from = s.end(e);
            }
            k = e + 1;
        } else if let Some(j) = args.iter().position(|a| a == v) {
            out += &s.chars(from, s.start(k));
            out += &format!("({})", at[j]);
            from = s.end(k);
            k += 1;
        } else {
            k += 1;
        }
    }
    out += &s.chars(from, s.len());
    Some(out)
}

/// 行の中の短い書き方を、定義の式に
pub(super) fn read(sheet: &mut Sheet, t: &str) -> Option<String> {
    if !["K", "H", "EG", "LN"].iter().any(|w| t.contains(w)) || !t.contains('=') || ["K", "H"].iter().any(|n| sheet.page.params.contains_key(*n)) {
        return None;
    }
    // 計量の行のある一覧の K は、計量の曲率（derivatives/covariant.rs）
    if sheet.page.lines.iter().any(|l| l.starts_with("ds^") || l.starts_with("g=") || l.starts_with("g(") || l.starts_with("g_(")) {
        return None;
    }
    let (name, args, graph) = only(sheet)?;
    // K(p,q)=… は、関数を決める行（引数が曲面の文字と同じなら、曲率の主張）
    if crate::parser::definition_head(t).is_some_and(|h| quantity(&h.0).is_some() && h.1 != args) {
        return None;
    }
    let own = |sheet: &Sheet, n: &str| sheet.page.lines.iter().find_map(|l| named(l).filter(|x| x.0 == n).map(|x| x.1.to_string()));
    let moves = |r: &str| args.iter().any(|a| crate::generic::uses(r, a)) || crate::generic::uses(r, &name);
    // K=…（右辺に曲面の文字）
    if let Some((n, r)) = named(t) {
        // 右辺が定数なら、媒介変数の曲面の下で、K を使うほかの行が無いときだけ
        let asked = moves(r) || !graph && !sheet.page.lines.iter().any(|l| l.trim() != t.trim() && crate::generic::uses(l, n));
        if !asked || own(sheet, n).is_some_and(|o| o != r) || sheet.page.function(n).is_some() {
            return None;
        }
        let (by, word) = formula(sheet, quantity(n)?, &name, None)?;
        if n == "H" && !graph && r != "0" {
            sheet.by(format!("平均曲率 {n}: {word}"));
            sheet.note("平均曲率 H の符号は法線の向きで変わるので、大きさで比べました");
            return Some(format!("abs({by})=abs({r})"));
        }
        sheet.by(format!("{}曲率 {n}: {word}", if n == "K" { "ガウス" } else { "平均" }));
        return Some(format!("{by}={r}"));
    }
    let s = Scan::new(t)?;
    let (mut out, mut from, mut changed) = (String::new(), 0, false);
    let first = graph && ["E", "F", "G", "L", "M", "N"].iter().all(|n| !sheet.page.taken(n) && sheet.page.function(n).is_none());
    let f = crate::views::written(&name);
    let d = |k: &str| format!("{f}_({k})({})", args.iter().map(|a| crate::views::written(a)).collect::<Vec<_>>().join(","));
    let (u, v) = (crate::views::written(&args[0]), crate::views::written(&args[1]));
    // E だけの行は、名前 E の定義
    let both = t.contains("EG") || t.contains("LN");
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(w)) = s.tok(k) else { continue };
        if s.start(k) < from {
            continue;
        }
        let call = if s.tok(k + 1) == Some(&Tok::LParen) { s.close(k + 1) } else { None };
        let text = match (quantity(w), call) {
            (Some(q), Some(e)) => {
                let at = s.arguments(k + 1, e);
                if at.len() != 2 || sheet.page.function(w).is_some() {
                    continue;
                }
                match own(sheet, w) {
                    Some(r) if moves(&r) => {
                        sheet.note(&format!("{w} は、上の行の式です（({}) を入れた値）", at.join(", ")));
                        Some((format!("({})", placed(&r, &name, &args, &at)?), s.end(e)))
                    }
                    Some(_) => None,
                    None if graph => {
                        let (by, word) = formula(sheet, q, &name, Some(at))?;
                        sheet.by(format!("グラフの{}曲率 {w}: {word}", if w == "K" { "ガウス" } else { "平均" }));
                        Some((by, s.end(e)))
                    }
                    None => None,
                }
            }
            _ if first && both && call.is_none() => {
                let under = format!("sqrt(1+{}^(2)+{}^(2))", d(&u), d(&v));
                let by = match w.as_str() {
                    "E" => format!("(1+{}^(2))", d(&u)),
                    "F" => format!("({}*{})", d(&u), d(&v)),
                    "G" => format!("(1+{}^(2))", d(&v)),
                    "L" => format!("({}/{under})", d(&format!("{u}{u}"))),
                    "M" => format!("({}/{under})", d(&format!("{u}{v}"))),
                    "N" => format!("({}/{under})", d(&format!("{v}{v}"))),
                    _ => continue,
                };
                sheet.note(&format!("E, F, G・L, M, N は、グラフ ({u}, {v}, {}) の第一・第二基本量と読みました", if GRAPH.contains(&name) { "z".to_string() } else { format!("{}({u}, {v})", show(&name)) }));
                Some((by, s.end(k)))
            }
            _ => None,
        };
        let Some((text, end)) = text else { continue };
        out += &s.chars(from, s.start(k));
        out += &text;
        from = end;
        changed = true;
    }
    changed.then(|| out + &s.chars(from, s.len()))
}
