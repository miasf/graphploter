//! 重積分・線積分・面積分（計画 `docs/plan-exact-areas.md` の IG3）。
//!
//! - **累次積分** `@int(x, a, b) @int(y, c(x), d(x)) f`: 内側から 1 変数の定積分（IG2）。端・中身に外側の変数（文字）が残る
//!   積分は、外側の変数に関係しない因子を外に出し（$e^{-x^2-y^2} = e^{-x^2}e^{-y^2}$ も）、残りは原始関数の端の値の差を文字のまま作る。
//!   その答えは、外側の変数に範囲の中の 3 組の数を入れ、数の端の定積分（区間の中の不連続を調べる IG2 の道）と同じ値かで確かめる（[`definite`]）
//! - **領域の積分** `@intset((x, y), 条件…; 印)(f)`: 条件から変数ごとの端を探して累次積分にする（[`plans`]）。端は 1 次式の条件と、
//!   2 次の係数が負の 2 次式の条件（2 つの根の間。$x^2 + y^2 \le 1$ → $-\sqrt{1-x^2} \le y \le \sqrt{1-x^2}$）から作る。
//!   原点を中心とする円・扇形・円環（z の端のある円柱・回転放物面の形も）は極座標、球は球座標に直す（ヤコビアン $r$・$\rho^2\sin\varphi$）
//! - **線積分・面積分・体積分**（点が媒介変数の式か `{vec}`）: 今の道（`expand.rs` の `parametric_integral`・`measure_of`）と同じ決まりで、
//!   中身に掛けるもの（弧長 $\lvert\mathbf r'\rvert$・$\mathbf F\cdot\mathbf r'$・$\lvert\mathbf r_u\times\mathbf r_v\rvert$・$\mathbf F\cdot(\mathbf r_u\times\mathbf r_v)$・
//!   座標の $dx$・向きの付いた $dx\,dy$・$\lvert\det J\rvert$）を作り、媒介変数の範囲の上で積分する。等式の条件は 1 次式なら解き
//!   （$z = x^2 + y^2$）、2 次の等式の円・楕円・球面・楕円面・円柱面は媒介変数に直す。向きは今の道の決まり
//!   （平面の曲線は $\{F < 0\}$ を左に見る向き、曲面は $\nabla F$ の向き）を、媒介変数の点で数値で確かめて決める
//!
//! 答えは、呼び出し側（`mod.rs`）が今の道の数値と照らし合わせてから出す（計画の 2.4）

use super::assume::{self, Assumptions, Props, Sign};
use super::convert::Converter;
use super::diff::{diff, subst};
use super::integrate::has;
use super::limit::{limit, Lim, Point};
use super::num::{self, Rat};
use super::term::{add, call, mul, neg, pow, split_coeff, sub, Atom, Term};
use super::{ball, poly, Stop};
use crate::expand::Def;
use crate::functions::Func;
use crate::parser::{Chain, Expr, Formula, Rel};
use std::cell::RefCell;

fn nf(m: impl Into<String>) -> Stop {
    Stop::NotFound(m.into())
}

// ---------------------------------------------------------------- 外側の積分の手順

/// 積分の手順の 1 つ（外側から並べる）
#[derive(Debug, Clone)]
pub enum Step {
    /// 変数と範囲（端は外側の変数の式でよい）
    Range(String, Point, Point),
    /// 変数を外側の変数の式に置き換える（極座標の $x = r\cos\theta$）
    Let(String, Term),
    /// 中身に掛けるもの（ヤコビアン）
    Jac(Term),
}

thread_local! {
    /// 今積分している所の外側の手順（内側の積分の答えを、外側の変数に数を入れて確かめるため）
    static OUTER: RefCell<Vec<Step>> = const { RefCell::new(Vec::new()) };
}

/// 外側の手順 `steps` を積んで `f` を動かす（入れ子にしてよい）
pub fn with_outer<T>(steps: &[Step], f: impl FnOnce() -> T) -> T {
    struct Pop(usize);
    impl Drop for Pop {
        fn drop(&mut self) {
            OUTER.with(|o| {
                let mut o = o.borrow_mut();
                let n = o.len().saturating_sub(self.0);
                o.truncate(n);
            });
        }
    }
    OUTER.with(|o| o.borrow_mut().extend(steps.iter().cloned()));
    let _pop = Pop(steps.len());
    f()
}

/// 極限 $x\to p$ の中の積分のための手順: $x$ は近づく先のそばの数（`side` は 0 両側・1 右・−1 左）
pub(crate) fn near(x: &str, p: &Point, side: i32) -> Vec<Step> {
    let shift = |c: &Term, d: i64| Point::Finite(add(vec![c.clone(), Term::int(d)]));
    let (a, b) = match p {
        Point::PlusInf => (Point::Finite(Term::one()), Point::PlusInf),
        Point::MinusInf => (Point::MinusInf, Point::Finite(Term::int(-1))),
        Point::Finite(c) => match side {
            1 => (p.clone(), shift(c, 1)),
            -1 => (shift(c, -1), p.clone()),
            _ => (shift(c, -1), shift(c, 1)),
        },
    };
    vec![Step::Range(x.to_string(), a, b)]
}

/// 端と中身の動く積分の微分 $\frac{d}{dt}\int_{a(t)}^{b(t)}f(x,t)\,dx=f(b,t)\,b'-f(a,t)\,a'+\int_a^b\frac{\partial f}{\partial t}dx$
/// （原始関数が無くて、積分を開けないとき）。`now` は $t$ の値。その値で、閉区間の上に特異点・折れ目が無いことを確かめる
pub(crate) fn moving_ends(c: &mut Converter, t: &str, body: &Expr, now: Option<&Term>) -> Result<Term, Stop> {
    let Expr::Binder { var, args, body, .. } = body else { return Err(nf("積分ではありません")) };
    let ([lo, hi], Some(now), false) = (args.as_slice(), now, var == t) else { return Err(nf("端の動く積分の形が違います")) };
    let old = c.hold(t, Term::Sym(t.into()), Props::NONE);
    let read = (|| {
        let (a, b) = (c.term(lo)?, c.term(hi)?);
        let range = [Step::Range(var.clone(), Point::Finite(a.clone()), Point::Finite(b.clone()))];
        Ok((a, b, c.under(var, Props::REAL, |c| with_outer(&range, || c.symbol_body(var, body)))?))
    })();
    c.release(t, old);
    let (a, b, f) = read?;
    let ft = diff(&f, t)?;
    let at = |e: &Term| subst(e, t, now);
    let (pa, pb) = (Point::Finite(at(&a)), Point::Finite(at(&b)));
    let (lo, hi) = match super::definite::cmp_points(&pa, &pb) {
        Some(std::cmp::Ordering::Greater) => (&pb, &pa),
        Some(_) => (&pa, &pb),
        None => return Err(nf("積分の端の大小が決まりません")),
    };
    for g in [&f, &ft] {
        let cuts = super::definite::cuts(&at(g), var, lo, hi)?;
        if cuts.points.len() > 2 || cuts.points.iter().any(|p| p.singular) {
            return Err(nf("区間に、中身がなめらかでない点があります"));
        }
    }
    let end = |p: &Term| Ok::<Term, Stop>(mul(vec![subst(&f, var, p), diff(p, t)?]));
    let inside = if ft.is_zero() { Term::zero() } else { definite(&at(&ft), var, &pa, &pb, &c.assume)? };
    Ok(add(vec![end(&b)?, neg(end(&a)?), inside]))
}

/// 数を順に入れる（値は数なので、入れる順で結果は変わらない）
fn subst_all(t: &Term, vals: &[(String, Term)]) -> Term {
    vals.iter().fold(t.clone(), |acc, (v, x)| if has(&acc, v) { subst(&acc, v, x) } else { acc })
}

fn subst_point(p: &Point, vals: &[(String, Term)]) -> Point {
    match p {
        Point::Finite(t) => Point::Finite(subst_all(t, vals)),
        o => o.clone(),
    }
}

/// 外側の変数の標本: 範囲の中の 3 組の数（外側から順に決める。端が外側の変数の式でもよい）
fn samples() -> Result<Vec<Vec<(String, Term)>>, Stop> {
    let steps = OUTER.with(|o| o.borrow().clone());
    let mut out = Vec::new();
    for (k, (n, d)) in [(1i64, 3u64), (3, 5), (6, 7)].into_iter().enumerate() {
        let mut vals: Vec<(String, Term)> = Vec::new();
        for s in &steps {
            match s {
                Step::Range(v, a, b) => {
                    let (a, b) = (subst_point(a, &vals), subst_point(b, &vals));
                    let f = Term::rat(n, d);
                    let value = match (a, b) {
                        (Point::Finite(a), Point::Finite(b)) if a.is_number() && b.is_number() => add(vec![a.clone(), mul(vec![f, sub(b, a)])]),
                        (Point::Finite(a), Point::PlusInf) if a.is_number() => add(vec![a, Term::int(1 + 2 * k as i64)]),
                        (Point::MinusInf, Point::Finite(b)) if b.is_number() => sub(b, Term::int(1 + 2 * k as i64)),
                        (Point::MinusInf, Point::PlusInf) => [Term::rat(-1, 2), Term::rat(1, 3), Term::rat(5, 4)][k].clone(),
                        _ => return Err(nf("外側の積分の範囲が決まりません")),
                    };
                    vals.push((v.clone(), value));
                }
                Step::Let(v, e) => {
                    let x = subst_all(e, &vals);
                    vals.push((v.clone(), x));
                }
                Step::Jac(_) => {}
            }
        }
        out.push(vals);
    }
    Ok(out)
}

// ---------------------------------------------------------------- 1 変数の定積分（端・中身に文字があってもよい）

fn syms_of(ts: &[&Term], skip: &str) -> Vec<String> {
    let mut out = Vec::new();
    for t in ts {
        super::solve::collect_syms(t, &mut out);
    }
    out.retain(|s| s != skip);
    out
}

fn point_term(p: &Point) -> Option<&Term> {
    match p {
        Point::Finite(t) => Some(t),
        _ => None,
    }
}

/// $\int_a^b f\,dx$。端・中身に外側の積分の変数（文字）があってもよい（累次積分の内側）。
/// 文字の残る答えは、外側の変数に数を入れて、数の端の定積分と同じ値かを確かめてから返す
pub fn definite(f: &Term, x: &str, a: &Point, b: &Point, asm: &Assumptions) -> Result<Term, Stop> {
    let ends: Vec<&Term> = [a, b].into_iter().filter_map(point_term).collect();
    let mut all: Vec<&Term> = vec![f];
    all.extend(ends.iter().copied());
    if syms_of(&all, x).is_empty() {
        return one_var(f, x, a, b, asm);
    }
    // 外側の変数に関係しない因子を外に出す
    let (c, g) = split_constant(f, x);
    let mut rest: Vec<&Term> = vec![&g];
    rest.extend(ends.iter().copied());
    if syms_of(&rest, x).is_empty() {
        return Ok(mul(vec![c, one_var(&g, x, a, b, asm)?]));
    }
    let r = symbolic(&g, x, a, b, asm)?;
    // 範囲の分からない文字（行の座標 x の入った $\int_0^xf(t)g(x-t)\,dt$ など）: 中身も端もどこでも滑らかなら、
    // どの値でも区間の中に不連続が無いので、正負の数を入れて確かめれば足りる。途中で発散しうる中身（$\frac1{1-t}$）は今までどおり断る
    let smooth = super::ode::entire(&g) && [a, b].iter().all(|p| point_term(p).is_some_and(super::ode::entire));
    let free = syms_of(&rest, x);
    // 確かめ: 外側の変数に範囲の中の数を入れて、数の端の定積分（区間の中の不連続を調べる道）と同じ値か
    for (k, mut vals) in samples()?.into_iter().enumerate() {
        if smooth {
            for (i, v) in free.iter().enumerate() {
                if !vals.iter().any(|(n, _)| n == v) {
                    let sign = if (k + i) % 2 == 0 { 1 } else { -1 };
                    vals.push((v.clone(), Term::rat(sign * (4 + 3 * k as i64 + 5 * i as i64), 3 + 2 * i as u64)));
                }
            }
        }
        let gs = subst_all(&g, &vals);
        let (sa, sb) = (subst_point(a, &vals), subst_point(b, &vals));
        let mut left: Vec<&Term> = vec![&gs];
        left.extend([&sa, &sb].into_iter().filter_map(point_term));
        if !syms_of(&left, x).is_empty() {
            return Err(nf("累次積分の内側の答えを確かめられません（外側の変数の範囲が分かりません）"));
        }
        let want = match one_var(&gs, x, &sa, &sb, asm) {
            Ok(w) => w,
            Err(Stop::TimeUp) => return Err(Stop::TimeUp),
            Err(_) => return Err(nf("累次積分の内側の答えを、数を入れた定積分で確かめられません")),
        };
        let got = subst_all(&r, &vals);
        if got.has_division_by_zero() || ball::is_zero(&sub(got, want), &mut Vec::new()) != Some(true) {
            return Err(nf("累次積分の内側の答えが、数を入れた定積分と合いません"));
        }
    }
    Ok(mul(vec![c, r]))
}

