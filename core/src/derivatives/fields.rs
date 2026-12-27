//! 微分作用素で書いたベクトル場 $X=-y\,\partial_x+x\,\partial_y$ を、成分の行 $X(x,y)=(-y,x)$ に直す。
//!
//! - 場と読むのは、右辺の項が全部「数の式 × 座標の微分 1 つ」で、どれかの行が $\mathcal L_X$・$[X,Y]$・$Xf$・$\nabla_X$ と使う大文字 1 つの名前だけ。
//!   使っていなければ、今までの読み（作用素の名前）のまま
//! - 座標の並びは、そう書いた場の全部に出る座標から決める（$Y=x\,\partial_x$ も、$X$ に $\partial_y$ があれば 2 成分）
//! - 等式の片側の $-y\,\partial_x-x\,\partial_y$ も、もう片側に場の名前があれば、同じ並びの組に直す

use crate::generic::Scan;
use crate::parser::{Rel, Tok};
use crate::textbook::{Read, Sheet};
use crate::views::{unwritten, written};

/// 座標の仲間（この順に並べる）
const FAMILIES: &[&[&str]] = &[&["x", "y", "z", "w"], &["r", "theta", "phi", "z"], &["u", "v", "w"], &["q", "p"], &["s", "t"]];

/// `係数 @diff(x) + …` の、座標と係数の文の並び
fn parts(text: &str, sheet: &Sheet) -> Option<Vec<(String, String)>> {
    if !text.contains("@diff(") && !text.contains("@pdiff(") {
        return None;
    }
    let s = Scan::new(text)?;
    let n = s.len_tokens();
    let mut out: Vec<(String, String)> = Vec::new();
    let (mut from, mut minus, mut depth) = (0, false, 0i32);
    let mut k = 0;
    while k < n {
        match s.tok(k)? {
            Tok::LParen | Tok::LBracket | Tok::LMat => depth += 1,
            Tok::RParen | Tok::RBracket | Tok::RMat => depth -= 1,
            Tok::Rel(_) | Tok::Comma | Tok::Sym(_) => return None,
            t @ (Tok::Plus | Tok::Minus) if depth == 0 && k == from => {
                minus ^= *t == Tok::Minus;
                from = k + 1;
            }
            Tok::Op(o) if depth == 0 && matches!(o.as_str(), "diff" | "pdiff") => {
                let e = s.close(k + 1).filter(|e| *e == k + 3)?;
                let Tok::Var(v) = s.tok(k + 2)? else { return None };
                // 微分は項の終わりに 1 つ
                if !matches!(s.tok(e + 1), None | Some(Tok::Plus | Tok::Minus)) || sheet.params.contains_key(v) {
                    return None;
                }
                let c = if k > from { s.chars(s.start(from), s.end(k - 1)) } else { "1".into() };
                let c = c.trim().trim_end_matches(['*', '·']).trim().to_string();
                out.push((v.clone(), if minus { format!("-({c})") } else { c }));
                k = e + 1;
                (from, minus) = (k + 1, matches!(s.tok(k), Some(Tok::Minus)));
            }
            _ => {}
        }
        k += 1;
    }
    (depth == 0 && from > n.saturating_sub(1) && !out.is_empty()).then_some(out)
}

/// 行 `X=…` が、作用素の形のベクトル場か: 名前と、項の並び
fn written_field(line: &str, sheet: &Sheet) -> Option<(String, Vec<(String, String)>)> {
    let (head, right) = line.split_once('=')?;
    let name = unwritten(head.trim());
    let capital = name.trim_end_matches(|c: char| c.is_ascii_digit()).chars().count() == 1 && name.chars().next()?.is_uppercase();
    (capital && name != "D" && Scan::new(head)?.len_tokens() == 1 && !sheet.params.contains_key(&name)).then_some(())?;
    Some((name, parts(right.trim(), sheet)?))
}

/// 名前 `name` を、ベクトル場として使う行があるか
fn used(sheet: &Sheet, name: &str) -> bool {
    let function = |v: &str| super::function(sheet, v).is_some();
    sheet.lines.iter().any(|l| {
        let Some(s) = Scan::new(l).filter(|_| written_field(l, sheet).is_none()) else { return false };
        let uses: Vec<usize> = s.uses(name).collect();
        uses.into_iter().any(|k| {
            let before = k.checked_sub(1).and_then(|j| s.tok(j));
            let after = s.tok(k + 1);
            // [X,Y]
            let bracket = matches!(before, Some(Tok::LBracket)) && after == Some(&Tok::Comma) || matches!(before, Some(Tok::Comma)) && after == Some(&Tok::RBracket);
            // 𝓛_(X)・∇_(X)・ι_(X)
            let below = before == Some(&Tok::LParen) && after == Some(&Tok::RParen) && k >= 2 && matches!(s.tok(k - 2), Some(Tok::Sub | Tok::Op(_)));
            // Xf・X(f)
            let on = match after {
                Some(Tok::Var(f)) => function(f),
                Some(Tok::LParen) => s.close(k + 1) == Some(k + 3) && matches!(s.tok(k + 2), Some(Tok::Var(f)) if function(f)),
                _ => false,
            };
            bracket || below || on
        }) || s.names().iter().any(|v| ["L_", "D_"].iter().any(|p| v.strip_prefix(p) == Some(name)))
    })
}

