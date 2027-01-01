//! 恒等式の係数の比較: $\frac1{x(x+1)}=\frac Ax+\frac B{x+1}$ の $A,B$、$ax^2+bx+c=a(x-\alpha)(x-\beta)$ の下の $\alpha+\beta=-\frac ba$。
//!
//! 座標 $x$ のほかに、値を決めていない文字のある等式で、両辺に $x$ があるものを、「どの $x$ でも」の等式（恒等式）と読む。分母を払って、$x$ の
//! 次数ごとの係数を 0 と置く。
//! - その行だけなら、係数の文字の値（1 つに決まらなければ、文字の間の関係）を答える。$x^2=ax+b$ のように恒等式になりえない行は読まない
//!   （曲線の交点の方程式）。両辺とも $x$ を分母に持つ等式だけは、恒等式になる値が無いことを答える
//! - 下の行の、文字だけの等式は、その係数の等式を条件に真偽を答える（[`settle`]）
//! - $(\forall x\ a(x-1)+b(x+1)=4x+2)\Leftrightarrow a=1\land b=3$ の左は、係数の等式の「かつ」に

use super::chance::poly::{read as fraction, Frac, Poly};
use super::given_equations::apart;
use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::exact::num::Rat;
use crate::parser::{parse, BinOp, Expr};
use crate::views::set_of_sets::{bare, matching, split};

/// 恒等式の文字の候補（前から）。x のほかは、両辺の分母にあるときだけ
const MOVING: [&str; 7] = ["x", "z", "y", "t", "s", "n", "k"];

const MARKS: [char; 21] = ['@', ';', ',', '∀', '∃', '⦃', '⟦', '[', '∈', '<', '>', '≤', '≥', '∣', '⇒', '⇔', '∧', '∨', '\'', '|', '∞'];

/// 条件の下での等式の真偽
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Truth {
    True,
    False,
    /// 条件を満たす値によって変わる
    Depends,
    /// 条件を満たす値が無い
    Clash,
}

fn one() -> Poly {
    Poly::num(Rat::ONE)
}

pub(super) fn constant(p: &Poly) -> Option<Rat> {
    match p.0.len() {
        0 => Some(Rat::ZERO),
        1 => p.0.iter().next().filter(|(k, _)| k.is_empty()).map(|(_, c)| c.clone()),
        _ => None,
    }
}

/// 文字 `n` の次数ごとの係数（低い次数から）
pub(super) fn by_degree(p: &Poly, n: &str) -> Vec<Poly> {
    let mut out: Vec<Poly> = Vec::new();
    for (k, c) in &p.0 {
        let e = k.get(n).copied().unwrap_or(0) as usize;
        while out.len() <= e {
            out.push(Poly::num(Rat::ZERO));
        }
        let rest = k.iter().filter(|(m, _)| *m != n).map(|(m, e)| (m.clone(), *e)).collect();
        out[e].0.insert(rest, c.clone());
    }
    out
}

/// 係数が 0 でない数の 1 次で入る文字を消した式。消した文字と、入れる式も
fn eliminated(mut eqs: Vec<Poly>, others: &mut [Poly]) -> Option<Vec<Poly>> {
    loop {
        let found = eqs.iter().enumerate().find_map(|(k, p)| {
            p.letters().into_iter().find_map(|n| match by_degree(p, &n).as_slice() {
                [r, c] => constant(c).map(|c| (k, n, r.scale(&(-Rat::ONE / c)))),
                _ => None,
            })
        });
        let Some((k, n, by)) = found else { return Some(eqs) };
        eqs.remove(k);
        let put = |p: &Poly| p.put(&|m| (m == n).then(|| by.clone()));
        eqs = eqs.iter().map(put).collect::<Option<Vec<_>>>()?.into_iter().filter(|p| !p.is_zero()).collect();
        for p in others.iter_mut() {
            *p = put(p)?;
        }
    }
}

fn none_at_once(ps: &[Poly]) -> Option<bool> {
    if ps.iter().any(|p| constant(p).is_some_and(|c| c != Rat::ZERO)) {
        return Some(true);
    }
    let ps: Vec<Poly> = ps.iter().filter(|p| !p.is_zero()).cloned().collect();
    if ps.is_empty() {
        return Some(false);
    }
    let mut names: Vec<String> = ps.iter().flat_map(|p| p.letters()).collect();
    names.sort();
    names.dedup();
    match names.len() {
        0..=4 => apart::<4>(&ps, &names),
        5..=8 => apart::<8>(&ps, &names),
        9..=12 => apart::<12>(&ps, &names),
        _ => None,
    }
}

