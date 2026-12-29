//! 1 階の常微分方程式（計画 `docs/plan-exact-areas.md` の OD0）。
//!
//! 行 `y' = f(x, y)`・`A(x, y)y' + B(x, y) = 0`（同じ行に初期値 `y(x0) = y0` があってもよい）の一般解と、初期値の特殊解を、
//! 型を見分けて求める。型は上から順に試し、確かめに通った陽の形（$y = \ldots$）が出たらそれ、どの型も陽の形を出さなければ、
//! 確かめに通った陰の形（$F(x, y) = C_1$）のうち書き出しの短いもの:
//! 1. 変数分離形 $y' = g(x)h(y)$: $\int\frac{dy}{h} = \int g\,dx + C$。対数だけなら $C_1 = \pm e^C$ にまとめて $y$ について解く
//! 2. 1 階線形 $y' + p(x)y = q(x)$: 積分因子 $\mu = e^{\int p\,dx}$、$y = \frac{1}{\mu}\left(\int\mu q\,dx + C_1\right)$
//! 3. ベルヌーイ形 $y' + py = qy^n$: $v = y^{1-n}$ で線形に
//! 4. 同次形 $y' = F\left(\frac{y}{x}\right)$: $v = \frac{y}{x}$ で変数分離形に
//! 5. 完全微分形 $M + Ny' = 0$（$M_y = N_x$。積分因子が $x$ だけ・$y$ だけの式なら探す）
//!
//! 割り算で失う解（$h(y) = 0$ の定数の解・ベルヌーイ形の $y = 0$・同次形の $y = cx$）は、一般解に入っていなければ添える
//! （$y' = y^2$ → $y = -\frac{1}{x + C_1},\ y = 0$）。
//! 答えはどれも方程式に入れて 0 になることを記号で確かめ（[`super::zero_test`]。$C_1$ は文字のまま）、示せなければ有理数の点の値で確かめる。
//! 初期値があれば $C_1$ を決め、今の数値解（ドルマン・プリンス法。`equation.rs` の常微分方程式の行そのもの）と 5 点で比べる。
//!
//! 積分定数は $C_1$（文書 8 の D7）。$e^{c\ln\lvert u\rvert}$ の $c$ が整数なら $u^c$ にする（符号は $C_1$ に入る。
//! D5 と同じく、範囲で分かれる定数までは書かない）

use super::num::{self, Int, Rat};
use super::term::{add, call, div, mul, neg, pow, split_coeff, sub, Atom, Term};
use super::zero_test::{self, Verdict};
use super::{ball, latex, Budget, Outcome, Report, Stop};
use crate::functions::Func;
use crate::interval::Dec;
use crate::parser::{BinOp, Expr, Rel};
use dashu::base::Abs;

/// 積分定数の名前（D7）
pub const C1: &str = "C_1";
/// y′ の代わりの文字
const P: &str = "#p";
/// 同次形の v = y/x
const V: &str = "#v";

fn c1() -> Term {
    Term::Sym(C1.into())
}

fn has(t: &Term, x: &str) -> bool {
    super::integrate::has(t, x)
}

fn nf(s: &str) -> Stop {
    Stop::NotFound(s.into())
}

/// 解の形
#[derive(Debug, Clone, PartialEq)]
pub enum Sol {
    /// $y = \varphi$（$\varphi$ は $C_1$ を含んでよい）
    Explicit(Term),
    /// 陰の形。`first` は第一積分（$F(x, y) = C_1$ が解の族。確かめと初期値に使う）、見せる形は `lhs = rhs`（`rhs` が $C_1$ を含む）
    Implicit { first: Term, lhs: Term, rhs: Term },
}

/// 1 階の常微分方程式の答え（計画 2.5 の `OdeAnswer`）
#[derive(Debug, Clone)]
pub struct OdeAnswer {
    pub general: Sol,
    /// 一般解に入らない解（割り算で失う解。$y = s(x)$ の $s$）
    pub singular: Vec<Term>,
    /// 初期値の特殊解と、決めた C₁ の値（一般解に入らない解なら None）
    pub particular: Option<(Sol, Option<Term>)>,
    /// 描き替えに使う、陽の形の特殊解（文書 8 の OD2）: 初期値ごとに (x₀, y₀, φ, C₁ の値)。
    /// 初期値が 1 つなら `particular` と同じ解、リストなら値ごとに解いたもの（見つかった値だけ）
    pub curves: Vec<(Term, Term, Term, Option<Term>)>,
    /// 型の名前
    pub method: &'static str,
    /// 初期値があったが特殊解を出さなかった理由
    pub no_particular: Option<String>,
}

/// 行から読んだ問題: $A(x, y)y' + B(x, y) = 0$
#[derive(Debug, Clone)]
pub struct Problem {
    /// 独立変数・未知関数の名前
    pub x: String,
    pub y: String,
    pub a: Term,
    pub b: Term,
    /// $y' = f = -B/A$
    pub f: Term,
    /// 初期値 $y(x_0) = y_0$
    pub init: Option<(Term, Term)>,
    /// 初期値の値がリスト（解曲線が何本も。特殊解は出さない）
    pub init_list: bool,
    /// 初期値の値がリストのときの、値ごとの初期値 $y(x_0) = y_k$（描き替えにだけ使う。文書 8 の OD2）
    pub init_values: Vec<(Term, Term)>,
    pub decimal: bool,
}

// ---------------------------------------------------------------- 行を読む

/// d/dx y（\frac{dy}{dx}）を y′ にする（`equation.rs` の常微分方程式の行と同じ）
pub(crate) fn to_prime(e: &Expr) -> Expr {
    let is_coord = |v: &str| crate::equation::coord_index(v).is_some();
    e.rewrite(&|n| match n {
        Expr::Binder { op, var, args, body } if op == "diff" => match (&**body, args.as_slice()) {
            (Expr::Var(c), a) if is_coord(c) && var != c && (var == "t" || is_coord(var)) => {
                let order = match a {
                    [] => 1,
                    [Expr::Num(k)] if *k >= 1.0 && *k <= 8.0 && k.fract() == 0.0 => *k as u8,
                    _ => return None,
                };
                Some(Expr::Prime { name: c.clone(), order })
            }
            _ => None,
        },
        _ => None,
    })
}

/// 連鎖が条件 `u(a) = v` なら (u, a, v)（`equation.rs` の `ode_condition` と同じ形。導関数の条件は階数 1 以上）
pub(crate) fn condition(c: &crate::parser::Chain) -> Option<(String, u8, Expr, Expr)> {
    if c.rels != [Rel::Eq] {
        return None;
    }
    let Expr::Bin(BinOp::Mul, head, at) = &c.exprs[0] else { return None };
    let (name, order) = match &**head {
        Expr::Var(n) => (n.clone(), 0),
        Expr::Prime { name, order } => (name.clone(), *order),
        _ => return None,
    };
    let free = |e: &Expr| {
        let mut vs = Vec::new();
        e.collect_vars(&mut vs);
        e.primes().is_empty() && !vs.iter().any(|v| crate::equation::coord_index(v).is_some())
    };
    (crate::equation::coord_index(&name).is_some() && free(at) && free(&c.exprs[1])).then(|| (name, order, (**at).clone(), c.exprs[1].clone()))
}

/// 行を読んだ形（式にする前）
pub struct Parsed {
    x: String,
    y: String,
    lhs: Expr,
    rhs: Expr,
    conds: Vec<(String, u8, Expr, Expr)>,
}

/// 行が 1 階の常微分方程式（1 本）なら、読んだ形。そうでなければ None（2 階以上・連立・ほかの行）
pub fn parse(source: &str) -> Option<Parsed> {
    if !source.contains('=') || !crate::parser::may_have_derivative(source) {
        return None;
    }
    let names = crate::expand::current_defs().names();
    let source = crate::ode::opened_ranges(source).unwrap_or_else(|| source.into());
    let mut chains = crate::parser::parse_system_with(&source, &names).ok()?;
    // 範囲 0 ≤ x ≤ 3 は、式を変えない
    chains.retain(|c| crate::ode::range_of(c).is_none());
    let chains: Vec<crate::parser::Chain> = chains.into_iter().map(|c| crate::parser::Chain { exprs: c.exprs.iter().map(to_prime).collect(), ..c }).collect();
    let mut conds = Vec::new();
    let mut eqs = Vec::new();
    for c in chains {
        match condition(&c) {
            Some(k) => conds.push(k),
            None => eqs.push(c),
        }
    }
    let [eq] = eqs.as_slice() else { return None };
    if eq.rels != [Rel::Eq] || eq.exprs.len() != 2 {
        return None;
    }
    let mut primed: Vec<(String, u8)> = Vec::new();
    for e in &eq.exprs {
        for (n, k) in e.primes() {
            if crate::equation::coord_index(&n).is_none() {
                continue;
            }
            match primed.iter_mut().find(|p| p.0 == n) {
                Some(p) => p.1 = p.1.max(k),
                None => primed.push((n, k)),
            }
        }
    }
    let [(y, 1)] = primed.as_slice() else { return None };
    let y = y.clone();
    // 独立変数: 横の座標 x（未知関数が x なら、連立の形と同じく t）
    let x = if y == "x" { "t".to_string() } else { "x".to_string() };
    // x′ = … の形（独立変数 t）は、今の道が「x′ = 式」の形しか読まない
    if y == "x" && !matches!(&eq.exprs[0], Expr::Prime { .. }) {
        return None;
    }
    let rewrite = |e: &Expr| e.rewrite(&|n| matches!(n, Expr::Prime { name, order: 1 } if *name == y).then(|| Expr::Var(P.into())));
    let (lhs, rhs) = (rewrite(&eq.exprs[0]), rewrite(&eq.exprs[1]));
    Some(Parsed { x, y, lhs, rhs, conds })
}

