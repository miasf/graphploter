//! 次元・種数を文字にした図形と、形を決めていない図形の公式:
//! $\chi(S^n)=1+(-1)^n$・$b_k(T^n)=\binom nk$・$H_1(\Sigma_g)\cong\mathbb Z^{2g}$・$\pi_k(S^n)=0\ (k<n)$・$\mathbb R^n\setminus\{0\}\simeq S^{n-1}$、
//! $\pi_1(X\times Y)\cong\pi_1(X)\times\pi_1(Y)$・$\tilde H_k(\Sigma X)\cong\tilde H_{k-1}(X)$。
//!
//! - 文字の番号: 球面・トーラス・射影空間・閉曲面の不変量は、どの次元でも同じ公式（$k=0$・$k=n$・そのほかの場合分けと、番号の多項式・二項係数）なので、
//!   書き添えた条件に合う番号を小さい方から全部の組で入れ、数を決めた行と同じ道（[`super::claims`]・[`super::numbers`]）で比べる。1 つでも違えば、その番号が反例。
//!   決められない組が残れば、真と言わない
//! - 形が文字: $\pi_1$ の積とファン・カンペン・懸垂・直和の公式で両辺を開き、同じ形なら真。違えば、決まった図形を入れて反例を探す

use super::page::Page;
use super::space::{bare, split, tight};
use super::{claims, numbers};
use crate::derivatives::{answer, Answer};
use crate::eval::Params;
use crate::textbook::{Read, Sheet};
use num_complex::Complex64 as C;

/// 範囲を書かない Σ の上の端（番号を入れて調べる図形の次元より大きい）
const EVERY: usize = 24;

fn truth(v: bool, why: &str) -> Option<String> {
    Some(answer(Answer { kind: format!("{}。{why}", if v { "成り立つ（真）" } else { "成り立たない（偽）" }), latex: String::new() }))
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    // \{0\} は 1 点の集合
    let mut t = tight(line).replace("@fracpart(0)", "⦃0⦄").replace("ℂ^(∗)", "(ℂ∖⦃0⦄)").replace("@rankH", "@rank H").replace("@dimH", "@dim H");
    // 範囲を書かない Σ_k は、すべての次数
    for k in ["k", "i", "j", "q", "n", "p"] {
        t = t.replace(&format!("@sumset({k};⊤)"), &format!("@sum({k},0,{EVERY}) "));
    }
    // 球体の縁は球面
    while let Some(k) = t.find("∂D^(") {
        let open = k + "∂D^".len();
        let Some(end) = crate::views::set_of_sets::matching(&t[open..]) else { return Ok(None) };
        t = format!("{}S^(({})-1){}", &t[..k], &t[open + 1..open + end], &t[open + end + 1..]);
    }
    // 書き添えた条件 ℤ/2ℤ(n>=2)
    if let Some(k) = t.rfind('(').filter(|k| t.ends_with(')') && t[*k..].contains(['<', '>', '≠']) && !t[..*k].ends_with(',')) {
        t = format!("{},{}", &t[..k], &t[k + 1..t.len() - 1]);
    }
    // ℂⁿ から 0 を除いたものは、ℝ²ⁿ から
    if let Some(r) = t.strip_prefix("ℂ^(").filter(|r| r.contains(")∖⦃0⦄")) {
        let (n, rest) = r.split_once(')').unwrap_or((r, ""));
        t = format!("ℝ^(2({n})){rest}");
    }
    let betti = of_one_shape(&t, line.trim(), sheet);
    let shaped = betti != t;
    t = betti;
    let ours = ["{pi}_", "H_", "H}_", "{chi}", "b_", "{beta}_", "は単連結", "は可縮", "はコンパクト", "は向き付け可能", "は連結"].iter().any(|w| t.contains(w)) || t.contains(['≃', '≄', '≅', '≇']) || line.contains('∂') && t.contains("S^(");
    if !ours || t.contains(['⇒', '⇔', '∧', '∀', '∃', '→']) || t.contains("{partial}") {
        return Ok(None);
    }
    // π₁(ℂ^*) は ℂ∖{0} に直した行
    if line.contains("ℂ^(∗)") {
        if let Some(v) = at(&t, sheet, sheet.params) {
            notes.push("ℂ* は、0 を除いた複素平面と読みました".into());
            return Ok(truth(v, "ℂ∖{0} は円周 S¹ とホモトピー同値です"));
        }
    }
    Ok(numbered(&t, sheet, notes).or_else(|| lettered(&t, sheet, notes)).or_else(|| {
        // 図形を補った行は、ホモロジーの今までの道で
        shaped.then(|| {
            notes.push("bₖ は、同じ行の図形のベッチ数と読みました".into());
            t.clone()
        })
    }))
}

