//! 階乗の逆数の掛かった終わりの無い和の等式 $\forall n\ \sum_{j=0}^n\binom nj\Bigl(\frac1e\sum_{k=0}^\infty\frac{k^j}{k!}\Bigr)=\frac1e\sum_{k=0}^\infty\frac{k^{n+1}}{k!}$
//! （ベル数のドビンスキーの式）を、和の順を替えて。
//!
//! 1. 有限の和の中の $\sum_{k\ge a}t(j,k)$ は、$\sum_{k\ge a}\sum_jt(j,k)$ に。どの $j$ でも $k$ について絶対収束するので、順を替えてよい
//! 2. 中の有限の和を閉じた形にする（$\sum_j\binom njk^j=(1+k)^n$）
//! 3. 両辺の項が同じか、番号を $s$ だけずらすと同じで、余る初めの $s$ 項が 0 なら、両辺は等しい
//!
//! 絶対収束は、項が $\frac1{\Gamma(k+c)}$ と、$k$ の多項式の（$k$ によらない指数の）べき・数の $k$ 乗の積のときだけ言う。等しくないとは言わない

use super::recurring::first;
use crate::eval::Params;
use crate::exact::assume::Props;
use crate::exact::term::{mul, pow, Term};
use crate::exact::{commands, diff, num, solve};
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, Rel};

pub(super) const WHY: &str = "絶対収束する和の順を替え、中の有限の和を閉じた形にして、番号をずらすと項が同じになることから";

/// 和の番号（利用者の書けない名前）
const ROW: &str = "k′";
const COLUMN: &str = "j′";

/// $\sum_{k\ge a}t(k)$
struct Endless {
    from: i64,
    term: Term,
}

struct Reader<'a> {
    n: &'a str,
    params: &'a Params,
}

fn has(t: &Term, x: &str) -> bool {
    solve::contains(t, x)
}

fn factors(t: &Term) -> Vec<Term> {
    if let Term::Mul(v) = t { v.clone() } else { vec![t.clone()] }
}

fn whole(e: &Expr) -> Option<i64> {
    if let Expr::Num(v) = e { (v.fract() == 0.0 && v.abs() < 1e6).then_some(*v as i64) } else { None }
}

fn renamed(e: &Expr, old: &str, new: &str) -> Expr {
    e.substitute(&|v| (v == old).then(|| Expr::Var(new.into())))
}

/// 中に和があるか
fn summed(e: &Expr) -> bool {
    let hit = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        hit.set(hit.get() || matches!(x, Expr::Binder { .. }));
        None
    });
    hit.get()
}

/// $k$ についての和が絶対収束する形か
fn fast(t: &Term) -> bool {
    let mut falls = false;
    let fine = factors(t).iter().all(|f| match f {
        f if !has(f, ROW) => true,
        Term::Pow(b, e) => match &**b {
            Term::Fn(Func::Gamma, v) if v.len() == 1 => {
                let line = solve::poly_in(&v[0], ROW).filter(|c| c.len() == 2 && c[1].is_one());
                let down = e.as_rat().is_some_and(|q| num::sign(q) < 0);
                falls |= line.is_some() && down;
                line.is_some() && down
            }
            // 数の k 乗・多項式のべき
            b if !has(b, ROW) => solve::poly_in(e, ROW).is_some_and(|c| c.len() == 2),
            b => !has(e, ROW) && solve::poly_in(b, ROW).is_some(),
        },
        f => solve::poly_in(f, ROW).is_some(),
    });
    fine && falls
}

/// 二項定理 $\sum_{j=0}^N\binom Njb^{\,j}=(1+b)^N$（$b$ は $j$ によらない式。$b=0$ でも $0^0=1$ で正しい）
fn binomial(own: &[Term], lo: &Term, hi: &Term) -> Option<Term> {
    if !lo.is_zero() {
        return None;
    }
    let (mut chosen, mut base) = (false, Term::one());
    for f in own {
        match f {
            Term::Fn(Func::NCr, v) if v.len() == 2 && !chosen && commands::expand(&crate::exact::term::sub(v[0].clone(), hi.clone())).is_zero() && v[1] == Term::Sym(COLUMN.into()) => chosen = true,
            Term::Pow(b, e) if !has(b, COLUMN) && **e == Term::Sym(COLUMN.into()) => base = mul(vec![base, (**b).clone()]),
            _ => return None,
        }
    }
    chosen.then(|| pow(commands::expand(&crate::exact::term::add(vec![Term::one(), base])), hi.clone()))
}

