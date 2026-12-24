//! 層ケーキの積分 $\int_a^b\mu(\{p\in D\mid f(p)>t\})\,dt$ を、$D$ の上の 1 つの積分に直す（文書 36 の RG4）。
//!
//! 今までは、外側の積分の点 $t$ ごとに、動く領域の大きさを数値で求め直していた（領域を解くのを数百回。平面で 1.4〜7 秒、
//! 数直線の $x^2<t$ で 8 秒）。
//! 順序を入れ替えると（トネリの定理。中身は 0 以上）、点 $p$ ごとに $\{t\in(a,b)\mid t<f(p)\}$ の長さを足すだけになる:
//!
//! $$\int_a^b\mu(\{p\in D\mid f(p)>t\})\,dt=\int_{D\cap\{a<f<b\}}(f-a)\,d\mu+(b-a)\,\mu(D\cap\{f\ge b\})$$
//!
//! - $f(p)<t$ の向きは $\int_{D\cap\{a<f<b\}}(b-f)\,d\mu+(b-a)\,\mu(D\cap\{f\le a\})$（$b=\infty$ なら直さない）
//! - t の入る条件が 1 つで、t の 1 次式のときだけ。ほかの条件は、そのまま
//! - $a<b$ と分かる数の端だけ（向きが逆の積分は、符号が変わる）
//! - 等号のある・なしは、どの $p$ でも 1 つの t だけの違いなので、値は同じ

use super::{Read, Sheet};
use crate::views::set_of_sets::{bare, braced, matching, name_of, split};

const HEAD: &str = "@int(";
/// 集合を取る測度の名前（面積・体積と、決めた測度の名前は [`measured`]）
const MEASURES: [&str; 6] = ["mu", "nu", "{lambda}", "m", "{area}", "{volume}"];

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    let mut from = 0;
    while let Some(k) = line[from..].find(HEAD).map(|k| k + from) {
        let open = k + HEAD.len() - 1;
        from = open;
        let Some((new, end)) = layered(line, open, sheet) else { continue };
        return Ok(Some(format!("{}{new}{}", &line[..k], &line[end..])));
    }
    Ok(None)
}

/// 測度の名前の文なら、積分の測度の文
fn measured(name: &str, sheet: &Sheet) -> Option<String> {
    let t = name.trim();
    let own = name_of(t)?;
    if sheet.params.contains_key(&own) {
        return None;
    }
    let defined = |l: &&String| l.split_once('=').is_some_and(|(h, _)| {
        let h = h.trim();
        let h = h.strip_prefix("d ").unwrap_or(h);
        h.split('(').next().and_then(name_of).as_ref() == Some(&own)
    });
    if let Some(l) = sheet.lines.iter().find(defined) {
        // 順序の入れ替えは、足し算の成り立つ測度だけ（ν(A) = λ(A)² は、書いたとおりに積む。文書 41 の CG8）
        if crate::views::measure::set_function_line(l, &sheet.lines, sheet.params) {
            return None;
        }
        // 測度の行（関数の定義 m(x)=… は違う）
        let right = l.split_once('=').map_or("", |p| p.1);
        let density = l.trim_start().starts_with("d ");
        return (density || ["{lambda}", "{delta}", "{count}", "@restrict", "@pointmass", "@intset"].iter().any(|w| right.contains(w))).then(|| t.to_string());
    }
    MEASURES.contains(&t).then(|| if matches!(t, "{area}" | "{volume}") { "{lambda}".into() } else { t.into() })
}

