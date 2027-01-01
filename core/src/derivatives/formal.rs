//! 多項式の環の元と宣言した $f\in\mathbb F_p[X]$ の、**形式微分**と、その中の等式。
//!
//! 宣言の行 $f\in\mathbb F_3[X]$（$f,g\in\dots$・$f\in K[X]$・$f\in(\mathbb Z/3\mathbb Z)[X]$ も）があると、$f(X)=X^3+2X$ は実数の関数でなく
//! 環の元なので、係数は環の中で計算する: $f'(X)=3X^2+2=2$、$(f^3)'=3f^2f'=0$。微分の書き方 $f'$・$Df$・$D(fg)$・$\frac{df}{dX}$・$(fg)'$ は、
//! どれも同じ 1 つの演算（$X^k\mapsto kX^{k-1}$）。
//!
//! | 行 | 道 |
//! |---|---|
//! | $\mathbb F_p[X]$ で、使う名前が全部決まっている | 決める行に環を付けた形 `f(X)=…∈{vec_F}_3 @gauss(X)` に直し、[`crate::rings`] の多項式の計算へ |
//! | 決めていない $f$ のある等式 $(f^p)'=0$・$(fg)'=f'g+fg'$ | $f,f',f'',\dots$ を別々の文字にした多項式（[`Field`]）で比べる。違えば小さい多項式を入れて反例を探す |
//! | $\mathbb Q[X]$・$\mathbb Z[X]$・$\mathbb R[X]$・$\mathbb Z/6\mathbb Z[X]$（文字が座標でないとき） | 同じ計算を、分数か $n$ で割った余りで |
//!
//! 決めていない $f$ の $k$ 階の導関数は、係数が $k!$ の倍数なので、$n\mid k!$（$p$ なら $k\ge p$）で 0。
//! $f'=0$ から $f$ が定数とは言わない（$\mathbb F_3$ の $X^3$）

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use super::{answer, taken, Answer};
use crate::eval::Params;
use crate::exact::num::{as_int, Int, Rat};
use crate::generic::Scan;
use crate::parser::{BinOp, Expr, Tok};
use crate::textbook::Sheet;
use crate::views::{unwritten, written};

/// 項の数の目安（超えたら、この計算はやめて今までの道へ）
const TERMS: usize = 20_000;

/// 係数の環と文字
#[derive(Clone, Debug, PartialEq)]
struct Ring {
    /// 0 なら標数 0（ℤ・ℚ・ℝ・ℂ）、そうでなければ $\mathbb Z/n\mathbb Z$
    n: u64,
    letter: String,
    /// 画面に出す名前 `𝔽₃[X]`
    name: String,
    /// `rings` の段が読む文（素数のとき）
    text: String,
}

/// 係数の体の文 `t` を読む。`{vec_F}_3`・`{vec_F}_(p)`・`(ℤ/3ℤ)`・`ℚ`・それに付けた名前
fn field(t: &str, sheet: &Sheet, depth: usize) -> Option<(u64, String)> {
    let t = t.trim();
    let bare = t.strip_prefix('(').and_then(|r| r.strip_suffix(')')).filter(|r| !r.contains('(')).unwrap_or(t).trim();
    let whole = |t: &str| -> Option<u64> {
        let t = t.trim().trim_start_matches('(').trim_end_matches(')').trim();
        t.parse().ok().or_else(|| sheet.params.get(&unwritten(t)).filter(|v| v.im == 0.0 && v.re.fract() == 0.0 && (2.0..1e15).contains(&v.re)).map(|v| v.re as u64))
    };
    if let Some(p) = bare.strip_prefix("{vec_F}_") {
        let p = whole(p)?;
        return crate::rings::ring::is_prime(p).then(|| (p, crate::rings::ring::field_name(p)));
    }
    if let Some(n) = bare.strip_prefix("ℤ/").and_then(|r| r.trim_end().strip_suffix('ℤ')) {
        let n = whole(n).filter(|n| *n > 1)?;
        return Some((n, if crate::rings::ring::is_prime(n) { crate::rings::ring::field_name(n) } else { format!("(ℤ/{n}ℤ)") }));
    }
    if ["ℤ", "ℚ", "ℝ", "ℂ"].contains(&bare) {
        return Some((0, bare.into()));
    }
    let named = depth > 0 && Scan::new(bare)?.len_tokens() == 1;
    let right = sheet.lines.iter().filter(|_| named).find_map(|l| l.split_once('=').filter(|(h, r)| h.trim() == bare && !r.contains('=')))?.1;
    field(right, sheet, depth - 1)
}

