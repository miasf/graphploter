//! 多項式の環 $\mathbb Q[x]$・$\mathbb Z[x]$・$\mathbb R[x]$・$\mathbb C[x]$ の中の計算と文（検算 qa9。$\mathbb F_p[x]$ は [`super::polys`]）:
//! 等式・割り切る $x-1\mid x^{16}-1$・余り $\bmod$・割り切れる割り算・$\gcd$・形式微分・代入・既約。
//!
//! - 環は、行の終わりの `… in ℚ[x]`・`…（ℤ[x]）` で決まる。割り切る・既約の行は、環を書かなければ $\mathbb Q[x]$（そう読んだと書く）
//! - 名前は、一覧の $f(x)=\dots$（と、環を書いた $f=\dots$）の式。係数は分数のまま計算する。$\sqrt2$ のような係数は読まない
//! - $\gcd$ は、体の上では先頭の係数を 1 にしたもの、$\mathbb Z[x]$ では先頭の係数が正のもの
//! - $\mathbb Z[x]$ では、商も整数の係数のときだけ割り切れる（$2\nmid x$）。余りは、割る多項式の先頭の係数が $\pm1$ のときだけ決まる
//! - 既約: $\mathbb Q[x]$ は因数分解（`exact/zassenhaus.rs`）、$\mathbb Z[x]$ はさらに係数の最大公約数が 1、$\mathbb R[x]$ は 1 次か判別式が負の 2 次、
//!   $\mathbb C[x]$ は 1 次だけ

use super::eval::{placed, Res, Stop};
use super::numbers::{add, divrem, mul, poly_text, Poly, Q};
use super::polys::{divides_at, headed};
use super::syntax::{parse, Node};
use super::{Answer, Sheet, Shown};
use crate::exact::num::Int;
use crate::exact::{zassenhaus, Budget};
use crate::views::set_of_sets::matching;

/// 多項式の次数の目安（超えれば断る）
const DEGREE: usize = 5000;

fn say<T>(t: impl Into<String>) -> Res<T> {
    Err(Stop::Say(t.into()))
}

fn over<T>(v: Option<T>) -> Res<T> {
    v.ok_or_else(|| Stop::Say("計算が大きすぎます（係数の桁が多すぎます）".into()))
}

/// 名前を付けた多項式
struct Named {
    name: String,
    letter: String,
    body: String,
}

struct Place<'a> {
    base: char,
    letter: String,
    named: &'a [Named],
    sheet: &'a Sheet<'a>,
}

/// `ℚ @gauss(x)` の環と文字
fn ring(text: &str) -> Option<(char, String)> {
    let t = text.trim();
    let base = t.chars().next().filter(|c| matches!(c, 'ℚ' | 'ℤ' | 'ℝ' | 'ℂ'))?;
    let x = t[base.len_utf8()..].trim_start().strip_prefix("@gauss(")?.strip_suffix(')')?.trim();
    // ℤ[i]・ℤ[√−5] は、数の環
    let one = x != "i" && !x.is_empty() && x.trim_matches(['{', '}']).chars().all(char::is_alphanumeric) && !x.starts_with(|c: char| c.is_ascii_digit());
    one.then(|| (base, crate::views::unwritten(x)))
}

/// 行の終わりに書いた環と、その前の文
fn ringed(text: &str) -> Option<(&str, char, String)> {
    if let (body, Some(place)) = placed(text) {
        return ring(place).map(|(b, x)| (body, b, x));
    }
    let t = text.trim_end();
    let k = t.rfind(" (").map(|k| k + 1).filter(|k| matching(&t[*k..]) == Some(t.len() - k - 1))?;
    let (b, x) = ring(&t[k + 1..t.len() - 1])?;
    Some((t[..k].trim(), b, x))
}

fn monic(a: &[Q]) -> Res<Poly> {
    match a.last() {
        Some(c) => over(c.inv().and_then(|c| mul(a, &[c]))),
        None => Ok(Vec::new()),
    }
}

fn whole(a: &[Q]) -> bool {
    a.iter().all(|c| c.1 == 1)
}

