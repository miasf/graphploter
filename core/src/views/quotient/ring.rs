//! 多項式の剰余環 $R=\mathbb R[X]/(X^2+1)$ と、その類の計算 $[X]^2=[-1]$（文書 34 の NS7 の F）。
//!
//! - 届く文: `R=ℝ @gauss(X) /(X^(2)+1)`（画面は `[X]` をガウス記号として送る）・分数の形・名前の無い行。類は `@gauss(p)`・`[p]`・`@class(p,R)`
//! - 類を使う式を、係数の並び（低い次数から。係数は式のまま）に直し、割る多項式で割った余りを比べる。$X^{101}$ のような高い次数も、割りながら累乗する
//! - 係数に ∀ の文字があってもよい: $\forall a,b,c,d,\ [a+bX][c+dX]=[(ac-bd)+(ad+bc)X]$ は、係数ごとの等式の文にして、文の判定に渡す
//! - 数だけの係数は厳密値の道で比べる（$[X]^2=[2]$ を $\mathbb Q[X]/(X^2-2)$ で、など）

use std::rc::Rc;

use super::super::set_of_sets::{bare, matching, split};
use super::super::{Claim, Known, Row, Shaped};
use crate::diff;
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel};
use crate::relation::class::settled;
use crate::scene::Scene;

const LABEL: &str = "剰余環";
/// 割る前の多項式の次数の上限（行に直に書いた高い冪は、割りながら計算する）
const DEGREE: usize = 512;

/// 剰余環（文のまま。値は行を読むときに）
#[derive(Debug, Clone, PartialEq)]
struct Ring {
    /// 係数の集合 ℝ・ℚ・ℤ・ℂ
    base: char,
    /// 不定元
    letter: String,
    modulus: String,
}

/// 係数の並び（低い次数から。終わりは 0 でない）
type Poly = Vec<Expr>;

// ---------------------------------------------------------------------------
// 読む
// ---------------------------------------------------------------------------

/// 全体をくくる丸括弧
fn whole(t: &str) -> Option<&str> {
    let t = t.trim();
    (t.starts_with('(') && matching(t) == Some(t.len() - 1)).then(|| t[1..t.len() - 1].trim())
}

/// `ℝ @gauss(X) /(X^(2)+1)`・`((ℝ @gauss(X))/((X^(2)+1)))`
fn ring(text: &str) -> Option<Ring> {
    let t = bare(text);
    let at = split(t, |c| c == '/');
    let [left, right] = at.as_slice() else { return None };
    let left = bare(left);
    let base = left.chars().next().filter(|c| "ℝℚℤℂ".contains(*c))?;
    let rest = left[base.len_utf8()..].trim();
    let letter = rest.strip_prefix("@gauss").and_then(whole).or_else(|| rest.strip_prefix('[')?.strip_suffix(']'))?.trim();
    let one = letter.chars().count() == 1 && letter.chars().all(|c| c.is_ascii_alphabetic());
    let modulus = bare(whole(right)?);
    (one && !modulus.is_empty()).then(|| Ring { base, letter: letter.into(), modulus: modulus.into() })
}

pub(super) fn claim(line: &str, known: &Known) -> Option<Claim> {
    if !line.starts_with(|c: char| c.is_alphabetic() || c == '{') || !line.contains(['ℝ', 'ℚ', 'ℤ', 'ℂ']) {
        return None;
    }
    let (left, right) = line.split_once('=')?;
    let name = super::super::set_of_sets::name_of(left).filter(|n| !known.params.contains_key(n) && crate::expand::definable(n))?;
    let mut c = Claim::new(LABEL, line, &[&name]);
    c.data = Some(Rc::new(ring(right)?));
    c.value = Some(|_, _, u| Err(format!("{0} は剰余環なので、式の中では使えません（[X]^2 = [−1] のように、類どうしを比べてください）", u.name)));
    Some(c)
}