/// 宣言の行 `f,g∈ {vec_F}_3 @gauss(X)` の、名前と環
fn declared(line: &str, sheet: &Sheet) -> Option<(Vec<String>, Ring)> {
    let (names, right) = line.split_once('∈')?;
    if names.contains(['=', '(', '⦃', '@', '¬']) || right.contains(['∈', '=', '⦃', '/', ',']) && !right.trim_start().starts_with("(ℤ/") && !right.trim_start().starts_with("ℤ/") {
        return None;
    }
    // 名前 K の後ろの [X] は、角括弧のまま届く
    let right = right.trim();
    let (coefficients, letter) = match right.strip_suffix(')').and_then(|r| r.rsplit_once("@gauss(")) {
        Some(p) => p,
        None => right.strip_suffix(']')?.rsplit_once('[')?,
    };
    let letter = Scan::new(letter).filter(|s| s.len_tokens() == 1).and_then(|s| if let Some(Tok::Var(v)) = s.tok(0) { Some(v.clone()) } else { None })?;
    let names = names.split(',').map(|n| Scan::new(n).filter(|s| s.len_tokens() == 1).and_then(|s| if let Some(Tok::Var(v)) = s.tok(0) { Some(v.clone()) } else { None })).collect::<Option<Vec<_>>>()?;
    let (n, name) = field(coefficients, sheet, 3)?;
    let own = if n > 0 && crate::rings::ring::is_prime(n) {
        // スライダー p の名前は残す（p が変わったら計算し直すため）
        let c = coefficients.trim();
        if c.starts_with("{vec_F}_") { c.to_string() } else { format!("{{vec_F}}_{n}") }
    } else {
        String::new()
    };
    Some((names, Ring { n, name: format!("{name}[{}]", crate::expand::screen_name(&letter)), text: format!("{own} @gauss({})", written(&letter)), letter }))
}

/// 文の中の名前 `v` を `to` に替える
fn renamed(text: &str, v: &str, to: &str) -> String {
    let Some(s) = Scan::new(text).filter(|_| v != to) else { return text.into() };
    let (mut out, mut from) = (String::new(), 0);
    for k in s.uses(v) {
        out += &s.chars(from, s.start(k));
        out += to;
        from = s.end(k);
    }
    out + &s.chars(from, s.len())
}

