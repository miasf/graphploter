//! 斉次座標で書いた射影空間の点 $p=[1:3i:2]$ と、その等しさ。
//!
//! $[a_0:\dots:a_n]=[b_0:\dots:b_n]$ は、0 でない数 $c$ で $a=cb$ となること。成分に 0 だけの点は無いので、2 次の小行列式
//! $a_ib_j-a_jb_i$ がすべて 0 と同じ。等式の行は、この小行列式の等式に直して、今までの判定へ渡す

use std::cell::RefCell;

use crate::eval::Params;
use crate::scene::Scene;
use crate::views::{Row, Shaped};

thread_local! {
    /// 点を決めた行の文と、種類の文・名前
    static SHOWN: RefCell<Option<(String, String, String)>> = const { RefCell::new(None) };
}

/// `[a:b:c]` の成分（括弧の外の `:` で分ける）
fn components(text: &str) -> Option<Vec<String>> {
    let inside = text.trim().strip_prefix('[')?.strip_suffix(']')?;
    let mut out = vec![String::new()];
    let mut depth = 0i32;
    for c in inside.chars() {
        match c {
            '(' | '[' | '⟦' | '⦃' | '{' => depth += 1,
            ')' | ']' | '⟧' | '⦄' | '}' => depth -= 1,
            ':' if depth == 0 => {
                out.push(String::new());
                continue;
            }
            '=' | ',' | ';' => return None,
            _ => {}
        }
        if depth < 0 {
            return None;
        }
        out.last_mut()?.push(c);
    }
    (out.len() > 1 && out.iter().all(|t| !t.trim().is_empty())).then_some(out)
}

fn name(text: &str) -> Option<&str> {
    let t = text.trim();
    let inner = t.strip_prefix('{').and_then(|t| t.strip_suffix('}')).unwrap_or(t);
    let (head, digits) = inner.split_at(inner.find(|c: char| c.is_ascii_digit() || c == '_').unwrap_or(inner.len()));
    let word = head.chars().count() == 1 && head.chars().all(char::is_alphabetic) || t.starts_with('{');
    (word && digits.chars().all(|c| c.is_ascii_digit() || c == '_')).then_some(t)
}

/// 書き直した定義の一覧（点の行を外す）と、使った名前。`rows` はその場で書き直す
pub(super) fn open(src: &str, rows: &mut [String], params: &Params) -> Result<(Option<String>, Vec<String>), String> {
    SHOWN.with(|s| s.borrow_mut().take());
    let mut used = Vec::new();
    let marked = |l: &str| l.contains('[') && l.contains(':');
    if !src.lines().chain(rows.iter().map(String::as_str)).any(marked) {
        return Ok((None, used));
    }
    let definition = |l: &str| l.split_once('=').and_then(|(n, r)| Some((name(n)?.to_string(), components(r)?)));
    let mut points: Vec<(String, Vec<String>)> = Vec::new();
    for (n, p) in src.lines().chain(rows.iter().map(String::as_str)).filter_map(definition) {
        if !points.iter().any(|x| x.0 == n) {
            points.push((n, p));
        }
    }
    let before = rows.to_vec();
    let zero = |p: &[String]| p.iter().all(|t| crate::equation::eval_constant_complex(t, params).is_ok_and(|v| v.norm() == 0.0));
    for r in rows.iter_mut() {
        let Some((left, right)) = r.split_once('=') else { continue };
        if let Some((n, p)) = definition(r).filter(|d| points.contains(d)) {
            if zero(&p) {
                return Err("斉次座標の成分は、少なくとも 1 つを 0 でない数にしてください".into());
            }
            let kind = format!("射影空間の点 [{}]", p.iter().map(|t| t.trim().to_string()).collect::<Vec<_>>().join(" : "));
            SHOWN.with(|s| *s.borrow_mut() = Some((r.trim().to_string(), kind, n)));
            continue;
        }
        let mut of = |t: &str| {
            components(t).or_else(|| {
                let p = points.iter().find(|p| p.0 == t.trim())?;
                used.push(p.0.trim_matches(['{', '}']).replace('_', ""));
                Some(p.1.clone())
            })
        };
        let (Some(a), Some(b)) = (of(left), of(right)) else { continue };
        if a.len() != b.len() {
            return Err(format!("斉次座標の成分の数が違います（左は {} 個、右は {} 個）", a.len(), b.len()));
        }
        if zero(&a) || zero(&b) {
            return Err("斉次座標の成分は、少なくとも 1 つを 0 でない数にしてください".into());
        }
        let minors: Vec<(String, String)> = (0..a.len()).flat_map(|i| (i + 1..a.len()).map(move |j| (i, j))).map(|(i, j)| (format!("({})*({})", a[i], b[j]), format!("({})*({})", a[j], b[i]))).collect();
        *r = match &minors[..] {
            [(p, q)] => format!("{p}={q}"),
            // 行列の等式として、成分ごとに比べる
            all => format!("⟦{}⟧=⟦{}⟧", all.iter().map(|m| format!("{},0", m.0)).collect::<Vec<_>>().join(";"), all.iter().map(|m| format!("{},0", m.1)).collect::<Vec<_>>().join(";")),
        };
    }
    // 点の行だけなら、この後は今までの道（もう一度ここへ来ない）
    let kept: Vec<&str> = src.lines().filter(|l| definition(l).is_none()).collect();
    let same = kept.len() == src.lines().count() && rows == before;
    Ok((if same { None } else { Some(kept.join("\n")) }, used))
}

/// 点を決めた行（`views::SHAPES`）
pub(crate) fn row(row: &Row) -> Result<Shaped, String> {
    let shown = SHOWN.with(|s| s.borrow().clone()).filter(|x| x.0 == row.source.trim());
    let Some((_, kind, name)) = shown else { return Ok(Shaped::No) };
    crate::views::note_sliders(row.source, row.params);
    crate::expand::mark_def_line(&name, Some(kind.clone()));
    Ok(Shaped::Scene(Scene::new(kind)))
}
