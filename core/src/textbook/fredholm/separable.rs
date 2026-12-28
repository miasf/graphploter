//! 分かれる核 $K(x,y)=\sum_{r=1}^na_r(x)b_r(y)$ の積分方程式を、$n$ 元の連立 1 次方程式に直して厳密に解く。
//!
//! $c_r=\int_a^bb_r(y)u(y)\,dy$ と置くと $u=g+\lambda\sum_rc_ra_r$。これを $c_r$ の式に戻すと
//! $c_r-\lambda\sum_sA_{rs}c_s=f_r$、$A_{rs}=\int b_ra_s$、$f_r=\int b_rg$。
//!
//! - $\det(I-\lambda A)\ne0$ なら解は 1 つ。0 なら、式が食い違えば解なし、食い違わなければ $\ker(I-\lambda A)$ の分だけ足せる
//! - 0 かどうかは厳密な値で決める。決まらなければ、決められないと書く
//! - 核を分けるのは式の形: 展開・$\cos(x-y)$ などの加法定理・$e^{x+y}=e^xe^y$

use super::{Answer, Found, X, Y};
use crate::eval::Params;
use crate::exact::assume::{Assumptions, Props};
use crate::exact::definite::definite;
use crate::exact::integrate::has;
use crate::exact::latex::{to_engine, to_latex, Style};
use crate::exact::limit::Point;
use crate::exact::matrix::{rref, EMat};
use crate::exact::term::{add, call, div, mul, neg, pow, Atom, Term};
use crate::exact::{ball, convert::Converter};
use crate::functions::Func;
use crate::parser::Expr;

/// 仕事の量の上限
const WORK: u64 = 3_000_000;

/// 核の部品
#[derive(Debug, Clone)]
pub(crate) struct Parts {
    /// $a_r(x)$ と $b_r(y)$
    pub pairs: Vec<(Term, Term)>,
    /// $A_{rs}=\int_a^bb_r(y)a_s(y)\,dy$（書けたとき）
    pub gram: Option<EMat>,
    from: Point,
    to: Point,
}

impl Parts {
    /// 0 でない固有値（$A$ の固有値。重なる分も。数値）
    pub fn eigenvalues(&self) -> Option<Vec<(f64, f64)>> {
        let m = self.gram.as_ref()?;
        let a: Vec<f64> = m.a.iter().map(number).collect::<Option<_>>()?;
        let size = a.iter().fold(0.0, |s: f64, v| s.max(v.abs()));
        let mut e = fieldnum::fredholm::eigenvalues(m.rows, &a)?;
        e.retain(|z| z.0.hypot(z.1) > 1e-12 * size);
        Some(e)
    }

    /// 0 でない固有値の、厳密な形（大きい順でない。全部が実数で、根号で書けたとき）
    pub fn exact_eigenvalues(&self) -> Option<Vec<Term>> {
        let m = self.gram.as_ref()?;
        if !m.a.iter().all(|t| t.as_rat().is_some()) {
            return None;
        }
        let roots = crate::exact::eigen::real_roots(m).ok()??;
        Some(roots.into_iter().filter(|r| !r.0.is_zero()).flat_map(|(t, k)| vec![t; k]).collect())
    }
}

/// 数の式の値（実数だけ）
pub(crate) fn number(t: &Term) -> Option<f64> {
    let (re, im) = ball::value(t, 64).ok()?.to_f64();
    (im.abs() <= 1e-15 * (1.0 + re.abs()) && re.is_finite()).then_some(re)
}

/// 数 `mu` が固有値か（厳密に。決まらなければ None）
pub(crate) fn is_eigenvalue(p: &Parts, mu: &Expr, params: &Params) -> Option<bool> {
    let m = p.gram.as_ref()?;
    crate::exact::with_work_limit(WORK, || {
        let mu = term(mu, params).filter(Term::is_number)?;
        let a = (0..m.rows * m.cols).map(|k| if k / m.cols == k % m.cols { add(vec![m.a[k].clone(), neg(mu.clone())]) } else { m.a[k].clone() }).collect();
        ball::is_zero(&crate::exact::matrix::det(&EMat { rows: m.rows, cols: m.cols, a }).ok()?, &mut Vec::new())
    })
    .0
}

fn letters() -> Assumptions {
    Assumptions::new().with(X, Props::REAL).with(Y, Props::REAL)
}

fn term(e: &Expr, params: &Params) -> Option<Term> {
    let defs = crate::expand::current_defs();
    let t = Converter::new(&defs, params).with_letters(&[X.into(), Y.into()], &[], e).ok()?;
    (!crate::exact::exhausted()).then_some(t)
}

