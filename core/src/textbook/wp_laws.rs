//! ワイエルシュトラスの $\wp$・$\zeta$・$\sigma$ の、格子を数で決めない等式: $(\wp')^2=4\wp^3-g_2\wp-g_3$・加法公式・2 倍の公式・周期・
//! $e_i=\wp(\frac{\omega_i}2)$・$\zeta'=-\wp$・$\wp(z)-\wp(w)=-\frac{\sigma(z+w)\sigma(z-w)}{\sigma(z)^2\sigma(w)^2}$。
//!
//! $(\wp(z),\wp'(z))$ を曲線 $y^2=4x^3-g_2x-g_3$ の点とし、引数の和を点の和に直す（[`super::function_fields`] の標準の形で比べる）。
//! 格子を数で決めた一覧（$\Lambda=\mathbb Z+i\mathbb Z$）では、どの格子でも成り立つ等式だけを「真」と答え、ほかは今までの道（`complex_rows/elliptic.rs`）に渡す

use super::chance::poly::{Frac, Key, Poly};
use super::function_fields::{after, eval, settled, imaginary, linear, neat, num, slope, var, Laws, Rule};
use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::exact::num::{as_int, Rat};
use std::collections::BTreeMap;

/// 関数 1 つ
struct Use {
    which: char,
    primes: u8,
    argument: String,
}

/// 曲線の点と、$\zeta$ の値（周期を足すと、点は同じで $\zeta$ だけずれる）
#[derive(Clone)]
struct Point {
    /// 0（無限遠点）なら None
    at: Option<(Frac, Frac)>,
    zeta: Frac,
}

struct Weierstrass {
    uses: Vec<Use>,
    parts: BTreeMap<String, i64>,
    /// $g_2,g_3$ を $e_1,e_2$ で書く（$e_i$ か半周期がある）
    halves: bool,
    /// $\omega_j$ が半周期
    half_names: bool,
    named: BTreeMap<String, String>,
}

/// 引数の文字か（$\omega_1$ などは周期）
fn plain(n: &str) -> bool {
    n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) && !matches!(n, "e" | "i") || matches!(n, "alpha" | "beta" | "xi" | "eta" | "tau")
}

/// 周期の番号。番号の無い $\omega$ は 0
fn period(n: &str) -> Option<usize> {
    let r = n.strip_prefix("omega")?;
    match r.trim_start_matches('_').trim_matches(['(', ')']) {
        "" => Some(0),
        "1" => Some(1),
        "2" => Some(2),
        "3" => Some(3),
        _ => None,
    }
}

fn root(n: usize) -> Frac {
    match n {
        1 => var("e1"),
        2 => var("e2"),
        _ => var("e1").add(&var("e2")).map_or_else(|| num(0), |f| f.neg()),
    }
}

impl Weierstrass {
    fn invariant(&self, k: u8) -> Frac {
        if !self.halves {
            return var(if k == 2 { "g2" } else { "g3" });
        }
        let (a, b) = (Poly::var("e1"), Poly::var("e2"));
        let four = Rat::from(4);
        let p = if k == 2 {
            a.mul(&a).and_then(|p| Some(p.add(&a.mul(&b)?).add(&b.mul(&b)?)))
        } else {
            a.mul(&b).and_then(|p| p.mul(&a.add(&b))).map(|p| p.scale(&-Rat::ONE))
        };
        Frac::of(p.unwrap_or_else(|| Poly::num(Rat::ZERO)).scale(&four))
    }

    /// $6x^2-\frac{g_2}2$
    fn second(&self, x: &Frac) -> Option<Frac> {
        let half = Frac::of(Poly::num(Rat::from_parts(1.into(), 2u8.into())));
        num(6).mul(&x.mul(x)?)?.sub(&self.invariant(2).mul(&half)?)
    }