/// $b_0-b_1+b_2=\chi(T^2)$ の $b_k$ は、同じ行の図形のベッチ数 $b_k(T^2)$（$b_k$ を決めた行・スライダーが無いとき）
fn of_one_shape(t: &str, row: &str, sheet: &Sheet) -> String {
    let shapes: Vec<&str> = t.match_indices("{chi}(").filter_map(|(k, h)| {
        let open = k + h.len() - 1;
        Some(&t[open..=open + crate::views::set_of_sets::matching(&t[open..])?])
    }).collect();
    let [shape] = shapes[..] else { return t.into() };
    let own = |n: &str| sheet.params.contains_key(n) || sheet.lines.iter().filter(|l| l.trim() != row).any(|l| l.split('=').next().is_some_and(|h| h.trim().trim_matches(['{', '}']).starts_with(n)));
    if own("b") || (0..=9).any(|k| own(&format!("b{k}")) || own(&format!("b_{k}"))) {
        return t.into();
    }
    let mut out = String::new();
    let mut from = 0;
    for (k, _) in t.match_indices("b_") {
        let digits = t[k + 2..].bytes().take_while(u8::is_ascii_digit).count();
        let end = k + 2 + digits;
        if digits == 0 || t[end..].starts_with(['(', '_', '^']) || t[..k].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_') {
            continue;
        }
        out += &t[from..end];
        out += shape;
        from = end;
    }
    out + &t[from..]
}

/// 番号の文字か
fn index(n: &str) -> bool {
    matches!(n, "n" | "m" | "k" | "g" | "p" | "q" | "r" | "j" | "l")
}

/// 次元に番号の文字のある図形
fn family(t: &str, sheet: &Sheet) -> bool {
    ["S^(", "T^(", "P^(", "D^(", "ℝ^(", "ℂ^(", "{Sigma}_("].iter().flat_map(|h| t.match_indices(h)).any(|(k, h)| {
        let inner = t[k + h.len()..].split(')').next().unwrap_or_default();
        // Sⁿ の S が、ほかの名前の終わりでない
        let free = h.starts_with(['ℝ', 'ℂ', '{', 'P']) || !t[..k].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_');
        let inner = inner.strip_prefix("2(").unwrap_or(inner);
        free && inner.chars().any(|c| index(&c.to_string()) && !sheet.params.contains_key(&c.to_string())) && inner.chars().all(|c| c.is_ascii_alphanumeric() || "+-".contains(c))
    })
}

/// 式の文字のうち、番号の文字（Σ の番号は除く）
fn letters(t: &str, sheet: &Sheet) -> Option<Vec<String>> {
    let plain = t.replace(['≅', '≇', '≃', '≄'], "=").replace(['⋕', '∨', '⊔'], "×");
    let s = crate::generic::Scan::new(plain.split('は').next()?)?;
    let bound: Vec<String> = t.match_indices("@sum(").filter_map(|(k, h)| t[k + h.len()..].split(',').next().map(String::from)).collect();
    Some(s.names().into_iter().filter(|n| index(n) && !bound.contains(n) && !sheet.params.contains_key(n)).collect())
}