fn point(e: &Expr, params: &Params) -> Option<Point> {
    match e.infinity_sign() {
        Some(1) => Some(Point::PlusInf),
        Some(_) => Some(Point::MinusInf),
        None => term(e, params).filter(Term::is_number).map(Point::Finite),
    }
}

/// 足し算の形 $p(x)+q(y)$ に分ける
fn sum_of(t: &Term) -> Option<(Term, Term)> {
    let (mut p, mut q) = (Vec::new(), Vec::new());
    let flat = expanded(t);
    let items = if let Term::Add(v) = &flat { v.clone() } else { vec![flat] };
    for i in items {
        match (has(&i, X), has(&i, Y)) {
            (true, true) => return None,
            (_, false) => p.push(i),
            _ => q.push(i),
        }
    }
    Some((add(p), add(q)))
}

fn expanded(t: &Term) -> Term {
    crate::exact::simplify::transform("expand", t, &letters()).unwrap_or_else(|| t.clone())
}

type Pairs = Vec<(Term, Term)>;

/// 同じ $b$ の $a$・同じ $a$ の $b$ をまとめ、0 を捨てる
fn merged(list: Pairs) -> Pairs {
    let mut out: Pairs = Vec::new();
    for (a, b) in list {
        match out.iter_mut().find(|o| o.1 == b) {
            Some(o) => o.0 = add(vec![o.0.clone(), a]),
            None => out.push((a, b)),
        }
    }
    let mut done: Pairs = Vec::new();
    for (a, b) in out {
        if a.is_zero() || b.is_zero() {
            continue;
        }
        match done.iter_mut().find(|o| o.0 == a) {
            Some(o) => o.1 = add(vec![o.1.clone(), b]),
            None => done.push((a, b)),
        }
    }
    done
}

/// $x\ge0,\ y\ge0$ のとき、負にならないと式の形で分かるか
fn never_negative(t: &Term) -> bool {
    match t {
        Term::Sym(_) => true,
        Term::Mul(v) | Term::Add(v) => v.iter().all(never_negative),
        Term::Pow(b, _) => never_negative(b),
        t => crate::exact::term::is_positive_number(t),
    }
}

/// 核を $\sum a_r(x)b_r(y)$ に分ける。`right` は、区間が 0 以上の側にあるか
fn separate(t: &Term, right: bool) -> Option<Pairs> {
    if crate::exact::exhausted() {
        return None;
    }
    if !has(t, Y) {
        return Some(vec![(t.clone(), Term::one())]);
    }
    if !has(t, X) {
        return Some(vec![(Term::one(), t.clone())]);
    }
    let product = |p: &Pairs, q: &Pairs| -> Pairs { merged(p.iter().flat_map(|(a, b)| q.iter().map(move |(c, d)| (mul(vec![a.clone(), c.clone()]), mul(vec![b.clone(), d.clone()])))).collect()) };
    match t {
        Term::Add(v) => {
            let mut out = Vec::new();
            for i in v {
                out.extend(separate(i, right)?);
            }
            Some(merged(out))
        }
        Term::Mul(v) => {
            let mut out = vec![(Term::one(), Term::one())];
            for i in v {
                out = product(&out, &separate(i, right)?);
            }
            Some(out)
        }
        Term::Pow(b, e) => {
            if !has(b, X) && !has(b, Y) {
                // e^{p(x)+q(y)} = e^{p}e^{q}（底が正のとき）
                let positive = matches!(**b, Term::Atom(Atom::E)) || crate::exact::term::is_positive_number(b);
                let (p, q) = sum_of(e).filter(|_| positive)?;
                return Some(vec![(pow((**b).clone(), p), pow((**b).clone(), q))]);
            }
            let base = separate(b, right)?;
            // √(xy) = √x√y（どちらも負にならないとき）
            if let ([(p, q)], true) = (base.as_slice(), right && e.is_number()) {
                if never_negative(p) && never_negative(q) {
                    return Some(vec![(pow(p.clone(), (**e).clone()), pow(q.clone(), (**e).clone()))]);
                }
            }
            let k = e.as_rat().and_then(crate::exact::num::as_int).and_then(|k| i64::try_from(&k).ok())?;
            if let [(p, q)] = base.as_slice() {
                return Some(vec![(pow(p.clone(), Term::int(k)), pow(q.clone(), Term::int(k)))]);
            }
            if k < 1 {
                return None;
            }
            let mut out = base.clone();
            for _ in 1..k {
                out = product(&out, &base);
                if crate::exact::exhausted() {
                    return None;
                }
            }
            Some(out)
        }
        Term::Fn(f, args) => {
            let [arg] = args.as_slice() else { return None };
            let (p, q) = sum_of(arg)?;
            let c = |f: Func, t: &Term| call(f, vec![t.clone()]);
            Some(match f {
                Func::Exp => vec![(c(Func::Exp, &p), c(Func::Exp, &q))],
                Func::Sin => vec![(c(Func::Sin, &p), c(Func::Cos, &q)), (c(Func::Cos, &p), c(Func::Sin, &q))],
                Func::Cos => vec![(c(Func::Cos, &p), c(Func::Cos, &q)), (neg(c(Func::Sin, &p)), c(Func::Sin, &q))],
                Func::Sinh => vec![(c(Func::Sinh, &p), c(Func::Cosh, &q)), (c(Func::Cosh, &p), c(Func::Sinh, &q))],
                Func::Cosh => vec![(c(Func::Cosh, &p), c(Func::Cosh, &q)), (c(Func::Sinh, &p), c(Func::Sinh, &q))],
                _ => return None,
            })
        }
        _ => None,
    }
}

