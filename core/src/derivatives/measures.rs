//! 密度（ラドン–ニコディム微分）の書き方のうち、密度の式そのものを計算するもの。真偽と図の本体は [`crate::views`] の測度の段と [`crate::textbook`] の `densities`。
//!
//! | 行 | 読み |
//! |---|---|
//! | $d\nu=3t^2\,dt$・$\nu(E)=\int_E3t^2\,dt$ | 数直線の測度なので、積む文字を $x$ にそろえる（[`letters`]） |
//! | $\frac{d\nu}{dx}=2x$・$\nu'(x)=2x$（$\nu$ は決めた測度） | 長さに対する密度 |
//! | $\forall A,\ \nu(A)=\int_Af\,d\mu$ | 密度の等式 $\frac{d\nu}{d\mu}=f$ |
//! | $\frac{d\nu}{d\lambda}=\frac{d\nu}{d\mu}\frac{d\mu}{d\lambda}$・$\forall x$ の等式・$\frac{dP_Y}{dP_X}(x)$ | どちらも長さに対する密度の式があれば、その比（[`ratios`]） |
//! | $\nu((x-r,x+r))$・$\nu([0,a])$（端に動く文字） | 密度の積分と、区間に入る点の重み（[`intervals`]） |
//!
//! 密度の比に直すのは、両方が点の重みの無い測度で、下の密度が「0 になるのが長さ 0 の所だけ」と分かる式（[`super::distribution::entire`]）のときだけ。
//! ほかは、今までの道に任せる

use std::collections::BTreeSet;

use super::calc::{fused, Calc};
use super::distribution::entire;
use super::{answer, formula, taken, with_definitions, Answer};
use crate::exact::term::{add, div, mul, sub, Term};
use crate::generic::Scan;
use crate::parser::{Rel, Tok};
use crate::textbook::{Read, Sheet};
use crate::views::{unwritten, written};

fn var(s: &Scan, k: usize) -> Option<&str> {
    if let Some(Tok::Var(v)) = s.tok(k) { Some(v) } else { None }
}

/// 文の中の文字 `from` を `to` に
fn renamed(text: &str, from: &str, to: &str) -> String {
    let Some(s) = Scan::new(text) else { return text.into() };
    let (mut out, mut at) = (String::new(), 0);
    for k in s.uses(from).collect::<Vec<_>>() {
        out.push_str(&s.chars(at, s.start(k)));
        out.push_str(&format!(" {} ", written(to)));
        at = s.end(k);
    }
    (out + &s.chars(at, s.len())).trim().to_string()
}

/// 測度を決める行 1 つ
struct Given {
    name: String,
    /// 密度の式と、その文字
    body: String,
    letter: Letter,
}

enum Letter {
    /// `dx`・`dt`
    One(String),
    /// `dμ`
    By(String),
    /// 平面の `dA`
    Plane,
}

/// `d nu =3t^(2) dt`・`nu (E)= @intset((x,y),(x,y)∈E; {d_t})(3t^(2))`
fn given(line: &str) -> Option<Given> {
    let (head, right) = line.split_once('=').filter(|(_, r)| !r.contains('='))?;
    let h = Scan::new(head)?;
    if var(&h, 0) == Some("d") && h.len_tokens() == 2 {
        let name = var(&h, 1)?.to_string();
        let s = Scan::new(right)?;
        let n = s.len_tokens();
        (n >= 2 && var(&s, n - 2) == Some("d")).then_some(())?;
        let v = var(&s, n - 1)?.to_string();
        let body = s.chars(0, s.start(n - 2)).trim().to_string();
        // dη = 2u du∧dv・dg = e^v du+… は微分形式、dν = dF（F は関数）は増分の測度
        let single = !body.contains(['∧', '⊗']) && !(0..n - 2).any(|k| var(&s, k) == Some("d"));
        let body = if body.is_empty() { "1".into() } else { body };
        let letter = if matches!(v.as_str(), "x" | "t" | "s" | "u" | "y") { Letter::One(v) } else if v.chars().count() > 1 { Letter::By(v) } else { return None };
        return (single && name.chars().count() > 1).then_some(Given { name, body, letter });
    }
    (h.len_tokens() == 4 && h.tok(1) == Some(&Tok::LParen) && var(&h, 2)?.chars().next()?.is_uppercase()).then_some(())?;
    let set = var(&h, 2)?.to_string();
    let rest = right.trim().strip_prefix(&format!("@intset((x,y),(x,y)∈{}; {{d_", written(&set)))?;
    let (v, rest) = rest.split_once("})")?;
    let s = Scan::new(rest)?;
    (s.tok(0) == Some(&Tok::LParen) && s.close(0) == Some(s.len_tokens() - 1)).then_some(())?;
    let letter = match v {
        "A" => Letter::Plane,
        "x" | "t" | "s" | "u" | "y" => Letter::One(v.into()),
        _ => return None,
    };
    Some(Given { name: var(&h, 0)?.to_string(), body: rest.trim().to_string(), letter })
}