/// `open` の開き括弧から始まる `(t,a,b)(μ(⦃点∣条件⦄))` を直した文と、終わりの位置
fn layered(line: &str, open: usize, sheet: &Sheet) -> Option<(String, usize)> {
    let head = matching(&line[open..])? + open;
    let args = split(&line[open + 1..head], |c| c == ',');
    let [t, a, b] = args.as_slice() else { return None };
    let t = name_of(t)?;
    let rest = &line[head + 1..];
    let skip = rest.len() - rest.trim_start().len();
    let body = head + 1 + skip;
    if !line[body..].starts_with('(') {
        return None;
    }
    let end = body + matching(&line[body..])?;
    let inner = bare(&line[body + 1..end]);
    let group = inner.find('(')?;
    if matching(&inner[group..])? + group + 1 != inner.len() {
        return None;
    }
    let mu = measured(&inner[..group], sheet)?;
    let sides = split(braced(bare(&inner[group + 1..inner.len() - 1]))?, |c| c == '∣');
    let [point, cond] = sides.as_slice() else { return None };
    // 点は、座標の名前 1 つか、座標の名前をそのまま並べた組
    let names = split(if *point == "x" { "x" } else { bare(point).strip_prefix('(')?.strip_suffix(')')? }, |c| c == ',');
    if !["x", "x,y", "x,y,z"].contains(&names.iter().map(|n| n.trim()).collect::<Vec<_>>().join(",").as_str()) || names.iter().any(|n| sheet.params.contains_key(n.trim())) {
        return None;
    }
    let number = |s: &str| {
        let e = crate::parser::parse_with(s, &[]).ok()?;
        e.infinity_sign().map(|s| f64::from(s) * f64::INFINITY).or_else(|| crate::views::measure::number(&e, sheet.params))
    };
    if number(a)?.is_infinite() || number(a)? >= number(b)? {
        return None;
    }
    let endless = number(b)?.is_infinite();
    let uses = |s: &str| crate::generic::uses(s, &t);
    let (moving, fixed): (Vec<&str>, Vec<&str>) = split(cond, |c| c == ',' || c == '∧').into_iter().map(bare).partition(|c| uses(c));
    let [one] = moving.as_slice() else { return None };
    if fixed.iter().any(|c| c.is_empty()) {
        return None;
    }
    // 片方の辺だけに t がある条件を、t について解く
    let (l, rel, r) = relation(one)?;
    let (f, below) = match (uses(l), uses(r)) {
        (true, false) => solved(l, r, rel, &t)?,
        (false, true) => solved(r, l, !rel, &t)?,
        _ => return None,
    };
    let place = |last: String| {
        let mut all: Vec<String> = fixed.iter().map(|c| c.to_string()).collect();
        all.push(last);
        format!("⦃{point}∣{}⦄", all.join(","))
    };
    let (a, b) = (a.trim(), b.trim());
    let out = match (below, endless) {
        // t < f
        (true, true) => format!("(@lebint({}; {mu}; x)(({f})-({a})))", place(format!("({f})>({a})"))),
        (true, false) => format!(
            "(@lebint({}; {mu}; x)(({f})-({a}))+(({b})-({a})){mu}({}))",
            place(format!("({a})<({f})<({b})")),
            place(format!("({f})>=({b})"))
        ),
        // t > f
        (false, false) => format!(
            "(@lebint({}; {mu}; x)(({b})-({f}))+(({b})-({a})){mu}({}))",
            place(format!("({a})<({f})<({b})")),
            place(format!("({f})<=({a})"))
        ),
        (false, true) => return None,
    };
    Some((out, end + 1))
}

/// 不等式 1 つの、左辺・左が小さいか・右辺
fn relation(c: &str) -> Option<(&str, bool, &str)> {
    let at = crate::views::set_of_sets::outside(c, |c| "<>≤≥=≠∈".contains(c));
    let (k, sign) = *at.first()?;
    // `<=` は 2 字
    let two = at.len() == 2 && at[1].1 == '=' && at[1].0 == k + 1;
    if at.len() > 1 && !two || !"<>≤≥".contains(sign) {
        return None;
    }
    let right = if two { at[1].0 + 1 } else { k + sign.len_utf8() };
    Some((c[..k].trim(), matches!(sign, '<' | '≤'), c[right..].trim()))
}

/// t の 1 次式 `e`（`t`・`1-t`・`2t+x` の形）と、t の無い `other` の大小（`less` なら e < other）を、t について解く: (相手の式の文, t が小さいか)
fn solved(e: &str, other: &str, less: bool, t: &str) -> Option<(String, bool)> {
    let e = bare(e);
    if name_of(e).as_deref() == Some(t) {
        return Some((other.to_string(), less));
    }
    // 項に分ける。頭の符号も
    let mut cuts = crate::views::set_of_sets::outside(e, |c| matches!(c, '+' | '-' | '−'));
    cuts.retain(|(k, _)| *k == 0 || !e[..*k].trim_end().ends_with(['*', '/', '^', '+', '-', '−', '(']));
    let mut terms: Vec<(bool, &str)> = Vec::new();
    let mut from = 0;
    let mut minus = false;
    for (k, c) in cuts.iter().copied().chain([(e.len(), ' ')]) {
        let part = e[from..k].trim();
        if !part.is_empty() {
            terms.push((minus, part));
        } else if k > 0 && from > 0 {
            return None;
        }
        (from, minus) = (k + if c == ' ' { 0 } else { c.len_utf8() }, c != '+');
    }
    let at = terms.iter().position(|(_, p)| crate::generic::uses(p, t))?;
    if terms.iter().filter(|(_, p)| crate::generic::uses(p, t)).count() > 1 {
        return None;
    }
    let (minus, own) = terms.remove(at);
    let rest: String = terms.iter().map(|(m, p)| format!("{}({p})", if *m { "+" } else { "-" })).collect();
    let moved = if minus { format!("-(({other}){rest})") } else { format!("({other}){rest}") };
    let own = bare(own);
    if name_of(own).as_deref() == Some(t) {
        return Some((moved, less != minus));
    }
    // 数の倍 2t・2*t
    let digits = own.find(|c: char| !(c.is_ascii_digit() || c == '.'))?;
    let k: f64 = own[..digits].parse().ok()?;
    let rest = own[digits..].trim_start().trim_start_matches('*');
    (k > 0.0 && name_of(bare(rest)).as_deref() == Some(t)).then(|| (format!("({moved})/{}", &own[..digits]), less != minus))
}