fn times(a: &[Q], b: &[Q]) -> Res<Poly> {
    if a.len() + b.len() > DEGREE {
        return say(format!("計算が大きすぎます（多項式の次数は {DEGREE} まで）"));
    }
    over(mul(a, b))
}

fn minus(a: &[Q], b: &[Q]) -> Res<Poly> {
    over(add(a, &b.iter().map(|c| c.neg()).collect::<Poly>()))
}

fn slope(a: &[Q]) -> Res<Poly> {
    over(a.iter().enumerate().skip(1).map(|(k, c)| c.mul(Q(k as i128, 1))).collect())
}

/// 係数の最大公約数（正。分数の係数なら、分子の gcd ÷ 分母の lcm）と、それで割った整数の係数の多項式
fn content(a: &[Q]) -> Res<(Q, Poly)> {
    let gcd = super::numbers::gcd;
    let low = over(a.iter().try_fold(1i128, |l, c| (l / gcd(l, c.1)).checked_mul(c.1)))?;
    let top = over(a.iter().try_fold(0i128, |g, c| Some(gcd(g, c.0.checked_mul(low / c.1)?))))?;
    let c = Q::new(top.max(1), low);
    let inv = over(c.inv())?;
    Ok((c, over(mul(a, &[inv]))?))
}

/// 有理数の上の因数（原始多項式。重なりつき）。時間が足りなければ None
fn factors(a: &[Q]) -> Res<Option<Vec<(Poly, usize)>>> {
    let (_, f) = content(a)?;
    // 重なりの無い部分に分ける（ユンの方法）
    let mut out = Vec::new();
    let d = slope(&f)?;
    let mut g = gcd(&f, &d)?;
    let mut w = over(divrem(&f, &g))?.0;
    let mut k = 1;
    while w.len() > 1 {
        let y = gcd(&w, &g)?;
        let part = over(divrem(&w, &y))?.0;
        if part.len() > 1 {
            let ints: Vec<Int> = content(&part)?.1.iter().map(|c| Int::from(c.0)).collect();
            let Ok(v) = zassenhaus::factor(&ints, &Budget::new(20_000_000)) else { return Ok(None) };
            for p in v {
                let p = over(p.iter().map(|c| i128::try_from(c).ok().map(|c| Q(c, 1))).collect::<Option<Poly>>())?;
                let sign = if p.last().is_some_and(|c| c.0 < 0) { -1 } else { 1 };
                out.push((over(mul(&p, &[Q(sign, 1)]))?, k));
            }
        }
        g = over(divrem(&g, &y))?.0;
        w = y;
        k += 1;
    }
    out.sort_by_key(|p| (p.0.len(), p.0.iter().rev().map(|c| c.0).collect::<Vec<_>>()));
    Ok(Some(out))
}

/// 先頭の係数を 1 にした最大公約数
fn gcd(a: &[Q], b: &[Q]) -> Res<Poly> {
    let (mut a, mut b) = (monic(a)?, monic(b)?);
    while !b.is_empty() {
        let r = over(divrem(&a, &b))?.1;
        a = b;
        b = monic(&r)?;
    }
    Ok(a)
}

fn factors_text(a: &[Q], v: &[(Poly, usize)], x: &str) -> Res<String> {
    let lead = v.iter().try_fold(Q::ONE, |s, (p, k)| (0..*k).try_fold(s, |s, _| s.mul(*p.last()?)));
    let c = over(lead.and_then(|l| l.inv()).and_then(|l| l.mul(*a.last()?)))?;
    let parts: String = v.iter().map(|(p, k)| {
        let one = if v.len() == 1 && *k == 1 { poly_text(p, x) } else { format!("({})", poly_text(p, x)) };
        if *k > 1 { format!("{one}{}", super::ring::raised(*k)) } else { one }
    }).collect();
    Ok(match c {
        Q::ONE => parts,
        Q(-1, 1) => format!("−{parts}"),
        c if c.1 == 1 => format!("{}{parts}", c.text()),
        c => format!("({}){parts}", c.text()),
    })
}