/// $\frac1{\Gamma(k+c)}$ を $\frac1{\Gamma(k)}$ と $k$ の 1 次式の積に（$k\ge1$ で使う）
fn level(t: &Term) -> Term {
    let me = Term::Sym(ROW.into());
    mul(factors(t).into_iter().map(|f| {
        let Term::Pow(b, e) = &f else { return f };
        let (Term::Fn(Func::Gamma, v), Some(power)) = (&**b, e.as_rat().cloned()) else { return f };
        let shift = v.first().map(|a| commands::expand(&crate::exact::term::sub(a.clone(), me.clone()))).and_then(|s| s.as_rat().and_then(num::as_int)).and_then(|s| i64::try_from(&s).ok()).filter(|s| s.abs() <= 64);
        let Some(c) = shift else { return f };
        let power = Term::Num(power);
        // Γ(k+c) = Γ(k)·k(k+1)…(k+c−1)、Γ(k−m) = Γ(k)/((k−1)…(k−m))
        let mut out = vec![pow(crate::exact::term::call(Func::Gamma, vec![me.clone()]), power.clone())];
        for i in 0..c.max(0) {
            out.push(pow(crate::exact::term::add(vec![me.clone(), Term::int(i)]), power.clone()));
        }
        for i in 1..=(-c).max(0) {
            out.push(pow(crate::exact::term::add(vec![me.clone(), Term::int(-i)]), crate::exact::term::neg(power.clone())));
        }
        mul(out)
    }).collect())
}