/// 条件 `0<k<n`・`n>=2`・`m≠n` が、番号の値で成り立つか
fn fits(c: &str, params: &Params) -> Option<bool> {
    let c = c.replace("<=", "≤").replace(">=", "≥");
    let signs: Vec<char> = c.chars().filter(|c| "<>≤≥≠=".contains(*c)).collect();
    let v = c.split(['<', '>', '≤', '≥', '≠', '=']).map(|t| crate::equation::eval_constant_with(t, params).ok().map(|v| v.0)).collect::<Option<Vec<f64>>>()?;
    (!signs.is_empty() && v.len() == signs.len() + 1).then(|| {
        signs.iter().enumerate().all(|(k, s)| match s {
            '<' => v[k] < v[k + 1],
            '>' => v[k] > v[k + 1],
            '≤' => v[k] <= v[k + 1],
            '≥' => v[k] >= v[k + 1],
            '≠' => v[k] != v[k + 1],
            _ => v[k] == v[k + 1],
        })
    })
}

/// 次元が 0 のトーラス・射影空間、負の次元の図形・負の番号のベッチ数が出るか
fn missing(t: &str, params: &Params) -> bool {
    [("S^(", 0.0), ("T^(", 1.0), ("P^(", 1.0), ("D^(", 0.0), ("ℝ^(", 0.0), ("{Sigma}_(", 0.0), ("b_(", 0.0), ("H_(", 0.0)].iter().any(|(h, least)| {
        t.match_indices(h).any(|(k, _)| {
            let r = &t[k + h.len() - 1..];
            crate::views::set_of_sets::matching(r).and_then(|e| crate::equation::eval_constant_with(&r[1..e], params).ok()).is_some_and(|v| v.0 < *least)
        })
    })
}

/// 次元・番号の式を、数に
fn numeral(t: &str, params: &Params) -> String {
    let mut out = t.to_string();
    for h in ["S^(", "T^(", "P^(", "D^(", "ℝ^(", "ℤ^(", "{Sigma}_(", "H_(", "H}_(", "{pi}_(", "b_("] {
        let mut from = 0;
        while let Some(k) = out[from..].find(h).map(|k| k + from) {
            let open = k + h.len() - 1;
            from = open;
            let Some(end) = crate::views::set_of_sets::matching(&out[open..]).map(|e| e + open) else { break };
            let Ok((v, _)) = crate::equation::eval_constant_with(&out[open + 1..end], params) else { continue };
            if v.fract() == 0.0 && v >= 0.0 && !out[open + 1..end].trim().bytes().all(|b| b.is_ascii_digit()) {
                out.replace_range(open + 1..end, &format!("{v}"));
            }
        }
    }
    out
}

/// 番号を決めた行の真偽
fn at(t: &str, sheet: &Sheet, params: &Params) -> Option<bool> {
    let text = numeral(t, params).replace('は', " は ");
    let t = text.as_str();
    let page = Page::new("", &[], params);
    let kind = |s: &str| if s.starts_with("成り立つ（真）") { Some(true) } else if s.starts_with("成り立たない（偽）") { Some(false) } else { None };
    if let Ok(Some(s)) = claims::read(t, &page) {
        return kind(&s.kind);
    }
    let _ = sheet;
    // 空間どうし（ℝ^m と ℝ^n は、次元で）
    if let Some((l, sign, r)) = super::page::sides(t).filter(|s| "≅≇≃≄".contains(s.1) || s.1 == '=' && s.0.starts_with("S^(") && s.2.starts_with("S^(")) {
        let (a, b) = (super::space::read(l, &page)?, super::space::read(r, &page)?);
        let v = if matches!(sign, '≅' | '≇' | '=') { super::invariants::homeomorphic(&a, &b).0 } else { super::invariants::equivalent(&a, &b).0 };
        return v.map(|v| v != matches!(sign, '≇' | '≄'));
    }
    let (text, _) = numbers::read(t, &page).ok()??;
    let sides = split(&text, |c| c == '=');
    let v = sides.iter().map(|s| crate::equation::eval_constant_with(s, params).ok().map(|v| v.0)).collect::<Option<Vec<f64>>>()?;
    (v.len() > 1).then(|| v.windows(2).all(|w| (w[0] - w[1]).abs() < 1e-9))
}