impl Parsed {
    /// 式にした問題（仕事の量を数える中で呼ぶ）
    pub fn problem(&self, params: &crate::eval::Params) -> Result<Problem, Stop> {
        let (x, y) = (&self.x, &self.y);
        let defs = crate::expand::current_defs();
        let mut c = super::convert::Converter::new(&defs, params);
        let bind = vec![(P.to_string(), Term::Sym(P.into()))];
        let l = c.term_with(bind.clone(), &self.lhs)?;
        let r = c.term_with(bind, &self.rhs)?;
        let big_f = sub(l, r);
        // 使ってよい文字は、独立変数・未知関数・y′ だけ（ほかの座標は今の道では断面の値。厳密値の道では扱わない）
        let mut vs = Vec::new();
        super::solve::collect_syms(&big_f, &mut vs);
        if vs.iter().any(|v| v != x && v != y && v != P) {
            return Err(nf("独立変数と未知関数のほかの文字があります"));
        }
        let a = super::diff::diff(&big_f, P)?;
        if has(&a, P) || a.is_zero() {
            return Err(nf("y′ について 1 次式でない"));
        }
        let b = super::diff::subst(&big_f, P, &Term::zero());
        let f = neg(div(b.clone(), a.clone()));
        // 初期値（未知関数の 0 階の条件が 1 つだけのとき）
        let mut init = None;
        let mut init_list = false;
        let mut init_values = Vec::new();
        let mine: Vec<&(String, u8, Expr, Expr)> = self.conds.iter().filter(|k| k.0 == *y).collect();
        if let [k] = mine.as_slice() {
            if k.1 == 0 {
                let at = c.term(&k.2)?;
                match &k.3 {
                    Expr::List(items, ..) | Expr::Tuple(items) => {
                        init_list = true;
                        // 値ごとの特殊解は描き替えにだけ使う（読めない値は飛ばす）
                        for v in items.iter().take(MAX_CURVES) {
                            if let Ok(t) = c.term(v) {
                                init_values.push((at.clone(), t));
                            }
                        }
                    }
                    v => init = Some((at, c.term(v)?)),
                }
            }
        }
        Ok(Problem { x: x.clone(), y: y.clone(), a, b, f, init, init_list, init_values, decimal: c.decimal })
    }
}

// ---------------------------------------------------------------- 道具

/// $e^{g}$ を整えた形: $c\ln\lvert u\rvert$ の項は $u^c$（$c$ が整数なら絶対値を外す。符号は積分定数・積分因子に入る）、
/// $c\ln u$ は $u^c$、残りは $e^{\ldots}$
fn exp_of(g: &Term) -> Term {
    let parts = match g {
        Term::Add(v) => v.clone(),
        o => vec![o.clone()],
    };
    let mut factors = Vec::new();
    let mut rest = Vec::new();
    for p in parts {
        let (c, body) = split_coeff(&p);
        match &body {
            Term::Fn(Func::Ln, a) if a.len() == 1 => match &a[0] {
                Term::Fn(Func::Abs, u) if u.len() == 1 && num::as_int(&c).is_some() => factors.push(pow(u[0].clone(), Term::Num(c))),
                u => factors.push(pow(u.clone(), Term::Num(c))),
            },
            _ => rest.push(p),
        }
    }
    if !rest.is_empty() {
        factors.push(pow(Term::Atom(Atom::E), add(rest)));
    }
    mul(factors)
}

/// 和の項（和でなければ 1 項）
fn terms(t: &Term) -> Vec<Term> {
    match t {
        Term::Add(v) => v.clone(),
        o => vec![o.clone()],
    }
}

/// 和を項ごとに c 倍する（$((x-1)e^x)e^{-x} = x - 1$ のように、積の中の同じ底をまとめるため）
fn distribute(t: &Term, c: &Term) -> Term {
    add(terms(t).into_iter().map(|u| mul(vec![u, c.clone()])).collect())
}

/// f を $\sum_k c_k y^k$（$k$ は有理数、$c_k$ は y を含まない）に分ける。分けられなければ None
fn y_powers(f: &Term, y: &str) -> Option<Vec<(Rat, Term)>> {
    let e = super::commands::expand(f);
    let mut out: Vec<(Rat, Vec<Term>)> = Vec::new();
    for t in terms(&e) {
        let fs = match &t {
            Term::Mul(v) => v.clone(),
            o => vec![o.clone()],
        };
        let mut k = Rat::ZERO;
        let mut c = Vec::new();
        for g in fs {
            match &g {
                Term::Sym(s) if s == y => k += Rat::ONE,
                Term::Pow(b, e) if matches!(&**b, Term::Sym(s) if s == y) && e.as_rat().is_some() => k += e.as_rat().unwrap().clone(),
                g if !has(g, y) => c.push(g.clone()),
                _ => return None,
            }
        }
        match out.iter_mut().find(|p| p.0 == k) {
            Some(p) => p.1.push(mul(c)),
            None => out.push((k, vec![mul(c)])),
        }
    }
    Some(out.into_iter().map(|(k, c)| (k, add(c))).filter(|(_, c)| !c.is_zero()).collect())
}

/// 記号で 0 か（x の式。ほかの文字は独立な変数として扱う）
fn zero(t: &Term, x: &str) -> bool {
    zero_test::is_zero(t, x) == Verdict::Zero
}

/// 不定積分（見つからなければ None。時間切れは Err）
fn integrate(f: &Term, x: &str) -> Result<Option<Term>, Stop> {
    if f.is_zero() {
        return Ok(Some(Term::zero()));
    }
    super::integrate::antiderivative(f, x)
}

/// 数の値（実数で有限のときだけ）
pub(crate) fn real_value(t: &Term) -> Option<f64> {
    if !t.is_number() || t.has_division_by_zero() {
        return None;
    }
    let b = ball::value(t, 128).ok()?;
    if !b.is_real() {
        return None;
    }
    let v = b.to_f64().0;
    v.is_finite().then_some(v)
}

/// 式に入れる値（定義されて、実数の有限の数になるときだけ）
fn at(t: &Term, x: &str, v: &Term) -> Option<Term> {
    let u = super::diff::subst_checked(t, x, v).ok()?;
    real_value(&u).map(|_| u)
}

/// 2 つの文字に値を入れる（0 で割れば None）
fn subst2(t: &Term, x: &str, xv: &Term, y: &str, yv: &Term) -> Option<Term> {
    super::diff::subst_checked(t, x, xv).and_then(|u| super::diff::subst_checked(&u, y, yv)).ok()
}

/// 2 つの文字に値を入れた値（実数の有限の数になるときだけ）
fn at2(t: &Term, x: &str, xv: &Term, y: &str, yv: &Term) -> Option<Term> {
    subst2(t, x, xv, y, yv).filter(|u| real_value(u).is_some())
}

/// 0 でない値の出る点
fn nonzero_at(t: &Term, x: &str, cands: &[Term]) -> Option<(Term, Term)> {
    cands.iter().find_map(|p| at(t, x, p).filter(|u| !u.is_zero()).map(|u| (p.clone(), u)))
}

fn sample_points() -> Vec<Term> {
    vec![Term::int(1), Term::int(2), Term::rat(1, 2), Term::int(-1), Term::int(3), Term::rat(2, 3), Term::int(0)]
}

/// LaTeX の長さと負の符号の数（短く、負の符号が少ないものを選ぶ）
fn score(t: &Term, decimal: bool) -> (usize, usize) {
    let s = latex::to_latex(t, &latex::Style { decimal, input: false });
    (s.matches('-').count(), s.len())
}

/// $C_1$ の項が先頭に出て負の項が続く和の数（$C_1 - x$。$-(x + C_1)$ の向きを選ぶ: $-\frac{1}{x + C_1}$。計画の形）
fn constant_leads(t: &Term) -> usize {
    let inner: usize = match t {
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().map(constant_leads).sum(),
        Term::Pow(b, e) => constant_leads(b) + constant_leads(e),
        _ => 0,
    };
    let here = match t {
        Term::Add(v) => {
            let (with, free): (Vec<&Term>, Vec<&Term>) = v.iter().partition(|u| has(u, C1));
            let neg_all = |w: &[&Term]| w.iter().all(|u| num::sign(&split_coeff(u).0) < 0);
            usize::from(!free.is_empty() && neg_all(&free) && with.iter().any(|u| num::sign(&split_coeff(u).0) > 0))
        }
        _ => 0,
    };
    inner + here
}

/// 積分定数の付け替えの候補を比べる鍵（見せる形で）: 負の符号の数 → $C_1$ が先頭に出る和の数 → 長さ
fn constant_key(t: &Term, x: &str, decimal: bool) -> (usize, usize, usize) {
    let s = explicit_latex(t, x, &latex::Style { decimal, input: false });
    (s.matches('-').count(), constant_leads(t), s.len())
}

/// 和のべきの係数を外に出す（$\left(\frac{C_1 - x^2}{2}\right)^{-1}$ → $\frac{2}{C_1 - x^2}$）。数 × 和は配る（$\frac{1 + C_1e^{-x^2}}{2}$ → $\frac{1}{2} + \frac{C_1}{2}e^{-x^2}$）
fn pull_contents(t: &Term) -> Term {
    match t {
        Term::Pow(b, e) => {
            let b = pull_contents(b);
            if let (Term::Add(_), Some(k)) = (&b, e.as_rat().and_then(num::as_int)) {
                let c = content(&b);
                if c != Rat::ONE && !k.is_zero() {
                    let inner = distribute(&b, &Term::Num(Rat::ONE / c.clone()));
                    return mul(vec![pow(Term::Num(c), (**e).clone()), pow(inner, (**e).clone())]);
                }
            }
            pow(b, (**e).clone())
        }
        Term::Mul(v) => {
            let v: Vec<Term> = v.iter().map(pull_contents).collect();
            let sums = v.iter().filter(|u| matches!(u, Term::Add(_))).count();
            if v.len() == 2 && sums == 1 && v.iter().any(|u| matches!(u, Term::Num(_))) {
                let (a, k) = if matches!(v[0], Term::Add(_)) { (&v[0], &v[1]) } else { (&v[1], &v[0]) };
                return distribute(a, k);
            }
            mul(v)
        }
        Term::Add(v) => add(v.iter().map(pull_contents).collect()),
        Term::Fn(f, a) => call(*f, a.iter().map(pull_contents).collect()),
        other => other.clone(),
    }
}

/// 和・積の整数乗の、負の符号を外に出す（$\frac{1}{-x - C_1}$ → $-\frac{1}{x + C_1}$、$\frac{1}{-(x + C_1)e^x}$ → $-\frac{1}{(x + C_1)e^x}$）
fn tidy_signs(t: &Term) -> Term {
    match t {
        Term::Mul(v) => mul(v.iter().map(tidy_signs).collect()),
        Term::Add(v) => add(v.iter().map(tidy_signs).collect()),
        Term::Pow(b, e) => {
            let b = tidy_signs(b);
            if let Some(k) = e.as_rat().and_then(num::as_int) {
                let negative = match &b {
                    Term::Add(w) => w.iter().all(|u| num::sign(&split_coeff(u).0) < 0),
                    Term::Mul(_) => num::sign(&split_coeff(&b).0) < 0,
                    _ => false,
                };
                if negative {
                    let p = pow(neg(b), (**e).clone());
                    return if (&k % Int::from(2)) != Int::ZERO { neg(p) } else { p };
                }
            }
            pow(b, (**e).clone())
        }
        Term::Fn(f, a) => call(*f, a.iter().map(tidy_signs).collect()),
        other => other.clone(),
    }
}