fn defining<'a>(sheet: &'a Sheet, name: &'a str) -> impl Iterator<Item = Given> + 'a {
    sheet.lines.iter().filter_map(|l| given(l)).filter(move |g| g.name == name)
}

/// 行が決めた測度か（値の決まった数・関数でなく）
fn is_measure(sheet: &Sheet, name: &str) -> bool {
    !sheet.params.contains_key(name) && defining(sheet, name).next().is_some()
}

/// 書き方をそろえる段（定義の行にも掛ける）
pub(crate) fn letters(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains(['d', '\'', '∀']) && !line.contains("@") {
        return Ok(None);
    }
    // 定義: 積む文字を x に
    if let Some(g) = given(line) {
        // 密度を使う行がある
        let used = |t: &str| sheet.lines.iter().filter(|l| l.trim() != line.trim()).filter_map(|l| Scan::new(l)).any(|s| (0..s.len_tokens()).any(|k| var(&s, k) == Some(t) && k > 0 && (var(&s, k - 1) == Some("d") || k > 1 && matches!(s.tok(k - 2), Some(Tok::Op(o)) if o == "rnd"))));
        let first = sheet.lines.iter().find(|l| given(l).is_some_and(|o| o.name == g.name)).is_some_and(|l| l.trim() == line.trim());
        if let Letter::One(v) = &g.letter {
            let named = matches!(g.name.as_str(), "mu" | "nu");
            let set = !line.trim_start().starts_with("d ");
            let turned = v != "x" && !crate::generic::uses(&g.body, "x") && !sheet.params.contains_key(v);
            let own = written(&g.name);
            // dη=… の η を、ほかの行が形式・関数と決めていれば、測度の定義でない
            let otherwise = sheet.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, _)| Scan::new(h).is_some_and(|h| var(&h, 0) == Some(g.name.as_str())))) && !set;
            if first && !otherwise && (turned || set && !named && v == "x" && used(&g.name)) && (turned || v == "x") {
                let body = if turned { renamed(&g.body, v, "x") } else { g.body.clone() };
                // 1 文字の名前 m(A) は、集合の関数の形のまま
                if set && g.name.chars().count() == 1 {
                    let head = line.split('=').next().unwrap_or_default().trim_end();
                    let a = head.rsplit('(').next().unwrap_or_default().trim_end_matches(')');
                    return Ok(turned.then(|| format!("{head}= @intset((x,y),(x,y)∈{a}; {{d_x}})({body})")));
                }
                return Ok(Some(format!("d {own} =({body}) dx")));
            }
        }
        if first {
            return Ok(None);
        }
        // ν(A)=… の A が決めた集合で、ν をほかの行が決めていれば、その集合での値の等式
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let n = s.len_tokens();
    // ν(A)=∫_A … +1: ν も A も、ほかの行が決めた名前
    if let (Some(nu), Some(a)) = (var(&s, 0), var(&s, 2)) {
        if s.tok(1) == Some(&Tok::LParen) && s.tok(3) == Some(&Tok::RParen) && s.tok(4) == Some(&Tok::Rel(Rel::Eq)) && line.contains("@rnd(") && is_measure(sheet, nu) {
            let set = sheet.lines.iter().find_map(|l| l.split_once('=').filter(|(h, r)| unwritten(h.trim()) == a && r.trim_start().starts_with(['[', '(', '⦃'])).map(|x| x.1.trim().to_string()));
            if let Some(set) = set {
                return Ok(Some(format!("{} ({set}){}", written(nu), s.from(4))));
            }
        }
    }
    // ∀A ν(A)=∫_A f dμ
    if let Some(t) = everywhere(&s, sheet) {
        notes.push("どの集合でも等しいことを、密度の等式（測度 0 の集合を除く）と読みました".into());
        return Ok(Some(t));
    }
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    while k < n {
        // δ_0({0}) の {0} は、1 点の集合
        let single = || -> Option<(String, usize)> {
            let v = var(&s, k)?;
            let on = v == "lambda" || v.strip_prefix("delta").is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit())) && !taken(sheet, v);
            (on && s.tok(k + 1) == Some(&Tok::LParen) && s.tok(k + 2) == Some(&Tok::Op("fracpart".into()))).then_some(())?;
            let e = s.close(k + 3)?;
            (s.tok(e + 1) == Some(&Tok::RParen)).then(|| (format!("{}(⦃{}⦄)", s.chars(s.start(k), s.end(k)), s.chars(s.end(k + 3), s.start(e))), e + 1))
        };
        // dν/dx・ν'(x)
        let slope = || -> Option<(String, usize)> {
            if s.tok(k) == Some(&Tok::Op("diff".into())) && s.close(k + 1) == Some(k + 3) {
                let (v, nu) = (var(&s, k + 2)?, var(&s, k + 4)?);
                (is_measure(sheet, nu) && matches!(v, "x" | "t") && s.tok(k + 5) != Some(&Tok::LParen)).then_some(())?;
                return Some((format!("@rnd({},{{lambda}},{v})", written(nu)), k + 4));
            }
            let nu = var(&s, k).filter(|v| is_measure(sheet, v) && s.tok(k + 1) == Some(&Tok::Prime) && s.tok(k + 2) == Some(&Tok::LParen))?;
            let e = s.close(k + 2)?;
            Some((format!("@rnd({},{{lambda}},{})", written(nu), s.chars(s.end(k + 2), s.start(e))), e))
        };
        // 「かつ」で並べた等式の中の、1 点の測度 λ({0})=0・δ_0({0})=1 は、その数に
        let point = || -> Option<(String, usize)> {
            let v = var(&s, k).filter(|v| !taken(sheet, v) && line.contains('∧'))?;
            (s.tok(k + 1) == Some(&Tok::LParen)).then_some(())?;
            let set = s.tok(k + 2) == Some(&Tok::Sym('⦃'));
            let (a, e) = if set {
                (matches!(s.tok(k + 4), Some(Tok::Sym('⦄')))).then(|| (s.tok(k + 3), k + 5))?
            } else {
                (s.tok(k + 2) == Some(&Tok::Op("fracpart".into())) && s.close(k + 3) == Some(k + 5)).then(|| (s.tok(k + 4), k + 6))?
            };
            let Some(Tok::Num(a)) = a else { return None };
            (s.tok(e) == Some(&Tok::RParen)).then_some(())?;
            if v == "lambda" {
                return Some(("(0)".into(), e));
            }
            let at: f64 = v.strip_prefix("delta").filter(|d| !d.is_empty())?.parse().ok()?;
            Some((if at == *a { "(1)" } else { "(0)" }.into(), e))
        };
        let Some((text, to)) = point().or_else(single).or_else(slope) else {
            k += 1;
            continue;
        };
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&text);
        from = s.end(to);
        k = to + 1;
    }
    Ok((from > 0).then(|| out + &s.chars(from, s.len())))
}