/// 掛け算の因子
fn factors(t: &Term) -> Vec<Term> {
    match t {
        Term::Mul(v) => v.clone(),
        o => vec![o.clone()],
    }
}

/// $f = C \cdot g$（$C$ は $x$ を含まない。$e^{u + v}$ は $e^u e^v$ に分ける）
fn split_constant(f: &Term, x: &str) -> (Term, Term) {
    let mut c = Vec::new();
    let mut g = Vec::new();
    for t in factors(f) {
        if !has(&t, x) {
            c.push(t);
            continue;
        }
        if let Term::Pow(b, e) = &t {
            if **b == Term::Atom(Atom::E) {
                if let Term::Add(es) = &**e {
                    let (free, dep): (Vec<Term>, Vec<Term>) = es.iter().cloned().partition(|u| !has(u, x));
                    if !free.is_empty() {
                        c.push(pow(Term::Atom(Atom::E), add(free)));
                        g.push(pow(Term::Atom(Atom::E), add(dep)));
                        continue;
                    }
                }
            }
        }
        g.push(t);
    }
    (mul(c), mul(g))
}

/// 文字の残る定積分: 端が数なら IG2 の道、だめなら原始関数の端の値の差（∞ の端は極限）
fn symbolic(g: &Term, x: &str, a: &Point, b: &Point, asm: &Assumptions) -> Result<Term, Stop> {
    let numeric = |p: &Point| point_term(p).is_none_or(Term::is_number);
    if numeric(a) && numeric(b) {
        if let Ok(v) = super::definite::definite(g, x, a, b, asm) {
            return Ok(v);
        }
    }
    let anti = super::integrate::antiderivative_with(g, x, asm)?.ok_or_else(|| nf("原始関数が見つかりません"))?;
    let at = |p: &Point, side: i32| -> Result<Term, Stop> {
        match p {
            Point::Finite(t) => {
                let v = super::diff::subst_checked(&anti, x, t).map_err(|()| nf("積分の端で 0 で割っています"))?;
                if v.has_division_by_zero() {
                    return Err(nf("積分の端で 0 で割っています"));
                }
                Ok(v)
            }
            inf => match limit(&anti, x, inf, side) {
                Ok(Lim::Value(v)) => Ok(v),
                Ok(_) => Err(nf("原始関数の ∞ の端の極限が有限ではありません")),
                Err(Stop::TimeUp) => Err(Stop::TimeUp),
                Err(_) => Err(nf("原始関数の ∞ の端の極限が求まりません")),
            },
        }
    };
    Ok(super::assume::refine(&sub(at(b, -1)?, at(a, 1)?), asm))
}

/// 数の端の定積分。$(-\infty, \infty)$ の偶関数・奇関数と、$\int_0^\infty x^n e^{-kx^m}dx$ の型を先に見る
fn one_var(f: &Term, x: &str, a: &Point, b: &Point, asm: &Assumptions) -> Result<Term, Stop> {
    let zero = Point::Finite(Term::zero());
    // cos・sin とガウス関数の積 $\int_{-\infty}^\infty\cos(ax)e^{-bx^2}dx$（奇関数の半分は初等的に書けないので、分ける前に）
    if let Some(v) = super::fourier::waved_gauss(f, x, a, b, asm) {
        return v;
    }
    match (a, b) {
        (Point::MinusInf, Point::PlusInf) => {
            let m = subst(f, x, &neg(Term::Sym(x.into())));
            if sub(m.clone(), f.clone()).is_zero() {
                return Ok(mul(vec![Term::int(2), one_var(f, x, &zero, b, asm)?]));
            }
            if add(vec![m, f.clone()]).is_zero() {
                // 奇関数: 半分の積分が収束するときだけ 0
                one_var(f, x, &zero, b, asm)?;
                return Ok(Term::zero());
            }
        }
        (Point::Finite(z), Point::PlusInf) if z.is_zero() => {
            if let Some(v) = gamma_type(f, x) {
                return Ok(v);
            }
        }
        _ => {}
    }
    super::definite::definite(f, x, a, b, asm)
}

/// $\int_0^\infty C x^n e^{-kx^m}dx = \frac{C\,\Gamma\left(\frac{n+1}{m}\right)}{m\,k^{(n+1)/m}}$（$k > 0$・$n > -1$。極座標の $\int_0^\infty r e^{-r^2}dr$ など）
fn gamma_type(f: &Term, x: &str) -> Option<Term> {
    let mut c = Vec::new();
    let mut n = Rat::ZERO;
    let mut ek: Option<(Rat, i64)> = None;
    for t in factors(f) {
        if !has(&t, x) {
            c.push(t);
            continue;
        }
        match &t {
            Term::Sym(s) if s == x => n += Rat::ONE,
            Term::Pow(b, e) if **b == Term::Sym(x.into()) => n += e.as_rat()?.clone(),
            Term::Pow(b, e) if **b == Term::Atom(Atom::E) && ek.is_none() => {
                let p = poly::to_poly(e, x)?;
                let m = p.deg();
                if m < 1 || p.0[1..m as usize].iter().any(|q| !q.is_zero()) || num::sign(&p.0[m as usize]) >= 0 {
                    return None;
                }
                // 肩の定数 e^{−x²−1} は、因子 e^{−1}
                c.push(pow(Term::Atom(Atom::E), Term::Num(p.0[0].clone())));
                ek = Some((-p.0[m as usize].clone(), m));
            }
            _ => return None,
        }
    }
    let (k, m) = ek?;
    if n <= -Rat::ONE {
        return None;
    }
    let s = (n + Rat::ONE) / Rat::from(num::Int::from(m));
    Some(mul(vec![mul(c), call(Func::Gamma, vec![Term::Num(s.clone())]), Term::Num(Rat::ONE / Rat::from(num::Int::from(m))), pow(Term::Num(k), Term::Num(-s))]))
}

// ---------------------------------------------------------------- 条件

/// 条件 $lo \le hi$（等号の有無は積分の値に効かない）
#[derive(Debug, Clone, PartialEq)]
struct Ineq {
    lo: Term,
    hi: Term,
}

/// 領域の条件
#[derive(Debug, Clone, Default)]
struct Conds {
    ineqs: Vec<Ineq>,
    /// 等式（左辺 − 右辺）
    eqs: Vec<Term>,
}

enum Item {
    T(Term),
    Inf(i32),
}

/// 条件の連鎖（`Expr::Op { op: "rel:≤≤", … }`）を読む。名前 `bind` は文字のまま
fn read_conds(c: &mut Converter, bind: &[(String, Term)], chains: &[Expr]) -> Result<Conds, Stop> {
    let mut out = Conds::default();
    for ch in chains {
        let Expr::Op { op, args } = ch else { return Err(nf("この領域の条件はまだ厳密に扱えません")) };
        let Some(rels) = op.strip_prefix("rel:") else { return Err(nf("この領域の条件はまだ厳密に扱えません")) };
        let rels: Vec<char> = rels.chars().collect();
        if rels.len() + 1 != args.len() {
            return Err(nf("領域の条件の形が違います"));
        }
        let mut items = Vec::new();
        for e in args {
            items.push(match e.infinity_sign() {
                Some(s) => Item::Inf(s),
                None => Item::T(c.term_with(bind.to_vec(), e)?),
            });
        }
        for (i, r) in rels.iter().enumerate() {
            let (l, h) = (&items[i], &items[i + 1]);
            match r {
                '=' => match (l, h) {
                    (Item::T(p), Item::T(q)) => out.eqs.push(sub(p.clone(), q.clone())),
                    _ => return Err(nf("∞ との等式は使えません")),
                },
                '<' | '≤' => push_ineq(&mut out, l, h)?,
                '>' | '≥' => push_ineq(&mut out, h, l)?,
                _ => return Err(nf("領域の条件の関係が分かりません")),
            }
        }
    }
    Ok(out)
}

fn push_ineq(out: &mut Conds, lo: &Item, hi: &Item) -> Result<(), Stop> {
    match (lo, hi) {
        (Item::T(a), Item::T(b)) => out.ineqs.push(Ineq { lo: a.clone(), hi: b.clone() }),
        // −∞ ≤ x・x ≤ ∞ は条件なし（書いていない側の端は限りなく続く）
        (Item::Inf(-1), _) | (_, Item::Inf(1)) => {}
        _ => return Err(nf("∞ の条件の向きが違います")),
    }
    Ok(())
}

fn f64_of(t: &Term) -> Option<f64> {
    let (re, im) = ball::value(t, 64).ok()?.to_f64();
    (im.abs() <= 1e-12 * re.abs().max(1.0) && re.is_finite()).then_some(re)
}

/// 数の条件が成り立つか（成り立たなければ領域が空）
fn holds(q: &Ineq) -> Option<bool> {
    Some(f64_of(&q.lo)? <= f64_of(&q.hi)? + 1e-12)
}

// ---------------------------------------------------------------- 領域を累次積分の手順にする

/// 端の候補から 1 つ: 大きい方（`max`）か小さい方。同じ式はまとめる。差が数なら値で、差が文字の式なら、
/// ほかの条件 `ctx` にその大小がそのまま書いてあるとき（$y \le x \le 1$ の $x \le 1$ で $\min(x, 1) = x$）だけ決める
fn pick(cands: &[Term], max: bool, ctx: &[Ineq]) -> Option<Term> {
    let mut list: Vec<Term> = Vec::new();
    for t in cands {
        if !list.contains(t) {
            list.push(t.clone());
        }
    }
    let mut best = list.first()?.clone();
    for t in &list[1..] {
        // d = t − best の符号
        let d = sub(t.clone(), best.clone());
        let positive = match f64_of(&d).filter(|_| d.is_number()) {
            Some(v) => v > 0.0,
            None => {
                let nd = neg(d.clone());
                if ctx.iter().any(|q| sub(q.hi.clone(), q.lo.clone()) == d) {
                    true
                } else if ctx.iter().any(|q| sub(q.hi.clone(), q.lo.clone()) == nd) {
                    false
                } else {
                    return None;
                }
            }
        };
        if positive == max {
            best = t.clone();
        }
    }
    Some(best)
}

/// 1 つの変数 `v` だけの条件 $g \ge 0$ が、範囲 [lo, hi] の中の点で成り立つか（落としてよいか）。
/// 確かめは 11 点だけなので、答えはいつもどおり今の道の数値と照らし合わせてから出す
fn holds_on(g: &Term, v: &str, lo: &Point, hi: &Point) -> bool {
    let at = |k: i64| -> Option<Term> {
        Some(match (lo, hi) {
            (Point::Finite(a), Point::Finite(b)) => add(vec![a.clone(), mul(vec![Term::rat(k, 12), sub(b.clone(), a.clone())])]),
            (Point::Finite(a), Point::PlusInf) => add(vec![a.clone(), Term::rat(k, 4)]),
            (Point::MinusInf, Point::Finite(b)) => sub(b.clone(), Term::rat(k, 4)),
            (Point::MinusInf, Point::PlusInf) => Term::rat(k - 6, 2),
            _ => return None,
        })
    };
    (1..12).all(|k| at(k).and_then(|x| f64_of(&subst(g, v, &x))).is_some_and(|w| w >= -1e-12))
}

