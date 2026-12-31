//! Gruntz のアルゴリズム（計画 `docs/plan-exact-areas.md` の LM2）。$x \to +\infty$ で指数と対数が混ざる式の極限。
//!
//! D. Gruntz, "On Computing Limits in a Symbolic Manipulation System"（1996）と SymPy の `gruntz.py` の手順:
//! 1. 前処理: $b^e$（$e$ が $x$ を含む）は $e^{e\ln b}$、$\Gamma(z)$（$z \to +\infty$）は $e^{\ln\Gamma(z)}$、$\sinh$・$\cosh$・$\tanh$ は指数関数に
//! 2. いちばん速く変わる部分式の集合 $\Omega$（[`G::mrv`]）。$f, g$ の速さは $\lim\frac{\ln f}{\ln g}$ で比べる（0 なら $g$ が速い、±∞ なら $f$、ほかは同じ）
//! 3. $x \in \Omega$ なら $x$ を $e^x$ に置き換えて 1 段上げる（極限は変わらない）
//! 4. $\Omega$ の中のいちばん小さな $g = e^{a}$ で $\omega$（$a \to +\infty$ なら $\frac1g$、$-\infty$ なら $g$）を決め、
//!    $\Omega$ の各 $f = e^{b}$ を $e^{b - c a}\,\omega^{\mp c}$（$c = \lim\frac{b}{a}$。有理数のときだけ）に書き換える
//! 5. $\omega \to 0^+$ で展開し（[`super::series`]。$\ln\omega$ は $x$ の式 $\mp a$ にする）、先頭の項 $c_0\omega^{e_0}$:
//!    $e_0 > 0$ なら 0、$e_0 < 0$ なら $c_0$ の符号の ±∞、$e_0 = 0$ なら $c_0$（$\omega$ より遅い式）の極限を同じ手順で
//!
//! 先頭の係数が $x$ を含むとき、構造で 0 でなくても恒等的に 0 のことがある。2 つの点の値（球の計算）がどちらも 0 を含めば、
//! 先頭と決められないので「見つからない」にする（間違った極限を出さない）。
//!
//! 離散の関数（調和数）は、極限の記法の中で漸近展開の分かる関数に置き換えてから渡す（[`asymptotic_sums`]）

use super::limit::Lim;
use super::num::{self, Rat};
use super::series::{self, Map};
use super::term::{add, call, has_i, is_positive_number, mul, neg, pow, Atom, Term};
use super::{ball, Stop};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};
use std::collections::HashMap;

/// 展開の変数 $\omega$ の名前（入力の文字と重ならない）
const W: &str = "ω‿";

/// 再帰の深さの上限（入れ子の極限・比べ方・1 段上げる）
const MAX_DEPTH: usize = 48;

fn nf(m: &str) -> Stop {
    Stop::NotFound(m.to_string())
}

fn has(t: &Term, x: &str) -> bool {
    match t {
        Term::Sym(s) => s == x,
        Term::Num(_) | Term::Atom(_) => false,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().any(|a| has(a, x)),
        Term::Pow(b, e) => has(b, x) || has(e, x),
    }
}

fn exp(a: Term) -> Term {
    pow(Term::Atom(Atom::E), a)
}

fn is_exp(t: &Term) -> Option<&Term> {
    match t {
        Term::Pow(b, e) if **b == Term::Atom(Atom::E) => Some(e),
        _ => None,
    }
}

/// 正と分かる因子（正の数・$e^a$（$a$ は実数）・正の変数 `x` とそのべき・それらの積）
fn is_pos(t: &Term, x: &str) -> bool {
    match t {
        _ if is_positive_number(t) => true,
        Term::Sym(s) => s == x,
        Term::Pow(b, e) if **b == Term::Atom(Atom::E) => !has_i(e),
        Term::Pow(b, e) => e.as_rat().is_some() && is_pos(b, x),
        Term::Mul(v) => v.iter().all(|f| is_pos(f, x)),
        _ => false,
    }
}