impl Place<'_> {
    fn name(&self) -> String {
        format!("{}[{}]", self.base, crate::expand::screen_name(&self.letter))
    }

    fn show(&self, a: &[Q]) -> String {
        poly_text(a, &crate::expand::screen_name(&self.letter))
    }

    fn of_name(&self, n: &str) -> Option<&Named> {
        self.named.iter().find(|x| x.name == n)
    }

    fn callable(&self, n: &Node) -> bool {
        match n {
            Node::Name(m) => self.of_name(m).is_some(),
            Node::Call("diff", a) => self.callable(a),
            _ => false,
        }
    }

    fn at(&self, f: &[Q], x: &[Q]) -> Res<Poly> {
        if f.len().saturating_mul(x.len()) > DEGREE {
            return say(format!("計算が大きすぎます（多項式の次数は {DEGREE} まで）"));
        }
        f.iter().rev().try_fold(Vec::new(), |s: Poly, c| over(add(&over(mul(&s, x))?, &if c.0 == 0 { Vec::new() } else { vec![*c] })))
    }

    /// 商と余り。環の中で決まらなければ断る
    fn divided(&self, a: &[Q], b: &[Q]) -> Res<(Poly, Poly)> {
        if b.is_empty() {
            return say("0 では割れません");
        }
        let (q, r) = over(divrem(a, b))?;
        if self.base == 'ℤ' && !(whole(&q) && whole(&r)) {
            return say(format!("{} を {} で割った商と余りは、整数の係数になりません（{} の割り算は、割る多項式の先頭の係数が ±1 のときに決まります。ℚ[{}] の中なら割れます）", self.show(a), self.show(b), self.name(), crate::expand::screen_name(&self.letter)));
        }
        Ok((q, r))
    }

    fn divides(&self, a: &[Q], b: &[Q]) -> Res<bool> {
        if a.is_empty() {
            return Ok(b.is_empty());
        }
        let (q, r) = over(divrem(b, a))?;
        Ok(r.is_empty() && (self.base != 'ℤ' || whole(&q)))
    }

    fn poly(&self, n: &Node, depth: usize) -> Res<Poly> {
        let sub = |n: &Node| self.poly(n, depth);
        Ok(match n {
            Node::Name(m) if *m == self.letter => vec![Q::ZERO, Q::ONE],
            Node::Name(m) => match self.of_name(m) {
                Some(d) if depth > 0 => {
                    self.sheet.page.note(m);
                    let own = Place { base: self.base, letter: d.letter.clone(), named: self.named, sheet: self.sheet };
                    own.poly(&parse(&d.body).ok_or(Stop::Not)?, depth - 1)?
                }
                Some(_) => return Err(Stop::Not),
                None => {
                    let v = self.sheet.page.params.get(m).filter(|v| v.im == 0.0).and_then(|v| Q::of(v.re)).ok_or(Stop::Not)?;
                    self.sheet.page.note(m);
                    if v.0 == 0 { Vec::new() } else { vec![v] }
                }
            },
            Node::Num(0) => Vec::new(),
            Node::Num(v) => vec![Q(*v, 1)],
            Node::Paren(v) if v.len() == 1 => sub(&v[0])?,
            Node::Neg(a) => minus(&[], &sub(a)?)?,
            Node::Call("diff", a) => slope(&sub(a)?)?,
            Node::Op { op: '∂', a, b, .. } if **a == Node::Name(self.letter.clone()) => slope(&sub(b)?)?,
            Node::Call("gcd", a) => {
                let Node::Paren(v) = &**a else { return Err(Stop::Not) };
                let v = v.iter().map(sub).collect::<Res<Vec<_>>>()?;
                let g = v.iter().try_fold(Vec::new(), |g: Poly, p| gcd(&g, p))?;
                if self.base != 'ℤ' {
                    return Ok(g);
                }
                // ℤ[x] では、係数の最大公約数 × 原始多項式の最大公約数
                if !v.iter().all(|p| whole(p)) {
                    return say(format!("整数でない係数の多項式は、{} の元ではありません", self.name()));
                }
                let c = v.iter().flatten().fold(0, |g, c| super::numbers::gcd(g, c.0));
                times(&content(&g)?.1, &[Q(c, 1)])?
            }
            Node::Op { op: '*', a, b, juxt: true } if self.callable(a) && matches!(&**b, Node::Paren(v) if v.len() == 1) => self.at(&sub(a)?, &sub(b)?)?,
            Node::Op { op, a, b, .. } => {
                let (a, b) = (sub(a)?, sub(b)?);
                match op {
                    '+' => over(add(&a, &b))?,
                    '-' => minus(&a, &b)?,
                    '*' => times(&a, &b)?,
                    '%' => self.divided(&a, &b)?.1,
                    '/' if b.is_empty() => return say("0 では割れません"),
                    // 分数の係数 (1/2)x は、数の割り算
                    '/' if b.len() == 1 && a.len() <= 1 => over(mul(&a, &[over(b[0].inv())?]))?,
                    '/' => {
                        let (q, r) = self.divided(&a, &b)?;
                        if !r.is_empty() {
                            return say(format!("{} は {} で割り切れないので、商は {} に入りません（商 {}、余り {}）", self.show(&a), self.show(&b), self.name(), self.show(&q), self.show(&r)));
                        }
                        q
                    }
                    _ => return Err(Stop::Not),
                }
            }
            Node::Pow(a, k) => {
                let k = match sub(k)?.as_slice() {
                    [] => 0,
                    [Q(k, 1)] if *k >= 0 => *k,
                    _ => return Err(Stop::Not),
                };
                let mut base = sub(a)?;
                if base.len() > 1 && k.saturating_mul(base.len() as i128 - 1) > DEGREE as i128 {
                    return say(format!("計算が大きすぎます（多項式の次数は {DEGREE} まで）"));
                }
                let (mut k, mut out) = (k, vec![Q::ONE]);
                while k > 0 {
                    if k & 1 == 1 {
                        out = times(&out, &base)?;
                    }
                    k >>= 1;
                    if k > 0 {
                        base = times(&base, &base)?;
                    }
                }
                out
            }
            _ => return Err(Stop::Not),
        })
    }

    /// 既約か、と理由
    fn irreducible(&self, a: &[Q]) -> Res<(bool, String)> {
        let x = crate::expand::screen_name(&self.letter);
        if a.len() < 2 && (self.base != 'ℤ' || a.is_empty()) {
            return Ok((false, "定数は、既約とも可約とも言いません".into()));
        }
        if self.base == 'ℂ' {
            return Ok((a.len() == 2, "ℂ の上では、2 次以上の多項式はどれも 1 次式の積になります（代数学の基本定理）".into()));
        }
        if self.base == 'ℝ' {
            if a.len() != 3 {
                return Ok((a.len() == 2, if a.len() == 2 { "1 次式です".into() } else { "ℝ の上で既約なのは、1 次式と、実数の根の無い 2 次式だけです".into() }));
            }
            let d = over((|| a[1].mul(a[1])?.add(a[0].mul(a[2])?.mul(Q(-4, 1))?))())?;
            return Ok((d.0 < 0, format!("判別式は {}", d.text())));
        }
        if self.base == 'ℤ' {
            if !whole(a) {
                return say(format!("整数でない係数の多項式は、{} の元ではありません", self.name()));
            }
            if a.len() == 1 {
                let n = a[0].0.unsigned_abs();
                return Ok((u64::try_from(n).is_ok_and(super::ring::is_prime), "定数は、素数のときに既約".into()));
            }
            let c = content(a)?.0;
            if c != Q::ONE {
                return Ok((false, format!("係数の最大公約数 {} で割れます（ℤ[{x}] では、{0} は単元でない）", c.text())));
            }
        }
        let Some(v) = factors(a)? else { return say("因数分解の計算が大きすぎて、既約かを決められません") };
        let one = v.len() == 1 && v[0].1 == 1;
        Ok((one, if one { "整数の係数の因数に分けられません（法 p の因数を持ち上げて、すべての組を試しました）".into() } else { format!("{} = {}", self.show(a), factors_text(a, &v, &x)?) }))
    }
}