/// 変数 `v` の端（下・上）と、残りの変数の条件。端が作れなければ None
fn bounds_of(v: &str, ineqs: &[Ineq]) -> Option<(Point, Point, Vec<Ineq>)> {
    let mut lows: Vec<Term> = Vec::new();
    let mut highs: Vec<Term> = Vec::new();
    let mut rest: Vec<Ineq> = Vec::new();
    // 2 次式の条件から作った端の組（その 2 つが選ばれたら、残りの条件は判別式 ≥ 0）
    let mut pairs: Vec<(Term, Term, Term)> = Vec::new();
    // v だけの式で、端にできない条件（範囲の中で成り立つかを後で確かめる）
    let mut checks: Vec<Term> = Vec::new();
    let ctx: Vec<Ineq> = ineqs.iter().filter(|q| !has(&q.lo, v) && !has(&q.hi, v)).cloned().collect();
    for q in ineqs {
        let g = sub(q.hi.clone(), q.lo.clone());
        if !has(&g, v) {
            rest.push(q.clone());
            continue;
        }
        let only_v = syms_of(&[&g], v).is_empty();
        let Some(a) = diff(&g, v).ok().filter(|a| !has(a, v) || diff(a, v).is_ok_and(|a2| !has(&a2, v) && a2.is_number())) else {
            if only_v {
                checks.push(g);
                continue;
            }
            return None;
        };
        if !has(&a, v) {
            // 1 次式 a v + g0 ≥ 0（a は 0 でない数）
            let Some(av) = f64_of(&a).filter(|w| a.is_number() && *w != 0.0) else {
                if only_v {
                    checks.push(g);
                    continue;
                }
                return None;
            };
            let g0 = subst(&g, v, &Term::zero());
            let r = mul(vec![neg(g0), pow(a, Term::int(-1))]);
            if av > 0.0 {
                lows.push(r);
            } else {
                highs.push(r);
            }
            continue;
        }
        // 2 次式 α v² + β v + γ ≥ 0（α は負の数）: 2 つの根の間
        let a2 = diff(&a, v).ok()?;
        let alpha = mul(vec![Term::rat(1, 2), a2]);
        if f64_of(&alpha)? >= 0.0 {
            if only_v {
                checks.push(g);
                continue;
            }
            return None;
        }
        let beta = subst(&a, v, &Term::zero());
        let gamma = subst(&g, v, &Term::zero());
        let disc = sub(mul(vec![beta.clone(), beta.clone()]), mul(vec![Term::int(4), alpha.clone(), gamma]));
        let root = pow(disc.clone(), Term::rat(1, 2));
        let inv = pow(mul(vec![Term::int(2), alpha]), Term::int(-1));
        let lo = mul(vec![add(vec![neg(beta.clone()), root.clone()]), inv.clone()]);
        let hi = mul(vec![sub(neg(beta), root), inv]);
        lows.push(lo.clone());
        highs.push(hi.clone());
        pairs.push((lo, hi, disc));
    }
    // 端の書いていない側は限りなく続く（{x ≥ 0, y ≥ 0} は象限）
    let lo = if lows.is_empty() { Point::MinusInf } else { Point::Finite(pick(&lows, true, &ctx)?) };
    let hi = if highs.is_empty() { Point::PlusInf } else { Point::Finite(pick(&highs, false, &ctx)?) };
    if !checks.iter().all(|g| holds_on(g, v, &lo, &hi)) {
        return None;
    }
    // 下の端 ≤ 上の端（残りの変数の条件）
    if let (Point::Finite(l), Point::Finite(h)) = (&lo, &hi) {
        if let Some((_, _, d)) = pairs.iter().find(|(pl, ph, _)| pl == l && ph == h) {
            if !d.is_number() {
                rest.push(Ineq { lo: Term::zero(), hi: d.clone() });
            } else if f64_of(d)? < 0.0 {
                return None;
            }
        } else {
            let q = Ineq { lo: l.clone(), hi: h.clone() };
            if l.is_number() && h.is_number() {
                if holds(&q) != Some(true) {
                    return None;
                }
            } else if !rest.contains(&q) {
                rest.push(q);
            }
        }
    }
    Some((lo, hi, rest))
}

/// 領域 `vars`（外側から）・条件 `ineqs` の積分の手順の候補（よい順）。極座標・球座標と、変数の順の違う累次積分
fn plans(vars: &[String], ineqs: &[Ineq]) -> Vec<Vec<Step>> {
    let mut out = Vec::new();
    if vars.is_empty() {
        // 残った条件は数だけ
        if ineqs.iter().all(|q| holds(q) == Some(true)) {
            out.push(Vec::new());
        }
        return out;
    }
    match vars.len() {
        2 => out.extend(polar(vars, ineqs)),
        3 => out.extend(spherical(vars, ineqs)),
        _ => {}
    }
    for v in vars.iter().rev() {
        let Some((lo, hi, rest)) = bounds_of(v, ineqs) else { continue };
        let others: Vec<String> = vars.iter().filter(|w| *w != v).cloned().collect();
        for mut p in plans(&others, &rest) {
            p.push(Step::Range(v.clone(), lo.clone(), hi.clone()));
            out.push(p);
            if out.len() >= 12 {
                return out;
            }
        }
    }
    out
}

/// 係数が数の 1 次式（定数項も数）なら、変数ごとの係数と定数項
fn linear_coeffs(g: &Term, vars: &[&str]) -> Option<(Vec<Term>, Term)> {
    let mut cs = Vec::new();
    let mut rest = g.clone();
    for v in vars {
        let a = diff(g, v).ok()?;
        if !a.is_number() {
            return None;
        }
        rest = sub(rest, mul(vec![a.clone(), Term::Sym((*v).into())]));
        cs.push(a);
    }
    rest.is_number().then_some((cs, rest))
}

/// 動径の条件 $G(\rho) = A\rho^k + B \ge 0$（$\rho \ge 0$、$k = 1, 2$）を、ρ の下の端か上の端にする
fn radial_bound(g: &Term, r: &str) -> Option<(bool, Term)> {
    let p = poly::to_poly(g, r)?;
    let k = p.deg();
    if !(1..=2).contains(&k) || p.0[1..k as usize].iter().any(|q| !q.is_zero()) {
        return None;
    }
    let (a, b) = (p.0[k as usize].clone(), p.0[0].clone());
    let ratio = -b / a.clone();
    if num::sign(&ratio) <= 0 {
        // A > 0 なら いつも成り立つ（ρ ≥ 0）。A < 0 で比が負なら空
        return (num::sign(&a) > 0).then(|| (true, Term::zero()));
    }
    let edge = pow(Term::Num(ratio), Term::rat(1, k as u64));
    Some((num::sign(&a) > 0, edge))
}

/// 角の弧（始まり・長さ）
#[derive(Debug, Clone)]
struct Arc {
    start: Term,
    len: Term,
}

/// $\operatorname{atan2}(b, a)$ の厳密な形（$a, b$ は数）
fn angle(a: &Term, b: &Term) -> Option<Term> {
    let (af, bf) = (f64_of(a)?, f64_of(b)?);
    let pi = Term::Atom(Atom::Pi);
    Some(if af.abs() < 1e-300 {
        if bf > 0.0 {
            mul(vec![Term::rat(1, 2), pi])
        } else {
            mul(vec![Term::rat(-1, 2), pi])
        }
    } else {
        let t = call(Func::Atan, vec![mul(vec![b.clone(), pow(a.clone(), Term::int(-1))])]);
        if af > 0.0 {
            t
        } else if bf >= 0.0 {
            add(vec![t, pi])
        } else {
            sub(t, pi)
        }
    })
}

/// $A\cos t + B\sin t + C \ge 0$ の弧。いつも成り立てば Ok(None)、どこでも成り立たなければ Err
fn cos_arc(a: &Term, b: &Term, c: &Term) -> Result<Option<Arc>, ()> {
    let m2 = add(vec![mul(vec![a.clone(), a.clone()]), mul(vec![b.clone(), b.clone()])]);
    let mf = f64_of(&m2).ok_or(())?;
    let cf = f64_of(c).ok_or(())?;
    if mf <= 1e-300 {
        return if cf >= 0.0 { Ok(None) } else { Err(()) };
    }
    let m = pow(m2, Term::rat(1, 2));
    // cos(t − φ) ≥ k = −C / M
    let k = mul(vec![neg(c.clone()), pow(m, Term::int(-1))]);
    let kf = f64_of(&k).ok_or(())?;
    if kf <= -1.0 + 1e-15 {
        return Ok(None);
    }
    if kf >= 1.0 - 1e-15 {
        return Err(());
    }
    let phi = angle(a, b).ok_or(())?;
    let w = call(Func::Acos, vec![k]);
    Ok(Some(Arc { start: sub(phi, w.clone()), len: mul(vec![Term::int(2), w]) }))
}

/// 弧の共通部分（区間の並び。弧が無ければ [0, 2π]）
fn intersect_arcs(arcs: &[Arc]) -> Option<Vec<(Term, Term)>> {
    let two_pi = mul(vec![Term::int(2), Term::Atom(Atom::Pi)]);
    let Some(first) = arcs.first() else { return Some(vec![(Term::zero(), two_pi)]) };
    let s0 = first.start.clone();
    let s0f = f64_of(&s0)?;
    let tau = std::f64::consts::TAU;
    // 弧ごとに、[s0, s0 + 2π) の中の区間（1 つか、折り返して 2 つ）
    let mut sets: Vec<Vec<(Term, f64, Term, f64)>> = Vec::new();
    for a in arcs {
        let sf = f64_of(&a.start)?;
        let lf = f64_of(&a.len)?;
        let k = ((sf - s0f) / tau).floor() as i64;
        let start = sub(a.start.clone(), mul(vec![Term::int(k), two_pi.clone()]));
        let stf = sf - k as f64 * tau;
        let end = add(vec![start.clone(), a.len.clone()]);
        let endf = stf + lf;
        let top = add(vec![s0.clone(), two_pi.clone()]);
        if endf <= s0f + tau + 1e-12 {
            sets.push(vec![(start, stf, end, endf)]);
        } else {
            let wrap = sub(end, two_pi.clone());
            sets.push(vec![(start, stf, top, s0f + tau), (s0.clone(), s0f, wrap, endf - tau)]);
        }
    }
    let mut cuts: Vec<(Term, f64)> = vec![(s0.clone(), s0f), (add(vec![s0.clone(), two_pi.clone()]), s0f + tau)];
    for set in &sets {
        for (a, af, b, bf) in set {
            cuts.push((a.clone(), *af));
            cuts.push((b.clone(), *bf));
        }
    }
    cuts.sort_by(|p, q| p.1.total_cmp(&q.1));
    cuts.dedup_by(|p, q| (p.1 - q.1).abs() < 1e-12);
    let mut out: Vec<(Term, Term)> = Vec::new();
    let mut last_end: Option<f64> = None;
    for w in cuts.windows(2) {
        let (lo, hi) = (&w[0], &w[1]);
        if hi.1 - lo.1 < 1e-12 {
            continue;
        }
        let mid = (lo.1 + hi.1) / 2.0;
        let inside = sets.iter().all(|set| set.iter().any(|(_, af, _, bf)| *af - 1e-12 <= mid && mid <= *bf + 1e-12));
        if !inside {
            continue;
        }
        match (out.last_mut(), last_end) {
            (Some(piece), Some(e)) if (e - lo.1).abs() < 1e-12 => piece.1 = hi.0.clone(),
            _ => out.push((lo.0.clone(), hi.0.clone())),
        }
        last_end = Some(hi.1);
    }
    Some(out)
}

