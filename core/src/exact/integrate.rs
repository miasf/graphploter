//! 不定積分（計画 `docs/plan-exact-areas.md` の IG0・IG1）。
//!
//! 規則の表 [`RULES`] を上から順に当てる（SymPy の manualintegrate・Rubi の考え方）。使った規則の名前は記録する（文書 7 の D4）。
//! 答えは呼ぶ側（`mod.rs`）が、微分して中身に戻ることを記号で（[`super::zero_test`]）、示せなければ有理数の点の値で確かめる。
//! 0. 定数・和・定数倍（和は項ごと。項ごとにできなければ、和のまま下の規則へ）
//! 1. 表（中身が 1 次式 $u = ax + b$ の基本の関数: $u^n$・$e^u$・$c^u$・$\sin u$・$\tan u$・$\frac{1}{\cos^2u}$・$\frac{1}{\cos u}$・
//!    $\frac{1}{1 \pm \sin u}$・$\cot u$・$\ln u$ など）
//! 2. 対数微分の形 $\frac{cD'}{D} \to c\ln\lvert D\rvert$（D が正と分かれば絶対値なし）
//! 3. 1 次式の置換 $t = (ax + b)^{1/m}$（$x(x+1)^5$・$x\sqrt{x+1}$・$\frac{1}{1+\sqrt x}$）
//! 4. 多項式の中の $(x^2+1)^5$ のような形は、展開する前に置換（$\int x(x^2+1)^5dx = \frac{(x^2+1)^6}{12}$）
//! 5. 有理関数（IG1。`rational_int.rs`。$\frac{x^{k-1}N(x^k)}{D(x^k)}$ は先に $u = x^k$）
//! 6. 三角関数: 引数の違う積を和に、$\sin^m\cos^n$（奇数のべきは置換、偶数どうしは半角の公式）、
//!    有理式は Bioche の規則（$t = \sin x$・$\cos x$・$\tan x$ の当たるものを全部試し、書き出しの短い答え）
//! 7. 根号の型（$\sqrt{a^2 - x^2}$・$\frac{1}{\sqrt{x^2 + c}}$ など）
//! 8. 置換（中身の微分が外にある: $\int f(g(x))g'(x)\,dx$。$x$ が残れば $g$ の逆で書き直す: $\ln x = t$ なら $x = e^t$、
//!    $t = ax^k + c$ なら $x = \left(\frac{t-c}{a}\right)^{1/k}$。三角関数の偶数乗は $\cos^2 = 1 - \sin^2$ で書き直す）
//! 9. 2 次式の根号の未定係数法: $\int R(x)Q^{k}dx = S(x)Q^{k+1} + \lambda\int\frac{dx}{\sqrt Q} + \mu\int\frac{dx}{(x-\alpha)\sqrt Q}$
//! 10. 指数関数の有理式 $t = e^{hx}$
//! 11. 部分積分（LIATE: 対数・逆三角関数は微分する側、代数の式 × 三角関数・指数関数は多項式を微分する側。$e^{ax}\sin bx$ は公式）
//! 12. 積を展開して項ごと
//! 13. 双曲線関数を指数関数に直して積分し、$e^{\pm u}$ の組を $\sinh u$・$\cosh u$ に戻す
//! 14. 三角関数の有理式の $t = \tan\frac{x}{2}$（最後の手段）
//!
//! 置換の新しい変数は、置換の回数と深さで名前を分ける（入れ子の置換で同じ名前を使うと、内側の答えが外側の変数と混ざる）。
//! 答えは整えてから返す: 定数の項を落とす、違う底のべきの多項式の項を展開してまとめる（[`merge_polynomial_terms`]）
//!
//! 実数の変数の対数は $\ln\lvert u\rvert$（計画の D5）。積分定数 $C$ は書き出すときに足す。
//! 文字の性質（文書 7 の EX8）で場合が分かれる規則（$\int u^n\,du$ の $n = -1$）は、性質で決まらなければ答えを出さない
//! （1 つの原始関数として出すと条件を落とすため。条件つきの 2 つの答えは [`power_cases`]）

use super::assume::{refine, split_cases, Assumptions, Case};
use super::mpoly::MPoly;
use super::num::{self, Int, Nat, Rat};
use super::poly::{self, Poly};
use super::term::{add, call, div, mul, neg, pow, split_coeff, Atom, Term};
use super::zero_test::{self, split_linear, Kernel, Kernels};
use super::{Budget, Stop};
use crate::functions::Func;
use dashu::base::Abs;

pub(crate) fn has(t: &Term, x: &str) -> bool {
    match t {
        Term::Sym(s) => s == x,
        Term::Num(_) | Term::Atom(_) => false,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().any(|a| has(a, x)),
        Term::Pow(b, e) => has(b, x) || has(e, x),
    }
}

/// $u = a x + b$ なら (a, b)
fn linear(u: &Term, x: &str) -> Option<(Term, Term)> {
    let a = super::diff::diff(u, x).ok()?;
    if has(&a, x) || a.is_zero() {
        return None;
    }
    Some((a, super::diff::subst(u, x, &Term::zero())))
}

fn ln_abs(u: Term) -> Term {
    call(Func::Ln, vec![call(Func::Abs, vec![u])])
}

fn inv(t: Term) -> Term {
    pow(t, Term::int(-1))
}

fn sqrt(t: Term) -> Term {
    pow(t, Term::rat(1, 2))
}

fn factors_of(t: &Term) -> Vec<Term> {
    match t {
        Term::Mul(v) => v.clone(),
        other => vec![other.clone()],
    }
}

/// 規則を当てる間の記録
pub struct Ctx<'a> {
    asm: &'a Assumptions,
    /// 使った規則の名前（D4）
    rules: Vec<&'static str>,
    /// 入れ子の置換の数（多すぎる探索を止める）
    subs: u32,
}

/// 規則（見つからなければ None）
type Rule = fn(&Term, &str, &mut Ctx, usize) -> Result<Option<Term>, Stop>;

/// 規則の表（上から順に当てる）
const RULES: &[(&str, Rule)] = &[
    ("不定積分: 基本の関数の表", rule_table),
    ("不定積分: 対数微分の形 cD′/D", rule_log_derivative),
    ("不定積分: 1 次式の置換", rule_linear_root),
    ("不定積分: 置換（多項式の中のべき）", rule_structured_poly),
    ("不定積分: 有理関数（部分分数・Hermite の簡約・Rothstein–Trager）", rule_rational),
    ("不定積分: 文字の入った 2 次式のべきの分母（漸化式で次数を下げる）", rule_lettered_quadratic),
    ("不定積分: 三角関数の積を和に", rule_trig_products),
    ("不定積分: 三角関数のべき", rule_trig_powers),
    ("不定積分: 三角関数の有理式の置換（Bioche）", rule_bioche),
    ("不定積分: 根号の型", rule_radicals),
    ("不定積分: 置換（中身の微分が外にある）", rule_substitution),
    ("不定積分: 2 次式の根号（未定係数法）", rule_quadratic_root),
    ("不定積分: 指数関数の有理式の置換 t = e^(hx)", rule_exp_rational),
    ("不定積分: 部分積分", rule_by_parts),
    ("不定積分: 積を展開して項ごと", rule_expand),
    ("不定積分: 双曲線関数を指数関数に", rule_hyperbolic),
    ("不定積分: t = tan(x/2) の置換", rule_weierstrass),
];

/// 入れ子の置換の上限
const MAX_SUBS: u32 = 4;

/// 置換の新しい変数の名前（入れ子の置換で同じ名前を使うと、外の変数と混ざって答えが壊れる: $\int\frac{dx}{\sqrt x + \sqrt{x+1}}$。IG0）
fn fresh(prefix: &str, ctx: &Ctx, depth: usize) -> String {
    format!("{prefix}{}_{depth}", ctx.subs)
}

/// t の中の target を with に置き換える（構造で一致する所だけ）
fn replace(t: &Term, target: &Term, with: &Term) -> Term {
    if t == target {
        return with.clone();
    }
    match t {
        Term::Add(v) => add(v.iter().map(|a| replace(a, target, with)).collect()),
        Term::Mul(v) => mul(v.iter().map(|a| replace(a, target, with)).collect()),
        Term::Pow(b, e) => {
            // target が累乗 b^k のとき、b^{nk} も (target)^n にする
            if let Term::Pow(tb, te) = target {
                if tb == b {
                    if let (Some(n), Some(k)) = (e.as_rat(), te.as_rat()) {
                        let q = n.clone() / k.clone();
                        if num::as_int(&q).is_some() {
                            return pow(with.clone(), Term::Num(q));
                        }
                    }
                }
            }
            pow(replace(b, target, with), replace(e, target, with))
        }
        Term::Fn(f, a) => call(*f, a.iter().map(|y| replace(y, target, with)).collect()),
        _ => t.clone(),
    }
}

/// 底が `base` のべき $base^e$ を $w^{e \cdot m}$ に置き換える
fn replace_base(t: &Term, base: &Term, w: &Term, m: &Rat) -> Term {
    match t {
        Term::Pow(b, e) if **b == *base && e.as_rat().is_some() => pow(w.clone(), Term::Num(e.as_rat().unwrap().clone() * m)),
        Term::Add(v) => add(v.iter().map(|a| replace_base(a, base, w, m)).collect()),
        Term::Mul(v) => mul(v.iter().map(|a| replace_base(a, base, w, m)).collect()),
        Term::Pow(b, e) => pow(replace_base(b, base, w, m), replace_base(e, base, w, m)),
        Term::Fn(f, a) => call(*f, a.iter().map(|y| replace_base(y, base, w, m)).collect()),
        _ => t.clone(),
    }
}

/// 中身の候補（関数の引数・累乗の底と指数で、x を含むもの）
fn inner_candidates(t: &Term, x: &str, out: &mut Vec<Term>) {
    match t {
        Term::Fn(_, a) => {
            for y in a {
                if has(y, x) && !matches!(y, Term::Sym(_)) {
                    out.push(y.clone());
                }
                inner_candidates(y, x, out);
            }
            if has(t, x) {
                out.push(t.clone());
            }
        }
        Term::Pow(b, e) => {
            if has(b, x) && !matches!(&**b, Term::Sym(_)) {
                out.push((**b).clone());
            }
            if has(e, x) && !matches!(&**e, Term::Sym(_)) {
                out.push((**e).clone());
            }
            // 根号そのもの（√x、√(x² + 1)）も中身の候補
            if has(b, x) && e.as_rat().is_some_and(|q| num::as_int(q).is_none()) {
                out.push(t.clone());
            }
            // x^n とその約数の乗（$x^5e^{-x^3}$ の $x^3$、$\frac{x^4}{\sqrt{x^{10} - 2}}$ の $x^5$）
            if matches!(&**b, Term::Sym(s) if s == x) {
                if let Some(n) = e.as_rat().and_then(num::as_int).and_then(|k| i64::try_from(&k).ok()) {
                    for d in (2..=n.min(24)).rev() {
                        if n % d == 0 {
                            out.push(pow((**b).clone(), Term::int(d)));
                        }
                    }
                }
            }
            inner_candidates(b, x, out);
            inner_candidates(e, x, out);
        }
        Term::Add(v) | Term::Mul(v) => {
            for y in v {
                inner_candidates(y, x, out);
            }
        }
        _ => {}
    }
}

/// $\int f\,dx$（見つからなければ None）
pub fn antiderivative(f: &Term, x: &str) -> Result<Option<Term>, Stop> {
    antiderivative_with(f, x, &Assumptions::new())
}

/// [`antiderivative`] の、文字の性質 `asm` を使う版（EX8）
pub fn antiderivative_with(f: &Term, x: &str, asm: &Assumptions) -> Result<Option<Term>, Stop> {
    Ok(antiderivative_traced(f, x, asm)?.map(|(g, _)| g))
}

/// [`antiderivative_with`] と、使った規則の名前（D4）
pub fn antiderivative_traced(f: &Term, x: &str, asm: &Assumptions) -> Result<Option<(Term, Vec<&'static str>)>, Stop> {
    if super::laplace::has_step(f) {
        return step_antiderivative(f, x, asm);
    }
    // √(1+sinh²x) は cosh x
    let opened = super::radical_identity::opened(f);
    let f = opened.as_ref().unwrap_or(f);
    match by_rules(f, x, asm)? {
        // 絶対値の折れ目・積の微分の逆
        None => super::reversed_parts::search(&normalize(f), x, asm),
        found => Ok(found),
    }
}

/// 規則の表（[`RULES`]）だけで見つかる原始関数
pub(super) fn by_rules(f: &Term, x: &str, asm: &Assumptions) -> Result<Option<(Term, Vec<&'static str>)>, Stop> {
    let mut ctx = Ctx { asm, rules: Vec::new(), subs: 0 };
    let f = normalize(f);
    let Some(g) = integrate(&f, x, &mut ctx, 0)? else { return Ok(None) };
    let mut rules: Vec<&'static str> = Vec::new();
    for r in ctx.rules {
        if !rules.contains(&r) {
            rules.push(r);
        }
    }
    // 定数の項は積分定数に入れる（$\frac{(x+1)^2}{2}$ を展開した $\frac12$ など）
    let g = match tidy(&g) {
        Term::Add(v) if v.iter().any(|t| has(t, x)) => add(v.into_iter().filter(|t| has(t, x)).collect()),
        other => other,
    };
    Ok(Some((merge_polynomial_terms(g, x), rules)))
}