/// `@forall(A) nu (A)= @lebint(A; mu)(f)` を `@rnd(nu,mu,x)=f` に
fn everywhere(s: &Scan, sheet: &Sheet) -> Option<String> {
    (s.tok(0) == Some(&Tok::Op("forall".into()))).then_some(())?;
    let e = s.close(1)?;
    let a = var(s, 2)?;
    (a.chars().next()?.is_uppercase() && !taken(sheet, a)).then_some(())?;
    let nu = var(s, e + 1).filter(|v| is_measure(sheet, v))?;
    (s.tok(e + 2) == Some(&Tok::LParen) && var(s, e + 3) == Some(a) && s.tok(e + 4) == Some(&Tok::RParen) && s.tok(e + 5) == Some(&Tok::Rel(Rel::Eq))).then_some(())?;
    let k = e + 6;
    (s.tok(k) == Some(&Tok::Op("lebint".into())) && var(s, k + 2) == Some(a) && s.tok(k + 3) == Some(&Tok::Semi)).then_some(())?;
    let to = s.close(k + 1)?;
    let mu = s.chars(s.end(k + 3), s.start(to));
    (!mu.contains(';') && s.tok(to + 1) == Some(&Tok::LParen) && s.close(to + 1) == Some(s.len_tokens() - 1)).then_some(())?;
    Some(format!("@rnd({},{},x)={}", written(nu), mu.trim(), s.from(to + 1)))
}

/// 測度の、長さに対する密度（$x$ の式）と、点の重み
struct Density {
    f: Term,
    points: Vec<(Term, Term)>,
}