/// 負の係数 × 和の奇数乗なら、和の符号を変えた形（$-\frac{1}{x - 1}$ → $\frac{1}{1 - x}$）
fn flip_sum(t: &Term) -> Option<Term> {
    let (c, rest) = split_coeff(t);
    if num::sign(&c) >= 0 {
        return None;
    }
    let fs = match &rest {
        Term::Mul(v) => v.clone(),
        o => vec![o.clone()],
    };
    let odd_sum = |f: &Term| matches!(f, Term::Pow(b, e) if matches!(&**b, Term::Add(_)) && e.as_rat().and_then(num::as_int).is_some_and(|k| (&k % Int::from(2)) != Int::ZERO));
    let i = fs.iter().position(odd_sum)?;
    let mut out = fs.clone();
    if let Term::Pow(b, e) = &fs[i] {
        out[i] = pow(neg((**b).clone()), (**e).clone());
    }
    out.push(Term::Num(-c));
    Some(mul(out))
}

/// 有理数の係数の分母の最小公倍数 / 分子の最大公約数（和の項を割ると、係数が互いに素な整数になる数）
fn content(t: &Term) -> Rat {
    let mut den = Int::ONE;
    let mut numg = Int::ZERO;
    for u in terms(t) {
        let (c, _) = split_coeff(&u);
        den = num::lcm(&den, &Int::from(c.denominator().clone()));
        numg = num::gcd(&numg, &Int::from(c.numerator().clone()).abs());
    }
    if numg.is_zero() {
        return Rat::ONE;
    }
    Rat::from_parts_signed(numg, den)
}

// ---------------------------------------------------------------- 積分定数を整える

/// $C_1$ の名前の付け替え（符号・係数）で、見た目のよい形を選ぶ（付け替えても同じ解の族）
fn rename_constant(s: Sol, x: &str, decimal: bool) -> Sol {
    match s {
        Sol::Explicit(phi) => {
            let tidy = |t: &Term| tidy_signs(&pull_contents(t));
            let phi = tidy(&phi);
            let mut best = phi.clone();
            let mut key = constant_key(&best, x, decimal);
            let mut cands = vec![super::diff::subst(&phi, C1, &neg(c1()))];
            if let Some(k) = constant_coefficient(&phi) {
                cands.push(super::diff::subst(&phi, C1, &div(c1(), Term::Num(k.clone()))));
                cands.push(super::diff::subst(&phi, C1, &div(c1(), Term::Num(-k))));
            }
            for c in cands {
                let c = tidy(&c);
                let k = constant_key(&c, x, decimal);
                if k < key {
                    best = c;
                    key = k;
                }
            }
            Sol::Explicit(best)
        }
        Sol::Implicit { first, lhs, rhs } if rhs == c1() => {
            // F = C_1: 係数を互いに素な整数にし、負の符号の少ない向き
            let k = content(&lhs);
            let l = distribute(&lhs, &Term::Num(Rat::ONE / k.clone()));
            let f = distribute(&first, &Term::Num(Rat::ONE / k));
            let (ln, fnn) = (distribute(&l, &Term::int(-1)), distribute(&f, &Term::int(-1)));
            if score(&ln, decimal) < score(&l, decimal) {
                Sol::Implicit { first: fnn, lhs: ln, rhs }
            } else {
                Sol::Implicit { first: f, lhs: l, rhs }
            }
        }
        other => other,
    }
}

/// 式の中の $C_1$ に掛かっている数の係数（最初に見つかったもの。1 なら None）
fn constant_coefficient(t: &Term) -> Option<Rat> {
    match t {
        Term::Mul(v) if v.contains(&c1()) => {
            let (c, _) = split_coeff(t);
            (c != Rat::ONE && c != -Rat::ONE).then_some(c)
        }
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().find_map(constant_coefficient),
        Term::Pow(b, e) => constant_coefficient(b).or_else(|| constant_coefficient(e)),
        _ => None,
    }
}

// ---------------------------------------------------------------- 変数分離形

/// $u(y) = r$ を y について解く（1 つの枝に決まる形だけ）
fn invert(u: &Term, y: &str, r: Term) -> Option<Term> {
    match u {
        Term::Sym(s) if s == y => Some(r),
        Term::Add(v) => {
            let (dep, free): (Vec<&Term>, Vec<&Term>) = v.iter().partition(|t| has(t, y));
            let [d] = dep.as_slice() else { return None };
            invert(d, y, sub(r, add(free.into_iter().cloned().collect())))
        }
        Term::Mul(v) => {
            let (dep, free): (Vec<&Term>, Vec<&Term>) = v.iter().partition(|t| has(t, y));
            let [d] = dep.as_slice() else { return None };
            invert(d, y, div(r, mul(free.into_iter().cloned().collect())))
        }
        Term::Pow(b, e) if has(b, y) && !has(e, y) => {
            let q = e.as_rat()?;
            let (n, d) = (Int::from(q.numerator().clone()), Int::from(q.denominator().clone()));
            if n == Int::ONE || n == -Int::ONE {
                // b^{±1/d} = r → b = r^{±d}
                return invert(b, y, pow(r, Term::Num(Rat::from(if n == Int::ONE { d } else { -d }))));
            }
            // 奇数乗 b^n = r → b = ∛r（実数の n 乗根）
            if d == Int::ONE && (&n % Int::from(2)) != Int::ZERO && n > Int::ONE {
                return invert(b, y, call(Func::Surd, vec![r, Term::Num(Rat::from(n))]));
            }
            None
        }
        Term::Pow(b, e) if **b == Term::Atom(Atom::E) && has(e, y) => invert(e, y, call(Func::Ln, vec![r])),
        Term::Fn(f, a) if a.len() == 1 => {
            let w = &a[0];
            match f {
                Func::Atan => invert(w, y, call(Func::Tan, vec![r])),
                Func::Tan => invert(w, y, call(Func::Atan, vec![r])),
                Func::Asin => invert(w, y, call(Func::Sin, vec![r])),
                Func::Sin => invert(w, y, call(Func::Asin, vec![r])),
                Func::Exp => invert(w, y, call(Func::Ln, vec![r])),
                Func::Ln if !matches!(w, Term::Fn(Func::Abs, _)) => invert(w, y, pow(Term::Atom(Atom::E), r)),
                Func::Sinh => invert(w, y, call(Func::Asinh, vec![r])),
                _ => None,
            }
        }
        _ => None,
    }
}

/// 式の中の対数の項 $c\ln\lvert L\rvert$・$c\ln L$（L が y を含む）を (c, L) に
fn log_term(t: &Term, y: &str) -> Option<(Rat, Term)> {
    let (c, body) = split_coeff(t);
    match &body {
        Term::Fn(Func::Ln, a) if a.len() == 1 && has(&a[0], y) => match &a[0] {
            Term::Fn(Func::Abs, u) if u.len() == 1 => Some((c, u[0].clone())),
            u => Some((c, u.clone())),
        },
        _ => None,
    }
}

/// $H(y) = G(x) + C$ の解の候補（陽の形を先に、最後に陰の形）
fn separated(h: &Term, g: &Term, x: &str, y: &str) -> Vec<Sol> {
    // 定数の項は積分定数に入れる
    let hs: Vec<Term> = terms(h).into_iter().filter(|t| has(t, y)).collect();
    let gs: Vec<Term> = terms(g).into_iter().filter(|t| has(t, x)).collect();
    let (h, g) = (add(hs.clone()), add(gs));
    let mut out = Vec::new();
    let logs: Vec<(Rat, Term)> = hs.iter().filter_map(|t| log_term(t, y)).collect();
    if !logs.is_empty() && logs.len() == hs.len() {
        // Σ cᵢ ln|Lᵢ| = G + C → Π Lᵢ^{m cᵢ} = C₁ e^{mG}（C₁ = ±e^{mC}）。両方の向き m, −m を試す
        let m0 = logs.iter().fold(Int::ONE, |l, (c, _)| num::lcm(&l, &Int::from(c.denominator().clone())));
        let mut explicit: Vec<Term> = Vec::new();
        let mut implicit = None;
        for m in [Rat::from(m0.clone()), -Rat::from(m0)] {
            let e = exp_of(&mul(vec![Term::Num(m.clone()), g.clone()]));
            let (mut nn, mut dd) = (Vec::new(), Vec::new());
            for (c, l) in &logs {
                let k = c.clone() * m.clone();
                if num::sign(&k) > 0 {
                    nn.push(pow(l.clone(), Term::Num(k)));
                } else {
                    dd.push(pow(l.clone(), Term::Num(-k)));
                }
            }
            let (n, d) = (mul(nn), mul(dd));
            // N − C₁ E D が y の 1 次式なら解く
            let phi = sub(n.clone(), mul(vec![c1(), e.clone(), d.clone()]));
            if let Some(ps) = y_powers(&phi, y) {
                if ps.iter().all(|(k, _)| k.is_zero() || *k == Rat::ONE) {
                    let c0 = ps.iter().find(|(k, _)| k.is_zero()).map(|p| p.1.clone()).unwrap_or(Term::zero());
                    if let Some((_, c1v)) = ps.iter().find(|(k, _)| *k == Rat::ONE) {
                        explicit.push(neg(div(c0, c1v.clone())));
                    }
                }
            }
            // L = C₁E（L が 1 つ）
            if d.is_one() {
                if let Some(s) = invert(&n, y, mul(vec![c1(), e.clone()])) {
                    explicit.push(s);
                }
            }
            if implicit.is_none() {
                let lhs = div(n.clone(), d.clone());
                implicit = Some(Sol::Implicit { first: div(lhs.clone(), e.clone()), lhs, rhs: mul(vec![c1(), e]) });
            }
        }
        explicit.sort_by_key(|t| score(&tidy_signs(t), false));
        out.extend(explicit.into_iter().map(Sol::Explicit));
        out.extend(implicit);
        return out;
    }
    // 対数の無い H: k·u(y) = G + C → u = (sG + C₁)/(sk)（s は G の係数を整数にする数: $-\frac{1}{y} = \frac{x^2}{2} + C$ → $y = -\frac{2}{x^2 + C_1}$）
    let (k, body) = if hs.len() == 1 { split_coeff(&hs[0]) } else { (Rat::ONE, h.clone()) };
    if logs.is_empty() {
        let s = if g.is_zero() { Rat::ONE } else { Rat::ONE / content(&g) };
        let r = div(add(vec![distribute(&g, &Term::Num(s.clone())), c1()]), Term::Num(s * k));
        if let Some(sol) = invert(&body, y, r) {
            out.push(Sol::Explicit(sol));
        }
    }
    // 陰の形（係数を整数に）: s H = s G + C₁、−s H = −s G + C₁、s(H − G) = C₁、s(G − H) = C₁ のうち負の符号の少ないもの
    let both = add(vec![h.clone(), neg(g.clone())]);
    let s = Term::Num(Rat::ONE / content(&both));
    let first = distribute(&both, &s);
    let ms = mul(vec![Term::int(-1), s.clone()]);
    let forms = [
        (distribute(&h, &s), add(vec![distribute(&g, &s), c1()])),
        (distribute(&h, &ms), add(vec![distribute(&g, &ms), c1()])),
        (first.clone(), c1()),
        (distribute(&first, &Term::int(-1)), c1()),
    ];
    let best = forms
        .into_iter()
        .enumerate()
        .min_by_key(|(i, (l, r))| {
            let (a, b) = (score(l, false), score(r, false));
            (a.0 + b.0, a.1 + b.1, *i)
        })
        .map(|(i, (l, r))| {
            // lhs = rhs ⟺ first' = C₁ になる第一積分（向きが逆の形は −first）
            let f = if i == 1 || i == 3 { distribute(&first, &Term::int(-1)) } else { first.clone() };
            Sol::Implicit { first: f, lhs: l, rhs: r }
        })
        .unwrap();
    out.push(best);
    out
}