/// 等式 `eqs`（= 0）と、0 でない式 `nonzero` を条件に、等式 `own` = 0 の真偽
pub(super) fn settle(eqs: &[Poly], nonzero: &[Poly], own: &Frac) -> Option<Truth> {
    let mut others: Vec<Poly> = nonzero.iter().cloned().chain([own.1.clone(), own.0.clone()]).filter(|p| constant(p).is_none_or(|c| c == Rat::ZERO) || *p == own.0).collect();
    let rest = eliminated(eqs.iter().filter(|p| !p.is_zero()).cloned().collect(), &mut others)?;
    let claim = others.pop()?;
    let mut given = rest;
    for (k, d) in others.iter().enumerate() {
        if d.is_zero() {
            return Some(Truth::Clash);
        }
        if constant(d).is_none() {
            given.push(d.mul(&Poly::var(&format!("#u{k}")))?.sub(&one()));
        }
    }
    let with = |p: Poly| given.iter().cloned().chain([p]).collect::<Vec<_>>();
    let clash = || none_at_once(&given);
    if claim.is_zero() {
        return Some(if clash()? { Truth::Clash } else { Truth::True });
    }
    let forced = none_at_once(&with(claim.mul(&Poly::var("#t"))?.sub(&one())))?;
    let never = none_at_once(&with(claim.clone()))?;
    Some(match (forced, never) {
        (true, true) => Truth::Clash,
        (true, false) => Truth::True,
        (false, true) => Truth::False,
        (false, false) => Truth::Depends,
    })
}

/// 値を決めていない 1 文字・ギリシャ文字か
fn free(n: &str, sheet: &Sheet) -> bool {
    let plain = n.chars().count() == 1 && n.starts_with(|c: char| c.is_ascii_alphabetic()) && !matches!(n, "e" | "i") || super::given_equations::letter(n);
    plain && !sheet.params.contains_key(n) && !crate::expand::is_defined(n) && !sheet.applies(n) && !(n.starts_with(|c: char| c.is_ascii_uppercase()) && sheet.names(n))
}

/// 四則と累乗だけの等式の、両辺（分数式）
fn sides(row: &str, sign: char, sheet: &Sheet) -> Option<[Frac; 2]> {
    if !row.contains(sign) || row.contains(MARKS) || super::given_equations::applied(row) || sign == '=' && row.contains('≠') {
        return None;
    }
    let parts = split(row, |c| c == sign);
    let [l, r] = parts.as_slice() else { return None };
    let leaf = |n: &str| free(n, sheet).then(|| Frac::of(Poly::var(n)));
    let side = |t: &str| fraction(&parse(t).ok()?, &leaf);
    Some([side(l)?, side(r)?])
}

/// 文字 x の入った分母があるか
fn divided(text: &str, x: &str) -> bool {
    fn go(e: &Expr, x: &str) -> bool {
        let hit = std::cell::Cell::new(false);
        e.rewrite(&|e| {
            if let Expr::Bin(BinOp::Div, _, d) = e {
                let mut v = Vec::new();
                d.collect_vars(&mut v);
                hit.set(hit.get() || v.iter().any(|n| n == x));
            }
            None
        });
        hit.get()
    }
    parse(text).is_ok_and(|e| go(&e, x))
}

/// 恒等式と読んだ行
struct Identity {
    x: String,
    /// 0 になる係数
    zero: Vec<Poly>,
    /// 0 でない、x の無い分母
    dens: Vec<Poly>,
    /// 両辺の分母に x があるか
    fractions: bool,
}

/// 分母のうち、x の無い因子（x の次数ごとの係数が 1 つだけのとき）
fn plain_part(d: &Poly, x: &str) -> Option<Poly> {
    let parts: Vec<Poly> = by_degree(d, x).into_iter().filter(|p| !p.is_zero()).collect();
    match parts.as_slice() {
        [p] => constant(p).is_none().then(|| p.clone()),
        // 最高次の係数は、0 でなくてもよい。分母が恒等的に 0 でないことだけが条件
        _ => None,
    }
}

