//! 母数が文字の分布の、分布の主張 $X+Y\sim\mathrm{Po}(\lambda+\mu)$・$\frac{X-\mu}\sigma\sim N(0,1)$・$\sum_{i=1}^nX_i\sim B(n,p)$・$X_{(k)}\sim\mathrm{Beta}(k,n-k+1)$。
//!
//! 左の量の分布を、分布の族の性質で母数の文字のまま求め（[`law_of`]）、右と母数まで同じなら真。
//! 違うときと、族の分からない量は、母数に値を入れて積率 $E[\cdot^k]$ が右の分布と違えば偽。どちらでもなければ答えない。
//! 母数が数だけのときは、今までの道（`views/random/same_law.rs`）が答える

use std::collections::{BTreeMap, BTreeSet};

use super::claims::{settings, with, Conditions, Question, Reading};
use super::expected::{Atom, Page};
use super::finite::{shown, Range};
use super::laws::{title, Law, LATEST};
use super::poly::{Frac, Key, Poly};
use super::tree::{random, Tree};
use super::{Told, UNSURE};
use crate::exact::num::Rat;
use crate::parser::{Expr, Rel};
use crate::textbook::Sheet;
use crate::views::set_of_sets::{matching, name_of, outside, split};

fn num(n: i64) -> Frac {
    Frac::of(Poly::num(Rat::from(n)))
}