/// 実数の対数: 正の因子を外に出す（$\ln(e^a c) = a + \ln c$、$\ln x^q = q\ln x$）。`x` は正の変数（$x \to +\infty$）。
/// 主値の対数でも、正の実数の因子を外に出すのはいつも正しい
pub(crate) fn ln_real(u: &Term, x: &str) -> Term {
    match u {
        Term::Pow(b, e) if **b == Term::Atom(Atom::E) && !has_i(e) => (**e).clone(),
        Term::Pow(b, e) if e.as_rat().is_some() && is_pos(b, x) && !is_positive_number(u) => mul(vec![(**e).clone(), ln_real(b, x)]),
        Term::Mul(v) if !v.iter().all(Term::is_number) => {
            let (pos, rest): (Vec<Term>, Vec<Term>) = v.iter().cloned().partition(|f| is_pos(f, x));
            if pos.is_empty() {
                return call(Func::Ln, vec![u.clone()]);
            }
            let mut out: Vec<Term> = pos.iter().map(|f| ln_real(f, x)).collect();
            if !rest.is_empty() {
                out.push(call(Func::Ln, vec![mul(rest)]));
            }
            add(out)
        }
        _ => call(Func::Ln, vec![u.clone()]),
    }
}

/// 係数が 0 か
enum Zero {
    Yes,
    No,
    Unknown,
}

/// Ω の要素（$e^{a}$）: 置き換えた文字の名前、肩 $a$（$x$ の式）、肩の中のほかの要素を文字にした形
struct Elem {
    name: String,
    real: Term,
    abs: Term,
}

struct G<'a> {
    x: &'a str,
    depth: usize,
    cache: HashMap<Term, Lim>,
}

/// $\lim_{x\to+\infty} t$
pub fn limit_inf(t: &Term, x: &str) -> Result<Lim, Stop> {
    let mut g = G { x, depth: 0, cache: HashMap::new() };
    let e = g.prepare(t)?;
    match g.limitinf(&e)? {
        // 中の文字（ω‿・Ω‿i）が残った値は出さない（書き換えの漏れ）
        Lim::Value(v) if internal(&v) => Err(nf("Gruntz の書き換えが残りました")),
        // 実数でない定数（負の数の対数 ln(−1/x) = iπ − ln x・i）を含む式は、実部が発散しても虚部が残るので ±∞ ではない（#322。
        // ln x の x → −∞、左からの ln(x)/x）。先頭の係数の符号は実部だけを見るので、ここで断る
        Lim::PlusInf | Lim::MinusInf if nonreal_const(&e, x) => Err(nf("実数の値になりません（定義域の外の側）")),
        l => Ok(l),
    }
}

/// $x\to+\infty$ での `t` の符号（最後には一定）。式が恒等的に 0 でないことは、呼ぶ側で確かめておく
pub(crate) fn sign_at_infinity(t: &Term, x: &str) -> Result<i32, Stop> {
    let mut g = G { x, depth: 0, cache: HashMap::new() };
    let e = g.prepare(t)?;
    if nonreal_const(&e, x) {
        return Err(nf("実数の値になりません（定義域の外の側）"));
    }
    g.sign(&e)
}

/// `x` を含まない部分に、実数でないと分かる数（虚部が 0 でない・負の数の対数・負の数の整数でないべき）があるか
fn nonreal_const(t: &Term, x: &str) -> bool {
    if !has(t, x) {
        if super::term::re_im(t).is_some_and(|(_, im)| !im.is_zero()) {
            return true;
        }
    }
    match t {
        Term::Fn(Func::Ln, a) if a.len() == 1 && !has(&a[0], x) && super::values::real_sign(&a[0]) == Some(-1) => true,
        Term::Pow(b, e) if !has(b, x) && super::values::real_sign(b) == Some(-1) && e.as_rat().is_some_and(|q| num::as_int(q).is_none()) => true,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().any(|y| nonreal_const(y, x)),
        Term::Pow(b, e) => nonreal_const(b, x) || nonreal_const(e, x),
        _ => false,
    }
}

