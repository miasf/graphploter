//! 2 階以上の線形の常微分方程式と、定数係数の連立（計画 `docs/plan-exact-areas.md` の OD1）。
//!
//! 1 階・1 本の行は [`super::ode`]（OD0）が受ける。ここは次の行:
//! - **1 本の n 階（2〜4 階）の線形**: $\sum_k c_k(x)y^{(k)} = f(x)$ で、$c_k/c_n$ が定数（定数係数）か $c_k/c_n = a_kx^{k-n}$（オイラー型。$x = e^u$）
//!   1. 特性方程式（オイラー型は $\sum a_k r(r-1)\cdots(r-k+1)$）を有理数の上で因数分解し、根を根号で（[`char_units`]）。
//!      実根は $e^{\lambda x}$、共役な複素数の根 $a \pm bi$ は $e^{ax}\cos bx$・$e^{ax}\sin bx$、重根は $x^j$ を掛ける
//!   2. 右辺が「多項式 × 指数関数 × 三角関数・双曲線関数」の和なら、未定係数法を演算子で:
//!      $e^{\lambda x}$ の部分は $p(D + \lambda)Q = R$ を $D$ のべき級数の逆で解く（$\lambda$ が $m$ 重の根なら $D^{-m}$。共鳴で $x^m$ が掛かる）
//!   3. それ以外の右辺は、2 階なら定数変化法（ロンスキアンはアーベルの公式。積分は IG0）
//! - **連立の定数係数** $\mathbf x' = A\mathbf x + \mathbf b(t)$（行ごとに `x' = …`。高い階の行は状態に直す）: 固有値とジョルダン鎖（LA1）で
//!   $e^{\lambda t}\left(\mathbf v_i + t\mathbf v_{i-1} + \cdots\right)$、複素数の固有値は実部と虚部。右辺は未定係数法（$(\lambda I - A)$ が正則なとき）
//!
//! 初期値（同じ点の $y(x_0), y'(x_0), \ldots$）は、基底を $x - x_0$ にずらして（定数係数の解の空間はずらしても同じ）、
//! 根号の体（[`QRad`]）の上の連立 1 次方程式で定数を決める。点が違う条件（境界値問題）は、式の行列式（クラメルの公式）で。
//! 照らし合わせ: 一般解を方程式に入れて記号で 0（[`super::zero_test`]。$C_k$ は文字のまま）、示せなければ値で。
//! 特殊解は今の数値解（ドルマン・プリンス法）と 5 点で比べる

use super::algebraic::{self, QRad};
use super::num::{self, Int, Rat};
use super::poly::{self, Poly};
use super::term::{self, add, call, div, mul, neg, pow, split_coeff, sub, Atom, Term};
use super::zero_test::{self, Verdict};
use super::{ball, latex, Budget, Outcome, Report, Stop};
use crate::functions::Func;
use crate::parser::{Expr, Rel};

fn nf(s: impl Into<String>) -> Stop {
    Stop::NotFound(s.into())
}

fn has(t: &Term, x: &str) -> bool {
    super::integrate::has(t, x)
}

fn rat(n: i64) -> Rat {
    Rat::from(Int::from(n))
}

fn fact(n: usize) -> Rat {
    (1..=n).fold(Rat::ONE, |a, k| a * rat(k as i64))
}

fn terms_of(t: &Term) -> Vec<Term> {
    match t {
        Term::Add(v) => v.clone(),
        o => vec![o.clone()],
    }
}

fn zero(t: &Term, x: &str) -> bool {
    zero_test::is_zero(t, x) == Verdict::Zero
}

/// 積分定数の名前 $C_k$（D7）
fn constant(k: usize) -> Term {
    Term::Sym(format!("C_{k}"))
}

// ---------------------------------------------------------------- ガウスの有理数 Q(i)

/// $a + bi$（$a, b$ は有理数）
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct G {
    pub re: Rat,
    pub im: Rat,
}

impl G {
    pub fn new(re: Rat, im: Rat) -> G {
        G { re, im }
    }
    pub fn real(re: Rat) -> G {
        G { re, im: Rat::ZERO }
    }
    pub fn zero() -> G {
        G::real(Rat::ZERO)
    }
    pub fn one() -> G {
        G::real(Rat::ONE)
    }
    pub fn is_zero(&self) -> bool {
        self.re.is_zero() && self.im.is_zero()
    }
    pub fn add(&self, o: &G) -> G {
        G::new(self.re.clone() + &o.re, self.im.clone() + &o.im)
    }
    pub fn sub(&self, o: &G) -> G {
        G::new(self.re.clone() - &o.re, self.im.clone() - &o.im)
    }
    pub fn neg(&self) -> G {
        G::new(-self.re.clone(), -self.im.clone())
    }
    pub fn mul(&self, o: &G) -> G {
        G::new(self.re.clone() * &o.re - self.im.clone() * &o.im, self.re.clone() * &o.im + self.im.clone() * &o.re)
    }
    pub fn scale(&self, q: &Rat) -> G {
        G::new(self.re.clone() * q, self.im.clone() * q)
    }
    pub fn conj(&self) -> G {
        G::new(self.re.clone(), -self.im.clone())
    }
    pub fn inv(&self) -> Option<G> {
        let n = self.re.clone() * &self.re + self.im.clone() * &self.im;
        if n.is_zero() {
            return None;
        }
        Some(G::new(self.re.clone() / &n, -self.im.clone() / &n))
    }
}

// ---------------------------------------------------------------- 指数多項式 Σ c u^k e^{λu}

/// $\sum c\,u^k e^{\lambda u}$（$\lambda$・$c$ はガウスの有理数）。未定係数法の右辺とラプラス変換の表に使う
#[derive(Clone, Debug, Default)]
pub(crate) struct ExpPoly(pub Vec<(u32, G, G)>);

impl ExpPoly {
    pub fn one() -> ExpPoly {
        ExpPoly(vec![(0, G::zero(), G::one())])
    }
    pub fn push(&mut self, k: u32, lam: G, c: G) {
        if c.is_zero() {
            return;
        }
        match self.0.iter_mut().find(|e| e.0 == k && e.1 == lam) {
            Some(e) => e.2 = e.2.add(&c),
            None => self.0.push((k, lam, c)),
        }
        self.0.retain(|e| !e.2.is_zero());
    }
    pub fn mul(&self, o: &ExpPoly) -> ExpPoly {
        let mut out = ExpPoly::default();
        for (k1, l1, c1) in &self.0 {
            for (k2, l2, c2) in &o.0 {
                out.push(k1 + k2, l1.add(l2), c1.mul(c2));
            }
        }
        out
    }
    fn pow(&self, n: u32) -> ExpPoly {
        let mut acc = ExpPoly::one();
        for _ in 0..n {
            acc = acc.mul(self);
        }
        acc
    }
    /// 指数の λ の並び（重なりなし）
    pub fn rates(&self) -> Vec<G> {
        let mut out: Vec<G> = Vec::new();
        for (_, l, _) in &self.0 {
            if !out.contains(l) {
                out.push(l.clone());
            }
        }
        out
    }
    /// λ の部分の多項式 $R(u) = \sum c_k u^k$ の係数（低い次数から）
    pub fn poly_at(&self, lam: &G) -> Vec<G> {
        let deg = self.0.iter().filter(|e| e.1 == *lam).map(|e| e.0).max().unwrap_or(0) as usize;
        let mut r = vec![G::zero(); deg + 1];
        for (k, l, c) in &self.0 {
            if l == lam {
                r[*k as usize] = r[*k as usize].add(c);
            }
        }
        r
    }
}

/// 中身が x の 1 次式 $a x + c$ なら $(a, c)$（$a$ は有理数）
pub(crate) fn linear_in(t: &Term, x: &str) -> Option<(Rat, Term)> {
    let b = super::diff::subst(t, x, &Term::zero());
    let a1 = super::diff::subst(t, x, &Term::one());
    let a = sub(a1, b.clone()).as_rat()?.clone();
    let back = add(vec![mul(vec![Term::Num(a.clone()), Term::Sym(x.into())]), b.clone()]);
    sub(t.clone(), back).is_zero().then_some((a, b))
}

/// $\cos bu$・$\sin bu$・$\cosh bu$・$\sinh bu$ を指数関数の和に
fn trig_exppoly(f: Func, b: &Rat) -> Option<ExpPoly> {
    let half = Rat::ONE / rat(2);
    let mut e = ExpPoly::default();
    let (p, m) = (b.clone(), -b.clone());
    match f {
        Func::Cos => {
            e.push(0, G::new(Rat::ZERO, p), G::real(half.clone()));
            e.push(0, G::new(Rat::ZERO, m), G::real(half));
        }
        Func::Sin => {
            // (e^{ibu} − e^{−ibu}) / (2i)
            e.push(0, G::new(Rat::ZERO, p), G::new(Rat::ZERO, -half.clone()));
            e.push(0, G::new(Rat::ZERO, m), G::new(Rat::ZERO, half));
        }
        Func::Cosh => {
            e.push(0, G::real(p), G::real(half.clone()));
            e.push(0, G::real(m), G::real(half));
        }
        Func::Sinh => {
            e.push(0, G::real(p), G::real(half.clone()));
            e.push(0, G::real(m), G::real(-half));
        }
        _ => return None,
    }
    Some(e)
}

/// $\ln x$・$\ln\lvert x\rvert$ の中身か
fn is_log_arg(t: &Term, x: &str) -> bool {
    matches!(t, Term::Sym(s) if s == x) || matches!(t, Term::Fn(Func::Abs, a) if a.len() == 1 && matches!(&a[0], Term::Sym(s) if s == x))
}

/// $\ln x$ を $\ln\lvert x\rvert$ に（オイラー型の右辺。$x > 0$ で同じ値。解は $u = \ln\lvert x\rvert$ で書くので、確かめも同じ形で）
fn abs_logs(t: &Term, x: &str) -> Term {
    match t {
        Term::Fn(Func::Ln, a) if a.len() == 1 && matches!(&a[0], Term::Sym(s) if s == x) => call(Func::Ln, vec![call(Func::Abs, a.clone())]),
        Term::Num(_) | Term::Atom(_) | Term::Sym(_) => t.clone(),
        Term::Add(a) => add(a.iter().map(|y| abs_logs(y, x)).collect()),
        Term::Mul(a) => mul(a.iter().map(|y| abs_logs(y, x)).collect()),
        Term::Pow(b, e) => pow(abs_logs(b, x), abs_logs(e, x)),
        Term::Fn(f, a) => call(*f, a.iter().map(|y| abs_logs(y, x)).collect()),
        Term::Tuple(a) => Term::Tuple(a.iter().map(|y| abs_logs(y, x)).collect()),
        Term::List(a) => Term::List(a.iter().map(|y| abs_logs(y, x)).collect()),
        Term::Matrix(r, c, a) => Term::Matrix(*r, *c, a.iter().map(|y| abs_logs(y, x)).collect()),
    }
}

