//! 次数の条件で書いた多項式の族 $\{p\in\mathbb R[x]\mid\deg p\le2,\ p(1)=0\}$ を、次数を添えた空間 $\{p\in\mathbb R[x]_{\le2}\mid p(1)=0\}$ に
//! （次元・基底・属するか・商は [`crate::space`] が分数で計算する）。零多項式の次数は $-\infty$ なので、$\deg p\le n$ の族に入る。
//!
//! - $\deg p<n$ は $n-1$ 次以下。$\{p\in P_n\mid\dots\}$・$\mathcal P_n$ は、その名前を決めていなければ $n$ 次以下の多項式
//! - 次数の条件が無い $\{p\in\mathbb R[x]\mid p(1)=0\}$ は、有限次元でない。属するかは、その多項式の次数までの族で決まる
//! - 係数を動かして書いた族 $\{ax^2+bx+c\mid a,b,c\in\mathbb R,\ a+b+c=0\}$ は、係数の 1 次の等式を解いて、張る空間 $\operatorname{span}\{\dots\}$ に（[`swept`]）
//! - $\deg p=n$ の族は、足し算で閉じないので部分空間ではない。属するかだけを答え、次元は断る

use super::{builder, conditions, placed, sets_in, Page, Told};
use crate::exact::num::Rat;
use crate::exact::poly::{to_poly, Poly};
use crate::textbook::index_sets::put;
use crate::views::set_of_sets::name_of;

/// 次数の条件
#[derive(Clone, PartialEq)]
enum Degree {
    /// 以下（番号の文）
    Most(String),
    Is(String),
}

/// `@deg p<=2`・`2>=@deg(p)` の、次数の条件
fn degree(text: &str, p: &str, page: &Page) -> Option<Degree> {
    let of = |t: &str| t.trim().strip_prefix("@deg").is_some_and(|r| super::bare(r) == p);
    let (mark, k) = ["<=", ">=", "≤", "≥", "<", ">", "="].iter().find_map(|m| text.find(m).map(|k| (*m, k)))?;
    let (a, b) = (&text[..k], &text[k + mark.len()..]);
    let (bound, flipped) = if of(a) { (b.trim(), false) } else if of(b) { (a.trim(), true) } else { return None };
    let whole = |t: &str| t.parse::<u32>().is_ok() || page.params.contains_key(t) || name_of(t).is_some_and(|n| page.right(&n).is_some());
    if !whole(bound) {
        return None;
    }
    let below = || bound.parse::<u32>().ok().and_then(|n| n.checked_sub(1)).map(|n| Degree::Most(n.to_string()));
    match (mark, flipped) {
        ("=", _) => Some(Degree::Is(bound.into())),
        ("<=" | "≤", false) | (">=" | "≥", true) => Some(Degree::Most(bound.into())),
        ("<", false) | (">", true) => below(),
        _ => None,
    }
}

/// 多項式の族 1 つ
struct Family<'a> {
    letter: &'a str,
    field: &'a str,
    variable: String,
    degree: Option<Degree>,
    rest: Vec<&'a str>,
}

fn family<'a>(text: &'a str, page: &Page) -> Option<Family<'a>> {
    let (head, cond) = builder(text)?;
    let mut parts = conditions(cond);
    // {p∈ℝ[x] ∣ …} の範囲は、縦棒の前にも後ろにも届く
    let (letter, set) = match head.split_once('∈') {
        Some((p, s)) => (p.trim(), s.trim()),
        None => {
            let at = parts.iter().position(|c| c.strip_prefix(head).is_some_and(|r| r.trim_start().starts_with('∈')))?;
            (head, parts.remove(at).strip_prefix(head)?.trim_start().strip_prefix('∈')?.trim())
        }
    };
    if name_of(letter).as_deref() != Some(letter) {
        return None;
    }
    let mut degree_of = None;
    let (field, variable) = if let Some((field, v)) = set.split_once("@gauss") {
        (field.trim(), super::bare(v).to_string())
    } else {
        // P_2・{cal_P}_2
        let index = ["{cal_P}_", "P_"].iter().find_map(|h| set.strip_prefix(h))?;
        let n = super::bare(index);
        let taken = |n: &str| page.params.contains_key(n) || page.right(n).is_some();
        if n.parse::<u32>().is_err() || taken("P") || taken(&format!("P{n}")) || taken(&format!("P_{n}")) {
            return None;
        }
        degree_of = Some(Degree::Most(n.into()));
        ("ℝ", "x".to_string())
    };
    if !matches!(field, "ℝ" | "ℚ" | "ℂ") && !field.starts_with("ℤ") && !field.starts_with("{bb_F}") && !field.starts_with("{F}") || variable.chars().count() != 1 {
        return None;
    }
    let mut rest = Vec::new();
    for c in parts {
        match degree(c, letter, page) {
            Some(d) if degree_of.is_none() => degree_of = Some(d),
            Some(_) => return None,
            None => rest.push(c),
        }
    }
    Some(Family { letter, field, variable, degree: degree_of, rest })
}