/// 中身が ±∞ へ行くとき、値が一定に近づくか、べき・対数の速さでしか動かない関数か（指数関数の速さで増える・減る関数を、
/// 中身と同じ速さとして扱うと、$e^x$ との比べを間違える）
fn gentle(f: Func) -> bool {
    use Func::*;
    matches!(
        f,
        Sin | Cos | Tan | Sec | Csc | Cot | Asin | Acos | Atan | Asinh | Acosh | Atanh | Ln | Log10 | Sqrt | Cbrt | Surd | Abs | Sinc | Floor | Ceil | Round | Sign | Heaviside | Mod | Min | Max
            | Re | Im | Conj | Arg | LogGamma | Digamma | Erf | LambertW | Exp | Sinh | Cosh | Tanh
    )
}

fn internal(t: &Term) -> bool {
    match t {
        Term::Sym(s) => s.contains('‿'),
        Term::Num(_) | Term::Atom(_) => false,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().any(internal),
        Term::Pow(b, e) => internal(b) || internal(e),
    }
}

impl G<'_> {
    fn enter(&mut self) -> Result<(), Stop> {
        if super::exhausted() {
            return Err(Stop::TimeUp);
        }
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            self.depth -= 1;
            return Err(nf("Gruntz の手順が深くなりすぎました"));
        }
        Ok(())
    }

    fn leave(&mut self) {
        self.depth -= 1;
    }

    fn xs(&self) -> Term {
        Term::Sym(self.x.to_string())
    }

    /// 前処理（1）
    fn prepare(&mut self, t: &Term) -> Result<Term, Stop> {
        let x = self.x;
        if !has(t, x) {
            return Ok(t.clone());
        }
        let each = |g: &mut Self, v: &[Term]| v.iter().map(|a| g.prepare(a)).collect::<Result<Vec<_>, _>>();
        Ok(match t {
            Term::Sym(_) => t.clone(),
            Term::Add(v) => add(each(self, v)?),
            Term::Mul(v) => mul(each(self, v)?),
            Term::Pow(b, e) => {
                let (b2, e2) = (self.prepare(b)?, self.prepare(e)?);
                if b2 == Term::Atom(Atom::E) || (!has(&e2, x) && e2.as_rat().is_some()) {
                    pow(b2, e2)
                } else {
                    exp(mul(vec![e2, ln_real(&b2, x)]))
                }
            }
            Term::Fn(f, v) => {
                let a = each(self, v)?;
                match (f, a.as_slice()) {
                    (Func::Ln, [u]) => ln_real(u, x),
                    (Func::Log10, [u]) => mul(vec![ln_real(u, x), pow(call(Func::Ln, vec![Term::int(10)]), Term::int(-1))]),
                    (Func::Exp, [u]) => exp(u.clone()),
                    (Func::Sinh, [u]) => mul(vec![Term::rat(1, 2), add(vec![exp(u.clone()), neg(exp(neg(u.clone())))])]),
                    (Func::Cosh, [u]) => mul(vec![Term::rat(1, 2), add(vec![exp(u.clone()), exp(neg(u.clone()))])]),
                    (Func::Tanh, [u]) => {
                        let e2 = exp(mul(vec![Term::int(2), u.clone()]));
                        mul(vec![add(vec![e2.clone(), Term::int(-1)]), pow(add(vec![e2, Term::one()]), Term::int(-1))])
                    }
                    (Func::Gamma, [z]) if self.limitinf(z)? == Lim::PlusInf => exp(call(Func::LogGamma, vec![z.clone()])),
                    // C(n, k)・P(n, k) は階乗の比。中身のまま残すと、$4^{-n}$ などと比べた増え方を取り違える（$\binom{2n}n/4^n$ の √n 倍が 0 になっていた）
                    (Func::NCr, [n, k]) => {
                        let (n, k) = (n.clone(), k.clone());
                        let rest = add(vec![n.clone(), neg(k.clone())]);
                        exp(add(vec![self.log_factorial(n)?, neg(self.log_factorial(k)?), neg(self.log_factorial(rest)?)]))
                    }
                    (Func::NPr, [n, k]) => {
                        let (n, k) = (n.clone(), k.clone());
                        let rest = add(vec![n.clone(), neg(k)]);
                        exp(add(vec![self.log_factorial(n)?, neg(self.log_factorial(rest)?)]))
                    }
                    (f, a) if !gentle(*f) && a.iter().any(|u| has(u, x) && matches!(self.limitinf(u), Ok(Lim::PlusInf | Lim::MinusInf))) => {
                        return Err(nf("この関数の遠くでの増え方は、まだ使えません"));
                    }
                    _ => call(*f, a),
                }
            }
            _ => return Err(nf("この式の極限はまだ求められません")),
        })
    }

    /// $\ln u!$（$u\to+\infty$ か、正の数）
    fn log_factorial(&mut self, u: Term) -> Result<Term, Stop> {
        let z = super::commands::expand(&add(vec![u, Term::one()]));
        if !has(&z, self.x) {
            return match super::values::real_sign(&z) {
                Some(1) => Ok(call(Func::Ln, vec![call(Func::Gamma, vec![z])])),
                _ => Err(nf("階乗の中身の符号が決まりません")),
            };
        }
        match self.limitinf(&z)? {
            Lim::PlusInf => Ok(call(Func::LogGamma, vec![z])),
            _ => Err(nf("階乗の中身が +∞ に行きません")),
        }
    }

    /// $\lim_{x\to+\infty} e$
    fn limitinf(&mut self, e: &Term) -> Result<Lim, Stop> {
        if !has(e, self.x) {
            return Ok(Lim::Value(e.clone()));
        }
        if *e == self.xs() {
            return Ok(Lim::PlusInf);
        }
        if let Some(l) = self.cache.get(e) {
            return Ok(l.clone());
        }
        self.enter()?;
        let r = self.limitinf_inner(e);
        self.leave();
        if let Ok(l) = &r {
            self.cache.insert(e.clone(), l.clone());
        }
        r
    }

    fn limitinf_inner(&mut self, e: &Term) -> Result<Lim, Stop> {
        let (e0, c0) = self.mrv_leadterm(e)?;
        match num::sign(&e0) {
            1 => Ok(Lim::Value(Term::zero())),
            -1 => match self.sign(&c0)? {
                1 => Ok(Lim::PlusInf),
                -1 => Ok(Lim::MinusInf),
                _ => Err(nf("先頭の係数の符号が決まりません")),
            },
            _ => {
                if c0 == *e {
                    return Err(nf("Gruntz の手順が進みません"));
                }
                self.limitinf(&c0)
            }
        }
    }

    /// $x \to +\infty$ での符号（最後には一定）
    fn sign(&mut self, e: &Term) -> Result<i32, Stop> {
        if !has(e, self.x) {
            return super::values::real_sign(e).ok_or_else(|| nf("符号の決まらない係数"));
        }
        self.enter()?;
        let r = self.sign_inner(e);
        self.leave();
        r
    }

    fn sign_inner(&mut self, e: &Term) -> Result<i32, Stop> {
        match e {
            Term::Sym(_) => Ok(1),
            Term::Mul(v) => {
                let mut s = 1;
                for f in v {
                    s *= self.sign(f)?;
                }
                Ok(s)
            }
            Term::Pow(b, a) if **b == Term::Atom(Atom::E) && !has_i(a) => Ok(1),
            Term::Pow(b, q) if q.as_rat().is_some() => {
                let s = self.sign(b)?;
                if s == 1 {
                    return Ok(1);
                }
                match q.as_rat().and_then(num::as_int) {
                    Some(k) if s == -1 => Ok(if (k % super::num::Int::from(2)).is_zero() { 1 } else { -1 }),
                    _ => Err(nf("負の数の分数べき")),
                }
            }
            Term::Fn(Func::Ln, a) if a.len() == 1 => {
                if self.sign(&a[0])? != 1 {
                    return Err(nf("負の数の対数"));
                }
                self.sign(&add(vec![a[0].clone(), Term::int(-1)]))
            }
            _ => {
                let (_, c0) = self.mrv_leadterm(e)?;
                self.sign(&c0)
            }
        }
    }

    /// いちばん速く変わる部分式の集合 $\Omega$（2）。要素は $x$ か $e^a$（$a \to \pm\infty$）
    fn mrv(&mut self, e: &Term) -> Result<Vec<Term>, Stop> {
        if !has(e, self.x) {
            return Ok(Vec::new());
        }
        self.enter()?;
        let r = self.mrv_inner(e);
        self.leave();
        r
    }

    fn mrv_inner(&mut self, e: &Term) -> Result<Vec<Term>, Stop> {
        match e {
            Term::Sym(_) => Ok(vec![e.clone()]),
            Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => {
                let mut acc = Vec::new();
                for a in v {
                    let m = self.mrv(a)?;
                    acc = self.mrv_max(acc, m)?;
                }
                Ok(acc)
            }
            Term::Pow(b, a) if **b == Term::Atom(Atom::E) => {
                let inner = self.mrv(a)?;
                match self.limitinf(a)? {
                    Lim::PlusInf | Lim::MinusInf => self.mrv_max(vec![e.clone()], inner),
                    Lim::Value(_) => Ok(inner),
                }
            }
            Term::Pow(b, q) if !has(q, self.x) => self.mrv(b),
            _ => Err(nf("この形の極限はまだ求められません")),
        }
    }

    fn mrv_max(&mut self, f: Vec<Term>, g: Vec<Term>) -> Result<Vec<Term>, Stop> {
        if f.is_empty() {
            return Ok(g);
        }
        if g.is_empty() {
            return Ok(f);
        }
        let union = |mut f: Vec<Term>, g: Vec<Term>| {
            for t in g {
                if !f.contains(&t) {
                    f.push(t);
                }
            }
            f
        };
        if f.iter().any(|t| g.contains(t)) {
            return Ok(union(f, g));
        }
        match self.compare(&f[0], &g[0])? {
            std::cmp::Ordering::Greater => Ok(f),
            std::cmp::Ordering::Less => Ok(g),
            std::cmp::Ordering::Equal => Ok(union(f, g)),
        }
    }

    fn log_of(&self, t: &Term) -> Term {
        match is_exp(t) {
            Some(a) => a.clone(),
            None => call(Func::Ln, vec![t.clone()]),
        }
    }

    /// 速さの比べ方: $\lim\frac{\ln a}{\ln b}$ が 0 なら $a$ が遅い、±∞ なら速い、ほかは同じ
    fn compare(&mut self, a: &Term, b: &Term) -> Result<std::cmp::Ordering, Stop> {
        let q = mul(vec![self.log_of(a), pow(self.log_of(b), Term::int(-1))]);
        Ok(match self.limitinf(&q)? {
            Lim::PlusInf | Lim::MinusInf => std::cmp::Ordering::Greater,
            Lim::Value(v) if v.is_zero() => std::cmp::Ordering::Less,
            Lim::Value(_) => std::cmp::Ordering::Equal,
        })
    }

    /// $x$ を $e^x$ に置き換える（3）。$\ln e^x = x$ などの対数はほどく
    fn moveup(&self, t: &Term) -> Term {
        let x = self.x;
        if !has(t, x) {
            return t.clone();
        }
        match t {
            Term::Sym(_) => exp(self.xs()),
            Term::Add(v) => add(v.iter().map(|a| self.moveup(a)).collect()),
            Term::Mul(v) => mul(v.iter().map(|a| self.moveup(a)).collect()),
            Term::Pow(b, e) => pow(self.moveup(b), self.moveup(e)),
            Term::Fn(Func::Ln, v) if v.len() == 1 => ln_real(&self.moveup(&v[0]), x),
            Term::Fn(f, v) => call(*f, v.iter().map(|a| self.moveup(a)).collect()),
            other => other.clone(),
        }
    }

    /// 先頭の項 $(e_0, c_0)$（$e \sim c_0\omega^{e_0}$）
    fn mrv_leadterm(&mut self, e: &Term) -> Result<(Rat, Term), Stop> {
        if !has(e, self.x) {
            return Ok((Rat::ZERO, e.clone()));
        }
        self.enter()?;
        let r = self.mrv_leadterm_inner(e);
        self.leave();
        r
    }

    fn mrv_leadterm_inner(&mut self, e: &Term) -> Result<(Rat, Term), Stop> {
        let mut omega = self.mrv(e)?;
        if omega.is_empty() {
            return Ok((Rat::ZERO, e.clone()));
        }
        // Ω の要素を文字 Ω‿i に置き換える（小さい順。1 段上げても正規化で指数がまとまらないように）
        omega.sort_by(|a, b| a.size().cmp(&b.size()).then_with(|| a.cmp(b)));
        let syms: Vec<(Term, Term)> = omega.iter().enumerate().map(|(i, t)| (t.clone(), Term::Sym(format!("Ω‿{i}")))).collect();
        let xs = self.xs();
        let up = omega.contains(&xs);
        let mut elems = Vec::with_capacity(omega.len());
        for (t, s) in &syms {
            let Term::Sym(name) = s else { unreachable!() };
            let (real, abs) = if *t == xs {
                // 1 段上げると x は e^x（肩は新しい x）
                (xs.clone(), xs.clone())
            } else {
                let a = is_exp(t).ok_or_else(|| nf("Ω の要素が指数関数でありません"))?;
                let abs = replace(a, &syms);
                if up { (self.moveup(a), self.moveup(&abs)) } else { (a.clone(), abs) }
            };
            elems.push(Elem { name: name.clone(), real, abs });
        }
        let e_abs = replace(e, &syms);
        let e_abs = if up { self.moveup(&e_abs) } else { e_abs };
        let (f, logw) = self.rewrite(&e_abs, &elems)?;
        self.series_lead(&f, &logw)
    }

    /// $\Omega$ を 1 つの $\omega$ で書き換える（4）。`elems` は小さい順。戻り値は書き換えた式と $\ln\omega$（$x$ の式）
    fn rewrite(&mut self, e_abs: &Term, elems: &[Elem]) -> Result<(Term, Term), Stop> {
        let ag = elems[0].real.clone();
        let sig = match self.limitinf(&ag)? {
            Lim::PlusInf => 1,
            Lim::MinusInf => -1,
            Lim::Value(_) => return Err(nf("Ω の要素の肩が発散しません")),
        };
        let logw = if sig > 0 { neg(ag.clone()) } else { ag.clone() };
        let inv_ag = pow(ag.clone(), Term::int(-1));
        let mut forms: Vec<(String, Term)> = Vec::with_capacity(elems.len());
        for el in elems {
            let c = match self.limitinf(&mul(vec![el.real.clone(), inv_ag.clone()]))? {
                Lim::Value(Term::Num(q)) if !q.is_zero() => q,
                _ => return Err(nf("Ω の要素の肩の比が有理数でありません")),
            };
            let mut a = el.abs.clone();
            for (name, form) in &forms {
                a = super::diff::subst(&a, name, form);
            }
            let resid = add(vec![a, neg(mul(vec![Term::Num(c.clone()), ag.clone()]))]);
            let wexp = if sig > 0 { -c } else { c };
            forms.push((el.name.clone(), mul(vec![exp(resid), pow(Term::Sym(W.into()), Term::Num(wexp))])));
        }
        let mut f = e_abs.clone();
        for (name, form) in &forms {
            f = super::diff::subst(&f, name, form);
        }
        Ok((f, logw))
    }

    /// $\omega \to 0^+$ の展開の先頭の項（5）
    fn series_lead(&mut self, f: &Term, logw: &Term) -> Result<(Rat, Term), Stop> {
        let map = Map::Finite(Term::zero(), 1);
        let mut last = nf("先頭の項が決まりません");
        for cap in [2i64, 4, 8, 16, 40] {
            let cap = Rat::from(num::Int::from(cap));
            let s = series::with_log_h(logw.clone(), self.x, || series::expand(f, W, &map, &cap));
            match s {
                Ok(s) => {
                    for (e0, c0) in &s.terms {
                        if *e0 >= s.order {
                            break;
                        }
                        match self.is_zero(c0) {
                            Zero::Yes => continue,
                            Zero::No => return Ok((e0.clone(), c0.clone())),
                            Zero::Unknown => return Err(nf("先頭の係数が 0 かどうか決まりません")),
                        }
                    }
                }
                Err(Stop::TimeUp) => return Err(Stop::TimeUp),
                Err(e) => last = e,
            }
        }
        Err(last)
    }

    /// 係数が 0 か（構造・数の値・$x$ の 2 点の値）
    fn is_zero(&self, c: &Term) -> Zero {
        if c.is_zero() {
            return Zero::Yes;
        }
        if c.is_number() {
            let mut rules = Vec::new();
            return match ball::is_zero(c, &mut rules) {
                Some(true) => Zero::Yes,
                Some(false) => Zero::No,
                None => Zero::Unknown,
            };
        }
        if !has(c, self.x) {
            return Zero::No;
        }
        let mut all_zero = true;
        for (n, d) in [(37i64, 7u64), (61, 9)] {
            let Ok(v) = ball::value(&Term::rat(n, d), 320) else { continue };
            let b = ball::with_values(vec![(self.x.to_string(), v)], || ball::eval(c, 320));
            match b {
                Ok(b) if !b.contains_zero() => return Zero::No,
                Ok(_) => {}
                Err(_) => all_zero = false,
            }
        }
        if all_zero { Zero::Unknown } else { Zero::No }
    }
}