    fn sum(&self, a: &Point, b: &Point, rules: &[Rule]) -> Option<Point> {
        let zeta = a.zeta.add(&b.zeta)?;
        let (Some((x, y)), Some((u, v))) = (&a.at, &b.at) else { return Some(Point { at: a.at.clone().or_else(|| b.at.clone()), zeta: neat(&zeta, rules)? }) };
        let run = neat(&x.sub(u)?, rules)?;
        let by = if run.0.is_zero() {
            if neat(&y.add(v)?, rules)?.0.is_zero() {
                return Some(Point { at: None, zeta: neat(&zeta, rules)? });
            }
            self.second(x)?.div(y)?
        } else {
            y.sub(v)?.div(&run)?
        };
        let by = neat(&by, rules)?;
        let part = |d: u8| Frac::of(Poly::num(Rat::from_parts(1.into(), d.into())));
        let w = neat(&by.mul(&by)?.mul(&part(4))?.sub(x)?.sub(u)?, rules)?;
        let t = neat(&by.mul(&x.sub(&w)?)?.sub(y)?, rules)?;
        Some(Point { at: Some((w, t)), zeta: neat(&zeta.add(&by.mul(&part(2))?)?, rules)? })
    }

    fn at(&self, text: &str, rules: &[Rule]) -> Option<Point> {
        let e = crate::parser::parse(text).ok()?;
        let mut parts = linear(&e, &|n, p| p == 0 && (plain(n) || period(n).is_some()))?;
        // 文字を先に、周期を後に（半周期どうしを先に足すと、途中で 0 になりやすい）
        parts.sort_by_key(|p| period(&p.0).is_some());
        let mut out = Point { at: None, zeta: num(0) };
        for (n, i, c) in parts {
            if i {
                return None;
            }
            if let Some(j) = period(&n) {
                // 半周期の何倍か
                let k = as_int(&if self.half_names { c } else { c * Rat::from(2) })?;
                let k = i64::try_from(k).ok()?;
                if j == 0 && k % 2 != 0 {
                    return None;
                }
                let step = var(&format!("h{j}")).mul(&num(k))?;
                let point = Point { at: (k % 2 != 0).then(|| (root(j), num(0))), zeta: step };
                out = self.sum(&out, &point, rules)?;
                continue;
            }
            let d = self.parts.get(&n).copied().unwrap_or(1);
            let k = i64::try_from(as_int(&(c * Rat::from(d)))?).ok().filter(|k| k.abs() <= 6)?;
            let sign = num(k.signum());
            let base = Point { at: Some((var(&format!("#p.{n}")), var(&format!("#q.{n}")).mul(&sign)?)), zeta: var(&format!("#z.{n}")).mul(&sign)? };
            for _ in 0..k.abs() {
                out = self.sum(&out, &base, rules)?;
            }
        }
        Some(out)
    }

    /// $\sigma$ の引数: 1 文字の倍数か、2 つの文字の和と差。符号と、置いた文字
    fn sigma(&self, text: &str) -> Option<Frac> {
        let e = crate::parser::parse(text).ok()?;
        let parts = linear(&e, &|n, p| p == 0 && plain(n))?;
        let whole = |c: &Rat, n: &str| i64::try_from(as_int(&(c.clone() * Rat::from(self.parts.get(n).copied().unwrap_or(1))))?).ok();
        match parts.as_slice() {
            [] => Some(num(0)),
            [(n, false, c)] => {
                let s = var(&format!("#s.{n}"));
                Some(match whole(c, n)? {
                    0 => num(0),
                    1 => s,
                    -1 => s.neg(),
                    // σ(2z) = −℘′(z)σ(z)⁴
                    k @ (2 | -2) => var(&format!("#q.{n}")).mul(&s.pow(4)?)?.mul(&num(-k.signum()))?,
                    _ => return None,
                })
            }
            [(a, false, c), (b, false, d)] => {
                let (c, d) = (whole(c, a)?, whole(d, b)?);
                (c.abs() == 1 && d.abs() == 1).then_some(())?;
                let s = var(&format!("#t{}.{a}.{b}", if c == d { '+' } else { '-' }));
                Some(if c == 1 { s } else { s.neg() })
            }
            _ => None,
        }
    }

    /// 文字 1 つずつの関数の、関係と微分
    fn letters(&self) -> Vec<&String> {
        self.parts.keys().collect()
    }
}