/// 根号で書いた数 α の、有理数の上の最小多項式: $\alpha^k$ が $1,\alpha,\dots,\alpha^{k-1}$ の有理数倍の和になる、いちばん小さい k の 1 次関係
fn minimal(text: &str, params: &crate::eval::Params) -> Option<Poly> {
    use crate::exact::radical_field::coordinates;
    /// 調べる次数の目安
    const MOST: usize = 40;
    let x = crate::views::numbers::extensions::value(text, params).ok()??;
    let mut powers = vec![x.pow(0)?];
    while powers.len() <= MOST {
        let next = powers.last()?.mul(&x);
        if let Some(c) = coordinates(&next, &powers)? {
            let small = |q: &crate::exact::num::Rat| Some(Q::new(i128::try_from(q.numerator()).ok()?, i128::try_from(&Int::from(q.denominator().clone())).ok()?).neg());
            return c.iter().map(small).chain([Some(Q::ONE)]).collect();
        }
        powers.push(next);
    }
    None
}

/// 数の最小多項式 $\operatorname{minpoly}(\sqrt2+\sqrt3)$ を、文字 `x` の多項式の文に（行列の最小多項式は、今までの道）
fn minimal_opened(line: &str, x: &str, params: &crate::eval::Params) -> Option<String> {
    const HEAD: &str = "{minpoly}";
    let mut out = line.to_string();
    while let Some(k) = out.find(HEAD) {
        let gap = out[k + HEAD.len()..].len() - out[k + HEAD.len()..].trim_start().len();
        let open = k + HEAD.len() + gap;
        let end = open + matching(&out[open..]).filter(|_| out[open..].starts_with('('))?;
        let p = minimal(&out[open + 1..end], params)?;
        let text: Vec<String> = p.iter().enumerate().filter(|c| c.1 .0 != 0).map(|(k, c)| format!("({})/({})*{x}^({k})", c.0, c.1)).collect();
        out.replace_range(k..=end, &format!("({})", text.join("+")));
    }
    (out != line).then_some(out)
}