struct Eval<'a> {
    sheet: &'a Sheet<'a>,
    calc: Calc<'a>,
}

impl Eval<'_> {
    fn text(&self, t: &str) -> Option<Term> {
        formula::read(t.trim(), &self.calc).ok().filter(|t| !t.has_division_by_zero())
    }

    /// 測度の文（`nu`・`{lambda}`・`P_(X)`）の密度。分からなければ None
    fn density(&self, text: &str, depth: usize) -> Option<Density> {
        let s = Scan::new(text.trim()).filter(|_| depth < 8)?;
        let name = var(&s, 0)?;
        if s.len_tokens() == 5 && name == "P" && s.tok(1) == Some(&Tok::Sub) && !taken(self.sheet, "P") {
            return Some(Density { f: self.normal(var(&s, 3)?)?, points: Vec::new() });
        }
        (s.len_tokens() == 1 && !self.sheet.params.contains_key(name)).then_some(())?;
        if name == "lambda" {
            return (!taken(self.sheet, name)).then(|| Density { f: Term::one(), points: Vec::new() });
        }
        if let Some(g) = defining(self.sheet, name).next() {
            let f = self.text(&g.body)?;
            return match g.letter {
                Letter::One(v) if v == "x" => Some(Density { f, points: Vec::new() }),
                Letter::By(mu) => {
                    let m = self.density(&written(&mu), depth + 1)?;
                    let points = m.points.iter().map(|(p, w)| Some((p.clone(), mul(vec![w.clone(), self.calc.put(&f, "x", p).ok()?])))).collect::<Option<_>>()?;
                    Some(Density { f: mul(vec![f, m.f]), points })
                }
                _ => None,
            };
        }
        // ν = ½λ + ½δ_0・μ = λ
        let right = self.sheet.lines.iter().find_map(|l| l.split_once('=').filter(|(h, r)| unwritten(h.trim()) == name && !r.contains(['=', '[', '⦃'])).map(|x| x.1))?;
        let s = Scan::new(right)?;
        let mut out = Density { f: Term::zero(), points: Vec::new() };
        for (minus, a, b) in super::covariant::terms(&s, 0, s.len_tokens()) {
            let at = (a..b).find(|k| var(&s, *k).is_some_and(|v| v.starts_with("delta") || v == "lambda" || is_measure(self.sheet, v) || self.sheet.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, r)| unwritten(h.trim()) == v && r.contains("{lambda}")))))?;
            let v = var(&s, at)?;
            let c = if at > a { self.text(s.chars(s.start(a), s.end(at - 1)).trim_end_matches(['*', ' ']))? } else { Term::one() };
            let c = if minus { crate::exact::term::neg(c) } else { c };
            if let Some(d) = v.strip_prefix("delta") {
                let p = if d.is_empty() {
                    let e = (s.tok(at + 1) == Some(&Tok::Sub)).then(|| s.close(at + 2)).flatten().filter(|e| e + 1 == b)?;
                    self.text(&s.chars(s.end(at + 2), s.start(e)))?
                } else {
                    (at + 1 == b).then_some(())?;
                    Term::int(d.parse().ok()?)
                };
                out.points.push((p, c));
                continue;
            }
            (at + 1 == b).then_some(())?;
            let m = self.density(&written(v), depth + 1)?;
            out.f = add(vec![out.f, mul(vec![c.clone(), m.f])]);
            out.points.extend(m.points.into_iter().map(|(p, w)| (p, mul(vec![c.clone(), w]))));
        }
        Some(out)
    }

    /// $X\sim N(m,v)$（$v$ は分散）の密度
    fn normal(&self, x: &str) -> Option<Term> {
        let law = self.sheet.lines.iter().find_map(|l| l.split_once('∼').filter(|(h, _)| unwritten(h.trim()) == x).map(|p| p.1.trim()))?;
        let s = Scan::new(law).filter(|s| var(s, 0) == Some("N"))?;
        let args = s.close(1).filter(|e| e + 1 == s.len_tokens()).map(|e| s.arguments(1, e)).filter(|a| a.len() == 2)?;
        let positive = self.text(&args[1]).filter(|t| t.is_number() && crate::exact::ball::eval(t, 80).is_ok_and(|v| v.to_f64().0 > 0.0));
        positive.and_then(|_| self.text(&format!("((1)/(sqrt(2*pi*({v}))))*e^(-((x-({m}))^(2))/(2*({v})))", m = args[0], v = args[1])))
    }

    /// 密度の比（点の重みが無く、下が長さ 0 の所でしか 0 にならないとき）
    fn ratio(&self, nu: &str, mu: &str) -> Option<Term> {
        let (a, b) = (self.density(nu, 0)?, self.density(mu, 0)?);
        let plain = a.points.is_empty() && b.points.is_empty() && entire(&a.f) && entire(&b.f) && !self.calc.zero(&b.f);
        plain.then(|| fused(&self.calc.simple(&div(a.f, b.f))))
    }

    fn written(&self, t: &Term) -> Option<String> {
        self.calc.engine(&self.calc.neat(t)).map(|t| format!("({t})"))
    }

    /// 極限の行の値が無限大なら、その文
    fn unbounded(&self, text: &str) -> Option<String> {
        use crate::exact::limit::{limit, Lim, Point};
        let s = Scan::new(text)?;
        let k = (0..s.len_tokens()).find(|k| s.tok(*k) == Some(&Tok::Op("lim".into())))?;
        let e = s.close(k + 1)?;
        (k == 0 && s.tok(e + 1) == Some(&Tok::LParen) && s.close(e + 1) == Some(s.len_tokens() - 1)).then_some(())?;
        let v = unwritten(s.arguments(k + 1, e)[0].trim());
        let t = self.text(&s.from(e + 1))?;
        let sign = match limit(&t, &v, &Point::Finite(Term::zero()), 1).ok()? {
            Lim::PlusInf => "+",
            Lim::MinusInf => "−",
            Lim::Value(_) => return None,
        };
        Some(format!("{sign}∞ に発散するので、極限の値はありません"))
    }

    /// 等式を式のまま。決められなければ None
    fn verdict(&self, line: &str) -> Option<String> {
        let sides = line.split('=').map(|t| formula::read(t.trim(), &self.calc).ok()).collect::<Option<Vec<_>>>().filter(|v| v.len() > 1)?;
        let mut letters: Vec<String> = sides.iter().flat_map(|t| self.calc.letters(t)).filter(|l| !self.sheet.params.contains_key(l)).collect();
        letters.sort();
        letters.dedup();
        if letters.iter().any(|l| !matches!(l.as_str(), "x" | "y" | "t" | "a" | "r")) {
            return None;
        }
        let said = formula::verdict(&self.calc, &sides, &letters.iter().map(|l| crate::expand::screen_name(l)).collect::<Vec<_>>());
        (!said.contains("決められません")).then_some(said)
    }
}