/// 動径の外側の端。内側の端 `lo` より小さければ領域は空なので、`lo` にそろえる（負の面積にしない: $1.44\le x^2+y^2\le1$ の積分は 0）
fn outer_edge(lo: &Term, highs: &[Term]) -> Option<Point> {
    if highs.is_empty() {
        return Some(Point::PlusInf);
    }
    let hi = pick(highs, false, &[])?;
    Some(Point::Finite(if f64_of(&sub(hi.clone(), lo.clone()))? < 0.0 { lo.clone() } else { hi }))
}

/// 平面の領域が、原点を中心とする円・円環・扇形・象限（動径の条件と、原点を通る直線の半平面だけ）なら極座標の手順
fn polar(vars: &[String], ineqs: &[Ineq]) -> Option<Vec<Step>> {
    let (x, y) = (vars[0].as_str(), vars[1].as_str());
    let (r, t) = ("#r", "#θ");
    let rs = Term::Sym(r.into());
    let px = mul(vec![rs.clone(), call(Func::Cos, vec![Term::Sym(t.into())])]);
    let py = mul(vec![rs.clone(), call(Func::Sin, vec![Term::Sym(t.into())])]);
    let asm = Assumptions::new().with(r, Props::NONNEG).with(t, Props::REAL);
    let mut lows = vec![Term::zero()];
    let mut highs: Vec<Term> = Vec::new();
    let mut arcs = Vec::new();
    for q in ineqs {
        let g = sub(q.hi.clone(), q.lo.clone());
        if let Some((cs, c0)) = linear_coeffs(&g, &[x, y]) {
            if !c0.is_zero() {
                return None;
            }
            arcs.push(cos_arc(&cs[0], &cs[1], &Term::zero()).ok()??);
            continue;
        }
        let gp = assume::refine(&subst(&subst(&g, x, &px), y, &py), &asm);
        if has(&gp, t) || has(&gp, x) || has(&gp, y) {
            return None;
        }
        let (lower, edge) = radial_bound(&gp, r)?;
        if lower { lows.push(edge) } else { highs.push(edge) }
    }
    let lo = pick(&lows, true, &[])?;
    let hi = outer_edge(&lo, &highs)?;
    let pieces = intersect_arcs(&arcs)?;
    let [(t0, t1)] = pieces.as_slice() else { return None };
    Some(vec![
        Step::Range(t.into(), Point::Finite(t0.clone()), Point::Finite(t1.clone())),
        Step::Range(r.into(), Point::Finite(lo), hi),
        Step::Jac(rs),
        Step::Let(x.into(), px),
        Step::Let(y.into(), py),
    ])
}

/// 立体が原点を中心とする球（と、原点を通る平面で切った形。条件が動径と、原点を通る平面だけ）なら球座標の手順
fn spherical(vars: &[String], ineqs: &[Ineq]) -> Option<Vec<Step>> {
    let (x, y, z) = (vars[0].as_str(), vars[1].as_str(), vars[2].as_str());
    let (r, p, t) = ("#ρ", "#φ", "#θ");
    let rs = Term::Sym(r.into());
    let (sp, cp) = (call(Func::Sin, vec![Term::Sym(p.into())]), call(Func::Cos, vec![Term::Sym(p.into())]));
    let (st, ct) = (call(Func::Sin, vec![Term::Sym(t.into())]), call(Func::Cos, vec![Term::Sym(t.into())]));
    let px = mul(vec![rs.clone(), sp.clone(), ct]);
    let py = mul(vec![rs.clone(), sp.clone(), st]);
    let pz = mul(vec![rs.clone(), cp]);
    let asm = Assumptions::new().with(r, Props::NONNEG).with(p, Props::REAL).with(t, Props::REAL);
    let mut lows = vec![Term::zero()];
    let mut highs: Vec<Term> = Vec::new();
    let mut arcs = Vec::new();
    let half = mul(vec![Term::rat(1, 2), Term::Atom(Atom::Pi)]);
    let (mut plo, mut phi) = (Term::zero(), Term::Atom(Atom::Pi));
    for q in ineqs {
        let g = sub(q.hi.clone(), q.lo.clone());
        if let Some((cs, c0)) = linear_coeffs(&g, &[x, y, z]) {
            if !c0.is_zero() {
                return None;
            }
            let zc = f64_of(&cs[2])?;
            if cs[0].is_zero() && cs[1].is_zero() {
                if zc > 0.0 {
                    phi = half.clone();
                } else {
                    plo = half.clone();
                }
            } else if cs[2].is_zero() {
                arcs.push(cos_arc(&cs[0], &cs[1], &Term::zero()).ok()??);
            } else {
                return None;
            }
            continue;
        }
        let gp = assume::refine(&subst(&subst(&subst(&g, x, &px), y, &py), z, &pz), &asm);
        if has(&gp, p) || has(&gp, t) || has(&gp, x) || has(&gp, y) || has(&gp, z) {
            return None;
        }
        let (lower, edge) = radial_bound(&gp, r)?;
        if lower { lows.push(edge) } else { highs.push(edge) }
    }
    if f64_of(&sub(phi.clone(), plo.clone()))? <= 0.0 {
        return None;
    }
    let lo = pick(&lows, true, &[])?;
    let hi = outer_edge(&lo, &highs)?;
    let pieces = intersect_arcs(&arcs)?;
    let [(t0, t1)] = pieces.as_slice() else { return None };
    Some(vec![
        Step::Range(t.into(), Point::Finite(t0.clone()), Point::Finite(t1.clone())),
        Step::Range(p.into(), Point::Finite(plo), Point::Finite(phi)),
        Step::Range(r.into(), Point::Finite(lo), hi),
        Step::Jac(mul(vec![pow(rs, Term::int(2)), sp])),
        Step::Let(x.into(), px),
        Step::Let(y.into(), py),
        Step::Let(z.into(), pz),
    ])
}

/// 範囲の端から、変数の性質（区間の中の実数）
fn props_of(a: &Point, b: &Point, asm: &Assumptions) -> Props {
    let s = |p: &Point| match p {
        Point::PlusInf => Sign::Pos,
        Point::MinusInf => Sign::Neg,
        Point::Finite(t) => assume::sign(t, asm),
    };
    assume::interval_props(s(a), s(b))
}

/// 手順の範囲の変数に性質を付けた組
fn plan_assumptions(plan: &[Step], asm: &Assumptions) -> Assumptions {
    let mut asm = asm.clone();
    for s in plan {
        if let Step::Range(v, a, b) = s {
            let p = props_of(a, b, &asm);
            asm.set(v, p);
        }
    }
    asm
}

/// 手順どおりに、内側から積分する
pub(super) fn run_plan(f: &Term, plan: &[Step], asm: &Assumptions) -> Result<Term, Stop> {
    let asm = plan_assumptions(plan, asm);
    let mut g = assume::refine(f, &asm);
    for i in (0..plan.len()).rev() {
        g = match &plan[i] {
            Step::Range(v, a, b) => with_outer(&plan[..i], || definite(&g, v, a, b, &asm))?,
            Step::Let(v, e) => subst(&g, v, e),
            Step::Jac(j) => mul(vec![g, j.clone()]),
        };
        g = assume::refine(&g, &asm);
        if super::exhausted() {
            return Err(Stop::TimeUp);
        }
    }
    Ok(g)
}

/// 候補の手順を順に試し、最初に答えの出たもの
fn try_plans(f: &Term, plans: &[Vec<Step>], asm: &Assumptions) -> Result<Term, Stop> {
    if plans.is_empty() {
        return Err(nf("積分する領域の端を、変数ごとの範囲に直せません"));
    }
    let mut last = nf("積分する領域の端を、変数ごとの範囲に直せません");
    for p in plans {
        match run_plan(f, p, asm) {
            Ok(v) => return Ok(v),
            Err(Stop::TimeUp) => return Err(Stop::TimeUp),
            // 重積分の発散は、変数の順・符号の打ち消しで変わることがあるので言い切らない
            Err(Stop::NotExist(r)) => last = nf(format!("積分が発散するかもしれません（{r}）")),
            Err(e) => last = e,
        }
    }
    Err(last)
}

/// 累次積分 `@int(x, a, b) @int(y, c, d) … f` を領域 $\{a \le x \le b,\ c \le y \le d\}$ の積分にして、極座標や変数の順を変えて試す
/// （書いた順の内側に原始関数が無いとき。$\int_0^1\int_y^1 e^{x^2}dx\,dy = \int_0^1\int_0^x e^{x^2}dy\,dx$）
pub fn reordered(c: &mut Converter, var: &str, args: &[Expr], body: &Expr) -> Result<Term, Stop> {
    let mut vars: Vec<String> = vec![var.to_string()];
    let mut ends: Vec<(Expr, Expr)> = Vec::new();
    let [lo, hi] = args else { return Err(nf("積分の書き方が違います")) };
    ends.push((lo.clone(), hi.clone()));
    let mut f = body;
    while let Expr::Binder { op, var, args, body } = f {
        let [lo, hi] = args.as_slice() else { break };
        if op != "int" || vars.contains(var) || vars.len() >= 3 {
            break;
        }
        vars.push(var.clone());
        ends.push((lo.clone(), hi.clone()));
        f = body;
    }
    if vars.len() < 2 {
        return Err(nf("累次積分ではありません"));
    }
    let chains: Vec<Expr> = vars
        .iter()
        .zip(&ends)
        .map(|(v, (lo, hi))| Expr::Op { op: "rel:≤≤".into(), args: vec![lo.clone(), Expr::Var(v.clone()), hi.clone()] })
        .collect();
    let bind: Vec<(String, Term)> = vars.iter().map(|n| (n.clone(), Term::Sym(n.clone()))).collect();
    let saved: Vec<(String, Option<Props>)> = vars.iter().map(|n| (n.clone(), c.assume.set(n, Props::REAL))).collect();
    let r = (|| {
        let conds = read_conds(c, &bind, &chains)?;
        let g = c.term_with(bind.clone(), f)?;
        let ps = plans(&vars, &conds.ineqs);
        try_plans(&g, &ps, &c.assume)
    })();
    for (n, old) in saved.into_iter().rev() {
        c.assume.restore(&n, old);
    }
    r
}

// ---------------------------------------------------------------- 範囲の積分 @intset

const XYZ: [&str; 3] = ["x", "y", "z"];

/// 範囲の上の積分で中身に掛けるもの（今の道の `Measure` と同じ）
#[derive(Debug, Clone, Copy, PartialEq)]
enum Measure {
    Natural,
    Plain,
    Coord(usize),
    Form(usize, bool),
}

/// 積分の d の文字から、中身に掛けるもの（今の道の `measure_of` と同じ決まり。合わなければ見つからない）
fn measure_of(k: usize, dim: usize, diffs: &[String], vec_mode: bool, params: &[String], coords: &[String]) -> Result<Measure, Stop> {
    let bad = || nf("積分の d の文字が範囲に合いません");
    let need = |want: usize| if want == k { Ok(Measure::Natural) } else { Err(bad()) };
    if vec_mode {
        return match diffs {
            [] => Ok(Measure::Natural),
            [d] if d == "r" || d == "s" => need(1),
            [d] if matches!(d.as_str(), "S" | "A" | "σ" | "sigma") && k == 2 && dim == 3 => Ok(Measure::Natural),
            _ => Err(bad()),
        };
    }
    if diffs.is_empty() {
        return Ok(Measure::Natural);
    }
    if let [d] = diffs {
        let own = params.iter().any(|p| p == d);
        match d.as_str() {
            "s" => return need(1),
            "S" | "A" | "σ" | "sigma" if !own => return need(2),
            "V" if !own => return need(3),
            _ => {}
        }
    }
    if diffs.len() == k && diffs.iter().all(|d| params.contains(d)) && (1..k).all(|i| !diffs[..i].contains(&diffs[i])) {
        return Ok(Measure::Plain);
    }
    let idx: Option<Vec<usize>> = diffs.iter().map(|d| coords[..dim.min(coords.len())].iter().position(|c| c == d)).collect();
    let idx = idx.ok_or_else(bad)?;
    if (1..idx.len()).any(|i| idx[..i].contains(&idx[i])) {
        return Err(bad());
    }
    match (idx.len(), k, dim) {
        (n, _, _) if n == k && n == dim => Ok(Measure::Natural),
        (1, 1, _) => Ok(Measure::Coord(idx[0])),
        (2, 2, 3) => Ok(Measure::Form(3 - idx[0] - idx[1], (idx[0] + 1) % 3 == idx[1])),
        _ => Err(bad()),
    }
}