/// x を含む因子 1 つを指数多項式に（オイラー型は $u = \ln\lvert x\rvert$ の上で: $x^q = e^{qu}$）。$e^{ax + c}$ の $e^c$ は 2 つ目
pub(crate) fn factor_exppoly(f: &Term, x: &str, euler: bool) -> Option<(ExpPoly, Option<Term>)> {
    let xs = Term::Sym(x.into());
    let single = |k: u32, lam: G| {
        let mut e = ExpPoly::default();
        e.push(k, lam, G::one());
        e
    };
    if let Term::Pow(b, e) = f {
        if let Some(n) = e.as_rat().and_then(num::as_int).and_then(|n| u32::try_from(&n).ok()).filter(|n| (1..=12).contains(n)) {
            if **b != xs && **b != Term::Atom(Atom::E) {
                let (p, c) = factor_exppoly(b, x, euler)?;
                return Some((p.pow(n), c.map(|c| pow(c, Term::int(n as i64)))));
            }
        }
    }
    if euler {
        return match f {
            Term::Sym(s) if s == x => Some((single(0, G::one()), None)),
            Term::Pow(b, e) if **b == xs => Some((single(0, G::real(e.as_rat()?.clone())), None)),
            Term::Fn(Func::Ln, a) if a.len() == 1 && is_log_arg(&a[0], x) => Some((single(1, G::zero()), None)),
            Term::Fn(g @ (Func::Sin | Func::Cos), a) if a.len() == 1 => {
                let (b, body) = split_coeff(&a[0]);
                match &body {
                    Term::Fn(Func::Ln, w) if w.len() == 1 && is_log_arg(&w[0], x) => Some((trig_exppoly(*g, &b)?, None)),
                    _ => None,
                }
            }
            _ => None,
        };
    }
    match f {
        Term::Sym(s) if s == x => Some((single(1, G::zero()), None)),
        Term::Pow(b, e) if **b == xs => {
            let n = e.as_rat().and_then(num::as_int).and_then(|n| u32::try_from(&n).ok())?;
            Some((single(n, G::zero()), None))
        }
        Term::Pow(b, e) if **b == Term::Atom(Atom::E) => {
            let (a, c) = linear_in(e, x)?;
            Some((single(0, G::real(a)), (!c.is_zero()).then(|| pow(Term::Atom(Atom::E), c))))
        }
        Term::Fn(Func::Exp, a) if a.len() == 1 => {
            let (r, c) = linear_in(&a[0], x)?;
            Some((single(0, G::real(r)), (!c.is_zero()).then(|| pow(Term::Atom(Atom::E), c))))
        }
        Term::Fn(g @ (Func::Sin | Func::Cos | Func::Sinh | Func::Cosh), a) if a.len() == 1 => {
            let (b, c) = linear_in(&a[0], x)?;
            if !c.is_zero() {
                return None;
            }
            Some((trig_exppoly(*g, &b)?, None))
        }
        _ => None,
    }
}

/// 式を「定数の式 × 指数多項式」の和に（項ごと。書けなければ None）
pub(crate) fn exppoly_terms(f: &Term, x: &str, euler: bool) -> Option<Vec<(Term, ExpPoly)>> {
    let e = super::commands::expand(f);
    let mut out = Vec::new();
    for t in terms_of(&e) {
        if t.is_zero() {
            continue;
        }
        let (q, rest) = split_coeff(&t);
        let fs = match &rest {
            Term::Mul(v) => v.clone(),
            o => vec![o.clone()],
        };
        let mut konst = vec![Term::Num(q)];
        let mut ep = ExpPoly::one();
        for g in fs {
            if g.is_one() {
                continue;
            }
            if !has(&g, x) {
                konst.push(g);
                continue;
            }
            let (p, c) = factor_exppoly(&g, x, euler)?;
            if let Some(c) = c {
                konst.push(c);
            }
            ep = ep.mul(&p);
        }
        out.push((mul(konst), ep));
    }
    Some(out)
}

/// $p(s + \lambda) = \sum_k c_k s^k$ の係数（テイラーのずらし）
fn shifted(p: &[Rat], lam: &G) -> Vec<G> {
    let mut b: Vec<G> = p.iter().map(|q| G::real(q.clone())).collect();
    let n = b.len();
    for i in 0..n {
        for j in (i..n.saturating_sub(1)).rev() {
            let t = b[j + 1].mul(lam);
            b[j] = b[j].add(&t);
        }
    }
    b
}

/// 多項式（係数は低い次数から）の j 回の微分
fn deriv_poly(r: &[G], j: usize) -> Vec<G> {
    if j >= r.len() {
        return vec![G::zero()];
    }
    (j..r.len()).map(|k| r[k].scale(&(fact(k) / fact(k - j)))).collect()
}

/// $p(D)\left(e^{\lambda u}Q(u)\right) = e^{\lambda u}R(u)$ の多項式 Q（$p(D + \lambda)Q = R$。$\lambda$ が m 重の根なら $Q$ は $u^m$ から始まる）
fn solve_operator(p: &[Rat], lam: &G, r: &[G]) -> Vec<G> {
    let c = shifted(p, lam);
    let m = c.iter().position(|g| !g.is_zero()).unwrap_or(0);
    let g: Vec<G> = c[m..].to_vec();
    let d = r.len() - 1;
    // h = 1/g（D のべき級数。d 次まで）
    let h0 = g[0].inv().unwrap_or_else(G::zero);
    let mut h = vec![G::zero(); d + 1];
    h[0] = h0.clone();
    for i in 1..=d {
        let mut s = G::zero();
        for l in 1..=i.min(g.len() - 1) {
            s = s.add(&g[l].mul(&h[i - l]));
        }
        h[i] = s.neg().mul(&h0);
    }
    let mut s = vec![G::zero(); d + 1];
    for (j, hj) in h.iter().enumerate() {
        for (k, c) in deriv_poly(r, j).iter().enumerate() {
            if k <= d {
                s[k] = s[k].add(&hj.mul(c));
            }
        }
    }
    // D^{−m}: m 回積分する（積分定数は 0）
    let mut q = vec![G::zero(); d + 1 + m];
    for (k, c) in s.iter().enumerate() {
        q[k + m] = c.scale(&(fact(k) / fact(k + m)));
    }
    q
}

// ---------------------------------------------------------------- 特性方程式の根

/// 根号の体の上の複素数 (実部, 虚部)
type Cq = (QRad, QRad);

fn q0() -> QRad {
    QRad::rational(Rat::ZERO)
}

fn q1() -> QRad {
    QRad::rational(Rat::ONE)
}

fn qpow(a: &QRad, n: usize) -> QRad {
    (0..n).fold(q1(), |acc, _| acc.mul(a))
}

fn cpow(z: &Cq, n: usize) -> Cq {
    let mut acc = (q1(), q0());
    for _ in 0..n {
        acc = (acc.0.mul(&z.0).sub(&acc.1.mul(&z.1)), acc.0.mul(&z.1).add(&acc.1.mul(&z.0)));
    }
    acc
}

/// 根の種類
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Root {
    /// 実数の根 λ: $e^{\lambda u}$
    Real(QRad),
    /// 共役な複素数の根 $a \pm bi$（$b > 0$）: $e^{au}\cos bu$・$e^{au}\sin bu$
    Complex(QRad, QRad),
    /// 実数の共役な根 $a \pm c$（$c = \sqrt d$）を双曲線関数で: $e^{au}\cosh cu$・$e^{au}\sinh cu$（逆ラプラス変換の形）
    Hyper(QRad, QRad),
}

/// 基底の核の種類
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    Exp,
    Cos,
    Sin,
    Cosh,
    Sinh,
}

/// 根 1 つ（共役の組は 1 つ）と重複度
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Unit {
    pub root: Root,
    pub mult: usize,
}

/// 独立変数の置き方: 定数係数は $u = x - x_0$ と $e^{\lambda u}$、オイラー型は $u = \ln\lvert X\rvert$ と $X^\lambda$（$X = x/x_0$）
#[derive(Clone, Debug)]
pub(crate) struct Ind {
    euler: bool,
    pub u: Term,
    big_x: Term,
}

impl Ind {
    pub fn new(euler: bool, x: &str, x0: Option<&Term>) -> Ind {
        let xs = Term::Sym(x.into());
        if euler {
            let bx = match x0 {
                Some(a) if !a.is_one() => div(xs, a.clone()),
                _ => xs,
            };
            let u = call(Func::Ln, vec![call(Func::Abs, vec![bx.clone()])]);
            Ind { euler, u, big_x: bx }
        } else {
            let u = match x0 {
                Some(a) if !a.is_zero() => sub(xs.clone(), a.clone()),
                _ => xs.clone(),
            };
            Ind { euler, u, big_x: xs }
        }
    }
    fn exp(&self, lam: &Term) -> Term {
        if lam.is_zero() {
            return Term::one();
        }
        if self.euler {
            pow(self.big_x.clone(), lam.clone())
        } else {
            pow(Term::Atom(Atom::E), mul(vec![lam.clone(), self.u.clone()]))
        }
    }
}

impl Unit {
    pub fn dim(&self) -> usize {
        match self.root {
            Root::Real(_) => self.mult,
            _ => 2 * self.mult,
        }
    }
    /// 核の並び（定数 $C_k$ の順）: 実根は $u^j e^{\lambda u}$、複素数は $\cos$ の $u^j$ → $\sin$ の $u^j$
    pub fn kernels(&self) -> Vec<(usize, Part)> {
        let m = self.mult;
        match self.root {
            Root::Real(_) => (0..m).map(|j| (j, Part::Exp)).collect(),
            Root::Complex(..) => (0..m).map(|j| (j, Part::Cos)).chain((0..m).map(|j| (j, Part::Sin))).collect(),
            Root::Hyper(..) => (0..m).map(|j| (j, Part::Cosh)).chain((0..m).map(|j| (j, Part::Sinh))).collect(),
        }
    }
    fn rate(&self) -> &QRad {
        match &self.root {
            Root::Real(l) => l,
            Root::Complex(a, _) | Root::Hyper(a, _) => a,
        }
    }
    fn wave(&self, part: Part, ind: &Ind) -> Term {
        let arg = |b: &QRad| mul(vec![b.to_term(), ind.u.clone()]);
        match (&self.root, part) {
            (Root::Complex(_, b), Part::Cos) => call(Func::Cos, vec![arg(b)]),
            (Root::Complex(_, b), Part::Sin) => call(Func::Sin, vec![arg(b)]),
            (Root::Hyper(_, c), Part::Cosh) => call(Func::Cosh, vec![arg(c)]),
            (Root::Hyper(_, c), Part::Sinh) => call(Func::Sinh, vec![arg(c)]),
            _ => Term::one(),
        }
    }
    /// 核の式
    pub fn kernel(&self, j: usize, part: Part, ind: &Ind) -> Term {
        mul(vec![pow(ind.u.clone(), Term::int(j as i64)), ind.exp(&self.rate().to_term()), self.wave(part, ind)])
    }
    /// 核 $u^j\cdot(\ldots)$ の k 階の微分の $u = 0$ での値
    pub fn deriv_at0(&self, j: usize, part: Part, k: usize) -> QRad {
        if k < j {
            return q0();
        }
        let w = fact(k) / fact(k - j);
        let m = k - j;
        match (&self.root, part) {
            (Root::Real(l), _) => qpow(l, m).scale(&w),
            (Root::Complex(a, b), p) => {
                let z = cpow(&(a.clone(), b.clone()), m);
                (if p == Part::Cos { z.0 } else { z.1 }).scale(&w)
            }
            (Root::Hyper(a, c), p) => {
                let (s1, s2) = (qpow(&a.add(c), m), qpow(&a.sub(c), m));
                let half = Rat::ONE / rat(2);
                (if p == Part::Cosh { s1.add(&s2) } else { s1.sub(&s2) }).scale(&(w * half))
            }
        }
    }
}