impl Laws for Weierstrass {
    fn rules(&self) -> Vec<Rule> {
        let mut out = vec![imaginary()];
        for n in self.parts.keys() {
            let p = Poly::var(&format!("#p.{n}"));
            let cube = p.mul(&p).and_then(|q| q.mul(&p)).map(|q| q.scale(&Rat::from(4)));
            let line = self.invariant(2).0.mul(&p);
            if let (Some(c), Some(l)) = (cube, line) {
                out.push((Key::from([(format!("#q.{n}"), 2)]), c.sub(&l).sub(&self.invariant(3).0)));
            }
        }
        // σ(z+w)σ(z−w) = −(℘(z)−℘(w)) σ(z)²σ(w)²
        let all = self.letters();
        for a in &all {
            for b in all.iter().filter(|b| *b > a) {
                let gap = Poly::var(&format!("#p.{b}")).sub(&Poly::var(&format!("#p.{a}")));
                let both = Poly(BTreeMap::from([(Key::from([(format!("#s.{a}"), 2), (format!("#s.{b}"), 2)]), Rat::ONE)]));
                out.extend(gap.mul(&both).map(|p| (Key::from([(format!("#t+.{a}.{b}"), 1), (format!("#t-.{a}.{b}"), 1)]), p)));
            }
        }
        out
    }

    fn leaf(&self, name: &str, primes: u8) -> Option<Frac> {
        let rules = self.rules();
        if let Some(k) = name.strip_prefix("wf").and_then(|k| k.parse::<usize>().ok()).filter(|_| primes == 0) {
            let u = self.uses.get(k)?;
            if u.which == 's' {
                let f = self.sigma(&u.argument)?;
                return self.derived(f, u, &rules);
            }
            let point = self.at(&u.argument, &rules)?;
            let (f, skip) = match (u.which, u.primes) {
                ('p', 0) => (point.at?.0, 0),
                ('p', k) => (point.at?.1, k - 1),
                // ζ は格子の点で値が無い
                (_, 0) => (point.at.as_ref().map(|_| point.zeta)?, 0),
                (_, k) => (point.at?.0.neg(), k - 1),
            };
            return self.derived(f, &Use { which: u.which, primes: skip, argument: u.argument.clone() }, &rules);
        }
        if let Some(t) = self.named.get(name) {
            let mut f = eval(&crate::parser::parse(t).ok()?, self, &rules)?;
            let by = self.parts.keys().next().filter(|_| self.parts.len() == 1 || primes == 0)?;
            for _ in 0..primes {
                f = neat(&slope(&f, by, self)?, &rules)?;
            }
            return Some(f);
        }
        if primes > 0 {
            return None;
        }
        match name {
            "g2" => Some(self.invariant(2)),
            "g3" => Some(self.invariant(3)),
            "e1" => Some(root(1)),
            "e2" => Some(root(2)),
            "e3" => Some(root(3)),
            "eta1" | "eta2" => {
                let h = var(&format!("h{}", &name[3..]));
                if self.half_names { Some(h) } else { h.mul(&num(2)) }
            }
            n => plain(n).then(|| var(n)),
        }
    }

    fn slope(&self, of: &str, by: &str) -> Option<Frac> {
        let Some((w, n)) = of.strip_prefix('#').and_then(|r| r.split_once('.')) else { return Some(num(i64::from(of == by))) };
        if w.starts_with('t') {
            return None;
        }
        if n != by {
            return Some(num(0));
        }
        let own = |w: &str| var(&format!("#{w}.{n}"));
        let d = Frac::of(Poly::num(Rat::ONE / Rat::from(self.parts.get(n).copied().unwrap_or(1))));
        d.mul(&match w {
            "p" => own("q"),
            "q" => self.second(&own("p"))?,
            "z" => own("p").neg(),
            _ => own("s").mul(&own("z"))?,
        })
    }