/// ヘヴィサイド関数・デルタ関数（中身は x の 1 次式 $cx + d$、$x_0 = -d/c$）が 1 つ掛かった項の不定積分（文書 8 の OD1 の続き）:
/// $\int g\,\delta(cx+d)\,dx = \frac{g(x_0)}{\lvert c\rvert}H(x - x_0)$、
/// $\int g\,H(x - x_0)\,dx = H(x - x_0)\bigl(G(x) - G(x_0)\bigr)$（$c < 0$ なら $G(x) - H(x - x_0)(G(x) - G(x_0))$）。
/// 答えは x のどこでも連続（段差の左右で同じ積分定数）
fn step_antiderivative(f: &Term, x: &str, asm: &Assumptions) -> Result<Option<(Term, Vec<&'static str>)>, Stop> {
    let e = super::commands::expand(f);
    let terms = match &e {
        Term::Add(v) => v.clone(),
        o => vec![o.clone()],
    };
    let mut plain = Vec::new();
    let mut out = Vec::new();
    let mut rules: Vec<&'static str> = vec!["不定積分: ヘヴィサイド関数・デルタ関数の段差の左右で原始関数をつなぐ"];
    for term in terms {
        if !super::laplace::has_step(&term) {
            plain.push(term);
            continue;
        }
        let fs = match &term {
            Term::Mul(v) => v.clone(),
            o => vec![o.clone()],
        };
        let (steps, gs): (Vec<Term>, Vec<Term>) = fs.into_iter().partition(|g| matches!(g, Term::Fn(Func::Heaviside | Func::Dirac, a) if a.len() == 1 && has(&a[0], x)));
        let [Term::Fn(kind, arg)] = steps.as_slice() else { return Ok(None) };
        let g = mul(gs);
        if super::laplace::has_step(&g) {
            return Ok(None);
        }
        let Some((n, d)) = super::poly::to_rational(&arg[0], x) else { return Ok(None) };
        if d.deg() != 0 || n.deg() != 1 {
            return Ok(None);
        }
        let c = n.0[1].clone() / d.0[0].clone();
        let x0 = Term::Num(-(n.0[0].clone() / d.0[0].clone()) / c.clone());
        let h = call(Func::Heaviside, vec![add(vec![Term::Sym(x.into()), neg(x0.clone())])]);
        if *kind == Func::Dirac {
            let w = if num::sign(&c) < 0 { -c } else { c };
            out.push(mul(vec![super::diff::subst(&g, x, &x0), Term::Num(Rat::ONE / w), h]));
            continue;
        }
        let Some((gi, rs)) = antiderivative_traced(&g, x, asm)? else { return Ok(None) };
        rules.extend(rs);
        let jump = add(vec![gi.clone(), neg(super::diff::subst(&gi, x, &x0))]);
        if num::sign(&c) > 0 {
            out.push(mul(vec![h, jump]));
        } else {
            out.push(add(vec![gi, neg(mul(vec![h, jump]))]));
        }
    }
    let plain = add(plain);
    if !plain.is_zero() {
        let Some((gi, rs)) = antiderivative_traced(&plain, x, asm)? else { return Ok(None) };
        rules.extend(rs);
        out.push(gi);
    }
    rules.dedup();
    Ok(Some((add(out), rules)))
}

/// 和の中の多項式の項が、違う底のべき（$-x + \frac{(x+1)^2}{2} - \frac{(x+1)^3}{9}$）なら展開して 1 つの多項式にまとめ、定数を落とす
/// （$\int x^2\ln(x+1)\,dx$ の $-\frac{x^3}{9} + \frac{x^2}{6} - \frac{x}{3}$）。同じ底のべきだけ（$\frac{(x+1)^7}{7} - \frac{(x+1)^6}{6}$）は置換の形のまま
fn merge_polynomial_terms(g: Term, x: &str) -> Term {
    let Term::Add(v) = &g else { return g };
    let base = |t: &Term| -> Term {
        let (_, s) = split_coeff(t);
        match s {
            Term::Pow(b, e) if e.as_rat().is_some_and(|q| num::as_int(q).is_some()) => (*b).clone(),
            other => other,
        }
    };
    let polys: Vec<(usize, Poly)> = v.iter().enumerate().filter(|(_, t)| has(t, x)).filter_map(|(i, t)| poly::to_poly(t, x).map(|p| (i, p))).collect();
    let xs = Term::Sym(x.into());
    let mut bases: Vec<Term> = Vec::new();
    for (i, _) in &polys {
        let b = base(&v[*i]);
        if !bases.contains(&b) {
            bases.push(b);
        }
    }
    if polys.len() < 2 || bases.len() < 2 || bases.iter().all(|b| *b == xs) {
        return g;
    }
    let mut sum = Poly::zero();
    for (_, p) in &polys {
        sum = sum.add(p);
    }
    let mut c = sum.0.clone();
    if let Some(c0) = c.first_mut() {
        *c0 = Rat::ZERO;
    }
    let merged = poly::from_poly(&Poly::new(c), x);
    let mut rest: Vec<Term> = v.iter().enumerate().filter(|(i, _)| !polys.iter().any(|(j, _)| j == i)).map(|(_, t)| t.clone()).collect();
    rest.push(merged);
    add(rest)
}

/// $\int u^n\,dx$（$u = sx + c$ の 1 次式、傾き `slope` = s）の場合分け:
/// $n \ne -1$ なら $\frac{u^{n+1}}{s(n+1)}$、$n = -1$ なら $\frac{\ln|u|}{s}$。性質で決まれば 1 つ
fn linear_power_cases(u: &Term, slope: &Term, n: &Term, asm: &Assumptions) -> Vec<Case> {
    split_cases(
        n,
        &Term::int(-1),
        asm,
        || {
            let n1 = add(vec![n.clone(), Term::one()]);
            mul(vec![pow(u.clone(), n1.clone()), inv(mul(vec![slope.clone(), n1]))])
        },
        || mul(vec![inv(slope.clone()), ln_abs(u.clone())]),
    )
}

/// $\int x^n\,dx$ の場合分け（計画 `docs/plan-exact-core.md` の EX8 の 5）: $n$ の性質で決まらなければ
/// 「$\frac{x^{n+1}}{n+1}$（$n \ne -1$）」と「$\ln|x|$（$n = -1$）」の 2 つ
pub fn power_cases(n: &Term, x: &str, asm: &Assumptions) -> Vec<Case> {
    linear_power_cases(&Term::Sym(x.into()), &Term::one(), n, asm)
}

/// 中身の前の書き換え: $\sec u = \frac{1}{\cos u}$、$\csc u = \frac{1}{\sin u}$、$\cot u = \frac{\cos u}{\sin u}$
fn normalize(t: &Term) -> Term {
    match t {
        Term::Add(v) => add(v.iter().map(normalize).collect()),
        Term::Mul(v) => mul(v.iter().map(normalize).collect()),
        Term::Pow(b, e) => pow(normalize(b), normalize(e)),
        Term::Fn(f, a) if a.len() == 1 => {
            let u = normalize(&a[0]);
            match f {
                Func::Sec => inv(call(Func::Cos, vec![u])),
                Func::Csc => inv(call(Func::Sin, vec![u])),
                Func::Cot => mul(vec![call(Func::Cos, vec![u.clone()]), inv(call(Func::Sin, vec![u]))]),
                _ => call(*f, vec![u]),
            }
        }
        Term::Fn(f, a) => call(*f, a.iter().map(normalize).collect()),
        _ => t.clone(),
    }
}

fn integrate(f: &Term, x: &str, ctx: &mut Ctx, depth: usize) -> Result<Option<Term>, Stop> {
    if super::exhausted() {
        return Err(Stop::TimeUp);
    }
    if depth > 24 {
        return Ok(None);
    }
    if !has(f, x) {
        return Ok(Some(mul(vec![f.clone(), Term::Sym(x.into())])));
    }
    // 和: 項ごと。できなければ和のまま下の規則へ
    if let Term::Add(v) = f {
        let mark = ctx.rules.len();
        let mut parts = Vec::new();
        for t in v {
            match integrate(t, x, ctx, depth + 1)? {
                Some(p) => parts.push(p),
                None => break,
            }
        }
        if parts.len() == v.len() {
            return Ok(Some(add(parts)));
        }
        ctx.rules.truncate(mark);
    }
    // 定数倍
    if let Term::Mul(v) = f {
        let (cs, rest): (Vec<Term>, Vec<Term>) = v.iter().cloned().partition(|t| !has(t, x));
        if !cs.is_empty() {
            return Ok(integrate(&mul(rest), x, ctx, depth + 1)?.map(|g| mul(vec![mul(cs), g])));
        }
    }
    for (name, rule) in RULES {
        let mark = ctx.rules.len();
        match rule(f, x, ctx, depth)? {
            Some(g) => {
                ctx.rules.insert(mark, name);
                return Ok(Some(g));
            }
            None => ctx.rules.truncate(mark),
        }
    }
    Ok(None)
}

/// 文字の入った分母 $q=\alpha x^2+\beta$ のべき $\int\frac{N(x)}{q^k}dx$（$\frac{x^2-y^2}{(x^2+y^2)^2}$ の内側の積分。文書 41 の CG3）。
/// $I_{m,k}=\int\frac{x^m}{q^k}dx$ を、$I_{m,k}=\frac{I_{m-2,k-1}-\beta I_{m-2,k}}\alpha$・$I_{0,k}=\frac{x}{2\beta(k-1)q^{k-1}}+\frac{2k-3}{2\beta(k-1)}I_{0,k-1}$ で
/// $I_{0,1}$（$\arctan$）と $I_{1,1}$（$\ln$）まで下げる
fn rule_lettered_quadratic(f: &Term, x: &str, ctx: &mut Ctx, _: usize) -> Result<Option<Term>, Stop> {
    let fs = factors_of(f);
    let den = fs.iter().position(|t| matches!(t, Term::Pow(b, e) if matches!(&**b, Term::Add(_)) && has(b, x) && e.as_rat().is_some_and(|q| num::sign(q) < 0)));
    let Some(Term::Pow(q, e)) = den.map(|k| &fs[k]) else { return Ok(None) };
    let Some(k) = e.as_rat().and_then(num::as_int).and_then(|k| i64::try_from(&-k).ok()).filter(|k| (1..=4).contains(k)) else { return Ok(None) };
    // 係数（x について 0 次から）
    let coefs = |t: &Term| -> Option<Vec<Term>> {
        let (mut d, mut out, mut fact) = (super::commands::expand(t), Vec::new(), 1u64);
        for m in 0..=8u64 {
            if d.is_zero() {
                return Some(out);
            }
            out.push(mul(vec![super::diff::subst_checked(&d, x, &Term::zero()).ok()?, Term::rat(1, fact)]));
            d = super::commands::expand(&super::diff::diff(&d, x).ok()?);
            fact *= m + 1;
        }
        None
    };
    let Some(qc) = coefs(q) else { return Ok(None) };
    if let ([beta, alpha], false) = (qc.as_slice(), qc.iter().all(Term::is_number)) {
        // $u=\alpha x+\beta$: $x=\frac{u-\beta}\alpha$ を分子に入れて、$u$ のべきごとに
        let rest = mul(fs.iter().enumerate().filter(|(i, _)| Some(*i) != den).map(|(_, t)| t.clone()).collect());
        let turned = mul(vec![add(vec![Term::Sym(x.into()), neg(beta.clone())]), inv(alpha.clone())]);
        let Some(nc) = coefs(&super::diff::subst(&rest, x, &turned)) else { return Ok(None) };
        let q = (**q).clone();
        let parts = nc.iter().enumerate().map(|(m, c)| {
            let p = m as i64 - k + 1;
            let g = if p == 0 { ln_abs(q.clone()) } else { mul(vec![pow(q.clone(), Term::int(p)), Term::rat(p.signum(), p.unsigned_abs())]) };
            mul(vec![c.clone(), inv(alpha.clone()), g])
        });
        return Ok(Some(add(parts.collect())));
    }
    let [beta, mid, alpha] = qc.as_slice() else { return Ok(None) };
    // 文字の無い分母は、有理関数の道が受け持つ
    if !mid.is_zero() || beta.is_zero() || alpha.is_number() && beta.is_number() {
        return Ok(None);
    }
    let rest = mul(fs.iter().enumerate().filter(|(i, _)| Some(*i) != den).map(|(_, t)| t.clone()).collect());
    let Some(nc) = coefs(&rest) else { return Ok(None) };
    let xs = Term::Sym(x.to_string());
    /// $x$ の有理式・$\arctan$ の係数・$\ln$ の係数
    type Parts = [Term; 3];
    fn lower(m: usize, k: i64, q: &Term, alpha: &Term, beta: &Term, xs: &Term) -> Option<Parts> {
        let zero = Term::zero;
        let scale = |p: Parts, c: &Term| p.map(|t| mul(vec![t, c.clone()]));
        let plus = |a: Parts, b: Parts| {
            let mut b = b.into_iter();
            a.map(|t| add(vec![t, b.next().unwrap_or_else(Term::zero)]))
        };
        if k == 0 {
            return Some([mul(vec![pow(xs.clone(), Term::int(m as i64 + 1)), Term::rat(1, m as u64 + 1)]), zero(), zero()]);
        }
        Some(match (m, k) {
            (0, 1) => [zero(), Term::one(), zero()],
            (1, 1) => [zero(), zero(), mul(vec![Term::rat(1, 2), inv(alpha.clone())])],
            (0, k) => {
                let c = mul(vec![Term::rat(1, 2 * (k as u64 - 1)), inv(beta.clone())]);
                let first = [mul(vec![xs.clone(), c.clone(), pow(q.clone(), Term::int(1 - k))]), zero(), zero()];
                plus(first, scale(lower(0, k - 1, q, alpha, beta, xs)?, &mul(vec![Term::int(2 * k - 3), c])))
            }
            (1, k) => [mul(vec![Term::rat(-1, 2 * (k as u64 - 1)), inv(alpha.clone()), pow(q.clone(), Term::int(1 - k))]), zero(), zero()],
            (m, k) => {
                let up = lower(m - 2, k - 1, q, alpha, beta, xs)?;
                let down = scale(lower(m - 2, k, q, alpha, beta, xs)?, &neg(beta.clone()));
                scale(plus(up, down), &inv(alpha.clone()))
            }
        })
    }
    let mut total = [Term::zero(), Term::zero(), Term::zero()];
    for (m, c) in nc.iter().enumerate().filter(|(_, c)| !c.is_zero()) {
        let Some(p) = lower(m, k, q, alpha, beta, &xs) else { return Ok(None) };
        let mut p = p.into_iter();
        total = total.map(|t| add(vec![t, mul(vec![c.clone(), p.next().unwrap_or_else(Term::zero)])]));
    }
    let [plain, arc, log] = total;
    let gone = |t: &Term| t.is_zero() || super::commands::expand(t).is_zero() || zero_test::is_zero(t, x) == zero_test::Verdict::Zero;
    let mut out = vec![plain];
    if !gone(&arc) {
        let root = refine(&pow(mul(vec![alpha.clone(), beta.clone()]), Term::rat(1, 2)), ctx.asm);
        out.push(mul(vec![arc, inv(root.clone()), call(Func::Atan, vec![mul(vec![xs, alpha.clone(), inv(root)])])]));
    }
    if !gone(&log) {
        out.push(mul(vec![log, ln_abs((**q).clone())]));
    }
    Ok(Some(add(out)))
}