/// 数値の極限（EX10）の相手のための置き換え: $x \to s\,\infty$ の式を、$x = s e^{t}$ を `times` 回した $t \to +\infty$ の式にする。
/// 使うのは恒等式だけ（$\ln e^a = a$・正の因子を対数の外へ・$b^e = e^{e\ln b}$・$\Gamma(z) = e^{\ln\Gamma(z)}$）で、Gruntz の規則は使わない。
/// $\frac{\ln\ln x}{\ln x}$ は $te^{-t}$ になり、数値の外挿で確かめられる速さで近づく
pub fn moved_up(t: &Term, x: &str, s: i32, times: usize) -> Term {
    fn up(t: &Term, x: &str) -> Term {
        if !has(t, x) {
            return t.clone();
        }
        match t {
            Term::Sym(_) => exp(Term::Sym(x.to_string())),
            Term::Add(v) => add(v.iter().map(|a| up(a, x)).collect()),
            Term::Mul(v) => mul(v.iter().map(|a| up(a, x)).collect()),
            Term::Pow(b, e) => {
                let (b2, e2) = (up(b, x), up(e, x));
                if b2 == Term::Atom(Atom::E) || (!has(&e2, x) && e2.as_rat().is_some()) {
                    pow(b2, e2)
                } else {
                    exp(mul(vec![e2, ln_real(&b2, x)]))
                }
            }
            Term::Fn(Func::Ln, v) if v.len() == 1 => ln_real(&up(&v[0], x), x),
            Term::Fn(Func::Gamma, v) if v.len() == 1 => exp(call(Func::LogGamma, vec![up(&v[0], x)])),
            Term::Fn(f, v) => call(*f, v.iter().map(|a| up(a, x)).collect()),
            other => other.clone(),
        }
    }
    let mut t = if s < 0 { super::diff::subst(t, x, &neg(Term::Sym(x.to_string()))) } else { t.clone() };
    for _ in 0..times {
        t = up(&t, x);
    }
    t
}

