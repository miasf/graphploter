//! 環の同型の文 $\mathbb Z[i]/(2+i)\cong\mathbb F_5$・$\mathbb R[x]/(x^2+1)\cong\mathbb C$・$\mathbb F_2[x]/(x^2+1)\not\cong\mathbb F_2\times\mathbb F_2$。
//!
//! 両辺を、これ以上は積に分けられない環（[`Part`]）の積に直して比べる。有限の環・体の上の有限次元の環は、局所環の積への分け方が
//! 順番を除いて 1 通りなので、並びが違えば同型でない。
//!
//! | 書き方 | 分け方 |
//! |---|---|
//! | $\mathbb Z/n\mathbb Z$ | 素数の冪ごと（中国剰余定理） |
//! | $\mathbb F_p[x]/(f)$ | $f=\prod g^e$（既約）ごとに $\mathbb F_{p^d}[t]/(t^e)$（$d=\deg g$） |
//! | $\mathbb Z[i]/(\alpha)$ | ガウス整数の素因数分解。$p\equiv1$ は $\mathbb Z/p^k$、$p\equiv3$ は $\mathbb F_{p^2}$、$1+i$ は別 |
//! | $\mathbb Z[\sqrt d]/I$ | 格子の指数 $D$。商が巡回なら $\mathbb Z/D\mathbb Z$ |
//! | $\mathbb Z[x]/(n,f)$・$\mathbb Z[x]/(f)$ | $n$ の素因数ごと・$f$ が 1 次か 2 次（判別式だけで決まる） |
//! | $\mathbb Q[x]/(f)$・$\mathbb R[x]/(f)$・$\mathbb C[x]/(f)$ | 既約な因子ごと。実数の根はスツルムの方法で数える |
//!
//! ここに無い書き方が片側にでもあれば、読まない（今までの道へ）

use super::ring::{self, Ring};
use crate::eval::Params;
use crate::exact::num::Rat;
use crate::exact::poly::{self, Poly};
use crate::parser::{Constant, Expr};
use crate::views::split_outside;

/// 積に分けた 1 つ
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Part {
    /// $\mathbb Z/p^k\mathbb Z$（k = 1 は $\mathbb F_p$）
    Cyclic(u64, u32),
    /// $\mathbb F_{p^d}[t]/(t^e)$（d = e = 1 は [`Part::Cyclic`]）
    Small(u64, u32, u32),
    /// $\mathbb Z[i]/(p^k)$（p ≡ 3、k ≥ 2）
    Galois(u64, u32),
    /// $\mathbb Z[i]/(1+i)^k$（k ≥ 3）
    Ramified(u32),
    Integers,
    /// $\mathbb Z[x]/(x^2+bx+c)$。判別式 $b^2-4c$ だけで決まる
    Order(i128),
    /// 数体 K（名前か、既約な多項式）と、$K[t]/(t^e)$ の e
    Number { field: String, degree: i64, e: u32 },
    Real(u32),
    Complex(u32),
    /// 多項式環
    Polynomials(String),
}

/// 答え
pub(super) enum Told {
    Text(String, Vec<String>),
    Kind(String, Vec<String>, Option<Ring>),
}

/// 数の上限（素因数分解・元の数）
const LARGE: i128 = 1_000_000_000_000;
const TRIES: u64 = 200_000;
const NOTE: &str = "≅ は環の同型と読み、両辺を体や局所環の積に分けて比べました";

type Found<T> = Option<T>;

fn primes(mut n: i128) -> Found<Vec<(u64, u32)>> {
    if !(1..=LARGE).contains(&n) {
        return None;
    }
    let mut out = Vec::new();
    let mut d = 2;
    while d * d <= n {
        let mut k = 0;
        while n % d == 0 {
            n /= d;
            k += 1;
        }
        if k > 0 {
            out.push((d as u64, k));
        }
        d += 1;
    }
    if n > 1 {
        out.push((n as u64, 1));
    }
    Some(out)
}

fn cyclic(n: i128) -> Found<Vec<Part>> {
    Some(primes(n)?.into_iter().map(|(p, k)| Part::Cyclic(p, k)).collect())
}

fn small(p: u64, d: u32, e: u32) -> Part {
    if (d, e) == (1, 1) { Part::Cyclic(p, 1) } else { Part::Small(p, d, e) }
}