fn numbered(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let parts = split(t, |c| c == ',');
    let (claim, conditions) = (parts[0], &parts[1..]);
    if !family(claim, sheet) || !claim.contains(['=', '≅', '≇', '≃', '≄', '≠', 'は']) {
        return None;
    }
    let names = letters(t, sheet)?;
    if names.is_empty() || names.len() > 3 || names.iter().any(|n| sheet.lines.iter().any(|l| l.trim_start().starts_with(&format!("{n}=")))) {
        return None;
    }
    let low = |n: &str| if matches!(n, "k" | "j") && !claim.contains("{pi}_") || n == "g" { 0i64 } else { 1 };
    let top = if names.len() > 2 { 4 } else { 6 };
    let (mut count, mut open) = (0, None);
    let mut pick: Vec<i64> = names.iter().map(|n| low(n)).collect();
    loop {
        let mut params = Params::new();
        names.iter().zip(&pick).for_each(|(n, v)| {
            params.insert(n.clone(), C::new(*v as f64, 0.0));
        });
        let here = || names.iter().zip(&pick).map(|(n, v)| format!("{n} = {v}")).collect::<Vec<_>>().join(", ");
        // T⁰・S⁻¹ のような、無い図形の出る番号は除く
        if !missing(claim, &params) && conditions.iter().map(|c| fits(c, &params)).collect::<Option<Vec<bool>>>()?.iter().all(|c| *c) {
            match at(claim, sheet, &params) {
                Some(true) => count += 1,
                Some(false) => return truth(false, &format!("反例: {} のとき", here())),
                None => open = Some(here()),
            }
        }
        // 次の組
        let Some(k) = (0..pick.len()).find(|k| pick[*k] < top) else { break };
        pick[k] += 1;
        (0..k).for_each(|j| pick[j] = low(&names[j]));
    }
    if open.is_some() || count == 0 {
        return None;
    }
    let shown: Vec<String> = names.iter().map(|n| if low(n) == 0 { format!("{n} ≥ 0") } else { format!("{n} ≥ 1") }).collect();
    notes.push(format!("{} は整数（{}）としました。図形の不変量は、次元・種数のどの値でも同じ形の公式で決まります", names.join("・"), shown.join(", ")));
    truth(true, "次元・種数の公式で、両辺は同じです")
}

/// 図形の名前（決めていない大文字）か
fn unknown(n: &str, sheet: &Sheet) -> bool {
    matches!(n, "X" | "Y" | "Z" | "A" | "B" | "M" | "N" | "U" | "V") && !sheet.params.contains_key(n) && !sheet.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, _)| h.trim() == n))
}

/// 頭 `{pi}_1`・`H_(k)`・`{tilde_H}_(k)` と、番号・引数の文
fn called(t: &str) -> Option<(&str, String, &str)> {
    for head in ["{pi}", "{tilde_H}", "H"] {
        let Some(r) = t.strip_prefix(head).and_then(|r| r.strip_prefix('_')) else { continue };
        let (k, r) = if r.starts_with('(') {
            let e = crate::views::set_of_sets::matching(r)?;
            (r[1..e].to_string(), &r[e + 1..])
        } else {
            let e = r.find('(')?;
            (r[..e].to_string(), &r[e..])
        };
        let e = crate::views::set_of_sets::matching(r).filter(|e| *e + 1 == r.len() && r.starts_with('('))?;
        return Some((head, k, &r[1..e]));
    }
    None
}