/// `f は ℚ[x] で既約`・`f は ℚ 上既約`・`f は既約` の、f の文と環
fn irreducible_claim(line: &str) -> Option<(&str, Option<(char, Option<String>)>)> {
    let t = line.trim().trim_end_matches("である").trim_end_matches("です").trim().strip_suffix("既約")?.trim_end();
    let (f, place) = t.rsplit_once('は')?;
    let place = ["の中で", "の上で", "上で", "上", "で"].iter().find_map(|w| place.trim().strip_suffix(w)).unwrap_or(place.trim()).trim();
    if place.is_empty() {
        return Some((f.trim(), None));
    }
    if let Some((b, x)) = ring(place) {
        return Some((f.trim(), Some((b, Some(x)))));
    }
    let mut c = place.chars();
    let base = c.next().filter(|b| matches!(b, 'ℚ' | 'ℤ' | 'ℝ' | 'ℂ') && c.next().is_none())?;
    Some((f.trim(), Some((base, None))))
}

impl Sheet<'_> {
    /// 名前を付けた多項式 $f(x)=\dots$（環を書いたものは $f=\dots$ も）
    fn rational_names(&self) -> Vec<Named> {
        let mut out: Vec<Named> = Vec::new();
        for l in &self.lines {
            let Some((name, arg, right)) = headed(l) else { continue };
            if self.page.params.contains_key(&name) || out.iter().any(|n| n.name == name) {
                continue;
            }
            let (body, letter) = match (ringed(right), arg) {
                (Some((b, _, x)), None) => (b, x),
                (Some((b, _, _)), Some(a)) => (b, a),
                (None, Some(a)) if placed(right).1.is_none() => (right, a),
                _ => continue,
            };
            out.push(Named { name, letter: crate::views::unwritten(&letter), body: body.into() });
        }
        out
    }

    /// 決まっていない 1 つの文字（多項式の変数）
    fn unknown(&self, nodes: &[&Node], named: &[Named]) -> Option<String> {
        let mut names = Vec::new();
        nodes.iter().for_each(|n| n.names(&mut names));
        let mut own: Vec<String> = Vec::new();
        for n in names {
            if let Some(d) = named.iter().find(|d| d.name == n) {
                own.push(d.letter.clone());
            } else if !self.page.params.contains_key(&n) {
                own.push(n);
            }
        }
        own.sort();
        own.dedup();
        match own.as_slice() {
            [x] if x.chars().count() == 1 && x != "i" && x != "e" => Some(x.clone()),
            _ => None,
        }
    }

    /// 多項式を動かす ∃ の文（[`super::factor_claims`]）
    fn some_factor(&self, line: &str) -> Res<Option<Answer>> {
        let Some(c) = super::factor_claims::read(line) else { return Ok(None) };
        let Some((base, letter)) = ring(&c.place) else { return Ok(None) };
        let named = self.rational_names();
        if c.names.iter().any(|q| *q == letter || named.iter().any(|n| n.name == *q) || self.page.params.contains_key(q)) || base == 'ℤ' && c.names.len() > 1 {
            return Ok(None);
        }
        let gap = |with: &[String]| -> Res<Poly> {
            let own = c.names.iter().zip(with).map(|(q, v)| Named { name: q.clone(), letter: letter.clone(), body: v.clone() });
            let all: Vec<Named> = named.iter().map(|n| Named { name: n.name.clone(), letter: n.letter.clone(), body: n.body.clone() }).chain(own).collect();
            let k = Place { base, letter: letter.clone(), named: &all, sheet: self };
            minus(&k.poly(&c.left, all.len() + 1)?, &k.poly(&c.right, all.len() + 1)?)
        };
        let x = if letter.chars().count() == 1 { letter.clone() } else { format!("{{{letter}}}") };
        let trials = super::factor_claims::trials(c.names.len(), &x);
        let count = c.names.len();
        let got = trials.iter().map(|t| gap(t)).collect::<Res<Vec<_>>>()?;
        let rest = got[0].clone();
        let slopes = got[1..=count].iter().map(|g| minus(g, &rest)).collect::<Res<Vec<_>>>()?;
        let total = slopes.iter().try_fold(Vec::new(), |s: Poly, a| over(add(&s, a)))?;
        for (g, by) in got[count + 1..].iter().zip([vec![Q::ONE], vec![Q(2, 1)], vec![Q::ZERO, Q::ONE]]) {
            if minus(g, &rest)? != times(&total, &by)? {
                return Ok(None);
            }
        }
        let k = Place { base, letter, named: &named, sheet: self };
        let common = if count == 1 { slopes[0].clone() } else { slopes.iter().try_fold(Vec::new(), |g: Poly, a| if g.is_empty() { monic(a) } else { gcd(&g, a) })? };
        let holds = if common.is_empty() { rest.is_empty() } else { k.divides(&common, &rest)? };
        let mut notes = Vec::new();
        if !common.is_empty() {
            let (found, left) = over(divrem(&rest, &common))?;
            if count > 1 {
                notes.push(format!("係数の最大公約数は {}{}", k.show(&common), if holds { "。これで割り切れるので、あります" } else { "。これで割り切れないので、ありません" }));
            } else {
                let found = over(found.iter().map(|c| c.mul(Q(-1, 1))).collect::<Option<Poly>>())?;
                let name = crate::expand::screen_name(&c.names[0]);
                notes.push(if holds { format!("例: {name} = {}", k.show(&found)) } else if left.is_empty() { format!("{name} = {} は、{} の元ではありません", k.show(&found), k.name()) } else { format!("{} で割った余りが {} なので、ありません", k.show(&common), k.show(&left)) });
            }
        }
        let kind = if holds != c.not { "成り立つ（真）" } else { "成り立たない（偽）" };
        Ok(Some(Answer::Shown(Shown { kind: kind.into(), notes, defines: None, uses: Vec::new(), picture: None })))
    }

    /// $\mathbb Q[x]$ などの中の等式・割り切る・既約・値の行。そうでない行は None
    pub(super) fn rational_polynomials(&self, line: &str) -> Res<Option<Answer>> {
        let answer = |kind: String, notes: Vec<String>, defines: Option<String>| Ok(Some(Answer::Shown(Shown { kind, notes, defines, uses: Vec::new(), picture: None })));
        let truth = |t: bool| if t { "成り立つ（真）" } else { "成り立たない（偽）" }.to_string();
        if line.contains("{minpoly}") {
            let (body, place) = placed(line);
            let probe = minimal_opened(body, "x", self.page.params);
            let Some(probe) = probe else { return Ok(None) };
            // 等式の相手の文字に合わせる（t^2−2 など）
            let mut names = Vec::new();
            if let Some(Node::Rel(sides, _)) = parse(&probe) {
                sides.iter().for_each(|n| n.names(&mut names));
            }
            let x = names.iter().find(|n| *n != "x" && !self.page.params.contains_key(*n)).cloned().unwrap_or_else(|| "x".into());
            let Some(text) = minimal_opened(body, &x, self.page.params) else { return Ok(None) };
            self.page.params.keys().filter(|n| super::mentions(body, n)).for_each(|n| self.page.note(n));
            return self.rational_polynomials(&format!("{text} in {}", place.map_or_else(|| format!("ℚ @gauss({x})"), String::from)));
        }
        // 既約
        if let Some((f, place)) = irreducible_claim(line) {
            let Some(node) = parse(f) else { return Ok(None) };
            let named = self.rational_names();
            let letter = match &place {
                Some((_, Some(x))) => x.clone(),
                _ => match self.unknown(&[&node], &named) { Some(x) => x, None => return Ok(None) },
            };
            let k = Place { base: place.as_ref().map_or('ℚ', |p| p.0), letter, named: &named, sheet: self };
            let a = k.poly(&node, named.len() + 1)?;
            let (one, why) = k.irreducible(&a)?;
            let mut notes = vec![why];
            if place.is_none() {
                notes.push(format!("体を書いていないので、{} の中で調べました", k.name()));
            }
            return answer(truth(one), notes, None);
        }
        if let Some(a) = self.some_factor(line)? {
            return Ok(Some(a));
        }
        let head = headed(line);
        let text = head.as_ref().filter(|h| ringed(h.2).is_some()).map_or(line, |h| h.2);
        let placed_in = ringed(text);
        let split = divides_at(placed_in.as_ref().map_or(line, |r| r.0));
        if placed_in.is_none() && split.is_none() {
            return Ok(None);
        }
        let named = self.rational_names();
        let depth = named.len() + 1;
        // 割り切る
        if let Some((a, not, b)) = split {
            let (Some(x), Some(y)) = (parse(a), parse(b)) else { return Ok(None) };
            let (base, letter) = match &placed_in {
                Some((_, b, x)) => (*b, x.clone()),
                // 3∣k・a∣15 の k・a は、値の決まっていない整数かもしれない
                None => match self.unknown(&[&x, &y], &named).filter(|x| !matches!(x.as_str(), "a" | "b" | "c" | "d" | "h" | "j" | "k" | "l" | "m" | "n" | "p" | "q")) { Some(x) => ('ℚ', x), None => return Ok(None) },
            };
            let k = Place { base, letter, named: &named, sheet: self };
            let (a, b) = (k.poly(&x, depth)?, k.poly(&y, depth)?);
            // 数どうしの 3∣12 は、整数の文
            if placed_in.is_none() && (a.len() < 2 || b.len() < 2) {
                return Ok(None);
            }
            let holds = k.divides(&a, &b)?;
            let mut notes = Vec::new();
            if !a.is_empty() {
                let (q, r) = over(divrem(&b, &a))?;
                notes.push(if r.is_empty() { format!("{} = ({})({})", k.show(&b), k.show(&a), k.show(&q)) } else { format!("割った余りは {}", k.show(&r)) });
                if r.is_empty() && !holds {
                    notes.push(format!("商の係数が整数でないので、{} の中では割り切れません", k.name()));
                }
            }
            if placed_in.is_none() {
                notes.push(format!("{} の多項式と読みました", k.name()));
            }
            return answer(truth(holds != not), notes, None);
        }
        let Some((body, base, letter)) = placed_in else { return Ok(None) };
        let k = Place { base, letter, named: &named, sheet: self };
        // f(x) = … in ℚ[x] の、初めの行は定義。もう決めた名前の行は等式
        let first = head.as_ref().filter(|h| text.len() != line.len() && named.iter().any(|n| n.name == h.0 && n.body == body));
        let whole_line;
        let body = if first.is_none() && text.len() != line.len() {
            whole_line = format!("{}={body}", line.split_once('=').map_or("", |p| p.0));
            whole_line.as_str()
        } else {
            body
        };
        let Some(node) = parse(body) else { return Ok(None) };
        if let Node::Rel(sides, signs) = &node {
            if signs.iter().any(|c| !matches!(c, '=' | '≠')) {
                return Ok(None);
            }
            let v = sides.iter().map(|n| k.poly(n, depth)).collect::<Res<Vec<_>>>()?;
            let holds = signs.iter().enumerate().all(|(i, c)| (v[i] == v[i + 1]) == (*c == '='));
            let mut notes = vec![format!("{} の中で展開すると、{}", k.name(), v.iter().map(|s| k.show(s)).collect::<Vec<_>>().join(" と "))];
            if base == 'ℤ' && !v.iter().all(|p| whole(p)) {
                notes.push(format!("整数でない係数があるので、{} の元ではありません", k.name()));
            }
            return answer(truth(holds), notes, None);
        }
        let a = k.poly(&node, depth)?;
        let mut notes = vec![format!("{} の元", k.name())];
        if base == 'ℤ' && !whole(&a) {
            notes = vec![format!("整数でない係数があるので、{} の元ではありません", k.name())];
        } else if (3..=64).contains(&a.len()) {
            if let Some(v) = factors(&a)? {
                let one = v.len() == 1 && v[0].1 == 1;
                notes.push(if one { "ℚ の上で既約".into() } else { format!("因数分解（ℚ の上）: {}", factors_text(&a, &v, &crate::expand::screen_name(&k.letter))?) });
            }
        }
        let kind = match first {
            Some((n, arg, _)) => format!("{}{} = {}", crate::expand::screen_name(n), arg.as_ref().map_or(String::new(), |a| format!("({a})")), k.show(&a)),
            None => format!("値 {}", k.show(&a)),
        };
        answer(kind, notes, first.map(|h| h.0.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(v: &[i128]) -> Poly {
        v.iter().map(|c| Q(*c, 1)).collect()
    }

    #[test]
    fn factors_with_multiplicity() {
        // 2(x−1)²(x²+1) = 2x⁴ − 4x³ + 4x² − 4x + 2
        let f = q(&[2, -4, 4, -4, 2]);
        let v = factors(&f).ok().unwrap().unwrap();
        assert_eq!(v, vec![(q(&[-1, 1]), 2), (q(&[1, 0, 1]), 1)]);
        assert_eq!(factors_text(&f, &v, "x").ok().unwrap(), "2(x − 1)²(x² + 1)");
    }

    #[test]
    fn claims_of_irreducibility_are_read() {
        assert_eq!(irreducible_claim("x^(2)+1 は ℚ @gauss(x) で既約"), Some(("x^(2)+1", Some(('ℚ', Some("x".into()))))));
        assert_eq!(irreducible_claim("x^(2)+1 は ℝ 上既約"), Some(("x^(2)+1", Some(('ℝ', None)))));
        assert_eq!(irreducible_claim("x^(2)+1 は既約"), Some(("x^(2)+1", None)));
        assert_eq!(irreducible_claim("t^(2)+1 は {vec_F}_3 @gauss(t) で既約"), None);
    }
}