/// 置換の後の積分（入れ子の置換の数を数える）
fn integrate_sub(g: &Term, w: &str, ctx: &mut Ctx, depth: usize) -> Result<Option<Term>, Stop> {
    if ctx.subs >= MAX_SUBS {
        return Ok(None);
    }
    ctx.subs += 1;
    let r = integrate(g, w, ctx, depth + 1);
    ctx.subs -= 1;
    r
}

// ---------------------------------------------------------------- 1. 表

fn rule_table(f: &Term, x: &str, ctx: &mut Ctx, _: usize) -> Result<Option<Term>, Stop> {
    Ok(table(f, x, ctx.asm))
}

/// 中身が 1 次式の基本の関数
fn table(f: &Term, x: &str, asm: &Assumptions) -> Option<Term> {
    match f {
        Term::Sym(_) => Some(mul(vec![Term::rat(1, 2), pow(f.clone(), Term::int(2))])),
        Term::Pow(b, e) => {
            if !has(e, x) {
                // 1/cos²u = (tan u)′、1/sin²u = (−1/tan u)′、1/cos u、1/sin u
                if let (Term::Fn(g @ (Func::Cos | Func::Sin), a), Some(k)) = (&**b, e.as_rat().and_then(num::as_int).and_then(|k| i64::try_from(&k).ok())) {
                    if a.len() == 1 {
                        let u = &a[0];
                        let (s, _) = linear(u, x)?;
                        let is = inv(s);
                        let tan = call(Func::Tan, vec![u.clone()]);
                        return match (g, k) {
                            (Func::Cos, -2) => Some(mul(vec![is, tan])),
                            (Func::Sin, -2) => Some(neg(mul(vec![is, inv(tan)]))),
                            (Func::Cos, -1) => Some(mul(vec![is, ln_abs(add(vec![inv(call(Func::Cos, vec![u.clone()])), tan]))])),
                            (Func::Sin, -1) => Some(mul(vec![is, ln_abs(call(Func::Tan, vec![mul(vec![Term::rat(1, 2), u.clone()])]))])),
                            _ => None,
                        };
                    }
                }
                // 1/(1 ± sin u) = (1 ∓ sin u)/cos²u → tan u ∓ 1/cos u（分母・分子に 1 ∓ sin u を掛ける教科書の形）
                if let (Term::Add(v), true) = (&**b, **e == Term::int(-1)) {
                    let other = match v.as_slice() {
                        [a, b] if a.is_one() => Some(b),
                        [a, b] if b.is_one() => Some(a),
                        _ => None,
                    };
                    if let Some(other) = other {
                        let (c, s) = split_coeff(other);
                        if let Term::Fn(Func::Sin, a) = &s {
                            if a.len() == 1 && (c == Rat::ONE || c == -Rat::ONE) {
                                let (sl, _) = linear(&a[0], x)?;
                                let sec = inv(call(Func::Cos, vec![a[0].clone()]));
                                let g = add(vec![call(Func::Tan, vec![a[0].clone()]), if c == Rat::ONE { neg(sec) } else { sec }]);
                                return Some(mul(vec![inv(sl), g]));
                            }
                        }
                    }
                }
                // 1/tan u = cos u / sin u → ln|sin u|
                if let Term::Fn(Func::Tan, a) = &**b {
                    if a.len() == 1 && **e == Term::int(-1) {
                        let (s, _) = linear(&a[0], x)?;
                        return Some(mul(vec![inv(s), ln_abs(call(Func::Sin, vec![a[0].clone()]))]));
                    }
                }
                let (a, _) = linear(b, x)?;
                // 指数が文字の式で n = −1 かどうか性質で決まらなければ、条件を落とさないように出さない
                let mut cases = linear_power_cases(b, &a, e, asm);
                return (cases.len() == 1).then(|| cases.remove(0).term);
            }
            if !has(b, x) {
                // c^u = e^{u ln c}
                let (a, _) = linear(e, x)?;
                let lnc = if **b == Term::Atom(Atom::E) { Term::one() } else { call(Func::Ln, vec![(**b).clone()]) };
                return Some(mul(vec![f.clone(), inv(mul(vec![a, lnc]))]));
            }
            None
        }
        Term::Fn(func, args) if args.len() == 1 => {
            let u = &args[0];
            let (a, _) = linear(u, x)?;
            let ia = inv(a);
            let c = |g: Func| call(g, vec![u.clone()]);
            Some(match func {
                Func::Sin => mul(vec![Term::int(-1), ia, c(Func::Cos)]),
                Func::Cos => mul(vec![ia, c(Func::Sin)]),
                Func::Tan => mul(vec![Term::int(-1), ia, ln_abs(c(Func::Cos))]),
                Func::Exp => mul(vec![ia, c(Func::Exp)]),
                Func::Sinh => mul(vec![ia, c(Func::Cosh)]),
                Func::Cosh => mul(vec![ia, c(Func::Sinh)]),
                // ∫ tanh u = ln cosh u（cosh > 0 なので絶対値なし）
                Func::Tanh => mul(vec![ia, call(Func::Ln, vec![c(Func::Cosh)])]),
                // ∫ ln u dx = (u ln u)/a − x
                Func::Ln if !matches!(u, Term::Fn(Func::Abs, _)) => add(vec![mul(vec![ia, u.clone(), c(Func::Ln)]), neg(Term::Sym(x.into()))]),
                _ => return None,
            })
        }
        // cot u = cos u / sin u → ln|sin u|、sin u / cos u → −ln|cos u|
        Term::Mul(v) if v.len() == 2 => {
            let one = |t: &Term| -> Option<(Func, Term, i64)> {
                match t {
                    Term::Fn(g @ (Func::Sin | Func::Cos), a) if a.len() == 1 => Some((*g, a[0].clone(), 1)),
                    Term::Pow(b, e) if **e == Term::int(-1) => match &**b {
                        Term::Fn(g @ (Func::Sin | Func::Cos), a) if a.len() == 1 => Some((*g, a[0].clone(), -1)),
                        _ => None,
                    },
                    _ => None,
                }
            };
            let (g1, u1, k1) = one(&v[0])?;
            let (g2, u2, k2) = one(&v[1])?;
            if u1 != u2 || g1 == g2 || k1 == k2 {
                return None;
            }
            let (a, _) = linear(&u1, x)?;
            let ia = inv(a);
            // 分母の関数
            let den = if k1 < 0 { g1 } else { g2 };
            Some(match den {
                Func::Sin => mul(vec![ia, ln_abs(call(Func::Sin, vec![u1]))]),
                _ => mul(vec![Term::int(-1), ia, ln_abs(call(Func::Cos, vec![u1]))]),
            })
        }
        _ => None,
    }
}

// ---------------------------------------------------------------- 1′. 対数微分の形

/// $\frac{c\,D'}{D}$（D は和）→ $c\ln|D|$（$\frac{\sin x - \cos x}{\sin x + \cos x}$・$\frac{x^3+x+1}{x^4+2x^2+4x}$。部分分数に分けない）
fn rule_log_derivative(f: &Term, x: &str, _: &mut Ctx, _: usize) -> Result<Option<Term>, Stop> {
    let fs = factors_of(f);
    let dens: Vec<usize> = (0..fs.len()).filter(|&i| matches!(&fs[i], Term::Pow(b, e) if matches!(&**b, Term::Add(_)) && **e == Term::int(-1) && has(b, x))).collect();
    if dens.len() != 1 {
        return Ok(None);
    }
    let Term::Pow(d, _) = &fs[dens[0]] else { return Ok(None) };
    let n = mul(fs.iter().enumerate().filter(|(i, _)| *i != dens[0]).map(|(_, t)| t.clone()).collect());
    if !has(&n, x) {
        return Ok(None); // 1/D は表・有理関数・置換で
    }
    let dd = super::diff::diff(d, x)?;
    if dd.is_zero() {
        return Ok(None);
    }
    let Some(c) = zero_test::ratio(&n, &dd, x) else { return Ok(None) };
    Ok(Some(mul(vec![Term::Num(c), ln_maybe_abs((**d).clone(), x)])))
}

/// $\ln|D|$。D が正と分かる（実根の無い多項式で最高次の係数が正、または `positive`）なら絶対値なし（$\ln(x^2+x+1)$）
fn ln_maybe_abs(d: Term, x: &str) -> Term {
    let pos = positive(&d)
        || poly::to_poly(&d, x).is_some_and(|p| {
            p.deg() >= 2 && num::sign(&p.lc()) > 0 && super::roots::isolate(&p, &Budget::new(200_000)).is_ok_and(|r| r.is_empty())
        });
    if pos {
        call(Func::Ln, vec![d])
    } else {
        ln_abs(d)
    }
}

// ---------------------------------------------------------------- 2. 1 次式の置換

/// $t = (ax + b)^{1/m}$: 1 次式の根号（$x\sqrt{x+1}$・$\frac{1}{1+\sqrt x}$）と、定数項のある 1 次式の 2 乗以上（$x(x+1)^5$）
fn rule_linear_root(f: &Term, x: &str, ctx: &mut Ctx, depth: usize) -> Result<Option<Term>, Stop> {
    let mut pows = Vec::new();
    collect_pows(f, x, &mut pows);
    let mut base: Option<Term> = None;
    let mut m: u64 = 1;
    for (b, e) in &pows {
        let Some(q) = e.as_rat() else { continue };
        let integer = num::as_int(q).is_some();
        let lin = linear(b, x).filter(|(a, c)| a.as_rat().is_some() && c.as_rat().is_some());
        if !integer {
            if lin.is_none() {
                return Ok(None);
            }
        } else {
            // 定数項のある 1 次式の 2 乗以上だけ
            let big = num::as_int(q).is_some_and(|k| k >= Int::from(2));
            if !(big && lin.as_ref().is_some_and(|(_, c)| !c.is_zero())) {
                continue;
            }
        }
        if base.as_ref().is_some_and(|b0| b0 != b) {
            return Ok(None);
        }
        base = Some(b.clone());
        m = lcm_u64(m, u64::try_from(q.denominator()).unwrap_or(1));
    }
    let Some(l) = base else { return Ok(None) };
    let Some((a, c)) = linear(&l, x) else { return Ok(None) };
    let wn = fresh("#l", ctx, depth);
    let w = Term::Sym(wn.clone());
    let mr = Rat::from(Int::from(m));
    // x = (t^m − c)/a、dx = m t^{m−1}/a dt
    let g = replace_base(f, &l, &w, &mr);
    let xv = mul(vec![add(vec![pow(w.clone(), Term::Num(mr.clone())), neg(c)]), inv(a.clone())]);
    let g = super::diff::subst(&g, x, &xv);
    let g = mul(vec![g, Term::Num(mr.clone()), pow(w.clone(), Term::int(m as i64 - 1)), inv(a)]);
    if has(&g, x) || poly::to_rational(&g, &wn).is_none() {
        return Ok(None);
    }
    let Some(big_g) = integrate_sub(&g, &wn, ctx, depth)? else { return Ok(None) };
    Ok(Some(tidy(&super::diff::subst(&big_g, &wn, &pow(l, Term::Num(Rat::ONE / mr))))))
}

/// 底が x を含むべき (底, 指数)
fn collect_pows(t: &Term, x: &str, out: &mut Vec<(Term, Term)>) {
    match t {
        Term::Pow(b, e) => {
            if has(b, x) {
                out.push(((**b).clone(), (**e).clone()));
            }
            collect_pows(b, x, out);
            collect_pows(e, x, out);
        }
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().for_each(|a| collect_pows(a, x, out)),
        _ => {}
    }
}

fn lcm_u64(a: u64, b: u64) -> u64 {
    fn g(a: u64, b: u64) -> u64 {
        if b == 0 { a } else { g(b, a % b) }
    }
    a / g(a, b) * b
}

// ---------------------------------------------------------------- 3. 多項式の中のべき

/// 多項式でも、$(x^2+1)^5$ のような和のべきを含むなら、展開する前に置換を試す
fn rule_structured_poly(f: &Term, x: &str, ctx: &mut Ctx, depth: usize) -> Result<Option<Term>, Stop> {
    if poly::to_poly(f, x).is_none() {
        return Ok(None);
    }
    let mut pows = Vec::new();
    collect_pows(f, x, &mut pows);
    let structured = pows.iter().any(|(b, e)| matches!(b, Term::Add(_)) && linear(b, x).is_none() && e.as_rat().and_then(num::as_int).is_some_and(|k| k >= Int::from(2)));
    if !structured {
        return Ok(None);
    }
    substitution(f, x, ctx, depth)
}

// ---------------------------------------------------------------- 4. 有理関数

fn rule_rational(f: &Term, x: &str, ctx: &mut Ctx, depth: usize) -> Result<Option<Term>, Stop> {
    match poly::to_rational(f, x) {
        Some((n, d)) => {
            if let Some(g) = rational_in_power(&n, &d, x, ctx, depth)? {
                return Ok(Some(g));
            }
            rational(&n, &d, x)
        }
        None => Ok(None),
    }
}

/// $\frac{x^{k-1}N(x^k)}{D(x^k)}$（$k \ge 2$）は $u = x^k$ の置換で次数を下げてから（$\frac{x^4}{x^{10}+16}$ の分母を次数 10 のまま因数分解しない。
/// 前は 3 秒かかった）
fn rational_in_power(n: &Poly, d: &Poly, x: &str, ctx: &mut Ctx, depth: usize) -> Result<Option<Term>, Stop> {
    if d.deg() < 1 {
        return Ok(None);
    }
    let support = |p: &Poly, shift: usize| -> Vec<usize> { p.0.iter().enumerate().filter(|(_, c)| !c.is_zero()).map(|(i, _)| i + shift).collect() };
    let gcd = |a: usize, b: usize| -> usize {
        let (mut a, mut b) = (a, b);
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    };
    let k = support(d, 0).into_iter().chain(support(n, 1)).fold(0, gcd);
    if k < 2 {
        return Ok(None);
    }
    let pick = |p: &Poly, off: usize| -> Poly { Poly::new((0..p.0.len() / k + 1).map(|j| p.0.get(j * k + off).cloned().unwrap_or(Rat::ZERO)).collect()) };
    let u = fresh("#r", ctx, depth);
    let Some(g) = rational(&pick(n, k - 1), &pick(d, 0).scale(&Rat::from(k as u64)), &u)? else { return Ok(None) };
    // 戻してから整える（$\ln\lvert u^4 + 1\rvert$ の絶対値を、外の置換で $u$ が根号になる前に外す）
    Ok(Some(tidy(&super::diff::subst(&g, &u, &pow(Term::Sym(x.into()), Term::int(k as i64))))))
}