    fn series(&self, of: &str, by: &str) -> Option<Frac> {
        let (w, n) = of.strip_prefix('#')?.split_once('.')?;
        if n != by || w.starts_with('t') {
            return None;
        }
        let v = var(by).mul(&Frac::of(Poly::num(Rat::ONE / Rat::from(self.parts.get(n).copied().unwrap_or(1)))))?;
        let rest = |k: u32| var(&format!("#r{of}")).mul(&v.pow(k)?);
        let over = |a: i64, b: i64| Frac::of(Poly::num(Rat::from(a) / Rat::from(b)));
        let (g2, v2) = (self.invariant(2), v.mul(&v)?);
        match w {
            "p" => num(1).div(&v2)?.add(&g2.mul(&v2)?.mul(&over(1, 20))?)?.add(&rest(4)?),
            "q" => num(-2).div(&v2.mul(&v)?)?.add(&g2.mul(&v)?.mul(&over(1, 10))?)?.add(&rest(3)?),
            "z" => num(1).div(&v)?.sub(&g2.mul(&v2.mul(&v)?)?.mul(&over(1, 60))?)?.add(&rest(5)?),
            _ => v.add(&rest(5)?),
        }
    }

    fn root(&self, _: &Frac) -> Option<Frac> {
        None
    }
}

impl Weierstrass {
    /// 引数での `u.primes` 階の微分
    fn derived(&self, f: Frac, u: &Use, rules: &[Rule]) -> Option<Frac> {
        if u.primes == 0 {
            return Some(f);
        }
        let e = crate::parser::parse(&u.argument).ok()?;
        let (n, i, c) = linear(&e, &|n, p| p == 0 && (plain(n) || period(n).is_some()))?.into_iter().find(|p| period(&p.0).is_none())?;
        let mut f = f;
        for _ in 0..u.primes {
            f = neat(&slope(&f, &n, self)?.div(&Frac::of(Poly::num(c.clone())))?, rules)?;
        }
        (!i).then_some(f)
    }
}

/// 格子の書き添え（$\wp(z;\Lambda)$・$\wp(z;g_2,g_3)$・$\wp(z\mid\omega_1,\omega_2)$）か
fn lattice_words(t: &str) -> bool {
    let t: String = t.chars().filter(|c| !c.is_whitespace()).collect();
    matches!(t.as_str(), "{Lambda}" | "Lambda" | "L" | "g_2,g_3" | "{omega}_1,{omega}_2" | "tau" | "{tau}")
}

/// 関数を、置いた名前 `{wf0}` に
fn placed(t: &str, uses: &mut Vec<Use>, others: bool, variable: &str) -> Option<String> {
    let (mut out, mut at) = (String::new(), 0);
    let heads: &[(&str, char)] = if others { &[("{wp}", 'p'), ("zeta", 'z'), ("{zeta}", 'z'), ("sigma", 's'), ("{sigma}", 's')] } else { &[("{wp}", 'p')] };
    while at < t.len() {
        let rest = &t[at..];
        let head = heads.iter().find(|(h, _)| rest.starts_with(*h)).filter(|_| !t[..at].ends_with(|c: char| c.is_ascii_alphabetic() || c == '{' || c == '@'));
        let Some((head, which)) = head else {
            let c = rest.chars().next()?;
            out.push(c);
            at += c.len_utf8();
            continue;
        };
        let mut rest = rest[head.len()..].trim_start();
        // ℘_Λ
        if let Some(r) = rest.strip_prefix('_') {
            let end = if r.starts_with(['(', '{']) { crate::views::set_of_sets::matching(r)? } else { return None };
            let inner = r[..=end].trim_matches(['(', ')']).trim();
            lattice_words(inner).then_some(())?;
            rest = r[end + 1..].trim_start();
        }
        let (mut primes, mut power, inside, mut left) = after(rest, false)?;
        // ℘(z;g_2,g_3)'^2 も
        if inside.is_some() && power.is_empty() {
            while let Some(r) = left.strip_prefix('\'') {
                primes += 1;
                left = r;
            }
            if let (true, Some(r)) = (primes > 0, left.strip_prefix('^')) {
                let end = crate::views::set_of_sets::matching(r)?;
                power = format!("^{}", &r[..=end]);
                left = &r[end + 1..];
            }
        }
        let inside = match inside {
            Some(i) => i,
            None if *which == 'p' || primes > 0 => variable.to_string(),
            None => return None,
        };
        let argument = match crate::views::set_of_sets::split(&inside, |c| c == ';' || c == '∣')[..] {
            [a] => match a.split_once(',') {
                None => a.trim().to_string(),
                Some((a, w)) if lattice_words(w) => a.trim().to_string(),
                _ => return None,
            },
            [a, w] if lattice_words(w) => a.trim().to_string(),
            _ => return None,
        };
        let k = uses.iter().position(|u| u.which == *which && u.primes == primes && u.argument == argument).unwrap_or_else(|| {
            uses.push(Use { which: *which, primes, argument, });
            uses.len() - 1
        });
        out += &format!("({{wf{k}}}){power}");
        at = t.len() - left.len();
    }
    Some(out)
}