/// $\int_a^bf(y)\,dy$
fn integral(f: Term, p: &Parts) -> Option<Term> {
    if f.is_zero() {
        return Some(f);
    }
    let f = expanded(&f);
    // 和は項ごとに（項ごとに書けなければ、まとめて）
    let whole = |f: &Term| definite(f, Y, &p.from, &p.to, &letters()).ok().filter(|t| t.is_number() && !t.has_division_by_zero());
    let each = if let Term::Add(v) = &f { v.iter().map(whole).collect::<Option<Vec<_>>>().map(add) } else { None };
    each.or_else(|| whole(&f)).filter(|_| !crate::exact::exhausted())
}

fn in_y(t: &Term) -> Term {
    crate::exact::diff::subst(t, X, &Term::Sym(Y.into()))
}

/// 核を分けて、$A_{rs}$ を計算する。分かれなければ None
pub(super) fn parts(f: &Found, params: &Params) -> Option<Parts> {
    crate::exact::with_work_limit(WORK, || {
        let k = term(&f.eq.kernel, params)?;
        let pairs = separate(&k, f.ends.0 >= 0.0)?;
        if pairs.iter().any(|(a, b)| a.has_division_by_zero() || b.has_division_by_zero()) {
            return None;
        }
        let mut p = Parts { pairs, gram: None, from: point(&f.eq.from, params)?, to: point(&f.eq.to, params)? };
        let n = p.pairs.len();
        let mut a = Vec::with_capacity(n * n);
        for (_, b) in &p.pairs {
            for (s, _) in &p.pairs {
                match integral(mul(vec![b.clone(), in_y(s)]), &p) {
                    Some(v) => a.push(v),
                    None => return Some(p),
                }
            }
        }
        p.gram = Some(EMat { rows: n, cols: n, a });
        Some(p)
    })
    .0
}

/// 消去を途中で止めたわけ
enum Halt {
    /// 割る数が 0 かが決まらない
    Undecided,
    /// 式が長くなりすぎる
    Long,
}

/// 消去で掛けてよい 2 つの式の大きさの積（cos 1・e のように関係の無い数が並ぶと、消すたびに掛け算で長くなる）
const LONG: usize = 2_000;

/// 右端の列（右辺）つきの行列の、簡約した形と、割った列。右辺の列でも割れれば、式が食い違っている
fn reduced(m: EMat) -> Result<(EMat, Vec<usize>), Halt> {
    if m.a.iter().all(|t| t.as_rat().is_some()) {
        return Ok(rref(&m));
    }
    let (rows, cols) = (m.rows, m.cols);
    let mut a = m;
    let mut pivots = Vec::new();
    let zero = |t: &Term| if t.is_zero() { Some(true) } else { ball::is_zero(t, &mut Vec::new()) };
    for c in 0..cols {
        let r = pivots.len();
        let mut found = None;
        for i in r..rows {
            if !zero(a.at(i, c)).ok_or(Halt::Undecided)? {
                // 短い式で割る
                if found.is_none_or(|p: usize| a.at(i, c).size() < a.at(p, c).size()) {
                    found = Some(i);
                }
            } else {
                a.a[i * cols + c] = Term::zero();
            }
        }
        let Some(p) = found else { continue };
        for j in 0..cols {
            a.a.swap(p * cols + j, r * cols + j);
        }
        let by = a.at(r, c).clone();
        for j in 0..cols {
            a.a[r * cols + j] = if j == c { Term::one() } else { div(a.at(r, j).clone(), by.clone()) };
        }
        for i in (0..rows).filter(|i| *i != r) {
            let f = a.at(i, c).clone();
            if f.is_zero() {
                continue;
            }
            for j in c..cols {
                let own = a.at(r, j).clone();
                if own.is_zero() {
                    continue;
                }
                if f.size().saturating_mul(own.size()) > LONG || crate::exact::exhausted() {
                    return Err(Halt::Long);
                }
                a.a[i * cols + j] = if j == c { Term::zero() } else { expanded(&add(vec![a.at(i, j).clone(), neg(mul(vec![f.clone(), own]))])) };
            }
        }
        pivots.push(c);
        if pivots.len() == rows {
            break;
        }
    }
    Ok((a, pivots))
}