/// 特性多項式の根（並び: 実根 → 複素数の組。それぞれ絶対値の小さい順、同じなら正を先に。根号の実根の組 $a \pm \sqrt d$ は並べて + を先に）。
/// 根を根号の体で書けなければ None。`hyperbolic` なら実根の組 $a \pm \sqrt d$ を双曲線関数の 1 つにする
pub(crate) fn char_units(p: &Poly, hyperbolic: bool, budget: &Budget) -> Result<Option<Vec<Unit>>, Stop> {
    if p.deg() < 1 {
        return Ok(Some(Vec::new()));
    }
    let fac = poly::factor(p, budget);
    if !fac.complete {
        return Err(Stop::TimeUp);
    }
    let mut items: Vec<((u8, f64, f64, u8), Vec<Unit>)> = Vec::new();
    let key_real = |v: f64| (0u8, v.abs(), 0.0, u8::from(v < 0.0));
    for (f, k) in &fac.factors {
        let f = f.monic();
        let c = &f.0;
        let m = *k as usize;
        match f.deg() {
            1 => {
                let l = QRad::rational(-c[0].clone());
                items.push((key_real(l.approx()), vec![Unit { root: Root::Real(l), mult: m }]));
            }
            2 => {
                let a = -c[1].clone() / rat(2);
                let d = a.clone() * &a - &c[0];
                let qa = QRad::rational(a.clone());
                if num::sign(&d) > 0 {
                    let Some(r) = QRad::sqrt_rational(&d) else { return Ok(None) };
                    let plus = qa.add(&r);
                    if hyperbolic {
                        items.push((key_real(plus.approx()), vec![Unit { root: Root::Hyper(qa, r), mult: m }]));
                    } else {
                        let minus = qa.sub(&r);
                        items.push((key_real(plus.approx()), vec![Unit { root: Root::Real(plus), mult: m }, Unit { root: Root::Real(minus), mult: m }]));
                    }
                } else {
                    let Some(r) = QRad::sqrt_rational(&-d) else { return Ok(None) };
                    let key = (1u8, qa.approx().abs(), r.approx(), u8::from(qa.approx() < 0.0));
                    items.push((key, vec![Unit { root: Root::Complex(qa, r), mult: m }]));
                }
            }
            4 if c[1].is_zero() && c[3].is_zero() && biquadratic(&c[2], &c[0]).is_some() => {
                // s⁴ + as² + b（b が有理数の平方で、s² が実数でない）: 根 ±α ± βi（y'''' + y = 0 の √2/2 ± √2/2 i）
                let (alpha, beta) = biquadratic(&c[2], &c[0]).unwrap_or_else(|| (q0(), q0()));
                for re in [alpha.clone(), alpha.scale(&-Rat::ONE)] {
                    let key = (1u8, re.approx().abs(), beta.approx(), u8::from(re.approx() < 0.0));
                    items.push((key, vec![Unit { root: Root::Complex(re, beta.clone()), mult: m }]));
                }
            }
            _ => {
                let Some(roots) = super::solve::irreducible_roots(&f, budget)? else { return Ok(None) };
                for root in roots {
                    let Some((re, im)) = term::re_im(&root) else { return Ok(None) };
                    let (Some(re), Some(im)) = (algebraic::of_term(&re), algebraic::of_term(&im)) else { return Ok(None) };
                    if im.is_zero() {
                        items.push((key_real(re.approx()), vec![Unit { root: Root::Real(re), mult: m }]));
                    } else if im.sign() > 0 {
                        let key = (1u8, re.approx().abs(), im.approx(), u8::from(re.approx() < 0.0));
                        items.push((key, vec![Unit { root: Root::Complex(re, im), mult: m }]));
                    }
                }
            }
        }
    }
    items.sort_by(|a, b| a.0 .0.cmp(&b.0 .0).then(a.0 .1.total_cmp(&b.0 .1)).then(a.0 .2.total_cmp(&b.0 .2)).then(a.0 .3.cmp(&b.0 .3)));
    Ok(Some(items.into_iter().flat_map(|i| i.1).collect()))
}

/// $s^4 + as^2 + b$ の根 $\pm\alpha \pm \beta i$ の $(\alpha, \beta)$（$\alpha, \beta > 0$）。$a^2 < 4b$ で $\sqrt b$ が有理数のときだけ:
/// $|s|^2 = \sqrt b$、$\alpha^2 = (\sqrt b - a/2)/2$、$\beta^2 = (\sqrt b + a/2)/2$
fn biquadratic(a: &Rat, b: &Rat) -> Option<(QRad, QRad)> {
    if a.clone() * a >= rat(4) * b {
        return None;
    }
    let r = QRad::sqrt_rational(b)?.to_term().as_rat()?.clone();
    let half_a = a.clone() / rat(2);
    let a2 = (r.clone() - &half_a) / rat(2);
    let b2 = (r + &half_a) / rat(2);
    if num::sign(&a2) <= 0 || num::sign(&b2) <= 0 {
        return None;
    }
    Some((QRad::sqrt_rational(&a2)?, QRad::sqrt_rational(&b2)?))
}

/// 根号の体の正方行列の逆行列（正則でなければ None）
pub(crate) fn qrad_inverse(m: &[Vec<QRad>]) -> Option<Vec<Vec<QRad>>> {
    let n = m.len();
    let mut a: Vec<Vec<QRad>> = m.iter().enumerate().map(|(i, row)| row.iter().cloned().chain((0..n).map(|j| if i == j { q1() } else { q0() })).collect()).collect();
    for col in 0..n {
        let p = (col..n).find(|&r| !a[r][col].is_zero())?;
        a.swap(col, p);
        let inv = a[col][col].inverse()?;
        for v in a[col].iter_mut() {
            *v = v.mul(&inv);
        }
        for r in 0..n {
            if r != col && !a[r][col].is_zero() {
                let f = a[r][col].clone();
                let pivot = a[col].clone();
                for (v, pv) in a[r].iter_mut().zip(&pivot) {
                    *v = v.sub(&f.mul(pv));
                }
            }
        }
    }
    Some(a.into_iter().map(|row| row[n..].to_vec()).collect())
}

// ---------------------------------------------------------------- 解の成分と書き出し

/// 解の 1 つの成分: 根のまとまりごとの、核の係数（核の並びは [`Unit::kernels`]）と、それ以外の部分（特殊解）
#[derive(Clone, Debug)]
pub(crate) struct Combo {
    pub coefs: Vec<Vec<Term>>,
    pub extra: Term,
}

/// 成分の式
pub(crate) fn combo_term(units: &[Unit], c: &Combo, ind: &Ind) -> Term {
    let mut parts = Vec::new();
    for (u, cs) in units.iter().zip(&c.coefs) {
        for ((j, p), k) in u.kernels().iter().zip(cs) {
            if !k.is_zero() {
                parts.push(mul(vec![k.clone(), u.kernel(*j, *p, ind)]));
            }
        }
    }
    parts.push(c.extra.clone());
    add(parts)
}

fn join_all(it: impl Iterator<Item = String>) -> String {
    it.fold(String::new(), super::ode::join)
}

/// 根 1 つぶんの LaTeX の部分（和の項として並べるもの）: $\left(C_1 + C_2x\right)e^{-x}$、$e^{-x}\left(C_1\cos2x + C_2\sin2x\right)$
fn unit_pieces(u: &Unit, cs: &[Term], ind: &Ind, st: &latex::Style) -> Vec<String> {
    let tex = |t: &Term| latex::to_latex(t, st);
    let ks = u.kernels();
    let poly_of = |part: Part| -> Vec<Term> {
        ks.iter().zip(cs).filter(|((_, p), c)| *p == part && !c.is_zero()).map(|((j, _), c)| mul(vec![c.clone(), pow(ind.u.clone(), Term::int(*j as i64))])).collect()
    };
    let e = ind.exp(&u.rate().to_term());
    match &u.root {
        Root::Real(_) => {
            let poly = poly_of(Part::Exp);
            if poly.is_empty() {
                return Vec::new();
            }
            if e.is_one() {
                return poly.iter().map(tex).collect();
            }
            if poly.len() == 1 {
                return vec![tex(&mul(vec![poly[0].clone(), e]))];
            }
            vec![format!("\\left({}\\right){}", join_all(poly.iter().map(tex)), tex(&e))]
        }
        Root::Complex(..) | Root::Hyper(..) => {
            let (pc, ps) = if matches!(u.root, Root::Complex(..)) { (Part::Cos, Part::Sin) } else { (Part::Cosh, Part::Sinh) };
            let mut inner: Vec<(String, Option<Term>)> = Vec::new();
            for part in [pc, ps] {
                let poly = poly_of(part);
                let w = u.wave(part, ind);
                match poly.len() {
                    0 => {}
                    1 => {
                        let t = mul(vec![poly[0].clone(), w]);
                        inner.push((tex(&t), Some(t)));
                    }
                    _ => inner.push((format!("\\left({}\\right){}", join_all(poly.iter().map(tex)), tex(&w)), None)),
                }
            }
            if inner.is_empty() {
                return Vec::new();
            }
            if e.is_one() {
                return inner.into_iter().map(|p| p.0).collect();
            }
            if let [(_, Some(t))] = inner.as_slice() {
                return vec![tex(&mul(vec![e, t.clone()]))];
            }
            vec![format!("{}\\left({}\\right)", tex(&e), join_all(inner.into_iter().map(|p| p.0)))]
        }
    }
}

/// 成分の LaTeX（同次解の部分を根の順に → 特殊解の部分）
pub(crate) fn combo_latex(units: &[Unit], c: &Combo, ind: &Ind, st: &latex::Style) -> String {
    let mut pieces = Vec::new();
    for (u, cs) in units.iter().zip(&c.coefs) {
        pieces.extend(unit_pieces(u, cs, ind, st));
    }
    if !c.extra.is_zero() {
        pieces.push(latex::to_latex(&c.extra, st));
    }
    let s = join_all(pieces.into_iter());
    if s.is_empty() {
        "0".into()
    } else {
        s
    }
}

// ---------------------------------------------------------------- 行を読む

/// 状態の文字: 0 階は名前そのもの、j 階は `#y1` のような書けない名前
fn state_sym(c: &str, j: usize) -> String {
    if j == 0 {
        c.to_string()
    } else {
        format!("#{c}{j}")
    }
}