/// f(x, y) = g(x)h(y) なら (g, h)
fn separate(f: &Term, x: &str, y: &str) -> Option<(Term, Term)> {
    if !has(f, y) {
        return Some((f.clone(), Term::one()));
    }
    if !has(f, x) {
        return Some((Term::one(), f.clone()));
    }
    if let Term::Mul(v) = f {
        let (mut g, mut h) = (Vec::new(), Vec::new());
        let mut ok = true;
        for t in v {
            if !has(t, y) {
                g.push(t.clone());
            } else if !has(t, x) {
                h.push(t.clone());
            } else {
                ok = false;
                break;
            }
        }
        if ok {
            return Some((mul(g), mul(h)));
        }
    }
    // 点の値で: g = f(x, y₀)、h = f(x₀, y)/f(x₀, y₀)。g h = f を記号で確かめる
    for y0 in [Term::zero(), Term::one(), Term::int(2), Term::rat(1, 2), Term::int(-1)] {
        let gx = match super::diff::subst_checked(f, y, &y0) {
            Ok(t) if !t.is_zero() => t,
            _ => continue,
        };
        let Some((x0, c)) = nonzero_at(&gx, x, &sample_points()) else { continue };
        let Ok(hy) = super::diff::subst_checked(f, x, &x0) else { continue };
        let hy = div(hy, c);
        let diff = sub(mul(vec![gx.clone(), hy.clone()]), f.clone());
        return zero(&diff, x).then_some((gx, hy));
    }
    None
}

/// h(y) = 0 の実数の定数の解（有限個のときだけ）
fn constant_roots(h: &Term, y: &str, budget: &Budget) -> Vec<Term> {
    match super::solve::solve(h, &Term::zero(), y, budget) {
        Ok(s) if s.families.is_empty() && !s.all => s.points,
        _ => Vec::new(),
    }
}

fn method_separable(p: &Problem, budget: &Budget) -> Result<Option<(Vec<Sol>, Vec<Term>)>, Stop> {
    let Some((g, h)) = separate(&p.f, &p.x, &p.y) else { return Ok(None) };
    let Some(hi) = integrate(&pow(h.clone(), Term::int(-1)), &p.y)? else { return Ok(None) };
    let Some(gi) = integrate(&g, &p.x)? else { return Ok(None) };
    let lost = if has(&h, &p.y) { constant_roots(&h, &p.y, budget) } else { Vec::new() };
    Ok(Some((separated(&hi, &gi, &p.x, &p.y), lost)))
}

// ---------------------------------------------------------------- 1 階線形・ベルヌーイ形

/// $y' = a(x)y + b(x)$ の一般解 $y = \frac{1}{\mu}\left(\int\mu b\,dx + C_1\right)$（$\mu = e^{-\int a\,dx}$）
pub(super) fn linear_solution(a: &Term, b: &Term, x: &str) -> Result<Option<Term>, Stop> {
    let Some(pa) = integrate(&neg(a.clone()), x)? else { return Ok(None) };
    let mu = exp_of(&pa);
    let inv = pow(mu.clone(), Term::int(-1));
    let Some(i) = integrate(&mul(vec![mu, b.clone()]), x)? else { return Ok(None) };
    let free = distribute(&i, &inv);
    // tan·cos のような積は sin・cos に直すと短くなることがある（y′ + y tan x = 1/cos x → y = sin x + C₁cos x）
    let alt = zero_test::prepare(&free);
    let free = if score(&alt, false).1 < score(&free, false).1 { alt } else { free };
    Ok(Some(add(vec![free, mul(vec![c1(), inv])])))
}

fn method_linear(p: &Problem) -> Result<Option<(Vec<Sol>, Vec<Term>)>, Stop> {
    let Some(ps) = y_powers(&p.f, &p.y) else { return Ok(None) };
    if !ps.iter().all(|(k, _)| k.is_zero() || *k == Rat::ONE) || !ps.iter().any(|(k, _)| *k == Rat::ONE) {
        return Ok(None);
    }
    let a = ps.iter().find(|(k, _)| *k == Rat::ONE).map(|q| q.1.clone()).unwrap();
    let b = ps.iter().find(|(k, _)| k.is_zero()).map(|q| q.1.clone()).unwrap_or(Term::zero());
    if has(&a, &p.y) || has(&b, &p.y) {
        return Ok(None);
    }
    Ok(linear_solution(&a, &b, &p.x)?.map(|s| (vec![Sol::Explicit(s)], Vec::new())))
}

fn method_bernoulli(p: &Problem) -> Result<Option<(Vec<Sol>, Vec<Term>)>, Stop> {
    let Some(ps) = y_powers(&p.f, &p.y) else { return Ok(None) };
    let [(k1, c1v), (k2, c2v)] = ps.as_slice() else { return Ok(None) };
    let ((_, a), (n, b)) = if *k1 == Rat::ONE {
        ((k1, c1v), (k2, c2v))
    } else if *k2 == Rat::ONE {
        ((k2, c2v), (k1, c1v))
    } else {
        return Ok(None);
    };
    if n.is_zero() || *n == Rat::ONE {
        return Ok(None);
    }
    // v = y^{1−n}: v′ = (1 − n)(a v + b)
    let m1 = Rat::ONE - n.clone();
    let k = Term::Num(m1.clone());
    let Some(v) = linear_solution(&mul(vec![k.clone(), a.clone()]), &mul(vec![k, b.clone()]), &p.x)? else { return Ok(None) };
    let y = Term::Sym(p.y.clone());
    let lhs = pow(y.clone(), Term::Num(m1.clone()));
    let mut out = Vec::new();
    if let Some(s) = invert(&lhs, &p.y, v.clone()) {
        out.push(Sol::Explicit(s));
    }
    // 陰の形 y^{1−n} = V（V = V₀ + C₁V₁ の C₁ を出した第一積分）
    if let Some(ps) = y_powers(&v, C1) {
        if let (Some((_, v1)), true) = (ps.iter().find(|(k, _)| *k == Rat::ONE), ps.iter().all(|(k, _)| k.is_zero() || *k == Rat::ONE)) {
            let v0 = ps.iter().find(|(k, _)| k.is_zero()).map(|q| q.1.clone()).unwrap_or(Term::zero());
            out.push(Sol::Implicit { first: div(sub(lhs.clone(), v0), v1.clone()), lhs, rhs: v });
        }
    }
    // n > 0 なら y^n で割ったときに y = 0 を失う
    let lost = if num::sign(n) > 0 { vec![Term::zero()] } else { Vec::new() };
    Ok(Some((out, lost)))
}

// ---------------------------------------------------------------- 同次形

fn method_homogeneous(p: &Problem, budget: &Budget) -> Result<Option<(Vec<Sol>, Vec<Term>)>, Stop> {
    let (x, y) = (Term::Sym(p.x.clone()), Term::Sym(p.y.clone()));
    if !has(&p.f, &p.x) || !has(&p.f, &p.y) {
        return Ok(None);
    }
    let v = Term::Sym(V.into());
    let g = super::diff::subst(&p.f, &p.y, &mul(vec![v.clone(), x.clone()]));
    if !zero(&super::diff::diff(&g, &p.x)?, &p.x) {
        return Ok(None);
    }
    let Some(big_f) = [Term::one(), Term::int(2), Term::int(-1)].iter().find_map(|x0| super::diff::subst_checked(&g, &p.x, x0).ok().filter(|t| !t.has_division_by_zero())) else {
        return Ok(None);
    };
    let k = sub(big_f, v.clone());
    if zero(&k, V) {
        return Ok(None);
    }
    // x v′ = F(v) − v: ∫dv/k(v) = ln|x| + C
    let Some(hi) = integrate(&pow(k.clone(), Term::int(-1)), V)? else { return Ok(None) };
    let gi = call(Func::Ln, vec![call(Func::Abs, vec![x.clone()])]);
    let back = |t: &Term| super::diff::subst(t, V, &div(y.clone(), x.clone()));
    let sols = separated(&hi, &gi, &p.x, V)
        .into_iter()
        .map(|s| match s {
            Sol::Explicit(phi) => Sol::Explicit(distribute(&phi, &x)),
            Sol::Implicit { first, lhs, rhs } => Sol::Implicit { first: back(&first), lhs: back(&lhs), rhs: back(&rhs) },
        })
        .collect();
    let lost = constant_roots(&k, V, budget).into_iter().map(|c| mul(vec![c, x.clone()])).collect();
    Ok(Some((sols, lost)))
}