/// 点が変数の組（重なりなし）なら、その名前
fn plain_names(e: &Expr) -> Option<Vec<String>> {
    let items = match e {
        Expr::Var(v) => return Some(vec![v.clone()]),
        Expr::Tuple(items) => items,
        _ => return None,
    };
    let mut out: Vec<String> = Vec::new();
    for i in items {
        let Expr::Var(v) = i else { return None };
        if out.contains(v) {
            return None;
        }
        out.push(v.clone());
    }
    Some(out)
}

/// 中身の、名前で定義したベクトル場（`{vec_F}`）を座標に当てはめる
fn apply_fields(body: &Expr, coords: &[String]) -> Expr {
    let defs = crate::expand::current_defs();
    body.substitute(&|v: &str| match defs.get(v) {
        Some(Def::Function { args, .. }) if !args.is_empty() && args.len() <= coords.len() => {
            Some(Expr::Apply { name: v.to_string(), primes: 0, args: coords[..args.len()].iter().map(|c| Expr::Var(c.clone())).collect() })
        }
        _ => None,
    })
}

/// 名前を一度に入れ替える（入れる式に同じ名前があってもよい）
fn subst_many(t: &Term, map: &[(String, Term)]) -> Term {
    let tmp: Vec<(String, Term)> = map.iter().enumerate().map(|(i, (v, _))| (v.clone(), Term::Sym(format!("#s{i}")))).collect();
    let mut out = t.clone();
    for (v, s) in &tmp {
        out = subst(&out, v, s);
    }
    for (i, (_, e)) in map.iter().enumerate() {
        out = subst(&out, &format!("#s{i}"), e);
    }
    out
}

/// 等式 1 つの閉じた曲面の上の、多項式の流束・面積分（[`super::closed_surfaces`]）。当てはまらなければ None
fn on_closed_surface(c: &mut Converter, names: &[String], chains: &[Expr], vec_mode: bool, diffs: &[String], body: &Expr) -> Option<Term> {
    use super::closed_surfaces::{value, Body};
    let [Expr::Op { op, args }] = chains else { return None };
    let (true, [l, r]) = (op == "rel:=" && names.len() == 3 && matches!(diffs, [d] if d == "S"), args.as_slice()) else { return None };
    let bind: Vec<(String, Term)> = names.iter().map(|n| (n.clone(), Term::Sym(n.clone()))).collect();
    let f = c.term_with(bind.clone(), &Expr::Bin(crate::parser::BinOp::Sub, Box::new(l.clone()), Box::new(r.clone()))).ok()?;
    match c.term_with(bind, &apply_fields(body, names)).ok()? {
        Term::Tuple(v) if vec_mode => value(&f, names, &Body::Flux(&v)),
        Term::Tuple(_) | Term::List(_) | Term::Matrix(..) => None,
        g if !vec_mode => value(&f, names, &Body::Area(&g)),
        _ => None,
    }
}

/// 範囲の上の積分 `@intset(点, 条件…; 印)(中身)`（展開の前の構文木の引数）
pub fn region(c: &mut Converter, args: &[Expr]) -> Result<Term, Stop> {
    let (Some(point), Some(body)) = (args.first(), args.last()) else { return Err(nf("範囲の積分の形が違います")) };
    if args.len() < 2 {
        return Err(nf("範囲の積分の形が違います"));
    }
    // 名前を付けた曲線・曲面 (x, y) ∈ C は、その定義の点と条件で（今の道の `region_integral` と同じ。文書 36 の RG2）
    let is_mark = |a: &&Expr| matches!(a, Expr::Op { op, .. } if op.starts_with("mode:"));
    let own: Vec<Expr> = args[1..args.len() - 1].iter().filter(|a| !is_mark(a)).cloned().collect();
    let plain = |e: &Expr| match e {
        Expr::Var(_) => true,
        Expr::Tuple(v) => v.iter().all(|i| matches!(i, Expr::Var(_))),
        _ => false,
    };
    if let Ok(Some((point, conds))) = crate::expand::named_region(point, &own, &plain) {
        let marks = args[1..args.len() - 1].iter().filter(is_mark).cloned();
        let opened: Vec<Expr> = std::iter::once(point).chain(conds).chain(marks).chain([body.clone()]).collect();
        return region(c, &opened);
    }
    let mut vec_mode = false;
    let mut rev = false;
    let mut diffs: Vec<String> = Vec::new();
    let mut chains: Vec<Expr> = Vec::new();
    let mut joined = false;
    for a in &args[1..args.len() - 1] {
        match a {
            Expr::Op { op, .. } if op.starts_with("mode:") => {
                let m = &op["mode:".len()..];
                if m == "vec" {
                    vec_mode = true;
                } else if m == "rev" {
                    rev = !rev;
                } else if let Some(d) = m.strip_prefix("d_") {
                    diffs.push(crate::expand::numbered_name(d));
                } else {
                    return Err(nf("この積分の書き方はまだ厳密に計算できません"));
                }
            }
            // 名前を付けた領域 (x, y) ∈ D は、その条件で
            Expr::Cond(f) => {
                match conditions(f, 0) {
                    Some(rels) => chains.extend(rels),
                    // ∪・∨ のある条件は、[`divided`] で
                    None => joined = true,
                }
            }
            other => chains.push(other.clone()),
        }
    }
    c.analytic = true;
    // 複素数の経路の積分（dz。文書 6）
    if !vec_mode && diffs.len() == 1 && diffs[0] == "z" && !matches!(point, Expr::Tuple(v) if v.len() >= 2) {
        return Err(nf("複素数の経路の積分はまだ厳密に計算できません"));
    }
    let xyz: Vec<String> = XYZ.iter().map(|s| s.to_string()).collect();
    let names = plain_names(point);
    if let Some(v) = names.as_ref().and_then(|n| on_closed_surface(c, n, &chains, vec_mode, &diffs, body)) {
        return Ok(if rev && vec_mode { neg(v) } else { v });
    }
    if joined && (vec_mode || names.as_ref().is_none_or(|n| n.len() != 2)) {
        return Err(nf("この領域の条件はまだ厳密に扱えません"));
    }
    if vec_mode || names.is_none() {
        let body = apply_fields(body, &xyz);
        return parametric(c, point, &chains, vec_mode, &diffs, None, &xyz, &body, rev);
    }
    let names = names.unwrap_or_default();
    let body = apply_fields(body, &names);
    let has_eq = !joined && chains.iter().any(|ch| matches!(ch, Expr::Op { op, .. } if op.starts_with("rel:") && op.contains('=')));
    if has_eq {
        return parametric(c, point, &chains, false, &diffs, Some(names.clone()), &names, &body, rev);
    }
    if joined && names.len() > 3 {
        return Err(nf("この領域の条件はまだ厳密に扱えません"));
    }
    if !diffs.is_empty() {
        match measure_of(names.len(), names.len(), &diffs, false, &names, &names)? {
            Measure::Natural | Measure::Plain => {}
            _ => return Err(nf("積分の d の文字が範囲に合いません")),
        }
    }
    let bind: Vec<(String, Term)> = names.iter().map(|n| (n.clone(), Term::Sym(n.clone()))).collect();
    let saved: Vec<(String, Option<Props>)> = names.iter().map(|n| (n.clone(), c.assume.set(n, Props::REAL))).collect();
    let r = if joined { Err(nf("")) } else { (|| {
        let conds = read_conds(c, &bind, &chains)?;
        let f = c.term_with(bind.clone(), &body)?;
        if matches!(f, Term::Tuple(_) | Term::List(_) | Term::Matrix(..)) {
            return Err(nf("ベクトル場を積分するなら F · dr・F · dS の形で書いてください"));
        }
        let needs: Vec<Term> = conds.ineqs.iter().map(|q| sub(q.hi.clone(), q.lo.clone())).collect();
        let formula = |r: Result<Term, Stop>| match r {
            Err(Stop::NotFound(e)) if names.len() > 1 => super::dirichlet::region(&f, &names, &needs).ok_or(Stop::NotFound(e)),
            r => r,
        };
        // 4 重以上は、球・楕円体・単体・多面体の公式を先に（累次積分は、内側の答えの確かめが重い）
        if names.len() > 3 {
            if let Some(v) = super::dirichlet::region(&f, &names, &needs) {
                return Ok(v);
            }
        }
        let gs = abs_args(&conds.ineqs, &names);
        if gs.is_empty() {
            let ps = plans(&names, &conds.ineqs);
            return formula(try_plans(&f, &ps, &c.assume));
        }
        // 条件に座標の絶対値（|x| + |y| ≤ 1）があれば、中身の符号で領域を分けて足す（2026-12-11 に利用者が決めた。IG3 の続き）。
        // 分けた領域 s_k g_k ≥ 0 の上では |g_k| = s_k g_k で、条件も中身も絶対値の無い式になる（境目の重なりは面積 0）
        if gs.len() > 3 {
            return formula(Err(nf("条件の絶対値が多すぎます（3 つまで）")));
        }
        let mut parts = Vec::with_capacity(1 << gs.len());
        for bits in 0..(1u32 << gs.len()) {
            let signs: Vec<(Term, Term)> =
                gs.iter().enumerate().map(|(k, g)| (g.clone(), if bits & (1 << k) == 0 { g.clone() } else { neg(g.clone()) })).collect();
            let mut ineqs: Vec<Ineq> = conds.ineqs.iter().map(|q| Ineq { lo: unabs(&q.lo, &signs), hi: unabs(&q.hi, &signs) }).collect();
            ineqs.extend(signs.iter().map(|(_, s)| Ineq { lo: Term::zero(), hi: s.clone() }));
            let ps = plans(&names, &ineqs);
            parts.push(try_plans(&unabs(&f, &signs), &ps, &c.assume)?);
        }
        Ok(add(parts))
    })() };
    // 1 つの累次積分で書けない平面の領域は、境目の曲線で帯に分けて（文書 33）
    let r = match r {
        Err(Stop::NotFound(first)) if names.len() == 2 => divided(c, &bind, &args[1..args.len() - 1], &body).map_err(|e| match e {
            Stop::NotFound(_) if !first.is_empty() => nf(first),
            e => e,
        }),
        r => r,
    };
    for (n, old) in saved.into_iter().rev() {
        c.assume.restore(&n, old);
    }
    r
}