impl Reader<'_> {
    fn term(&self, e: &Expr) -> Option<Term> {
        let own = |v: &str| (Term::Sym(v.into()), Props::NATURAL);
        let ((n, a), (k, b), (j, c)) = (own(self.n), own(ROW), own(COLUMN));
        let t = crate::complex_rows::term_of(e, &[(self.n, n, a), (ROW, k, b), (COLUMN, j, c)], self.params).ok()?;
        (!t.has_division_by_zero()).then_some(t)
    }

    /// 番号の式で決めた数列の項を、その式に
    fn opened(&self, e: &Expr) -> Expr {
        e.rewrite(&|x| {
            let Expr::Index { name, index } = x else { return None };
            let def = crate::expand::seq_def(name)?;
            let (v, body) = def.explicit()?;
            // 定義の和の番号が、入れる番号の文字と同じ名前のことがある（B_k の中の Σ_k）
            let body = body.rewrite(&|x| match x {
                Expr::Binder { op, var, args, body } if op == "sum" => Some(Expr::Binder { op: op.clone(), var: ROW.into(), args: args.clone(), body: Box::new(renamed(body, var, ROW)) }),
                _ => None,
            });
            Some(body.substitute(&|n| (n == v).then(|| (**index).clone())))
        })
    }

    fn read(&self, e: &Expr) -> Option<Endless> {
        match e {
            Expr::Binder { op, var, args, body } if op == "sum" && args.len() == 2 => {
                if args[1].infinity_sign() == Some(1) {
                    // 終わりの無い和の中の和は、番号の名前が混ざるので読まない
                    if summed(body) {
                        return None;
                    }
                    let term = self.term(&renamed(body, var, ROW))?;
                    return fast(&term).then_some(Endless { from: whole(&args[0])?, term });
                }
                // 有限の和の中。端は番号の式
                let inner = self.read(&renamed(body, var, COLUMN))?;
                let (lo, hi) = (self.term(&args[0])?, self.term(&args[1])?);
                let budget = crate::exact::Budget::new(crate::exact::DEFAULT_WORK / 5);
                // 番号によらない因子は外に
                let (own, rest): (Vec<Term>, Vec<Term>) = factors(&inner.term).into_iter().partition(|f| has(f, COLUMN));
                let closed = match binomial(&own, &lo, &hi) {
                    Some(t) => t,
                    None => crate::exact::finite_sum::closed_form(&mul(own), COLUMN, &lo, &hi, &budget).ok()??,
                };
                Some(Endless { from: inner.from, term: mul([rest, vec![closed]].concat()) })
            }
            Expr::Bin(BinOp::Mul, a, b) => {
                let (s, c) = match self.read(b) { Some(s) => (s, a), None => (self.read(a)?, b) };
                Some(Endless { from: s.from, term: mul(vec![self.term(c)?, s.term]) })
            }
            Expr::Bin(BinOp::Div, a, b) => {
                let s = self.read(a)?;
                Some(Endless { from: s.from, term: mul(vec![s.term, pow(self.term(b)?, Term::int(-1))]) })
            }
            Expr::Neg(a) => {
                let s = self.read(a)?;
                Some(Endless { from: s.from, term: mul(vec![Term::int(-1), s.term]) })
            }
            _ => None,
        }
    }

    /// 番号 `k` の項が 0 か（$0^{n+1}$ の指数が、どの番号 n ≥ `least` でも正）
    fn zero_at(&self, t: &Term, k: i64, least: i64) -> bool {
        factors(t).iter().any(|f| {
            let (b, e) = if let Term::Pow(b, e) = f { ((**b).clone(), (**e).clone()) } else { (f.clone(), Term::one()) };
            if has(&e, ROW) || !diff::subst_checked(&b, ROW, &Term::int(k)).is_ok_and(|v| commands::expand(&v).is_zero()) {
                return false;
            }
            let Some(line) = solve::poly_in(&commands::expand(&e), self.n) else { return false };
            let at = |i: usize| line.get(i).and_then(|c| c.as_rat()).cloned().or_else(|| (i >= line.len()).then_some(num::Rat::ZERO));
            line.len() <= 2 && at(0).zip(at(1)).is_some_and(|(c, s)| num::sign(&s) >= 0 && num::sign(&(c + s * num::Rat::from(least))) > 0)
        }) && !diff::subst_checked(t, ROW, &Term::int(k)).is_err()
    }

    /// 項が、どの番号でも同じ式か
    fn alike(&self, a: &Term, b: &Term, least: i64, from: i64) -> bool {
        let text = |t: &Term| {
            let t = diff::subst(&diff::subst(t, ROW, &Term::Sym("k".into())), self.n, &Term::Sym("n".into()));
            crate::parser::parse_with(&crate::complex_rows::text(&t), &crate::expand::names()).ok()
        };
        // 階乗のずれをそろえて、同じ式か
        if from >= 1 && commands::expand(&crate::exact::term::sub(level(a), level(b))).is_zero() {
            return true;
        }
        // 共通の定数（1/e）は約しておく
        let (mut p, mut q) = (factors(a), factors(b));
        p.retain(|f| match q.iter().position(|g| g == f) {
            Some(i) => {
                q.remove(i);
                false
            }
            None => true,
        });
        let (p, q) = (mul(p), mul(q));
        if commands::expand(&crate::exact::term::sub(p.clone(), q.clone())).is_zero() {
            return true;
        }
        if self.n != "n" && (has(&p, "n") || has(&q, "n")) {
            return false;
        }
        let (Some(p), Some(q)) = (text(&p), text(&q)) else { return false };
        let letters = ["n".to_string(), "k".to_string()];
        // 番号の範囲での条件（1 次式が 1 以上）
        let sure = |need: Formula| {
            let range = |low: i64| Some(Box::new(crate::parser::SetE::Inter(Box::new(crate::parser::SetE::Numbers('ℤ')), Box::new(crate::parser::SetE::Interval { lo: Expr::Num(low as f64), hi: Expr::Num(f64::INFINITY), lo_open: false, hi_open: true }))));
            let quant = |var: &str, low: i64, body: Formula| Formula::Quant { exists: false, var: var.into(), range: range(low), body: Box::new(body) };
            super::holds(&quant("n", least, quant("k", from, need)), self.params) == Some(true)
        };
        super::creative::same(&p, &q, &letters, &letters, &sure, self.params)
    }
}

/// 両辺が等しいと示せたか
pub(super) fn shown(f: &Formula, params: &Params) -> bool {
    read(f, params).unwrap_or(false)
}

fn read(f: &Formula, params: &Params) -> Option<bool> {
    let Formula::Quant { exists: false, var, range, body } = f else { return None };
    let Formula::Chain(c) = &**body else { return None };
    let ([l, r], [Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
    let least = first(range.as_deref())?;
    let reader = Reader { n: var, params };
    let (a, b) = (reader.read(&reader.opened(l))?, reader.read(&reader.opened(r))?);
    for s in -3..=3i64 {
        // b の番号を s だけ進めると a の項: Σ_{k≥b.from} b = (初めの項) + Σ_{k≥a.from} b(k + s)
        let (extra_b, extra_a) = (b.from..a.from + s, a.from + s..b.from);
        if !extra_b.clone().all(|k| reader.zero_at(&b.term, k, least)) || !extra_a.clone().all(|k| reader.zero_at(&a.term, k - s, least)) {
            continue;
        }
        let moved = diff::subst_checked(&b.term, ROW, &crate::exact::term::add(vec![Term::Sym(ROW.into()), Term::int(s)])).ok()?;
        if reader.alike(&a.term, &moved, least, a.from.max(b.from - s)) {
            return Some(true);
        }
    }
    None
}