// ---------------------------------------------------------------- 完全微分形

/// 文字 v を含まないことを記号で確かめてから、v を消した形（v に値を入れる）
fn free_of(t: &Term, v: &str, x: &str) -> Result<Option<Term>, Stop> {
    if !has(t, v) {
        return Ok(Some(t.clone()));
    }
    if !zero(&super::diff::diff(t, v)?, x) {
        return Ok(None);
    }
    Ok(sample_points().iter().find_map(|p| super::diff::subst_checked(t, v, p).ok().filter(|u| !u.has_division_by_zero())))
}

fn method_exact(p: &Problem) -> Result<Option<(Vec<Sol>, Vec<Term>)>, Stop> {
    let (x, y) = (p.x.as_str(), p.y.as_str());
    // M + N y′ = 0 の組: 行の形 (B, A) と、y′ = P/Q の分子・分母 (−P, Q)
    let mut pairs = vec![(p.b.clone(), p.a.clone())];
    if let Term::Mul(v) = &p.f {
        let (dens, nums): (Vec<&Term>, Vec<&Term>) = v.iter().partition(|t| matches!(t, Term::Pow(_, e) if e.as_rat().is_some_and(|q| num::sign(q) < 0)));
        if !dens.is_empty() {
            let q = pow(mul(dens.into_iter().cloned().collect()), Term::int(-1));
            pairs.push((neg(mul(nums.into_iter().cloned().collect())), q));
        }
    }
    for (m, n) in pairs {
        let d = sub(super::diff::diff(&m, y)?, super::diff::diff(&n, x)?);
        let mu = if zero(&d, x) {
            Term::one()
        } else if let Some(r) = free_of(&div(d.clone(), n.clone()), y, x)? {
            // (M_y − N_x)/N が x だけ: μ(x) = e^{∫ … dx}
            let Some(i) = integrate(&r, x)? else { continue };
            exp_of(&i)
        } else if let Some(s) = free_of(&neg(div(d, m.clone())), x, x)? {
            // (N_x − M_y)/M が y だけ: μ(y) = e^{∫ … dy}
            let Some(i) = integrate(&s, y)? else { continue };
            exp_of(&i)
        } else {
            continue;
        };
        let expand = super::commands::expand;
        let (m, n) = (expand(&mul(vec![mu.clone(), m])), expand(&mul(vec![mu, n])));
        let Some(p1) = integrate(&m, x)? else { continue };
        let p1 = expand(&p1);
        let hy = sub(n, super::diff::diff(&p1, y)?);
        let Some(hy) = free_of(&hy, x, x)? else { continue };
        let Some(h) = integrate(&hy, y)? else { continue };
        let f = add(terms(&add(vec![p1, h])).into_iter().filter(|t| has(t, x) || has(t, y)).collect());
        if !has(&f, y) {
            continue;
        }
        return Ok(Some((vec![Sol::Implicit { first: f.clone(), lhs: f, rhs: c1() }], Vec::new())));
    }
    Ok(None)
}

// ---------------------------------------------------------------- 確かめ

/// 照らし合わせの結果
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Checked {
    Symbolic,
    ByValue,
    Failed,
}

/// 陽の形 φ（C₁ を含んでよい）を方程式に入れた残り $A(x, \varphi)\varphi' + B(x, \varphi)$
fn residual(p: &Problem, phi: &Term) -> Result<Term, Stop> {
    let d = super::diff::diff(phi, &p.x)?;
    let a = super::diff::subst(&p.a, &p.y, phi);
    let b = super::diff::subst(&p.b, &p.y, phi);
    Ok(add(vec![mul(vec![a, d]), b]))
}

const CHECK_X: [(i64, u64); 8] = [(3, 7), (5, 8), (4, 5), (7, 5), (11, 5), (13, 4), (-2, 3), (-9, 4)];
const CHECK_C: [(i64, u64); 3] = [(1, 3), (2, 1), (-5, 7)];
const CHECK_Y: [(i64, u64); 4] = [(2, 5), (7, 3), (-3, 4), (5, 2)];

/// 解を方程式に入れて 0 か（記号で。示せなければ有理数の点の値で）
fn verify(p: &Problem, s: &Sol) -> Result<Checked, Stop> {
    match s {
        Sol::Explicit(phi) => {
            let r = residual(p, phi)?;
            if zero(&r, &p.x) {
                return Ok(Checked::Symbolic);
            }
            // 値で: C₁ と x に有理数を入れ、φ が実数で定義される点で残りが 0
            let mut ok = 0;
            for &(cn, cd) in if has(phi, C1) { &CHECK_C[..] } else { &CHECK_C[..1] } {
                let (rc, pc) = (super::diff::subst(&r, C1, &Term::rat(cn, cd)), super::diff::subst(phi, C1, &Term::rat(cn, cd)));
                for &(n, d) in &CHECK_X {
                    let v = Term::rat(n, d);
                    if at(&pc, &p.x, &v).is_none() {
                        continue;
                    }
                    let Ok(t) = super::diff::subst_checked(&rc, &p.x, &v) else { continue };
                    if !t.is_number() {
                        return Ok(Checked::Failed);
                    }
                    let Ok(b) = ball::residue(&t) else { continue };
                    if !b.contains_zero() {
                        return Ok(Checked::Failed);
                    }
                    ok += 1;
                }
            }
            Ok(if ok >= 4 { Checked::ByValue } else { Checked::Failed })
        }
        Sol::Implicit { first, .. } => {
            // F(x, y) = C₁ が解: A F_x − B F_y = 0（F は y を含む）
            let fy = super::diff::diff(first, &p.y)?;
            if !has(first, &p.y) || zero(&fy, &p.x) {
                return Ok(Checked::Failed);
            }
            let fx = super::diff::diff(first, &p.x)?;
            let r = sub(mul(vec![p.a.clone(), fx]), mul(vec![p.b.clone(), fy]));
            if zero(&r, &p.x) {
                return Ok(Checked::Symbolic);
            }
            let mut ok = 0;
            for &(n, d) in &CHECK_X {
                for &(m, e) in &CHECK_Y {
                    let (xv, yv) = (Term::rat(n, d), Term::rat(m, e));
                    // F が実数で定義される点だけ
                    if at2(first, &p.x, &xv, &p.y, &yv).is_none() {
                        continue;
                    }
                    let Some(t) = subst2(&r, &p.x, &xv, &p.y, &yv) else { continue };
                    if !t.is_number() {
                        return Ok(Checked::Failed);
                    }
                    let Ok(b) = ball::residue(&t) else { continue };
                    if !b.is_real() {
                        continue;
                    }
                    if !b.contains_zero() {
                        return Ok(Checked::Failed);
                    }
                    ok += 1;
                }
            }
            Ok(if ok >= 4 { Checked::ByValue } else { Checked::Failed })
        }
    }
}

/// 解 y = s(x) が一般解に入っているか（C₁ = 0 で同じ・陰の形なら F(x, s(x)) が定数）
fn included(general: &Sol, s: &Term, p: &Problem) -> bool {
    match general {
        Sol::Explicit(phi) => {
            let at0 = super::diff::subst(phi, C1, &Term::zero());
            zero(&sub(at0, s.clone()), &p.x)
        }
        Sol::Implicit { first, .. } => {
            let Ok(u) = super::diff::subst_checked(first, &p.y, s) else { return false };
            super::diff::diff(&u, &p.x).is_ok_and(|d| zero(&d, &p.x))
        }
    }
}

/// t のどの部分（関数・べき）も、x = xv, y = yv で実数の有限の値になる（$\ln 0$・0 で割る・負の数の平方根が無い）。
/// 式全体の値だけでは足りない: $y\ln y$ に $y = 0$ を入れると、正規化で $0 \cdot \ln 0 = 0$ になってしまう
fn defined(t: &Term, x: &str, xv: &Term, y: &str, yv: &Term) -> bool {
    let children = match t {
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().all(|u| defined(u, x, xv, y, yv)),
        Term::Pow(b, e) => defined(b, x, xv, y, yv) && defined(e, x, xv, y, yv),
        _ => true,
    };
    children && (!matches!(t, Term::Fn(..) | Term::Pow(..)) || at2(t, x, xv, y, yv).is_some())
}

/// 解 y = s(x) の上で方程式の右辺が定義される点がある（$y' = y\ln y$ の $y = 0$ は解でない）
fn defined_on(p: &Problem, s: &Term) -> bool {
    CHECK_X.iter().any(|&(a, b)| {
        let xv = Term::rat(a, b);
        at(s, &p.x, &xv).is_some_and(|yv| defined(&p.f, &p.x, &xv, &p.y, &yv))
    })
}

// ---------------------------------------------------------------- 数値解との照らし合わせ

/// 今の道の数値解（行の初期値から）の、点 xs での値（解けない点は None）。行が今の道で常微分方程式にならなければ None
fn numeric_values(source: &str, params: &crate::eval::Params, xs: &[f64], y0: Option<f64>) -> Option<Vec<Option<f64>>> {
    let plot = crate::equation::compile_with(source, params, &crate::equation::Space::standard()).ok()?;
    let crate::equation::Plot::Ode(o) = plot else { return None };
    // 初期値がリストなら、y₀ の値の組（OD2）
    let init = match y0 {
        Some(v) => o.inits.iter().find(|i| i.len() == 1 && (i[0] - v).abs() <= 1e-9 * v.abs().max(1.0))?.clone(),
        None => o.inits.first()?.clone(),
    };
    if init.len() != 1 || o.rhs.len() != 1 {
        return None;
    }
    let t0 = o.t0.unwrap_or(0.0);
    let opt = crate::ode::Options { limit: 1e12, chord: 0.0, max_arc: f64::INFINITY, arc_dims: 1, max_steps: 20_000 };
    Some(
        xs.iter()
            .map(|&x1| {
                let mut f = crate::ode_rhs(&o.rhs);
                let s = crate::ode::solve(&mut f, t0, &init, x1, opt);
                let (t, y) = s.points.last()?;
                ((t - x1).abs() <= 1e-12 * x1.abs().max(1.0) && y[0].is_finite()).then_some(y[0])
            })
            .collect(),
    )
}