/// 有理関数の積分（IG1。[`super::rational_int`]: 部分分数・Hermite の簡約・Rothstein–Trager と Rioboo の arctan）。
/// 答えに分母の根の和（留数を根号で書けない対数の部分）が要るものは式で書けないので、ここでは出さない（`rational_int::report` が出す）
fn rational(n: &Poly, d: &Poly, x: &str) -> Result<Option<Term>, Stop> {
    let budget = Budget::new(5_000_000);
    let r = super::rational_int::integrate_rational(n, d, x, &budget)?;
    Ok(r.sums.is_empty().then_some(r.term))
}

// ---------------------------------------------------------------- 5. 三角関数

/// 三角関数の因子 (関数, 引数, べき)。sin・cos の正の整数乗で、引数が 1 次式でなければ None
fn trig_factor(t: &Term, x: &str) -> Option<(Func, Term, i64)> {
    let (g, a, k) = match t {
        Term::Fn(g @ (Func::Sin | Func::Cos), a) if a.len() == 1 => (*g, a[0].clone(), 1),
        Term::Pow(b, e) => match (&**b, e.as_rat().and_then(num::as_int).and_then(|k| i64::try_from(&k).ok())) {
            (Term::Fn(g @ (Func::Sin | Func::Cos), a), Some(k)) if a.len() == 1 && k > 0 => (*g, a[0].clone(), k),
            _ => return None,
        },
        _ => return None,
    };
    linear(&a, x)?;
    Some((g, a, k))
}

/// 引数の違う三角関数の積（多項式 × 積も）を和に: $\sin A\cos B = \frac{\sin(A+B) + \sin(A-B)}{2}$ など。
/// 多項式が掛かっていれば、同じ引数のべき（$x\sin^2x$）も和にする
fn rule_trig_products(f: &Term, x: &str, ctx: &mut Ctx, depth: usize) -> Result<Option<Term>, Stop> {
    let mut poly_part = Vec::new();
    let mut trig = Vec::new();
    for t in factors_of(f) {
        if let Some(tf) = trig_factor(&t, x) {
            trig.push(tf);
        } else if poly::to_poly(&t, x).is_some() {
            poly_part.push(t);
        } else {
            return Ok(None);
        }
    }
    if trig.is_empty() {
        return Ok(None);
    }
    let distinct = trig.iter().any(|(_, a, _)| *a != trig[0].1);
    let p = mul(poly_part);
    let degree: i64 = trig.iter().map(|t| t.2).sum();
    let with_poly = has(&p, x) && degree >= 2;
    if !distinct && !with_poly {
        return Ok(None);
    }
    let mut items: Vec<(Func, Term)> = Vec::new();
    for (g, a, k) in &trig {
        for _ in 0..*k {
            items.push((*g, a.clone()));
        }
    }
    if items.len() > 10 {
        return Ok(None);
    }
    let lin = linearize(&items);
    let g = expand_trig(&mul(vec![p, lin]));
    if g == *f {
        return Ok(None);
    }
    integrate(&g, x, ctx, depth + 1)
}

/// sin・cos の積を、sin・cos の 1 次の和に
fn linearize(fs: &[(Func, Term)]) -> Term {
    let half = Rat::from_parts(Int::ONE, Nat::from(2u8));
    let mut acc: Vec<(Rat, Option<(Func, Term)>)> = vec![(Rat::ONE, None)];
    for (g, u) in fs {
        let mut next = Vec::new();
        for (c, item) in acc {
            match item {
                None => next.push((c, Some((*g, u.clone())))),
                Some((h, v)) => {
                    let p = add(vec![v.clone(), u.clone()]);
                    let m = add(vec![v.clone(), neg(u.clone())]);
                    let hc = c * half.clone();
                    match (h, *g) {
                        (Func::Sin, Func::Sin) => {
                            next.push((hc.clone(), Some((Func::Cos, m))));
                            next.push((-hc, Some((Func::Cos, p))));
                        }
                        (Func::Cos, Func::Cos) => {
                            next.push((hc.clone(), Some((Func::Cos, m))));
                            next.push((hc, Some((Func::Cos, p))));
                        }
                        (Func::Sin, _) => {
                            next.push((hc.clone(), Some((Func::Sin, p))));
                            next.push((hc, Some((Func::Sin, m))));
                        }
                        _ => {
                            next.push((hc.clone(), Some((Func::Sin, p))));
                            next.push((-hc, Some((Func::Sin, m))));
                        }
                    }
                }
            }
        }
        acc = next;
    }
    add(acc
        .into_iter()
        .map(|(c, it)| match it {
            None => Term::Num(c),
            Some((g, a)) => mul(vec![Term::Num(c), call(g, vec![a])]),
        })
        .collect())
}

/// $\sin^m(ax+b)\cos^n(ax+b)$（m, n は 0 以上）
fn rule_trig_powers(f: &Term, x: &str, ctx: &mut Ctx, depth: usize) -> Result<Option<Term>, Stop> {
    let fs = factors_of(f);
    let mut arg: Option<Term> = None;
    let (mut m, mut n) = (0i64, 0i64);
    for t in &fs {
        let Some((func, a, k)) = trig_factor(t, x) else { return Ok(None) };
        if arg.as_ref().is_some_and(|x0| *x0 != a) {
            return Ok(None);
        }
        arg = Some(a);
        if func == Func::Sin {
            m += k;
        } else {
            n += k;
        }
    }
    let Some(u) = arg else { return Ok(None) };
    let Some((a, _)) = linear(&u, x) else { return Ok(None) };
    if m + n < 2 {
        return Ok(None);
    }
    let wn = fresh("#w", ctx, depth);
    let w = Term::Sym(wn.clone());
    let back = |g: Term, target: Term| super::diff::subst(&g, &wn, &target);
    let ia = inv(a);
    if m % 2 == 1 {
        // sin^m cos^n = (1 − cos²)^{(m−1)/2} cos^n sin、w = cos u、dw = −a sin u dx
        let p = mul(vec![pow(add(vec![Term::one(), neg(pow(w.clone(), Term::int(2)))]), Term::int((m - 1) / 2)), pow(w.clone(), Term::int(n))]);
        let p = expand_poly(&p, &wn);
        let Some(g) = integrate(&p, &wn, ctx, depth + 1)? else { return Ok(None) };
        return Ok(Some(mul(vec![Term::int(-1), ia, back(g, call(Func::Cos, vec![u]))])));
    }
    if n % 2 == 1 {
        let p = mul(vec![pow(add(vec![Term::one(), neg(pow(w.clone(), Term::int(2)))]), Term::int((n - 1) / 2)), pow(w.clone(), Term::int(m))]);
        let p = expand_poly(&p, &wn);
        let Some(g) = integrate(&p, &wn, ctx, depth + 1)? else { return Ok(None) };
        return Ok(Some(mul(vec![ia, back(g, call(Func::Sin, vec![u]))])));
    }
    // 偶数どうし: sin² = (1 − cos 2u)/2、cos² = (1 + cos 2u)/2 を入れて展開（cos 2u のべきに戻る）
    let c2 = call(Func::Cos, vec![mul(vec![Term::int(2), u.clone()])]);
    let s2 = mul(vec![Term::rat(1, 2), add(vec![Term::one(), neg(c2.clone())])]);
    let co2 = mul(vec![Term::rat(1, 2), add(vec![Term::one(), c2])]);
    let g = mul(vec![pow(s2, Term::int(m / 2)), pow(co2, Term::int(n / 2))]);
    let g = expand_trig(&g);
    integrate(&g, x, ctx, depth + 1)
}

/// 多項式を展開した形にする
fn expand_poly(t: &Term, v: &str) -> Term {
    match poly::to_poly(t, v) {
        Some(p) => poly::from_poly(&p, v),
        None => t.clone(),
    }
}

/// 積と整数乗を展開する（文字を含む和も）
fn expand_trig(t: &Term) -> Term {
    match t {
        Term::Mul(v) => {
            let mut acc: Vec<Term> = vec![Term::one()];
            for f in v {
                let f = expand_trig(f);
                let parts = match f {
                    Term::Add(p) => p,
                    other => vec![other],
                };
                let mut next = Vec::new();
                for a in &acc {
                    for p in &parts {
                        next.push(mul(vec![a.clone(), p.clone()]));
                    }
                }
                acc = next;
                if acc.len() > 400 {
                    return t.clone();
                }
            }
            add(acc)
        }
        Term::Pow(b, e) => match e.as_rat().and_then(num::as_int).and_then(|k| u32::try_from(&k).ok()) {
            Some(k) if k <= 8 && matches!(&**b, Term::Add(_)) => expand_trig(&Term::Mul(vec![(**b).clone(); k as usize])),
            _ => t.clone(),
        },
        Term::Add(v) => add(v.iter().map(expand_trig).collect()),
        _ => t.clone(),
    }
}

/// 三角関数を含むか
fn has_trig(t: &Term) -> bool {
    match t {
        Term::Fn(Func::Sin | Func::Cos | Func::Tan | Func::Sec | Func::Csc | Func::Cot, _) => true,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().any(has_trig),
        Term::Pow(b, e) => has_trig(b) || has_trig(e),
        _ => false,
    }
}

fn has_func(t: &Term, f: Func) -> bool {
    match t {
        Term::Fn(g, v) => *g == f || v.iter().any(|a| has_func(a, f)),
        Term::Add(v) | Term::Mul(v) => v.iter().any(|a| has_func(a, f)),
        Term::Pow(b, e) => has_func(b, f) || has_func(e, f),
        _ => false,
    }
}

/// 三角関数の有理式の置換の種類
#[derive(Clone, Copy, PartialEq, Debug)]
enum TrigSub {
    /// t = cos θ（sin について奇関数）
    Cos,
    /// t = sin θ（cos について奇関数）
    Sin,
    /// t = tan θ（(sin, cos) → (−sin, −cos) で変わらない）
    Tan,
    /// t = tan(θ/2)
    Half,
}

fn rule_bioche(f: &Term, x: &str, ctx: &mut Ctx, depth: usize) -> Result<Option<Term>, Stop> {
    trig_rational(f, x, ctx, depth, false)
}

fn rule_weierstrass(f: &Term, x: &str, ctx: &mut Ctx, depth: usize) -> Result<Option<Term>, Stop> {
    trig_rational(f, x, ctx, depth, true)
}

/// $R(\sin\theta, \cos\theta)$（θ = ax + b）の置換。Bioche の規則で $t = \tan\theta$・$\cos\theta$・$\sin\theta$ を選び、
/// どれも当たらなければ（`half` のときだけ）$t = \tan\frac{\theta}{2}$
fn trig_rational(f: &Term, x: &str, ctx: &mut Ctx, depth: usize, half: bool) -> Result<Option<Term>, Stop> {
    if !has_trig(f) {
        return Ok(None);
    }
    let p = zero_test::prepare(f);
    let mut k = Kernels::new(&p, x);
    let Ok(fr) = k.conv(&p) else { return Ok(None) };
    let mut theta: Option<Term> = None;
    let (mut si, mut ci) = (None, None);
    for (i, v) in k.vars.iter().enumerate() {
        match v {
            Kernel::X => {}
            Kernel::Sin(t) | Kernel::Cos(t) => {
                if theta.get_or_insert_with(|| t.clone()) != t {
                    return Ok(None);
                }
                if matches!(v, Kernel::Sin(_)) {
                    si = Some(i);
                } else {
                    ci = Some(i);
                }
            }
            _ => return Ok(None),
        }
    }
    let (Some(th), Some(si), Some(ci)) = (theta, si, ci) else { return Ok(None) };
    let (n, d) = (&fr.num, &fr.den);
    if n.deg_in(0) > 0 || d.deg_in(0) > 0 {
        return Ok(None);
    }
    let Some((a, _)) = linear(&th, x) else { return Ok(None) };
    // 対称性: R(−s, c) = −R など（分子と分母の多項式で: N(−s)D(s) = −N(s)D(−s)）
    let sym = |flip: &dyn Fn(&MPoly) -> MPoly, sign: i32| -> bool {
        let (Ok(l), Ok(r)) = (flip(n).mul(d), n.mul(&flip(d))) else { return false };
        let r = if sign < 0 { r.neg() } else { r };
        l.sub(&r).is_ok_and(|z| z.is_zero())
    };
    let odd_s = sym(&|p: &MPoly| p.flip(si), -1);
    let odd_c = sym(&|p: &MPoly| p.flip(ci), -1);
    let inv_tan = sym(&|p: &MPoly| p.flip(si).flip(ci), 1);
    // 当たる置換を全部試し、書き出した形のいちばん短いものを選ぶ（$\int\cot^3x$ は $t = \sin x$、$\int\frac{dx}{\sin x\cos x}$ は $t = \tan x$）
    let kinds: Vec<TrigSub> = if half {
        if odd_s || odd_c || inv_tan {
            return Ok(None); // Bioche の規則で済む（前の規則で試した）
        }
        vec![TrigSub::Half]
    } else {
        [(odd_s, TrigSub::Cos), (odd_c, TrigSub::Sin), (inv_tan, TrigSub::Tan)].into_iter().filter(|(ok, _)| *ok).map(|(_, k)| k).collect()
    };
    if kinds.is_empty() || ctx.subs >= MAX_SUBS {
        return Ok(None);
    }
    let _ = depth;
    let style = super::latex::Style { decimal: false, input: false };
    let mut best: Option<(usize, Term)> = None;
    for kind in kinds {
        let Some((un, ud)) = trig_to_univariate(n, d, si, ci, kind) else { continue };
        let w = "#t";
        let Some(g) = rational(&un, &ud, w)? else { continue };
        let g = match kind {
            TrigSub::Sin => trig_rational_part(&g, w, &call(Func::Cos, vec![th.clone()])),
            TrigSub::Cos => trig_rational_part(&g, w, &call(Func::Sin, vec![th.clone()])),
            _ => trig_rational_part(&g, w, &Term::one()),
        };
        let back = match kind {
            TrigSub::Cos => call(Func::Cos, vec![th.clone()]),
            TrigSub::Sin => call(Func::Sin, vec![th.clone()]),
            TrigSub::Tan => call(Func::Tan, vec![th.clone()]),
            TrigSub::Half => call(Func::Tan, vec![mul(vec![Term::rat(1, 2), th.clone()])]),
        };
        let g = super::diff::subst(&g, w, &back);
        let g = mul(vec![inv(a.clone()), g]);
        let g = trig_logs(&tidy(&g), &th, kind);
        let len = super::latex::to_latex(&g, &style).len();
        if best.as_ref().map_or(true, |(l, _)| len < *l) {
            best = Some((len, g));
        }
    }
    Ok(best.map(|(_, g)| g))
}

