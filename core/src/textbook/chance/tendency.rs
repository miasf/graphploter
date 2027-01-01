//! 母数が文字の分布の、大数の法則と中心極限定理。
//!
//! | 行 | 決め方 |
//! |---|---|
//! | $\frac1n\sum X_k\xrightarrow{P}\mu$・$\bar X_n\xrightarrow{P}\mu$ | 分散 → 0・平均 → μ（チェビシェフの不等式）。平均が別の値に近づけば偽 |
//! | $\frac{\sum X_k-n\mu}{\sigma\sqrt n}\xrightarrow{d}N(0,1)$ | 標本の和の 1 次式の、平均と分散の極限（中心極限定理） |
//! | $\forall\varepsilon>0\ \lim P(\lvert\bar X_n-\mu\rvert\ge\varepsilon)=0$ | 上と同じ |
//!
//! 平均と分散は、母数と $n$ の文字の式（[`super::expected`]）。$n\to\infty$ の極限は、$\sqrt n$ の分数式の次数から

use fieldnum::trees::CollectTree as _;
use std::collections::{BTreeMap, BTreeSet};

use super::claims::{settings, with, Conditions, Question, Reading};
use super::expected::{Atom, Page};
use super::finite::{holds, shown, Range};
use super::poly::{Frac, Key, Poly};
use super::tree::Tree;
use super::Told;
use crate::exact::num::Rat;
use crate::parser::{Expr, Rel};
use crate::textbook::Sheet;
use crate::views::set_of_sets::{bare, matching, split};

const ROOT: &str = "#r";

/// 極限: 式か、発散
enum Limit {
    At(Frac),
    Endless,
}

/// $n\to\infty$ の極限。$\sqrt n$ を文字に
fn limit(page: &Page, f: &Frac, n: &str) -> Option<Limit> {
    let turn = |p: &Poly| -> Option<Poly> {
        p.put(&|m| {
            if m == n {
                return Some(Poly(BTreeMap::from([(Key::from([(ROOT.to_string(), 2)]), Rat::ONE)])));
            }
            match page.atom(m) {
                Some(Atom::Root(u)) if u == Poly::var(n) => Some(Poly::var(ROOT)),
                _ => None,
            }
        })
    };
    let (a, b) = (turn(&f.0)?, turn(&f.1)?);
    // ほかの文字の中に n が残れば、次数では決まらない
    let hidden = |p: &Poly| p.letters().iter().any(|m| matches!(page.atom(m), Some(Atom::Root(u) | Atom::Abs(u) | Atom::Inverse(u)) if u.letters().iter().any(|l| l == n)));
    if hidden(&a) || hidden(&b) {
        return None;
    }
    let top = |p: &Poly| p.0.keys().map(|k| k.get(ROOT).copied().unwrap_or(0)).max().unwrap_or(0);
    let lead = |p: &Poly, d: u32| {
        Poly(p.0.iter().filter(|(k, _)| k.get(ROOT).copied().unwrap_or(0) == d).map(|(k, c)| {
            let mut k = k.clone();
            k.remove(ROOT);
            (k, c.clone())
        }).collect_tree())
    };
    if a.is_zero() {
        return Some(Limit::At(Frac::of(a)));
    }
    let (p, q) = (top(&a), top(&b));
    Some(match p.cmp(&q) {
        std::cmp::Ordering::Greater => Limit::Endless,
        std::cmp::Ordering::Less => Limit::At(Frac::of(Poly::num(Rat::ZERO))),
        std::cmp::Ordering::Equal => Limit::At(Frac(lead(&a, p), lead(&b, p))),
    })
}

enum Aim {
    Value(Expr),
    Normal(Expr, Expr),
}

struct Claim {
    mode: char,
    text: String,
    aim: Option<(char, String)>,
    /// $\lim P(\lvert\cdot\rvert\ge\varepsilon)$ の、値（0 か 1）と、大きいほうの確率か
    far: Option<(f64, bool)>,
}