/// 部分式 `from` を `to` に置き換える（上から。置き換えた中は見ない）
fn replace(t: &Term, map: &[(Term, Term)]) -> Term {
    if let Some((_, to)) = map.iter().find(|(f, _)| f == t) {
        return to.clone();
    }
    match t {
        Term::Add(v) => add(v.iter().map(|a| replace(a, map)).collect()),
        Term::Mul(v) => mul(v.iter().map(|a| replace(a, map)).collect()),
        Term::Pow(b, e) => pow(replace(b, map), replace(e, map)),
        Term::Fn(f, v) => call(*f, v.iter().map(|a| replace(a, map)).collect()),
        other => other.clone(),
    }
}

// ---------------------------------------------------------------- 離散の関数の漸近展開の表

fn mentions(e: &Expr, n: &str) -> bool {
    let mut v = Vec::new();
    e.collect_vars(&mut v);
    v.iter().any(|s| s == n)
}

fn num_e(v: f64) -> Expr {
    Expr::Num(v)
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

/// 中身が $\frac{1}{k + c}$（$c$ は $k$・`n` を含まない）なら $c$
fn reciprocal_shift(body: &Expr, k: &str, n: &str) -> Option<Expr> {
    let Expr::Bin(BinOp::Div, one, den) = body else {
        return match body {
            Expr::Bin(BinOp::Pow, b, e) if matches!(&**e, Expr::Num(v) if *v == -1.0) || e.is_minus_one() => shift_of(b, k, n),
            _ => None,
        };
    };
    if !matches!(&**one, Expr::Num(v) if *v == 1.0) {
        return None;
    }
    shift_of(den, k, n)
}

/// `k + c`・`c + k`・`k` の $c$
fn shift_of(e: &Expr, k: &str, n: &str) -> Option<Expr> {
    let free = |c: &Expr| !mentions(c, k) && !mentions(c, n);
    match e {
        Expr::Var(v) if v == k => Some(num_e(0.0)),
        Expr::Bin(BinOp::Add, a, b) => match (&**a, &**b) {
            (Expr::Var(v), c) | (c, Expr::Var(v)) if v == k && free(c) => Some(c.clone()),
            _ => None,
        },
        Expr::Bin(BinOp::Sub, a, c) if matches!(&**a, Expr::Var(v) if v == k) && free(c) => Some(Expr::Neg(c.clone())),
        _ => None,
    }
}

/// 極限の記法の中の、上端が `n` の式の和を、漸近展開の分かる関数に置き換える（文書 8 の LM2。DM1 の閉じた形とは別）:
/// $\sum_{k=a}^{b}\frac{1}{k + c} = \psi(b + c + 1) - \psi(a + c)$（調和数 $H_n = \psi(n + 1) + \gamma$）、
/// $\sum_{k=a}^{b}\ln k = \ln\Gamma(b + 1) - \ln\Gamma(a)$
pub fn asymptotic_sums(e: &Expr, n: &str) -> Expr {
    let rec = |a: &Expr| asymptotic_sums(a, n);
    match e {
        Expr::Binder { op, var: k, args, body } if op == "sum" && args.len() == 2 && mentions(&args[1], n) && !mentions(&args[0], n) && !mentions(body, n) => {
            let (lo, hi) = (rec(&args[0]), rec(&args[1]));
            if let Some(c) = reciprocal_shift(body, k, n) {
                let top = Expr::Call(Func::Digamma, vec![bin(BinOp::Add, bin(BinOp::Add, hi, c.clone()), num_e(1.0))]);
                let bottom = Expr::Call(Func::Digamma, vec![bin(BinOp::Add, lo, c)]);
                return bin(BinOp::Sub, top, bottom);
            }
            if matches!(&**body, Expr::Call(Func::Ln, a) if matches!(a.as_slice(), [Expr::Var(v)] if v == k)) {
                let top = Expr::Call(Func::LogGamma, vec![bin(BinOp::Add, hi, num_e(1.0))]);
                let bottom = Expr::Call(Func::Ln, vec![Expr::Call(Func::Gamma, vec![lo])]);
                return bin(BinOp::Sub, top, bottom);
            }
            e.clone()
        }
        Expr::Neg(a) => Expr::Neg(Box::new(rec(a))),
        Expr::Bin(op, a, b) => Expr::Bin(*op, Box::new(rec(a)), Box::new(rec(b))),
        Expr::Call(f, a) => Expr::Call(*f, a.iter().map(rec).collect()),
        other => other.clone(),
    }
}