/// 置換 t = sin θ・cos θ・tan θ の答え（t の式）の分数の項を整える:
/// - 分母が $t$ のべきだけなら、$t$ の負のべきの和に分ける（$\frac{1}{5\cos^5x} - \frac{1}{3\cos^3x}$。1 つの分数にしない）
/// - 分母が $(t^2 - 1)^k$ だけなら（t = sin・cos のとき）、分子を $1 - t^2$ の何乗かで割り、もう一方の関数 `other` の偶数乗の分母に:
///   $-\frac{t}{2(t^2-1)} = \frac{\sin\theta}{2\cos^2\theta}$（$\int\frac{dx}{\cos^3x}$）、$\frac{\sin x}{4\cos^4x} + \frac{3\sin x}{8\cos^2x}$（$\int\frac{dx}{\cos^5x}$）
/// - ほかはそのまま。`other` が 1 なら（t = tan）2 つ目はしない
fn trig_rational_part(g: &Term, w: &str, other: &Term) -> Term {
    let parts: Vec<Term> = match g {
        Term::Add(v) => v.clone(),
        o => vec![o.clone()],
    };
    let (fr, rest): (Vec<Term>, Vec<Term>) = parts.into_iter().partition(|p| poly::to_rational(p, w).is_some_and(|(_, d)| d.deg() > 0));
    if fr.is_empty() {
        return g.clone();
    }
    let Some((n, d)) = poly::to_rational(&add(fr), w) else { return g.clone() };
    let gg = poly::gcd(&n, &d);
    let (n, d) = (n.divrem(&gg).0, d.divrem(&gg).0);
    let t = Term::Sym(w.into());
    let mut out = rest;
    // 分母が c t^k
    let k = d.deg();
    if k > 0 && (0..k as usize).all(|i| d.0[i].is_zero()) {
        let c = d.lc();
        for (i, a) in n.0.iter().enumerate() {
            if !a.is_zero() {
                out.push(mul(vec![Term::Num(a.clone() / c.clone()), pow(t.clone(), Term::int(i as i64 - k))]));
            }
        }
        return add(out);
    }
    if other.is_one() {
        return g.clone();
    }
    // 分母が c (t² − 1)^k = c (−1)^k (1 − t²)^k
    let q = Poly::new(vec![Rat::ONE, Rat::ZERO, Rat::from(Int::from(-1))]);
    let mut d2 = d.clone();
    let mut k = 0i64;
    while d2.deg() >= 2 {
        let (qq, r) = d2.divrem(&q);
        if !r.is_zero() {
            break;
        }
        d2 = qq;
        k += 1;
    }
    if k == 0 || d2.deg() > 0 {
        return g.clone();
    }
    // n / (c (1 − t²)^k)。n を 1 − t² の何乗かの和 Σ a_j (1 − t²)^j（a_j は 1 次以下）に分ける
    let c = d2.lc();
    let mut rem = n.scale(&(Rat::ONE / c));
    let mut j = 0i64;
    while !rem.is_zero() {
        let (qq, r) = rem.divrem(&q);
        if !r.is_zero() {
            out.push(mul(vec![poly::from_poly(&r, w), pow(other.clone(), Term::int(2 * (j - k)))]));
        }
        rem = qq;
        j += 1;
    }
    add(out)
}

/// R(s, c) = N/D と置換の種類から、t の有理関数（dθ/dt も掛けた形）
fn trig_to_univariate(n: &MPoly, d: &MPoly, si: usize, ci: usize, kind: TrigSub) -> Option<(Poly, Poly)> {
    // sin⁶θ cos^{10⁹}θ を開くと、10⁹ 次の多項式を項ごとに書き出すことになる（時間もメモリも足りない）。開かずに、ほかの道へ
    const LONGEST: u32 = 4096;
    if n.t.keys().chain(d.t.keys()).any(|e| e[si].saturating_add(e[ci]) > LONGEST) {
        return None;
    }
    let t = Poly::x();
    let one = Poly::constant(Rat::ONE);
    let one_minus_t2 = one.sub(&t.mul(&t));
    let one_plus_t2 = one.add(&t.mul(&t));
    let (nn, dd) = match kind {
        TrigSub::Cos | TrigSub::Sin => {
            // t = cos: R ds… R/s は s について偶関数。N(s)D(−s)/s と D(s)D(−s) は s² だけ
            let (odd, other) = if kind == TrigSub::Cos { (si, ci) } else { (ci, si) };
            let dflip = d.flip(odd);
            let num = n.mul(&dflip).ok()?.div_var(odd)?;
            let den = d.mul(&dflip).ok()?;
            let f = |j: usize, k: u32| -> Option<(Poly, Poly)> {
                if j == odd {
                    (k % 2 == 0).then(|| (one_minus_t2.pow(k / 2), one.clone()))
                } else if j == other {
                    Some((t.pow(k), one.clone()))
                } else {
                    None
                }
            };
            let (a, b) = num.to_univariate(&f)?;
            let (c, e) = den.to_univariate(&f)?;
            // t = cos θ: dθ = −dt/sin θ（R/s を −1 倍）。t = sin θ: dθ = dt/cos θ
            let sign = if kind == TrigSub::Cos { Rat::from(Int::from(-1)) } else { Rat::ONE };
            (a.mul(&e).scale(&sign), b.mul(&c))
        }
        TrigSub::Tan => {
            // s = t c。項 s^i c^j（i + j は偶数 2m）は t^i / (1 + t²)^m。dθ = dt/(1 + t²)
            let dflip = d.flip(si).flip(ci);
            let num = n.mul(&dflip).ok()?;
            let den = d.mul(&dflip).ok()?;
            let conv = |p: &MPoly| -> Option<(Poly, u32)> {
                let mut top = 0;
                for e in p.t.keys() {
                    let (i, j) = (e[si], e[ci]);
                    if (i + j) % 2 != 0 || e.iter().enumerate().any(|(k, v)| *v > 0 && k != si && k != ci) {
                        return None;
                    }
                    top = top.max((i + j) / 2);
                }
                let mut acc = Poly::zero();
                for (e, c) in &p.t {
                    let m = (e[si] + e[ci]) / 2;
                    acc = acc.add(&t.pow(e[si]).mul(&one_plus_t2.pow(top - m)).scale(c));
                }
                Some((acc, top))
            };
            let (a, ma) = conv(&num)?;
            let (c, mc) = conv(&den)?;
            // (a / (1+t²)^ma) / (c / (1+t²)^mc) / (1 + t²)
            let (mut nn, mut dd) = (a, c.mul(&one_plus_t2));
            if mc >= ma {
                nn = nn.mul(&one_plus_t2.pow(mc - ma));
            } else {
                dd = dd.mul(&one_plus_t2.pow(ma - mc));
            }
            (nn, dd)
        }
        TrigSub::Half => {
            // s = 2t/(1+t²)、c = (1−t²)/(1+t²)、dθ = 2dt/(1+t²)
            let conv = |p: &MPoly| -> Option<(Poly, u32)> {
                let mut top = 0;
                for e in p.t.keys() {
                    if e.iter().enumerate().any(|(k, v)| *v > 0 && k != si && k != ci) {
                        return None;
                    }
                    top = top.max(e[si] + e[ci]);
                }
                let two_t = t.scale(&Rat::from(Int::from(2)));
                let mut acc = Poly::zero();
                for (e, c) in &p.t {
                    acc = acc.add(&two_t.pow(e[si]).mul(&one_minus_t2.pow(e[ci])).mul(&one_plus_t2.pow(top - e[si] - e[ci])).scale(c));
                }
                Some((acc, top))
            };
            let (a, ma) = conv(n)?;
            let (c, mc) = conv(d)?;
            let (mut nn, mut dd) = (a.scale(&Rat::from(Int::from(2))), c.mul(&one_plus_t2));
            if mc >= ma {
                nn = nn.mul(&one_plus_t2.pow(mc - ma));
            } else {
                dd = dd.mul(&one_plus_t2.pow(ma - mc));
            }
            (nn, dd)
        }
    };
    if dd.is_zero() {
        return None;
    }
    Some((nn, dd))
}

/// 置換 t = sin θ・cos θ の答えの対数の組を、教科書の形に:
/// $c_1\ln|1 + \sin\theta| + c_2\ln|\sin\theta - 1| = (c_1 + c_2)\ln|\cos\theta| + (c_1 - c_2)\ln\left|\frac{1}{\cos\theta} + \tan\theta\right|$、
/// $c_1\ln|\cos\theta + 1| + c_2\ln|\cos\theta - 1| = (c_1 + c_2)\ln|\sin\theta| + (c_2 - c_1)\ln\left|\tan\frac{\theta}{2}\right|$
fn trig_logs(t: &Term, th: &Term, kind: TrigSub) -> Term {
    let g = match kind {
        TrigSub::Sin => Func::Sin,
        TrigSub::Cos => Func::Cos,
        _ => return t.clone(),
    };
    let Term::Add(v) = t else { return t.clone() };
    let k = call(g, vec![th.clone()]);
    let plus = ln_abs(add(vec![k.clone(), Term::one()]));
    let minus = ln_abs(add(vec![k.clone(), Term::int(-1)]));
    let (mut c1, mut c2) = (None, None);
    let mut rest = Vec::new();
    for term in v {
        let (c, r) = split_coeff(term);
        if r == plus && c1.is_none() {
            c1 = Some(c);
        } else if r == minus && c2.is_none() {
            c2 = Some(c);
        } else {
            rest.push(term.clone());
        }
    }
    let (Some(c1), Some(c2)) = (c1, c2) else { return t.clone() };
    let (sum, diff) = (c1.clone() + c2.clone(), c1 - c2);
    match kind {
        TrigSub::Sin => {
            rest.push(mul(vec![Term::Num(sum), ln_abs(call(Func::Cos, vec![th.clone()]))]));
            rest.push(mul(vec![Term::Num(diff), ln_abs(add(vec![inv(call(Func::Cos, vec![th.clone()])), call(Func::Tan, vec![th.clone()])]))]));
        }
        _ => {
            rest.push(mul(vec![Term::Num(sum), ln_abs(call(Func::Sin, vec![th.clone()]))]));
            rest.push(mul(vec![Term::Num(-diff), ln_abs(call(Func::Tan, vec![mul(vec![Term::rat(1, 2), th.clone()])]))]));
        }
    }
    add(rest)
}

// ---------------------------------------------------------------- 6. 根号の型

fn rule_radicals(f: &Term, x: &str, _: &mut Ctx, _: usize) -> Result<Option<Term>, Stop> {
    Ok(radicals(f, x))
}

/// 根号の型（x の 2 次式の平方根）
fn radicals(f: &Term, x: &str) -> Option<Term> {
    let xs = Term::Sym(x.into());
    let (base, e) = match f {
        Term::Pow(b, e) => ((**b).clone(), e.as_rat()?.clone()),
        _ => return None,
    };
    let half = Rat::from_parts(Int::ONE, Nat::from(2u8));
    let p = poly::to_poly(&base, x)?;
    if p.deg() != 2 || !p.0[1].is_zero() {
        return None;
    }
    let (c, s) = (p.0[0].clone(), p.0[2].clone());
    if s == -Rat::ONE && num::sign(&c) > 0 {
        let a = sqrt(Term::Num(c.clone()));
        let asin = call(Func::Asin, vec![mul(vec![xs.clone(), inv(a)])]);
        if e == half {
            // √(a² − x²) → (x √(a² − x²) + a² arcsin(x/a)) / 2
            return Some(mul(vec![Term::rat(1, 2), add(vec![mul(vec![xs, f.clone()]), mul(vec![Term::Num(c), asin])])]));
        }
        if e == -half.clone() {
            return Some(asin);
        }
    }
    if s == Rat::ONE && !c.is_zero() {
        let l = if num::sign(&c) > 0 { call(Func::Ln, vec![add(vec![xs.clone(), sqrt(base.clone())])]) } else { ln_abs(add(vec![xs.clone(), sqrt(base.clone())])) };
        if e == -half.clone() {
            return Some(l);
        }
        if e == half {
            return Some(mul(vec![Term::rat(1, 2), add(vec![mul(vec![xs, f.clone()]), mul(vec![Term::Num(c), l])])]));
        }
    }
    None
}

// ---------------------------------------------------------------- 7. 置換

fn rule_substitution(f: &Term, x: &str, ctx: &mut Ctx, depth: usize) -> Result<Option<Term>, Stop> {
    substitution(f, x, ctx, depth)
}

/// 中身 u の逆: x を t で書く（$u = \ln(ax+b)$ なら $x = \frac{e^t - b}{a}$ など）
fn inverse(u: &Term, x: &str, w: &Term) -> Option<Term> {
    let back = |v: Term, l: &Term| -> Option<Term> {
        let (a, c) = linear(l, x)?;
        Some(mul(vec![add(vec![v, neg(c)]), inv(a)]))
    };
    match u {
        Term::Fn(Func::Ln, a) if a.len() == 1 => back(pow(Term::Atom(Atom::E), w.clone()), &a[0]),
        Term::Pow(b, e) if **b == Term::Atom(Atom::E) => back(call(Func::Ln, vec![w.clone()]), e),
        Term::Pow(b, e) if e.as_rat().is_some_and(|q| *q.numerator() == Int::ONE) => {
            let q = e.as_rat()?;
            back(pow(w.clone(), Term::Num(Rat::ONE / q.clone())), b)
        }
        _ => {
            // u = ax^k + c なら x = ((t − c)/a)^{1/k}（偶数乗の x^{2j} が (t − c)/a の式になる: x³/∛(x²+1)）
            let p = poly::to_poly(u, x)?;
            let k = p.deg();
            if k < 2 || (1..k as usize).any(|i| !p.0[i].is_zero()) {
                return None;
            }
            let base = mul(vec![add(vec![w.clone(), Term::Num(-p.0[0].clone())]), Term::Num(Rat::ONE / p.lc())]);
            Some(pow(base, Term::rat(1, k as u64)))
            // 呼ぶ側で、根号が残れば捨てる（偶数乗の逆は x の符号を失う: x = √t は x < 0 で違う）
        }
    }
}