fn kind(kind: String) -> String {
    answer(Answer { kind, latex: String::new() })
}

/// 密度の比の式に直す段（`densities` の後）
pub(crate) fn ratios(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if let Some(t) = logarithms(line, sheet) {
        return Ok(Some(t));
    }
    if !line.contains("@rnd(") || line.contains(['∈', '⦃', '⇔', '⇒', '<', '>', '≤', '≥']) {
        return Ok(None);
    }
    // ∀x は、恒等式
    let (every, text) = match line.trim().strip_prefix("@forall(x)") {
        Some(t) => (true, t.trim()),
        None => (false, line.trim()),
    };
    let Some(s) = Scan::new(text) else { return Ok(None) };
    let is = |k: usize| s.tok(k) == Some(&Tok::Op("rnd".into()));
    let count = (0..s.len_tokens()).filter(|k| is(*k)).count();
    let law = text.contains("P_(");
    let integral = text.contains("@lebint(");
    let plane = |k: usize| s.close(k + 1).is_some_and(|e| {
        let a = s.arguments(k + 1, e);
        a.len() == 2 && defining(sheet, &unwritten(&a[0])).next().is_some_and(|g| matches!(g.letter, Letter::Plane)) && unwritten(&a[1]) == "lambda" && s.tok(e + 1) == Some(&Tok::LParen)
    });
    let flat = (0..s.len_tokens()).any(|k| is(k) && plane(k));
    // mu・nu のほかの名前の測度は、点での値を先に（測度の段は、決めていない文字の数と読む）
    let other = text.contains('=') && (0..s.len_tokens()).any(|k| is(k) && s.close(k + 1).is_some_and(|e| {
        let a = s.arguments(k + 1, e);
        a.len() == 3 && a[..2].iter().any(|m| !matches!(unwritten(m).as_str(), "mu" | "nu" | "lambda") && is_measure(sheet, &unwritten(m))) && !["x", "t"].iter().any(|v| crate::generic::uses(&a[2], v))
    }));
    if !(every || law || integral || flat || other || count > 1 && text.contains('=')) {
        return Ok(None);
    }
    let done = with_definitions(sheet, || -> Option<String> {
        let e = Eval { sheet, calc: Calc::new(sheet.params, BTreeSet::new()) };
        let (mut out, mut from) = (String::new(), 0);
        for k in 0..s.len_tokens() {
            if !is(k) {
                continue;
            }
            let end = s.close(k + 1)?;
            let args = s.arguments(k + 1, end);
            let (value, to) = if plane(k) {
                // 平面の密度の、点での値
                let to = s.close(end + 1)?;
                let at = s.arguments(end + 1, to);
                let g = defining(sheet, &unwritten(&args[0])).next()?;
                let [a, b] = &at[..] else { return None };
                let f = e.text(&g.body)?;
                let f = e.calc.put(&e.calc.put(&f, "x", &Term::Sym("#x".into())).ok()?, "y", &Term::Sym("#y".into())).ok()?;
                (e.calc.put(&e.calc.put(&f, "#x", &e.text(a)?).ok()?, "#y", &e.text(b)?).ok()?, to)
            } else {
                let f = e.ratio(args.first()?, args.get(1)?)?;
                match args.get(2) {
                    Some(p) => (e.calc.put(&f, "x", &e.text(p)?).ok()?, end),
                    None if integral => (f, end),
                    None => return None,
                }
            };
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(&e.written(&value)?);
            from = s.end(to);
        }
        out.push_str(&s.chars(from, s.len()));
        // ∫_ℝ f dμ は、密度を掛けて長さで
        if integral {
            return e.unmeasured(&out);
        }
        if out.contains('=') {
            let moving = Scan::new(&out).is_some_and(|s| s.names().iter().any(|v| matches!(v.as_str(), "x" | "y" | "t")));
            return if every || moving { e.verdict(&out).map(kind) } else { Some(out) };
        }
        Some(out)
    });
    if done.is_some() {
        notes.push("密度は、長さ（面積）に対する密度の式の比として計算しました（測度 0 の集合を除いて一意に定まります）".into());
        depend(line, done.as_deref().unwrap_or_default(), sheet);
    }
    Ok(done)
}