/// 微分の書き方 `f'`・`Df`・`D^2(fg)`・`(fg)'`・`@diff(X,2) f`・`\frac{df}{dX}(2)` を、`f'`・`(@diff(X) (…))` の 2 つの形に。
/// `own_d` は、$D$ を自分で決めた一覧
fn unified(text: &str, names: &[String], letter: &str, own_d: bool) -> Option<String> {
    let s = Scan::new(text)?;
    let n = s.len_tokens();
    let var = |k: usize| if let Some(Tok::Var(v)) = s.tok(k) { Some(v.as_str()) } else { None };
    let mine = |k: usize| var(k).filter(|v| names.iter().any(|m| m == v));
    let whole = |k: usize| if let Some(Tok::Num(v)) = s.tok(k) { (v.fract() == 0.0 && (1.0..=60.0).contains(v)).then_some(*v as usize) } else { None };
    // 肩の回数 ^(2) と、その次の字句
    let times = |k: usize| -> (usize, usize) {
        if s.tok(k) != Some(&Tok::Caret) {
            return (1, k);
        }
        if s.tok(k + 1) == Some(&Tok::LParen) && s.close(k + 1) == Some(k + 3) {
            return whole(k + 2).map_or((0, k), |m| (m, k + 4));
        }
        whole(k + 1).map_or((0, k), |m| (m, k + 2))
    };
    let wrapped = |m: usize, body: String| format!("({}({body}))", format!("@diff({}) ", written(letter)).repeat(m));
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    while k < n {
        // 微分の頭: 何回か・掛かる相手の始まり
        let head = match s.tok(k)? {
            Tok::Var(d) if d == "D" && !own_d => {
                let (m, mut j) = times(k + 1);
                if s.tok(j) == Some(&Tok::Sub) && s.close(j + 1) == Some(j + 3) && var(j + 2) == Some(letter) {
                    j += 4;
                }
                (m > 0).then_some((m, j))
            }
            Tok::Op(o) if o == "diff" => {
                let (mut m, mut j) = (0, k);
                while matches!(s.tok(j), Some(Tok::Op(o)) if o == "diff") {
                    let e = s.close(j + 1)?;
                    let by = s.arguments(j + 1, e);
                    if unwritten(by.first()?.trim()) != letter {
                        return None;
                    }
                    m += by.get(1).map_or(Some(1), |t| t.trim().parse::<usize>().ok())?;
                    j = e + 1;
                }
                Some((m, j))
            }
            _ => None,
        };
        if let Some((m, j)) = head {
            // f・f(X)・f(2)・(…) のどれか。後ろに積が続く d/dX の相手は、今までどおり積の全体
            let (body, end) = if mine(j).is_some() {
                let call = (s.tok(j + 1) == Some(&Tok::LParen)).then(|| s.close(j + 1)).flatten();
                let at = call.map(|e| s.chars(s.start(j + 1), s.end(e)));
                let inner = call.is_some_and(|e| (j + 2..e).any(|i| var(i) == Some(letter)) && e != j + 3);
                if inner {
                    // f(X^2) は、中の式ごと微分する
                    (wrapped(m, s.chars(s.start(j), s.end(call?))), call?)
                } else {
                    (format!("{}{}{}", written(mine(j)?), "'".repeat(m), at.filter(|_| call != Some(j + 3) || var(j + 2) != Some(letter)).unwrap_or_default()), call.unwrap_or(j))
                }
            } else if s.tok(j) == Some(&Tok::LParen) {
                let e = s.close(j)?;
                let inside = unified(&s.chars(s.end(j), s.start(e)), names, letter, own_d).unwrap_or_else(|| s.chars(s.end(j), s.start(e)));
                // (f)' は f'
                let alone = Scan::new(&inside).filter(|i| i.len_tokens() == 1).and_then(|i| if let Some(Tok::Var(v)) = i.tok(0) { names.contains(v).then(|| written(v)) } else { None });
                (alone.map_or_else(|| wrapped(m, inside), |f| format!("{f}{}", "'".repeat(m))), e)
            } else if matches!(s.tok(k), Some(Tok::Op(_))) {
                // d/dX X^3: 次の + − = までの積
                let e = super::ratio::body_end(&s, j).checked_sub(1).filter(|e| *e >= j)?;
                (wrapped(m, s.chars(s.start(j), s.end(e))), e)
            } else {
                return None;
            };
            out += &s.chars(from, s.start(k));
            out += &body;
            from = s.end(end);
            k = end + 1;
            continue;
        }
        // 点での値 @at(@diff(X) f(X),X,3) は f'(3)
        if matches!(s.tok(k), Some(Tok::Op(o)) if o == "at") {
            let e = s.close(k + 1)?;
            let [body, v, a]: [String; 3] = s.arguments(k + 1, e).try_into().ok()?;
            let body = unified(&body, names, letter, own_d)?;
            let b = Scan::new(&body)?;
            let (f, stop) = (matches!(b.tok(0), Some(Tok::Var(f)) if names.contains(f)), b.after_primes(0));
            let whole = b.len_tokens() == stop || b.len_tokens() == stop + 3 && b.tok(stop) == Some(&Tok::LParen) && matches!(b.tok(stop + 1), Some(Tok::Var(x)) if x == letter);
            if !f || !whole || unwritten(v.trim()) != letter {
                return None;
            }
            out += &s.chars(from, s.start(k));
            out += &format!("{}({a})", b.until(stop).trim());
            from = s.end(e);
            k = e + 1;
            continue;
        }
        // (fg)'・f(X)'
        if s.tok(k) == Some(&Tok::LParen) {
            let e = s.close(k)?;
            let to = s.after_primes(e);
            if to > e + 1 {
                let called = k > 0 && mine(k - 1).is_some();
                let start = if called { k - 1 } else { k };
                let inside = s.chars(s.start(start), s.end(e));
                let inside = unified(&inside, names, letter, own_d).unwrap_or(inside);
                out += &s.chars(from, s.start(start).max(from));
                out += &wrapped(to - e - 1, inside);
                from = s.end(to - 1);
                k = to;
                continue;
            }
        }
        k += 1;
    }
    Some(out + &s.chars(from, s.len()))
}