/// 行の形
enum Kind {
    /// 1 本の n 階: 未知関数 y・独立変数 x・式の両辺
    Scalar { x: String, y: String, n: usize, lhs: Expr, rhs: Expr },
    /// 連立: 行ごとに (座標, 階, 右辺)。独立変数は t
    System { lines: Vec<(String, usize, Expr)> },
}

/// 行を読んだ形（式にする前）
pub struct Parsed {
    kind: Kind,
    conds: Vec<(String, u8, Expr, Expr)>,
}

/// 行が 2 階以上の常微分方程式（1 本）か連立なら、読んだ形。そうでなければ None（1 階の 1 本は [`super::ode`]）
pub fn parse(source: &str) -> Option<Parsed> {
    if !source.contains('=') || !(source.contains('\'') || source.contains('′') || source.contains("@diff")) {
        return None;
    }
    let names = crate::expand::current_defs().names();
    let chains = crate::parser::parse_system_with(source, &names).ok()?;
    let chains: Vec<crate::parser::Chain> = chains.into_iter().map(|c| crate::parser::Chain { exprs: c.exprs.iter().map(super::ode::to_prime).collect(), ..c }).collect();
    let mut conds = Vec::new();
    let mut eqs = Vec::new();
    for c in chains {
        match super::ode::condition(&c) {
            Some(k) => conds.push(k),
            None => eqs.push(c),
        }
    }
    if eqs.is_empty() {
        return None;
    }
    let is_coord = |n: &str| crate::equation::coord_index(n).is_some();
    let mut primed: Vec<(String, u8)> = Vec::new();
    for c in &eqs {
        for e in &c.exprs {
            for (n, k) in e.primes() {
                if !is_coord(&n) {
                    continue;
                }
                match primed.iter_mut().find(|p| p.0 == n) {
                    Some(p) => p.1 = p.1.max(k),
                    None => primed.push((n, k)),
                }
            }
        }
    }
    if let ([eq], [(y, n)]) = (eqs.as_slice(), primed.as_slice()) {
        if *n < 2 || *n > 4 || eq.rels != [Rel::Eq] || eq.exprs.len() != 2 {
            return None;
        }
        let x = if y == "x" { "t" } else { "x" };
        // x″ = … の形（独立変数 t）は、今の道が「x″ = 式」の形しか読まない
        if y == "x" && !matches!(&eq.exprs[0], Expr::Prime { .. }) {
            return None;
        }
        return Some(Parsed { kind: Kind::Scalar { x: x.into(), y: y.clone(), n: *n as usize, lhs: eq.exprs[0].clone(), rhs: eq.exprs[1].clone() }, conds });
    }
    if eqs.len() < 2 {
        return None;
    }
    let mut lines: Vec<(String, usize, Expr)> = Vec::new();
    for c in &eqs {
        let (Expr::Prime { name, order }, [Rel::Eq]) = (&c.exprs[0], c.rels.as_slice()) else { return None };
        if !is_coord(name) || lines.iter().any(|l| l.0 == *name) || c.exprs.len() != 2 {
            return None;
        }
        lines.push((name.clone(), *order as usize, c.exprs[1].clone()));
    }
    let total: usize = lines.iter().map(|l| l.1).sum();
    if total > 6 {
        return None;
    }
    Some(Parsed { kind: Kind::System { lines }, conds })
}

/// 条件 1 つ: 成分（状態の番号）・点・値（リストなら全部）
#[derive(Clone, Debug)]
struct Cond {
    state: usize,
    at: Term,
    values: Vec<Term>,
}

/// 式にした問題
enum Problem {
    Scalar(Scalar),
    System(System),
}

struct Scalar {
    x: String,
    y: String,
    n: usize,
    /// 係数 $c_k(x)$（k = 0..n）と右辺 f（$\sum c_k y^{(k)} = f$）
    coeffs: Vec<Term>,
    f: Term,
    euler: bool,
    /// 特性多項式（モニック）と、正規化した右辺（定数係数: $f/c_n$、オイラー型: $x^nf/c_n$）
    p: Poly,
    g: Term,
}

struct System {
    lines: Vec<(String, usize, Term)>,
    states: Vec<(String, usize)>,
    a: Vec<Vec<Rat>>,
    b: Vec<Term>,
}

struct Read {
    problem: Problem,
    conds: Vec<Cond>,
    decimal: bool,
}

impl Parsed {
    fn read(&self, params: &crate::eval::Params) -> Result<Read, Stop> {
        let defs = crate::expand::current_defs();
        let mut c = super::convert::Converter::new(&defs, params);
        // 状態の名前（y・#y1…）
        let (states, var): (Vec<(String, usize)>, String) = match &self.kind {
            Kind::Scalar { x, y, n, .. } => ((0..=*n).map(|j| (y.clone(), j)).collect(), x.clone()),
            Kind::System { lines } => (lines.iter().flat_map(|(c, k, _)| (0..=*k).map(move |j| (c.clone(), j))).collect(), "t".into()),
        };
        let bind: Vec<(String, Term)> = states.iter().filter(|s| s.1 > 0).map(|s| (state_sym(&s.0, s.1), Term::Sym(state_sym(&s.0, s.1)))).collect();
        let names: Vec<String> = states.iter().map(|s| s.0.clone()).collect();
        let rewrite = |e: &Expr| {
            e.rewrite(&|n| match n {
                Expr::Prime { name, order } if names.contains(name) => Some(Expr::Var(state_sym(name, *order as usize))),
                _ => None,
            })
        };
        let syms: Vec<String> = states.iter().map(|s| state_sym(&s.0, s.1)).collect();
        let check_syms = |t: &Term| -> Result<(), Stop> {
            let mut vs = Vec::new();
            super::solve::collect_syms(t, &mut vs);
            if vs.iter().any(|v| *v != var && !syms.contains(v)) {
                return Err(nf("独立変数と未知関数のほかの文字があります"));
            }
            Ok(())
        };
        let problem = match &self.kind {
            Kind::Scalar { x, y, n, lhs, rhs } => {
                let l = c.term_with(bind.clone(), &rewrite(lhs))?;
                let r = c.term_with(bind.clone(), &rewrite(rhs))?;
                let big_f = sub(l, r);
                check_syms(&big_f)?;
                let mut coeffs = Vec::new();
                for j in 0..=*n {
                    let cj = super::diff::diff(&big_f, &state_sym(y, j))?;
                    if syms.iter().any(|s| has(&cj, s)) {
                        return Err(nf("線形でない（未知関数とその導関数について 1 次式でない）"));
                    }
                    coeffs.push(cj);
                }
                let mut f0 = big_f.clone();
                for s in &syms {
                    f0 = super::diff::subst(&f0, s, &Term::zero());
                }
                let f = neg(f0);
                if coeffs[*n].is_zero() {
                    return Err(nf("最も高い階の導関数の係数が 0 です"));
                }
                // 定数係数か、オイラー型か
                let lead = coeffs[*n].clone();
                let ratios: Vec<Term> = coeffs.iter().map(|cj| div(cj.clone(), lead.clone())).collect();
                let xs = Term::Sym(x.clone());
                let mut euler = false;
                let mut p = None;
                if ratios.iter().all(|r| r.as_rat().is_some()) {
                    p = Some(Poly::new(ratios.iter().map(|r| r.as_rat().unwrap().clone()).collect()));
                } else {
                    let scaled: Vec<Term> = ratios.iter().enumerate().map(|(j, r)| mul(vec![r.clone(), pow(xs.clone(), Term::int((*n - j) as i64))])).collect();
                    if scaled.iter().all(|r| r.as_rat().is_some()) {
                        euler = true;
                        // Σ a_j r(r−1)…(r−j+1)
                        let mut q = Poly::zero();
                        for (j, a) in scaled.iter().enumerate() {
                            let mut fall = Poly::constant(Rat::ONE);
                            for i in 0..j {
                                fall = fall.mul(&Poly::new(vec![-rat(i as i64), Rat::ONE]));
                            }
                            q = q.add(&fall.scale(a.as_rat().unwrap()));
                        }
                        p = Some(q);
                    }
                }
                let Some(p) = p else {
                    return Err(nf("係数が定数でもオイラー型でもない 2 階以上の線形の式は、まだ解けません"));
                };
                if p.deg() != *n as i64 {
                    return Err(nf("特性方程式の次数が合いません"));
                }
                let f = if euler { abs_logs(&f, x) } else { f };
                let g = if euler { div(mul(vec![f.clone(), pow(xs, Term::int(*n as i64))]), lead) } else { div(f.clone(), lead) };
                Problem::Scalar(Scalar { x: x.clone(), y: y.clone(), n: *n, coeffs, f, euler, p: p.monic(), g })
            }
            Kind::System { lines } => {
                let st: Vec<(String, usize)> = lines.iter().flat_map(|(c, k, _)| (0..*k).map(move |j| (c.clone(), j))).collect();
                let ssyms: Vec<String> = st.iter().map(|s| state_sym(&s.0, s.1)).collect();
                let n = st.len();
                let mut a = vec![vec![Rat::ZERO; n]; n];
                let mut b = vec![Term::zero(); n];
                let mut read_lines = Vec::new();
                for (c0, k, rhs) in lines {
                    let r = c.term_with(bind.clone(), &rewrite(rhs))?;
                    check_syms(&r)?;
                    // 最も高い階は右辺に書けない
                    if has(&r, &state_sym(c0, *k)) || lines.iter().any(|(d, kd, _)| has(&r, &state_sym(d, *kd))) {
                        return Err(nf("連立の右辺に、最も高い階の導関数があります"));
                    }
                    let row = st.iter().position(|s| s.0 == *c0 && s.1 == *k - 1).unwrap();
                    for (i, s) in ssyms.iter().enumerate() {
                        let d = super::diff::diff(&r, s)?;
                        match d.as_rat() {
                            Some(q) => a[row][i] = q.clone(),
                            None => return Err(nf("係数が定数（有理数）の線形の連立だけ解きます")),
                        }
                    }
                    let mut f0 = r.clone();
                    for s in &ssyms {
                        f0 = super::diff::subst(&f0, s, &Term::zero());
                    }
                    b[row] = f0;
                    for j in 0..*k - 1 {
                        let i = st.iter().position(|s| s.0 == *c0 && s.1 == j).unwrap();
                        a[i][i + 1] = Rat::ONE;
                    }
                    read_lines.push((c0.clone(), *k, r));
                }
                Problem::System(System { lines: read_lines, states: st, a, b })
            }
        };
        // 条件
        let state_list: Vec<(String, usize)> = match &problem {
            Problem::Scalar(s) => (0..s.n).map(|j| (s.y.clone(), j)).collect(),
            Problem::System(s) => s.states.clone(),
        };
        let mut conds = Vec::new();
        for (name, order, at, value) in &self.conds {
            let Some(state) = state_list.iter().position(|s| s.0 == *name && s.1 == *order as usize) else { continue };
            let at = c.term(at)?;
            let values = match value {
                Expr::List(items) | Expr::Tuple(items) => items.iter().map(|v| c.term(v)).collect::<Result<Vec<_>, _>>()?,
                v => vec![c.term(v)?],
            };
            conds.push(Cond { state, at, values });
        }
        Ok(Read { problem, conds, decimal: c.decimal })
    }
}