/// $\mathbb F_p[x]/(f)$
fn over_prime(p: u64, f: &[u64]) -> Found<Vec<Part>> {
    let parts = ring::factor(f, p, TRIES)?;
    Some(parts.into_iter().map(|(g, e)| small(p, g.len() as u32 - 1, e as u32)).collect())
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

fn whole(r: &Rat) -> Found<i128> {
    r.to_string().parse().ok()
}

fn wholes(p: &Poly) -> Found<Vec<i128>> {
    (0..=p.deg().max(0) as usize).map(|k| whole(&p.coefficient(k))).collect()
}

/// 係数を p で割った余りに（p が分母を割れば None）
fn modulo(f: &Poly, p: u64) -> Found<Vec<u64>> {
    let mut out: Vec<u64> = (0..=f.deg().max(0) as usize).map(|k| {
        let c = f.coefficient(k);
        let (n, d) = (c.numerator().to_string().parse::<i128>().ok()?, c.denominator().to_string().parse::<i128>().ok()?);
        let at = |v: i128| v.rem_euclid(i128::from(p)) as u64;
        Some((u128::from(at(n)) * u128::from(ring::inverse_mod(at(d), p)?) % u128::from(p)) as u64)
    }).collect::<Option<_>>()?;
    while out.last() == Some(&0) {
        out.pop();
    }
    Some(out)
}

/// 平方因子を除いた数
fn squarefree(d: i128) -> Found<i128> {
    Some(primes(d.abs())?.into_iter().filter(|x| x.1 % 2 == 1).fold(d.signum(), |a, x| a * i128::from(x.0)))
}

fn square(d: i128) -> bool {
    d >= 0 && { let r = (d as f64).sqrt().round() as i128; r * r == d }
}

/// $\mathbb Q(\sqrt d)$（d は平方数でない）
fn quadratic(d: i128) -> Found<Part> {
    let d = squarefree(d)?;
    Some(Part::Number { field: if d == -1 { "ℚ(i)".into() } else { format!("ℚ(√{})", signed(d)) }, degree: 2, e: 1 })
}

fn signed(d: i128) -> String {
    if d < 0 { format!("(−{})", -d) } else { d.to_string() }
}

/// 判別式 d の 2 次の環
fn order(d: i128) -> Vec<Part> {
    if d == 1 { vec![Part::Integers, Part::Integers] } else { vec![Part::Order(d)] }
}

/// 重根の無い多項式の、実数の根の数（スツルムの方法）
fn real_roots(g: &Poly) -> usize {
    let mut chain = vec![g.clone(), g.deriv()];
    while let [.., a, b] = &chain[..] {
        if b.is_zero() {
            chain.pop();
            break;
        }
        let r = a.divrem(b).1.scale(&Rat::from(-1));
        chain.push(r);
    }
    let changes = |up: bool| {
        let signs: Vec<bool> = chain.iter().map(|p| (crate::exact::num::sign(&p.lc()) > 0) == (up || p.deg() % 2 == 0)).collect();
        signs.windows(2).filter(|w| w[0] != w[1]).count()
    };
    changes(false).saturating_sub(changes(true))
}

/// 体 `base` の上の $K[x]/(f)$
fn over_field(base: char, f: &Poly) -> Found<Vec<Part>> {
    let found = poly::factor(f, &crate::exact::Budget::new(200_000));
    if !found.complete {
        return None;
    }
    let mut out = Vec::new();
    for (g, e) in &found.factors {
        let n = g.deg();
        match base {
            'ℚ' => out.push(match n {
                1 => Part::Number { field: "ℚ".into(), degree: 1, e: *e },
                2 => {
                    let c = wholes(g)?;
                    let Part::Number { field, .. } = quadratic(c[1] * c[1] - 4 * c[0] * c[2])? else { return None };
                    Part::Number { field, degree: 2, e: *e }
                }
                _ => Part::Number { field: format!("ℚ[t]/({})", shown(&g.monic())?), degree: n, e: *e },
            }),
            'ℝ' => {
                let r = real_roots(g);
                out.extend(std::iter::repeat_n(Part::Real(*e), r));
                out.extend(std::iter::repeat_n(Part::Complex(*e), (n as usize - r) / 2));
            }
            _ => out.extend(std::iter::repeat_n(Part::Complex(*e), n as usize)),
        }
    }
    Some(out)
}

fn shown(p: &Poly) -> Found<String> {
    let mut out = String::new();
    for k in (0..=p.deg() as usize).rev() {
        let c = p.coefficient(k);
        let s = crate::exact::num::sign(&c);
        if s == 0 {
            continue;
        }
        let size = c.to_string().trim_start_matches('-').to_string();
        out.push_str(if s < 0 { if out.is_empty() { "−" } else { " − " } } else if out.is_empty() { "" } else { " + " });
        let x = match k {
            0 => String::new(),
            1 => "t".into(),
            _ => format!("t{}", ring::raised(k)),
        };
        out.push_str(&if x.is_empty() { size } else if size == "1" { x } else { format!("{size}{x}") });
    }
    Some(out)
}

// ---------------------------------------------------------------------------
// 文を読む
// ---------------------------------------------------------------------------

struct Reader<'a> {
    params: &'a Params,
    known: &'a dyn Fn(&str) -> Option<String>,
}

