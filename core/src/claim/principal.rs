//! 主値の対数・偏角の入った、複素数の文字の等式 $e^{\operatorname{Log}z}=z$・$\operatorname{Log}(zw)=\operatorname{Log}z+\operatorname{Log}w$。
//!
//! $\operatorname{Log}$（$\operatorname{Arg}$ は両辺にあるとき）を書いた等式で、決めていない文字が $z,w,z_1,\dots$ だけの行は、
//! 「両辺の値があるどの複素数でも」の文と読む。$\forall z\in\mathbb C\setminus\{0\}$ と書いた文も同じ道:
//!
//! 1. 反例: 決まった点（$-1$・$i$・$2\pi i$ など）を入れ、両辺を別々に厳密に計算する。誤差の範囲つきの差が 0 を含まなければ、偽
//! 2. 証明: $\operatorname{Log}u=\ln\lvert u\rvert+i\operatorname{Arg}u$・$e^{i\operatorname{Arg}u}=\frac u{\lvert u\rvert}$・$u\bar u=\lvert u\rvert^2$ で
//!    両辺をそろえ、差が式の形で 0 になれば、真（[`Even`]）。$\operatorname{Arg}(uv)$ を和に分けることはしない
//!
//! どちらでも決まらなければ、決められないと言う

use super::{pair_text, C};
use crate::equation::Plot;
use crate::eval::Params;
use crate::exact::convert::Converter;
use crate::exact::term::{add, call, mul, neg, pow, sub, Atom, Term};
use crate::exact::{ball, commands, num, solve, zero_test};
use crate::functions::Func;
use crate::parser::{Expr, Formula, Rel, SetE};

/// 1 行の計算に使ってよい仕事の量
const WORK: u64 = 400_000;

fn i() -> Term {
    Term::Atom(Atom::I)
}

fn exp(u: Term) -> Term {
    pow(Term::Atom(Atom::E), u)
}

/// 反例を探す点と、その書き方（簡単な順）
fn points() -> Vec<(&'static str, Term)> {
    let at = |a: i64, b: i64| add(vec![Term::int(a), mul(vec![Term::int(b), i()])]);
    let turn = |k: i64, d: u64| mul(vec![Term::rat(k, d), Term::Atom(Atom::Pi), i()]);
    vec![
        ("−1", at(-1, 0)), ("i", at(0, 1)), ("−i", at(0, -1)), ("1", at(1, 0)), ("−1+i", at(-1, 1)), ("−1−i", at(-1, -1)), ("1+i", at(1, 1)), ("1−i", at(1, -1)),
        ("2", at(2, 0)), ("−2", at(-2, 0)), ("2i", at(0, 2)), ("4i", at(0, 4)), ("−4i", at(0, -4)), ("2πi", turn(2, 1)), ("3πi/2", turn(3, 2)), ("1/2", Term::rat(1, 2)),
        ("2+3i", at(2, 3)), ("−3+4i", at(-3, 4)), ("0", Term::zero()),
    ]
}

/// 読んだ等式
struct Said {
    left: Expr,
    right: Expr,
    letters: Vec<String>,
    /// 量化の範囲から除いた点（$\mathbb C\setminus\{0\}$）
    except: Vec<Expr>,
}

fn has_call(e: &Expr, f: Func) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        found.set(found.get() || matches!(x, Expr::Call(g, _) if *g == f));
        None
    });
    found.get()
}

/// 複素数の文字か（$z$・$w$・$z_1$・$w_2$。スライダー・定義の名前は除く）
fn complex_letter(n: &str, params: &Params) -> bool {
    n.starts_with(['z', 'w']) && n[1..].chars().all(|c| c.is_ascii_digit()) && !params.contains_key(n) && !crate::expand::is_defined(n)
}