/// ∪・∩・∖ でつないだ平面の領域の積分（[`super::cells`]）。座標の絶対値は、中身の符号で分けて足す
fn divided(c: &mut Converter, bind: &[(String, Term)], conds: &[Expr], body: &Expr) -> Result<Term, Stop> {
    use super::cells::Tree;
    let mut atoms = Vec::new();
    let mut parts = Vec::new();
    for a in conds {
        match a {
            Expr::Op { op, .. } if op.starts_with("mode:") => {}
            Expr::Op { op, args } if op.starts_with("rel:") => parts.push(signs(c, bind, args, &op["rel:".len()..], &mut atoms)?),
            Expr::Cond(f) => parts.push(tree(c, bind, f, &mut atoms, 0)?),
            _ => return Err(nf("この領域の条件はまだ厳密に扱えません")),
        }
    }
    let whole = Tree::And(parts);
    let f = c.term_with(bind.to_vec(), body)?;
    if matches!(f, Term::Tuple(_) | Term::List(_) | Term::Matrix(..)) {
        return Err(nf("ベクトル場を積分するなら F · dr・F · dS の形で書いてください"));
    }
    let names = [bind[0].0.as_str(), bind[1].0.as_str()];
    let own = [bind[0].0.clone(), bind[1].0.clone()];
    let gs = abs_args(&atoms.iter().map(|g| Ineq { lo: Term::zero(), hi: g.clone() }).collect::<Vec<_>>(), &own);
    if gs.len() > 3 {
        return Err(nf("条件の絶対値が多すぎます（3 つまで）"));
    }
    let budget = super::Budget::new(super::DEFAULT_WORK / 5);
    let mut sums = Vec::new();
    for bits in 0..(1u32 << gs.len()) {
        let sides: Vec<(Term, Term)> = gs.iter().enumerate().map(|(k, g)| (g.clone(), if bits & (1 << k) == 0 { g.clone() } else { neg(g.clone()) })).collect();
        let mut one: Vec<Term> = atoms.iter().map(|g| unabs(g, &sides)).collect();
        let mut all = vec![whole.clone()];
        for (_, s) in &sides {
            all.push(Tree::Atom(one.len()));
            one.push(s.clone());
        }
        sums.push(super::cells::integrate(&unabs(&f, &sides), names, &Tree::And(all), &one, &c.assume, &budget)?);
    }
    Ok(add(sums))
}

/// 関係の連鎖 $e_0\le e_1\le\dots$ を、符号の条件の木に（等式の線の面積は 0 なので「成り立たない」、≠ は「成り立つ」）
fn signs(c: &mut Converter, bind: &[(String, Term)], sides: &[Expr], rels: &str, atoms: &mut Vec<Term>) -> Result<super::cells::Tree, Stop> {
    use super::cells::Tree;
    let mut out = Vec::new();
    for (w, r) in sides.windows(2).zip(rels.chars()) {
        let (lo, hi) = match r {
            '=' => {
                out.push(Tree::Is(false));
                continue;
            }
            '≠' => continue,
            '<' | '≤' => (&w[0], &w[1]),
            '>' | '≥' => (&w[1], &w[0]),
            _ => return Err(nf("領域の条件の関係が分かりません")),
        };
        match (lo.infinity_sign(), hi.infinity_sign()) {
            (None, None) => {}
            (Some(-1), _) | (_, Some(1)) => continue,
            _ => return Err(nf("∞ の条件の向きが違います")),
        }
        let g = sub(c.term_with(bind.to_vec(), hi)?, c.term_with(bind.to_vec(), lo)?);
        let k = atoms.iter().position(|a| *a == g).unwrap_or_else(|| {
            atoms.push(g);
            atoms.len() - 1
        });
        out.push(Tree::Atom(k));
    }
    Ok(Tree::And(out))
}

/// 条件の式を、符号の条件の木に
fn tree(c: &mut Converter, bind: &[(String, Term)], f: &Formula, atoms: &mut Vec<Term>, depth: usize) -> Result<super::cells::Tree, Stop> {
    use super::cells::Tree;
    if depth > 24 {
        return Err(nf("領域の条件が深すぎます"));
    }
    let mut of = |f: &Formula| tree(c, bind, f, atoms, depth + 1);
    let not = |t: Tree| Tree::Not(Box::new(t));
    Ok(match f {
        Formula::True => Tree::Is(true),
        Formula::False => Tree::Is(false),
        Formula::Ne(..) => Tree::Is(true),
        Formula::And(v) => Tree::And(v.iter().map(of).collect::<Result<_, _>>()?),
        Formula::Or(v) => Tree::Or(v.iter().map(of).collect::<Result<_, _>>()?),
        Formula::Not(a) => not(of(a)?),
        Formula::Implies(a, b) => Tree::Or(vec![not(of(a)?), of(b)?]),
        Formula::Xor(a, b) => {
            let (a, b) = (of(a)?, of(b)?);
            Tree::Or(vec![Tree::And(vec![a.clone(), not(b.clone())]), Tree::And(vec![not(a), b])])
        }
        Formula::Chain(ch) => {
            let rels: String = ch.rels.iter().map(|r| match r {
                Rel::Eq => '=',
                Rel::Lt => '<',
                Rel::Le => '≤',
                Rel::Gt => '>',
                Rel::Ge => '≥',
            }).collect();
            signs(c, bind, &ch.exprs, &rels, atoms)?
        }
        Formula::In(p, s) => {
            let g = crate::logic::member(p, s, &crate::expand::set_def).map_err(nf)?;
            if g == *f {
                return Err(nf("この領域の条件はまだ厳密に扱えません"));
            }
            of(&g)?
        }
        _ => return Err(nf("この領域の条件はまだ厳密に扱えません")),
    })
}

/// 「かつ」と大小だけでできた条件を、関係の連鎖の並びに。集合 (x, y) ∈ D・D ∩ E・[0, 1] × [0, 2] は、定義の条件を開く。ほかの形（∪ など）は None
pub(crate) fn conditions(f: &Formula, depth: usize) -> Option<Vec<Expr>> {
    if depth > 16 {
        return None;
    }
    match f {
        Formula::True => Some(Vec::new()),
        Formula::And(v) => v.iter().map(|g| conditions(g, depth + 1)).collect::<Option<Vec<_>>>().map(|v| v.concat()),
        // 等式は、領域でなく曲線の条件
        Formula::Chain(c) if !c.rels.contains(&Rel::Eq) => Some(vec![crate::parser::rel_of_chain(c.clone())]),
        // ∖ の後ろの集合の条件 1 つ（境目の線の面積は 0）
        Formula::Not(g) => match &**g {
            Formula::Chain(c) => match (&c.exprs[..], &c.rels[..]) {
                ([a, b], [r]) if *r != Rel::Eq => {
                    let back = if matches!(r, Rel::Lt | Rel::Le) { Rel::Ge } else { Rel::Le };
                    Some(vec![crate::parser::rel_of_chain(Chain { exprs: vec![a.clone(), b.clone()], rels: vec![back], pos: vec![0; 2] })])
                }
                _ => None,
            },
            Formula::Not(h) => conditions(h, depth + 1),
            Formula::In(p, s) => conditions(&Formula::Not(Box::new(crate::logic::member(p, s, &crate::expand::set_def).ok()?)), depth + 1),
            _ => None,
        },
        Formula::In(p, s) => conditions(&crate::logic::member(p, s, &crate::expand::set_def).ok()?, depth + 1),
        _ => None,
    }
}

/// 条件の中の、座標（`names`）を含む絶対値の中身（同じものは 1 つ）
fn abs_args(ineqs: &[Ineq], names: &[String]) -> Vec<Term> {
    fn walk(t: &Term, names: &[String], out: &mut Vec<Term>) {
        match t {
            Term::Fn(Func::Abs, a) if a.len() == 1 && names.iter().any(|n| has(&a[0], n)) => {
                if !out.contains(&a[0]) {
                    out.push(a[0].clone());
                }
            }
            Term::Add(a) | Term::Mul(a) | Term::Fn(_, a) | Term::Tuple(a) | Term::List(a) | Term::Matrix(_, _, a) => a.iter().for_each(|y| walk(y, names, out)),
            Term::Pow(b, e) => {
                walk(b, names, out);
                walk(e, names, out);
            }
            Term::Num(_) | Term::Atom(_) | Term::Sym(_) => {}
        }
    }
    let mut out = Vec::new();
    for q in ineqs {
        walk(&q.lo, names, &mut out);
        walk(&q.hi, names, &mut out);
    }
    out
}

/// 絶対値 |g| を、符号を決めた式 s g に置き換える（`signs` は (g, s g) の並び）
fn unabs(t: &Term, signs: &[(Term, Term)]) -> Term {
    match t {
        Term::Fn(Func::Abs, a) if a.len() == 1 => match signs.iter().find(|(g, _)| *g == a[0]) {
            Some((_, s)) => s.clone(),
            None => call(Func::Abs, vec![unabs(&a[0], signs)]),
        },
        Term::Num(_) | Term::Atom(_) | Term::Sym(_) => t.clone(),
        Term::Add(a) => add(a.iter().map(|y| unabs(y, signs)).collect()),
        Term::Mul(a) => mul(a.iter().map(|y| unabs(y, signs)).collect()),
        Term::Pow(b, e) => pow(unabs(b, signs), unabs(e, signs)),
        Term::Fn(f, a) => call(*f, a.iter().map(|y| unabs(y, signs)).collect()),
        Term::Tuple(a) => Term::Tuple(a.iter().map(|y| unabs(y, signs)).collect()),
        Term::List(a) => Term::List(a.iter().map(|y| unabs(y, signs)).collect()),
        Term::Matrix(r, c, a) => Term::Matrix(*r, *c, a.iter().map(|y| unabs(y, signs)).collect()),
    }
}

/// 1 次式の等式を解く（後ろの変数から。係数が数のものだけ）。解いた変数と式・残った変数・解けずに残った等式
#[allow(clippy::type_complexity)]
fn eliminate(vars: &[String], eqs: &[Term]) -> Result<(Vec<(String, Term)>, Vec<String>, Vec<Term>), Stop> {
    let mut solved: Vec<(String, Term)> = Vec::new();
    let mut pending: Vec<Term> = eqs.to_vec();
    let mut unsolved: Vec<Term> = Vec::new();
    while let Some(g0) = pending.pop() {
        let g = subst_all_syms(&g0, &solved);
        let free: Vec<&String> = vars.iter().filter(|v| has(&g, v) && !solved.iter().any(|(w, _)| w == *v)).collect();
        if free.is_empty() {
            match f64_of(&g) {
                Some(v) if v.abs() <= 1e-12 => continue,
                _ => return Err(nf("等式の条件が成り立たないので、範囲が空です")),
            }
        }
        let mut done = false;
        for v in free.iter().rev() {
            let Ok(a) = diff(&g, v) else { continue };
            if has(&a, v) || !a.is_number() || a.is_zero() {
                continue;
            }
            let e = mul(vec![neg(subst(&g, v, &Term::zero())), pow(a, Term::int(-1))]);
            solved.push(((*v).clone(), e));
            done = true;
            break;
        }
        if !done {
            unsolved.push(g);
        }
    }
    // 先に解いた式に、後で解いた変数が残っていれば入れる
    for _ in 0..3 {
        let snapshot = solved.clone();
        for (_, e) in solved.iter_mut() {
            *e = subst_all_syms(e, &snapshot);
        }
    }
    let unsolved: Vec<Term> = unsolved.iter().map(|g| subst_all_syms(g, &solved)).collect();
    let rest: Vec<String> = vars.iter().filter(|v| !solved.iter().any(|(w, _)| w == *v)).cloned().collect();
    Ok((solved, rest, unsolved))
}

/// 文字を式に順に置き換える
fn subst_all_syms(t: &Term, map: &[(String, Term)]) -> Term {
    map.iter().fold(t.clone(), |acc, (v, e)| if has(&acc, v) { subst(&acc, v, e) } else { acc })
}