/// 公式で開いた形（積・自由積の並びは、そろえる）
fn opened(t: &str) -> String {
    let t = bare(t);
    let sorted = |v: Vec<String>, by: &str| {
        let mut v: Vec<String> = v.into_iter().flat_map(|p| p.split(by).map(String::from).collect::<Vec<_>>()).collect();
        v.sort();
        v.join(by)
    };
    for (signs, by) in [("×⊕", " × "), ("*", " * ")] {
        let parts = split(t, |c| signs.contains(c));
        if parts.len() > 1 {
            return sorted(parts.iter().map(|p| opened(p)).filter(|p| p != "1").collect(), by);
        }
    }
    // アーベル化 π₁/[π₁,π₁]
    if let Some((l, r)) = t.split_once("/[") {
        if let (Some(("{pi}", k, x)), true) = (called(l), r == format!("{l},{l}]")) {
            if k == "1" {
                return opened(&format!("H_1({x})"));
            }
        }
    }
    let Some((head, k, x)) = called(t) else { return if matches!(t, "0" | "1" | "{e}" | "⦃e⦄") { "1".into() } else { t.to_string() } };
    let x = bare(x);
    // 1 点に縮む図形
    if head == "{pi}" && (x.starts_with("ℝ^(") || x.starts_with("D^(") || x == "ℝ") && !x.contains(['∖', '/', '×']) {
        return "1".into();
    }
    // 決まった図形の、自明な群
    if !x.contains(|c: char| matches!(c, 'X' | 'Y' | 'Z' | 'A' | 'B' | 'M' | 'N' | 'U' | 'V')) && !k.contains(char::is_alphabetic) {
        let none = Params::new();
        if let Ok(Some(s)) = claims::read(&format!("{t}=0"), &Page::new("", &[], &none)) {
            if s.kind.starts_with("成り立つ（真）") {
                return "1".into();
            }
        }
    }
    let each = |signs: &str| -> Option<Vec<String>> {
        let parts = split(x, |c| signs.contains(c));
        (parts.len() > 1).then(|| parts.iter().map(|p| opened(&format!("{head}_({k})({p})"))).collect())
    };
    let parts = match head {
        "{pi}" => each("×").map(|v| (v, " × ")).or_else(|| (k == "1").then(|| each("∨")).flatten().map(|v| (v, " * "))),
        "{tilde_H}" => {
            if let Some(y) = x.strip_prefix("{Sigma}") {
                let low = k.parse::<i64>().map_or_else(|_| k.strip_suffix("+1").map_or_else(|| format!("{k}-1"), String::from), |k| (k - 1).to_string());
                return opened(&format!("{head}_({low})({y})"));
            }
            each("∨").map(|v| (v, " × "))
        }
        _ => each("⊔⨿").map(|v| (v, " × ")),
    };
    match parts {
        Some((v, by)) => sorted(v.into_iter().filter(|p| p != "1").collect(), by),
        None => format!("{head}_({k})({x})"),
    }
}