fn read(source: &str, params: &Params) -> Option<Said> {
    let f = crate::views::complex_sets::written(|| crate::parser::parse_formula(source, &crate::expand::names())).ok()?;
    let mut f = &f;
    let (mut bound, mut except) = (Vec::new(), Vec::new());
    while let Formula::Quant { exists: false, var, range: Some(range), body } = f {
        match &**range {
            SetE::Numbers('ℂ') => {}
            SetE::Diff(all, out) => match (&**all, &**out) {
                (SetE::Numbers('ℂ'), SetE::Finite(v)) => except.extend(v.iter().cloned()),
                _ => return None,
            },
            _ => return None,
        }
        bound.push(var.clone());
        f = body;
    }
    let Formula::Chain(c) = f else { return None };
    let ([left, right], [Rel::Eq]) = (&c.exprs[..], &c.rels[..]) else { return None };
    let names = |e: &Expr| {
        let mut v = Vec::new();
        e.collect_vars(&mut v);
        v.retain(|n| !params.contains_key(n) && !crate::expand::is_defined(n));
        v
    };
    let (a, b) = (names(left), names(right));
    let mut letters = Vec::new();
    for n in a.iter().chain(&b) {
        if !(bound.contains(n) || bound.is_empty() && complex_letter(n, params)) {
            return None;
        }
        if !letters.contains(n) {
            letters.push(n.clone());
        }
    }
    // 片側だけに文字のある等式（Log z = 1 + i）は方程式、w = Log z は写像
    let alone = |e: &Expr, other: &[String]| matches!(e, Expr::Var(n) if !other.contains(n));
    if letters.is_empty() || bound.is_empty() && (a.is_empty() || b.is_empty() || alone(left, &b) || alone(right, &a)) {
        return None;
    }
    let both = |f| has_call(left, f) && has_call(right, f);
    // $\operatorname{Arg}$ は、両辺にあるか、i と一緒に使ったとき（$\lvert z\rvert e^{i\operatorname{Arg}z}=z$）
    let turned = |e: &Expr| has_call(e, Func::Arg) && crate::parser::uses_i(e);
    (crate::textbook::principal::uses_log(source) || both(Func::Arg) || turned(left) || turned(right)).then(|| Said { left: left.clone(), right: right.clone(), letters, except })
}

/// 誤差の範囲つきの値の差が 0 を含まないとき、両辺の値
fn differ(l: &Term, r: &Term) -> Option<[C; 2]> {
    if !l.is_number() || !r.is_number() {
        return None;
    }
    let (a, b) = (ball::value(l, 96).ok()?, ball::value(r, 96).ok()?);
    if ball::add(&a, &ball::neg(&b)).contains_zero() {
        return None;
    }
    let c = |v: &ball::Ball| {
        let (x, y) = v.to_f64();
        C::new(x, y)
    };
    Some([c(&a), c(&b)])
}

/// 反例の点（文字ごとの書き方）と、両辺の値
fn counterexample(c: &mut Converter, s: &Said) -> Option<(Vec<&'static str>, [C; 2])> {
    let out: Vec<Term> = s.except.iter().filter_map(|e| c.term(e).ok()).collect();
    let pool: Vec<(&str, Term)> = points().into_iter().filter(|(_, p)| !out.iter().any(|q| sub(p.clone(), q.clone()).is_zero())).collect();
    let n = s.letters.len();
    let mut try_at = |at: &[usize]| {
        let bound = || s.letters.iter().zip(at).map(|(v, k)| (v.clone(), pool[*k].1.clone())).collect::<Vec<_>>();
        let (l, r) = (c.term_with(bound(), &s.left).ok()?, c.term_with(bound(), &s.right).ok()?);
        differ(&l, &r).map(|v| (at.iter().map(|k| pool[*k].0).collect::<Vec<_>>(), v))
    };
    if n == 1 {
        return (0..pool.len()).find_map(|k| try_at(&[k]));
    }
    // 2 つ目までの組。3 つ目からは、初めの 2 つと同じ点を交互に
    let mut pairs: Vec<(usize, usize)> = (0..pool.len()).flat_map(|a| (0..pool.len()).map(move |b| (a, b))).collect();
    pairs.sort_by_key(|(a, b)| (a + b, *a.max(b)));
    pairs.into_iter().find_map(|(a, b)| try_at(&(0..n).map(|k| if k % 2 == 0 { a } else { b }).collect::<Vec<_>>()))
}

/// 両辺をそろえる書き直し。文字ごとに、共役 $\bar z=\frac{\lvert z\rvert^2}z$ と大きさ $\lvert z\rvert$（正の実数）の名前を使う
struct Even<'a> {
    letters: &'a [String],
}