/// 特殊解を、今の数値解と 5 点で比べる（初期値の点から 0.1 ずつ先へ、届かなければ後ろへ）。
/// `c` は陰の形の定数の値（第一積分 F(x, y) = c）
fn matches_numeric(p: &Problem, s: &Sol, c: Option<&Term>, source: &str, params: &crate::eval::Params) -> bool {
    let Some((x0, y0)) = &p.init else { return false };
    let Some(x0f) = real_value(x0) else { return false };
    let y0f = if p.init_values.is_empty() { None } else { real_value(y0) };
    for step in [Term::rat(1, 10), Term::rat(1, 50)] {
        let pts: Vec<Term> = (1..=5).chain(-5..=-1).map(|k| add(vec![x0.clone(), mul(vec![Term::int(k), step.clone()])])).collect();
        let xs: Vec<f64> = pts.iter().map(|t| real_value(t).unwrap_or(x0f)).collect();
        let Some(ys) = numeric_values(source, params, &xs, y0f) else { return false };
        let mut ok = 0;
        for (xt, yn) in pts.iter().zip(&ys) {
            if ok >= 5 {
                break;
            }
            let Some(yn) = yn else { continue };
            let good = match s {
                Sol::Explicit(phi) => match at(phi, &p.x, xt).and_then(|t| real_value(&t)) {
                    Some(ye) => (ye - yn).abs() <= 1e-5 * ye.abs().max(1.0),
                    None => continue,
                },
                Sol::Implicit { first, .. } => {
                    let Some(c) = c.and_then(real_value) else { return false };
                    let Some(yr) = num::rat_of_literal(*yn) else { continue };
                    match at2(first, &p.x, xt, &p.y, &Term::Num(yr)).and_then(|t| real_value(&t)) {
                        Some(v) => (v - c).abs() <= 1e-4 * c.abs().max(1.0),
                        None => continue,
                    }
                }
            };
            if !good {
                return false;
            }
            ok += 1;
        }
        if ok >= 5 {
            return true;
        }
    }
    false
}

/// 特殊解の候補: (解, C₁ の値)。一般解に入らない解が初期値を通るなら、その解（C₁ の値は無い）
fn particular_candidates(p: &Problem, general: &Sol, singular: &[Term], budget: &Budget) -> Result<Vec<(Sol, Option<Term>)>, String> {
    let Some((x0, y0)) = &p.init else { return Err(String::new()) };
    let mut out = Vec::new();
    match general {
        Sol::Explicit(phi) => {
            let at0 = super::diff::subst(phi, &p.x, x0);
            if let Ok(s) = super::solve::solve(&at0, y0, C1, budget) {
                if s.all {
                    return Err("初期値で定数が決まりません".into());
                }
                for c in s.points.into_iter().chain(s.families.into_iter().map(|f| f.0)) {
                    out.push((Sol::Explicit(super::diff::subst(phi, C1, &c)), Some(c)));
                }
            }
        }
        Sol::Implicit { first, lhs, rhs } => {
            // lhs = rhs ⟺ first = C₁ なので、C₁ = first(x₀, y₀)
            if let Some(c) = at2(first, &p.x, x0, &p.y, y0) {
                out.push((Sol::Implicit { first: first.clone(), lhs: lhs.clone(), rhs: super::diff::subst(rhs, C1, &c) }, Some(c)));
            }
        }
    }
    // 一般解に入らない解が初期値を通る（y′ = y², y(0) = 0 の y = 0）
    for s in singular {
        if let Some(v) = at(s, &p.x, x0) {
            if real_value(&sub(v, y0.clone())) == Some(0.0) {
                out.push((Sol::Explicit(s.clone()), None));
            }
        }
    }
    Ok(out)
}

// ---------------------------------------------------------------- 解く

/// 型の名前
const METHODS: [&str; 5] = ["変数分離形", "1 階線形", "ベルヌーイ形", "同次形", "完全微分形"];

/// 定数の解 y = c の候補（f(x₁, y) = 0 の実数の根で、f(x, c) が記号で 0 のもの）
fn constant_solutions(p: &Problem, budget: &Budget) -> Vec<Term> {
    let Some(x1) = sample_points().into_iter().find(|v| super::diff::subst_checked(&p.f, &p.x, v).is_ok_and(|t| !t.has_division_by_zero())) else { return Vec::new() };
    let f1 = super::diff::subst(&p.f, &p.x, &x1);
    constant_roots(&f1, &p.y, budget).into_iter().filter(|c| super::diff::subst_checked(&p.f, &p.y, c).is_ok_and(|t| zero(&t, &p.x))).collect()
}

/// 陰の形の見せる形の長さ（短いものを選ぶ）
fn implicit_score(s: &Sol, decimal: bool) -> (usize, usize) {
    match s {
        Sol::Implicit { lhs, rhs, .. } => {
            let (a, b) = (score(lhs, decimal), score(rhs, decimal));
            (a.1 + b.1, a.0 + b.0)
        }
        Sol::Explicit(t) => score(t, decimal),
    }
}