/// 中身 u が $\sin\theta$・$\cos\theta$ の式のとき、q の中のもう一方の関数の偶数乗を $1 - (\cdot)^2$ で、2 倍角を倍角の公式で書き直す
/// （$\sin^3x\sqrt{\cos x}$ の $u = \cos x$、$\frac{\sin 2x}{\sqrt{9 - \cos^4x}}$、$e^{\sin x}\sin 2x$）
fn trig_in_terms_of(q: &Term, u: &Term) -> Option<Term> {
    fn kernel(u: &Term) -> Option<(Func, Term)> {
        match u {
            Term::Fn(g @ (Func::Sin | Func::Cos), a) if a.len() == 1 => Some((*g, a[0].clone())),
            Term::Pow(b, e) if e.as_rat().is_some() => kernel(b),
            Term::Mul(v) => v.iter().find_map(kernel),
            Term::Add(v) => v.iter().find_map(kernel),
            _ => None,
        }
    }
    let (g, th) = kernel(u)?;
    let other = if g == Func::Sin { Func::Cos } else { Func::Sin };
    let gth = call(g, vec![th.clone()]);
    let one_minus = add(vec![Term::one(), neg(pow(gth.clone(), Term::int(2)))]);
    let double = mul(vec![Term::int(2), th.clone()]);
    fn rw(t: &Term, g: Func, other: Func, th: &Term, double: &Term, gth: &Term, one_minus: &Term) -> Term {
        let r = |a: &Term| rw(a, g, other, th, double, gth, one_minus);
        match t {
            Term::Add(v) => add(v.iter().map(r).collect()),
            Term::Mul(v) => mul(v.iter().map(r).collect()),
            Term::Pow(b, e) => {
                if let (Term::Fn(f, a), Some(k)) = (&**b, e.as_rat().and_then(num::as_int).and_then(|k| i64::try_from(&k).ok())) {
                    if *f == other && a.len() == 1 && a[0] == *th && k % 2 == 0 {
                        return pow(one_minus.clone(), Term::int(k / 2));
                    }
                }
                pow(r(b), r(e))
            }
            Term::Fn(Func::Sin, a) if a.len() == 1 && a[0] == *double => mul(vec![Term::int(2), call(Func::Sin, vec![th.clone()]), call(Func::Cos, vec![th.clone()])]),
            Term::Fn(Func::Cos, a) if a.len() == 1 && a[0] == *double => {
                if g == Func::Cos {
                    add(vec![mul(vec![Term::int(2), pow(gth.clone(), Term::int(2))]), Term::int(-1)])
                } else {
                    add(vec![Term::one(), mul(vec![Term::int(-2), pow(gth.clone(), Term::int(2))])])
                }
            }
            Term::Fn(f, a) => call(*f, a.iter().map(r).collect()),
            _ => t.clone(),
        }
    }
    let out = rw(q, g, other, &th, &double, &gth, &one_minus);
    (out != *q).then_some(out)
}

/// x = B^{1/k}（多項式の中身の逆）を入れた式に、B の分数乗が残るか（x の奇数乗が残った: x = √t は x < 0 で違うので使わない）
fn root_of_inverse(t: &Term, xv: &Term) -> bool {
    let Term::Pow(base, _) = xv else { return false };
    fn find(t: &Term, base: &Term) -> bool {
        match t {
            Term::Pow(b, e) => (**b == *base && e.as_rat().is_some_and(|q| num::as_int(q).is_none())) || find(b, base) || find(e, base),
            Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().any(|a| find(a, base)),
            _ => false,
        }
    }
    find(t, base)
}

/// $\tan u = \frac{\sin u}{\cos u}$
fn tan_to_sin_cos(t: &Term) -> Term {
    match t {
        Term::Add(v) => add(v.iter().map(tan_to_sin_cos).collect()),
        Term::Mul(v) => mul(v.iter().map(tan_to_sin_cos).collect()),
        Term::Pow(b, e) => pow(tan_to_sin_cos(b), tan_to_sin_cos(e)),
        Term::Fn(Func::Tan, a) if a.len() == 1 => {
            let u = tan_to_sin_cos(&a[0]);
            mul(vec![call(Func::Sin, vec![u.clone()]), inv(call(Func::Cos, vec![u]))])
        }
        Term::Fn(f, a) => call(*f, a.iter().map(tan_to_sin_cos).collect()),
        _ => t.clone(),
    }
}

/// 置換: 中身 u の候補ごとに、f / u′ を u だけの式にできるか（x が残れば u の逆で書き直す）
fn substitution(f: &Term, x: &str, ctx: &mut Ctx, depth: usize) -> Result<Option<Term>, Stop> {
    if ctx.subs >= MAX_SUBS {
        return Ok(None);
    }
    let mut cands = Vec::new();
    inner_candidates(f, x, &mut cands);
    let mut seen: Vec<Term> = Vec::new();
    let wn = fresh("#u", ctx, depth);
    let w = Term::Sym(wn.clone());
    for u in cands {
        if seen.contains(&u) {
            continue;
        }
        seen.push(u.clone());
        if linear(&u, x).is_some() {
            continue; // 1 次式の中身は表で済む
        }
        let du = super::diff::diff(&u, x)?;
        if du.is_zero() {
            continue;
        }
        let q = div(f.clone(), du.clone());
        // 試す形: そのまま → 三角関数の書き直し（sin² = 1 − cos²・2 倍角）→ 微分の tan を sin/cos に（$\frac{\ln\tan x}{\sin x\cos x}$）
        let mut tries = vec![q.clone()];
        if let Some(alt) = trig_in_terms_of(&q, &u) {
            tries.push(alt);
        }
        if has_func(&du, Func::Tan) {
            tries.push(div(f.clone(), tan_to_sin_cos(&du)));
        }
        let mut found = None;
        for q in tries {
            let mut r = replace(&q, &u, &w);
            if has(&r, x) {
                let Some(xv) = inverse(&u, x, &w) else { continue };
                r = tidy(&super::diff::subst(&r, x, &xv));
                if has(&r, x) || (poly::to_poly(&u, x).is_some() && root_of_inverse(&r, &xv)) {
                    continue;
                }
            }
            found = Some(r);
            break;
        }
        let Some(r) = found else { continue };
        if let Some(g) = integrate_sub(&r, &wn, ctx, depth)? {
            return Ok(Some(tidy(&super::diff::subst(&g, &wn, &u))));
        }
    }
    Ok(None)
}

// ---------------------------------------------------------------- 8. 2 次式の根号

/// 有理数の連立 1 次方程式（解が無ければ None。解が多ければ自由な変数を 0 にした 1 つ）
fn solve_linear(mut a: Vec<Vec<Rat>>, mut b: Vec<Rat>) -> Option<Vec<Rat>> {
    let rows = a.len();
    let cols = a.first().map_or(0, |r| r.len());
    let mut pivots = Vec::new();
    let mut r = 0;
    for c in 0..cols {
        let Some(p) = (r..rows).find(|&i| !a[i][c].is_zero()) else { continue };
        a.swap(r, p);
        b.swap(r, p);
        let inv_p = Rat::ONE / a[r][c].clone();
        for j in c..cols {
            a[r][j] = a[r][j].clone() * &inv_p;
        }
        b[r] = b[r].clone() * &inv_p;
        for i in 0..rows {
            if i != r && !a[i][c].is_zero() {
                let m = a[i][c].clone();
                for j in c..cols {
                    let v = a[r][j].clone() * &m;
                    a[i][j] -= v;
                }
                let v = b[r].clone() * &m;
                b[i] -= v;
            }
        }
        pivots.push(c);
        r += 1;
        if r == rows {
            break;
        }
    }
    if (r..rows).any(|i| !b[i].is_zero()) {
        return None;
    }
    let mut out = vec![Rat::ZERO; cols];
    for (i, c) in pivots.iter().enumerate() {
        out[*c] = b[i].clone();
    }
    Some(out)
}

/// p(q(x))
fn compose(p: &Poly, q: &Poly) -> Poly {
    let mut acc = Poly::zero();
    for c in p.0.iter().rev() {
        acc = acc.mul(q).add(&Poly::constant(c.clone()));
    }
    acc
}

/// 未知数ごとの多項式（寄与）と右辺から、係数の方程式を解く
fn solve_poly_identity(contrib: &[Poly], rhs: &Poly) -> Option<Vec<Rat>> {
    let top = contrib.iter().map(|p| p.deg()).chain(std::iter::once(rhs.deg())).max().unwrap_or(0).max(0) as usize;
    let coef = |p: &Poly, k: usize| p.0.get(k).cloned().unwrap_or(Rat::ZERO);
    let a: Vec<Vec<Rat>> = (0..=top).map(|k| contrib.iter().map(|p| coef(p, k)).collect()).collect();
    let b: Vec<Rat> = (0..=top).map(|k| coef(rhs, k)).collect();
    solve_linear(a, b)
}

/// $\int\frac{dx}{\sqrt{Q}}$（Q = ax² + bx + c。根号の項 `sq` は √Q）
fn inv_sqrt_integral(q: &Poly, sq: &Term, x: &str) -> Option<Term> {
    let (c, b, a) = (q.0[0].clone(), q.0[1].clone(), q.0[2].clone());
    let disc = b.clone() * &b - Rat::from(Int::from(4)) * &a * &c;
    let xs = Term::Sym(x.into());
    if num::sign(&a) < 0 {
        if num::sign(&disc) <= 0 {
            return None;
        }
        // arcsin((−2a x − b)/√D) / √(−a)
        let arg = mul(vec![add(vec![mul(vec![Term::Num(Rat::from(Int::from(-2)) * &a), xs]), Term::Num(-b)]), inv(sqrt(Term::Num(disc)))]);
        return Some(mul(vec![inv(sqrt(Term::Num(-a))), call(Func::Asin, vec![arg])]));
    }
    // ln|√a x + b/(2√a) + √Q| / √a（Q に実根が無ければ中身は正）
    let ra = sqrt(Term::Num(a.clone()));
    let inner = add(vec![mul(vec![ra.clone(), xs]), mul(vec![Term::Num(b * Rat::from_parts(Int::ONE, Nat::from(2u8))), inv(ra.clone())]), sq.clone()]);
    let l = if num::sign(&disc) < 0 { call(Func::Ln, vec![inner]) } else { ln_abs(inner) };
    Some(mul(vec![inv(ra), l]))
}

/// $\int\frac{dx}{(x - \alpha)\sqrt{Q}}$（`qy` は Q(y + α) の y の多項式、y = x − α）
fn inv_linear_sqrt_integral(qy: &Poly, y: &Term, sq: &Term) -> Option<Term> {
    let (c, b) = (qy.0[0].clone(), qy.0.get(1).cloned().unwrap_or(Rat::ZERO));
    if c.is_zero() {
        // −2√Q/(b y)
        if b.is_zero() {
            return None;
        }
        return Some(mul(vec![Term::Num(Rat::from(Int::from(-2)) / b), sq.clone(), inv(y.clone())]));
    }
    if num::sign(&c) > 0 {
        let rc = sqrt(Term::Num(c.clone()));
        if b.is_zero() {
            // (1/(2√c)) ln|(√Q − √c)/(√Q + √c)|
            let r = mul(vec![add(vec![sq.clone(), neg(rc.clone())]), inv(add(vec![sq.clone(), rc.clone()]))]);
            return Some(mul(vec![Term::rat(1, 2), inv(rc), ln_abs(r)]));
        }
        // −(1/√c) ln|(2c + b y + 2√c √Q)/y|
        let top = add(vec![Term::Num(Rat::from(Int::from(2)) * &c), mul(vec![Term::Num(b), y.clone()]), mul(vec![Term::int(2), rc.clone(), sq.clone()])]);
        return Some(neg(mul(vec![inv(rc), ln_abs(mul(vec![top, inv(y.clone())]))])));
    }
    let rc = sqrt(Term::Num(-c.clone()));
    if b.is_zero() {
        // (1/√−c) arctan(√Q/√−c)
        return Some(mul(vec![inv(rc.clone()), call(Func::Atan, vec![mul(vec![sq.clone(), inv(rc)])])]));
    }
    // (1/√−c) arctan((b y + 2c)/(2√−c √Q))
    let top = add(vec![mul(vec![Term::Num(b), y.clone()]), Term::Num(Rat::from(Int::from(2)) * &c)]);
    Some(mul(vec![inv(rc.clone()), call(Func::Atan, vec![mul(vec![top, inv(mul(vec![Term::int(2), rc, sq.clone()]))])])]))
}

/// 2 次式の根号の未定係数法: $f = R(x)Q^{k}$（R は多項式か $\frac{P(x)}{(x-\alpha)^m}$、k は半整数）
fn rule_quadratic_root(f: &Term, x: &str, _: &mut Ctx, _: usize) -> Result<Option<Term>, Stop> {
    Ok(quadratic_root(f, x))
}