/// 場の全部に出る座標の並び。1 つに決まらなければ None
fn coordinates(sheet: &Sheet, more: &[(String, String)]) -> Option<Vec<String>> {
    let fields: Vec<Vec<(String, String)>> = sheet.lines.iter().filter_map(|l| written_field(l, sheet)).map(|f| f.1).chain([more.to_vec()]).collect();
    let mut seen: Vec<String> = Vec::new();
    for (v, c) in fields.iter().flatten() {
        let names = Scan::new(c).map(|s| s.names()).unwrap_or_default();
        seen.extend(std::iter::once(v.clone()).chain(names.into_iter().filter(|n| FAMILIES.iter().any(|f| f.contains(&n.as_str())) && !sheet.params.contains_key(n) && !super::taken(sheet, n))));
    }
    // 成分の行で決めた場があれば、その引数
    let given = sheet.lines.iter().find_map(|l| {
        let (h, r) = l.split_once('=')?;
        let (_, args) = crate::parser::definition_head(&format!("{h}=0"))?;
        let s = Scan::new(r.trim())?;
        let last = s.len_tokens().checked_sub(1)?;
        (s.tok(0) == Some(&Tok::LParen) && s.close(0) == Some(last) && s.arguments(0, last).len() == args.len() && args.len() > 1).then_some(args)
    });
    if let Some(g) = given.filter(|g| seen.iter().all(|v| g.contains(v))) {
        return Some(g);
    }
    let family = FAMILIES.iter().find(|f| seen.iter().all(|v| f.contains(&v.as_str())))?;
    // 途中の座標を抜かない
    let last = family.iter().rposition(|v| seen.iter().any(|s| s == v))?;
    // 平面の関数を微分するなら、x だけの場 x∂_x も 2 成分
    let wide = sheet.lines.iter().filter_map(|l| crate::parser::definition_head(&format!("{}=0", l.split_once('=')?.0))).map(|(_, a)| a).filter(|a| a.len() > last + 1 && a.iter().zip(family.iter()).all(|(a, f)| a == f)).map(|a| a.len()).max();
    Some(family[..wide.unwrap_or(last + 1).min(family.len())].iter().map(|s| s.to_string()).collect())
}

fn tuple(parts: &[(String, String)], names: &[String]) -> Option<String> {
    let mut c: Vec<String> = vec![String::new(); names.len()];
    for (v, t) in parts {
        let k = names.iter().position(|n| n == v)?;
        c[k] = if c[k].is_empty() { t.clone() } else { format!("({})+({t})", c[k]) };
    }
    Some(format!("({})", c.into_iter().map(|t| if t.is_empty() { "0".into() } else { t }).collect::<Vec<_>>().join(",")))
}

/// 定義の行 `X=-y ∂_x+x ∂_y` と、等式の片側の `… = -y ∂_x-x ∂_y`
pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains("@diff(") && !line.contains("@pdiff(") || !line.contains('=') {
        return Ok(None);
    }
    if let Some((name, p)) = written_field(line, sheet).filter(|(n, _)| used(sheet, n)) {
        let Some(names) = coordinates(sheet, &p) else { return Ok(None) };
        let Some(t) = tuple(&p, &names) else { return Ok(None) };
        let args = names.iter().map(|n| written(n)).collect::<Vec<_>>().join(",");
        return Ok(Some(format!("{}({args})={t}", written(&name))));
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let field = |v: &str| sheet.lines.iter().any(|l| written_field(l, sheet).is_some_and(|f| f.0 == v)) || super::function(sheet, v).is_some_and(|(a, r)| a.len() > 1 && r.trim_start().starts_with('('));
    let cut: Vec<usize> = (0..s.len_tokens()).filter(|k| s.tok(*k) == Some(&Tok::Rel(Rel::Eq))).collect();
    let [cut] = cut[..] else { return Ok(None) };
    let sides = [s.until(cut), s.from(cut + 1)];
    if sides.iter().all(|t| parts(t.trim(), sheet).is_none()) || !(0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(v)) if field(v))) {
        return Ok(None);
    }
    let mut found = false;
    let mut out = Vec::new();
    for t in &sides {
        match parts(t.trim(), sheet) {
            Some(p) => {
                let Some(new) = coordinates(sheet, &p).and_then(|names| tuple(&p, &names)) else { return Ok(None) };
                notes.push("∂_x, ∂_y, … の和は、その係数を成分とするベクトル場と読みました".into());
                found = true;
                out.push(new);
            }
            None => out.push(t.trim().to_string()),
        }
    }
    notes.dedup();
    Ok(found.then(|| out.join("=")))
}