fn identity(row: &str, sheet: &Sheet) -> Option<Identity> {
    let [l, r] = sides(row, '=', sheet)?;
    let text = split(row, |c| c == '=');
    let (a, b) = (l.letters(), r.letters());
    let d = l.sub(&r)?;
    let all = d.letters();
    for x in MOVING {
        if !a.iter().any(|n| n == x) || !b.iter().any(|n| n == x) {
            continue;
        }
        let fractions = text.iter().all(|t| divided(t, x));
        // ほかの座標があれば、曲線・曲面の方程式
        if x != "x" && !fractions || all.iter().any(|n| n != x && matches!(n.as_str(), "x" | "y" | "z")) {
            return None;
        }
        if !all.iter().chain(&a).chain(&b).any(|n| n != x) {
            return None;
        }
        let zero: Vec<Poly> = by_degree(&d.0, x).into_iter().filter(|p| !p.is_zero()).collect();
        let dens = [&l.1, &r.1].into_iter().filter_map(|d| plain_part(d, x)).collect();
        return Some(Identity { x: x.into(), zero, dens, fractions });
    }
    None
}

/// 画面に書く形
pub(super) fn text(p: &Poly) -> String {
    let digits = |n: u32| n.to_string().chars().map(|c| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(c.to_digit(10).unwrap_or(0) as usize).unwrap_or('⁰')).collect::<String>();
    let mut terms: Vec<_> = p.0.iter().collect();
    terms.sort_by_key(|(k, _)| std::cmp::Reverse(k.values().sum::<u32>()));
    let mut out = String::new();
    for (k, c) in terms {
        let minus = *c < Rat::ZERO;
        let size = if minus { -c.clone() } else { c.clone() };
        let body: String = k.iter().map(|(n, e)| crate::expand::screen_name(n) + &if *e == 1 { String::new() } else { digits(*e) }).collect();
        out += match (out.is_empty(), minus) {
            (true, false) => "",
            (true, true) => "−",
            (false, false) => " + ",
            (false, true) => " − ",
        };
        out += &match (body.is_empty(), size == Rat::ONE) {
            (true, _) => size.to_string(),
            (false, true) => body,
            _ if size.to_string().contains('/') => format!("({size}){body}"),
            _ => format!("{size}{body}"),
        };
    }
    if out.is_empty() { "0".into() } else { out }
}

/// 計算エンジンの文
pub(super) fn engine(p: &Poly) -> String {
    let mut out = String::from("0");
    for (k, c) in &p.0 {
        out += &format!("+({}/{})", c.numerator(), c.denominator());
        for (n, e) in k {
            out += &format!("*{}^({e})", crate::views::written(n));
        }
    }
    format!("({out})")
}

/// 係数がどれも文字の 1 次式で、1 組に決まるなら、その値
fn solved(zero: &[Poly], names: &[String]) -> Option<Vec<(String, Rat)>> {
    // 1 つずつ消して、後ろから入れる
    let mut eqs: Vec<Poly> = zero.to_vec();
    let mut order: Vec<(String, Poly)> = Vec::new();
    while let Some((k, n, by)) = eqs.iter().enumerate().find_map(|(k, p)| {
        p.letters().into_iter().find_map(|n| match by_degree(p, &n).as_slice() {
            [r, c] => constant(c).map(|c| (k, n, r.scale(&(-Rat::ONE / c)))),
            _ => None,
        })
    }) {
        eqs.remove(k);
        let put = |p: &Poly| p.put(&|m| (m == n).then(|| by.clone()));
        eqs = eqs.iter().map(put).collect::<Option<Vec<_>>>()?.into_iter().filter(|p| !p.is_zero()).collect();
        for (_, q) in order.iter_mut() {
            *q = put(q)?;
        }
        order.push((n, by));
    }
    if !eqs.is_empty() {
        return None;
    }
    names.iter().map(|n| Some((n.clone(), constant(&order.iter().find(|o| o.0 == *n)?.1)?))).collect()
}