/// 2 次の等式 $F = \sum_i \alpha_i p_i^2 + \beta_i p_i + \delta$（交差項なし、係数は数）の係数
fn quadratic_parts(f: &Term, ps: &[String]) -> Option<(Vec<Rat>, Vec<Rat>, Rat)> {
    let mut al = Vec::new();
    let mut be = Vec::new();
    let zero = Term::zero();
    let at0 = |t: &Term| ps.iter().fold(t.clone(), |acc, p| subst(&acc, p, &zero));
    for (i, p) in ps.iter().enumerate() {
        let d1 = diff(f, p).ok()?;
        let d2 = diff(&d1, p).ok()?;
        al.push(mul(vec![Term::rat(1, 2), d2.clone()]).as_rat()?.clone());
        be.push(at0(&d1).as_rat()?.clone());
        for q in &ps[i + 1..] {
            if !diff(&d1, q).ok()?.is_zero() {
                return None;
            }
        }
    }
    let delta = at0(f).as_rat()?.clone();
    // 組み立て直して同じか
    let mut back = vec![Term::Num(delta.clone())];
    for (i, p) in ps.iter().enumerate() {
        let s = Term::Sym(p.clone());
        back.push(mul(vec![Term::Num(al[i].clone()), pow(s.clone(), Term::int(2))]));
        back.push(mul(vec![Term::Num(be[i].clone()), s]));
    }
    sub(add(back), f.clone()).is_zero().then_some((al, be, delta))
}

/// 等式で書いた曲線・曲面を媒介変数に直したもの
struct Recognized {
    /// 新しい媒介変数（面の向き r_u × r_v はこの順）
    params: Vec<String>,
    /// 前の媒介変数 → 新しい媒介変数の式
    map: Vec<(String, Term)>,
    /// 範囲（弧が切れれば複数。値は和）
    pieces: Vec<Vec<Step>>,
}

/// 2 次の等式 1 つの、円・楕円（媒介変数 2 つ）、球面・楕円面・円柱面（媒介変数 3 つ）。残りの不等式は角・高さの範囲にする
fn recognize(params: &[String], eq: &Term, ineqs: &[Ineq]) -> Result<Recognized, Stop> {
    let fail = || nf("この等式の曲線・曲面はまだ厳密に計算できません（円・楕円・球面・円柱面と、1 次式に解ける等式だけ）");
    let (al, be, delta) = quadratic_parts(eq, params).ok_or_else(fail)?;
    let n = params.len();
    let pr: Vec<&str> = params.iter().map(String::as_str).collect();
    // 中心と半径（2 乗の係数のある変数だけ）
    let center: Vec<Rat> = (0..n).map(|i| if al[i].is_zero() { Rat::ZERO } else { -be[i].clone() / (Rat::from(num::Int::from(2)) * al[i].clone()) }).collect();
    let mut kk = -delta.clone();
    for i in 0..n {
        kk += al[i].clone() * center[i].clone() * center[i].clone();
    }
    let quad: Vec<usize> = (0..n).filter(|&i| !al[i].is_zero()).collect();
    let axis: Vec<usize> = (0..n).filter(|&i| al[i].is_zero()).collect();
    if axis.iter().any(|&i| !be[i].is_zero()) {
        return Err(fail());
    }
    let radius = |i: usize| -> Option<Term> {
        let q = kk.clone() / al[i].clone();
        (num::sign(&q) > 0).then(|| pow(Term::Num(q), Term::rat(1, 2)))
    };
    let shift = |i: usize, e: Term| add(vec![Term::Num(center[i].clone()), e]);
    // 不等式を、変数ごとの 1 次式（係数, 定数項）にする
    let lin: Vec<(Vec<Term>, Term)> = ineqs.iter().map(|q| linear_coeffs(&sub(q.hi.clone(), q.lo.clone()), &pr).ok_or_else(fail)).collect::<Result<_, _>>()?;
    match (n, quad.len()) {
        (2, 2) => {
            let (r1, r2) = (radius(0).ok_or_else(fail)?, radius(1).ok_or_else(fail)?);
            let t = Term::Sym("#t".into());
            let map = vec![
                (params[0].clone(), shift(0, mul(vec![r1.clone(), call(Func::Cos, vec![t.clone()])]))),
                (params[1].clone(), shift(1, mul(vec![r2.clone(), call(Func::Sin, vec![t])]))),
            ];
            let mut arcs = Vec::new();
            for (cs, c0) in &lin {
                let cc = add(vec![c0.clone(), mul(vec![cs[0].clone(), Term::Num(center[0].clone())]), mul(vec![cs[1].clone(), Term::Num(center[1].clone())])]);
                match cos_arc(&mul(vec![cs[0].clone(), r1.clone()]), &mul(vec![cs[1].clone(), r2.clone()]), &cc) {
                    Ok(Some(a)) => arcs.push(a),
                    Ok(None) => {}
                    Err(()) => return Err(nf("曲線の範囲が空です")),
                }
            }
            let pieces = intersect_arcs(&arcs).ok_or_else(fail)?;
            Ok(Recognized {
                params: vec!["#t".into()],
                map,
                pieces: pieces.into_iter().map(|(a, b)| vec![Step::Range("#t".into(), Point::Finite(a), Point::Finite(b))]).collect(),
            })
        }
        (3, 3) => {
            // 球面・楕円面: (c + R sin u cos v, …, c + R cos u)
            let rr: Vec<Term> = (0..3).map(|i| radius(i).ok_or_else(fail)).collect::<Result<_, _>>()?;
            let (u, v) = (Term::Sym("#u".into()), Term::Sym("#v".into()));
            let (su, cu) = (call(Func::Sin, vec![u.clone()]), call(Func::Cos, vec![u]));
            let map = vec![
                (params[0].clone(), shift(0, mul(vec![rr[0].clone(), su.clone(), call(Func::Cos, vec![v.clone()])]))),
                (params[1].clone(), shift(1, mul(vec![rr[1].clone(), su, call(Func::Sin, vec![v])]))),
                (params[2].clone(), shift(2, mul(vec![rr[2].clone(), cu]))),
            ];
            let (mut ulo, mut uhi) = (Term::zero(), Term::Atom(Atom::Pi));
            let mut arcs = Vec::new();
            for (cs, c0) in &lin {
                let cc = add(vec![c0.clone(), mul(vec![cs[0].clone(), Term::Num(center[0].clone())]), mul(vec![cs[1].clone(), Term::Num(center[1].clone())]), mul(vec![cs[2].clone(), Term::Num(center[2].clone())])]);
                if cs[0].is_zero() && cs[1].is_zero() {
                    // c₃ R cos u + C ≥ 0
                    let a = mul(vec![cs[2].clone(), rr[2].clone()]);
                    let k = mul(vec![neg(cc), pow(a.clone(), Term::int(-1))]);
                    let (af, kf) = (f64_of(&a).ok_or_else(fail)?, f64_of(&k).ok_or_else(fail)?);
                    let edge = if kf <= -1.0 { Term::Atom(Atom::Pi) } else if kf >= 1.0 { Term::zero() } else { call(Func::Acos, vec![k]) };
                    // cos u ≥ k（a > 0）なら u ≤ arccos k、cos u ≤ k なら u ≥ arccos k
                    if af > 0.0 {
                        uhi = pick(&[uhi, edge], false, &[]).ok_or_else(fail)?;
                    } else {
                        ulo = pick(&[ulo, edge], true, &[]).ok_or_else(fail)?;
                    }
                } else if cs[2].is_zero() && cc.is_zero() {
                    if let Some(a) = cos_arc(&mul(vec![cs[0].clone(), rr[0].clone()]), &mul(vec![cs[1].clone(), rr[1].clone()]), &Term::zero()).map_err(|()| fail())? {
                        arcs.push(a);
                    }
                } else {
                    return Err(fail());
                }
            }
            if f64_of(&sub(uhi.clone(), ulo.clone())).ok_or_else(fail)? <= 0.0 {
                return Err(nf("曲面の範囲が空です"));
            }
            let pieces = intersect_arcs(&arcs).ok_or_else(fail)?;
            Ok(Recognized {
                params: vec!["#u".into(), "#v".into()],
                map,
                pieces: pieces
                    .into_iter()
                    .map(|(a, b)| vec![Step::Range("#u".into(), Point::Finite(ulo.clone()), Point::Finite(uhi.clone())), Step::Range("#v".into(), Point::Finite(a), Point::Finite(b))])
                    .collect(),
            })
        }
        (3, 2) => {
            // 円柱面（軸は 2 乗の無い変数）: 角 u と、軸の変数そのもの
            let (i, j, k) = (quad[0], quad[1], axis[0]);
            let (r1, r2) = (radius(i).ok_or_else(fail)?, radius(j).ok_or_else(fail)?);
            let u = Term::Sym("#u".into());
            let map = vec![
                (params[i].clone(), shift(i, mul(vec![r1.clone(), call(Func::Cos, vec![u.clone()])]))),
                (params[j].clone(), shift(j, mul(vec![r2.clone(), call(Func::Sin, vec![u])]))),
            ];
            let mut arcs = Vec::new();
            let (mut lows, mut highs) = (Vec::new(), Vec::new());
            for (cs, c0) in &lin {
                if cs[i].is_zero() && cs[j].is_zero() {
                    let a = f64_of(&cs[k]).ok_or_else(fail)?;
                    if a == 0.0 {
                        if f64_of(c0).ok_or_else(fail)? < 0.0 {
                            return Err(nf("曲面の範囲が空です"));
                        }
                        continue;
                    }
                    let e = mul(vec![neg(c0.clone()), pow(cs[k].clone(), Term::int(-1))]);
                    if a > 0.0 { lows.push(e) } else { highs.push(e) }
                } else if cs[k].is_zero() {
                    let cc = add(vec![c0.clone(), mul(vec![cs[i].clone(), Term::Num(center[i].clone())]), mul(vec![cs[j].clone(), Term::Num(center[j].clone())])]);
                    match cos_arc(&mul(vec![cs[i].clone(), r1.clone()]), &mul(vec![cs[j].clone(), r2.clone()]), &cc) {
                        Ok(Some(a)) => arcs.push(a),
                        Ok(None) => {}
                        Err(()) => return Err(nf("曲面の範囲が空です")),
                    }
                } else {
                    return Err(fail());
                }
            }
            let (lo, hi) = (pick(&lows, true, &[]).ok_or_else(fail)?, pick(&highs, false, &[]).ok_or_else(fail)?);
            let pieces = intersect_arcs(&arcs).ok_or_else(fail)?;
            Ok(Recognized {
                params: vec!["#u".into(), params[k].clone()],
                map,
                pieces: pieces
                    .into_iter()
                    .map(|(a, b)| vec![Step::Range("#u".into(), Point::Finite(a), Point::Finite(b)), Step::Range(params[k].clone(), Point::Finite(lo.clone()), Point::Finite(hi.clone()))])
                    .collect(),
            })
        }
        _ => Err(fail()),
    }
}

/// 範囲の手順の真ん中の点（媒介変数の数）
fn middle(plan: &[Step]) -> Option<Vec<(String, Term)>> {
    let mut vals: Vec<(String, Term)> = Vec::new();
    for s in plan {
        if let Step::Range(v, Point::Finite(a), Point::Finite(b)) = s {
            let (a, b) = (subst_all(a, &vals), subst_all(b, &vals));
            vals.push((v.clone(), mul(vec![Term::rat(1, 2), add(vec![a, b])])));
        } else {
            return None;
        }
    }
    Some(vals)
}

fn cross(a: &[Term], b: &[Term]) -> Vec<Term> {
    let m = |i: usize, j: usize| mul(vec![a[i].clone(), b[j].clone()]);
    vec![sub(m(1, 2), m(2, 1)), sub(m(2, 0), m(0, 2)), sub(m(0, 1), m(1, 0))]
}

fn dot(a: &[Term], b: &[Term]) -> Term {
    add(a.iter().zip(b).map(|(p, q)| mul(vec![p.clone(), q.clone()])).collect())
}