/// 一覧の、格子の行の右辺
fn lattice(sheet: &Sheet) -> Option<String> {
    sheet.lines.iter().find_map(|l| {
        let (h, r) = l.split_once('=')?;
        (matches!(h.trim(), "{Lambda}" | "Lambda" | "L") && r.contains('ℤ')).then(|| r.chars().filter(|c| !c.is_whitespace()).collect())
    })
}

/// $\wp$ の定義の行（右辺が格子の上の和）か
fn defines(l: &str) -> bool {
    l.split_once('=').is_some_and(|(h, r)| h.trim_start().starts_with("{wp}") && r.contains("@sumset(") && !r.contains("{wp}"))
}

/// 「℘ は偶関数」「℘' は奇関数」の文
fn parity(t: &str) -> Option<String> {
    let (f, w) = t.split_once('は')?;
    let f: String = f.chars().filter(|c| !c.is_whitespace()).collect();
    let f = f.strip_suffix("(z)").unwrap_or(&f);
    let primes = f.strip_prefix("{wp}")?;
    primes.chars().all(|c| c == '\'').then_some(())?;
    match w.trim() {
        "偶関数" => Some(format!("{f}(-z)={f}(z)")),
        "奇関数" => Some(format!("{f}(-z)=-{f}(z)")),
        _ => None,
    }
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let words = parity(line.trim());
    let t = words.as_deref().unwrap_or(line.trim());
    let roots = |l: &str| ["e_1", "e_2", "e_3"].iter().filter(|e| l.contains(**e)).count();
    let values = sheet.lines.iter().any(|l| l.trim() != t && l.trim_start().starts_with("e_") && l.contains("{wp}"));
    let curve = (t.contains("g_2") || t.contains("g_3") || roots(t) > 0) && !named(t, sheet).is_empty();
    if !t.contains('=') || !(t.contains("{wp}") || t.contains("sigma") && t.contains("zeta") || values && roots(t) > 0 || curve) || defines(t) {
        return Ok(None);
    }
    told(t, sheet, notes).transpose()
}

/// 名前を決めた行 $x=\wp(z)$・$y=\wp'(z)$ のうち、行が使うもの
fn named(t: &str, sheet: &Sheet) -> Vec<(String, String)> {
    sheet.lines.iter().filter(|l| l.trim() != t).filter_map(|l| {
        let (h, r) = l.split_once('=')?;
        let h = h.trim();
        (h.len() == 1 && h.starts_with(|c: char| c.is_ascii_lowercase()) && r.contains("{wp}") && !r.contains(['=', '∈', '@']) && crate::generic::uses(t, h)).then(|| (h.to_string(), r.trim().to_string()))
    }).collect()
}