/// シートの剰余環（名前つき）
fn rings() -> Vec<(String, Ring)> {
    crate::expand::current_defs().views.iter().filter(|c| c.label == LABEL).filter_map(|c| Some((c.name().to_string(), c.data.as_ref()?.downcast_ref::<Ring>()?.clone()))).collect()
}

/// 類をどれも `@gauss(p)` にそろえた文と、その剰余環。類の行でなければ None
fn classes(text: &str) -> Result<Option<(String, Ring, String)>, String> {
    let known = rings();
    if known.is_empty() || !text.contains(['@', '[']) {
        return Ok(None);
    }
    let mut out = String::new();
    let mut rest = text;
    let mut named: Option<usize> = None;
    let mut inner: Vec<String> = Vec::new();
    while let Some(k) = rest.find(['@', '[']) {
        let (head, tail) = rest.split_at(k);
        out.push_str(head);
        let word = ["@gauss(", "@class(", "@evaldiff(", "["].into_iter().find(|w| tail.starts_with(w));
        let Some((word, end)) = word.and_then(|w| Some((w, w.len() - 1 + matching(&tail[w.len() - 1..])?))) else {
            out.push_str(&tail[..1]);
            rest = &tail[1..];
            continue;
        };
        let body = &tail[word.len()..end];
        let parts = split(body, |c| c == ',');
        let mut own = |name: &str| -> Option<()> {
            let j = known.iter().position(|r| r.0 == name.trim())?;
            (*named.get_or_insert(j) == j).then_some(())
        };
        let made = match (word, parts.as_slice()) {
            ("@gauss(", [p]) => format!("@gauss({p})"),
            ("[", [p]) if !head.trim_end().ends_with(|c: char| c.is_alphanumeric()) && !p.is_empty() => format!("@gauss({p})"),
            ("@class(", [p, r]) if own(r).is_some() => format!("@gauss({p})"),
            // 名前と指数の両方が付いた [X]_R^2
            ("@evaldiff(", [p, r, up]) if own(r).is_some() => format!("@gauss({p})^({up})"),
            _ => return Ok(None),
        };
        inner.push(parts[0].to_string());
        out.push_str(&made);
        rest = &tail[end + 1..];
    }
    out.push_str(rest);
    let fits = |r: &Ring| inner.iter().any(|p| crate::generic::uses(p, &r.letter));
    let hits: Vec<&(String, Ring)> = match named {
        Some(j) => vec![&known[j]],
        None => known.iter().filter(|r| fits(&r.1)).collect(),
    };
    match hits.as_slice() {
        [] => Ok(None),
        [(name, r)] => Ok(Some((name.clone(), r.clone(), out))),
        v => Err(format!("剰余環が 2 つ以上あるので、どれの類か決められません（{}）。[…]_{{{}}} のように、下付きで書いてください", v.iter().map(|r| r.0.as_str()).collect::<Vec<_>>().join("・"), v[0].0)),
    }
}

pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    if !row.source.contains(['@', '[']) {
        return Ok(Shaped::No);
    }
    // 剰余環の行
    let own = row.source.split_once('=').filter(|(l, _)| super::super::set_of_sets::name_of(l).is_some()).map_or(row.source, |p| p.1);
    if let Some(r) = ring(own) {
        super::super::note_sliders(&r.modulus, row.params);
        let c = Calc::new(row, &r)?;
        let mut s = Scene::new(format!("剰余環 {}[{}]/({})", r.base, r.letter, super::pretty(&r.modulus)));
        let n = c.modulus.len() - 1;
        let x = |k: usize| match k {
            0 => String::new(),
            1 => r.letter.clone(),
            k => format!("{}{}", r.letter, k.to_string().chars().filter_map(|c| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(c.to_digit(10)? as usize)).collect::<String>()),
        };
        let shape = match n {
            1 => "a".to_string(),
            2 => format!("a + b{}", x(1)),
            3 => format!("a + b{} + c{}", x(1), x(2)),
            _ => format!("a₀ + a₁{} + … の {n} 項", x(1)),
        };
        let power = c.text(&c.reduce(monomial(n)));
        s.note(format!("どの類も、[{shape}]（係数は {}）の形にただ 1 通りに書けます。[{}]{} = [{}]", r.base, r.letter, x(n).trim_start_matches(r.letter.as_str()), power));
        if r.base == 'ℝ' && n == 2 && power == "−1" {
            s.note(format!("[a + b{}] を複素数 a + bi とみなすと、足し算も掛け算も同じです", r.letter));
        }
        return Ok(Shaped::Scene(s));
    }
    let Some((name, r, text)) = classes(row.source)? else { return Ok(Shaped::No) };
    crate::expand::note_used(&name);
    super::super::note_sliders(&text, row.params);
    super::super::note_sliders(&r.modulus, row.params);
    let c = Calc::new(row, &r)?;
    if let Ok(e) = crate::parser::parse_with(&text, &crate::expand::names()) {
        let p = c.value(&e)?;
        let mut s = Scene::new(format!("{name} の類 [{}]", c.text(&p)));
        s.note(format!("{} で割った余りで代表しています", super::pretty(&r.modulus)));
        return Ok(Shaped::Scene(s));
    }
    let f = crate::parser::parse_formula(&text, &crate::expand::names()).map_err(|e| e.to_string())?;
    let g = c.formula(&f)?;
    let kind = match settled(&g, row.params) {
        Some(true) => "成り立つ（真）".to_string(),
        Some(false) => format!("成り立たない（偽）{}", c.reason(&f).unwrap_or_default()),
        None => "真偽は決められません（余りの係数が等しいかを、式から決められません）".into(),
    };
    Ok(Shaped::Scene(Scene::new(kind)))
}

// ---------------------------------------------------------------------------
// 計算
// ---------------------------------------------------------------------------

struct Calc<'a> {
    row: &'a Row<'a>,
    ring: &'a Ring,
    modulus: Poly,
}

fn monomial(k: usize) -> Poly {
    let mut v = vec![Expr::Num(0.0); k];
    v.push(Expr::Num(1.0));
    v
}

fn zero(e: &Expr) -> bool {
    matches!(e, Expr::Num(v) if *v == 0.0)
}

fn trimmed(mut p: Poly) -> Poly {
    while p.last().is_some_and(zero) {
        p.pop();
    }
    p
}

fn plus(a: &Poly, b: &Poly, f: fn(Expr, Expr) -> Expr) -> Poly {
    let at = |p: &Poly, k: usize| p.get(k).cloned().unwrap_or(Expr::Num(0.0));
    trimmed((0..a.len().max(b.len())).map(|k| f(at(a, k), at(b, k))).collect())
}

fn times(a: &Poly, b: &Poly) -> Poly {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut out = vec![Expr::Num(0.0); a.len() + b.len() - 1];
    for (j, x) in a.iter().enumerate() {
        for (k, y) in b.iter().enumerate() {
            out[j + k] = diff::add(out[j + k].clone(), diff::mul(x.clone(), y.clone()));
        }
    }
    trimmed(out)
}