// ---------------------------------------------------------------- 1 本の n 階

/// 右辺 g の特殊解（未定係数法を演算子で。オイラー型は u = ln|x| の上で）。右辺の形が合わなければ None
fn particular_operator(p: &Poly, g: &Term, x: &str, euler: bool) -> Option<Term> {
    let parts = exppoly_terms(g, x, euler)?;
    let ind = Ind::new(euler, x, None);
    // 右辺が sinh・cosh で書いてあれば、特殊解の e^{cx} と e^{−cx} の組も cosh・sinh で書く（y″ − 49y = sinh 3x → −sinh(3x)/40）
    let hyper = !euler && has_hyperbolic(g);
    let mut out = Vec::new();
    for (konst, ep) in parts {
        let lams = ep.rates();
        for lam in &lams {
            if num::sign(&lam.im) < 0 {
                if !lams.contains(&lam.conj()) {
                    return None;
                }
                continue;
            }
            let paired = hyper && lam.im.is_zero() && !lam.re.is_zero() && lams.contains(&lam.neg());
            if paired && num::sign(&lam.re) < 0 {
                continue;
            }
            let r = ep.poly_at(lam);
            let q = solve_operator(&p.0, lam, &r);
            let poly = |im: bool| -> Term {
                add(q.iter().enumerate().map(|(k, c)| mul(vec![Term::Num(if im { c.im.clone() } else { c.re.clone() }), pow(ind.u.clone(), Term::int(k as i64))])).collect())
            };
            if paired {
                // P₊e^{cu} + P₋e^{−cu} = (P₊ + P₋) cosh cu + (P₊ − P₋) sinh cu
                let q2 = solve_operator(&p.0, &lam.neg(), &ep.poly_at(&lam.neg()));
                let comb = |sign: i64| -> Term {
                    let n = q.len().max(q2.len());
                    add((0..n)
                        .map(|k| {
                            let a = q.get(k).map_or(Rat::ZERO, |c| c.re.clone());
                            let b = q2.get(k).map_or(Rat::ZERO, |c| c.re.clone());
                            mul(vec![Term::Num(a + Rat::from(Int::from(sign)) * b), pow(ind.u.clone(), Term::int(k as i64))])
                        })
                        .collect())
                };
                let arg = mul(vec![Term::Num(lam.re.clone()), ind.u.clone()]);
                let body = add(vec![mul(vec![comb(1), call(Func::Cosh, vec![arg.clone()])]), mul(vec![comb(-1), call(Func::Sinh, vec![arg])])]);
                out.push(mul(vec![konst.clone(), body]));
                continue;
            }
            let e = ind.exp(&Term::Num(lam.re.clone()));
            if lam.im.is_zero() {
                out.push(mul(vec![konst.clone(), e, poly(false)]));
            } else {
                let arg = mul(vec![Term::Num(lam.im.clone()), ind.u.clone()]);
                let body = sub(mul(vec![poly(false), call(Func::Cos, vec![arg.clone()])]), mul(vec![poly(true), call(Func::Sin, vec![arg])]));
                out.push(mul(vec![Term::int(2), konst.clone(), e, body]));
            }
        }
    }
    Some(tidy(&add(out)))
}

/// sinh・cosh を含むか
fn has_hyperbolic(t: &Term) -> bool {
    match t {
        Term::Fn(Func::Sinh | Func::Cosh, _) => true,
        Term::Fn(_, a) | Term::Add(a) | Term::Mul(a) | Term::Tuple(a) | Term::List(a) | Term::Matrix(_, _, a) => a.iter().any(has_hyperbolic),
        Term::Pow(b, e) => has_hyperbolic(b) || has_hyperbolic(e),
        _ => false,
    }
}

/// 特殊解の形を整える: 数の係数 × 和は配り、同じ核の項をまとめる
fn tidy(t: &Term) -> Term {
    let e = super::commands::expand(t);
    // 同じ「x 以外の因子」をくくる形は採らない（展開した和のまま。latex.rs が並べる）
    e
}

/// 定数変化法（2 階）: $y_p = -\varphi_1\int\frac{\varphi_2 h}{W} + \varphi_2\int\frac{\varphi_1 h}{W}$
fn variation_of_parameters(s: &Scalar, units: &[Unit], basis: &[Term], w0: &QRad) -> Result<Option<Term>, Stop> {
    if s.n != 2 || basis.len() != 2 {
        return Ok(None);
    }
    let xs = Term::Sym(s.x.clone());
    // 正規化した方程式 y″ + … = h
    let h = if s.euler { div(s.g.clone(), pow(xs.clone(), Term::int(2))) } else { s.g.clone() };
    // ロンスキアン: アーベルの公式（定数係数: W(0) e^{−p₁x}。オイラー型: W(1) x^{−a}、a = p₁ + 1）
    let p1 = s.p.0.get(1).cloned().unwrap_or(Rat::ZERO);
    let w = if s.euler {
        // u の上の W_u = W₀ e^{−p₁u}、x の上は W_u / x
        mul(vec![w0.to_term(), pow(xs.clone(), Term::Num(-p1 - Rat::ONE))])
    } else {
        mul(vec![w0.to_term(), pow(Term::Atom(Atom::E), mul(vec![Term::Num(-p1), xs.clone()]))])
    };
    let _ = units;
    // 確かめ: W = φ₁φ₂′ − φ₁′φ₂
    let direct = sub(mul(vec![basis[0].clone(), super::diff::diff(&basis[1], &s.x)?]), mul(vec![super::diff::diff(&basis[0], &s.x)?, basis[1].clone()]));
    if !zero(&sub(direct, w.clone()), &s.x) {
        return Ok(None);
    }
    let i1 = super::integrate::antiderivative(&super::commands::expand(&div(mul(vec![basis[1].clone(), h.clone()]), w.clone())), &s.x)?;
    let i2 = super::integrate::antiderivative(&super::commands::expand(&div(mul(vec![basis[0].clone(), h]), w)), &s.x)?;
    let (Some(i1), Some(i2)) = (i1, i2) else { return Ok(None) };
    let yp = super::commands::expand(&sub(mul(vec![basis[1].clone(), i2]), mul(vec![basis[0].clone(), i1])));
    // 同次解の定数倍の項は落とす（定数に入る）
    let keep: Vec<Term> = terms_of(&yp)
        .into_iter()
        .filter(|t| {
            let body = split_coeff(t).1;
            !basis.iter().any(|b| split_coeff(&super::commands::expand(b)).1 == body)
        })
        .collect();
    Ok(Some(add(keep)))
}

/// 基底の行列（u = 0 での 0〜n−1 階の微分。根号の体）
pub(crate) fn basis_matrix(units: &[Unit], n: usize) -> Vec<Vec<QRad>> {
    let ks: Vec<(&Unit, usize, Part)> = units.iter().flat_map(|u| u.kernels().into_iter().map(move |(j, p)| (u, j, p))).collect();
    (0..n).map(|k| ks.iter().map(|(u, j, p)| u.deriv_at0(*j, *p, k)).collect()).collect()
}

/// 係数の並び（根のまとまりごと）を、平らな並びから作る
pub(crate) fn split_coefs(units: &[Unit], flat: &[Term]) -> Vec<Vec<Term>> {
    let mut out = Vec::new();
    let mut i = 0;
    for u in units {
        out.push(flat[i..i + u.dim()].to_vec());
        i += u.dim();
    }
    out
}

/// 符号つきの第 1 種スターリング数 s(j, i)（$x^jD^j = \sum_i s(j, i)\theta^i$、$\theta = xD$）
fn stirling1(j: usize) -> Vec<Rat> {
    let mut row = vec![Rat::ONE];
    for m in 0..j {
        let mut next = vec![Rat::ZERO; row.len() + 1];
        for (i, v) in row.iter().enumerate() {
            next[i + 1] += v.clone();
            next[i] -= v.clone() * rat(m as i64);
        }
        row = next;
    }
    row
}

/// 方程式に入れた残り（$\sum c_k y^{(k)} - f$）
fn scalar_residual(s: &Scalar, phi: &Term) -> Result<Term, Stop> {
    let mut parts = vec![neg(s.f.clone())];
    let mut d = phi.clone();
    for (k, c) in s.coeffs.iter().enumerate() {
        if k > 0 {
            d = super::diff::diff(&d, &s.x)?;
        }
        if !c.is_zero() {
            parts.push(mul(vec![c.clone(), d.clone()]));
        }
    }
    Ok(add(parts))
}

const CHECK_X: [(i64, u64); 8] = [(3, 7), (5, 8), (4, 5), (7, 5), (11, 5), (13, 4), (-2, 3), (-9, 4)];
const CHECK_C: [(i64, u64); 3] = [(1, 3), (2, 1), (-5, 7)];

/// 照らし合わせの結果
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Checked {
    Symbolic,
    ByValue,
    Failed,
}

/// 残りの式が 0 か（記号で。示せなければ、定数 $C_k$ と変数に有理数を入れた値で。`defined` は定義される点を選ぶ式）
fn residual_zero(r: &Term, x: &str, consts: usize, defined: &[Term]) -> Checked {
    if zero(r, x) {
        return Checked::Symbolic;
    }
    let mut ok = 0;
    for (ci, &(cn, cd)) in CHECK_C.iter().enumerate() {
        let mut rc = r.clone();
        let mut dc: Vec<Term> = defined.to_vec();
        for k in 1..=consts {
            let v = Term::rat(cn + k as i64 - 1 + ci as i64, cd);
            rc = super::diff::subst(&rc, &format!("C_{k}"), &v);
            dc = dc.iter().map(|t| super::diff::subst(t, &format!("C_{k}"), &v)).collect();
        }
        for &(n, d) in &CHECK_X {
            let v = Term::rat(n, d);
            if dc.iter().any(|t| super::diff::subst_checked(t, x, &v).ok().and_then(|u| super::ode::real_value(&u)).is_none()) {
                continue;
            }
            let Ok(t) = super::diff::subst_checked(&rc, x, &v) else { continue };
            if !t.is_number() {
                return Checked::Failed;
            }
            let Ok(b) = ball::value(&t, 128) else { continue };
            if !b.contains_zero() {
                return Checked::Failed;
            }
            ok += 1;
        }
    }
    if ok >= 4 {
        Checked::ByValue
    } else {
        Checked::Failed
    }
}

// ---------------------------------------------------------------- 連立

/// 実数の解のベクトル: 成分ごとの [`Combo`] の係数（数）
type SolVec = Vec<Vec<Vec<Term>>>;