fn told(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<Result<String, String>> {
    if t.contains(['⇒', '⇔', '∧', '∨', '≠', '<', '>', '≤', '≥', '⟦', '[']) {
        return None;
    }
    // e_1=℘(ω_1/2) は、名前を決める行
    if t.split_once('=').is_some_and(|(h, r)| h.trim().len() <= 3 && h.trim().starts_with(|c: char| c.is_ascii_alphabetic()) && r.contains("{wp}") && !h.contains("g_")) {
        return None;
    }
    // ℘ を、格子の上の和でない式で決めた一覧（冪集合も）は読まない
    if sheet.lines.iter().any(|l| l.trim() != t && l.trim_start().starts_with("{wp}") && l.split_once('=').is_some_and(|(h, r)| !r.contains("{wp}") && !r.contains("@sumset(") && crate::parser::definition_head(l).is_some() && !h.contains('\''))) {
        return None;
    }
    let mut body = t;
    while body.starts_with("@forall(") {
        let end = crate::views::set_of_sets::matching(&body[7..])?;
        body = body[7 + end + 1..].trim_start();
    }
    // 書き添えた ω∈Λ
    let spaced: String = body.chars().filter(|c| !c.is_whitespace()).collect();
    let mut body = body.to_string();
    if spaced.ends_with(",{omega}∈{Lambda}") {
        body.truncate(body.rfind(',')?);
    }
    if body.contains(['∈', '∀', '∃', '⦃', '∅', '⊆']) {
        return None;
    }
    let own = lattice(sheet);
    // 格子を数で決めた一覧
    let known = own.as_ref().is_some_and(|l| !l.contains("omega"));
    // 2ω を基本の周期とする書き方か
    let wide = |l: &str| {
        let l: String = l.chars().filter(|c| !c.is_whitespace()).collect();
        l.contains("2{omega}_1") || l.contains("2{omega}_2") || l.contains("{wp}({omega}_1)") || l.contains("{wp}({omega}_2)") || l.contains("2m{omega}") || l.contains("2ℤ{omega}")
    };
    let half_names = own.as_deref().map_or_else(|| sheet.lines.iter().any(|l| wide(l)) || wide(t), wide);
    let mut uses = Vec::new();
    let others = t.contains("{wp}") || t.contains("sigma") && t.contains("zeta");
    let variable = if body.contains("@diff(u)") || body.contains("(u)") && !body.contains("(z)") { "u" } else { "z" };
    let text = placed(&body, &mut uses, others, variable)?;
    let mut kept = BTreeMap::new();
    for (n, r) in named(t, sheet) {
        kept.insert(n.clone(), placed(&r, &mut uses, true, variable)?);
        crate::derivatives::use_name(&n);
    }
    let halves = body.contains("e_1") || body.contains("e_2") || body.contains("e_3") || uses.iter().any(|u| u.argument.contains("omega"));
    let mut laws = Weierstrass { uses, parts: BTreeMap::new(), halves, half_names, named: kept };
    // g_2・e_1 の番号つきの文字の、読んだ名前
    for u in &laws.uses {
        let e = crate::parser::parse(&u.argument).ok()?;
        for (n, _, c) in linear(&e, &|n, p| p == 0 && (plain(n) || period(n).is_some()))? {
            if period(&n).is_some() {
                continue;
            }
            let d = i64::try_from(crate::exact::num::Int::from(c.denominator().clone())).ok().filter(|d| *d <= 4)?;
            let e = laws.parts.entry(n).or_insert(1);
            *e = *e / crate::groups::table::gcd(*e, d) * d;
        }
    }
    let truth = match settled(&text, &laws) {
        Ok(v) => v?,
        Err(e) => return Some(Err(e)),
    };
    let fixed = known || ["g2", "g3", "g_2", "g_3", "z", "w"].iter().any(|n| sheet.params.contains_key(*n));
    if !truth && fixed {
        return None;
    }
    let scan = crate::generic::Scan::new(&text)?;
    let loose = scan.names().into_iter().any(|n| !n.starts_with("wf") && !matches!(n.as_str(), "g2" | "g3" | "e1" | "e2" | "e3" | "eta1" | "eta2") && !laws.parts.contains_key(&n) && !laws.named.contains_key(&n));
    if !truth && loose {
        return None;
    }
    let periods = laws.uses.iter().any(|u| u.argument.contains("omega"));
    notes.push(format!(
        "℘ は、格子 Λ のワイエルシュトラスの ℘ 関数（g₂ = 60Σω⁻⁴・g₃ = 140Σω⁻⁶）と読みました{}{}",
        if periods { if half_names { "。基本の周期は 2ω₁・2ω₂" } else { "。基本の周期は ω₁・ω₂" } } else { "" },
        if others && laws.uses.iter().any(|u| u.which != 'p') { "。ζ・σ は、ζ′ = −℘・σ′/σ = ζ の関数です" } else { "" }
    ));
    let how = "(℘, ℘′) を曲線 y² = 4x³ − g₂x − g₃ の点とみて、両辺を同じ形に直しました";
    let kind = if truth { format!("成り立つ（真）。{how}") } else { format!("一般には成り立たない（偽）。{how}が、等しくなりません") };
    Some(Ok(answer(Answer { kind, latex: String::new() })))
}