fn depend(line: &str, new: &str, sheet: &Sheet) {
    let names = Scan::new(line).map(|s| s.names()).unwrap_or_default().into_iter().filter(|n| taken(sheet, n) || is_measure(sheet, n)).collect();
    crate::textbook::depends(new, super::reached(names, sheet));
}

impl Eval<'_> {
    /// `@lebint(ℝ; mu)(f)` を `@int(x,-∞,∞)(f·密度)` に
    fn unmeasured(&self, text: &str) -> Option<String> {
        let s = Scan::new(text)?;
        let k = (0..s.len_tokens()).find(|k| s.tok(*k) == Some(&Tok::Op("lebint".into())))?;
        let e = s.close(k + 1)?;
        let inside = s.chars(s.end(k + 1), s.start(e));
        let (set, mu) = inside.split_once(';')?;
        let (set, mu) = (set.trim(), mu.trim());
        let ends = if set == "ℝ" { "-∞,∞".to_string() } else {
            let t = Scan::new(set).filter(|t| matches!(t.tok(0), Some(Tok::LBracket | Tok::LParen)) && t.close(0) == Some(t.len_tokens() - 1))?;
            let a = t.arguments(0, t.len_tokens() - 1);
            (a.len() == 2).then(|| format!("{},{}", a[0], a[1]))?
        };
        let to = s.close(e + 1).filter(|_| s.tok(e + 1) == Some(&Tok::LParen))?;
        let d = self.density(mu, 0).filter(|d| d.points.is_empty())?;
        let f = self.text(&s.chars(s.start(e + 1), s.end(to)))?;
        let f = self.written(&self.calc.simple(&mul(vec![f, d.f])))?;
        Some(format!("{}@int(x,{ends})({f}){}", s.chars(0, s.start(k)), s.chars(s.end(to), s.len())))
    }
}