impl Even<'_> {
    fn moves(&self, u: &Term) -> bool {
        self.letters.iter().any(|z| solve::contains(u, z))
    }

    fn size_name(z: &str) -> Term {
        Term::Sym(format!("|{z}|"))
    }

    /// $\bar u$（[`Self::of`] を通した u の）
    fn conj(&self, u: &Term) -> Option<Term> {
        if u.is_number() {
            let v = call(Func::Conj, vec![u.clone()]);
            return (!matches!(v, Term::Fn(Func::Conj, _))).then_some(v);
        }
        Some(match u {
            Term::Sym(s) if self.letters.contains(s) => mul(vec![pow(Self::size_name(s), Term::int(2)), pow(u.clone(), Term::int(-1))]),
            Term::Sym(_) => u.clone(),
            Term::Add(v) => add(v.iter().map(|a| self.conj(a)).collect::<Option<_>>()?),
            Term::Mul(v) => mul(v.iter().map(|a| self.conj(a)).collect::<Option<_>>()?),
            Term::Pow(b, e) if e.as_rat().and_then(num::as_int).is_some() => pow(self.conj(b)?, (**e).clone()),
            Term::Pow(b, e) if **b == Term::Atom(Atom::E) => exp(self.conj(e)?),
            // 正の実数の対数・偏角・大きさは実数
            Term::Fn(Func::Ln, a) if matches!(a.as_slice(), [Term::Sym(s)] if s.starts_with('|')) || matches!(a.as_slice(), [Term::Fn(Func::Abs, _)]) => u.clone(),
            Term::Fn(Func::Arg | Func::Abs, _) => u.clone(),
            Term::Fn(f @ (Func::Sin | Func::Cos | Func::Sinh | Func::Cosh), a) if a.len() == 1 => call(*f, vec![self.conj(&a[0])?]),
            _ => return None,
        })
    }

    /// $\lvert u\rvert$（[`Self::of`] を通した u の）
    fn size(&self, u: &Term) -> Term {
        match u {
            u if u.is_number() => call(Func::Abs, vec![u.clone()]),
            Term::Sym(s) if self.letters.contains(s) => Self::size_name(s),
            Term::Sym(_) => u.clone(),
            Term::Mul(v) => mul(v.iter().map(|a| self.size(a)).collect()),
            Term::Pow(b, e) if e.as_rat().and_then(num::as_int).is_some() => pow(self.size(b), (**e).clone()),
            Term::Pow(b, e) if **b == Term::Atom(Atom::E) => match self.conj(e) {
                Some(bar) => exp(commands::expand(&mul(vec![Term::rat(1, 2), add(vec![(**e).clone(), bar])]))),
                None => call(Func::Abs, vec![u.clone()]),
            },
            _ => call(Func::Abs, vec![u.clone()]),
        }
    }

    /// 大きさ（0 以上の実数。対数の中では正）だけの積か
    fn positive(&self, u: &Term) -> bool {
        match u {
            Term::Sym(s) => s.starts_with('|'),
            Term::Fn(Func::Abs, _) => true,
            Term::Mul(v) => v.iter().all(|a| self.positive(a)),
            Term::Pow(b, e) => self.positive(b) && e.as_rat().is_some(),
            u => crate::exact::term::is_positive_number(u),
        }
    }

    /// 正の実数 $m$ の対数（積は和に）
    fn real_log(m: &Term) -> Term {
        match m {
            Term::Mul(v) => add(v.iter().map(Self::real_log).collect()),
            Term::Pow(b, e) if **b == Term::Atom(Atom::E) => (**e).clone(),
            Term::Pow(b, e) if e.as_rat().is_some() => mul(vec![(**e).clone(), Self::real_log(b)]),
            m => call(Func::Ln, vec![m.clone()]),
        }
    }

    /// $\ln\lvert u\rvert+i\operatorname{Arg}u$
    fn log(&self, u: &Term) -> Term {
        if self.positive(u) {
            return Self::real_log(u);
        }
        add(vec![Self::real_log(&self.size(u)), mul(vec![i(), call(Func::Arg, vec![u.clone()])])])
    }

    /// $e^x$: $x$ の中の $k(\ln\lvert u\rvert)$ と整数 $k$ の $ki\operatorname{Arg}u$ を外へ
    fn exp(&self, x: &Term) -> Term {
        let x = commands::expand(x);
        let parts = if let Term::Add(v) = &x { v.clone() } else { vec![x] };
        let (mut out, mut rest) = (Vec::new(), Vec::new());
        for p in parts {
            let fs = if let Term::Mul(v) = &p { v.clone() } else { vec![p.clone()] };
            let (kept, seen): (Vec<Term>, Vec<Term>) = fs.into_iter().partition(|f| !matches!(f, Term::Fn(Func::Ln | Func::Arg, a) if a.iter().any(|a| self.moves(a) || solve_size(a))));
            match (seen.as_slice(), mul(kept)) {
                ([Term::Fn(Func::Ln, a)], k) if k.as_rat().is_some() => out.push(pow(a[0].clone(), k)),
                ([Term::Fn(Func::Arg, a)], k) if num::as_int(mul(vec![k.clone(), neg(i())]).as_rat().unwrap_or(&num::Rat::from_parts(num::Int::ONE, num::Nat::from(2u8)))).is_some() => {
                    let k = mul(vec![k, neg(i())]);
                    out.push(pow(mul(vec![a[0].clone(), pow(self.size(&a[0]), Term::int(-1))]), k));
                }
                _ => rest.push(p),
            }
        }
        out.push(exp(add(rest)));
        mul(out)
    }

    fn of(&self, u: &Term) -> Option<Term> {
        if !self.moves(u) {
            return Some(u.clone());
        }
        Some(match u {
            Term::Sym(_) => u.clone(),
            Term::Add(v) => add(v.iter().map(|a| self.of(a)).collect::<Option<_>>()?),
            Term::Mul(v) => mul(v.iter().map(|a| self.of(a)).collect::<Option<_>>()?),
            Term::Pow(b, e) => {
                let (b, e) = (self.of(b)?, self.of(e)?);
                match e.as_rat().and_then(num::as_int) {
                    Some(k) => match &b {
                        // |u|² = u ū
                        Term::Fn(Func::Abs, a) if (k.clone() % num::Int::from(2)) == num::Int::ZERO => pow(mul(vec![a[0].clone(), self.conj(&a[0])?]), Term::Num(num::Rat::from(k / num::Int::from(2)))),
                        _ => pow(b, e),
                    },
                    None if b == Term::Atom(Atom::E) => self.exp(&e),
                    // 主値の累乗 b^e = e^{e Log b}
                    None if self.moves(&b) => self.exp(&mul(vec![e, self.log(&b)])),
                    None => self.exp(&mul(vec![e, call(Func::Ln, vec![b])])),
                }
            }
            Term::Fn(f, a) if a.len() == 1 => {
                let p = self.of(&a[0])?;
                match f {
                    Func::Ln => self.log(&p),
                    Func::Arg if self.positive(&p) => Term::zero(),
                    Func::Sqrt => self.exp(&mul(vec![Term::rat(1, 2), self.log(&p)])),
                    Func::Exp => self.exp(&p),
                    Func::Abs => self.size(&p),
                    Func::Conj => self.conj(&p)?,
                    Func::Re => mul(vec![Term::rat(1, 2), add(vec![p.clone(), self.conj(&p)?])]),
                    Func::Im => mul(vec![Term::rat(-1, 2), i(), sub(p.clone(), self.conj(&p)?)]),
                    _ => call(*f, vec![p]),
                }
            }
            _ => return None,
        })
    }
}