fn claim(t: &str) -> Option<Claim> {
    if let Some(inner) = t.strip_prefix("@converges(").and_then(|r| r.strip_suffix(')')) {
        let parts = split(inner, |c| c == ',');
        let [mode, own, aim] = parts.as_slice() else { return None };
        let mode = match *mode {
            "P" | "p" => 'P',
            "as" => 'A',
            "d" => 'd',
            _ => return None,
        };
        return Some(Claim { mode, text: bare(own).to_string(), aim: Some((mode, bare(aim).to_string())), far: None });
    }
    // ∀ε>0 lim P(|L−c|≥ε)=0
    let rest = t.strip_prefix("@forall")?;
    let end = matching(rest)?;
    let (eps, set) = rest[1..end].split_once('∈')?;
    if set.replace(' ', "") != "(0,∞)" {
        return None;
    }
    let body = bare(rest[end + 1..].trim()).strip_prefix("@lim(n,∞)")?.trim();
    let (left, right) = body.rsplit_once('=')?;
    let value: f64 = right.trim().parse().ok().filter(|v| *v == 0.0 || *v == 1.0)?;
    let event = left.trim().strip_prefix("@prob(")?.strip_suffix(')')?.trim().strip_prefix("@cases(1,")?.strip_suffix(";0)")?.trim();
    let after = event.strip_prefix("abs")?.trim_start();
    let close = matching(after)?;
    let tail = after[close + 1..].trim();
    let (far, bound) = [(">=", true), ("<=", false), (">", true), ("<", false), ("≥", true), ("≤", false)].into_iter().find_map(|(s, far)| tail.strip_prefix(s).map(|b| (far, b)))?;
    (bound.replace(' ', "") == eps.replace(' ', "")).then(|| Claim { mode: 'P', text: after[1..close].to_string(), aim: None, far: Some((value, far)) })
}