/// $(\lambda I - A)$ の逆行列（ガウスの有理数。正則でなければ None）
fn g_inverse(a: &[Vec<Rat>], lam: &G) -> Option<Vec<Vec<G>>> {
    let n = a.len();
    let mut m: Vec<Vec<G>> = (0..n)
        .map(|i| (0..2 * n).map(|j| if j < n { (if i == j { lam.clone() } else { G::zero() }).sub(&G::real(a[i][j].clone())) } else if j - n == i { G::one() } else { G::zero() }).collect())
        .collect();
    for col in 0..n {
        let p = (col..n).find(|&r| !m[r][col].is_zero())?;
        m.swap(col, p);
        let inv = m[col][col].inv()?;
        for v in m[col].iter_mut() {
            *v = v.mul(&inv);
        }
        for r in 0..n {
            if r != col && !m[r][col].is_zero() {
                let f = m[r][col].clone();
                let pivot = m[col].clone();
                for (v, pv) in m[r].iter_mut().zip(&pivot) {
                    *v = v.sub(&f.mul(pv));
                }
            }
        }
    }
    Some(m.into_iter().map(|row| row[n..].to_vec()).collect())
}

fn g_apply(m: &[Vec<G>], v: &[G]) -> Vec<G> {
    m.iter().map(|row| row.iter().zip(v).fold(G::zero(), |acc, (a, b)| acc.add(&a.mul(b)))).collect()
}

/// 連立の右辺 b(t) の特殊解（未定係数法。$(\lambda I - A)$ が正則な λ だけ）
fn system_particular(sys: &System, t: &str) -> Result<Option<Vec<Term>>, Stop> {
    let n = sys.states.len();
    let mut out = vec![Term::zero(); n];
    let ts = Term::Sym(t.into());
    for (row, b) in sys.b.iter().enumerate() {
        if b.is_zero() {
            continue;
        }
        let Some(parts) = exppoly_terms(b, t, false) else { return Ok(None) };
        for (konst, ep) in parts {
            let lams = ep.rates();
            for lam in &lams {
                if num::sign(&lam.im) < 0 {
                    if !lams.contains(&lam.conj()) {
                        return Ok(None);
                    }
                    continue;
                }
                let r = ep.poly_at(lam);
                let d = r.len() - 1;
                let Some(minv) = g_inverse(&sys.a, lam) else {
                    return Err(nf("右辺が同次解と重なる（共鳴の）連立は、まだ解けません"));
                };
                // Q = Σ_j (−1)^j M^{−(j+1)} R^{(j)}（R は row の成分だけ）
                let mut q: Vec<Vec<G>> = vec![vec![G::zero(); d + 1]; n];
                for j in 0..=d {
                    let dr = deriv_poly(&r, j);
                    for (k, c) in dr.iter().enumerate() {
                        let mut v = vec![G::zero(); n];
                        v[row] = c.clone();
                        for _ in 0..=j {
                            v = g_apply(&minv, &v);
                        }
                        if j % 2 == 1 {
                            v = v.iter().map(G::neg).collect();
                        }
                        for i in 0..n {
                            q[i][k] = q[i][k].add(&v[i]);
                        }
                    }
                }
                let e = if lam.re.is_zero() { Term::one() } else { pow(Term::Atom(Atom::E), mul(vec![Term::Num(lam.re.clone()), ts.clone()])) };
                for i in 0..n {
                    let poly = |im: bool| add(q[i].iter().enumerate().map(|(k, c)| mul(vec![Term::Num(if im { c.im.clone() } else { c.re.clone() }), pow(ts.clone(), Term::int(k as i64))])).collect());
                    let comp = if lam.im.is_zero() {
                        mul(vec![konst.clone(), e.clone(), poly(false)])
                    } else {
                        let arg = mul(vec![Term::Num(lam.im.clone()), ts.clone()]);
                        mul(vec![Term::int(2), konst.clone(), e.clone(), sub(mul(vec![poly(false), call(Func::Cos, vec![arg.clone()])]), mul(vec![poly(true), call(Func::Sin, vec![arg])]))])
                    };
                    out[i] = add(vec![out[i].clone(), comp]);
                }
            }
        }
    }
    Ok(Some(out.iter().map(tidy).collect()))
}

/// 連立の同次解: 根のまとまりと、実数の解のベクトル（定数 $C_k$ の順）
fn system_homogeneous(sys: &System, budget: &Budget) -> Result<(Vec<Unit>, Vec<SolVec>), Stop> {
    let n = sys.states.len();
    let m = super::matrix::EMat { rows: n, cols: n, a: sys.a.iter().flatten().map(|q| Term::Num(q.clone())).collect() };
    let e = super::eigen::eigen(&m, 6, budget)?;
    let chains: Vec<Vec<Vec<super::eigen::FVec>>> = e.groups.iter().map(|g| super::eigen::jordan_chains(g, n, budget)).collect::<Result<_, _>>()?;
    let (p, _, blocks) = super::eigen::assemble(&e, &chains)?;
    // 根のまとまり（同じ根の鎖は 1 つに。重複度は鎖の長さの最大）
    let mut units: Vec<Unit> = Vec::new();
    let mut block_unit: Vec<Option<usize>> = Vec::new();
    for (root, len) in &blocks {
        let (re, im) = term::re_im(root).ok_or_else(|| nf("固有値の実部と虚部を分けられません"))?;
        let (Some(re), Some(im)) = (algebraic::of_term(&re), algebraic::of_term(&im)) else {
            return Err(nf("固有値を平方根で表せない連立は、まだ解けません"));
        };
        let r = if im.is_zero() {
            Root::Real(re)
        } else if im.sign() > 0 {
            Root::Complex(re, im)
        } else {
            block_unit.push(None);
            continue;
        };
        match units.iter().position(|u| u.root == r) {
            Some(i) => {
                units[i].mult = units[i].mult.max(*len);
                block_unit.push(Some(i));
            }
            None => {
                units.push(Unit { root: r, mult: *len });
                block_unit.push(Some(units.len() - 1));
            }
        }
    }
    let empty = |units: &[Unit]| -> SolVec { (0..n).map(|_| units.iter().map(|u| vec![Term::zero(); u.dim()]).collect()).collect() };
    let mut sols: Vec<SolVec> = Vec::new();
    let mut off = 0;
    for ((_, len), bu) in blocks.iter().zip(&block_unit) {
        let cols: Vec<Vec<Term>> = (off..off + len).map(|c| (0..n).map(|r| p[r][c].clone()).collect()).collect();
        off += len;
        let Some(ui) = *bu else { continue };
        let mult = units[ui].mult;
        let complex = matches!(units[ui].root, Root::Complex(..));
        for i in 1..=*len {
            if !complex {
                let mut s = empty(&units);
                for j in 0..i {
                    for r in 0..n {
                        s[r][ui][j] = mul(vec![Term::Num(Rat::ONE / fact(j)), cols[i - 1 - j][r].clone()]);
                    }
                }
                sols.push(s);
            } else {
                // 鎖を、固有ベクトルの最初の 0 でない成分が 1 になるように複素数で割る（x = C_1\cos t + … の形にそろえる）
                let parts = |t: &Term| term::re_im(&super::commands::expand(t)).ok_or_else(|| nf("固有ベクトルの実部と虚部を分けられません"));
                let mut scale = (Term::one(), Term::zero());
                if let Some(head) = cols[0].iter().find(|t| !t.is_zero()) {
                    let (br, bi) = parts(head)?;
                    let norm = super::commands::expand(&add(vec![pow(br.clone(), Term::int(2)), pow(bi.clone(), Term::int(2))]));
                    if !norm.is_zero() {
                        scale = (super::commands::expand(&div(br, norm.clone())), super::commands::expand(&div(neg(bi), norm)));
                    }
                }
                let (mut sr, mut si) = (empty(&units), empty(&units));
                for j in 0..i {
                    for r in 0..n {
                        let (pr0, qr0) = parts(&cols[i - 1 - j][r])?;
                        let pr = super::commands::expand(&sub(mul(vec![pr0.clone(), scale.0.clone()]), mul(vec![qr0.clone(), scale.1.clone()])));
                        let qr = super::commands::expand(&add(vec![mul(vec![pr0, scale.1.clone()]), mul(vec![qr0, scale.0.clone()])]));
                        let k = Term::Num(Rat::ONE / fact(j));
                        sr[r][ui][j] = mul(vec![k.clone(), pr.clone()]);
                        sr[r][ui][mult + j] = mul(vec![k.clone(), neg(qr.clone())]);
                        si[r][ui][j] = mul(vec![k.clone(), qr]);
                        si[r][ui][mult + j] = mul(vec![k, pr]);
                    }
                }
                sols.push(sr);
                sols.push(si);
            }
        }
    }
    if sols.len() != n {
        return Err(nf("内部エラー: 連立の解の数が合いません"));
    }
    Ok((units, sols))
}

/// 連立の方程式に入れた残り（行ごと）
fn system_residuals(sys: &System, comps: &[Term], t: &str) -> Result<Vec<Term>, Stop> {
    // 座標ごとの式（0 階の状態の成分）
    let of = |c: &str| -> Term { sys.states.iter().position(|s| s.0 == c && s.1 == 0).map(|i| comps[i].clone()).unwrap_or_else(Term::zero) };
    let mut out = Vec::new();
    for (c, k, rhs) in &sys.lines {
        let mut lhs = of(c);
        for _ in 0..*k {
            lhs = super::diff::diff(&lhs, t)?;
        }
        let mut r = rhs.clone();
        for (d, kd, _) in &sys.lines {
            let mut v = of(d);
            for j in 0..*kd {
                if j > 0 {
                    v = super::diff::diff(&v, t)?;
                }
                r = super::diff::subst(&r, &state_sym(d, j), &v);
            }
        }
        out.push(sub(lhs, r));
    }
    Ok(out)
}

// ---------------------------------------------------------------- 解く

/// 解の全部（成分ごと）
struct Answer {
    /// 見せる成分（状態の番号, 名前）
    shown: Vec<(usize, String)>,
    var: String,
    units: Vec<Unit>,
    /// 一般解（状態ごと。C_k を含む）
    general: Vec<Combo>,
    consts: usize,
    /// 特殊解（状態ごと）と、そのずらした独立変数
    particular: Option<(Vec<Combo>, Ind)>,
    /// 描き替え（OD2）: 初期時刻・状態の初期値・見せる成分の式
    curves: Vec<(Term, Vec<Term>, Vec<Term>)>,
    euler: bool,
    rules: Vec<&'static str>,
    no_particular: Option<String>,
}

/// 描き替えの解曲線の数の上限（初期値のリストの組み合わせ）
const MAX_CURVES: usize = 16;

/// 初期値問題の定数（状態の値の並び `init`（成分ごと）から、ずらした基底の係数を決める）。
/// `s0[i][k]` は解 k の成分 i の u = 0 での値（根号の体）、`p0` は特殊解の成分の x₀ での値
fn ivp_constants(s0: &[Vec<QRad>], init: &[Term], p0: &[Term]) -> Option<Vec<Term>> {
    let inv = qrad_inverse(s0)?;
    let r: Vec<Term> = init.iter().zip(p0).map(|(v, p)| sub(v.clone(), p.clone())).collect();
    Some(inv.iter().map(|row| add(row.iter().zip(&r).filter(|(q, _)| !q.is_zero()).map(|(q, v)| mul(vec![q.to_term(), v.clone()])).collect())).collect())
}