/// 前の媒介変数の空間での向きの決まり（曲線: {F < 0} を左に見る、曲面: ∇F の向き）に、新しい媒介変数の向きが合えば 1、逆なら −1
fn orientation(params: &[String], eq: &Term, rec: &Recognized) -> Option<i64> {
    let at = middle(rec.pieces.first()?)?;
    let grad: Vec<Term> = params.iter().map(|p| diff(eq, p).ok()).collect::<Option<_>>()?;
    // 前の媒介変数の点（写していない軸の変数はそのまま）
    let p_of = |p: &String| rec.map.iter().find(|(w, _)| w == p).map(|(_, e)| e.clone()).unwrap_or_else(|| Term::Sym(p.clone()));
    let pts: Vec<Term> = params.iter().map(p_of).collect();
    let tang: Vec<Vec<Term>> = rec.params.iter().map(|q| pts.iter().map(|c| diff(c, q).ok()).collect::<Option<Vec<_>>>()).collect::<Option<_>>()?;
    let w = match (params.len(), rec.params.len()) {
        (2, 1) => {
            let rule = vec![neg(grad[1].clone()), grad[0].clone()];
            dot(&rule, &tang[0])
        }
        (3, 2) => dot(&grad, &cross(&tang[0], &tang[1])),
        _ => return None,
    };
    let w = params.iter().zip(&pts).fold(w, |acc, (p, e)| subst(&acc, p, e));
    let v = f64_of(&subst_all(&w, &at))?;
    if v.abs() < 1e-9 {
        return None;
    }
    Some(if v > 0.0 { 1 } else { -1 })
}

/// 和の項に共通の因子（底と正の整数の指数）をくくり出す。くくり出した残りは 2 乗の恒等式で簡単になることがあるので、3 回まで繰り返す
/// （$r^2\sin^3u\cos^2v + r^2\sin u\cos^2u\cos^2v + \ldots = r^2\sin u\,(\ldots)$）
fn pull_common(t: &Term) -> (Vec<(Term, i64)>, Term) {
    let mut acc: Vec<(Term, i64)> = Vec::new();
    let mut cur = t.clone();
    let merge = |acc: &mut Vec<(Term, i64)>, list: Vec<(Term, i64)>| {
        for (b, e) in list {
            match acc.iter_mut().find(|(c, _)| *c == b) {
                Some(slot) => slot.1 += e,
                None => acc.push((b, e)),
            }
        }
    };
    for _ in 0..3 {
        match &cur {
            Term::Add(terms) => {
                let lists: Vec<Vec<(Term, i64)>> = terms.iter().map(|t| exponents(&split_coeff(t).1)).collect();
                let mut common = lists[0].clone();
                for l in &lists[1..] {
                    common = common.into_iter().filter_map(|(b, e)| l.iter().find(|(c, _)| *c == b).map(|(_, f)| (b, e.min(*f)))).collect();
                }
                if common.is_empty() {
                    break;
                }
                let inv = pow(mul(common.iter().map(|(b, e)| pow(b.clone(), Term::int(*e))).collect()), Term::int(-1));
                cur = add(terms.iter().map(|t| mul(vec![t.clone(), inv.clone()])).collect());
                merge(&mut acc, common);
            }
            other => {
                let (c, r) = split_coeff(other);
                merge(&mut acc, exponents(&r));
                cur = Term::Num(c);
                break;
            }
        }
    }
    (acc, cur)
}

/// √N（N は 2 乗の和）。展開して共通の因子の偶数乗を外に出す（$\sqrt{\sin^2u} = \lvert\sin u\rvert$・$\sqrt{4r^4 + r^2} = \lvert r\rvert\sqrt{4r^2 + 1}$・
/// $\sqrt{2e^{2t}} = \sqrt2e^t$）
fn root(n: &Term, asm: &Assumptions) -> Term {
    let n = assume::refine(&super::commands::expand(n), asm);
    let (common, rest) = pull_common(&n);
    let mut outside = Vec::new();
    let mut inside = vec![rest];
    for (b, e) in &common {
        if e / 2 > 0 {
            outside.push(pow(call(Func::Abs, vec![b.clone()]), Term::int(e / 2)));
        }
        if e % 2 == 1 {
            inside.push(b.clone());
        }
    }
    assume::refine(&mul(vec![mul(outside), pow(mul(inside), Term::rat(1, 2))]), asm)
}

/// $\lvert t\rvert$ を因子ごとに（$\lvert r^2\sin u\rvert = r^2\lvert\sin u\rvert$。外側の変数の因子を積分の外に出せるように）
fn abs_of(t: &Term, asm: &Assumptions) -> Term {
    let (common, rest) = pull_common(&super::commands::expand(t));
    let mut parts: Vec<Term> = common.iter().map(|(b, e)| if e % 2 == 0 { pow(b.clone(), Term::int(*e)) } else { pow(call(Func::Abs, vec![b.clone()]), Term::int(*e)) }).collect();
    parts.push(match rest.as_rat() {
        Some(q) => Term::Num(if num::sign(q) < 0 { -q.clone() } else { q.clone() }),
        None => call(Func::Abs, vec![rest]),
    });
    assume::refine(&mul(parts), asm)
}

/// 積の因子と、正の整数の指数（数の係数は除く）
fn exponents(t: &Term) -> Vec<(Term, i64)> {
    factors(t)
        .into_iter()
        .filter(|f| !matches!(f, Term::Num(_)))
        .map(|f| match &f {
            Term::Pow(b, e) => match e.as_rat().and_then(num::as_int).and_then(|k| i64::try_from(&k).ok()) {
                Some(k) if k > 0 => ((**b).clone(), k),
                _ => (f.clone(), 1),
            },
            _ => (f.clone(), 1),
        })
        .collect()
}

/// 媒介変数の線積分・面積分・体積分（今の道の `parametric_integral` と同じ決まり）
#[allow(clippy::too_many_arguments)]
fn parametric(c: &mut Converter, point: &Expr, chains: &[Expr], vec_mode: bool, diffs: &[String], names: Option<Vec<String>>, coords: &[String], body: &Expr, rev: bool) -> Result<Term, Stop> {
    let comps_e: Vec<Expr> = match point {
        Expr::Tuple(v) => v.clone(),
        e => vec![e.clone()],
    };
    let dim = comps_e.len();
    if dim > 3 {
        return Err(nf("曲線・曲面の点は 3 成分までです"));
    }
    let defs = crate::expand::current_defs();
    let params: Vec<String> = match names {
        Some(p) => p,
        None => {
            let mut in_cond = Vec::new();
            for ch in chains {
                ch.collect_vars(&mut in_cond);
            }
            let mut ps: Vec<String> = Vec::new();
            for ce in &comps_e {
                let mut vs = Vec::new();
                ce.collect_vars(&mut vs);
                for v in vs {
                    if in_cond.contains(&v) && !c.is_slider(&v) && defs.get(&v).is_none() && !ps.contains(&v) {
                        ps.push(v);
                    }
                }
            }
            ps
        }
    };
    if params.is_empty() {
        return Err(nf("曲線・曲面の媒介変数の範囲が分かりません"));
    }
    let bind: Vec<(String, Term)> = params.iter().map(|p| (p.clone(), Term::Sym(p.clone()))).collect();
    let saved: Vec<(String, Option<Props>)> = params.iter().map(|n| (n.clone(), c.assume.set(n, Props::REAL))).collect();
    let r = (|| {
        let comps: Vec<Term> = comps_e.iter().map(|e| c.term_with(bind.clone(), e)).collect::<Result<_, _>>()?;
        let conds = read_conds(c, &bind, chains)?;
        // 被積分関数（座標は文字のまま作ってから、点の成分を入れる。∇× などの微分を先に済ませるため）
        let mut cbind: Vec<(String, Term)> = coords.iter().map(|n| (n.clone(), Term::Sym(n.clone()))).collect();
        cbind.extend(bind.iter().cloned());
        let f = c.term_with(cbind, body)?;
        let (solved, rest, unsolved) = eliminate(&params, &conds.eqs)?;
        let mut comps: Vec<Term> = comps.iter().map(|t| subst_all_syms(t, &solved)).collect();
        let ineqs: Vec<Ineq> = conds.ineqs.iter().map(|q| Ineq { lo: subst_all_syms(&q.lo, &solved), hi: subst_all_syms(&q.hi, &solved) }).collect();
        // 範囲の手順の候補（等式が残れば、円・球面などに直した手順。切れた弧は和）
        let (fparams, alternatives, pieces, orient) = match unsolved.as_slice() {
            [] => {
                let ps = plans(&rest, &ineqs);
                (rest.clone(), ps, false, 1)
            }
            [eq] => {
                let rec = recognize(&rest, eq, &ineqs)?;
                let o = orientation(&rest, eq, &rec).ok_or_else(|| nf("曲線・曲面の向きが決まりません"))?;
                comps = comps.iter().map(|t| subst_many(t, &rec.map)).collect();
                (rec.params.clone(), rec.pieces.clone(), true, o)
            }
            _ => return Err(nf("等式 2 つ以上の曲線はまだ厳密に計算できません")),
        };
        let k = fparams.len();
        let measure = if unsolved.is_empty() { measure_of(k, dim, diffs, vec_mode, &fparams, coords)? } else { measure_of(k, dim, diffs, vec_mode, &[], coords)? };
        let asm = alternatives.first().map(|p| plan_assumptions(p, &c.assume)).unwrap_or_else(|| c.assume.clone());
        let jac: Vec<Vec<Term>> = fparams.iter().map(|p| comps.iter().map(|cm| diff(cm, p)).collect::<Result<Vec<_>, _>>()).collect::<Result<_, _>>()?;
        let map: Vec<(String, Term)> = coords[..dim.min(coords.len())].iter().cloned().zip(comps.iter().cloned()).collect();
        let g = subst_many(&f, &map);
        if vec_mode {
            match &g {
                Term::Tuple(v) if v.len() == dim => {}
                _ => return Err(nf("F · dr・F · dS の F は、点と同じ成分の数のベクトル場にしてください")),
            }
        } else if matches!(g, Term::Tuple(_)) {
            return Err(nf("ベクトル場を積分するなら F · dr・F · dS の形で書いてください"));
        }
        let fv = || match &g {
            Term::Tuple(v) => v.clone(),
            o => vec![o.clone()],
        };
        let normal = || cross(&jac[0], &jac[1]);
        let integrand = match measure {
            Measure::Natural if vec_mode => match (k, dim) {
                (1, _) => dot(&fv(), &jac[0]),
                (2, 3) => dot(&fv(), &normal()),
                _ => return Err(nf("F · dr は曲線、F · dS は 3 次元の曲面で使えます")),
            },
            Measure::Natural => {
                let m = match (k, dim) {
                    (1, _) => root(&dot(&jac[0], &jac[0]), &asm),
                    (2, 3) => {
                        let nn = normal();
                        root(&dot(&nn, &nn), &asm)
                    }
                    (2, 2) => abs_of(&sub(mul(vec![jac[0][0].clone(), jac[1][1].clone()]), mul(vec![jac[0][1].clone(), jac[1][0].clone()])), &asm),
                    (3, 3) => abs_of(&dot(&jac[0], &cross(&jac[1], &jac[2])), &asm),
                    _ => return Err(nf("媒介変数の数と点の成分の数が合いません")),
                };
                mul(vec![g.clone(), m])
            }
            Measure::Plain => g.clone(),
            Measure::Coord(i) => mul(vec![g.clone(), jac[0][i].clone()]),
            Measure::Form(i, s) => {
                if dim != 3 || k != 2 {
                    return Err(nf("dx dy の面積分は 3 次元の曲面で使えます"));
                }
                let ni = normal()[i].clone();
                mul(vec![g.clone(), if s { ni } else { neg(ni) }])
            }
        };
        let oriented = vec_mode || matches!(measure, Measure::Coord(_) | Measure::Form(..));
        let mut sign = 1;
        if oriented {
            sign *= orient;
            if rev {
                sign = -sign;
            }
        }
        let integrand = mul(vec![Term::int(sign), assume::refine(&integrand, &asm)]);
        if pieces {
            let mut total = Vec::new();
            for p in &alternatives {
                total.push(run_plan(&integrand, p, &c.assume)?);
            }
            Ok(add(total))
        } else {
            try_plans(&integrand, &alternatives, &c.assume)
        }
    })();
    for (n, old) in saved.into_iter().rev() {
        c.assume.restore(&n, old);
    }
    r
}