fn squeezed(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

/// 番号の付いた $X_1,\dots,X_n$ の最大・最小・順序統計量と、名前 2 つの最小・最大を、分布の決まった文字に替える。
/// 返すのは替えた文・足す分布の行
pub(super) fn ranked(text: &str, sheet: &Sheet) -> Option<(String, Vec<String>)> {
    let rows: Vec<(Vec<&str>, &str)> = sheet.others.iter().filter_map(|l| l.split_once('∼')).map(|(h, r)| (split(h, |c| c == ','), r)).collect();
    let law_for = |n: &str| rows.iter().find(|r| r.0.iter().any(|h| name_of(h).as_deref() == Some(n))).and_then(|r| crate::views::random_law(r.1.trim()));
    let mut out = text.to_string();
    let mut made = Vec::new();
    let mut fresh = {
        let mut k = 90;
        move || {
            k += 1;
            format!("W_{k}")
        }
    };
    // 標本
    for (heads, right) in &rows {
        let Some(s) = super::claims::sampled(heads) else { continue };
        let Some((name, args)) = crate::views::random_law(right.trim()) else { continue };
        let (x, n) = (&s.letter, &s.count);
        let mut found: Vec<(String, String, String)> = Vec::new();
        for (w, a, b) in [("@max", n.as_str(), "1"), ("@min", "1", n.as_str())] {
            // `@max(i∈ℤ∩[1,n]) X_(i)`
            let mut from = 0;
            while let Some(at) = out[from..].find(&format!("{w}(")).map(|k| k + from) {
                from = at + w.len();
                let Some(end) = matching(&out[from..]).map(|e| e + from) else { break };
                let Some((i, set)) = out[from + 1..end].split_once('∈') else { continue };
                let rest = out[end + 1..].trim_start();
                let term = format!("{x}_({})", i.trim());
                if squeezed(set) != format!("ℤ∩[1,{n}]") || !rest.starts_with(&term) {
                    continue;
                }
                let stop = out.len() - rest.len() + term.len();
                found.push((out[at..stop].to_string(), a.into(), b.into()));
            }
        }
        // `X_((k))`
        let mut from = 0;
        while let Some(at) = out[from..].find(&format!("{x}_((")).map(|k| k + from) {
            let open = at + x.len() + 1;
            let Some(end) = matching(&out[open..]).map(|e| e + open) else { break };
            from = end;
            let k = out[open + 2..end - 1].trim().to_string();
            found.push((out[at..=end].to_string(), k.clone(), format!("({n}-({k})+1)")));
        }
        // 順序統計量の文 `@ranked(k,X)`（views/random/ranks.rs が X_((k)) から作る）
        let mut from = 0;
        while let Some(at) = out[from..].find("@ranked(").map(|k| k + from) {
            let open = at + "@ranked".len();
            let Some(end) = matching(&out[open..]).map(|e| e + open) else { break };
            from = end;
            if let [k, own] = split(&out[open + 1..end], |c| c == ',')[..] {
                if own == x {
                    found.push((out[at..=end].to_string(), k.to_string(), format!("({n}-({k})+1)")));
                }
            }
        }
        for (written, a, b) in found {
            let w = fresh();
            let by = match (name, args.as_slice()) {
                ("U", [lo, hi]) => {
                    made.push(format!("{w}∼ {{Beta}} ({a},{b})"));
                    if squeezed(lo) == "0" && squeezed(hi) == "1" { format!(" {w} ") } else { format!("(({lo})+(({hi})-({lo}))*{w})") }
                }
                ("Exp", [rate]) if a == "1" => {
                    made.push(format!("{w}∼ {{Exp}} (({b})*({rate}))"));
                    format!(" {w} ")
                }
                _ => return None,
            };
            out = out.replace(&written, &by);
        }
    }
    // $\min(X,Y)$・$\max(X,Y)$
    for (w, least) in [("min", true), ("max", false)] {
        let mut from = 0;
        while let Some(at) = out[from..].find(w).map(|k| k + from) {
            from = at + w.len();
            if out[..at].ends_with(|c: char| c.is_alphanumeric() || c == '@' || c == '_') {
                continue;
            }
            let gap = out[from..].len() - out[from..].trim_start().len();
            if !out[from + gap..].starts_with('(') {
                continue;
            }
            let Some(end) = matching(&out[from + gap..]).map(|e| e + from + gap) else { break };
            let names: Option<Vec<String>> = split(&out[from + gap + 1..end], |c| c == ',').into_iter().map(name_of).collect();
            let Some(names) = names.filter(|v| v.len() >= 2 && v.iter().collect::<BTreeSet<_>>().len() == v.len()) else { continue };
            let rates: Option<Vec<String>> = names.iter().map(|n| law_for(n).filter(|l| l.0 == "Exp").map(|l| l.1[0].clone())).collect();
            let Some(rates) = rates.filter(|r| least || r.len() == 2) else { return None };
            let v = fresh();
            made.push(if least { format!("{v}∼ {{Exp}} ({})", rates.iter().map(|r| format!("({r})")).collect::<Vec<_>>().join("+")) } else { format!("{v}∼{LATEST}({},{})", rates[0], rates[1]) });
            out.replace_range(at..=end, &format!(" {v} "));
            from = at;
        }
    }
    Some((out, made))
}

/// 同じ分布の別の名前をそろえる
fn plain(law: &Law) -> Option<Law> {
    let same = |a: &Frac, n: i64| a.same(&num(n)) == Some(true);
    Some(match (law.name, law.args.as_slice()) {
        ("Exp", [r]) => Law { name: "Gamma", args: vec![num(1), num(1).div(r)?] },
        ("χ²", [n]) => Law { name: "Gamma", args: vec![n.div(&num(2))?, num(2)] },
        ("Ber", [p]) => Law { name: "Bin", args: vec![num(1), p.clone()] },
        ("Beta", [a, b]) if same(a, 1) && same(b, 1) => Law { name: "U", args: vec![num(0), num(1)] },
        _ => law.clone(),
    })
}

fn equal(page: &Page, a: &Law, b: &Law) -> Option<bool> {
    let (a, b) = (plain(a)?, plain(b)?);
    Some(a.name == b.name && a.args.len() == b.args.len() && a.args.iter().zip(&b.args).all(|(x, y)| page.same(x, y) == Some(true)))
}

/// 1 次式 $c+\sum d_iX_i$（標本の和は、個数付き）
struct Line {
    rest: Frac,
    terms: Vec<(Law, Frac, Option<Frac>)>,
}

fn line(page: &Page, f: &Frac) -> Option<Line> {
    let below = Frac::of(f.1.clone());
    let mut rest = num(0);
    let mut by: BTreeMap<String, Frac> = BTreeMap::new();
    for (k, c) in &f.0 .0 {
        let (moving, fixed): (Key, Key) = k.clone().into_iter().partition(|(n, _)| page.random.contains_key(n) || matches!(page.atom(n), Some(a) if !matches!(a, Atom::Abs(_) | Atom::Root(_) | Atom::Ln(_))) || n.starts_with("ln[") && page.atom(n).is_some_and(|a| matches!(a, Atom::Ln(u) if u.letters().iter().any(|m| page.random.contains_key(m)))));
        let c = Frac::of(Poly(BTreeMap::from([(fixed, c.clone())]))).div(&below)?;
        match moving.iter().collect::<Vec<_>>().as_slice() {
            [] => rest = rest.add(&c)?,
            [(n, 1)] => {
                let old = by.entry((*n).clone()).or_insert_with(|| num(0));
                *old = old.add(&c)?;
            }
            _ => return None,
        }
    }
    let mut terms = Vec::new();
    for (n, c) in by {
        match page.atom(&n) {
            Some(Atom::Power(1)) => {
                let s = page.sample.as_ref()?;
                terms.push((page.laws.get(&s.letter)?.clone(), c, Some(Frac::of(Poly::var(&s.count)))));
            }
            None => terms.push((page.laws.get(&n)?.clone(), c, None)),
            _ => return None,
        }
    }
    Some(Line { rest, terms })
}

/// 量の分布（向きの分からない一様分布は、もう 1 つの並べ方も）と、使った性質
fn law_of(page: &Page, f: &Frac) -> Option<Vec<(Law, &'static str)>> {
    let same = |a: &Frac, b: &Frac| page.same(a, b) == Some(true);
    let standard = |l: &Law| l.name == "N" && same(&l.args[0], &num(0)) && same(&l.args[1], &num(1));
    if let Some(l) = line(page, f) {
        if l.terms.is_empty() {
            return None;
        }
        let count = |c: &Option<Frac>| c.clone().unwrap_or_else(|| num(1));
        let sum = |g: &dyn Fn(&(Law, Frac, Option<Frac>)) -> Option<Frac>| l.terms.iter().try_fold(num(0), |s, t| s.add(&g(t)?));
        let all = |n: &str| l.terms.iter().all(|t| t.0.name == n);
        if all("N") {
            let mean = sum(&|t| t.0.args[0].mul(&t.1)?.mul(&count(&t.2)))?.add(&l.rest)?;
            let var = sum(&|t| t.0.args[1].mul(&t.1.pow(2)?)?.mul(&count(&t.2)))?;
            return Some(vec![(Law { name: "N", args: vec![mean, Frac(page.tidy(&var.0)?, page.tidy(&var.1)?)] }, "独立な正規分布の 1 次式は正規分布")]);
        }
        let bare = same(&l.rest, &num(0));
        let plain_sum = bare && l.terms.iter().all(|t| same(&t.1, &num(1)));
        let shared = |k: usize, v: &[Law]| v.iter().all(|a| same(&a.args[k], &v[0].args[k]));
        if plain_sum && all("Poisson") {
            return Some(vec![(Law { name: "Poisson", args: vec![sum(&|t| t.0.args[0].mul(&count(&t.2)))?] }, "独立なポアソン分布の和はポアソン分布")]);
        }
        let plains: Vec<Law> = l.terms.iter().map(|t| plain(&t.0)).collect::<Option<_>>()?;
        if plain_sum && plains.iter().all(|a| a.name == "Bin") && shared(1, &plains) {
            let n = plains.iter().zip(&l.terms).try_fold(num(0), |s, (a, t)| s.add(&a.args[0].mul(&count(&t.2))?))?;
            return Some(vec![(Law { name: "Bin", args: vec![n, plains[0].args[1].clone()] }, "p の同じ独立な二項分布（ベルヌーイも）の和は二項分布")]);
        }
        if bare && plains.iter().all(|a| a.name == "Gamma") {
            // c·Gamma(k, θ) = Gamma(k, cθ)（c > 0）
            let scaled: Vec<Law> = plains.iter().zip(&l.terms).map(|(a, t)| Some(Law { name: "Gamma", args: vec![a.args[0].mul(&count(&t.2))?, a.args[1].mul(&t.1)?] })).collect::<Option<_>>()?;
            if l.terms.iter().any(|t| !(page.plainly(&t.1 .0) && page.plainly(&t.1 .1))) {
                return None;
            }
            if shared(1, &scaled) {
                let k = scaled.iter().try_fold(num(0), |s, a| s.add(&a.args[0]))?;
                let why = if scaled.len() == 1 && l.terms[0].2.is_none() { "ガンマ分布（指数・カイ二乗も）の正の数倍はガンマ分布" } else { "尺度の同じ独立なガンマ分布（指数・カイ二乗も）の和はガンマ分布" };
                return Some(vec![(Law { name: "Gamma", args: vec![k, scaled[0].args[1].clone()] }, why)]);
            }
        }
        if let ([(law, c, None)], [own]) = (l.terms.as_slice(), plains.as_slice()) {
            let minus = same(c, &num(-1));
            match own.name {
                "U" => {
                    let end = |k: usize| law.args[k].mul(c)?.add(&l.rest);
                    let (a, b) = if law.name == "U" { (end(0)?, end(1)?) } else { (l.rest.clone(), l.rest.add(c)?) };
                    let of = |p: &Frac, q: &Frac| (Law { name: "U", args: vec![p.clone(), q.clone()] }, "一様分布の 1 次式は一様分布");
                    return Some(vec![of(&a, &b), of(&b, &a)]);
                }
                "Beta" if minus && same(&l.rest, &num(1)) => return Some(vec![(Law { name: "Beta", args: vec![own.args[1].clone(), own.args[0].clone()] }, "1 から引いたベータ分布は、母数を入れ替えたベータ分布")]),
                "Bin" if minus && same(&l.rest, &own.args[0]) => return Some(vec![(Law { name: "Bin", args: vec![own.args[0].clone(), num(1).sub(&own.args[1])?] }, "当たりと外れを入れ替えた二項分布")]),
                _ if bare && same(c, &num(1)) => return Some(vec![(law.clone(), "宣言した分布")]),
                _ => {}
            }
        }
        return None;
    }
    // $-c\ln X$（X∼U(0,1)）
    if let Some((k, c)) = f.0 .0.iter().next().filter(|_| f.0 .0.len() == 1) {
        let logs: Vec<(&String, Law)> = k.iter().filter(|(_, e)| **e == 1).filter_map(|(n, _)| match page.atom(n)? {
            Atom::Ln(u) => {
                let x = u.letters();
                let law = page.laws.get(x.first()?)?;
                (x.len() == 1 && u.same(&Frac::of(Poly::var(&x[0]))) == Some(true)).then(|| (n, law.clone()))
            }
            _ => None,
        }).collect();
        if let [(n, law)] = logs.as_slice() {
            let own = plain(law)?;
            if own.name == "U" && same(&own.args[0], &num(0)) && same(&own.args[1], &num(1)) {
                let mut k = k.clone();
                k.remove(*n);
                let scale = Frac::of(Poly(BTreeMap::from([(k, c.clone())]))).div(&Frac::of(f.1.clone()))?.neg();
                if !(page.plainly(&scale.0) && page.plainly(&scale.1)) {
                    return None;
                }
                return Some(vec![(Law { name: "Gamma", args: vec![num(1), scale] }, "U(0, 1) の −c ln は、平均 c の指数分布")]);
            }
        }
    }
    // $\left(\frac{X-\mu}\sigma\right)^2$ とその和
    let normal: Vec<(&String, &Law)> = page.laws.iter().filter(|(n, l)| l.name == "N" && f.0.letters().contains(*n)).collect();
    if !normal.is_empty() && page.sample.as_ref().is_none_or(|s| !normal.iter().any(|n| *n.0 == s.letter)) {
        let all = normal.iter().try_fold(num(0), |s, (n, l)| s.add(&Frac::of(Poly::var(n)).sub(&l.args[0])?.pow(2)?.div(&l.args[1])?));
        if all.is_some_and(|a| same(f, &a)) {
            return Some(vec![(Law { name: "χ²", args: vec![num(normal.len() as i64)] }, "標準化した独立な正規分布の 2 乗の和はカイ二乗分布")]);
        }
    }
    // 標準正規分布の 2 乗の和
    let mut squares = 0;
    let only = f.1 == num(1).0 && f.0 .0.iter().all(|(k, c)| {
        let one = k.iter().next().filter(|(n, e)| k.len() == 1 && **e == 2 && page.laws.get(*n).is_some_and(standard)).is_some();
        squares += 1;
        one && *c == Rat::ONE
    });
    if only && squares > 0 {
        return Some(vec![(Law { name: "χ²", args: vec![num(squares)] }, "独立な標準正規分布の 2 乗の和はカイ二乗分布")]);
    }
    // 標本: Σ(X_i−μ)²/σ²・Σ(X_i−X̄)²/σ²・(X̄−μ)√n/U
    let s = page.sample.as_ref()?;
    let law = page.laws.get(&s.letter).filter(|l| l.name == "N")?;
    let n = Frac::of(Poly::var(&s.count));
    let power = |p: u32| page.total(p).map(Frac::of);
    let (mu, var) = (&law.args[0], &law.args[1]);
    let about = power(2)?.sub(&num(2).mul(mu)?.mul(&power(1)?)?)?.add(&n.mul(&mu.pow(2)?)?)?;
    let spread = power(2)?.sub(&power(1)?.pow(2)?.div(&n)?)?;
    if same(f, &about.div(var)?) {
        return Some(vec![(Law { name: "χ²", args: vec![n] }, "独立な標準正規分布の 2 乗の和はカイ二乗分布")]);
    }
    if same(f, &spread.div(var)?) {
        return Some(vec![(Law { name: "χ²", args: vec![n.sub(&num(1))?] }, "正規分布の標本の、標本平均からの偏差の 2 乗の和を分散で割ると、自由度 n − 1 のカイ二乗分布")]);
    }
    None
}

/// 右の分布と左の量の積率が違う母数
fn unlike(page: &Page, f: &Frac, known: Option<&Law>, right: &Law) -> Option<(String, u32, f64, f64)> {
    let none = BTreeSet::new();
    let mut up = num(1);
    for k in 1..=4 {
        up = up.mul(f)?;
        up = Frac(page.tidy(&up.0)?, page.tidy(&up.1)?);
        let left = match known {
            Some(l) => l.moment(k),
            None => page.mean(&up, &none),
        };
        let (Some(left), Some(own)) = (left, right.moment(k)) else { return None };
        let found = settings(page, &|at| {
            let value = |f: &Frac| page.number(f, &|n| at.get(n).copied());
            let args: Vec<f64> = right.args.iter().map(&value).collect::<Option<_>>()?;
            let (a, b) = (value(&left)?, value(&own)?);
            (right.fits(&args) && super::finite::holds(a, Rel::Eq, b) == Some(false)).then(|| (with(at), k, a, b))
        });
        if found.is_some() {
            return found;
        }
    }
    None
}

pub(super) fn read(t: &str, whole: &str, sheet: &Sheet) -> Told {
    let parts = split(t, |c| c == '∼');
    let [left, right] = parts.as_slice() else { return None };
    if !outside(t, |c| "=<>≤≥⇒⇔∧∨".contains(c)).is_empty() || split(left, |c| c == ',').len() > 1 {
        return None;
    }
    let others: Vec<&String> = sheet.others.iter().filter(|l| l.trim() != t && l.trim() != whole).collect();
    // 決めていない名前の行は、分布を決める行
    let named = name_of(left).filter(|n| !left.contains(['(', '@']) && (random(n) || left.trim_start().starts_with('{')));
    if named.as_ref().is_some_and(|n| !others.iter().any(|l| l.split_once('=').is_some_and(|(h, _)| name_of(h).as_ref() == Some(n)))) {
        return None;
    }
    if !others.iter().any(|l| l.contains('∼')) {
        return None;
    }
    let (name, args) = super::laws::row(right)?;
    let (text, made) = ranked(left, sheet)?;
    let mut lines = sheet.lines.clone();
    lines.extend(made.iter().cloned());
    let wide = Sheet::new(sheet.params, &lines, &[t.to_string()]);
    let mut tree = Tree::default();
    let e = tree.side(&text)?;
    let args: Vec<Expr> = args.iter().map(|a| tree.side(a)).collect::<Option<_>>()?;
    // 母数の式も、主張の文字として読む
    let links = std::iter::once((e.clone(), Rel::Eq, e)).chain(args.iter().map(|a| (a.clone(), Rel::Eq, a.clone()))).collect();
    let (mut q, used): (Question, _) = Reading { sheet: &wide, own: [t, whole], tree, links, conditions: Conditions::default() }.question()?;
    // 数だけなら、値の道で
    if q.laws.is_empty() || q.unread || q.settled(&[]) || !q.variables.iter().any(|n| random(n)) {
        return None;
    }
    // 右の母数の文字の範囲も
    let roles = Law::new(name, args.iter().map(|_| num(1)).collect())?.roles();
    for ((a, _, _), role) in q.links[1..].iter().zip(roles) {
        if let Expr::Var(n) = a {
            let range = match role {
                super::laws::Role::Count => Range::Natural,
                super::laws::Role::Real => continue,
                _ => Range::Positive,
            };
            q.conditions.signs.entry(n.clone()).or_insert(range);
        }
    }
    // 指数・ガンマ・カイ二乗の倍率の文字は、正でないと分布にならない
    let mut note = String::new();
    if matches!(name, "Exp" | "Gamma" | "χ²") && !q.laws.values().any(|l| l.0 == "N") {
        let free: Vec<String> = q.constants.iter().filter(|n| !q.conditions.signs.contains_key(*n) && !["lambda", "sigma", "theta"].contains(&n.as_str()) && q.sample.as_ref().is_none_or(|s| s.count != **n)).cloned().collect();
        for n in &free {
            q.conditions.signs.insert(n.clone(), Range::Positive);
        }
        if !free.is_empty() {
            note = format!("。{} は正の数と読みました", free.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("、"));
        }
    }
    let page = q.page(false)?;
    let f = page.value(&q.links[0].0)?;
    let target = Law::new(name, q.links[1..].iter().map(|l| page.value(&l.0)).collect::<Option<_>>()?)?;
    let found = law_of(&page, &f);
    let tied = if q.conditions.told.is_empty() { String::new() } else { format!("（条件 {} のもとで）", q.conditions.told.join("、")) };
    if let Some(why) = found.iter().flatten().find(|(l, _)| equal(&page, l, &target) == Some(true)).map(|l| l.1) {
        return Some((format!("成り立つ（真）。{}{tied}（{why}{note}）", q.who), used));
    }
    let known = found.as_ref().and_then(|v| v.first()).map(|l| &l.0);
    // 一様分布は、母数の向きが決まらないと積率が合わない
    Some(match unlike(&page, &f, known, &target) {
        Some((at, k, a, b)) => {
            let what = if k == 1 { "平均".to_string() } else { format!("{k} 乗の平均") };
            let who = known.and_then(plain).map_or(String::new(), |l| if Some(l.name) != plain(&target).map(|t| t.name) { format!("左の量は{}です。", title(l.name)) } else { String::new() });
            (format!("成り立たない（偽）{tied}。{who}反例: {at}とき、左の量の{what}は {}、右の分布の{what}は {}", shown(a), shown(b)), used)
        }
        None => (UNSURE.to_string(), used),
    })
}