/// 条件の組（リストは組み合わせ）。全部が同じ点で、状態ごとに 1 つずつなら初期値問題 (x₀, 値の組の並び)
fn ivp_sets(conds: &[Cond], nstates: usize) -> Option<(Term, Vec<Vec<Term>>)> {
    if conds.len() != nstates {
        return None;
    }
    let x0 = conds[0].at.clone();
    if conds.iter().any(|c| c.at != x0) {
        return None;
    }
    let mut by_state: Vec<Option<&Cond>> = vec![None; nstates];
    for c in conds {
        if by_state[c.state].is_some() {
            return None;
        }
        by_state[c.state] = Some(c);
    }
    let mut sets: Vec<Vec<Term>> = vec![Vec::new()];
    for c in by_state {
        let c = c?;
        sets = sets.into_iter().flat_map(|s| c.values.iter().map(move |v| [s.clone(), vec![v.clone()]].concat())).collect();
        if sets.len() > 64 {
            return None;
        }
    }
    Some((x0, sets))
}

fn solve_scalar(s: &Scalar, conds: &[Cond], budget: &Budget) -> Result<Answer, Stop> {
    let mut rules: Vec<&'static str> = vec![if s.euler { "常微分方程式: オイラー型（x = e^u で定数係数に）" } else { "常微分方程式: 定数係数の線形（特性方程式）" }];
    let Some(mut units) = char_units(&s.p, false, budget)? else {
        return Err(nf("特性方程式の根を根号で表せません"));
    };
    if s.euler {
        // オイラー型は x^r の r が 0 以上の実根を小さい順 → 負の実根を絶対値の小さい順 → 複素数（C_1x^2 + C_2/x の形。計画の例）
        let key = |u: &Unit| match &u.root {
            Root::Real(r) => (u8::from(r.sign() < 0), r.approx().abs()),
            _ => (2, 0.0),
        };
        units.sort_by(|a, b| key(a).0.cmp(&key(b).0).then(key(a).1.total_cmp(&key(b).1)));
    }
    let ind = Ind::new(s.euler, &s.x, None);
    let basis: Vec<Term> = units.iter().flat_map(|u| u.kernels().into_iter().map(|(j, p)| u.kernel(j, p, &ind)).collect::<Vec<_>>()).collect();
    let m0 = basis_matrix(&units, s.n);
    // 特殊解
    let yp = if s.g.is_zero() {
        Term::zero()
    } else if let Some(t) = particular_operator(&s.p, &s.g, &s.x, s.euler) {
        rules.push("常微分方程式: 未定係数法（演算子 p(D + λ) の逆）");
        t
    } else {
        let w0 = {
            // W(0)（2 × 2）
            if s.n == 2 && m0.len() == 2 {
                m0[0][0].mul(&m0[1][1]).sub(&m0[0][1].mul(&m0[1][0]))
            } else {
                q0()
            }
        };
        match variation_of_parameters(s, &units, &basis, &w0)? {
            Some(t) => {
                rules.push("常微分方程式: 定数変化法");
                t
            }
            None => return Err(nf("右辺の特殊解が見つかりません")),
        }
    };
    if super::exhausted() {
        return Err(Stop::TimeUp);
    }
    let n = s.n;
    let flat: Vec<Term> = (1..=n).map(constant).collect();
    let general = Combo { coefs: split_coefs(&units, &flat), extra: yp.clone() };
    // 照らし合わせ: 一般解を方程式に入れて 0
    let phi = combo_term(&units, &general, &ind);
    let r = scalar_residual(s, &phi)?;
    match residual_zero(&r, &s.x, n, &[phi.clone()]) {
        Checked::Symbolic => rules.push("常微分方程式: 一般解を方程式に入れて記号で 0 を確かめた"),
        Checked::ByValue => rules.push("常微分方程式: 一般解を方程式に入れて値で 0 を確かめた"),
        Checked::Failed => return Err(nf("一般解を方程式に入れても 0 になりません")),
    }
    let mut ans = Answer {
        shown: vec![(0, s.y.clone())],
        var: s.x.clone(),
        units: units.clone(),
        general: vec![general],
        consts: n,
        particular: None,
        curves: Vec::new(),
        euler: s.euler,
        rules,
        no_particular: None,
    };
    if conds.is_empty() {
        return Ok(ans);
    }
    // 特殊解の x₀ での 0〜n−1 階の微分
    let yp_derivs = |x0: &Term| -> Option<Vec<Term>> {
        let mut out = Vec::new();
        let mut d = yp.clone();
        for k in 0..n {
            if k > 0 {
                d = super::diff::diff(&d, &s.x).ok()?;
            }
            out.push(super::diff::subst_checked(&d, &s.x, x0).ok()?);
        }
        Some(out)
    };
    if let Some((x0, sets)) = ivp_sets(conds, n) {
        if s.euler && (x0.is_zero() || super::ode::real_value(&x0).is_none()) {
            ans.no_particular = Some("初期値の点が 0 では、オイラー型の特殊解は決まりません".into());
            return Ok(ans);
        }
        let Some(p0) = yp_derivs(&x0) else {
            ans.no_particular = Some("初期値の点で特殊解が定義されません".into());
            return Ok(ans);
        };
        let shifted = Ind::new(s.euler, &s.x, Some(&x0));
        // オイラー型: x の微分の値を u の微分の値に（x₀^j y^{(j)} = Σ s(j, i) Y_i）
        let to_u = |v: &[Term]| -> Vec<Term> {
            if !s.euler {
                return v.to_vec();
            }
            let mut out: Vec<Term> = Vec::new();
            for j in 0..v.len() {
                let st = stirling1(j);
                let mut r = mul(vec![pow(x0.clone(), Term::int(j as i64)), v[j].clone()]);
                for (i, o) in out.iter().enumerate() {
                    r = sub(r, mul(vec![Term::Num(st[i].clone()), o.clone()]));
                }
                out.push(r);
            }
            out
        };
        let mut found = Vec::new();
        for set in sets.iter().take(MAX_CURVES) {
            let r: Vec<Term> = set.iter().zip(&p0).map(|(v, p)| sub(v.clone(), p.clone())).collect();
            let zeros = vec![Term::zero(); n];
            let Some(d) = ivp_constants(&m0, &to_u(&r), &zeros) else { continue };
            let combo = Combo { coefs: split_coefs(&units, &d), extra: yp.clone() };
            found.push((set.clone(), combo));
        }
        if found.is_empty() {
            ans.no_particular = Some("初期値で定数を決められません".into());
            return Ok(ans);
        }
        let list = sets.len() > 1;
        for (set, combo) in found {
            let phi = combo_term(&units, &combo, &shifted);
            ans.curves.push((x0.clone(), set, vec![phi]));
            if !list {
                ans.particular = Some((vec![combo], shifted.clone()));
            }
        }
        if list {
            ans.no_particular = Some("初期値がリストなので一般解だけ出します".into());
        }
        return Ok(ans);
    }
    // 点の違う条件（境界値問題）: 式の行列でクラメルの公式
    if conds.len() != n || conds.iter().any(|c| c.values.len() != 1) {
        ans.no_particular = Some(format!("条件が {n} 個そろっていないので、一般解だけ出します"));
        return Ok(ans);
    }
    let mut mrows: Vec<Term> = Vec::new();
    let mut rhs: Vec<Term> = Vec::new();
    for c in conds {
        let mut row = Vec::new();
        for b in &basis {
            let mut d = b.clone();
            for _ in 0..c.state {
                d = super::diff::diff(&d, &s.x)?;
            }
            row.push(super::diff::subst_checked(&d, &s.x, &c.at).map_err(|_| nf("条件の点で基底が定義されません"))?);
        }
        mrows.extend(row);
        let mut d = yp.clone();
        for _ in 0..c.state {
            d = super::diff::diff(&d, &s.x)?;
        }
        let pv = super::diff::subst_checked(&d, &s.x, &c.at).map_err(|_| nf("条件の点で特殊解が定義されません"))?;
        rhs.push(sub(c.values[0].clone(), pv));
    }
    let m = super::matrix::EMat { rows: n, cols: n, a: mrows };
    let det = super::matrix::det(&m)?;
    if ball::is_zero(&det, &mut Vec::new()) != Some(false) {
        ans.no_particular = Some("境界の条件で定数が 1 つに決まりません".into());
        return Ok(ans);
    }
    let mut ds = Vec::new();
    for j in 0..n {
        let mut mj = m.clone();
        for i in 0..n {
            mj.a[i * n + j] = rhs[i].clone();
        }
        ds.push(div(super::matrix::det(&mj)?, det.clone()));
    }
    let combo = Combo { coefs: split_coefs(&units, &ds), extra: yp };
    ans.particular = Some((vec![combo], ind));
    ans.rules.push("常微分方程式: 境界の条件で定数を決めた（クラメルの公式）");
    Ok(ans)
}

fn solve_system(sys: &System, conds: &[Cond], budget: &Budget) -> Result<Answer, Stop> {
    let mut rules: Vec<&'static str> = vec!["常微分方程式: 連立の定数係数（固有値とジョルダン鎖）"];
    let (units, sols) = system_homogeneous(sys, budget)?;
    let n = sys.states.len();
    let xp = if sys.b.iter().all(Term::is_zero) {
        vec![Term::zero(); n]
    } else {
        match system_particular(sys, "t")? {
            Some(v) => {
                rules.push("常微分方程式: 連立の未定係数法（(λI − A) の逆）");
                v
            }
            None => return Err(nf("連立の右辺の特殊解が見つかりません")),
        }
    };
    if super::exhausted() {
        return Err(Stop::TimeUp);
    }
    // 一般解: 成分 i = Σ_k C_k s_k[i] + x_p[i]
    let combo_with = |cs: &[Term], extra: &[Term]| -> Vec<Combo> {
        (0..n)
            .map(|i| Combo {
                coefs: units.iter().enumerate().map(|(ui, u)| (0..u.dim()).map(|kk| add(sols.iter().zip(cs).map(|(s, c)| mul(vec![c.clone(), s[i][ui][kk].clone()])).collect())).collect()).collect(),
                extra: extra[i].clone(),
            })
            .collect()
    };
    let flat: Vec<Term> = (1..=n).map(constant).collect();
    let general = combo_with(&flat, &xp);
    let ind = Ind::new(false, "t", None);
    let comps: Vec<Term> = general.iter().map(|c| combo_term(&units, c, &ind)).collect();
    let mut worst = Checked::Symbolic;
    for r in system_residuals(sys, &comps, "t")? {
        match residual_zero(&r, "t", n, &comps) {
            Checked::Failed => return Err(nf("一般解を方程式に入れても 0 になりません")),
            Checked::ByValue => worst = Checked::ByValue,
            Checked::Symbolic => {}
        }
    }
    rules.push(if worst == Checked::Symbolic { "常微分方程式: 一般解を方程式に入れて記号で 0 を確かめた" } else { "常微分方程式: 一般解を方程式に入れて値で 0 を確かめた" });
    let shown: Vec<(usize, String)> = sys.states.iter().enumerate().filter(|(_, s)| s.1 == 0).map(|(i, s)| (i, s.0.clone())).collect();
    let mut ans = Answer { shown, var: "t".into(), units: units.clone(), general, consts: n, particular: None, curves: Vec::new(), euler: false, rules, no_particular: None };
    if conds.is_empty() {
        return Ok(ans);
    }
    let Some((t0, sets)) = ivp_sets(conds, n) else {
        ans.no_particular = Some(format!("同じ点の初期値が {n} 個そろっていないので、一般解だけ出します"));
        return Ok(ans);
    };
    // 解 k の成分 i の u = 0 での値（u^0 の Exp・Cos の核の係数の和）
    let mut s0 = vec![vec![q0(); n]; n];
    for (k, s) in sols.iter().enumerate() {
        for i in 0..n {
            let mut v = Term::zero();
            for (ui, u) in units.iter().enumerate() {
                for (kk, (j, p)) in u.kernels().iter().enumerate() {
                    if *j == 0 && matches!(p, Part::Exp | Part::Cos | Part::Cosh) {
                        v = add(vec![v, s[i][ui][kk].clone()]);
                    }
                }
            }
            let Some(q) = algebraic::of_term(&super::commands::expand(&v)) else {
                ans.no_particular = Some("固有ベクトルを平方根で表せないので、初期値の特殊解は出しません".into());
                return Ok(ans);
            };
            s0[i][k] = q;
        }
    }
    let Some(p0) = xp.iter().map(|t| super::diff::subst_checked(t, "t", &t0).ok()).collect::<Option<Vec<Term>>>() else {
        ans.no_particular = Some("初期時刻で特殊解が定義されません".into());
        return Ok(ans);
    };
    let shifted = Ind::new(false, "t", Some(&t0));
    let list = sets.len() > 1;
    for set in sets.iter().take(MAX_CURVES) {
        let Some(d) = ivp_constants(&s0, set, &p0) else { continue };
        let combos = combo_with(&d, &xp);
        let phis: Vec<Term> = ans.shown.iter().map(|(i, _)| combo_term(&units, &combos[*i], &shifted)).collect();
        ans.curves.push((t0.clone(), set.clone(), phis));
        if !list {
            ans.particular = Some((combos, shifted.clone()));
        }
    }
    if list {
        ans.no_particular = Some("初期値がリストなので一般解だけ出します".into());
    } else if ans.particular.is_none() {
        ans.no_particular = Some("初期値で定数を決められません".into());
    }
    Ok(ans)
}