/// $\ln\frac{q(x)}{p(x)}$ のように、指数の比の対数を先に約分する（遠くで 0/0 になって、値が無いように見えるため）
fn logarithms(line: &str, sheet: &Sheet) -> Option<String> {
    if !line.contains("∞") || !line.contains("@int(") || !(line.contains("ln") || line.contains("log")) {
        return None;
    }
    let s = Scan::new(line)?;
    let k = (0..s.len_tokens()).find(|k| s.tok(*k) == Some(&Tok::Op("int".into())))?;
    let e = s.close(k + 1)?;
    let args = s.arguments(k + 1, e);
    let to = s.close(e + 1).filter(|_| s.tok(e + 1) == Some(&Tok::LParen) && args.len() == 3)?;
    let named = (e + 1..to).any(|j| var(&s, j).is_some_and(|v| super::function(sheet, v).is_some_and(|f| f.1.contains("e^"))));
    named.then_some(())?;
    let new = with_definitions(sheet, || {
        let e2 = Eval { sheet, calc: Calc::new(sheet.params, BTreeSet::new()) };
        let t = e2.text(&s.chars(s.start(e + 1), s.end(to)))?;
        let t = e2.calc.simple(&opened(&t));
        (!logs(&t)).then(|| e2.written(&t))?
    })?;
    let out = format!("{}{new}{}", s.chars(0, s.start(e + 1)), s.chars(s.end(to), s.len()));
    depend(line, &out, sheet);
    Some(out)
}

fn logs(t: &Term) -> bool {
    match t {
        Term::Fn(f, v) => *f == crate::functions::Func::Ln || v.iter().any(logs),
        Term::Add(v) | Term::Mul(v) => v.iter().any(logs),
        Term::Pow(b, e) => logs(b) || logs(e),
        _ => false,
    }
}

/// $\ln(c\,e^{a}/e^{b})=\ln c+a-b$（$c$ は正の数、$a,b$ は実数の式）
fn opened(t: &Term) -> Term {
    use crate::exact::term::Atom;
    match t {
        Term::Add(v) => add(v.iter().map(opened).collect()),
        Term::Mul(v) => mul(v.iter().map(opened).collect()),
        Term::Pow(b, e) => crate::exact::term::pow(opened(b), opened(e)),
        Term::Fn(crate::functions::Func::Ln, a) => {
            fn split(t: &Term, sign: i64, out: &mut Vec<Term>) -> bool {
                match t {
                    Term::Mul(v) => v.iter().all(|f| split(f, sign, out)),
                    Term::Pow(b, e) if matches!(**b, Term::Atom(Atom::E)) => {
                        out.push(mul(vec![Term::int(sign), (**e).clone()]));
                        !crate::exact::term::has_i(e)
                    }
                    Term::Pow(b, e) if e.as_rat().is_some() && !b.is_number() => {
                        let mut inner = Vec::new();
                        let ok = split(b, sign, &mut inner);
                        out.extend(inner.into_iter().map(|t| mul(vec![(**e).clone(), t])));
                        ok
                    }
                    t if t.is_number() && crate::exact::ball::eval(t, 80).is_ok_and(|v| v.is_real() && v.to_f64().0 > 0.0) => {
                        out.push(mul(vec![Term::int(sign), crate::exact::term::call(crate::functions::Func::Ln, vec![t.clone()])]));
                        true
                    }
                    _ => false,
                }
            }
            let mut out = Vec::new();
            if split(&a[0], 1, &mut out) { crate::exact::vanish::simple(&add(out), &Default::default()) } else { t.clone() }
        }
        _ => t.clone(),
    }
}