/// 一般解（陽の形を優先。陰の形しか無ければ、確かめに通ったものの中で書き出しの短いもの）と、割り算で失うかもしれない解の候補・型の名前・確かめ方
fn solve_general(p: &Problem, budget: &Budget) -> Result<Option<(Sol, Vec<Term>, &'static str, Checked)>, Stop> {
    let mut implicit: Option<(Sol, &'static str, Checked)> = None;
    let mut lost_all: Vec<Term> = Vec::new();
    let mut found = None;
    for (i, name) in METHODS.iter().enumerate() {
        let r = match i {
            0 => method_separable(p, budget)?,
            1 => method_linear(p)?,
            2 => method_bernoulli(p)?,
            3 => method_homogeneous(p, budget)?,
            _ => method_exact(p)?,
        };
        if super::exhausted() {
            return Err(Stop::TimeUp);
        }
        let Some((cands, lost)) = r else { continue };
        for s in lost {
            if !lost_all.contains(&s) {
                lost_all.push(s);
            }
        }
        for c in cands {
            let c = rename_constant(c, &p.x, p.decimal);
            let v = verify(p, &c)?;
            if v == Checked::Failed {
                continue;
            }
            if matches!(c, Sol::Explicit(_)) {
                found = Some((c, *name, v));
                break;
            }
            if implicit.as_ref().is_none_or(|(b, _, _)| implicit_score(&c, p.decimal) < implicit_score(b, p.decimal)) {
                implicit = Some((c, *name, v));
            }
            break;
        }
        if found.is_some() {
            break;
        }
    }
    let Some((sol, name, v)) = found.or(implicit) else { return Ok(None) };
    for s in constant_solutions(p, budget) {
        if !lost_all.contains(&s) {
            lost_all.push(s);
        }
    }
    Ok(Some((sol, lost_all, name, v)))
}

/// 問題を解く（初期値があれば特殊解も）。答えと使った規則の名前
pub fn solve_problem(p: &Problem, source: &str, params: &crate::eval::Params, budget: &Budget) -> Result<Option<(OdeAnswer, Vec<&'static str>)>, Stop> {
    let mut rules: Vec<&'static str> = Vec::new();
    let Some((general, lost, method, how)) = solve_general(p, budget)? else { return Ok(None) };
    rules.push(match method {
        "変数分離形" => "常微分方程式: 変数分離形",
        "1 階線形" => "常微分方程式: 1 階線形（積分因子）",
        "ベルヌーイ形" => "常微分方程式: ベルヌーイ形（v = y^(1−n)）",
        "同次形" => "常微分方程式: 同次形（v = y/x）",
        _ => "常微分方程式: 完全微分形",
    });
    rules.push(if how == Checked::Symbolic { "常微分方程式: 一般解を方程式に入れて記号で 0 を確かめた" } else { "常微分方程式: 一般解を方程式に入れて値で 0 を確かめた" });
    // 割り算で失う解: 方程式を満たし、一般解に入らないもの
    let mut singular: Vec<Term> = Vec::new();
    for s in lost {
        if singular.contains(&s) || included(&general, &s, p) || !defined_on(p, &s) {
            continue;
        }
        if verify(p, &Sol::Explicit(s.clone()))? != Checked::Failed {
            singular.push(s);
        }
    }
    if !singular.is_empty() {
        rules.push("常微分方程式: 割り算で失う解を添えた");
    }
    let mut particular = None;
    let mut no_particular = None;
    let mut curves = Vec::new();
    if p.init_list {
        no_particular = Some("初期値がリストなので一般解だけ出します".to_string());
        // 描き替え（OD2）には、値ごとに定数を決めて数値解と照らし合わせた陽の形の特殊解を使う
        for (x0, y0) in &p.init_values {
            let q = Problem { init: Some((x0.clone(), y0.clone())), ..p.clone() };
            if let Ok(cands) = particular_candidates(&q, &general, &singular, budget) {
                if let Some((Sol::Explicit(phi), c)) = cands.into_iter().find(|(s, c)| matches!(s, Sol::Explicit(_)) && matches_numeric(&q, s, c.as_ref(), source, params)) {
                    curves.push((x0.clone(), y0.clone(), phi, c));
                }
            }
            if super::exhausted() {
                return Err(Stop::TimeUp);
            }
        }
        if !curves.is_empty() {
            rules.push("常微分方程式: 初期値のリストの値ごとに定数を決め、今の数値解と照らし合わせた（描き替えに使う）");
        }
    } else if p.init.is_some() {
        match particular_candidates(p, &general, &singular, budget) {
            Ok(cands) => {
                for (s, c) in cands {
                    if matches_numeric(p, &s, c.as_ref(), source, params) {
                        if let (Sol::Explicit(phi), Some((x0, y0))) = (&s, &p.init) {
                            curves.push((x0.clone(), y0.clone(), phi.clone(), c.clone()));
                        }
                        particular = Some((s, c));
                        rules.push("常微分方程式: 初期値で定数を決め、今の数値解と 5 点で照らし合わせた");
                        break;
                    }
                }
                if particular.is_none() {
                    no_particular = Some("初期値の特殊解が見つからないか、今の数値解と合いません".into());
                }
            }
            Err(e) => no_particular = Some(if e.is_empty() { "初期値で定数を決められません".into() } else { e }),
        }
    }
    Ok(Some((OdeAnswer { general, singular, particular, curves, method, no_particular }, rules)))
}

// ---------------------------------------------------------------- 書き出し

/// 和の 2 つの部分の LaTeX をつなぐ
pub(crate) fn join(a: String, b: String) -> String {
    if a.is_empty() {
        b
    } else if b.is_empty() {
        a
    } else if b.starts_with('-') {
        format!("{a}{b}")
    } else {
        format!("{a}+{b}")
    }
}

/// 式の LaTeX（x の多項式なら次数の高い順。$-x - 1$ を $-1 - x$ にしない）
fn part_latex(t: &Term, x: &str, st: &latex::Style) -> String {
    if !st.decimal && has(t, x) {
        if let Some(q) = super::poly::to_poly(t, x) {
            if q.deg() >= 1 {
                return super::commands::poly_text(&q, x, st).0;
            }
        }
    }
    latex::to_latex(t, st)
}

/// 陽の形の右辺: $C_1$ を含まない項 → $C_1$ を含む項の順（$x - 1 + C_1e^{-x}$）
fn explicit_latex(phi: &Term, x: &str, st: &latex::Style) -> String {
    let (free, with): (Vec<Term>, Vec<Term>) = terms(phi).into_iter().partition(|t| !has(t, C1));
    let a = if free.is_empty() { String::new() } else { part_latex(&add(free), x, st) };
    let b = if with.is_empty() { String::new() } else { part_latex(&add(with), x, st) };
    // C₁ の無い部分が負の符号で始まるなら、C₁ の項を先に（$C_1e^{x} - x - 1$、$C_1e^{2x} - 2$）
    let s = if a.starts_with('-') && !b.is_empty() && !b.starts_with('-') { join(b, a) } else { join(a, b) };
    if s.is_empty() {
        "0".into()
    } else {
        s
    }
}

/// 特殊解の右辺: 一般解の項の並びのまま、C₁ の項に値 c を入れる（$x - 1 + 2e^{-x}$。項がまとまってしまうなら全体を書き出す）
fn particular_latex(general: &Term, c: &Term, x: &str, st: &latex::Style) -> String {
    let (free, with): (Vec<Term>, Vec<Term>) = terms(general).into_iter().partition(|t| !has(t, C1));
    let whole = tidy_signs(&super::diff::subst(general, C1, c));
    // 全体を書き出すときは、和の符号を変えた形と比べて負の符号の少ない・短い方（$\frac{1}{1 - x}$）
    let whole_latex = || {
        let a = explicit_latex(&whole, x, st);
        match flip_sum(&whole).map(|t| explicit_latex(&t, x, st)) {
            Some(b) if (b.matches('-').count(), b.len()) < (a.matches('-').count(), a.len()) => b,
            _ => a,
        }
    };
    if free.is_empty() || with.is_empty() {
        return whole_latex();
    }
    let (a, b) = (add(free), super::diff::subst(&add(with), C1, c));
    if b.is_zero() || terms(&whole).len() != terms(&a).len() + terms(&b).len() {
        return whole_latex();
    }
    let (a, b) = (part_latex(&a, x, st), part_latex(&b, x, st));
    if a.starts_with('-') && !b.starts_with('-') {
        join(b, a)
    } else {
        join(a, b)
    }
}

/// 単項式の因子としての文字 s の次数（$x^2y$ の x は 2。関数の中の s は数えない）
fn degree_in(t: &Term, s: &str) -> i64 {
    let fs = match t {
        Term::Mul(v) => v.clone(),
        o => vec![o.clone()],
    };
    fs.iter()
        .map(|f| match f {
            Term::Sym(n) if n == s => 1,
            Term::Pow(b, e) if matches!(&**b, Term::Sym(n) if n == s) => e.as_rat().and_then(num::as_int).and_then(|k| i64::try_from(&k).ok()).unwrap_or(0),
            _ => 0,
        })
        .sum()
}

/// 陰の形の左辺: 項を x の次数の高い順、同じなら y の次数の高い順に（$x^2y + x + y^2 = C_1$。∫M dx の項が先に来る。計画の形）
fn implicit_lhs_latex(t: &Term, x: &str, y: &str, st: &latex::Style) -> String {
    let Term::Add(v) = t else { return latex::to_latex(t, st) };
    let mut order: Vec<&Term> = v.iter().collect();
    order.sort_by_key(|u| (-degree_in(u, x), -degree_in(u, y)));
    let mut parts: Vec<String> = order.into_iter().map(|u| latex::to_latex(u, st)).collect();
    if parts[0].starts_with('-') {
        if let Some(i) = parts.iter().position(|q| !q.starts_with('-')) {
            let q = parts.remove(i);
            parts.insert(0, q);
        }
    }
    parts.into_iter().fold(String::new(), join)
}

/// 解の LaTeX（`y = …`・`F = C_1`）
fn sol_latex(s: &Sol, y: &str, x: &str, st: &latex::Style) -> String {
    match s {
        Sol::Explicit(phi) => format!("{y}={}", explicit_latex(phi, x, st)),
        Sol::Implicit { lhs, rhs, .. } => format!("{}={}", implicit_lhs_latex(lhs, x, y, st), explicit_latex(rhs, x, st)),
    }
}

/// 答えの LaTeX と、エンジンの文字列（陽の形の特殊解、無ければ陽の形の一般解の右辺。陰の形は空）
pub fn answer_latex(p: &Problem, a: &OdeAnswer) -> (String, String) {
    let st = latex::Style { decimal: p.decimal, input: false };
    let (x, y) = (p.x.as_str(), p.y.as_str());
    let mut gen = sol_latex(&a.general, y, x, &st);
    for s in &a.singular {
        gen.push_str(&format!(",\\ {y}={}", explicit_latex(s, x, &st)));
    }
    match &a.particular {
        Some((part, c)) => {
            let body = match (part, c, &a.general) {
                (Sol::Explicit(_), Some(c), Sol::Explicit(g)) => format!("{y}={}", particular_latex(g, c, x, &st)),
                _ => sol_latex(part, y, x, &st),
            };
            let engine = match part {
                Sol::Explicit(phi) => latex::to_engine(phi),
                _ => String::new(),
            };
            (format!("{body}\\quad\\left(\\text{{一般解 }}{gen}\\right)"), engine)
        }
        None => {
            let engine = match &a.general {
                Sol::Explicit(phi) => latex::to_engine(phi),
                _ => String::new(),
            };
            (gen, engine)
        }
    }
}

/// 「行に追加」で足す行の LaTeX: 特殊解があればそれ、無ければ一般解（失う解は入れない。$C_1$ は足した行でスライダーになる。D7）。
/// 未知関数が y・独立変数が x の行だけ（`x′ = …` の解は横の座標の式でないので足さない）
pub fn row_latex(p: &Problem, a: &OdeAnswer) -> Option<String> {
    if p.x != "x" || p.y != "y" {
        return None;
    }
    let st = latex::Style { decimal: p.decimal, input: true };
    let (x, y) = (p.x.as_str(), p.y.as_str());
    Some(match (&a.particular, &a.general) {
        (Some((Sol::Explicit(_), Some(c))), Sol::Explicit(g)) => format!("{y}={}", particular_latex(g, c, x, &st)),
        (Some((part, _)), _) => sol_latex(part, y, x, &st),
        (None, g) => sol_latex(g, y, x, &st),
    })
}

/// 描き替えの解曲線の数の上限（初期値のリストの値。今の道の組み合わせの上限 64 より小さくする）
const MAX_CURVES: usize = 16;

/// 描き替え（文書 8 の OD2）に渡す、陽の形の特殊解の一覧。1 行に 1 本で、タブ区切りの
/// 「未知関数, 独立変数, x₀, y₀, φ のエンジンの文字列, `y = φ` の LaTeX」（x₀・y₀ は f64 の 10 進。今の道の初期値と値で突き合わせる）
pub fn plot_spec(p: &Problem, a: &OdeAnswer) -> String {
    let st = latex::Style { decimal: p.decimal, input: false };
    let mut out = String::new();
    for (x0, y0, phi, c) in &a.curves {
        let (Some(x0f), Some(y0f)) = (real_value(x0), real_value(y0)) else { continue };
        let engine = latex::to_engine(phi);
        if engine.contains(['\t', '\n']) || has(phi, C1) {
            continue;
        }
        let body = match (c, &a.general) {
            (Some(c), Sol::Explicit(g)) => particular_latex(g, c, &p.x, &st),
            _ => explicit_latex(phi, &p.x, &st),
        };
        out.push_str(&format!("{}\t{}\t{x0f:?}\t{y0f:?}\t{engine}\t{}={}\n", p.y, p.x, p.y, body.replace(['\t', '\n'], " ")));
    }
    out
}

/// 常微分方程式の行（1 階・1 本）なら、その答え。そうでなければ None（ほかの道に任せる）
/// どこでも定義されて滑らかな式か（数・文字の和と積、自然数のべき、正の数のべき、$e^x$・$\sin$・$\cos$・$\sinh$・$\cosh$）
pub(crate) fn entire(t: &Term) -> bool {
    if t.is_number() {
        return !t.has_division_by_zero();
    }
    match t {
        Term::Sym(_) => true,
        Term::Add(v) | Term::Mul(v) => v.iter().all(entire),
        Term::Pow(b, e) => match e.as_rat() {
            Some(e) => e.is_int() && *e >= Rat::ZERO && entire(b),
            None => real_value(b).is_some_and(|v| v > 0.0) && entire(e),
        },
        Term::Fn(Func::Exp | Func::Sin | Func::Cos | Func::Sinh | Func::Cosh, v) => v.iter().all(entire),
        _ => false,
    }
}

/// 初期値で決まる解 $y=\varphi(x)$ と、それを使ってよい範囲
pub(crate) struct Solution {
    pub x: String,
    pub y: String,
    pub phi: Term,
    x0: Term,
    f: Term,
}

/// 陰の形 $\alpha y^2+g(x)=C$（$y'=\frac xy$ の $y^2-x^2=4$）の、初期値 $y(x_0)=y_0\ne0$ を通る解 $\pm\sqrt{(C-g)/\alpha}$
fn squared(p: &Problem, first: &Term, x0: &Term, y0: &Term) -> Result<Option<Term>, Stop> {
    let Some(powers) = y_powers(first, &p.y) else { return Ok(None) };
    let two = Rat::from(2);
    let alpha = powers.iter().find(|q| q.0 == two).map(|q| q.1.clone()).filter(|a| a.is_number());
    let (Some(alpha), Some(start)) = (alpha, real_value(y0).filter(|v| *v != 0.0)) else { return Ok(None) };
    if powers.iter().any(|q| !q.0.is_zero() && q.0 != two) {
        return Ok(None);
    }
    let Some(level) = at2(first, &p.x, x0, &p.y, y0) else { return Ok(None) };
    let rest = powers.iter().find(|q| q.0.is_zero()).map_or(Term::zero(), |q| q.1.clone());
    let inside = super::commands::expand(&div(sub(level, rest), alpha));
    let phi = call(Func::Sqrt, vec![inside]);
    let phi = if start < 0.0 { neg(phi) } else { phi };
    Ok((verify(p, &Sol::Explicit(phi.clone()))? != Checked::Failed).then_some(phi))
}

/// 行の初期値で決まる、陽の形の解
pub(crate) fn solution(source: &str, params: &crate::eval::Params, work: u64) -> Option<Solution> {
    let parsed = parse(source)?;
    let (r, _) = super::with_work_limit(work, || -> Result<Option<Solution>, Stop> {
        let p = parsed.problem(params)?;
        let Some((a, _)) = solve_problem(&p, source, params, &Budget::new(work))? else { return Ok(None) };
        let (Some((found, _)), Some((x0, y0))) = (a.particular, p.init.clone()) else { return Ok(None) };
        let phi = match found {
            Sol::Explicit(phi) => phi,
            // y² の 1 次式 αy² + g(x) = C は、初期値の符号の側の平方根
            Sol::Implicit { first, .. } => match squared(&p, &first, &x0, &y0)? {
                Some(phi) => phi,
                None => return Ok(None),
            },
        };
        Ok(Some(Solution { x: p.x, y: p.y, phi, x0, f: p.f }))
    });
    r.ok()?
}

/// 行の初期値で決まる、陰の形の解 $F(x,y)=0$ の左辺（文字は x と y。陽の形で解けたときは None）
pub(crate) fn relation(source: &str, params: &crate::eval::Params, work: u64) -> Option<Term> {
    let parsed = parse(source)?;
    let (r, _) = super::with_work_limit(work, || -> Result<Option<Term>, Stop> {
        let p = parsed.problem(params)?;
        let Some((a, _)) = solve_problem(&p, source, params, &Budget::new(work))? else { return Ok(None) };
        let Some((Sol::Implicit { lhs, rhs, .. }, _)) = a.particular else { return Ok(None) };
        Ok((p.x == "x" && p.y == "y").then(|| sub(lhs, rhs)))
    });
    r.ok()?
}

impl Solution {
    /// 初期値の点から限りなく先（`right` なら $+\infty$ の側）まで、この式がただ 1 つの解のまま続くと示せるか。
    /// 解の値が有界な所だけを調べる（区間 $[c,\infty)$ の上で、解・$f$・$\partial f/\partial y$ が連続で、値の範囲が有限）
    pub fn endless(&self, right: bool) -> bool {
        if entire(&self.phi) && entire(&self.f) {
            return true;
        }
        let Some(from) = real_value(&self.x0) else { return false };
        let Ok(slope) = super::diff::diff(&self.f, &self.y) else { return false };
        let program = |t: &Term, vars: &[&str]| crate::parser::parse(&latex::to_engine(t)).ok().and_then(|e| crate::eval::Program::compile(&e, vars).ok());
        let (Some(phi), Some(f), Some(slope)) = (program(&self.phi, &[&self.x]), program(&self.f, &[&self.x, &self.y]), program(&slope, &[&self.x, &self.y])) else { return false };
        // y' = f(y) は、進む向きに f の 0 点（平衡点）があれば、そこを越えられないので、どこまでも続く
        if super::diff::subst(&self.f, &self.x, &Term::int(7)) == self.f {
            if let Some(start) = real_value(&super::diff::subst(&self.phi, &self.x, &self.x0)) {
                let value = |lo: f64, hi: f64| f.eval_interval_dec(&[crate::interval::Interval::new(from, from), crate::interval::Interval::new(lo, hi)]);
                let steep = |lo: f64, hi: f64| slope.eval_interval_dec(&[crate::interval::Interval::new(from, from), crate::interval::Interval::new(lo, hi)]);
                let here = value(start, start);
                let way = if here.lo > 0.0 { 1.0 } else if here.hi < 0.0 { -1.0 } else { 0.0 } * if right { 1.0 } else { -1.0 };
                // 符号の変わらない 0 点（y' = −y² の 0）は、整数と半分の数で、値がちょうど 0 かを見る
                let half = (2.0 * start).round();
                let touch = (0..=200).map(|k| 0.5 * (half + way * f64::from(k))).filter(|e| (e - start) * way > 0.0).find(|e| {
                    let at = Term::Num(Rat::from((2.0 * *e) as i64) / Rat::from(2));
                    value(*e, *e).lo.abs() < 1e-9 && super::commands::expand(&super::diff::subst(&self.f, &self.y, &at)).is_zero()
                });
                if let Some(end) = touch.filter(|_| way != 0.0) {
                    let (lo, hi) = (start.min(end), start.max(end));
                    if value(lo, hi).dec >= Dec::Dac && steep(lo, hi).dec >= Dec::Dac {
                        return true;
                    }
                }
                let (mut step, mut last) = (1e-3 * (1.0 + start.abs()), 0.0);
                for _ in 0..60 {
                    // 1 歩の間に 0 点が 2 つあっても（y(1 − y) の 0 と 1）見落とさないように、間も見る
                    for part in 1..=32 {
                        let end = start + way * (last + (step - last) * f64::from(part) / 32.0);
                        let there = value(end, end);
                        if way != 0.0 && (here.lo > 0.0 && there.hi <= 0.0 || here.hi < 0.0 && there.lo >= 0.0) {
                            let (lo, hi) = (start.min(end), start.max(end));
                            return value(lo, hi).dec >= Dec::Dac && steep(lo, hi).dec >= Dec::Dac;
                        }
                    }
                    last = step;
                    step *= 1.7;
                }
            }
        }
        let sign = if right { 1.0 } else { -1.0 };
        let mut far = 1.0;
        for _ in 0..12 {
            let edge = from + sign * far;
            let x = if right { crate::interval::Interval::new(edge, f64::INFINITY) } else { crate::interval::Interval::new(f64::NEG_INFINITY, edge) };
            let y = phi.eval_interval_dec(&[x]);
            let whole = y.dec >= Dec::Dac && y.lo.is_finite() && y.hi.is_finite() && [&f, &slope].iter().all(|g| {
                let v = g.eval_interval_dec(&[x, crate::interval::Interval::new(y.lo, y.hi)]);
                v.dec >= Dec::Dac && v.lo.is_finite() && v.hi.is_finite()
            });
            if whole {
                return self.reaches(Some(edge));
            }
            far *= 2.0;
        }
        false
    }

    /// 初期値の点から `to`（None ならどの点でも）まで、この式がただ 1 つの解のまま続くと示せるか。
    /// $f(x,y)$ と $\partial f/\partial y$ が、解の通る箱の全部で連続なら、解は 1 つしかない（ピカールの定理）
    pub fn reaches(&self, to: Option<f64>) -> bool {
        if entire(&self.phi) && entire(&self.f) {
            return true;
        }
        let (Some(to), Some(from)) = (to, real_value(&self.x0)) else { return false };
        let Ok(slope) = super::diff::diff(&self.f, &self.y) else { return false };
        let program = |t: &Term, vars: &[&str]| crate::parser::parse(&latex::to_engine(t)).ok().and_then(|e| crate::eval::Program::compile(&e, vars).ok());
        let (Some(phi), Some(f), Some(slope)) = (program(&self.phi, &[&self.x]), program(&self.f, &[&self.x, &self.y]), program(&slope, &[&self.x, &self.y])) else { return false };
        let smooth = |lo: f64, hi: f64| {
            let x = crate::interval::Interval::new(lo, hi);
            let y = phi.eval_interval_dec(&[x]);
            y.dec == Dec::Com && [&f, &slope].iter().all(|g| g.eval_interval_dec(&[x, crate::interval::Interval::new(y.lo, y.hi)]).dec == Dec::Com)
        };
        // 端の丸めの分だけ広げて、箱を半分にしていく
        let slack = 1e-12 * (1.0 + from.abs().max(to.abs()));
        let mut todo = vec![(from.min(to) - slack, from.max(to) + slack)];
        let mut left = 4096;
        while let Some((lo, hi)) = todo.pop() {
            left -= 1;
            if smooth(lo, hi) {
                continue;
            }
            let mid = 0.5 * (lo + hi);
            if left <= 0 || hi - lo < 4.0 * slack {
                return false;
            }
            todo.extend([(lo, mid), (mid, hi)]);
        }
        true
    }
}

pub fn report(source: &str, params: &crate::eval::Params, work: u64) -> Option<Report> {
    let parsed = parse(source)?;
    let (r, used) = super::with_work_limit(work, || -> Result<Option<(Problem, OdeAnswer, Vec<&'static str>)>, Stop> {
        let p = parsed.problem(params)?;
        let budget = Budget::new(work);
        Ok(solve_problem(&p, source, params, &budget)?.map(|(a, r)| (p, a, r)))
    });
    let mut rep = Report { work: used, equation: true, ..Report::new(Outcome::NotFound(String::new())) };
    match r {
        Ok(Some((p, a, rules))) => {
            let (latex, engine) = answer_latex(&p, &a);
            if let Some(row) = row_latex(&p, &a) {
                rep.input_latex = row;
                rep.add_row = true;
            }
            rep.decimal = p.decimal;
            rep.ode_plot = plot_spec(&p, &a);
            rep.latex = latex;
            rep.engine = engine;
            rep.rules = rules;
            if a.no_particular.is_some() {
                rep.rules.push("常微分方程式: 初期値の特殊解は出さない");
            }
            let t = match a.particular.as_ref().map(|q| &q.0).unwrap_or(&a.general) {
                Sol::Explicit(phi) => phi.clone(),
                Sol::Implicit { lhs, rhs, .. } => sub(lhs.clone(), rhs.clone()),
            };
            rep.outcome = Outcome::Found(t);
        }
        Ok(None) => rep.outcome = Outcome::NotFound("この形の微分方程式の解き方が見つかりません".into()),
        Err(Stop::TimeUp) => rep.outcome = Outcome::NotFound("時間切れ".into()),
        Err(Stop::NotFound(s)) => rep.outcome = Outcome::NotFound(s),
        Err(Stop::NotExist(s)) => rep.outcome = Outcome::NotExist(s),
    }
    Some(rep)
}