/// $d(ax)=a\,dx+x\,da$ の d は、係数でなく全微分
fn differentials(t: &str) -> bool {
    use crate::parser::Tok;
    let Some(s) = crate::generic::Scan::new(t) else { return false };
    let d = |k: usize| matches!(s.tok(k), Some(Tok::Var(v)) if v == "d");
    (0..s.len_tokens()).any(|k| d(k) && s.tok(k + 1) == Some(&Tok::LParen)) && (0..s.len_tokens()).any(|k| d(k) && matches!(s.tok(k + 1), Some(Tok::Var(_))))
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let t = line.trim();
    // $(Tf)(x)=\dots$ の T は、関数を受け取る作用素（Tf は文字の積ではない）
    let operator = |l: &str| {
        let head: String = l.split('=').next().unwrap_or_default().chars().filter(|c| !c.is_whitespace()).collect();
        head.strip_prefix('(').and_then(|h| h.split_once(")(")).is_some_and(|(name, at)| name.len() > 1 && name.starts_with(|c: char| c.is_ascii_uppercase()) && name.chars().all(|c| c.is_ascii_alphabetic()) && at.len() == 2)
    };
    // $d(x^2)=2x\,dx$ の d は、微分
    let differential = |l: &str| l.split(|c: char| !c.is_ascii_alphabetic()).any(|w| matches!(w, "dx" | "dy" | "dz" | "dt" | "dr" | "ds" | "du" | "dv")) && (l.starts_with("d(") || l.contains(" d(") || l.contains("=d("));
    // $D=\frac d{dx}$・$D(f)=f'$ の D も、関数を受け取る作用素
    let acts = |l: &str| l.split_once('=').is_some_and(|(a, b)| {
        let (a, b): (String, &str) = (a.chars().filter(|c| !c.is_whitespace()).collect(), b.trim());
        let bare = b.starts_with("@diff(") && b.ends_with(')') && !b[6..b.len() - 1].contains(['(', ')']);
        let own = a.strip_suffix(')').and_then(|h| h.split_once('(')).is_some_and(|(n, f)| n.len() == 1 && f.len() == 1 && (b.contains(&format!("{f}'")) || b.contains(&format!("@diff(x) {f}"))));
        bare && a.len() == 1 || own
    });
    if !t.contains('=') || differential(t) || differentials(t) || operator(t) || sheet.others.iter().any(|l| operator(l) || acts(l)) {
        return Ok(None);
    }
    Ok(everywhere(t, sheet, notes).or_else(|| alone(t, sheet)).or_else(|| told(t, sheet, notes)))
}

/// 分母にある（0 でない）文字の、共通のべきを外した式
fn lighter(p: &Poly, dens: &[Poly]) -> Poly {
    let mut p = p.clone();
    for n in p.letters() {
        if !dens.iter().any(|d| d.0.keys().all(|k| k.contains_key(&n))) {
            continue;
        }
        let least = p.0.keys().map(|k| k.get(&n).copied().unwrap_or(0)).min().unwrap_or(0);
        p = Poly(p.0.into_iter().map(|(mut k, c)| {
            let e = k.remove(&n).unwrap_or(0) - least;
            if e > 0 {
                k.insert(n.clone(), e);
            }
            (k, c)
        }).collect());
    }
    p
}

/// 恒等式の行そのもの
fn alone(t: &str, sheet: &Sheet) -> Option<String> {
    let id = identity(t, sheet)?;
    if id.zero.is_empty() {
        return None;
    }
    let mut names: Vec<String> = id.zero.iter().chain(&id.dens).flat_map(|p| p.letters()).collect();
    names.sort();
    names.dedup();
    let x = crate::expand::screen_name(&id.x);
    let list = names.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("、");
    let kind = if let Some(v) = solved(&id.zero, &names) {
        if id.dens.iter().any(|d| d.eval(&|n| v.iter().find(|s| s.0 == n).map(|s| s.1.clone())).is_none_or(|d| d == Rat::ZERO)) {
            return None;
        }
        let v = v.iter().map(|(n, v)| format!("{} = {}", crate::expand::screen_name(n), if *v < Rat::ZERO { format!("−{}", -v.clone()) } else { v.to_string() })).collect::<Vec<_>>().join("、");
        format!("{x} についての恒等式になるのは、{v} のときです（両辺の係数を比べました）")
    } else {
        let mut all = id.zero.clone();
        for (k, d) in id.dens.iter().enumerate() {
            all.push(d.mul(&Poly::var(&format!("#u{k}")))?.sub(&one()));
        }
        if none_at_once(&all)? {
            // x²=ax+b は、交点の方程式
            return id.fractions.then(|| answer(Answer { kind: format!("成り立たない（偽）。{x} についての恒等式になる {} の値はありません（両辺の係数を比べました）", if list.is_empty() { "文字".into() } else { list }), latex: String::new() }));
        }
        let all = id.zero.iter().map(|p| lighter(p, &id.dens)).map(|p| format!("{} = 0", text(&p.scale(&(Rat::ONE / p.0.values().next_back().cloned().unwrap_or(Rat::ONE)))))).collect::<Vec<_>>().join("、");
        format!("{x} についての恒等式になる条件は、{all} です（両辺の係数を比べました）")
    };
    Some(answer(Answer { kind, latex: String::new() }))
}