// ---------------------------------------------------------------- 数値解との照らし合わせ

/// 今の数値解（行を今の道で読み、初期値 `init` から解く）の、状態 `comps` の値と、式 `phis` の値が 5 点で合うか
fn matches_numeric(source: &str, params: &crate::eval::Params, var: &str, t0: &Term, init: &[f64], comps: &[usize], phis: &[Term]) -> bool {
    let Ok(crate::equation::Plot::Ode(o)) = crate::equation::compile_with(source, params, &crate::equation::Space::standard()) else { return false };
    if o.rhs.len() != init.len() {
        return false;
    }
    let Some(t0f) = super::ode::real_value(t0) else { return false };
    let opt = crate::ode::Options { limit: 1e12, chord: 0.0, max_arc: f64::INFINITY, arc_dims: o.rhs.len(), max_steps: 20_000 };
    for step in [Term::rat(1, 10), Term::rat(1, 50)] {
        let mut ok = 0;
        for k in (1..=5).chain(-5..=-1) {
            if ok >= 5 {
                break;
            }
            let pt = add(vec![t0.clone(), mul(vec![Term::int(k), step.clone()])]);
            let Some(pf) = super::ode::real_value(&pt) else { continue };
            let mut f = crate::ode_rhs(&o.rhs);
            let s = crate::ode::solve(&mut f, t0f, init, pf, opt);
            let Some((t, y)) = s.points.last() else { continue };
            if (t - pf).abs() > 1e-12 * pf.abs().max(1.0) {
                continue;
            }
            let mut good = true;
            let mut any = false;
            for (c, phi) in comps.iter().zip(phis) {
                let Some(ye) = super::diff::subst_checked(phi, var, &pt).ok().and_then(|u| super::ode::real_value(&u)) else { continue };
                any = true;
                let yn = y[*c];
                if !yn.is_finite() || (ye - yn).abs() > 1e-5 * ye.abs().max(1.0) {
                    good = false;
                }
            }
            if !good {
                return false;
            }
            if any {
                ok += 1;
            }
        }
        if ok >= 5 {
            return true;
        }
    }
    false
}

// ---------------------------------------------------------------- 書き出し

fn solution_latex(ans: &Answer, combos: &[Combo], ind: &Ind, st: &latex::Style) -> String {
    ans.shown.iter().map(|(i, name)| format!("{name}={}", combo_latex(&ans.units, &combos[*i], ind, st))).collect::<Vec<_>>().join(",\\ ")
}

/// 描き替え（文書 8 の OD2）の一覧。1 行に 1 本で、タブ区切りの
/// 「見せる成分の名前（, 区切り）, 独立変数, x₀, 状態の初期値（, 区切り）, 最初の成分のエンジンの文字列, LaTeX, 2 つ目からの成分のエンジンの文字列…」
/// `first`: 1 本目の LaTeX（特殊解の見せる形と同じにする。無ければ式から作る）
fn plot_spec(ans: &Answer, st: &latex::Style, first: Option<&str>) -> String {
    let mut out = String::new();
    let names: Vec<&str> = ans.shown.iter().map(|s| s.1.as_str()).collect();
    for (k, (t0, init, phis)) in ans.curves.iter().enumerate() {
        let Some(t0f) = super::ode::real_value(t0) else { continue };
        let Some(vals) = init.iter().map(super::ode::real_value).collect::<Option<Vec<f64>>>() else { continue };
        let engines: Vec<String> = phis.iter().map(latex::to_engine).collect();
        if engines.iter().any(|e| e.contains(['\t', '\n']) || e.is_empty()) || phis.iter().any(|p| (1..=ans.consts).any(|k| has(p, &format!("C_{k}")))) {
            continue;
        }
        let tex = match first {
            Some(f) if k == 0 => f.to_string(),
            _ => names.iter().zip(phis).map(|(n, p)| format!("{n}={}", latex::to_latex(p, st))).collect::<Vec<_>>().join(",\\ "),
        }
        .replace(['\t', '\n'], " ");
        let vals: Vec<String> = vals.iter().map(|v| format!("{v:?}")).collect();
        out.push_str(&format!("{}\t{}\t{t0f:?}\t{}\t{}\t{tex}", names.join(","), ans.var, vals.join(","), engines[0]));
        for e in &engines[1..] {
            out.push('\t');
            out.push_str(e);
        }
        out.push('\n');
    }
    out
}

/// 2 階以上・連立の常微分方程式の行なら、その答え。そうでなければ None（ほかの道に任せる）
pub fn report(source: &str, params: &crate::eval::Params, work: u64) -> Option<Report> {
    let parsed = parse(source)?;
    let (r, used) = super::with_work_limit(work, || -> Result<(Answer, bool), Stop> {
        let read = parsed.read(params)?;
        let budget = Budget::new(work);
        let mut ans = match &read.problem {
            Problem::Scalar(s) => solve_scalar(s, &read.conds, &budget)?,
            Problem::System(s) => solve_system(s, &read.conds, &budget)?,
        };
        // 特殊解を今の数値解と照らし合わせる（描き替えの解曲線も 1 本ずつ）
        let comps: Vec<usize> = ans.shown.iter().map(|s| s.0).collect();
        let mut kept = Vec::new();
        let curves = std::mem::take(&mut ans.curves);
        let mut first_ok = false;
        for (k, (t0, init, phis)) in curves.into_iter().enumerate() {
            let Some(initf) = init.iter().map(super::ode::real_value).collect::<Option<Vec<f64>>>() else { continue };
            if matches_numeric(source, params, &ans.var, &t0, &initf, &comps, &phis) {
                if k == 0 {
                    first_ok = true;
                }
                kept.push((t0, init, phis));
            }
            if super::exhausted() {
                return Err(Stop::TimeUp);
            }
        }
        if ans.particular.is_some() && !first_ok {
            // 境界値問題の特殊解（描き替えの一覧が無い）は、条件を値で確かめた
            let bvp = kept.is_empty() && ans.rules.contains(&"常微分方程式: 境界の条件で定数を決めた（クラメルの公式）");
            if !bvp {
                ans.particular = None;
                ans.no_particular = Some("初期値の特殊解が今の数値解と合いません".into());
            }
        } else if ans.particular.is_some() {
            ans.rules.push("常微分方程式: 初期値で定数を決め、今の数値解と 5 点で照らし合わせた");
        }
        if !kept.is_empty() && ans.particular.is_none() {
            ans.rules.push("常微分方程式: 初期値のリストの値ごとに定数を決め、今の数値解と照らし合わせた（描き替えに使う）");
        }
        ans.curves = kept;
        Ok((ans, read.decimal))
    });
    let mut rep = Report { work: used, equation: true, ..Report::new(Outcome::NotFound(String::new())) };
    match r {
        Ok((ans, decimal)) => {
            let st = latex::Style { decimal, input: false };
            let ind = Ind::new(ans.euler, &ans.var, None);
            let gen = solution_latex(&ans, &ans.general, &ind, &st);
            let part = ans.particular.as_ref().map(|(combos, sind)| solution_latex(&ans, combos, sind, &st));
            let (body, value) = match (&ans.particular, &part) {
                (Some((combos, sind)), Some(p)) => (format!("{p}\\quad\\left(\\text{{一般解 }}{gen}\\right)"), (combos.clone(), sind.clone())),
                _ => (gen, (ans.general.clone(), ind.clone())),
            };
            let terms: Vec<Term> = ans.shown.iter().map(|(i, _)| combo_term(&ans.units, &value.0[*i], &value.1)).collect();
            rep.latex = body;
            rep.decimal = decimal;
            rep.ode_plot = plot_spec(&ans, &st, part.as_deref());
            rep.rules = ans.rules.clone();
            if ans.no_particular.is_some() {
                rep.rules.push("常微分方程式: 初期値の特殊解は出さない");
            }
            // 「行に追加」: 未知関数 y・独立変数 x の 1 本だけ（特殊解があればそれ、無ければ一般解。C_k は足した行でスライダーになる）
            if let ([(i, y)], "x") = (ans.shown.as_slice(), ans.var.as_str()) {
                if y == "y" {
                    let sti = latex::Style { decimal, input: true };
                    rep.input_latex = format!("y={}", combo_latex(&ans.units, &value.0[*i], &value.1, &sti));
                    rep.add_row = true;
                }
            }
            rep.engine = if terms.len() == 1 { latex::to_engine(&terms[0]) } else { String::new() };
            rep.outcome = Outcome::Found(if terms.len() == 1 { terms[0].clone() } else { Term::Tuple(terms) });
        }
        Err(Stop::TimeUp) => rep.outcome = Outcome::NotFound("時間切れ".into()),
        Err(Stop::NotFound(s)) => rep.outcome = Outcome::NotFound(s),
        Err(Stop::NotExist(s)) => rep.outcome = Outcome::NotExist(s),
    }
    Some(rep)
}