impl Family<'_> {
    /// n 次以下の族の文
    fn text(&self, n: &str) -> String {
        let space = format!("{{polys}} ({},{},{n})", self.field, self.variable);
        if self.rest.is_empty() { space } else { format!("⦃{}∣({}∈{space})∧({})⦄", self.letter, self.letter, self.rest.join(", ")) }
    }
}

/// 係数を動かして書いた、文字 1 つの式の集合 `⦃ax^2+a^2∣a∈ℝ⦄` か（部分空間とは限らない）
fn coefficients(text: &str, page: &Page) -> bool {
    let read = || {
        let (head, cond) = builder(text)?;
        if head.contains(['(', '⟦', '⦃', ',']) && super::tuple(head).is_some() || head.contains(['⟦', '⦃', '∈']) {
            return None;
        }
        let names = crate::generic::Scan::new(head)?.names();
        let moving = crate::generic::Scan::new(cond)?.names();
        let free = names.iter().filter(|n| !moving.contains(n) && !page.params.contains_key(*n) && page.right(n).is_none()).count();
        (free == 1 && names.len() > 1).then_some(())
    };
    read().is_some()
}

/// 係数を動かして書いた多項式の族 `⦃ax^2+bx+c∣a,b,c∈ℝ, a+b+c=0⦄` の、張る空間の文。
/// 式が係数の 1 次同次式で、条件が係数の 1 次同次の等式だけのとき（ほかは部分空間でないか、多項式の族でない）
fn swept(text: &str, page: &Page) -> Option<String> {
    let (head, cond) = builder(text)?;
    let mut moving: Vec<String> = Vec::new();
    let mut waiting: Vec<String> = Vec::new();
    let mut equations = Vec::new();
    for c in conditions(cond) {
        match c.split_once('∈') {
            Some((l, set)) if set.trim() == "ℝ" => {
                moving.append(&mut waiting);
                moving.push(name_of(l.trim())?);
            }
            Some(_) => return None,
            // a,b,c∈ℝ の a と b
            None if name_of(c).is_some() => waiting.push(name_of(c)?),
            None => equations.push(c.split_once('=').filter(|(l, r)| !l.ends_with(['<', '>', '≠']) && !r.contains('='))?),
        }
    }
    let names = crate::generic::Scan::new(head)?.names();
    let free: Vec<&String> = names.iter().filter(|n| !moving.contains(n) && !page.params.contains_key(*n)).collect();
    let [variable] = free[..] else { return None };
    if !waiting.is_empty() || moving.is_empty() || variable.chars().count() != 1 || page.right(variable).is_some() {
        return None;
    }
    let mut params = page.params.clone();
    params.retain(|n, _| !moving.contains(n) && n != "x");
    // 係数に数を入れた、x の多項式
    let at = |t: &str, values: &[i64]| -> Option<Poly> {
        let mut t = t.to_string();
        for (m, v) in moving.iter().zip(values) {
            t = put(&t, m, &format!("({v})"))?;
        }
        let t = if variable == "x" { t } else { put(&t, variable, "x")? };
        to_poly(&crate::exact::convert_source_with(&t, &params, 100_000).0.ok()?.term, "x")
    };
    let n = moving.len();
    // 係数の 1 次同次式の、係数ごとの式。ほかの次数の項があれば、大きい素数を入れた値と、その 2 倍・3 倍・−1 倍で合わなくなる
    let linear = |t: &str| -> Option<Vec<Poly>> {
        let parts: Vec<Poly> = (0..n).map(|k| at(t, &(0..n).map(|j| i64::from(j == k)).collect::<Vec<_>>())).collect::<Option<_>>()?;
        for shift in [0, 3] {
            let far: Vec<i64> = (0..n).map(|k| [10_007, -20_011, 30_011, 40_009, -50_021, 60_013, 70_001][(k + shift) % 7] + 7 * (k / 7) as i64).collect();
            for by in [1, 2, 3, -1] {
                let own = at(t, &far.iter().map(|v| v * by).collect::<Vec<_>>())?;
                let sum = parts.iter().zip(&far).fold(Poly::zero(), |s, (p, v)| s.add(&p.scale(&Rat::from(v * by))));
                if !own.sub(&sum).is_zero() {
                    return None;
                }
            }
        }
        Some(parts)
    };
    let parts = linear(head)?;
    // 条件の行列を掃き出して、動かせる係数ごとに 1 つずつ
    let mut rows: Vec<Vec<Rat>> = Vec::new();
    for (l, r) in equations {
        rows.push(linear(&format!("({l})-({r})"))?.iter().map(|p| (p.deg() <= 0).then(|| p.coefficient(0))).collect::<Option<_>>()?);
    }
    let mut pivots: Vec<usize> = Vec::new();
    for c in 0..n {
        let at = pivots.len();
        let Some(k) = (at..rows.len()).find(|&k| rows[k][c] != Rat::ZERO) else { continue };
        rows.swap(at, k);
        let lead = rows[at][c].clone();
        rows[at].iter_mut().for_each(|v| *v /= lead.clone());
        for k in (0..rows.len()).filter(|k| *k != at) {
            let f = rows[k][c].clone();
            for j in 0..n {
                let d = &f * &rows[at][j];
                rows[k][j] -= d;
            }
        }
        pivots.push(c);
    }
    let basis: Vec<String> = (0..n)
        .filter(|c| !pivots.contains(c))
        .map(|c| {
            let p = pivots.iter().enumerate().fold(parts[c].clone(), |s, (k, p)| s.add(&parts[*p].scale(&-rows[k][c].clone())));
            let t = crate::exact::latex::to_engine(&crate::exact::poly::from_poly(&p, "x"));
            if variable == "x" { Some(t) } else { put(&t, "x", variable) }
        })
        .collect::<Option<_>>()?;
    // 0 だけの空間と、変数の消えた式（数の集合）は、多項式の族として読まない
    let own = |t: &String| crate::generic::uses(t, variable);
    basis.iter().any(own).then(|| format!("@span({})", basis.join(",")))
}