/// 単項式: 文字と指数。決めていない多項式 $f$ の $k$ 階の導関数は、文字 `(f, k)`
type Mono = BTreeMap<(String, usize), u32>;
type Poly = BTreeMap<Mono, Rat>;

struct Field<'a> {
    ring: &'a Ring,
    params: &'a Params,
    /// 決めた多項式の、引数と右辺
    known: BTreeMap<String, (Option<String>, Expr)>,
    /// 宣言だけの多項式
    unknown: Vec<String>,
}

fn constant(v: Rat) -> Poly {
    if v == Rat::ZERO { Poly::new() } else { [(Mono::new(), v)].into() }
}

impl Field<'_> {
    /// 係数を環の中の値に。分母が割り切れなければ None
    fn coefficient(&self, v: Rat) -> Option<Rat> {
        if self.ring.n == 0 {
            return Some(v);
        }
        let n = Int::from(self.ring.n);
        let rest = |v: Int| u64::try_from(&(((v % &n) + &n) % &n)).ok();
        let (top, low) = v.into_parts();
        let low = rest(Int::from(low))?;
        let inverse = if low == 1 { 1 } else { crate::rings::ring::inverse_mod(low, self.ring.n)? };
        rest(top * Int::from(inverse)).map(|r| Rat::from(Int::from(r)))
    }

    fn sum(&self, a: Poly, b: &Poly, by: &Rat) -> Option<Poly> {
        let mut out = a;
        for (m, c) in b {
            let v = out.remove(m).unwrap_or(Rat::ZERO) + c * by;
            let v = self.coefficient(v)?;
            if v != Rat::ZERO {
                out.insert(m.clone(), v);
            }
        }
        Some(out)
    }

    fn product(&self, a: &Poly, b: &Poly) -> Option<Poly> {
        if a.len() * b.len() > TERMS * 50 {
            return None;
        }
        let mut out = Poly::new();
        for (m, c) in a {
            for (n, d) in b {
                let mut mono = m.clone();
                n.iter().for_each(|(s, k)| *mono.entry(s.clone()).or_insert(0) += k);
                let v = self.coefficient(out.remove(&mono).unwrap_or(Rat::ZERO) + c * d)?;
                if v != Rat::ZERO {
                    out.insert(mono, v);
                }
            }
        }
        (out.len() <= TERMS).then_some(out)
    }

    fn power(&self, a: &Poly, mut k: u64) -> Option<Poly> {
        if a.len() == 1 && a.values().all(|c| *c == Rat::ONE) {
            return Some(a.iter().map(|(m, c)| Some((m.iter().map(|(s, e)| Some((s.clone(), u32::try_from(u64::from(*e) * k).ok()?))).collect::<Option<Mono>>()?, c.clone()))).collect::<Option<Poly>>()?);
        }
        let (mut out, mut base) = (constant(Rat::ONE), a.clone());
        while k > 0 {
            if k & 1 == 1 {
                out = self.product(&out, &base)?;
            }
            k >>= 1;
            if k > 0 {
                base = self.product(&base, &base)?;
            }
        }
        Some(out)
    }

    fn letter(&self) -> (String, usize) {
        (String::new(), 0)
    }

    /// $n\mid k!$（$k$ 階の導関数が、どの多項式でも 0）
    fn gone(&self, k: usize) -> bool {
        self.ring.n > 0 && (1..=k as u64).try_fold(1u64, |a, b| { let v = (u128::from(a) * u128::from(b) % u128::from(self.ring.n)) as u64; (v != 0).then_some(v) }).is_none()
    }

    fn slope(&self, a: &Poly) -> Option<Poly> {
        let mut out = Poly::new();
        for (m, c) in a {
            for (s, e) in m {
                let mut rest = m.clone();
                if *e == 1 { rest.remove(s); } else { rest.insert(s.clone(), e - 1); }
                if *s != self.letter() {
                    if self.gone(s.1 + 1) {
                        continue;
                    }
                    *rest.entry((s.0.clone(), s.1 + 1)).or_insert(0) += 1;
                }
                out = self.sum(out, &[(rest, c * Rat::from(Int::from(*e)))].into(), &Rat::ONE)?;
            }
        }
        Some(out)
    }

    /// $f$ の $X$ に多項式を入れる（決めていない多項式の残る式には入れない）
    fn put(&self, f: &Poly, at: &Poly) -> Option<Poly> {
        if at.len() == 1 && at.get(&[(self.letter(), 1)].into()) == Some(&Rat::ONE) {
            return Some(f.clone());
        }
        f.iter().try_fold(Poly::new(), |s, (m, c)| {
            let k = match m.len() {
                0 => 0,
                1 => *m.get(&self.letter())?,
                _ => return None,
            };
            self.sum(s, &self.power(at, u64::from(k))?, c)
        })
    }

    fn named(&self, name: &str, depth: usize) -> Option<Poly> {
        if let Some((_, body)) = self.known.get(name).filter(|_| depth > 0) {
            return self.value(body, depth - 1);
        }
        self.unknown.iter().any(|u| u == name).then(|| [([((name.to_string(), 0), 1)].into(), Rat::ONE)].into())
    }

    fn value(&self, e: &Expr, depth: usize) -> Option<Poly> {
        let sub = |e: &Expr| self.value(e, depth);
        let times = |a: Poly, k: usize| (0..k).try_fold(a, |a, _| self.slope(&a));
        Some(match e {
            Expr::Num(v) => constant(self.coefficient(Rat::from(Int::from((v.fract() == 0.0 && v.abs() < 9e15).then_some(*v as i64)?)))?),
            Expr::Var(v) if *v == self.ring.letter => [([(self.letter(), 1)].into(), Rat::ONE)].into(),
            Expr::Var(v) => match self.params.get(v) {
                Some(p) => constant(self.coefficient(Rat::from(Int::from((p.im == 0.0 && p.re.fract() == 0.0 && p.re.abs() < 9e15).then_some(p.re as i64)?)))?),
                None => self.named(v, depth)?,
            },
            Expr::Prime { name, order } => times(self.named(name, depth)?, *order as usize)?,
            Expr::Apply { name, primes, args } => {
                let [a] = args.as_slice() else { return None };
                self.put(&times(self.named(name, depth)?, *primes as usize)?, &sub(a)?)?
            }
            Expr::Neg(a) => self.sum(Poly::new(), &sub(a)?, &-Rat::ONE)?,
            Expr::Binder { op, var, args, body } if op == "diff" && *var == self.ring.letter && args.is_empty() => self.slope(&sub(body)?)?,
            Expr::Bin(BinOp::Add, a, b) => self.sum(sub(a)?, &sub(b)?, &Rat::ONE)?,
            Expr::Bin(BinOp::Sub, a, b) => self.sum(sub(a)?, &sub(b)?, &-Rat::ONE)?,
            Expr::Bin(BinOp::Mul, a, b) => self.product(&sub(a)?, &sub(b)?)?,
            Expr::Bin(BinOp::Div, a, b) => {
                let b = sub(b)?;
                let c = b.get(&Mono::new()).filter(|_| b.len() == 1)?;
                self.sum(Poly::new(), &sub(a)?, &self.coefficient(Rat::ONE / c)?)?
            }
            Expr::Bin(BinOp::Pow, a, k) => {
                let k = match &**k {
                    Expr::Num(v) => *v,
                    Expr::Var(v) => self.params.get(v).filter(|v| v.im == 0.0)?.re,
                    _ => return None,
                };
                self.power(&sub(a)?, (k.fract() == 0.0 && (0.0..1e6).contains(&k)).then_some(k as u64)?)?
            }
            _ => return None,
        })
    }

    fn read(&self, text: &str) -> Option<Poly> {
        let mut names = crate::expand::names();
        names.extend(self.known.keys().cloned());
        names.extend(self.unknown.iter().cloned());
        self.value(&crate::parser::parse_with(text, &names).ok()?, self.known.len() + 1)
    }

    /// 画面の文（次数の高い順）
    fn shown(&self, a: &Poly) -> String {
        if a.is_empty() {
            return "0".into();
        }
        let mut items: Vec<(&Mono, &Rat)> = a.iter().collect();
        let x = self.letter();
        items.sort_by_key(|(m, _)| (std::cmp::Reverse(m.get(&x).copied().unwrap_or(0)), m.keys().map(|s| s.1).max()));
        let mut out = String::new();
        for (m, c) in items {
            let negative = *c < Rat::ZERO;
            let size = if negative { -c.clone() } else { c.clone() };
            let power = |t: String, k: u32| if k == 1 { t } else { format!("{t}{}", crate::rings::ring::raised(k as usize)) };
            let letters: String = m.iter().map(|((f, k), e)| {
                if f.is_empty() {
                    return power(crate::expand::screen_name(&self.ring.letter), *e);
                }
                let name = format!("{}{}", crate::expand::screen_name(f), "′".repeat(*k));
                power(if *k > 0 && *e > 1 { format!("({name})") } else { name }, *e)
            }).collect();
            out += match (out.is_empty(), negative) { (true, false) => "", (true, true) => "−", (false, false) => " + ", (false, true) => " − " };
            if size != Rat::ONE || letters.is_empty() {
                let fraction = as_int(&size).is_none() && !letters.is_empty();
                out += &if fraction { format!("({size})") } else { size.to_string() };
            }
            out += &letters;
        }
        out
    }

    /// 決めていない多項式に小さい多項式を入れて、2 つの辺が違う例
    fn example(&self, a: &str, b: &str) -> Option<String> {
        const TRY: [&str; 7] = ["#", "#^2", "1", "#+1", "#^2+#", "#^3", "#^3+#^2"];
        let n = self.unknown.len();
        let choices: Vec<Expr> = TRY.iter().filter_map(|t| crate::parser::parse(&t.replace('#', "{formal}")).ok()).map(|e| e.substitute(&|v| (v == "formal").then(|| Expr::Var(self.ring.letter.clone())))).collect();
        for code in 0..choices.len().checked_pow(u32::try_from(n).ok()?)?.min(3000) {
            let mut known = self.known.clone();
            let mut left = code;
            let mut told = Vec::new();
            for f in &self.unknown {
                known.insert(f.clone(), (None, choices[left % choices.len()].clone()));
                told.push(f);
                left /= choices.len();
            }
            let one = Field { ring: self.ring, params: self.params, known, unknown: Vec::new() };
            let (Some(p), Some(q)) = (one.read(a), one.read(b)) else { continue };
            if p != q {
                let list: Vec<String> = told.iter().map(|f| format!("{} = {}", crate::expand::screen_name(f), one.named(f, 2).map(|p| one.shown(&p)).unwrap_or_default())).collect();
                return Some(format!("{} のとき、左辺 {}・右辺 {}", list.join("、"), one.shown(&p), one.shown(&q)));
            }
        }
        None
    }

    /// 行の答え
    fn answered(&self, line: &str) -> Option<Answer> {
        let ring = &self.ring.name;
        let rule = if self.ring.n > 0 { format!("（{ring} の形式微分。係数は {} で割った余り）", self.ring.n) } else { format!("（{ring} の形式微分）") };
        let (parts, signs) = if line.contains(['=', '≠']) { crate::textbook::hypercomplex::sides(line)? } else { (vec![line.to_string()], Vec::new()) };
        let values = parts.iter().map(|p| self.read(p)).collect::<Option<Vec<_>>>()?;
        let kind = if signs.is_empty() {
            format!("値 {}{rule}", self.shown(&values[0]))
        } else {
            let mut wrong = None;
            let mut open = false;
            for (k, c) in signs.iter().enumerate() {
                let alike = values[k] == values[k + 1];
                let why = if alike {
                    None
                } else if self.unknown.iter().any(|f| values[k].keys().chain(values[k + 1].keys()).any(|m| m.keys().any(|s| s.0 == *f))) {
                    let found = self.example(&parts[k], &parts[k + 1]);
                    open |= found.is_none();
                    found
                } else {
                    Some(format!("左辺 {}・右辺 {}", self.shown(&values[k]), self.shown(&values[k + 1])))
                };
                match (c, alike, why) {
                    ('=', false, Some(w)) => wrong = wrong.or(Some(w)),
                    ('≠', true, _) => wrong = wrong.or(Some(format!("両辺とも {}", self.shown(&values[k])))),
                    // どの f でも違う、とは言えない
                    ('≠', false, _) if !self.unknown.is_empty() => open = true,
                    _ => {}
                }
            }
            match wrong {
                Some(w) => format!("成り立たない（偽）。{w}{rule}"),
                None if open => "真か偽か、この方法では決められません".into(),
                None if self.unknown.is_empty() => format!("成り立つ（真）。両辺とも {}{rule}", self.shown(&values[0])),
                None => {
                    let names = self.unknown.iter().map(|f| crate::expand::screen_name(f)).collect::<Vec<_>>().join("、");
                    format!("成り立つ（真）。{ring} のどの {names} でも（両辺とも {}）{rule}", self.shown(&values[0]))
                }
            }
        };
        Some(Answer { kind, latex: String::new() })
    }
}