pub(super) fn read(t: &str, sheet: &Sheet) -> Told {
    let c = claim(t)?;
    if !sheet.others.iter().any(|l| l.contains('∼')) {
        return None;
    }
    let mut tree = Tree::default();
    let own = tree.side(&c.text)?;
    let aim = match &c.aim {
        None => None,
        Some(('d', a)) => {
            let (name, args) = crate::views::random_law(a)?;
            if name != "N" {
                return None;
            }
            Some(Aim::Normal(tree.side(&args[0])?, tree.side(&args[1])?))
        }
        Some((_, a)) => Some(Aim::Value(tree.side(a)?)),
    };
    let mut links = vec![(own.clone(), Rel::Eq, own)];
    match &aim {
        Some(Aim::Value(v)) => links.push((v.clone(), Rel::Eq, v.clone())),
        Some(Aim::Normal(a, b)) => links.extend([(a.clone(), Rel::Eq, a.clone()), (b.clone(), Rel::Eq, b.clone())]),
        None => {}
    }
    let (q, used): (Question, _) = Reading { sheet, own: [t, t], tree, links, conditions: Conditions::default() }.question()?;
    let count = q.sample.as_ref()?.count.clone();
    // 数だけの母数は、今までの道で（図も描く）
    if q.unread || q.laws.is_empty() || !q.constants.iter().any(|n| *n != count) {
        return None;
    }
    let page = q.page(false)?;
    let none = BTreeSet::new();
    let f = page.value(&q.links[0].0)?;
    let mean = page.mean(&f, &none)?;
    let var = page.cov(&f, &f, &Default::default())?;
    let (m, v) = match (limit(&page, &mean, &count)?, limit(&page, &var, &count)?) {
        (Limit::At(m), Limit::At(v)) => (m, v),
        // 平均が限りなく離れ、分散がその 2 乗に比べて小さければ、どこにも近づかない
        (Limit::Endless, _) => {
            let far = settings(&page, &|at| {
                let mut big = at.clone();
                big.insert(count.clone(), 1e10);
                let value = |f: &Frac| page.number(f, &|n| big.get(n).copied());
                let (m, v) = (value(&mean)?, value(&var)?);
                let mut at = at.clone();
                at.remove(&count);
                (m.abs() > 1e3 && v / (m * m) < 1e-3).then(|| with(&at))
            })?;
            return Some((format!("成り立たない（偽）。反例: {far}とき、左の量の平均の大きさは限りなく大きくなり、標準偏差はそれより小さいので、どの値・どの分布にも近づきません"), used));
        }
        _ => return None,
    };
    let steady = page.tidy(&v.0)?.is_zero();
    let free: Vec<String> = q.constants.iter().filter(|n| **n != count).map(|n| crate::expand::screen_name(n)).collect();
    let who = format!("母数の範囲の、どの {} でも", free.join("、"));
    // 違う値になる母数
    let apart = |a: &Frac, b: &Frac| settings(&page, &|at| {
        let value = |f: &Frac| page.number(f, &|n| at.get(n).copied());
        let (x, y) = (value(a)?, value(b)?);
        let mut at = at.clone();
        at.remove(&count);
        (holds(x, Rel::Eq, y) == Some(false)).then(|| (with(&at), x, y))
    });
    let zero = Frac::of(Poly::num(Rat::ZERO));
    let truth = |why: &str| Some((format!("成り立つ（真）。{who}（{why}）"), used.clone()));
    if let Some((value, far)) = c.far {
        if !steady {
            return None;
        }
        if page.same(&m, &zero) == Some(true) {
            let limit = if far { 0.0 } else { 1.0 };
            return if value == limit {
                truth("量の平均は 0 に、分散は 0 に近づくので、チェビシェフの不等式から（大数の法則）")
            } else {
                Some((format!("成り立たない（偽）。大数の法則から、この確率の極限は {} です", shown(limit)), used))
            };
        }
        let (at, x, _) = apart(&m, &zero)?;
        // 0 でない m では、ε < |m| で確率が 1 に近づく
        let limit = if far { 1.0 } else { 0.0 };
        return (value != limit).then(|| (format!("成り立たない（偽）。反例: {at}とき、絶対値の中の量は {} に確率収束するので、それより小さい ε では確率の極限は {} です", shown(x), shown(limit)), used));
    }
    match aim? {
        Aim::Value(_) => {
            let a = page.value(&q.links[1].0)?;
            if !steady {
                return None;
            }
            if page.same(&m, &a) == Some(true) {
                // 概収束は、標本平均の形（和の係数 × n が有限の数に近づく）だけ
                if c.mode == 'A' {
                    let s = page.total(1)?;
                    let name = s.letters().first()?.clone();
                    let linear = f.0 .0.keys().all(|k| k.get(&name).copied().unwrap_or(0) <= 1) && !f.1.letters().contains(&name);
                    let slope = Frac(Poly(f.0 .0.iter().filter(|(k, _)| k.contains_key(&name)).map(|(k, c)| { let mut k = k.clone(); k.remove(&name); (k, c.clone()) }).collect_tree()), f.1.clone());
                    let scaled = slope.mul(&Frac::of(Poly::var(&count)))?;
                    return (linear && matches!(limit(&page, &scaled, &count)?, Limit::At(_))).then(|| truth("大数の強法則")).flatten();
                }
                return truth("平均が右辺に、分散が 0 に近づくので、チェビシェフの不等式から（大数の法則）");
            }
            let (at, x, y) = apart(&m, &a)?;
            Some((format!("成り立たない（偽）。反例: {at}とき、左の量は {} に確率収束し、右辺は {}（大数の法則）", shown(x), shown(y)), used))
        }
        Aim::Normal(..) => {
            let (a, b) = (page.value(&q.links[1].0)?, page.value(&q.links[2].0)?);
            // 標本の和の 1 次式だけ
            let linear = f.0 .0.keys().all(|k| k.iter().all(|(n, e)| match page.atom(n) { Some(Atom::Power(p)) => p == 1 && *e == 1, _ => true }));
            if steady || !linear || page.sample.as_ref().is_none_or(|s| page.random.get(&s.letter).is_none_or(|r| *r == Range::Natural)) {
                return None;
            }
            if page.same(&m, &a) == Some(true) && page.same(&v, &b) == Some(true) {
                return truth("左の量の平均と分散の極限が右と同じ。中心極限定理から");
            }
            let (what, (at, x, y)) = match apart(&m, &a) {
                Some(f) => ("平均", f),
                None => ("分散", apart(&v, &b)?),
            };
            Some((format!("成り立たない（偽）。反例: {at}とき、左の量の{what}は {} に近づき、右の分布の{what}は {}（中心極限定理）", shown(x), shown(y)), used))
        }
    }
}