/// 見やすい形にそろえた式
fn tidy(t: Term) -> Term {
    let flat = expanded(&t);
    if flat.size() <= t.size() { flat } else { t }
}

/// エンジンの文（変数は [`X`]）と、行に書いた変数の LaTeX
fn shown(t: &Term, var: &str) -> (String, String) {
    (to_engine(t), to_latex(&crate::exact::diff::subst(t, X, &Term::Sym(var.into())), &Style { decimal: false, input: true }))
}

/// 厳密な答え。積分が式で書けない・解いた式が元の式に合わなければ None（近似の道へ）
pub(super) fn answer(f: &Found, p: &Parts, params: &Params) -> Option<Answer> {
    let gram = p.gram.as_ref()?;
    let n = p.pairs.len();
    let (got, _) = crate::exact::with_work_limit(WORK, || {
        let g = term(&f.eq.free, params)?;
        let lambda = term(&f.eq.factor, params).filter(Term::is_number)?;
        let right: Vec<Term> = p.pairs.iter().map(|(_, b)| integral(mul(vec![b.clone(), in_y(&g)]), p)).collect::<Option<_>>()?;
        let entry = |r: usize, s: usize| {
            let v = neg(mul(vec![lambda.clone(), gram.at(r, s).clone()]));
            if r == s { add(vec![Term::one(), v]) } else { v }
        };
        let square = EMat { rows: n, cols: n, a: (0..n * n).map(|k| entry(k / n, k % n)).collect() };
        let sum = |c: &[Term]| mul(vec![lambda.clone(), add(c.iter().zip(&p.pairs).map(|(c, (a, _))| mul(vec![c.clone(), a.clone()])).collect())]);
        let with = |c: &[Term]| tidy(add(vec![g.clone(), expanded(&sum(c))]));
        let aug = EMat { rows: n, cols: n + 1, a: (0..n).flat_map(|r| (0..n).map(|s| square.at(r, s).clone()).chain([right[r].clone()]).collect::<Vec<_>>()).collect() };
        let (m, pivots) = match reduced(aug) {
            Ok(r) => r,
            Err(Halt::Undecided) => return Some(Answer::Unsure { why: format!("λ が固有値の逆数にちょうど重なるかを、{n} 元の連立 1 次方程式の値から決められません") }),
            Err(Halt::Long) => return None,
        };
        if pivots.contains(&n) {
            return Some(Answer::Nothing { why: format!("λ が固有値の逆数で、{n} 元の連立 1 次方程式が食い違います") });
        }
        let mut c = vec![Term::zero(); n];
        for (r, k) in pivots.iter().enumerate() {
            c[*k] = m.at(r, n).clone();
        }
        let u = with(&c);
        let (text, latex) = shown(&u, &f.eq.var);
        if pivots.len() == n {
            return Some(Answer::Exact { text, latex, terms: n });
        }
        let null = (0..n)
            .filter(|k| !pivots.contains(k))
            .map(|k| {
                let mut v = vec![Term::zero(); n];
                v[k] = Term::one();
                for (r, q) in pivots.iter().enumerate() {
                    v[*q] = neg(m.at(r, k).clone());
                }
                let v = tidy(expanded(&add(v.iter().zip(&p.pairs).map(|(c, (a, _))| mul(vec![c.clone(), a.clone()])).collect())));
                // 何倍しても同じなので、頭の − は取る
                let flipped = shown(&neg(v.clone()), &f.eq.var);
                let own = shown(&v, &f.eq.var);
                if own.1.starts_with('-') && !flipped.1.starts_with('-') { flipped } else { own }
            })
            .collect();
        Some(Answer::Many { text, latex, null })
    });
    let got = got?;
    // 解いた式を、式を通らない別の道（求積）で元の式に入れて確かめる
    let fits = |text: &str, free: bool| super::numeric::fits(f, text, free, params);
    let good = match &got {
        Answer::Exact { text, .. } => fits(text, true),
        Answer::Many { text, null, .. } => fits(text, true) && null.iter().all(|v| fits(&v.0, false)),
        _ => true,
    };
    good.then_some(got)
}