/// 名前 `f` の決める行の、引数と右辺
fn body_of(line: &str, name: &str) -> Option<(Option<String>, String)> {
    let (head, right) = line.split_once('=').filter(|(_, r)| !r.contains(['=', '∈']))?;
    let s = Scan::new(head)?;
    if !matches!(s.tok(0), Some(Tok::Var(v)) if v == name) {
        return None;
    }
    match s.len_tokens() {
        1 => Some((None, right.trim().into())),
        4 if s.tok(1) == Some(&Tok::LParen) => if let Some(Tok::Var(x)) = s.tok(2) { Some((Some(x.clone()), right.trim().into())) } else { None },
        _ => None,
    }
}

/// 一覧の行 `src` と、これから読む行を書き直す。返すのは書き直した `src`（宣言が無ければ None）
pub(super) fn open(src: &str, rows: &mut [String], params: &Params, told: &mut dyn FnMut(&str, Vec<String>)) -> Option<String> {
    let maybe = |l: &str| l.contains('∈') && (l.contains("@gauss(") || l.trim_end().ends_with(']')) && !l.contains('=');
    if !src.lines().chain(rows.iter().map(String::as_str)).any(maybe) {
        return None;
    }
    let lines: Vec<String> = src.lines().map(|l| l.trim().to_string()).collect();
    let sheet = Sheet::new(params, &lines, rows);
    let mut found: Vec<(String, Ring)> = Vec::new();
    for l in &sheet.lines {
        if let Some((names, ring)) = declared(l, &sheet) {
            for n in names {
                if !found.iter().any(|f| f.0 == n) && !params.contains_key(&n) {
                    found.push((n, ring.clone()));
                }
            }
        }
    }
    if found.is_empty() {
        return None;
    }
    let names: Vec<String> = found.iter().map(|f| f.0.clone()).collect();
    let ring_of = |f: &str| found.iter().find(|x| x.0 == f).map(|x| &x.1);
    let own_d = taken(&sheet, "D");
    let prime = |r: &Ring| r.n > 0 && crate::rings::ring::is_prime(r.n);
    let defined = |f: &str| sheet.lines.iter().find_map(|l| body_of(l, f));
    // 決める行に、環を付ける
    let settle = |l: &str| -> Option<String> {
        let (f, ring) = found.iter().find(|(f, r)| prime(r) && body_of(l, f).is_some())?;
        let (arg, right) = body_of(l, f)?;
        let right = arg.as_ref().map_or(right.clone(), |x| renamed(&right, x, &written(&ring.letter)));
        let right = unified(&right, &names, &ring.letter, own_d).unwrap_or(right);
        let head = if arg.is_some() { format!("{}({})", written(f), written(&ring.letter)) } else { written(f) };
        Some(format!("{head}={right}∈{}", ring.text))
    };
    let mut changed = false;
    for r in rows.iter_mut() {
        let line = r.trim().to_string();
        if line.is_empty() || super::answered(&line).is_some() {
            continue;
        }
        if let Some(t) = settle(&line) {
            *r = t;
            changed = true;
            continue;
        }
        // 宣言の行そのもの
        if let Some((own, ring)) = declared(&line, &sheet) {
            let mut said = Vec::new();
            for f in &own {
                let field = Field { ring: &ring, params, known: BTreeMap::new(), unknown: Vec::new() };
                match defined(f) {
                    None => said.push(format!("{} は {} の多項式（式は決めていません）", crate::expand::screen_name(f), ring.name)),
                    Some((arg, right)) => {
                        let right = arg.map_or(right.clone(), |x| renamed(&right, &x, &written(&ring.letter)));
                        let Some(p) = field.read(&right) else { break };
                        said.push(format!("成り立つ（真）。{} = {} は {} の元", crate::expand::screen_name(f), field.shown(&p), ring.name));
                    }
                }
            }
            if said.len() == own.len() {
                let t = answer(Answer { kind: said.join("。"), latex: String::new() });
                told(&t, own);
                *r = t;
            }
            continue;
        }
        let Some(s) = Scan::new(&line) else { continue };
        let mut used: Vec<String> = s.names().into_iter().filter(|n| names.contains(n)).collect();
        // 決めた多項式の中で使う名前も
        let mut k = 0;
        while k < used.len() {
            if let Some(b) = defined(&used[k]).and_then(|d| Scan::new(&d.1)) {
                let more: Vec<String> = b.names().into_iter().filter(|n| names.contains(n) && !used.contains(n)).collect();
                used.extend(more);
            }
            k += 1;
        }
        let Some(ring) = used.first().and_then(|f| ring_of(f)).filter(|r| used.iter().all(|f| ring_of(f) == Some(r))) else { continue };
        // 決めたときの引数 x で書いた f'(x) も、環の文字に
        let mut text = line.clone();
        for f in &used {
            if let Some((Some(x), _)) = defined(f) {
                if x != ring.letter && sheet.lines.iter().all(|l| body_of(l, &x).is_none()) {
                    text = renamed(&text, &x, &written(&ring.letter));
                }
            }
        }
        let Some(text) = unified(&text, &used, &ring.letter, own_d) else { continue };
        let unknown: Vec<String> = used.iter().filter(|f| defined(f).is_none()).cloned().collect();
        if prime(ring) && unknown.is_empty() {
            if text != line {
                told(&text, used);
                *r = text;
            }
            changed = true;
            continue;
        }
        // 標数 0 で、文字が図の座標なら、ふつうの関数の微分と同じ
        let usual = ring.n == 0 && (crate::equation::coord_index(&ring.letter).is_some() || unknown.is_empty() && !crate::generic::uses(&text, &ring.letter) && !text.contains(['\'', '@']));
        if usual || unknown.len() == used.len() && !text.contains(['\'', '@']) && (ring.n == 0 || !text.contains('=')) {
            continue;
        }
        let mut all = crate::expand::names();
        all.extend(names.iter().cloned());
        let known = used.iter().filter_map(|f| {
            let (arg, right) = defined(f)?;
            let right = arg.as_ref().map_or(right.clone(), |x| renamed(&right, x, &written(&ring.letter)));
            let right = unified(&right, &names, &ring.letter, own_d)?;
            Some((f.clone(), (arg, crate::parser::parse_with(&right, &all).ok()?)))
        }).collect_tree();
        let field = Field { ring, params, known, unknown };
        if let Some(a) = field.answered(&text) {
            let mut uses = used.clone();
            uses.extend(s.names().into_iter().filter(|n| params.contains_key(n)));
            let t = answer(a);
            told(&t, uses);
            *r = t;
        }
    }
    // 一覧の側: 宣言の行を外し、決める行に環を付ける
    let mut out = Vec::new();
    for l in &lines {
        if let Some(t) = settle(l) {
            changed = true;
            out.push(t);
        } else if declared(l, &sheet).is_some_and(|d| prime(&d.1) && d.0.iter().all(|f| defined(f).is_some())) {
            changed = true;
        } else {
            out.push(l.clone());
        }
    }
    changed.then(|| out.join("\n")).filter(|t| t != src)
}