/// 大きさの名前 $\lvert z\rvert$ を含むか
fn solve_size(u: &Term) -> bool {
    let mut names = Vec::new();
    solve::collect_syms(u, &mut names);
    names.iter().any(|n| n.starts_with('|'))
}

fn proved(c: &mut Converter, s: &Said) -> bool {
    let bound = || s.letters.iter().map(|v| (v.clone(), Term::Sym(v.clone()))).collect::<Vec<_>>();
    let (Ok(l), Ok(r)) = (c.term_with(bound(), &s.left), c.term_with(bound(), &s.right)) else { return false };
    let e = Even { letters: &s.letters };
    let (Some(l), Some(r)) = (e.of(&l), e.of(&r)) else { return false };
    let d = commands::expand(&sub(l, r));
    d.is_zero() || s.letters.first().is_some_and(|z| zero_test::is_zero(&d, z) == zero_test::Verdict::Zero)
}

/// 主値の入った複素数の等式の行。当てはまらない行は None
pub(crate) fn row(source: &str, params: &Params) -> Option<Result<Plot, String>> {
    if !source.contains("{Arg}") && !crate::textbook::principal::uses_log(source) {
        return None;
    }
    let s = read(source, params)?;
    let defs = crate::expand::current_defs();
    let (found, shown) = crate::exact::with_work_limit(WORK, || {
        let mut c = Converter::new(&defs, params);
        let found = counterexample(&mut c, &s);
        let shown = found.is_none() && proved(&mut c, &s) && !crate::exact::exhausted();
        (found, shown)
    })
    .0;
    crate::views::note_sliders(source, params);
    let used: Vec<String> = params.keys().filter(|n| s.left.uses_var(n) || s.right.uses_var(n)).cloned().collect();
    let when = super::when_text(&used, params);
    let names: Vec<String> = s.letters.iter().map(|n| crate::expand::screen_name(n)).collect();
    let kind = if let Some((at, [a, b])) = found {
        let at: Vec<String> = names.iter().zip(at).map(|(n, v)| format!("{n} = {v}")).collect();
        let (a, b) = pair_text(a, b);
        format!("成り立たない（偽）{when}。反例: {}（左 {a}、右 {b}）", at.join("、"))
    } else if shown {
        format!("成り立つ（真）{when}。両辺の値があるどの複素数 {} でも", names.join(", "))
    } else {
        "真偽は決められません（反例は見つかりませんが、すべてで成り立つことも示せません）".into()
    };
    crate::expand::set_kind(kind);
    Some(Ok(Plot::Multi(Vec::new())))
}