/// 係数の環と、添えた元
enum Base {
    Plain(char),
    /// $\mathbb F_q$
    Finite(u64),
    /// 文字の多項式環 K[x]
    Over(Box<Base>, String),
    /// $\mathbb Z[\sqrt d]$・$\mathbb Q(\sqrt d)$
    Root(char, i128),
}

/// 文字の代わりの名前
const LETTER: &str = "t′";

impl Reader<'_> {
    /// いちばん外の積
    /// 単数群の入った群の同型 $\mathbb F_9^\times\cong\mathbb Z/8\mathbb Z$・$(\mathbb Z[i]/(3))^\times\cong\mathbb Z/8\mathbb Z$ を、巡回群の積の文に。
    /// 体の単数群は巡回群。$(\mathbb Z/n\mathbb Z)^\times$ だけの行は、今までの道（`groups.rs`）のまま
    fn units(&self, line: &str, sign: char) -> Found<Told> {
        let mut hit = false;
        let mut sides = Vec::new();
        for s in split_outside(line, sign)? {
            let mut factors = Vec::new();
            for f in split_outside(&s.text, '×')? {
                let t = f.text.trim();
                let ring = t.strip_suffix("^(×)").or_else(|| t.strip_suffix("^(∗)")).map(str::trim).filter(|b| b.contains("@gauss(") || b.contains("{vec_F}_") || (self.known)(b).is_some());
                let Some(ring) = ring else {
                    factors.push(t.to_string());
                    continue;
                };
                for part in self.product(ring, 0)? {
                    factors.push(match part {
                        Part::Cyclic(p, k) => format!("(ℤ/{}ℤ)^(×)", p.checked_pow(k)?),
                        Part::Small(p, d, 1) => format!("ℤ/{}ℤ", p.checked_pow(d)?.checked_sub(1)?),
                        Part::Integers => "ℤ/2ℤ".into(),
                        Part::Order(-4) => "ℤ/4ℤ".into(),
                        Part::Order(-3) => "ℤ/6ℤ".into(),
                        Part::Order(d) if d < -4 => "ℤ/2ℤ".into(),
                        _ => return None,
                    });
                }
                hit = true;
            }
            // 単位元だけの群 𝔽₂^× は、ほかの因子があれば書かない
            let trivial = |f: &String| matches!(f.as_str(), "ℤ/1ℤ" | "(ℤ/2ℤ)^(×)");
            if factors.len() > 1 && !factors.iter().all(trivial) {
                factors.retain(|f| !trivial(f));
            }
            sides.push(factors.join("×"));
        }
        hit.then(|| Told::Text(sides.join(&sign.to_string()), vec!["^× は、逆元のある元の群（単数群）と読みました".into()]))
    }

    fn product(&self, text: &str, depth: usize) -> Found<Vec<Part>> {
        let mut out = Vec::new();
        for f in split_outside(text, '×')? {
            out.extend(self.factor(f.text.trim(), depth)?);
        }
        out.sort();
        Some(out)
    }

    fn factor(&self, text: &str, depth: usize) -> Found<Vec<Part>> {
        if depth > 6 {
            return None;
        }
        if let Some(right) = (self.known)(text) {
            return self.product(&right, depth + 1);
        }
        let chars: Vec<char> = text.chars().collect();
        // R/(f)^k の肩は、イデアル (f) の冪 (f^k)。(R/(f))^k は下の、環の積
        if let [top, by] = split_outside(text, '/')?.as_slice() {
            let by = by.text.trim();
            let c: Vec<char> = by.chars().collect();
            let end = crate::views::matching(&c, 0).filter(|end| c.first() == Some(&'(') && c.get(end + 1) == Some(&'^'));
            if let Some(end) = end {
                let (f, k): (String, String) = (c[1..end].iter().collect(), c[end + 2..].iter().collect());
                if f.contains(',') || k.trim_matches(['(', ')', ' ']).parse::<u32>().is_err() {
                    return None;
                }
                return self.factor(&format!("{}/(({f})^{k})", top.text.trim()), depth + 1);
            }
        }
        // 肩の数だけ並べる
        if let Some((body, k)) = text.strip_suffix(')').and_then(|t| t.rsplit_once("^(")).and_then(|(b, k)| Some((b.trim(), k.trim().parse::<usize>().ok()?))) {
            if !(1..=12).contains(&k) {
                return None;
            }
            let one = self.factor(body, depth + 1)?;
            return Some(std::iter::repeat_n(one, k).flatten().collect());
        }
        if chars.first() == Some(&'(') && crate::views::matching(&chars, 0) == Some(chars.len() - 1) {
            return self.product(&chars[1..chars.len() - 1].iter().collect::<String>(), depth + 1);
        }
        let halves = split_outside(text, '/')?;
        let base = self.base(halves.first()?.text.trim())?;
        match halves.as_slice() {
            [_] => self.alone(&base),
            [_, by] => self.quotient(&base, by.text.trim()),
            _ => None,
        }
    }

    fn base(&self, text: &str) -> Found<Base> {
        let plain = |t: &str| {
            let mut c = t.chars();
            c.next().filter(|x| "ℤℚℝℂ".contains(*x) && c.next().is_none())
        };
        if let Some(c) = plain(text) {
            return Some(Base::Plain(c));
        }
        if let Some(q) = text.strip_prefix("{vec_F}_") {
            let q = q.trim();
            let q = q.strip_prefix('(').and_then(|q| q.strip_suffix(')')).unwrap_or(q);
            if let Ok(q) = q.trim().parse::<u64>() {
                return (q > 1 && primes(i128::from(q))?.len() == 1).then_some(Base::Finite(q));
            }
        }
        let (head, arg) = match text.split_once("@gauss(") {
            Some((h, a)) => (h.trim(), a.trim_end().strip_suffix(')')?.trim()),
            // ℚ(√2)・ℚ(i)
            None => (text.strip_prefix('ℚ').map(|_| "ℚ")?, text.strip_prefix('ℚ')?.trim().strip_prefix('(')?.strip_suffix(')')?.trim()),
        };
        // 括弧が途中で閉じていれば、ほかの書き方
        let mut open = 0;
        if arg.chars().any(|c| { open += i32::from(c == '(') - i32::from(c == ')'); open < 0 }) {
            return None;
        }
        if arg == "i" {
            return plain(head).map(|c| if matches!(c, 'ℝ' | 'ℂ') { Base::Plain('ℂ') } else { Base::Root(c, -1) });
        }
        if let Some(d) = arg.strip_prefix("sqrt(").and_then(|a| a.strip_suffix(')')) {
            let d: i128 = d.replace([' ', '(', ')'], "").replace('−', "-").parse().ok()?;
            let c = plain(head).filter(|c| matches!(c, 'ℤ' | 'ℚ'))?;
            return (!square(d)).then_some(Base::Root(c, d));
        }
        let letter = arg.chars().count() == 1 && arg.chars().all(char::is_alphabetic) && !matches!(arg, "e") && !self.params.contains_key(arg);
        letter.then(|| Some(Base::Over(Box::new(self.base(head)?), arg.to_string())))?
    }

    fn alone(&self, base: &Base) -> Found<Vec<Part>> {
        Some(match base {
            Base::Plain('ℤ') => vec![Part::Integers],
            Base::Plain('ℚ') => vec![Part::Number { field: "ℚ".into(), degree: 1, e: 1 }],
            Base::Plain('ℝ') => vec![Part::Real(1)],
            Base::Plain(_) => vec![Part::Complex(1)],
            Base::Finite(q) => {
                let (p, d) = primes(i128::from(*q))?[0];
                vec![small(p, d, 1)]
            }
            Base::Over(b, _) => match (&**b, self.alone(b)?.as_slice()) {
                (Base::Plain(_) | Base::Finite(_), [one]) => vec![Part::Polynomials(name(one))],
                _ => return None,
            },
            Base::Root('ℤ', d) => order(4 * d),
            Base::Root(_, d) => vec![quadratic(*d)?],
        })
    }

    /// 式を、文字 `letter`（虚数単位なら $i$、$\sqrt d$ なら根号）の多項式に
    fn polynomial(&self, text: &str, letter: &str, root: Option<i128>) -> Found<Poly> {
        let e = crate::parser::parse_with(text, &crate::expand::names()).ok()?;
        let me = || Some(Expr::Var(LETTER.into()));
        let e = e.rewrite(&|x| match (x, root) {
            (Expr::Var(v), None) if v == letter => me(),
            (Expr::Const(Constant::I), Some(-1)) => me(),
            (Expr::Call(crate::functions::Func::Sqrt, a), Some(d)) if matches!(a.as_slice(), [Expr::Num(v)] if *v == d as f64) || matches!(a.as_slice(), [Expr::Neg(b)] if matches!(**b, Expr::Num(v) if -v == d as f64)) => me(),
            _ => None,
        });
        let t = crate::exact::term_in(&e, self.params, &[LETTER.to_string()])?;
        poly::to_poly(&t, LETTER)
    }

    fn quotient(&self, base: &Base, by: &str) -> Found<Vec<Part>> {
        // ℤ/nℤ
        if let (Base::Plain('ℤ'), Some(n)) = (base, by.strip_suffix('ℤ')) {
            let n = n.trim();
            let n = n.strip_prefix('(').and_then(|n| n.strip_suffix(')')).unwrap_or(n);
            return cyclic(n.trim().parse::<i128>().ok()?.abs());
        }
        let inside = by.strip_prefix('(')?.strip_suffix(')')?;
        let gens: Vec<String> = split_outside(inside, ',')?.into_iter().map(|g| g.text.trim().to_string()).collect();
        let read = |letter: &str, root: Option<i128>| gens.iter().map(|g| self.polynomial(g, letter, root)).collect::<Option<Vec<Poly>>>();
        match base {
            Base::Plain('ℤ') => cyclic(read("", None)?.iter().try_fold(0, |a, g| (g.deg() < 1).then_some(())
                .and_then(|()| Some(gcd(a, whole(&g.coefficient(0))?))))?),
            Base::Root('ℤ', d) => self.lattice(*d, &read("", Some(*d))?),
            Base::Over(b, x) => {
                let gens = read(x, None)?;
                match &**b {
                    Base::Plain('ℤ') => integral(&gens),
                    Base::Plain(c) => match gens.as_slice() {
                        [f] if f.deg() >= 1 => over_field(*c, f),
                        _ => None,
                    },
                    Base::Finite(p) if ring::is_prime(*p) => modular(*p, &gens),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// $\mathbb Z[\sqrt d]$ のイデアルで割った環
    fn lattice(&self, d: i128, gens: &[Poly]) -> Found<Vec<Part>> {
        let mut rows: Vec<(i128, i128)> = Vec::new();
        for g in gens {
            let g = g.divrem(&Poly::new(vec![Rat::from(i64::try_from(-d).ok()?), Rat::from(0), Rat::from(1)])).1;
            let (a, b) = (whole(&g.coefficient(0))?, whole(&g.coefficient(1))?);
            if a.abs().max(b.abs()) > 1_000_000_000 || d.abs() > 1_000_000 {
                return None;
            }
            // α と √d α
            rows.extend([(a, b), (b * d, a)]);
        }
        let g = rows.iter().fold(0, |g, r| gcd(gcd(g, r.0), r.1));
        let mut index = 0;
        for (k, r) in rows.iter().enumerate() {
            for s in &rows[k + 1..] {
                index = gcd(index, r.0 * s.1 - r.1 * s.0);
            }
        }
        if index == 0 {
            return None;
        }
        if g == 1 {
            return cyclic(index);
        }
        if d != -1 {
            // (n) で、n に平方因子が無いとき
            let n = primes(g)?;
            if index != g * g || n.iter().any(|x| x.1 > 1) {
                return None;
            }
            let parts = n.into_iter().map(|(p, _)| over_prime(p, &[(-d).rem_euclid(i128::from(p)) as u64, 0, 1]));
            return Some(parts.collect::<Option<Vec<_>>>()?.concat());
        }
        // ガウス整数: 指数 = ノルム、g = 整数の公約数
        let mut out = Vec::new();
        for (p, n) in primes(index)? {
            let mut both = 0;
            let mut rest = g;
            while rest % i128::from(p) == 0 {
                rest /= i128::from(p);
                both += 1;
            }
            match p % 4 {
                1 => out.extend([both, n - both].into_iter().filter(|k| *k > 0).map(|k| Part::Cyclic(p, k))),
                3 => out.push(if n == 2 { Part::Small(p, 2, 1) } else { Part::Galois(p, n / 2) }),
                _ => out.push(match n {
                    1 => Part::Cyclic(2, 1),
                    2 => Part::Small(2, 1, 2),
                    k => Part::Ramified(k),
                }),
            }
        }
        Some(out)
    }
}

/// $\mathbb F_p[x]/(f,g,\dots)$
fn modular(p: u64, gens: &[Poly]) -> Found<Vec<Part>> {
    let g = gens.iter().try_fold(Vec::new(), |a, f| Some(ring::pgcd(&a, &modulo(f, p)?, p)))?;
    match g.len() {
        0 => Some(vec![Part::Polynomials(ring::field_name(p))]),
        1 => Some(Vec::new()),
        _ => over_prime(p, &g),
    }
}

/// $\mathbb Z[x]/(n,f,\dots)$
fn integral(gens: &[Poly]) -> Found<Vec<Part>> {
    let coefficients = gens.iter().map(wholes).collect::<Option<Vec<_>>>()?;
    let n = coefficients.iter().filter(|c| c.len() == 1).fold(0, |a, c| gcd(a, c[0]));
    let real: Vec<&Vec<i128>> = coefficients.iter().filter(|c| c.len() > 1).collect();
    if let ([f], true) = (real.as_slice(), real.len() == 1) {
        let lead = f[f.len() - 1];
        match (f.len(), lead.abs() == 1, n) {
            (2, true, 0) => return Some(vec![Part::Integers]),
            (2, true, n) => return cyclic(n),
            (3, true, 0) => return Some(order(f[1] * f[1] - 4 * f[0] * f[2])),
            _ => {}
        }
    }
    let ps = primes(n)?;
    if ps.iter().any(|x| x.1 > 1) {
        return None;
    }
    Some(ps.into_iter().map(|(p, _)| modular(p, gens)).collect::<Option<Vec<_>>>()?.concat())
}

// ---------------------------------------------------------------------------
// 比べる・書く
// ---------------------------------------------------------------------------

fn count(v: &[Part]) -> Option<i128> {
    v.iter().try_fold(1i128, |a, p| {
        let n = match p {
            Part::Cyclic(p, k) => i128::from(*p).checked_pow(*k)?,
            Part::Small(p, d, e) => i128::from(*p).checked_pow(d * e)?,
            Part::Galois(p, k) => i128::from(*p).checked_pow(2 * k)?,
            Part::Ramified(k) => 1i128.checked_shl(*k)?,
            _ => return None,
        };
        a.checked_mul(n)
    })
}

fn nilpotent(p: &Part) -> bool {
    match p {
        Part::Cyclic(_, k) | Part::Galois(_, k) | Part::Ramified(k) | Part::Small(_, _, k) | Part::Real(k) | Part::Complex(k) | Part::Number { e: k, .. } => *k > 1,
        Part::Order(d) => *d == 0,
        Part::Integers | Part::Polynomials(_) => false,
    }
}

fn name(p: &Part) -> String {
    let power = |k: u32| if k == 1 { "t".to_string() } else { format!("t{}", ring::raised(k as usize)) };
    let thick = |k: &str, e: u32| if e == 1 { k.to_string() } else { format!("{k}[t]/({})", power(e)) };
    match p {
        Part::Cyclic(p, 1) => ring::field_name(*p),
        Part::Cyclic(p, k) => format!("ℤ/{}ℤ", i128::from(*p).pow(*k)),
        Part::Small(p, d, e) => thick(&ring::field_name(p.pow(*d)), *e),
        Part::Galois(p, k) => format!("ℤ[i]/({})", i128::from(*p).pow(*k)),
        Part::Ramified(k) => format!("ℤ[i]/((1+i){})", ring::raised(*k as usize)),
        Part::Integers => "ℤ".into(),
        Part::Order(0) => "ℤ[t]/(t²)".into(),
        Part::Order(-4) => "ℤ[i]".into(),
        Part::Order(d) if square(*d) => {
            let r = (*d as f64).sqrt().round() as i128;
            format!("ℤ[t]/(t(t − {r}))")
        }
        Part::Order(d) if d % 4 == 0 => format!("ℤ[√{}]", signed(d / 4)),
        Part::Order(d) => format!("ℤ[(1+√{})/2]", signed(*d)),
        Part::Number { field, e, .. } => thick(field, *e),
        Part::Real(e) => thick("ℝ", *e),
        Part::Complex(e) => thick("ℂ", *e),
        Part::Polynomials(k) => format!("{k}[t]"),
    }
}

fn names(v: &[Part]) -> String {
    let cyclic = |p: &Part| if let Part::Cyclic(p, _) = p { Some(*p) } else { None };
    if v.is_empty() {
        return "零環（元 0 だけ）".into();
    }
    if let Some(ps) = v.iter().map(cyclic).collect::<Option<Vec<_>>>() {
        if v.len() > 1 && ps.windows(2).all(|w| w[0] != w[1]) {
            return format!("ℤ/{}ℤ", count(v).unwrap_or(0));
        }
    }
    v.iter().map(name).collect::<Vec<_>>().join(" × ")
}

/// 同型か（並びは小さい順。決められなければ None）と、違うときの理由
fn same(a: &[Part], b: &[Part]) -> (Option<bool>, String) {
    if a == b {
        return (Some(true), String::new());
    }
    if let (Some(m), Some(n)) = (count(a), count(b)) {
        if m != n {
            return (Some(false), format!("元の数が {m} 個と {n} 個で違います"));
        }
    }
    if a.iter().any(nilpotent) != b.iter().any(nilpotent) {
        return (Some(false), format!("何乗かすると 0 になる 0 でない元が、{}だけにあります", if a.iter().any(nilpotent) { "左" } else { "右" }));
    }
    if a.len() != b.len() {
        return (Some(false), format!("積に分けた因子の数が {} 個と {} 個で違います", a.len(), b.len()));
    }
    // 次数の同じ 3 次以上の数体は、多項式が違っても同じ体のことがある
    let mut rest = b.to_vec();
    let mut left = Vec::new();
    for p in a {
        match rest.iter().position(|q| q == p) {
            Some(k) => { rest.remove(k); }
            None => left.push(p.clone()),
        }
    }
    let sizes = |v: &[Part]| {
        let mut s: Vec<(i64, u32)> = v.iter().filter_map(|p| if let Part::Number { degree, e, .. } = p { Some((*degree, *e)) } else { None }).collect();
        s.sort_unstable();
        s
    };
    let (m, n) = (sizes(&left), sizes(&rest));
    if m.len() == left.len() && m == n && m.iter().all(|x| x.0 > 2) {
        return (None, "次数の同じ数体が同じ体かは、まだ調べられません".into());
    }
    (Some(false), "分けた因子が違います".into())
}

fn field(v: &[Part]) -> bool {
    matches!(v, [Part::Cyclic(_, 1) | Part::Small(_, _, 1) | Part::Number { e: 1, .. } | Part::Real(1) | Part::Complex(1)])
}

/// 位数 $p^d$ の体を、$\mathbb F_p[t]/(f)$ で
fn finite_field(p: u64, d: u32) -> Option<Ring> {
    let size = p.checked_pow(d).filter(|q| *q <= 4096)?;
    let f = (0..size).find_map(|low| {
        let mut f = ring::digits(low, p);
        f.resize(d as usize, 0);
        f.push(1);
        ring::factor(&f, p, TRIES).is_some_and(|v| v.len() == 1 && v[0].1 == 1).then_some(f)
    })?;
    Ring::poly(p, &f, "t")
}

/// ここで読む行の答え
pub(super) fn read(line: &str, params: &Params, known: &dyn Fn(&str) -> Option<String>) -> Option<Told> {
    let r = Reader { params, known };
    let sign = if line.contains('≇') { '≇' } else { '≅' };
    if line.contains(sign) && (line.contains("^(×)") || line.contains("^(∗)")) {
        return r.units(line, sign);
    }
    // ℚ[x]/(f) は体・ℤ[i]/(3) は整域
    if let Some((ring, word)) = line.split_once('は').map(|(r, w)| (r.trim(), w.trim().trim_end_matches("です").trim_end_matches("である"))) {
        if ["体", "整域"].contains(&word) && ring.contains('/') && ["ℚ @gauss(", "ℝ @gauss(", "ℂ @gauss(", "ℤ @gauss("].iter().any(|w| ring.starts_with(w)) {
            let v = r.product(ring, 0)?;
            // 体の上の有限次元の環・有限の環では、整域と体は同じ
            let truth = field(&v) || word == "整域" && match v.as_slice() {
                [Part::Integers | Part::Polynomials(_)] => true,
                [Part::Order(d)] => !square(*d),
                _ => false,
            };
            return Some(Told::Kind(format!("{}: 環として {} と同型です", if truth { "成り立つ（真）" } else { "成り立たない（偽）" }, names(&v)), Vec::new(), None));
        }
    }
    if line.contains(sign) {
        // ℤ/6ℤ ≅ ℤ/2ℤ × ℤ/3ℤ だけの行は、群の同型（`groups.rs`）
        if !line.contains("@gauss(") && !line.contains("{vec_F}_") && !line.contains("ℚ(") {
            return None;
        }
        if line.contains(|c| "∀∃⇒⇔∧∨¬=;".contains(c)) || line.contains("@forall") || line.contains("@exists") {
            return None;
        }
        let sides = split_outside(line, sign)?;
        let sides: Vec<Vec<Part>> = sides.iter().map(|s| r.product(s.text.trim(), 0)).collect::<Option<_>>()?;
        let (first, rest) = sides.split_first().filter(|s| !s.1.is_empty())?;
        if sign == '≇' && rest.len() > 1 {
            return None;
        }
        let mut open = None;
        for s in rest {
            let (t, why) = same(first, s);
            match t {
                Some(true) => {}
                Some(false) => {
                    let head = if sign == '≇' { "成り立つ（真）" } else { "成り立たない（偽）" };
                    return Some(Told::Kind(format!("{head}: 左は {}、右は {} で、環として同型ではありません（{why}）", names(first), names(s)), vec![NOTE.into()], None));
                }
                None => open = Some(why),
            }
        }
        if let Some(why) = open {
            return Some(Told::Kind(format!("真偽は決められません（{why}）"), vec![NOTE.into()], None));
        }
        let head = if sign == '≇' { "成り立たない（偽）" } else { "成り立つ（真）" };
        return Some(Told::Kind(format!("{head}: どちらも環として {} と同型です", names(first)), vec![NOTE.into()], None));
    }
    // 元の数 |ℤ[i]/(2+i)|
    let chars: Vec<char> = line.chars().collect();
    for head in ["abs(", "{count} (", "{count}("] {
        let Some(at) = line.find(head) else { continue };
        let open = line[..at].chars().count() + head.chars().count() - 1;
        let close = crate::views::matching(&chars, open)?;
        let inside: String = chars[open + 1..close].iter().collect();
        if !inside.contains("@gauss(") && !inside.contains("{vec_F}_") {
            continue;
        }
        let put = match r.product(&inside, 0) {
            Some(v) => count(&v)?.to_string(),
            // 文字の入った ℤ[i]/(α) の元の数は、ノルム
            None => {
                let a = inside.trim().strip_prefix("ℤ @gauss(i)")?.trim_start().strip_prefix('/')?.trim();
                let a = a.strip_prefix('(')?.strip_suffix(')')?;
                split_outside(a, ',').filter(|p| p.len() == 1)?;
                format!("(abs({a}))^(2)")
            }
        };
        let text = format!("{}{put}{}", line[..at].to_string(), chars[close + 1..].iter().collect::<String>());
        return Some(Told::Text(text, vec!["ℤ[i]/(α) の元の数は、ノルム |α|² です（α ≠ 0）".into()].into_iter().filter(|_| put.contains("abs")).collect()));
    }
    // 環だけの行: 𝔽₄・ℤ[i]/(α)
    let halves = split_outside(line, '/')?;
    match (r.base(halves.first()?.text.trim())?, halves.len()) {
        (Base::Finite(q), 1) if !ring::is_prime(q) => {
            let (p, d) = primes(i128::from(q))?[0];
            let made = finite_field(p, d)?;
            Some(Told::Kind(format!("{}（元 {q} 個の体。{} で作れます）", ring::field_name(q), made.name()), Vec::new(), Some(made)))
        }
        (Base::Root('ℤ', d), 2) => {
            let v = r.product(line, 0)?;
            let n = count(&v)?;
            let root = if d == -1 { "i".to_string() } else { format!("√{}", signed(d)) };
            let by = halves[1].text.replace(&format!("sqrt({d})"), &root).replace('-', "−");
            let kind = format!("ℤ[{root}]/{}（元 {n} 個の{}。環として {} と同型）", by.trim(), if field(&v) { "体" } else { "環" }, names(&v));
            let made = match v.as_slice() {
                [Part::Small(p, 2, 1)] if d == -1 => Ring::poly(*p, &[1, 0, 1], "i"),
                v if names(v).starts_with("ℤ/") && v.iter().all(|p| matches!(p, Part::Cyclic(..))) || matches!(v, [Part::Cyclic(_, 1)]) => u64::try_from(n).ok().map(Ring::modulo),
                _ => None,
            };
            Some(Told::Kind(kind, Vec::new(), made.filter(|r| r.order <= 4096)))
        }
        _ => None,
    }
}