/// 端に動く文字のある区間の測度 $\nu((x-r,x+r))$ を、密度の積分と点の重みに
pub(crate) fn intervals(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains("@lim(") && !line.contains("@forall(") || line.contains(['⇔', '⇒', '⦃']) {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    // 動く文字: 極限の文字か、∀ の文字
    let head = (0..s.len_tokens()).find_map(|k| match s.tok(k) {
        Some(Tok::Op(o)) if matches!(o.as_str(), "lim" | "forall") => {
            let e = s.close(k + 1)?;
            Some((o.clone(), k, e, s.arguments(k + 1, e)))
        }
        _ => None,
    });
    let Some((op, at, close, args)) = head else { return Ok(None) };
    let v = unwritten(args[0].trim());
    let done = with_definitions(sheet, || -> Option<(String, Option<String>)> {
        let e = Eval { sheet, calc: Calc::new(sheet.params, BTreeSet::new()) };
        let limit = op == "lim";
        if limit && !e.text(args.get(1)?)?.is_zero() {
            return None;
        }
        // 極限は、区間が空にならない r > 0 の側
        let near = |t: &Term| -> Option<f64> {
            let t = e.calc.put(t, &v, &Term::rat(1, 1_000_000)).ok()?;
            let t = crate::exact::vanish::at_sliders(&t, sheet.params).unwrap_or(t);
            crate::exact::ball::eval(&t, 80).ok().filter(|b| b.is_real()).map(|b| b.to_f64().0)
        };
        let ordered = |d: &Term| -> bool {
            if limit {
                return near(d).is_some_and(|x| x > 0.0);
            }
            // 1 次式なら、範囲の両端で見る
            let linear = e.calc.diff(d, &v).is_ok_and(|x| !e.calc.moves(&x, &v));
            linear && args.len() == 3 && args[1..].iter().all(|a| e.text(a).and_then(|a| e.calc.put(d, &v, &a).ok()).and_then(|t| crate::exact::ball::eval(&t, 80).ok()).is_some_and(|b| b.to_f64().0 >= 0.0))
        };
        let (mut out, mut from, mut k) = (String::new(), 0, close + 1);
        while k < s.len_tokens() {
            let found = || -> Option<(String, usize)> {
                let name = var(&s, k)?;
                (s.tok(k + 1) == Some(&Tok::LParen) && matches!(s.tok(k + 2), Some(Tok::LParen | Tok::LBracket))).then_some(())?;
                let end = s.close(k + 1)?;
                (s.close(k + 2) == Some(end - 1)).then_some(())?;
                let ends = s.arguments(k + 2, end - 1);
                let [a, b] = &ends[..] else { return None };
                let m = e.density(&written(name), 0).filter(|_| name == "lambda" || taken(sheet, name) || is_measure(sheet, name))?;
                let (a, b) = (e.text(a)?, e.text(b)?);
                (e.calc.moves(&a, &v) || e.calc.moves(&b, &v)).then_some(())?;
                let d = e.calc.simple(&sub(b.clone(), a.clone()));
                // 端の順の分からない ∀ は、逆になれば空集合
                let (b, sure) = if ordered(&d) { (b, true) } else if limit || !m.points.is_empty() { return None } else { (crate::exact::term::call(crate::functions::Func::Max, vec![a.clone(), b]), false) };
                let f = e.calc.put(&m.f, "x", &Term::Sym("#in".into())).ok()?;
                let mut parts = Vec::new();
                match e.calc.integral(&f, "#in", &a, &b) {
                    Ok(t) if sure && !e.calc.marked(&t) => parts.push(e.written(&t)?),
                    _ => {
                        let f = e.calc.put(&f, "#in", &Term::Sym("q".into())).ok()?;
                        parts.push(format!("@int(q,{},{})({})", e.written(&a)?, e.written(&b)?, e.written(&f)?));
                    }
                }
                for (p, w) in &m.points {
                    // 小さい r でいつも中にあるか、いつも外にあるか
                    let (lo, hi) = (near(&sub(p.clone(), a.clone()))?, near(&sub(b.clone(), p.clone()))?);
                    (limit && lo.abs() > 1e-12 && hi.abs() > 1e-12).then_some(())?;
                    if lo > 0.0 && hi > 0.0 {
                        parts.push(e.written(w)?);
                    }
                }
                Some((format!("({})", parts.join("+")), end))
            };
            let Some((text, to)) = found() else {
                k += 1;
                continue;
            };
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(&text);
            from = s.end(to);
            k = to + 1;
        }
        (from > 0).then_some(())?;
        out.push_str(&s.chars(from, s.len()));
        if limit {
            // 端の向きを書いていない極限は、右から
            let whole = format!("{}{},{},1{}", s.chars(0, s.start(at + 2)), args[0], args[1], &out[s.chars(0, s.start(close)).len()..]);
            let out = if args.len() < 3 { whole } else { out };
            let note = (args.len() < 3).then(|| format!("区間の幅が正になる {} > 0 の側からの極限と読みました", crate::expand::screen_name(&v)));
            if let Some(t) = e.unbounded(&out) {
                return Some((kind(t), note));
            }
            // 点 x の等式は、どの x でも
            if out.contains('=') {
                if let Some(t) = e.verdict(&out) {
                    return Some((kind(t), note));
                }
            }
            return Some((out, note));
        }
        // ∀a∈[0,1]: 恒等式なら真。ほかは、今までの道が範囲の中で調べる
        let rest = out[s.chars(0, s.end(close)).len()..].to_string();
        if let Some(t) = e.verdict(&rest).filter(|t| t.starts_with("成り立つ")) {
            return Some((kind(t), None));
        }
        Some((out, None))
    });
    let Some((text, note)) = done else { return Ok(None) };
    notes.push("動く端の区間の測度は、密度の積分（と、中に入る点の重み）で計算しました".into());
    notes.extend(note);
    depend(line, &text, sheet);
    Ok(Some(text))
}