/// 元の多項式の次数
fn order(text: &str, variable: &str, page: &Page, told: &mut Told) -> Option<i64> {
    let t = page.spelled(text, told);
    // 名前の付いた関数 q(x)=… の q も
    let own = page.lines.iter().find_map(|l| l.split_once('=').filter(|(h, _)| h.trim() == format!("{t}({variable})")).map(|p| p.1));
    let term = crate::exact::convert_source_with(own.unwrap_or(t), page.params, 100_000).0.ok()?.term;
    let p = to_poly(&term, variable)?;
    Some(if p.is_zero() { -1 } else { p.deg() as i64 })
}

/// 行の中の、係数を動かして書いた族を張る空間に。空間として使う行だけ
fn as_span(line: &str, page: &Page) -> Option<String> {
    let k = line.find('⦃')?;
    let (a, b) = sets_in(line, k)?;
    let (before, after) = (line[..a].trim(), line[b..].trim());
    let spacey = |t: &str| t.contains("@span(") || t.contains("{polys}") || t.contains("@gauss(");
    let named = before.strip_suffix('=').is_some_and(|n| name_of(n).is_some()) && after.is_empty();
    let element = before.ends_with(['∈', '∉']) && after.is_empty();
    let equal = before.is_empty() && after.strip_prefix('=').is_some_and(|r| spacey(r) || page.right(r.trim()).is_some_and(spacey)) || before.strip_suffix(['=', '⊆']).is_some_and(spacey);
    // 名前の定義は、次元・元・空間の等式に使う行があるときだけ
    let used = || {
        let name = before.trim_end_matches('=').trim();
        page.lines.iter().any(|l| {
            let l = l.trim();
            let ends = l.strip_suffix(name).is_some_and(|h| h.trim_end().ends_with(['∈', '∉']));
            l != line.trim() && (ends || l.contains(&format!("@dim {name}")) || l.contains(&format!("@dim({name})")) || l.contains(&format!("@dim ({name})")) || spacey(l) && crate::generic::uses(l, name))
        })
    };
    // 動く係数が 3 つ以上の像は、今までの図では描けないので、いつも空間として
    let many = || builder(&line[a..b]).is_some_and(|(_, c)| conditions(c).iter().filter(|p| name_of(p.split('∈').next().unwrap_or("").trim()).is_some()).count() >= 3);
    if !(before.ends_with("@dim") || before.ends_with("@dim(") || element || equal || named && (many() || used())) {
        return None;
    }
    let new = swept(&line[a..b], page)?;
    // 元の多項式と同じ変数の族だけ（数 2 が {ax ∣ a∈ℝ} に入るかは、x の決まった数の集合）
    if element && !crate::generic::uses(before, crate::generic::Scan::new(&new)?.names().first()?) {
        return None;
    }
    Some(format!("{}{new}{}", &line[..a], &line[b..]))
}