fn lettered(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let t = split(t, |c| c == ',').first().filter(|f| f.contains(['≅', '≇', '='])).map_or(t, |f| *f);
    // χ(X)=Σ(−1)^k b_k(X) は、胞体の数の交代和と同じ値
    if t.contains("{chi}") && t.contains("@sum(") {
        let (l, r) = t.split_once('=')?;
        let (chi, sum) = if l.starts_with("{chi}") { (l, r) } else { (r, l) };
        let x = chi.strip_prefix("{chi}(")?.strip_suffix(')')?;
        let (k, rest) = sum.strip_prefix("@sum(")?.split_once(',')?;
        let (ends, body) = rest.split_once(')')?;
        let own = [format!("(-1)^({k})b_({k})({x})"), format!("(-1)^({k})@rankH_({k})({x})"), format!("(-1)^({k}){{rank}}H_({k})({x})"), format!("(-1)^({k})@dimH_({k})({x};ℚ)"), format!("(-1)^({k})@dimH_({k})({x};ℝ)")];
        let free = unknown(x, sheet) && matches!(ends, "0,n" | "0,∞" | "0,d" | "0,N" | "0,@dimX");
        if free && own.contains(&body.to_string()) {
            notes.push(format!("{x} は、次元が和の上の端までの、有限個の胞体に分かれる図形としました"));
            return truth(true, "オイラー標数は、ベッチ数の交代和です（オイラー–ポアンカレの公式）");
        }
        return None;
    }
    let (l, r, not) = match split(t, |c| "≅≇".contains(c))[..] {
        [l, r] => (l, r, t.contains('≇')),
        _ => return None,
    };
    let plain = called(bare(l)).is_none() && called(bare(r)).is_none() && !t.contains("/[");
    // X×Y≅Y×X（同相・群の同型のどちらでも）
    if plain && !(t.contains('×') && !t.contains(['(', '/', 'ℤ', 'ℝ', 'ℚ', '^', '_'])) {
        return None;
    }
    let s = crate::generic::Scan::new(&t.replace(['≅', '≇'], "=").replace(['⊔', '⨿', '∨', '⊕'], "×"))?;
    let names: Vec<String> = s.names().into_iter().filter(|n| unknown(n, sheet)).collect();
    // 片側にしか無い図形の行 π₁(X)≅ℤ は、X の条件
    let on = |t: &str, n: &str| replaced(t, n, "") != t;
    if names.is_empty() || names.len() > 3 || names.iter().any(|n| !on(l, n) || !on(r, n)) {
        return None;
    }
    if opened(l) == opened(r) {
        notes.push("弧状連結な図形（1 点の和は、つなぐ点の近くが 1 点に縮むもの）としました".into());
        return truth(!not, if plain { "成分の順を入れ替える写像が、同型（同相）です" } else { "積・1 点の和・懸垂・直和の公式で、両辺は同じ群です" });
    }
    // H₁(X)≅H₂(X) のような、X の性質の行は、どの X でもの主張と読まない
    if plain || !t.contains(['×', '∨', '⊔', '⨿', '⊕', '*']) && !t.contains("{Sigma}") && !t.contains("/[") {
        return None;
    }
    // 決まった図形での反例
    const SHAPES: [&str; 4] = ["S^(1)", "S^(2)", "T^(2)", "ℝP^(2)"];
    for turn in 0..SHAPES.len().pow(names.len() as u32) {
        let mut text = t.to_string();
        let mut put = Vec::new();
        for (k, n) in names.iter().enumerate() {
            let shape = SHAPES[turn / SHAPES.len().pow(k as u32) % SHAPES.len()];
            text = replaced(&text, n, &format!("({shape})"));
            put.push(format!("{n} = {}", super::page::shown(shape)));
        }
        for k in 1..4 {
            let params = Params::from([("k".to_string(), C::new(f64::from(k), 0.0)), ("n".to_string(), C::new(f64::from(k), 0.0))]);
            if at(&text, sheet, &params) == Some(false) {
                let letter = if text.contains("(k") { format!(", k = {k}") } else if text.contains("(n") { format!(", n = {k}") } else { String::new() };
                return truth(false, &format!("反例: {}{letter}", put.join(", ")));
            }
        }
    }
    None
}

/// 1 文字の名前を、文に
fn replaced(t: &str, n: &str, by: &str) -> String {
    let (mut out, mut last) = (String::new(), ' ');
    let mut rest = t;
    while let Some(c) = rest.chars().next() {
        let next = rest[c.len_utf8()..].chars().next().unwrap_or(' ');
        if n.starts_with(c) && !last.is_ascii_alphanumeric() && last != '_' && !next.is_ascii_alphanumeric() && next != '_' {
            out += by;
        } else {
            out.push(c);
        }
        last = c;
        rest = &rest[c.len_utf8()..];
    }
    out
}