/// 条件の等式を全部満たし、主張を満たさない値の組（条件が 1 次の消去だけで済むとき）
pub(super) fn counterexample(zero: &[Poly], nonzero: &[Poly], own: &Frac, letters: &[String]) -> Option<String> {
    let mut eqs: Vec<Poly> = zero.iter().filter(|p| !p.is_zero()).cloned().collect();
    let mut gone: Vec<(String, Poly)> = Vec::new();
    while let Some((k, n, by)) = eqs.iter().enumerate().find_map(|(k, p)| {
        p.letters().into_iter().find_map(|n| match by_degree(p, &n).as_slice() {
            [r, c] => constant(c).map(|c| (k, n, r.scale(&(-Rat::ONE / c)))),
            _ => None,
        })
    }) {
        eqs.remove(k);
        let put = |p: &Poly| p.put(&|m| (m == n).then(|| by.clone()));
        eqs = eqs.iter().map(put).collect::<Option<Vec<_>>>()?.into_iter().filter(|p| !p.is_zero()).collect();
        for (_, q) in gone.iter_mut() {
            *q = put(q)?;
        }
        gone.push((n, by));
    }
    let free: Vec<&String> = letters.iter().filter(|n| gone.iter().all(|g| g.0 != **n)).collect();
    if !eqs.is_empty() || free.is_empty() {
        return None;
    }
    (0..6i64).find_map(|shift| {
        let first = |n: &str| free.iter().position(|m| *m == n).map(|k| Rat::from((k as i64 * 2 + shift) % 7 + 1));
        let value = |n: &str| first(n).or_else(|| gone.iter().find(|g| g.0 == n)?.1.eval(&first));
        let fine = nonzero.iter().chain([&own.1]).all(|p| p.eval(&value).is_some_and(|v| v != Rat::ZERO));
        (fine && own.0.eval(&value)? != Rat::ZERO).then(|| {
            letters.iter().filter_map(|n| value(n).map(|v| format!("{} = {}", crate::expand::screen_name(n), if v < Rat::ZERO { format!("−{}", -v) } else { v.to_string() }))).collect::<Vec<_>>().join("、")
        })
    })
}