impl<'a> Calc<'a> {
    fn new(row: &'a Row<'a>, ring: &'a Ring) -> Result<Calc<'a>, String> {
        let e = crate::parser::parse_with(&ring.modulus, &crate::expand::names()).map_err(|e| format!("割る多項式を読めません: {e}"))?;
        let mut c = Calc { row, ring, modulus: Vec::new() };
        let m = c.poly(&e, false)?;
        let lead = m.last().cloned().unwrap_or(Expr::Num(0.0));
        if m.len() < 2 {
            return Err(format!("割る多項式は、{} の 1 次以上の式にしてください", ring.letter));
        }
        if crate::belongs::is_exact_zero(&lead, row.params) {
            return Err("割る多項式の、いちばん高い次数の係数が 0 です".into());
        }
        // 割り算ができる: 体の係数か、先頭の係数が ±1
        let unit = [1.0, -1.0].iter().any(|u| crate::belongs::is_exact_zero(&diff::sub(lead.clone(), Expr::Num(*u)), row.params));
        if ring.base == 'ℤ' && !unit {
            return Err("ℤ[X] の剰余は、割る多項式のいちばん高い次数の係数が 1 か −1 のときだけ計算できます".into());
        }
        c.modulus = m;
        Ok(c)
    }

    /// 割った余り
    fn reduce(&self, mut p: Poly) -> Poly {
        let n = self.modulus.len() - 1;
        let lead = &self.modulus[n];
        while p.len() > n {
            let Some(top) = p.pop() else { break };
            let q = diff::div(top, lead.clone());
            let shift = p.len() - n;
            if !zero(&q) {
                for k in 0..n {
                    p[shift + k] = diff::sub(p[shift + k].clone(), diff::mul(q.clone(), self.modulus[k].clone()));
                }
            }
        }
        trimmed(p)
    }

    /// 類の式の代表（割った余り）
    fn value(&self, e: &Expr) -> Result<Poly, String> {
        Ok(self.reduce(self.poly(e, true)?))
    }

    /// 式の係数の並び。`reduced` なら、途中でも割った余りにする
    fn poly(&self, e: &Expr, reduced: bool) -> Result<Poly, String> {
        let x = &self.ring.letter;
        let cut = |p: Poly| if reduced { self.reduce(p) } else { p };
        if !e.uses_var(x) && !classy(e) {
            return Ok(trimmed(vec![e.clone()]));
        }
        Ok(match e {
            Expr::Var(_) => cut(monomial(1)),
            Expr::Neg(a) => self.poly(a, reduced)?.into_iter().map(diff::neg).collect(),
            e if class_of(e).is_some() => cut(self.poly(class_of(e).unwrap_or(e), reduced)?),
            Expr::Bin(BinOp::Add, a, b) => plus(&self.poly(a, reduced)?, &self.poly(b, reduced)?, diff::add),
            Expr::Bin(BinOp::Sub, a, b) => plus(&self.poly(a, reduced)?, &self.poly(b, reduced)?, diff::sub),
            Expr::Bin(BinOp::Mul, a, b) => cut(times(&self.poly(a, reduced)?, &self.poly(b, reduced)?)),
            Expr::Bin(BinOp::Div, a, b) => match self.poly(b, reduced)?.as_slice() {
                [d] => self.poly(a, reduced)?.into_iter().map(|c| diff::div(c, d.clone())).collect(),
                _ => return Err("多項式で割る式は、剰余の計算に使えません".into()),
            },
            Expr::Bin(BinOp::Pow, a, b) => {
                let k = match &**b {
                    Expr::Num(v) if *v >= 0.0 && v.fract() == 0.0 && *v <= 1e6 => *v as usize,
                    _ => return Err("類の冪の指数は、0 以上の整数で書いてください（逆元は [p][q] = [1] で確かめられます）".into()),
                };
                let a = self.poly(a, reduced)?;
                if !reduced && a.len().saturating_sub(1).saturating_mul(k) > DEGREE {
                    return Err(format!("割る多項式の次数は {DEGREE} までです"));
                }
                let (mut out, mut square, mut k) = (monomial(0), a, k);
                while k > 0 {
                    if k & 1 == 1 {
                        out = cut(times(&out, &square));
                    }
                    k >>= 1;
                    if k > 0 {
                        square = cut(times(&square, &square));
                    }
                }
                out
            }
            _ => return Err(format!("[ ] の中は、{x} の多項式で書いてください")),
        })
    }

    /// 類の等しさを、余りの係数ごとの等しさにした文
    fn formula(&self, f: &Formula) -> Result<Formula, String> {
        let bx = |f: &Formula| self.formula(f).map(Box::new);
        let equal = |a: &Expr, b: &Expr| -> Result<Formula, String> {
            let gap = plus(&self.value(a)?, &self.value(b)?, diff::sub);
            let zero = |e: Expr| Formula::Chain(Chain { exprs: vec![e, Expr::Num(0.0)], rels: vec![Rel::Eq], pos: vec![0, 0] });
            Ok(if gap.is_empty() { zero(Expr::Num(0.0)) } else if gap.len() == 1 { zero(gap[0].clone()) } else { Formula::And(gap.into_iter().map(zero).collect()) })
        };
        Ok(match f {
            Formula::Chain(c) if c.exprs.iter().any(classy) => {
                if c.rels.iter().any(|r| *r != Rel::Eq) {
                    return Err("類どうしには、大小の関係はありません（= か ≠ で比べてください）".into());
                }
                let mut v = c.exprs.windows(2).map(|w| equal(&w[0], &w[1])).collect::<Result<Vec<_>, _>>()?;
                if v.len() == 1 { v.remove(0) } else { Formula::And(v) }
            }
            Formula::Ne(a, b) if classy(a) || classy(b) => Formula::Not(Box::new(equal(a, b)?)),
            Formula::Not(a) => Formula::Not(bx(a)?),
            Formula::And(v) => Formula::And(v.iter().map(|f| self.formula(f)).collect::<Result<_, _>>()?),
            Formula::Or(v) => Formula::Or(v.iter().map(|f| self.formula(f)).collect::<Result<_, _>>()?),
            Formula::Implies(a, b) => Formula::Implies(bx(a)?, bx(b)?),
            Formula::Iff(a, b) => Formula::Iff(bx(a)?, bx(b)?),
            Formula::Quant { exists, var, range, body } => {
                if *var == self.ring.letter {
                    return Err(format!("{var} は剰余環の不定元なので、∀・∃ の文字には使えません"));
                }
                Formula::Quant { exists: *exists, var: var.clone(), range: range.clone(), body: bx(body)? }
            }
            f => f.clone(),
        })
    }

    /// 数だけの等式の、両辺の余り
    fn reason(&self, f: &Formula) -> Option<String> {
        let Formula::Chain(c) = f else { return None };
        let [a, b] = c.exprs.as_slice() else { return None };
        Some(format!("（左の余り {}、右の余り {}）", self.text(&self.value(a).ok()?), self.text(&self.value(b).ok()?)))
    }

    /// 余りの文（次数の高い順）
    fn text(&self, p: &Poly) -> String {
        let defs = crate::expand::current_defs();
        let coefficient = |e: &Expr| crate::exact::convert::Converter::new(&defs, self.row.params).term(e).map_or_else(|_| "…".to_string(), |t| super::term_text(&t, false));
        let mut out = String::new();
        for (k, c) in p.iter().enumerate().rev() {
            let c = coefficient(c);
            if c == "0" {
                continue;
            }
            let (sign, size) = c.strip_prefix('−').map_or(("+", c.as_str()), |r| ("−", r));
            let size = if size.contains([' ', '+', '−']) || k > 0 && size.contains('/') { format!("({size})") } else { size.to_string() };
            let up: String = if k > 1 { k.to_string().chars().filter_map(|c| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(c.to_digit(10)? as usize)).collect() } else { String::new() };
            let term = match k {
                0 => size,
                _ if size == "1" => format!("{}{up}", self.ring.letter),
                _ => format!("{size}{}{up}", self.ring.letter),
            };
            out.push_str(&match (out.is_empty(), sign) {
                (true, "+") => term,
                (true, _) => format!("−{term}"),
                (false, s) => format!(" {s} {term}"),
            });
        }
        if out.is_empty() { "0".into() } else { out }
    }
}

/// 類 `[p]` を使う式か
fn classy(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        found.set(found.get() || class_of(x).is_some());
        None
    });
    found.get()
}

/// 類 `[p]` の p（解析器は `@gauss(p)` を床関数にする）
fn class_of(e: &Expr) -> Option<&Expr> {
    match e {
        Expr::Call(Func::Floor, a) => a.first(),
        _ => None,
    }
}