pub(super) fn read(line: &str, page: &Page, told: &mut Told) -> Result<Option<String>, String> {
    // 係数を動かして書いた族: 名前の定義・次元・∈ と空間の等式の相手（数直線の像としてだけの行は、今までの図）
    if let Some(t) = as_span(line, page) {
        return Ok(Some(t));
    }
    let marked = |t: &str| t.contains("@gauss(") || t.contains("P_") || t.contains("{cal_P}_");
    let named = || page.lines.iter().any(|l| l.contains("@deg") || marked(l));
    if !marked(line) && !line.contains('∈') && !line.contains('∉') && !line.contains("@dim") || !marked(line) && !line.contains("@dim") && !named() {
        return Ok(None);
    }
    // 名前の付いた多項式 q(x)=… の q∈V は、その式で（線型写像の q と読まれないように）
    if let Some((k, mark)) = super::outside(line, |c| "∈∉".contains(c)).first().copied() {
        let (element, set) = (line[..k].trim(), line[k + mark.len_utf8()..].trim());
        let mut own = Told::default();
        let text = page.spelled(set, &mut own);
        let body = name_of(element).and_then(|n| {
            let f = family(text, page)?;
            page.lines.iter().find_map(|l| l.split_once('=').filter(|(h, _)| h.trim() == format!("{element}({})", f.variable)).map(|p| (n.clone(), p.1.trim().to_string())))
        });
        if let Some((n, body)) = body {
            told.uses(&n);
            let next = format!("({body}){mark}{set}");
            return Ok(Some(read(&next, page, told)?.unwrap_or(next)));
        }
    }
    // 属するかの行: 次数の限りが無い族・次数の決まった族は、元の次数で決める
    if let Some((k, mark)) = super::outside(line, |c| "∈∉".contains(c)).first().copied().filter(|_| super::outside(line, |c| "∈∉=∧∨⇒⇔".contains(c)).len() == 1) {
        let (element, set) = (line[..k].trim(), line[k + mark.len_utf8()..].trim());
        let mut own = Told::default();
        let text = page.spelled(set, &mut own);
        if let Some(f) = family(text, page).filter(|f| !matches!(f.degree, Some(Degree::Most(_)))) {
            let Some(n) = order(element, &f.variable, page, &mut own) else { return Ok(None) };
            own.names.iter().for_each(|n| told.uses(n));
            if let Some(Degree::Is(d)) = &f.degree {
                let Some(d) = super::rational(d, page.params) else { return Ok(None) };
                if crate::exact::num::Rat::from(n) != d {
                    let shown = if n < 0 { "零多項式の次数は −∞".to_string() } else { format!("次数は {n}") };
                    let (kind, word) = if mark == '∈' { ("成り立たない（偽）", "次数が合いません") } else { ("成り立つ（真）", "次数が違います") };
                    return Ok(Some(crate::derivatives::answer(crate::derivatives::Answer { kind: format!("{kind}: {word}（{shown}）"), latex: String::new() })));
                }
            }
            return Ok(Some(format!("{element}{mark}{}", f.text(&n.max(0).to_string()))));
        }
    }
    // 次元の行: 有限次元でない族
    if let Some(rest) = line.find("@dim").map(|k| line[k + "@dim".len()..].trim_start()) {
        let set = &rest[..super::factor(rest).unwrap_or(rest.len())];
        let mut own = Told::default();
        let text = page.spelled(set, &mut own);
        if let Some(f) = family(text, page) {
            match f.degree {
                None => return Err("次数の限りの無い多項式の集合は、有限次元ではありません（deg p ≤ n の条件を付けると、次元を計算します）".into()),
                Some(Degree::Is(_)) => return Err("次数がちょうど n の多項式の集合は、足し算で閉じないので部分空間ではありません（次元は deg p ≤ n の集合に）".into()),
                Some(Degree::Most(_)) => {}
            }
        } else if coefficients(text, page) && swept(text, page).is_none() {
            return Err("係数を動かして書いた多項式の集合は、式も条件も係数の 1 次の等式（定数の項なし）で、係数が ℝ の全体を動くときだけ、部分空間として次元を計算します".into());
        }
    }
    let mut out = line.to_string();
    let (mut from, mut changed) = (0, false);
    while let Some((a, b)) = sets_in(&out, from) {
        let new = family(&out[a..b], page).and_then(|f| if let Some(Degree::Most(n)) = &f.degree { Some(f.text(n)) } else { None });
        match new {
            // もう次数を添えた形なら、変わらない
            Some(new) if new != out[a..b] => {
                from = a + new.len();
                out = placed(&out[..a], &new, &out[b..]);
                changed = true;
            }
            _ => from = b,
        }
    }
    Ok(changed.then_some(out))
}