fn quadratic_root(f: &Term, x: &str) -> Option<Term> {
    // 根号の因子と、残り（有理関数）
    let mut rad: Option<(Term, Rat)> = None;
    let mut rest = Vec::new();
    for t in factors_of(f) {
        match &t {
            Term::Pow(b, e) if has(b, x) && e.as_rat().is_some_and(|q| *q.denominator() == Nat::from(2u8)) => {
                if rad.is_some() {
                    return None;
                }
                rad = Some(((**b).clone(), e.as_rat().unwrap().clone()));
            }
            _ => rest.push(t),
        }
    }
    let (qt, k) = rad?;
    let q = poly::to_poly(&qt, x)?;
    if q.deg() != 2 {
        return None;
    }
    let (pn, pd) = poly::to_rational(&mul(rest), x)?;
    let sq = sqrt(qt.clone());
    let xs = Term::Sym(x.into());
    let half = Rat::from_parts(Int::ONE, Nat::from(2u8));
    let dq = q.deriv();
    if pd.deg() == 0 {
        let p = pn.scale(&(Rat::ONE / pd.0[0].clone()));
        // k ≥ −1/2: P̃ = P Q^{k+1/2} = R′Q + ½RQ′ + λ。k ≤ −3/2: P = R′Q + (k+1)RQ′ + λQ^{n}（n = −k − 1/2）
        let (target, kk, n) = if num::sign(&(k.clone() + &half)) >= 0 {
            let j = num::as_int(&(k.clone() + &half))?;
            (p.mul(&q.pow(u32::try_from(&j).ok()?)), -half.clone(), 0u32)
        } else {
            let n = num::as_int(&(-k.clone() - &half))?;
            (p.clone(), k.clone(), u32::try_from(&n).ok()?)
        };
        // R の次数の上限（k ≤ −3/2 では R′Q − (n − ½)RQ′ の次数が下がるので 2n 足す: ∫Q^{−5/2} の R は 3 次）
        let m = (target.deg().max(0) as usize) + 1 + 2 * n as usize;
        let mut contrib = Vec::new();
        for j in 0..=m {
            // x^j の寄与: j x^{j−1} Q + (k+1) x^j Q′
            let xj = Poly::x().pow(j as u32);
            let dxj = if j == 0 { Poly::zero() } else { Poly::x().pow(j as u32 - 1).scale(&Rat::from(Int::from(j as i64))) };
            contrib.push(dxj.mul(&q).add(&xj.mul(&dq).scale(&(kk.clone() + Rat::ONE))));
        }
        contrib.push(q.pow(n));
        let sol = solve_poly_identity(&contrib, &target)?;
        let r = Poly::new(sol[..=m].to_vec());
        let lambda = sol[m + 1].clone();
        let mut parts = vec![mul(vec![poly::from_poly(&r, x), pow(qt.clone(), Term::Num(kk + Rat::ONE))])];
        if !lambda.is_zero() {
            parts.push(mul(vec![Term::Num(lambda), inv_sqrt_integral(&q, &sq, x)?]));
        }
        return Some(add(parts));
    }
    // 分母 c (x − α)^m: k = ±1/2 だけ
    if k != half && k != -half.clone() {
        return None;
    }
    let sf = poly::squarefree(&pd);
    if sf.len() != 1 || sf[0].0.deg() != 1 {
        return None;
    }
    let (lin, m) = (&sf[0].0, sf[0].1 as i64);
    let alpha = -lin.0[0].clone() / lin.0[1].clone();
    // P̃ = P Q^{k+1/2} / lc(D)、y = x − α でずらす
    let ptil = if k == half { pn.mul(&q) } else { pn.clone() };
    let ptil = ptil.scale(&(Rat::ONE / pd.lc()));
    let shift = Poly::new(vec![alpha.clone(), Rat::ONE]);
    let py = compose(&ptil, &shift);
    let qy = compose(&q, &shift);
    let dqy = qy.deriv();
    let top = (py.deg().max(0) as usize) + 1;
    let mut contrib = Vec::new();
    for j in 0..=top {
        // S の y^j の寄与: (j + 1 − m) y^j Q + ½ y^{j+1} Q′
        let yj = Poly::x().pow(j as u32);
        contrib.push(yj.mul(&qy).scale(&Rat::from(Int::from(j as i64 + 1 - m))).add(&Poly::x().pow(j as u32 + 1).mul(&dqy).scale(&half)));
    }
    contrib.push(Poly::x().pow(m as u32));
    contrib.push(Poly::x().pow(m as u32 - 1));
    let sol = solve_poly_identity(&contrib, &py)?;
    let s = Poly::new(sol[..=top].to_vec());
    let (lambda, mu) = (sol[top + 1].clone(), sol[top + 2].clone());
    let y = add(vec![xs, Term::Num(-alpha.clone())]);
    let back = Poly::new(vec![-alpha, Rat::ONE]);
    let s_x = compose(&s, &back);
    let mut parts = vec![mul(vec![poly::from_poly(&s_x, x), pow(y.clone(), Term::int(1 - m)), sq.clone()])];
    if !lambda.is_zero() {
        parts.push(mul(vec![Term::Num(lambda), inv_sqrt_integral(&q, &sq, x)?]));
    }
    if !mu.is_zero() {
        parts.push(mul(vec![Term::Num(mu), inv_linear_sqrt_integral(&qy, &y, &sq)?]));
    }
    Some(add(parts))
}

// ---------------------------------------------------------------- 10. 指数関数の有理式

/// $e^{ax + c}$ を $e^c t^{a/h}$ に（x の残る指数があれば None）
fn replace_exps(t: &Term, x: &str, h: &Rat, w: &Term) -> Option<Term> {
    Some(match t {
        Term::Pow(b, e) if **b == Term::Atom(Atom::E) && has(e, x) => {
            let (a, c, r) = split_linear(e, x);
            if !r.is_zero() {
                return None;
            }
            mul(vec![pow(Term::Atom(Atom::E), c), pow(w.clone(), Term::Num(a / h.clone()))])
        }
        Term::Add(v) => add(v.iter().map(|y| replace_exps(y, x, h, w)).collect::<Option<_>>()?),
        Term::Mul(v) => mul(v.iter().map(|y| replace_exps(y, x, h, w)).collect::<Option<_>>()?),
        Term::Pow(b, e) => pow(replace_exps(b, x, h, w)?, replace_exps(e, x, h, w)?),
        Term::Fn(f, a) => call(*f, a.iter().map(|y| replace_exps(y, x, h, w)).collect::<Option<_>>()?),
        _ => t.clone(),
    })
}

fn exp_steps(t: &Term, x: &str, h: &mut Rat) {
    match t {
        Term::Pow(b, e) => {
            if **b == Term::Atom(Atom::E) && has(e, x) {
                let (a, _, _) = split_linear(e, x);
                if !a.is_zero() {
                    *h = if h.is_zero() { a.abs() } else { rat_gcd(h, &a) };
                }
            }
            exp_steps(b, x, h);
            exp_steps(e, x, h);
        }
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().for_each(|a| exp_steps(a, x, h)),
        _ => {}
    }
}

fn rat_gcd(a: &Rat, b: &Rat) -> Rat {
    let n = num::gcd(&Int::from(a.numerator().clone()), &Int::from(b.numerator().clone()));
    let d = num::lcm(&Int::from(a.denominator().clone()), &Int::from(b.denominator().clone()));
    Rat::from_parts_signed(n, d)
}

/// 指数関数 $e^{ax}$ の有理式（根号も）: $t = e^{hx}$、$dx = \frac{dt}{ht}$
fn rule_exp_rational(f: &Term, x: &str, ctx: &mut Ctx, depth: usize) -> Result<Option<Term>, Stop> {
    let mut h = Rat::ZERO;
    exp_steps(f, x, &mut h);
    if h.is_zero() {
        return Ok(None);
    }
    let wn = fresh("#e", ctx, depth);
    let w = Term::Sym(wn.clone());
    let Some(g) = replace_exps(f, x, &h, &w) else { return Ok(None) };
    if has(&g, x) {
        return Ok(None);
    }
    let g = mul(vec![g, inv(mul(vec![Term::Num(h.clone()), w.clone()]))]);
    let Some(big_g) = integrate_sub(&g, &wn, ctx, depth)? else { return Ok(None) };
    let back = pow(Term::Atom(Atom::E), mul(vec![Term::Num(h), Term::Sym(x.into())]));
    Ok(Some(tidy(&super::diff::subst(&big_g, &wn, &back))))
}

// ---------------------------------------------------------------- 11. 部分積分

/// 代数の因子（多項式か x の有理数乗）
fn algebraic(t: &Term, x: &str) -> bool {
    poly::to_poly(t, x).is_some() || matches!(t, Term::Pow(b, e) if **b == Term::Sym(x.into()) && e.as_rat().is_some())
}

/// 部分積分（LIATE）
fn rule_by_parts(f: &Term, x: &str, ctx: &mut Ctx, depth: usize) -> Result<Option<Term>, Stop> {
    let fs = factors_of(f);
    // e^{αx+c} sin/cos(βx+d): ∫ e^{αx} sin βx = e^{αx}(α sin βx − β cos βx)/(α² + β²)（戻ってくる形を方程式として解いた公式）
    if fs.len() == 2 {
        let (mut ex, mut tr) = (None, None);
        for t in &fs {
            match t {
                Term::Pow(b, e) if **b == Term::Atom(Atom::E) => ex = Some((**e).clone()),
                Term::Fn(g @ (Func::Sin | Func::Cos), a) if a.len() == 1 => tr = Some((*g, a[0].clone())),
                _ => {}
            }
        }
        if let (Some(e1), Some((g, v))) = (ex, tr) {
            if let (Some((al, _)), Some((be, _))) = (linear(&e1, x), linear(&v, x)) {
                let den = add(vec![mul(vec![al.clone(), al.clone()]), mul(vec![be.clone(), be.clone()])]);
                let (s, c) = (call(Func::Sin, vec![v.clone()]), call(Func::Cos, vec![v]));
                let inner = if g == Func::Sin { add(vec![mul(vec![al, s]), neg(mul(vec![be, c]))]) } else { add(vec![mul(vec![al, c]), mul(vec![be, s])]) };
                return Ok(Some(mul(vec![pow(Term::Atom(Atom::E), e1), inner, inv(den)])));
            }
        }
    }
    // 代数の部分 P と、そのほか g
    let (ps, gs): (Vec<Term>, Vec<Term>) = fs.iter().cloned().partition(|t| algebraic(t, x));
    let p = mul(ps);
    let g = mul(gs);
    if !has(&g, x) {
        return Ok(None);
    }
    // L・I: P · ln u・ln^n u・arctan・arcsin: ∫ P g = Q g − ∫ Q g′（Q = ∫ P）
    let log_like = match &g {
        Term::Fn(Func::Ln | Func::Atan | Func::Asin | Func::Acos | Func::Log10 | Func::Asinh, a) => a.len() == 1,
        Term::Pow(b, e) => matches!(&**b, Term::Fn(Func::Ln | Func::Atan | Func::Asin, _)) && e.as_rat().and_then(num::as_int).is_some_and(|k| k >= Int::from(2)),
        _ => false,
    };
    if log_like {
        // P = 1/x（ln x / x）は置換の形
        if p == inv(Term::Sym(x.into())) {
            return Ok(None);
        }
        let Some(qq) = integrate(&p, x, ctx, depth + 1)? else { return Ok(None) };
        let dg = super::diff::diff(&g, x)?;
        let rest = expand_trig(&mul(vec![qq.clone(), dg]));
        let Some(r) = integrate(&rest, x, ctx, depth + 1)? else { return Ok(None) };
        return Ok(Some(add(vec![mul(vec![qq, g.clone()]), neg(r)])));
    }
    // A × T・E: 多項式 P を微分していく（∫ P g = P G − ∫ P′ G）
    let Some(pp) = poly::to_poly(&p, x) else { return Ok(None) };
    if pp.deg() < 1 || pp.deg() > 12 {
        return Ok(None);
    }
    parts_down(&p, &g, x, ctx, depth)
}

/// 多項式 P を微分していく部分積分（表の方法）
fn parts_down(p: &Term, g: &Term, x: &str, ctx: &mut Ctx, depth: usize) -> Result<Option<Term>, Stop> {
    let Some(gi) = integrate(g, x, ctx, depth + 1)? else { return Ok(None) };
    let dp = super::diff::diff(p, x)?;
    let rest = expand_trig(&mul(vec![dp, gi.clone()]));
    let Some(r) = integrate(&rest, x, ctx, depth + 1)? else { return Ok(None) };
    Ok(Some(add(vec![mul(vec![p.clone(), gi]), neg(r)])))
}

// ---------------------------------------------------------------- 12. 展開

/// 積に和の因子があれば展開して項ごと
fn rule_expand(f: &Term, x: &str, ctx: &mut Ctx, depth: usize) -> Result<Option<Term>, Stop> {
    let worth = match f {
        Term::Mul(v) => v.iter().any(|t| matches!(t, Term::Add(_)) || matches!(t, Term::Pow(b, e) if matches!(&**b, Term::Add(_)) && e.as_rat().and_then(num::as_int).is_some_and(|k| k > Int::ONE))),
        Term::Pow(b, e) => matches!(&**b, Term::Add(_)) && e.as_rat().and_then(num::as_int).is_some_and(|k| k > Int::ONE),
        _ => false,
    };
    if !worth {
        return Ok(None);
    }
    let g = expand_trig(f);
    if g == *f || !matches!(g, Term::Add(_)) {
        return Ok(None);
    }
    integrate(&g, x, ctx, depth + 1)
}

// ---------------------------------------------------------------- 13. 双曲線関数

/// $\sinh u = \frac{e^u - e^{-u}}{2}$・$\cosh u = \frac{e^u + e^{-u}}{2}$ に直して積分し、答えの $e^{u}$・$e^{-u}$ の組を
/// $\sinh$・$\cosh$ に戻す（$\int\sinh^2x\,dx = \frac{\sinh 2x}{4} - \frac{x}{2}$）
fn rule_hyperbolic(f: &Term, x: &str, ctx: &mut Ctx, depth: usize) -> Result<Option<Term>, Stop> {
    fn to_exp(t: &Term) -> Term {
        match t {
            Term::Add(v) => add(v.iter().map(to_exp).collect()),
            Term::Mul(v) => mul(v.iter().map(to_exp).collect()),
            Term::Pow(b, e) => pow(to_exp(b), to_exp(e)),
            Term::Fn(g @ (Func::Sinh | Func::Cosh), a) if a.len() == 1 => {
                let u = to_exp(&a[0]);
                let (p, m) = (pow(Term::Atom(Atom::E), u.clone()), pow(Term::Atom(Atom::E), neg(u)));
                mul(vec![Term::rat(1, 2), add(vec![p, if *g == Func::Sinh { neg(m) } else { m }])])
            }
            Term::Fn(g, a) => call(*g, a.iter().map(to_exp).collect()),
            _ => t.clone(),
        }
    }
    if !has_func(f, Func::Sinh) && !has_func(f, Func::Cosh) {
        return Ok(None);
    }
    let g = to_exp(f);
    let g = expand_trig(&g);
    let Some(r) = integrate(&g, x, ctx, depth + 1)? else { return Ok(None) };
    Ok(Some(hyperbolic_back(&r, x)))
}