/// 恒等式の行を条件にした、文字だけの等式
fn told(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let [l, r] = sides(t, '=', sheet)?;
    let own = l.sub(&r)?;
    let mut letters = own.letters();
    if letters.is_empty() || letters.iter().any(|n| matches!(n.as_str(), "x" | "y" | "z")) {
        return None;
    }
    // c=2 のような、値を決める行
    if matches!(split(t, |c| c == '=').as_slice(), [a, b] if matches!(parse(a), Ok(Expr::Var(_))) && parse(b).is_ok_and(|e| matches!(e, Expr::Num(_)))) {
        return None;
    }
    let end = sheet.lines.iter().position(|l| l.trim() == t).unwrap_or(sheet.lines.len());
    struct Row {
        zero: Vec<Poly>,
        nonzero: Vec<Poly>,
        x: Option<String>,
    }
    let rows: Vec<Row> = sheet.lines[..end].iter().map(|l| l.trim()).filter(|l| *l != t).filter_map(|l| {
        if let Some(id) = identity(l, sheet) {
            return Some(Row { zero: id.zero, nonzero: id.dens, x: Some(id.x) });
        }
        if let Some([a, b]) = sides(l, '≠', sheet) {
            return Some(Row { zero: Vec::new(), nonzero: vec![a.sub(&b)?.0, a.1, b.1], x: None });
        }
        let [a, b] = sides(l, '=', sheet)?;
        let d = a.sub(&b)?;
        let plain = !d.letters().iter().any(|n| matches!(n.as_str(), "x" | "y" | "z"));
        plain.then(|| Row { zero: vec![d.0], nonzero: vec![d.1], x: None })
    }).collect();
    let mut used = vec![false; rows.len()];
    while let Some(k) = (0..rows.len()).find(|&k| !used[k] && rows[k].zero.iter().chain(&rows[k].nonzero).any(|p| p.letters().iter().any(|n| letters.contains(n)))) {
        used[k] = true;
        letters.extend(rows[k].zero.iter().chain(&rows[k].nonzero).flat_map(|p| p.letters()));
        letters.sort();
        letters.dedup();
    }
    let given: Vec<&Row> = rows.iter().zip(&used).filter(|(_, u)| **u).map(|(r, _)| r).collect();
    let x = given.iter().find_map(|r| r.x.clone())?;
    let zero: Vec<Poly> = given.iter().flat_map(|r| r.zero.iter().cloned()).collect();
    let nonzero: Vec<Poly> = given.iter().flat_map(|r| r.nonzero.iter().cloned()).filter(|p| constant(p).is_none()).collect();
    let list = letters.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("、");
    let x = crate::expand::screen_name(&x);
    let kind = match settle(&zero, &nonzero, &own)? {
        Truth::True => format!("成り立つ（真）。上の行が {x} についての恒等式になる、どの {list} でも"),
        Truth::False => format!("成り立たない（偽）。上の行が {x} についての恒等式になる {list} では、決して成り立ちません"),
        Truth::Depends if let Some(at) = counterexample(&zero, &nonzero, &own, &letters) => format!("一般には成り立たない（偽）。反例: {at}"),
        Truth::Depends => format!("上の行が {x} についての恒等式であることだけからは決まりません（{list} の値によって変わります）"),
        Truth::Clash => return None,
    };
    notes.push(format!("上の行は、どの {x} でも成り立つ等式（恒等式）と読み、両辺の係数を比べました"));
    Some(answer(Answer { kind, latex: String::new() }))
}

/// 文の中の $(\forall x\ \text{等式})$ を、係数の等式の「かつ」に
fn everywhere(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if !t.contains("@forall(") || !t.contains(['⇔', '⇒']) {
        return None;
    }
    let parts = split(t, |c| c == '⇔' || c == '⇒');
    let [a, b] = parts.as_slice() else { return None };
    let sign = if t.contains('⇔') { '⇔' } else { '⇒' };
    let opened = |p: &str| -> Option<String> {
        let inner = bare(p);
        let rest = inner.strip_prefix("@forall")?;
        let close = matching(rest)?;
        let x = rest[1..close].trim_end_matches("∈ℝ").trim().to_string();
        if !matches!(x.as_str(), "x" | "t" | "s" | "y" | "z") {
            return None;
        }
        let body = bare(rest.get(close + 1..)?);
        let [l, r] = sides(body, '=', sheet)?;
        // 分母の 0 になる点は除けないので、多項式だけ
        let d = l.sub(&r)?;
        constant(&d.1)?;
        let all = d.letters();
        if all.iter().any(|n| *n != x && matches!(n.as_str(), "x" | "y" | "z")) || !all.contains(&x) || all.len() < 2 {
            return None;
        }
        Some(format!("({})", by_degree(&d.0, &x).iter().filter(|p| !p.is_zero()).map(|p| format!("{}=0", engine(p))).collect::<Vec<_>>().join("∧")))
    };
    // 頭の ∀ が ⇔ の右まで掛かる書き方でも、右に x が無ければ、左だけの ∀
    let bound = |p: &str| bare(p).strip_prefix("@forall(").and_then(|r| r.split([')', '∈']).next()).map(|s| s.trim().to_string());
    let clean = |x: &Option<String>, other: &str| x.as_ref().is_none_or(|x| !crate::generic::uses(other, x));
    let (l, r) = (opened(a), opened(b));
    if l.is_none() && r.is_none() || !clean(&bound(a), b) {
        return None;
    }
    notes.push("∀ の等式は、両辺の係数がどれも等しいことに直しました".into());
    Some(format!("{}{sign}{}", l.unwrap_or_else(|| a.to_string()), r.unwrap_or_else(|| b.to_string())))
}