/// 和の中の $c\,M e^{u} + c'\,M e^{-u}$（$c' = \pm c$）を $2cM\sinh u$・$2cM\cosh u$ に（u は x の係数が正の向き）
fn hyperbolic_back(t: &Term, x: &str) -> Term {
    let Term::Add(v) = t else { return t.clone() };
    // 項 → (係数, e の指数, 残り)
    let split = |term: &Term| -> Option<(Rat, Term, Term)> {
        let (c, rest) = split_coeff(term);
        let fs = factors_of(&rest);
        let i = fs.iter().position(|f| matches!(f, Term::Pow(b, e) if **b == Term::Atom(Atom::E) && has(e, x)))?;
        let Term::Pow(_, e) = &fs[i] else { return None };
        let others: Vec<Term> = fs.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, f)| f.clone()).collect();
        Some((c, (**e).clone(), mul(others)))
    };
    let parts: Vec<Option<(Rat, Term, Term)>> = v.iter().map(split).collect();
    let mut used = vec![false; v.len()];
    let mut out = Vec::new();
    for i in 0..v.len() {
        if used[i] {
            continue;
        }
        let Some((ci, ui, mi)) = &parts[i] else {
            out.push(v[i].clone());
            continue;
        };
        let nu = neg(ui.clone());
        let found = (i + 1..v.len()).find(|&j| !used[j] && parts[j].as_ref().is_some_and(|(cj, uj, mj)| *uj == nu && mj == mi && (*cj == *ci || *cj == -ci.clone())));
        let Some(j) = found else {
            out.push(v[i].clone());
            continue;
        };
        used[j] = true;
        let (cj, _, _) = parts[j].as_ref().unwrap();
        // 向き: u の x の係数が正
        let (a, _, _) = split_linear(ui, x);
        let (u, cp, cm) = if num::sign(&a) >= 0 { (ui.clone(), ci.clone(), cj.clone()) } else { (nu, cj.clone(), ci.clone()) };
        let g = if cm == cp { Func::Cosh } else { Func::Sinh };
        out.push(mul(vec![Term::Num(cp * Rat::from(Int::from(2))), mi.clone(), call(g, vec![u])]));
    }
    add(out)
}

// ---------------------------------------------------------------- 書き出しの前の整え

/// 和の項の $k\ln\lvert R\rvert$（k は数、R は有理式の和）の中身を 1 つの分数にし、係数の定数は積分定数に入れる
/// （簡約の探索が部分分数にした $\frac{7}{11}\ln\left|2 - \frac{11}{x+4}\right|$ を $\frac{7}{11}\ln\left|\frac{2x-3}{x+4}\right|$ に）
pub fn together_logs(t: &Term, x: &str) -> Term {
    let parts: Vec<Term> = match t {
        Term::Add(v) => v.clone(),
        other => vec![other.clone()],
    };
    let one = |term: &Term| -> Option<Term> {
        let (k, r) = split_coeff(term);
        let Term::Fn(Func::Ln, a) = &r else { return None };
        let (inner, abs) = match &a[0] {
            Term::Fn(Func::Abs, b) => (b[0].clone(), true),
            other => (other.clone(), false),
        };
        if !matches!(inner, Term::Add(_)) {
            return None;
        }
        let (n, d) = poly::to_rational(&inner, x)?;
        if d.deg() < 1 {
            return None;
        }
        let ((cn, pn), (cd, pd)) = (n.primitive(), d.primitive());
        let frac = mul(vec![poly::from_poly(&pn, x), inv(poly::from_poly(&pd, x))]);
        // 符号が負なら絶対値の中で消える。正の定数倍 cn/cd は ln の定数（積分定数）
        if !abs && num::sign(&(cn / cd)) < 0 {
            return None;
        }
        Some(mul(vec![Term::Num(k), if abs { ln_abs(frac) } else { call(Func::Ln, vec![frac]) }]))
    };
    if !parts.iter().any(|p| one(p).is_some()) {
        return t.clone();
    }
    add(parts.iter().map(|p| one(p).unwrap_or_else(|| p.clone())).collect())
}

/// 正と分かる式（実数の x で、定義される所）
fn positive(t: &Term) -> bool {
    match t {
        Term::Num(q) => num::sign(q) > 0,
        Term::Atom(Atom::Pi | Atom::E) => true,
        Term::Pow(b, e) => **b == Term::Atom(Atom::E) || (positive(b) && e.as_rat().is_some()),
        Term::Fn(Func::Cosh | Func::Exp, _) => true,
        Term::Mul(v) => v.iter().all(positive),
        Term::Add(v) => v.iter().all(nonneg) && v.iter().any(positive),
        _ => false,
    }
}

/// 0 以上と分かる式
fn nonneg(t: &Term) -> bool {
    positive(t)
        || match t {
            Term::Pow(_, e) => e.as_rat().is_some_and(|q| num::as_int(q).is_some_and(|k| (&k % Int::from(2)).is_zero()) || *q.denominator() == Nat::from(2u8)),
            Term::Fn(Func::Abs, _) => true,
            Term::Mul(v) => v.iter().all(nonneg),
            Term::Add(v) => v.iter().all(nonneg),
            _ => false,
        }
}

/// 置換の後の整え: $\arctan(\tan u) = u$、$\ln|e^u| = u$、$e^{c\ln v} = v^c$、$\ln(1 + \tan^2u) = -2\ln|\cos u|$、
/// $(1 + \tan^2u)^k = \cos^{-2k}u$、正と分かる式の絶対値を外す、逆三角関数・対数の係数をまとめる
pub fn tidy(t: &Term) -> Term {
    let t = tidy_rec(t);
    let t = trig_log_pairs(&t);
    collect_kernels(&t)
}

/// $c\ln|\tan u| + c\ln|\cos u| = c\ln|\sin u|$、$c\ln|\sin u| - c\ln|\cos u| = c\ln|\tan u|$
/// （置換 $t = \tan u$ の答えの $\ln|t| - \frac12\ln(1+t^2)$ を、$\ln|\cos u\tan u|$ にまとめないように）
fn trig_log_pairs(t: &Term) -> Term {
    let Term::Add(v) = t else { return t.clone() };
    // 項 → (係数, 関数, 中身)
    let split = |term: &Term| -> Option<(Rat, Func, Term)> {
        let (c, r) = split_coeff(term);
        let Term::Fn(Func::Ln, a) = &r else { return None };
        let Term::Fn(Func::Abs, b) = &a[0] else { return None };
        match &b[0] {
            Term::Fn(g @ (Func::Sin | Func::Cos | Func::Tan), u) if u.len() == 1 => Some((c, *g, u[0].clone())),
            _ => None,
        }
    };
    let parts: Vec<Option<(Rat, Func, Term)>> = v.iter().map(split).collect();
    let mut used = vec![false; v.len()];
    let mut out = Vec::new();
    for i in 0..v.len() {
        if used[i] {
            continue;
        }
        if let Some((ci, gi, ui)) = &parts[i] {
            let pair = (0..v.len()).find(|&j| {
                j != i
                    && !used[j]
                    && parts[j].as_ref().is_some_and(|(cj, gj, uj)| {
                        uj == ui
                            && ((matches!((gi, gj), (Func::Tan, Func::Cos) | (Func::Cos, Func::Tan)) && cj == ci)
                                || (matches!((gi, gj), (Func::Sin, Func::Cos) | (Func::Cos, Func::Sin)) && *cj == -ci.clone()))
                    })
            });
            if let Some(j) = pair {
                used[i] = true;
                used[j] = true;
                let (cj, gj, _) = parts[j].as_ref().unwrap();
                let (c, g) = match (gi, gj) {
                    (Func::Tan, _) | (_, Func::Tan) => (ci.clone(), Func::Sin),
                    (Func::Sin, _) => (ci.clone(), Func::Tan),
                    _ => (cj.clone(), Func::Tan),
                };
                out.push(mul(vec![Term::Num(c), ln_abs(call(g, vec![ui.clone()]))]));
                continue;
            }
        }
        out.push(v[i].clone());
    }
    add(out)
}

fn tan_square_plus_one(t: &Term) -> Option<Term> {
    if let Term::Add(v) = t {
        if v.len() == 2 && v[1].is_one() {
            if let Term::Pow(b, e) = &v[0] {
                if e.as_rat().is_some_and(|q| *q == Rat::from(Int::from(2))) {
                    if let Term::Fn(Func::Tan, a) = &**b {
                        return Some(a[0].clone());
                    }
                }
            }
        }
    }
    None
}

fn tidy_rec(t: &Term) -> Term {
    match t {
        Term::Add(v) => add(v.iter().map(tidy_rec).collect()),
        Term::Mul(v) => mul(v.iter().map(tidy_rec).collect()),
        Term::Pow(b, e) => {
            let (b, e) = (tidy_rec(b), tidy_rec(e));
            if let (Some(u), Some(_)) = (tan_square_plus_one(&b), e.as_rat()) {
                return pow(call(Func::Cos, vec![u]), mul(vec![Term::int(-2), e]));
            }
            if b == Term::Atom(Atom::E) {
                // e^{c ln v + 残り} = v^c e^{残り}
                let parts: Vec<Term> = match &e {
                    Term::Add(v) => v.clone(),
                    other => vec![other.clone()],
                };
                let mut pulled = Vec::new();
                let mut rest = Vec::new();
                for p in parts {
                    let (c, r) = split_coeff(&p);
                    match &r {
                        Term::Fn(Func::Ln, a) if a.len() == 1 => pulled.push(pow(a[0].clone(), Term::Num(c))),
                        _ => rest.push(p),
                    }
                }
                if !pulled.is_empty() {
                    pulled.push(pow(Term::Atom(Atom::E), add(rest)));
                    return mul(pulled);
                }
            }
            pow(b, e)
        }
        Term::Fn(f, a) if a.len() == 1 => {
            let u = tidy_rec(&a[0]);
            match (f, &u) {
                (Func::Atan, Term::Fn(Func::Tan, b)) => return b[0].clone(),
                (Func::Abs, v) if positive(v) => return v.clone(),
                (Func::Ln, Term::Pow(b, e)) if **b == Term::Atom(Atom::E) => return (**e).clone(),
                (Func::Ln, Term::Fn(Func::Abs, w)) => {
                    if let Term::Pow(b, e) = &w[0] {
                        if **b == Term::Atom(Atom::E) {
                            return (**e).clone();
                        }
                    }
                    if positive(&w[0]) {
                        return call(Func::Ln, vec![w[0].clone()]);
                    }
                }
                (Func::Ln, v) => {
                    if let Some(w) = tan_square_plus_one(v) {
                        return mul(vec![Term::int(-2), ln_abs(call(Func::Cos, vec![w]))]);
                    }
                }
                _ => {}
            }
            call(*f, vec![u])
        }
        Term::Fn(f, a) => call(*f, a.iter().map(tidy_rec).collect()),
        _ => t.clone(),
    }
}

/// 和の中で、同じ逆三角関数・対数の因子を持つ項をまとめる: $\frac{x^2}{2}\arctan x + \frac12\arctan x = \frac{(x^2+1)\arctan x}{2}$
fn collect_kernels(t: &Term) -> Term {
    let Term::Add(v) = t else { return t.clone() };
    let kernel = |term: &Term| -> Option<(Term, Term)> {
        let fs = factors_of(term);
        let pos = fs.iter().position(|f| matches!(f, Term::Fn(Func::Atan | Func::Asin | Func::Acos | Func::Ln, _)))?;
        let rest: Vec<Term> = fs.iter().enumerate().filter(|(i, _)| *i != pos).map(|(_, f)| f.clone()).collect();
        // 係数は多項式だけ（$-\frac{\ln(x+1)}{x} - \ln(x+1)$ を $-(\frac1x + 1)\ln(x+1)$ にしない）
        if rest.iter().any(|f| {
            matches!(f, Term::Fn(..))
                || matches!(f, Term::Pow(b, _) if matches!(&**b, Term::Fn(..)) || **b == Term::Atom(Atom::E))
                || matches!(f, Term::Pow(_, e) if e.as_rat().map_or(true, |q| num::sign(q) < 0 || num::as_int(q).is_none()))
        }) {
            return None;
        }
        Some((fs[pos].clone(), mul(rest)))
    };
    let mut groups: Vec<(Term, Vec<Term>)> = Vec::new();
    let mut others = Vec::new();
    for term in v {
        match kernel(term) {
            Some((k, c)) => match groups.iter_mut().find(|(g, _)| *g == k) {
                Some(g) => g.1.push(c),
                None => groups.push((k, vec![c])),
            },
            None => others.push(term.clone()),
        }
    }
    if groups.iter().all(|(_, cs)| cs.len() < 2) {
        return t.clone();
    }
    for (k, cs) in groups {
        if cs.len() < 2 {
            others.push(mul(vec![cs[0].clone(), k]));
            continue;
        }
        let s = add(cs);
        // 係数の和の、有理数の共通因子を外に出す
        let (c, body) = content(&s);
        // mul は因子が和 1 つだけのときしか係数を配らないので、係数 × 和 × 因子 のまま
        others.push(mul(vec![Term::Num(c), body, k]));
    }
    add(others)
}

/// 和の有理数の共通因子（分母の lcm・分子の gcd）と残り
fn content(s: &Term) -> (Rat, Term) {
    let Term::Add(v) = s else {
        let (c, r) = split_coeff(s);
        return (c, r);
    };
    let cs: Vec<Rat> = v.iter().map(|t| split_coeff(t).0).collect();
    let den = cs.iter().fold(Int::ONE, |acc, q| num::lcm(&acc, &Int::from(q.denominator().clone())));
    let numg = cs.iter().fold(Int::ZERO, |acc, q| num::gcd(&acc, q.numerator()));
    let mut c = Rat::from_parts_signed(numg, den);
    if cs.iter().all(|q| num::sign(q) < 0) {
        c = -c;
    }
    if c.is_zero() {
        return (Rat::ONE, s.clone());
    }
    let body = add(v.iter().map(|t| mul(vec![Term::Num(Rat::ONE / c.clone()), t.clone()])).collect());
    (c, body)
}
