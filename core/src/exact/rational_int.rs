//! 有理関数の不定積分（計画 `docs/plan-exact-areas.md` の IG1）。有理関数の原始関数はいつも初等関数で書けるので、必ず答えを出す。
//!
//! 1. 多項式の部分を割り算で分ける
//! 2. 分母を有理数の上で因数分解して部分分数にし、既約な因数 $f$ ごとに積分する（分解しきれなければ、分母全体を 1 つの因数として扱う）
//!    - 1 次の因数: $\frac{c}{(px+q)^j}$ はべきか $\frac{c}{p}\ln\lvert px+q\rvert$（学校の形）
//!    - 2 次以上の因数: **Hermite の簡約**（Mack の 1 次の版）で $\int\frac{A}{f^k} = \frac{B}{f^{k-1}} + \int\frac{h}{f}$（有理の部分と、分母が無平方の残り）
//! 3. 対数の部分 $\int\frac{h}{F}$（$F$ は無平方）: **Rothstein–Trager** の終結式 $R(z) = \operatorname{res}_x(F, h - zF')$ の
//!    既約な因数 $q$ ごとに、根 $\alpha$（留数）を体 $\mathbb Q(\sqrt{p_1}, \ldots)(i)$ の中でちょうど求められれば
//!    （$q$ が 1 次・2 次と、分解体が 2 次体を合わせたものの 4 次）、$S_\alpha = \gcd(F, h - \alpha F')$ をその体の上で作り
//!    - $\alpha$ が実数: $\alpha\ln\lvert S_\alpha\rvert$（$S_\alpha$ が実根を持たなければ絶対値なし）
//!    - $\alpha = a \pm bi$ の組: $a\ln(P^2 + Q^2) + b\,\mathrm{LogToAtan}(P, Q)$（$S_\alpha = P + iQ$。**Rioboo の方法**で、
//!      多項式の $\arctan$ の和にする。$\arctan\frac{P}{Q}$ と違って不連続が無い）
//!
//!    求められなければ、分母の根の和の形（RootSum。Mathematica の `RootSum` と同じ）$\sum_{F(\omega)=0}\frac{h(\omega)}{F'(\omega)}\ln(x - \omega)$ にする
//!    （[`RootSum`]。式 [`Term`] では書けないので、[`report`] が画面の LaTeX を作る）
//!
//! 出した原始関数は、微分して元に戻ることを記号で（[`check_symbolic`]: 微分した式を $\mathbb Q(\sqrt{p_1}, \ldots)$ の係数の有理関数に直し、
//! 元との差が 0）と数値で（[`check_numeric`]: いくつかの点で、原始関数の値の中心差分と元の値を比べる）確かめられる

use super::algebraic::QRad;
use super::num::{self, Int, Rat};
use super::poly::{self, Poly};
use super::term::{add, call, mul, pow, Term};
use super::{ball, Budget, Outcome, Report, Stop};
use crate::eval::Params;
use crate::functions::Func;
use crate::parser::Expr;

fn ri(n: i64) -> Rat {
    Rat::from(Int::from(n))
}

fn has(t: &Term, x: &str) -> bool {
    match t {
        Term::Sym(s) => s == x,
        Term::Num(_) | Term::Atom(_) => false,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().any(|a| has(a, x)),
        Term::Pow(b, e) => has(b, x) || has(e, x),
    }
}

fn time_up() -> Result<(), Stop> {
    if super::exhausted() {
        Err(Stop::TimeUp)
    } else {
        Ok(())
    }
}

// ---------------------------------------------------------------- 係数の体

/// 係数の体（実数の根号の体 [`QRad`] と、その複素数 [`CRad`]）
pub(crate) trait Field: Clone + PartialEq + std::fmt::Debug {
    fn from_rat(q: Rat) -> Self;
    fn add(&self, o: &Self) -> Self;
    fn neg(&self) -> Self;
    fn mul(&self, o: &Self) -> Self;
    fn inv(&self) -> Option<Self>;
    fn is_zero(&self) -> bool;
    fn zero() -> Self {
        Self::from_rat(Rat::ZERO)
    }
    fn sub(&self, o: &Self) -> Self {
        self.add(&o.neg())
    }
}

impl Field for QRad {
    fn from_rat(q: Rat) -> Self {
        QRad::rational(q)
    }
    fn add(&self, o: &Self) -> Self {
        QRad::add(self, o)
    }
    fn neg(&self) -> Self {
        QRad::neg(self)
    }
    fn mul(&self, o: &Self) -> Self {
        QRad::mul(self, o)
    }
    fn inv(&self) -> Option<Self> {
        self.inverse()
    }
    fn is_zero(&self) -> bool {
        QRad::is_zero(self)
    }
}

/// 複素数 $a + bi$（$a, b$ は [`QRad`]）
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CRad {
    re: QRad,
    im: QRad,
}

impl Field for CRad {
    fn from_rat(q: Rat) -> Self {
        CRad { re: QRad::rational(q), im: QRad::rational(Rat::ZERO) }
    }
    fn add(&self, o: &Self) -> Self {
        CRad { re: self.re.add(&o.re), im: self.im.add(&o.im) }
    }
    fn neg(&self) -> Self {
        CRad { re: self.re.neg(), im: self.im.neg() }
    }
    fn mul(&self, o: &Self) -> Self {
        CRad { re: self.re.mul(&o.re).sub(&self.im.mul(&o.im)), im: self.re.mul(&o.im).add(&self.im.mul(&o.re)) }
    }
    fn inv(&self) -> Option<Self> {
        // (a − bi) / (a² + b²)
        let n = self.re.mul(&self.re).add(&self.im.mul(&self.im)).inverse()?;
        Some(CRad { re: self.re.mul(&n), im: self.im.neg().mul(&n) })
    }
    fn is_zero(&self) -> bool {
        self.re.is_zero() && self.im.is_zero()
    }
}

/// 体の係数の多項式（係数は低い次数から。末尾の 0 は持たない）
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct FPoly<F: Field>(Vec<F>);

impl<F: Field> FPoly<F> {
    fn new(mut c: Vec<F>) -> Self {
        while c.last().is_some_and(|a| a.is_zero()) {
            c.pop();
        }
        FPoly(c)
    }
    fn of(p: &Poly) -> Self {
        FPoly::new(p.0.iter().map(|c| F::from_rat(c.clone())).collect())
    }
    fn constant(c: F) -> Self {
        FPoly::new(vec![c])
    }
    fn deg(&self) -> i64 {
        self.0.len() as i64 - 1
    }
    fn lc(&self) -> F {
        self.0.last().cloned().unwrap_or_else(F::zero)
    }
    fn is_zero(&self) -> bool {
        self.0.is_empty()
    }
    fn add(&self, o: &Self) -> Self {
        let n = self.0.len().max(o.0.len());
        FPoly::new((0..n).map(|k| self.0.get(k).cloned().unwrap_or_else(F::zero).add(&o.0.get(k).cloned().unwrap_or_else(F::zero))).collect())
    }
    fn neg(&self) -> Self {
        FPoly(self.0.iter().map(|c| c.neg()).collect())
    }
    fn sub(&self, o: &Self) -> Self {
        self.add(&o.neg())
    }
    fn scale(&self, c: &F) -> Self {
        FPoly::new(self.0.iter().map(|a| a.mul(c)).collect())
    }
    fn mul(&self, o: &Self) -> Self {
        if self.is_zero() || o.is_zero() {
            return FPoly(Vec::new());
        }
        let mut c = vec![F::zero(); self.0.len() + o.0.len() - 1];
        for (i, a) in self.0.iter().enumerate() {
            if a.is_zero() {
                continue;
            }
            for (j, b) in o.0.iter().enumerate() {
                c[i + j] = c[i + j].add(&a.mul(b));
            }
        }
        super::spend((self.0.len() * o.0.len()) as u64 * 4);
        FPoly::new(c)
    }
    fn deriv(&self) -> Self {
        FPoly::new(self.0.iter().enumerate().skip(1).map(|(k, a)| a.mul(&F::from_rat(ri(k as i64)))).collect())
    }
    /// 商と余り（o は 0 でない）
    fn divrem(&self, o: &Self) -> (Self, Self) {
        let inv = o.lc().inv().expect("0 でない数の逆数");
        let mut r = self.clone();
        let mut q = vec![F::zero(); (self.deg() - o.deg() + 1).max(0) as usize];
        while !r.is_zero() && r.deg() >= o.deg() {
            let k = (r.deg() - o.deg()) as usize;
            let c = r.lc().mul(&inv);
            let mut sh = vec![F::zero(); k];
            sh.extend(o.0.iter().map(|a| a.mul(&c)));
            q[k] = c;
            // 係数の計算はちょうどなので、最高次はちょうど消える
            r = r.sub(&FPoly(sh));
            super::spend(o.0.len() as u64 * 4);
        }
        (FPoly::new(q), r)
    }
    fn monic(&self) -> Self {
        match self.lc().inv() {
            Some(i) => self.scale(&i),
            None => self.clone(),
        }
    }
    fn eval(&self, x: &F) -> F {
        let mut acc = F::zero();
        for c in self.0.iter().rev() {
            acc = acc.mul(x).add(c);
        }
        acc
    }
}

/// 最大公約数（モニック）
fn fgcd<F: Field>(a: &FPoly<F>, b: &FPoly<F>) -> FPoly<F> {
    let (mut x, mut y) = (a.clone(), b.clone());
    while !y.is_zero() {
        let r = x.divrem(&y).1;
        x = y;
        y = r;
    }
    x.monic()
}

/// 拡張ユークリッド: $s a + t b = g$（g はモニックの最大公約数）
fn fext<F: Field>(a: &FPoly<F>, b: &FPoly<F>) -> (FPoly<F>, FPoly<F>, FPoly<F>) {
    let one = FPoly::constant(F::from_rat(Rat::ONE));
    let (mut r0, mut r1) = (a.clone(), b.clone());
    let (mut s0, mut s1) = (one.clone(), FPoly(Vec::new()));
    let (mut t0, mut t1) = (FPoly(Vec::new()), one);
    while !r1.is_zero() {
        let (q, r) = r0.divrem(&r1);
        r0 = std::mem::replace(&mut r1, r);
        let s = s0.sub(&q.mul(&s1));
        s0 = std::mem::replace(&mut s1, s);
        let t = t0.sub(&q.mul(&t1));
        t0 = std::mem::replace(&mut t1, t);
    }
    let inv = r0.lc().inv().unwrap_or_else(|| F::from_rat(Rat::ONE));
    (r0.scale(&inv), s0.scale(&inv), t0.scale(&inv))
}

// ---------------------------------------------------------------- 答えの形

/// 分母の根の和 $\sum_{P(\omega)=0}\frac{a(\omega)}{b(\omega)}\ln(x - \omega)$（根を根号で書けない対数の部分。Mathematica の `RootSum`）
#[derive(Debug, Clone, PartialEq)]
pub struct RootSum {
    /// 根を取る多項式（無平方の原始多項式）
    pub poly: Poly,
    /// 係数 $\frac{a(\omega)}{b(\omega)}$ の分子と分母（$b$ は $P$ と互いに素）
    pub num: Poly,
    pub den: Poly,
}

/// 和の文字（$\omega$）
const OMEGA: &str = "\\omega";

/// ω の多項式の LaTeX（次数の高い順。係数は整数）
fn omega_poly_latex(p: &Poly) -> String {
    let mut s = String::new();
    for (k, c) in p.0.iter().enumerate().rev() {
        if c.is_zero() {
            continue;
        }
        let negative = num::sign(c) < 0;
        let a = if negative { -c.clone() } else { c.clone() };
        if negative {
            s.push('-');
        } else if !s.is_empty() {
            s.push('+');
        }
        if a != Rat::ONE || k == 0 {
            s.push_str(&a.to_string());
        }
        match k {
            0 => {}
            1 => s.push_str(OMEGA),
            _ => s.push_str(&format!("{OMEGA}^{{{k}}}")),
        }
    }
    s
}

/// 整数 a と ω の多項式 p の積の LaTeX（a = 1 は書かない。p が 2 項以上で、前に a があるか後ろに `followed` の積が続くなら括弧に入れる）
fn times_latex(a: &Int, p: &Poly, followed: bool) -> String {
    let terms = p.0.iter().filter(|c| !c.is_zero()).count();
    let body = if p.deg() == 0 { String::new() } else if terms >= 2 { format!("\\left({}\\right)", omega_poly_latex(p)) } else { omega_poly_latex(p) };
    let lead = if p.deg() == 0 { a.clone() * num::as_int(&p.0[0]).unwrap_or(Int::ONE) } else { a.clone() };
    if lead == Int::ONE && !body.is_empty() {
        if followed { body } else { omega_poly_latex(p) }
    } else {
        format!("{lead}{body}")
    }
}

impl RootSum {
    /// 画面の LaTeX（先頭の符号つき: `-\sum_{…}…` か `\sum_{…}…`）。和の項は $\frac{a\,N(\omega)\ln(x-\omega)}{b\,D(\omega)}$
    pub fn latex(&self, x: &str) -> String {
        let (cn, np) = self.num.primitive();
        let (cd, dp) = self.den.primitive();
        let k = cn / cd;
        let negative = num::sign(&k) < 0;
        let k = if negative { -k } else { k };
        let (a, b) = (k.numerator().clone(), Int::from(k.denominator().clone()));
        let ln = format!("\\ln\\left({x}-{OMEGA}\\right)");
        let top = match times_latex(&a, &np, true).as_str() {
            "1" => ln,
            t => format!("{t}{ln}"),
        };
        let bottom = times_latex(&b, &dp, false);
        let summand = if bottom == "1" { top } else { format!("\\frac{{{top}}}{{{bottom}}}") };
        format!("{}\\sum_{{{}=0}}{summand}", if negative { "-" } else { "" }, omega_poly_latex(&self.poly))
    }

    /// 導関数 $\sum_\omega\frac{c(\omega)}{x - \omega}$ を有理関数で（分子, 分母）。根を使わず、ニュートンの恒等式の冪和で跡を取る:
    /// $c(\omega) \equiv G(\omega) \pmod P$ として $\sum_\omega\frac{G(\omega)}{x-\omega} = \frac{\sum_\omega G(\omega)\frac{P(x)-P(\omega)}{x-\omega}}{P(x)}$
    pub fn derivative(&self) -> (Poly, Poly) {
        let p = self.poly.monic();
        let n = p.deg() as usize;
        let (_, inv, _) = poly::ext_gcd(&self.den, &p);
        let g = self.num.mul(&inv).divrem(&p).1;
        // 冪和 s_k = Σ ω^k（ニュートンの恒等式）
        let mut s: Vec<Rat> = vec![ri(n as i64)];
        for k in 1..=2 * n {
            let mut acc = Rat::ZERO;
            for i in 1..=(k - 1).min(n) {
                acc += p.0[n - i].clone() * &s[k - i];
            }
            if k <= n {
                acc += ri(k as i64) * &p.0[n - k];
            }
            s.push(-acc);
        }
        // Tr(G ω^m) = Σ_l g_l s_{m+l}
        let tr = |m: usize| -> Rat { g.0.iter().enumerate().map(|(l, c)| c.clone() * &s[m + l]).fold(Rat::ZERO, |a, b| a + b) };
        // (P(x) − P(ω)) / (x − ω) = Σ_j p_j Σ_{i<j} x^i ω^{j−1−i}
        let mut numer = vec![Rat::ZERO; n.max(1)];
        for j in 1..=n {
            for (i, c) in numer.iter_mut().enumerate().take(j) {
                *c += p.0[j].clone() * tr(j - 1 - i);
            }
        }
        (Poly::new(numer), p)
    }
}

/// 有理関数の原始関数: 式で書ける部分と、根の和の部分
#[derive(Debug, Clone)]
pub struct RationalIntegral {
    pub term: Term,
    pub sums: Vec<RootSum>,
}

/// 有理数の上の多項式を、根号の係数の多項式の式に。`drop_const` なら定数倍を落とす（対数の中身。$\ln(cu) = \ln u + \ln c$）。
/// 係数が全部 1 つの数の有理数倍なら、その数 × 整数の係数の多項式（$\frac{\sqrt3}{3}(2x - 1)$）
fn qpoly_term(p: &FPoly<QRad>, x: &str, drop_const: bool) -> Term {
    let lead = p.lc();
    if let Some(inv) = lead.inverse() {
        let ratios: Option<Vec<Rat>> = p.0.iter().map(|c| c.mul(&inv).as_rational()).collect();
        if let Some(rs) = ratios {
            let (content, prim) = Poly::new(rs).primitive();
            if drop_const {
                return poly::from_poly(&prim, x);
            }
            return mul(vec![lead.scale(&content).to_term(), poly::from_poly(&prim, x)]);
        }
        if drop_const {
            // 最高次の係数を 1 にしてから、係数の分母を払う（$\ln\left|2x + 1 - \sqrt5\right|$。前は $x + \frac12 - \frac{\sqrt5}{2}$）
            let monic: Vec<QRad> = p.0.iter().map(|c| c.mul(&inv)).collect();
            let l = Rat::from(monic.iter().fold(Int::ONE, |l, c| num::lcm(&l, &c.denominator_lcm())));
            let xs = Term::Sym(x.into());
            return add(monic.iter().enumerate().filter(|(_, c)| !c.is_zero()).map(|(k, c)| mul(vec![c.scale(&l).to_term(), pow(xs.clone(), Term::int(k as i64))])).collect());
        }
    }
    let xs = Term::Sym(x.into());
    add(p.0.iter().enumerate().filter(|(_, c)| !c.is_zero()).map(|(k, c)| mul(vec![c.to_term(), pow(xs.clone(), Term::int(k as i64))])).collect())
}

/// 実数の係数の無平方の多項式の、実根の数（スツルムの列。係数の符号はちょうど決める）
fn real_root_count(p: &FPoly<QRad>) -> usize {
    if p.deg() < 1 {
        return 0;
    }
    let mut seq = vec![p.clone(), p.deriv()];
    while seq.len() < 64 {
        let n = seq.len();
        let r = seq[n - 2].divrem(&seq[n - 1]).1;
        if r.is_zero() {
            break;
        }
        seq.push(r.neg());
    }
    let changes = |signs: Vec<i32>| -> usize {
        let s: Vec<i32> = signs.into_iter().filter(|v| *v != 0).collect();
        s.windows(2).filter(|w| w[0] != w[1]).count()
    };
    let at_plus: Vec<i32> = seq.iter().map(|q| q.lc().sign()).collect();
    let at_minus: Vec<i32> = seq.iter().map(|q| if q.deg() % 2 == 0 { q.lc().sign() } else { -q.lc().sign() }).collect();
    changes(at_minus).saturating_sub(changes(at_plus))
}

/// Rioboo の LogToAtan: $\frac{d}{dx}\,i\ln\frac{A + iB}{A - iB}$ と同じ導関数を持つ $\sum 2\arctan(\text{多項式})$ の、多項式の並び
fn log_to_atan(a: &FPoly<QRad>, b: &FPoly<QRad>, out: &mut Vec<FPoly<QRad>>, depth: usize) -> Result<(), Stop> {
    time_up()?;
    if depth > 64 {
        return Err(Stop::NotFound("arctan への書き換えが終わりません".into()));
    }
    let (q, r) = a.divrem(b);
    if r.is_zero() {
        out.push(q);
        return Ok(());
    }
    if a.deg() < b.deg() {
        return log_to_atan(&b.neg(), a, out, depth + 1);
    }
    // B D − A C = G
    let (g, d, c) = fext(b, &a.neg());
    let (arg, rem) = a.mul(&d).add(&b.mul(&c)).divrem(&g);
    debug_assert!(rem.is_zero());
    out.push(arg);
    log_to_atan(&d, &c, out, depth + 1)
}

// ---------------------------------------------------------------- 留数（終結式の根）

/// $\sqrt u$（u は有理数。負なら $i\sqrt{-u}$）
fn sqrt_c(u: &Rat) -> Option<CRad> {
    if num::sign(u) >= 0 {
        Some(CRad { re: QRad::sqrt_rational(u)?, im: QRad::rational(Rat::ZERO) })
    } else {
        Some(CRad { re: QRad::rational(Rat::ZERO), im: QRad::sqrt_rational(&-u.clone())? })
    }
}

/// q(y + s)
fn shift(q: &Poly, s: &Rat) -> Poly {
    let lin = Poly::new(vec![s.clone(), Rat::ONE]);
    let mut acc = Poly::zero();
    for c in q.0.iter().rev() {
        acc = acc.mul(&lin).add(&Poly::constant(c.clone()));
    }
    acc
}

/// 既約な q の根を、根号の体の複素数でちょうど（1 次・2 次、4 次は分解方程式の 3 根が有理数のとき（ガロア群がクラインの四元群））。
/// 求められなければ None
fn floor_rat(t: &Rat) -> Int {
    let (n, d) = (t.numerator().clone(), Int::from(t.denominator().clone()));
    let q = n.clone() / d.clone();
    if n < Int::ZERO && q.clone() * d != n {
        q - Int::ONE
    } else {
        q
    }
}

/// 有理数の根を全部。係数が大きいと定数項と最高次の係数の約数の組（`poly::rational_roots`）が数千万になるので、並べずに:
/// スツルムの列で実根を 1 つずつの区間 (lo, hi] に分け、幅が 1/lc 未満になるまで二分して、区間の中の k/lc の形の数を 1 つだけ確かめる
/// （整数の係数の多項式の有理数の根 a/b の b は lc を割り切るので、根の lc 倍は整数）。重なった根は 1 つと数える。終わらなければ None
fn rational_roots_by_sturm(p: &Poly, budget: &Budget) -> Option<Vec<Rat>> {
    let mut roots = Vec::new();
    let (_, mut g) = p.primitive();
    if g.deg() < 1 {
        return Some(roots);
    }
    if g.0[0].is_zero() {
        roots.push(Rat::ZERO);
        while g.0.first().is_some_and(|c| c.is_zero()) {
            g.0.remove(0);
        }
    }
    if g.deg() < 1 {
        return Some(roots);
    }
    // 無平方の部分（整数の係数）
    let c = poly::gcd(&g, &g.deriv());
    let g = if c.deg() >= 1 { g.divrem(&c).0.primitive().1 } else { g };
    let lc = num::as_int(&g.lc())?;
    let lc = if lc < Int::ZERO { -lc } else { lc };
    let lcr = Rat::from(lc.clone());
    let mut seq = vec![g.clone(), g.deriv()];
    while seq.len() < 64 {
        let n = seq.len();
        let r = seq[n - 2].divrem(&seq[n - 1]).1;
        if r.is_zero() {
            break;
        }
        seq.push(r.scale(&-Rat::ONE));
    }
    // 符号の変わる回数 V(a)。(a, b] の根の数は V(a) − V(b)
    let var = |a: &Rat| -> usize {
        let s: Vec<i32> = seq.iter().map(|q| num::sign(&q.eval(a))).filter(|v| *v != 0).collect();
        s.windows(2).filter(|w| w[0] != w[1]).count()
    };
    // コーシーの上界: 根の絶対値 < 1 + max |a_i / a_n|
    let mut m = Rat::ZERO;
    for a in &g.0[..g.0.len() - 1] {
        let v = a.clone() / g.lc();
        let v = if num::sign(&v) < 0 { -v } else { v };
        if v > m {
            m = v;
        }
    }
    let bound = Rat::ONE + m;
    let lo0 = -bound.clone();
    let (v_lo, v_hi) = (var(&lo0), var(&bound));
    let mut stack = vec![(lo0, bound, v_lo, v_hi)];
    let mut steps = 0;
    while let Some((lo, hi, vl, vh)) = stack.pop() {
        if vl <= vh {
            continue;
        }
        steps += 1;
        if steps > 20_000 || budget.charge(seq.len() as u64).is_err() {
            return None;
        }
        if vl - vh == 1 && (hi.clone() - &lo) * &lcr < Rat::ONE {
            let k = floor_rat(&(lo.clone() * &lcr)) + Int::ONE;
            let cand = Rat::from_parts_signed(k, lc.clone());
            if cand <= hi && g.eval(&cand).is_zero() {
                roots.push(cand);
            }
            continue;
        }
        let mid = (lo.clone() + &hi) / ri(2);
        let vm = var(&mid);
        stack.push((lo, mid.clone(), vl, vm));
        stack.push((mid, hi, vm, vh));
    }
    roots.sort();
    Some(roots)
}

fn nice_roots(q: &Poly, budget: &Budget) -> Option<Vec<CRad>> {
    let q = q.monic();
    let half = CRad::from_rat(Rat::ONE / ri(2));
    match q.deg() {
        1 => Some(vec![CRad::from_rat(-q.0[0].clone())]),
        2 => {
            let (b, c) = (q.0[1].clone(), q.0[0].clone());
            let s = sqrt_c(&(b.clone() * &b - ri(4) * &c))?;
            let mb = CRad::from_rat(-b);
            Some(vec![mb.add(&s).mul(&half), mb.sub(&s).mul(&half)])
        }
        4 => {
            // z = y + s（s = −a₃/4）で y⁴ + p y² + r₁ y + r₀。分解方程式 u³ + 2p u² + (p² − 4r₀) u − r₁² = 0 の根 u_k = (y₁ + y_k)²
            let s = -q.0[3].clone() / ri(4);
            let d = shift(&q, &s);
            let (p, r1, r0) = (d.0[2].clone(), d.0[1].clone(), d.0[0].clone());
            let cubic = Poly::new(vec![-(r1.clone() * &r1), p.clone() * &p - ri(4) * &r0, ri(2) * &p, Rat::ONE]);
            let us = rational_roots_by_sturm(&cubic, budget)?;
            if us.len() != 3 {
                return None;
            }
            let sq: Vec<CRad> = us.iter().map(sqrt_c).collect::<Option<_>>()?;
            // y = (±√u₁ ± √u₂ ± √u₃)/2 のうち、ちょうど根になるもの
            let dc = FPoly::<CRad>::of(&d);
            let mut ys: Vec<CRad> = Vec::new();
            for signs in 0..8u32 {
                let mut y = CRad::zero();
                for (k, v) in sq.iter().enumerate() {
                    y = if signs >> k & 1 == 1 { y.sub(v) } else { y.add(v) };
                }
                let y = y.mul(&half);
                if dc.eval(&y).is_zero() && !ys.contains(&y) {
                    ys.push(y);
                }
            }
            if ys.len() != 4 {
                return None;
            }
            let sc = CRad::from_rat(s);
            Some(ys.into_iter().map(|y| y.add(&sc)).collect())
        }
        _ => None,
    }
}

/// 終結式 res(a, b)（有理数の上。ユークリッドの互除法で）
pub(crate) fn resultant(a: &Poly, b: &Poly) -> Rat {
    let (mut a, mut b) = (a.clone(), b.clone());
    let mut acc = Rat::ONE;
    loop {
        if a.is_zero() || b.is_zero() {
            return Rat::ZERO;
        }
        let (m, n) = (a.deg(), b.deg());
        if n == 0 {
            let mut p = Rat::ONE;
            for _ in 0..m {
                p *= b.lc();
            }
            return acc * p;
        }
        let r = a.divrem(&b).1;
        if r.is_zero() {
            return Rat::ZERO;
        }
        // res(a, b) = (−1)^{mn} lc(b)^{m − deg r} res(b, r)
        let k = r.deg();
        if (m * n) % 2 == 1 {
            acc = -acc;
        }
        for _ in 0..(m - k) {
            acc *= b.lc();
        }
        a = b;
        b = r;
    }
}

/// 因数分解（分母と、Rothstein–Trager の終結式）の予算。乱数の 8 次の分母で 1 つ 0.1 秒ほどまで
const FACTOR_WORK: u64 = 1_000_000;

/// $R(z) = \operatorname{res}_x(F, h - zF')$（F はモニック）。$z = 0, 1, \ldots, n$ の値から補間する
fn rt_resultant(h: &Poly, f: &Poly, budget: &Budget) -> Result<Poly, Stop> {
    let n = f.deg() as usize;
    let fp = f.deriv();
    let (mut xs, mut ys) = (Vec::new(), Vec::new());
    for k in 0..=n {
        budget.charge((n * n) as u64 + 1).map_err(|_| Stop::TimeUp)?;
        time_up()?;
        let z = ri(k as i64);
        ys.push(resultant(f, &h.sub(&fp.scale(&z))));
        xs.push(z);
    }
    Ok(poly::interpolate(&xs, &ys))
}

/// F = F_q F_r と分けたときの、F_q（留数が q の根になる根の因数）と h/F の F_q の部分の分子
fn split_for(h: &Poly, f: &Poly, q: &Poly) -> (Poly, Poly) {
    // T(x) = Σ q_i h^i F′^{d−i}（q(h/F′) の分母を払ったもの）
    let fp = f.deriv();
    let d = q.deg() as u32;
    let mut t = Poly::zero();
    for (i, c) in q.0.iter().enumerate() {
        t = t.add(&h.pow(i as u32).mul(&fp.pow(d - i as u32)).scale(c));
    }
    let fq = poly::gcd(f, &t);
    let fr = f.divrem(&fq).0;
    let (_, s, _) = poly::ext_gcd(&fr, &fq);
    let hq = h.mul(&s).divrem(&fq).1;
    (fq, hq)
}

/// 分母の根の和（F はモニックで無平方）
fn root_sum(h: &Poly, f: &Poly) -> RootSum {
    // h/F′ = h/(c P′)（F = c P、P は原始）
    let (c, prim) = f.primitive();
    RootSum { num: h.scale(&(Rat::ONE / c)), den: prim.deriv(), poly: prim }
}

/// $\int\frac{h}{F}$（F は無平方、deg h < deg F）の対数の部分。`irreducible` なら F は有理数の上で既約
fn log_part(h: &Poly, f: &Poly, irreducible: bool, x: &str, budget: &Budget) -> Result<(Vec<Term>, Vec<RootSum>), Stop> {
    let (mut terms, mut sums) = (Vec::new(), Vec::new());
    if h.is_zero() {
        return Ok((terms, sums));
    }
    let lc = f.lc();
    let f = f.monic();
    let h = h.scale(&(Rat::ONE / lc));
    let r = rt_resultant(&h, &f, budget)?;
    // 既約な F なら R = c q^m（q は既約）。そうでなければ R を因数分解する
    let comps: Vec<Poly> = if irreducible {
        poly::squarefree(&r).into_iter().map(|(g, _)| g).collect()
    } else {
        let fac = poly::factor(&r, &Budget::new(FACTOR_WORK));
        if !fac.complete {
            sums.push(root_sum(&h, &f));
            return Ok((terms, sums));
        }
        fac.factors.into_iter().map(|(g, _)| g).collect()
    };
    let fc = FPoly::<CRad>::of(&f);
    let hc = FPoly::<CRad>::of(&h);
    let fpc = fc.deriv();
    for q in &comps {
        time_up()?;
        let Some(roots) = nice_roots(q, budget) else {
            let (fq, hq) = if comps.len() == 1 { (f.clone(), h.clone()) } else { split_for(&h, &f, q) };
            sums.push(root_sum(&hq, &fq));
            continue;
        };
        for alpha in roots {
            time_up()?;
            if alpha.im.sign() < 0 {
                continue; // 共役の組は虚部が正のほうで書く
            }
            let s = fgcd(&fc, &hc.sub(&fpc.scale(&alpha)));
            if s.deg() < 1 {
                return Err(Stop::NotFound("留数の因数が見つかりません".into()));
            }
            let p = FPoly::<QRad>::new(s.0.iter().map(|c| c.re.clone()).collect());
            if alpha.im.is_zero() {
                // α ln|S|（S が実根を持たなければ、最高次の係数が正なので絶対値なし）
                let inner = qpoly_term(&p, x, true);
                let l = if p.deg() % 2 == 0 && real_root_count(&p) == 0 { call(Func::Ln, vec![inner]) } else { call(Func::Ln, vec![call(Func::Abs, vec![inner])]) };
                terms.push(mul(vec![alpha.re.to_term(), l]));
                continue;
            }
            // a ln(P² + Q²) + b LogToAtan(P, Q)
            let qq = FPoly::<QRad>::new(s.0.iter().map(|c| c.im.clone()).collect());
            if !alpha.re.is_zero() {
                let norm = p.mul(&p).add(&qq.mul(&qq));
                terms.push(mul(vec![alpha.re.to_term(), call(Func::Ln, vec![qpoly_term(&norm, x, true)])]));
            }
            let mut args = Vec::new();
            log_to_atan(&p, &qq, &mut args, 0)?;
            for arg in args {
                // arctan は奇関数: 中身の最高次の係数を正にする
                let (arg, c) = if arg.lc().sign() < 0 { (arg.neg(), alpha.im.scale(&ri(-2))) } else { (arg, alpha.im.scale(&ri(2))) };
                terms.push(mul(vec![c.to_term(), call(Func::Atan, vec![qpoly_term(&arg, x, false)])]));
            }
        }
    }
    Ok((terms, sums))
}

// ---------------------------------------------------------------- Hermite の簡約

/// $s a + t b = c$、deg s < deg b（c が gcd(a, b) で割り切れなければ None）
fn bezout(a: &Poly, b: &Poly, c: &Poly) -> Option<(Poly, Poly)> {
    let (g, s0, t0) = poly::ext_gcd(a, b);
    let (q, r) = c.divrem(&g);
    if !r.is_zero() {
        return None;
    }
    let (s, t) = (s0.mul(&q), t0.mul(&q));
    if b.deg() < 1 {
        return Some((Poly::zero(), c.divrem(b).0));
    }
    let (q2, r2) = s.divrem(b);
    Some((r2, t.add(&q2.mul(a))))
}

/// Hermite の簡約（Mack の 1 次の版。Bronstein『Symbolic Integration I』2.2）:
/// $\int\frac{A}{D} = \frac{G}{E} + \int\frac{H}{D^*}$（$D^* = D / \gcd(D, D')$ は無平方、deg A < deg D）。(G, E, H, D*) を返す
fn hermite(a: &Poly, d: &Poly) -> Option<(Poly, Poly, Poly, Poly)> {
    let mut a = a.clone();
    let mut dm = poly::gcd(d, &d.deriv());
    let ds = d.divrem(&dm).0;
    let e = dm.clone();
    let mut g = Poly::zero();
    while dm.deg() > 0 {
        if super::exhausted() {
            return None;
        }
        let dm2 = poly::gcd(&dm, &dm.deriv());
        let dms = dm.divrem(&dm2).0;
        // B (−D* D−′/D−) + C D−* = A
        let coef = ds.mul(&dm.deriv()).divrem(&dm).0.scale(&-Rat::ONE);
        let (b, c) = bezout(&coef, &dms, &a)?;
        a = c.sub(&b.deriv().mul(&ds.divrem(&dms).0));
        // g += B / D−（分母を E にそろえる。D− は E を割り切る）
        g = g.add(&b.mul(&e.divrem(&dm).0));
        dm = dm2;
    }
    Some((g, e, a, ds))
}

/// 有理の部分 G/E の式。E が f のべき（f は原始）なら $\frac{G\,\mathrm{lc}(f)^j}{f^j}$
fn fraction_term(g: &Poly, e: &Poly, f: Option<&Poly>, x: &str) -> Term {
    if g.is_zero() {
        return Term::zero();
    }
    let c = poly::gcd(g, e);
    let (g, e) = (g.divrem(&c).0, e.divrem(&c).0);
    if e.deg() < 1 {
        return poly::from_poly(&g.scale(&(Rat::ONE / e.lc())), x);
    }
    // 分子は 定数 × 整数の係数の多項式（分数を重ねない: \frac{3x^3+5x}{8(x^2+1)^2}）
    // （和 1 つに数を掛けると mul が配るので、数・和・分母を 1 つの積で作る）
    let frac = |g: &Poly, den: Term| -> Term {
        let (c, prim) = g.primitive();
        mul(vec![Term::Num(c), poly::from_poly(&prim, x), den])
    };
    if let Some(f) = f {
        if e.deg() % f.deg() == 0 {
            let j = (e.deg() / f.deg()) as u32;
            let fj = f.pow(j);
            if fj.monic() == e.monic() {
                // G/E = G lc(E)⁻¹ lc(f)^j / f^j
                let k = fj.lc() / e.lc();
                return frac(&g.scale(&k), pow(poly::from_poly(f, x), Term::int(-(j as i64))));
            }
        }
    }
    let (ce, pe) = e.primitive();
    frac(&g.scale(&(Rat::ONE / ce)), pow(poly::from_poly(&pe, x), Term::int(-1)))
}

/// 多項式の原始関数
fn poly_integral(p: &Poly, x: &str) -> Term {
    let integ = Poly::new(std::iter::once(Rat::ZERO).chain(p.0.iter().enumerate().map(|(k, a)| a.clone() / ri(k as i64 + 1))).collect());
    poly::from_poly(&integ, x)
}

fn ln_abs(u: Term) -> Term {
    call(Func::Ln, vec![call(Func::Abs, vec![u])])
}

/// $\int\frac{\text{num}}{\text{den}}dx$（den は 0 でない）。時間切れのほかは必ず答えを出す
pub fn integrate_rational(num: &Poly, den: &Poly, x: &str, budget: &Budget) -> Result<RationalIntegral, Stop> {
    // 約分
    let c = poly::gcd(num, den);
    let (num, den) = if c.deg() >= 1 { (num.divrem(&c).0, den.divrem(&c).0) } else { (num.clone(), den.clone()) };
    let mut out: Vec<Term> = Vec::new();
    let mut sums = Vec::new();
    let (q, r) = num.divrem(&den);
    if !q.is_zero() {
        out.push(poly_integral(&q, x));
    }
    if r.is_zero() {
        return Ok(RationalIntegral { term: add(out), sums });
    }
    // 分母の因数分解（クロネッカーの方法は次数 8 で重いので、別の予算。分解しきれなくても、残りの因数ごとに Hermite と対数の部分へ進む）
    let fac = poly::factor(&den, &Budget::new(FACTOR_WORK));
    match poly::apart_factored(&r, &den, &fac) {
        Some((_, parts)) => {
            // 既約な因数ごとに Σ_j a_j / f^j をまとめる
            let mut groups: Vec<(Poly, Vec<(Poly, u32)>)> = Vec::new();
            for (a, f, j) in parts {
                match groups.iter_mut().find(|(g, _)| *g == f) {
                    Some((_, v)) => v.push((a, j)),
                    None => groups.push((f, vec![(a, j)])),
                }
            }
            for (f, terms) in groups {
                time_up()?;
                if f.deg() == 1 {
                    // c / (p₁ x + p₀)^j。j ≥ 2 の項は分母を f^{k−1} にそろえて 1 つの分数にする
                    // （項ごとに足すと和の正規化が通分して $\frac{-x-\frac12}{(x-1)^2}$ と分数が重なる）
                    let p1 = f.0[1].clone();
                    let k = terms.iter().map(|(_, j)| *j).max().unwrap_or(1);
                    let mut g = Poly::zero();
                    for (a, j) in terms {
                        let c = a.0.first().cloned().unwrap_or(Rat::ZERO);
                        if c.is_zero() {
                            continue;
                        }
                        if j == 1 {
                            out.push(mul(vec![Term::Num(c / p1.clone()), ln_abs(poly::from_poly(&f, x))]));
                        } else {
                            // ∫ c f^{−j} = −c / (p₁ (j − 1)) · f^{−(j−1)}
                            g = g.add(&f.pow(k - j).scale(&(-c / (p1.clone() * ri(j as i64 - 1)))));
                        }
                    }
                    if !g.is_zero() {
                        out.push(fraction_term(&g, &f.pow(k - 1), Some(&f), x));
                    }
                    continue;
                }
                // A / f^k（A = Σ_j a_j f^{k−j}）→ Hermite → 対数の部分
                let k = terms.iter().map(|(_, j)| *j).max().unwrap_or(1);
                let mut a = Poly::zero();
                for (aj, j) in &terms {
                    a = a.add(&aj.mul(&f.pow(k - j)));
                }
                let (h, fs) = if k >= 2 {
                    let (g, e, h, ds) = hermite(&a, &f.pow(k)).ok_or(Stop::TimeUp)?;
                    out.push(fraction_term(&g, &e, Some(&f), x));
                    (h, ds)
                } else {
                    (a, f.clone())
                };
                let (qh, rh) = h.divrem(&fs);
                if !qh.is_zero() {
                    out.push(poly_integral(&qh, x));
                }
                let (t, s) = log_part(&rh, &fs, fac.complete, x, budget)?;
                out.extend(t);
                sums.extend(s);
            }
        }
        None => {
            // 分母を分解しきれない: 分母全体で Hermite の簡約と対数の部分
            let (g, e, h, ds) = hermite(&r, &den).ok_or(Stop::TimeUp)?;
            out.push(fraction_term(&g, &e, None, x));
            let (qh, rh) = h.divrem(&ds);
            if !qh.is_zero() {
                out.push(poly_integral(&qh, x));
            }
            let (t, s) = log_part(&rh, &ds, false, x, budget)?;
            out.extend(t);
            sums.extend(s);
        }
    }
    Ok(RationalIntegral { term: add(out), sums })
}

// ---------------------------------------------------------------- 確かめ

/// 記号での確かめの結果
#[derive(Debug, Clone, PartialEq)]
pub enum Symbolic {
    /// 微分して元との差がちょうど 0
    Zero,
    /// 差が 0 でない（間違い）
    NonZero,
    /// 根号の係数の有理関数に直せない形がある
    Unsupported(String),
}

type Rf = (FPoly<QRad>, FPoly<QRad>);

fn rf_reduce((n, d): Rf) -> Rf {
    if n.is_zero() {
        return (n, FPoly::constant(QRad::rational(Rat::ONE)));
    }
    let g = fgcd(&n, &d);
    let (n, d) = if g.deg() >= 1 { (n.divrem(&g).0, d.divrem(&g).0) } else { (n, d) };
    // 分母をモニックに
    let inv = d.lc().inverse().unwrap_or_else(|| QRad::rational(Rat::ONE));
    (n.scale(&inv), d.scale(&inv))
}

/// 根号の数（有理数・整数の平方根の有理数乗の積と和）を [`QRad`] に
fn qrad_const(t: &Term) -> Option<QRad> {
    match t {
        Term::Num(q) => Some(QRad::rational(q.clone())),
        Term::Pow(b, e) => {
            let (Term::Num(r), Term::Num(q)) = (&**b, &**e) else { return None };
            let k = q.clone() * ri(2);
            let k = i64::try_from(&num::as_int(&k)?).ok()?;
            if k.abs() > 64 {
                return None;
            }
            let root = QRad::sqrt_rational(r)?;
            let mut acc = QRad::rational(Rat::ONE);
            for _ in 0..k.abs() {
                acc = acc.mul(&root);
            }
            if k < 0 { acc.inverse() } else { Some(acc) }
        }
        Term::Mul(v) => v.iter().try_fold(QRad::rational(Rat::ONE), |a, f| Some(a.mul(&qrad_const(f)?))),
        Term::Add(v) => v.iter().try_fold(QRad::rational(Rat::ZERO), |a, f| Some(a.add(&qrad_const(f)?))),
        _ => None,
    }
}

/// 式を、根号の係数の x の有理関数に（$\lvert u\rvert$ は $u$ にする: $\frac{d}{dx}\ln\lvert u\rvert = \frac{u'}{u}$ は区間ごとに $\frac{d}{dx}\ln u$ と同じ）
fn to_rf(t: &Term, x: &str) -> Result<Rf, String> {
    time_up().map_err(|_| "時間切れ".to_string())?;
    let one = || FPoly::constant(QRad::rational(Rat::ONE));
    if !has(t, x) {
        let c = qrad_const(t).ok_or_else(|| format!("根号の数でない定数 {t:?}"))?;
        return Ok((FPoly::new(vec![c]), one()));
    }
    Ok(match t {
        Term::Sym(_) => (FPoly::new(vec![QRad::rational(Rat::ZERO), QRad::rational(Rat::ONE)]), one()),
        Term::Add(v) => {
            let mut acc = (FPoly(Vec::new()), one());
            for a in v {
                let (n, d) = to_rf(a, x)?;
                acc = rf_reduce((acc.0.mul(&d).add(&n.mul(&acc.1)), acc.1.mul(&d)));
            }
            acc
        }
        Term::Mul(v) => {
            let mut acc = (one(), one());
            for a in v {
                let (n, d) = to_rf(a, x)?;
                acc = rf_reduce((acc.0.mul(&n), acc.1.mul(&d)));
            }
            acc
        }
        Term::Pow(b, e) => {
            let k = e.as_rat().and_then(num::as_int).and_then(|k| i64::try_from(&k).ok()).ok_or_else(|| format!("整数でない指数 {e:?}"))?;
            if k.abs() > 64 {
                return Err("指数が大きすぎます".into());
            }
            let (bn, bd) = to_rf(b, x)?;
            let (bn, bd) = if k < 0 { (bd, bn) } else { (bn, bd) };
            let (mut n, mut d) = (one(), one());
            for _ in 0..k.abs() {
                n = n.mul(&bn);
                d = d.mul(&bd);
            }
            rf_reduce((n, d))
        }
        Term::Fn(Func::Abs, a) if a.len() == 1 => to_rf(&a[0], x)?,
        other => return Err(format!("有理関数に直せない形 {other:?}")),
    })
}

/// 原始関数（式の部分 `g` と根の和 `sums`）を微分すると `num/den` にちょうど戻るか（記号で: 根号の係数の有理関数の差が 0）
pub fn check_symbolic(g: &Term, sums: &[RootSum], num: &Poly, den: &Poly, x: &str) -> Symbolic {
    let d = match super::diff::diff(g, x) {
        Ok(d) => d,
        Err(e) => return Symbolic::Unsupported(format!("{e:?}")),
    };
    let (mut tn, mut td) = match to_rf(&d, x) {
        Ok(r) => r,
        Err(e) => return Symbolic::Unsupported(e),
    };
    for s in sums {
        let (sn, sd) = s.derivative();
        let (sn, sd) = (FPoly::<QRad>::of(&sn), FPoly::<QRad>::of(&sd));
        let r = rf_reduce((tn.mul(&sd).add(&sn.mul(&td)), td.mul(&sd)));
        tn = r.0;
        td = r.1;
    }
    // tn/td − num/den = 0
    let diff = tn.mul(&FPoly::of(den)).sub(&FPoly::of(num).mul(&td));
    if diff.is_zero() { Symbolic::Zero } else { Symbolic::NonZero }
}

/// 多項式の複素数の根（f64。デュラン・ケルナー法の後にニュートン法で磨く）
fn complex_roots(p: &Poly) -> Vec<num_complex::Complex64> {
    use num_complex::Complex64 as C;
    let n = p.deg().max(0) as usize;
    let lc = p.lc().to_f64().value();
    let c: Vec<C> = p.0.iter().map(|a| C::new(a.to_f64().value() / lc, 0.0)).collect();
    let eval = |z: C| c.iter().rev().fold(C::new(0.0, 0.0), |acc, a| acc * z + a);
    let deval = |z: C| c.iter().enumerate().skip(1).rev().fold(C::new(0.0, 0.0), |acc, (k, a)| acc * z + a * k as f64);
    let bound = 1.0 + c.iter().take(n).map(|a| a.norm()).fold(0.0, f64::max);
    let mut z: Vec<C> = (0..n).map(|k| C::from_polar(bound * 0.9, 0.4 + 2.0 * std::f64::consts::PI * k as f64 / n as f64)).collect();
    for _ in 0..2000 {
        let mut moved = 0.0f64;
        for i in 0..n {
            let mut den = C::new(1.0, 0.0);
            for j in 0..n {
                if i != j {
                    den *= z[i] - z[j];
                }
            }
            let step = eval(z[i]) / den;
            z[i] -= step;
            moved = moved.max(step.norm());
        }
        if moved < 1e-15 * bound {
            break;
        }
    }
    for zi in z.iter_mut() {
        for _ in 0..5 {
            let d = deval(*zi);
            if d.norm() == 0.0 {
                break;
            }
            *zi -= eval(*zi) / d;
        }
    }
    z
}

/// 原始関数を数値で確かめる: いくつかの有理数の点で、式の部分の値の中心差分（256 ビット）と、根の和の導関数（根は f64）を足したものが
/// 元の値と $10^{-9}$ の相対誤差で一致するか。一致した点の数を返す（3 点以上でなければ Err）
pub fn check_numeric(g: &Term, sums: &[RootSum], num: &Poly, den: &Poly, x: &str) -> Result<usize, String> {
    use num_complex::Complex64 as C;
    let roots: Vec<Vec<C>> = sums.iter().map(|s| complex_roots(&s.poly)).collect();
    let h = Rat::from_parts(Int::ONE, num::Nat::ONE << 60);
    let two_h = 2.0 * h.to_f64().value();
    let mut ok = 0;
    for (n, d) in [(3i64, 7u64), (11, 5), (-5, 2), (7, 3), (-13, 4), (1, 9), (17, 6), (-2, 7)] {
        let p = Rat::from_parts_signed(Int::from(n), Int::from(d));
        let dv = den.eval(&p);
        if dv.is_zero() {
            continue;
        }
        let want = (num.eval(&p) / dv).to_f64().value();
        // 式に数を代入して簡約すると大きな有理数の ln を素因数分解して遅いので、文字に球の値を入れて計算する
        let at = |v: Rat| -> Option<ball::Ball> {
            let xv = ball::value(&Term::Num(v), 320).ok()?;
            ball::with_values(vec![(x.to_string(), xv)], || ball::value(g, 192)).ok()
        };
        let (Some(gp), Some(gm)) = (at(p.clone() + &h), at(p.clone() - &h)) else { continue };
        let (re, im) = ball::add(&gp, &ball::neg(&gm)).to_f64();
        let mut got = C::new(re / two_h, im / two_h);
        for (s, rs) in sums.iter().zip(&roots) {
            let pf = p.to_f64().value();
            let ev = |q: &Poly, z: C| q.0.iter().rev().fold(C::new(0.0, 0.0), |acc, a| acc * z + a.to_f64().value());
            for w in rs {
                got += ev(&s.num, *w) / ev(&s.den, *w) / (C::new(pf, 0.0) - w);
            }
        }
        let err = (got - C::new(want, 0.0)).norm();
        if !(err <= 1e-9 * want.abs().max(1.0)) {
            return Err(format!("x = {n}/{d} で微分が {got} になり、元の値 {want} と違います"));
        }
        ok += 1;
    }
    if ok >= 3 {
        Ok(ok)
    } else {
        Err("確かめられる点が足りません".into())
    }
}

// ---------------------------------------------------------------- 根の和の答えの行

/// 不定積分の行 `@int(x) 有理関数` で、答えに根の和（[`RootSum`]）が要るものの答え。式で書ける答えは今までの道（`integrate.rs`）が出すので None。
/// 根の和は行として読めないので「行に追加」は出さない（`input_latex`・`engine` は空）
pub fn report(source: &str, params: &Params, work: u64) -> Option<Report> {
    let defs = crate::expand::current_defs();
    let e = crate::parser::parse_with(source, &defs.names()).ok()?;
    let Expr::Binder { op, var, args, body } = &e else { return None };
    if op != "int" || !args.is_empty() {
        return None;
    }
    let (r, used) = super::with_work_limit(work, || -> Result<_, Stop> {
        let mut c = super::convert::Converter::new(&defs, params);
        let f = c.integrand(var, body)?;
        let (n, d) = poly::to_rational(&f, var).ok_or_else(|| Stop::NotFound("有理関数ではありません".into()))?;
        let res = integrate_rational(&n, &d, var, &Budget::new(work))?;
        Ok((n, d, res, c.decimal))
    });
    let (n, d, ri, decimal) = r.ok()?;
    if ri.sums.is_empty() || d.is_zero() {
        return None;
    }
    let mut rep = Report { decimal, work: used, ..Report::new(Outcome::NotFound(String::new())) };
    match check_symbolic(&ri.term, &ri.sums, &n, &d, var) {
        Symbolic::Zero => rep.rules.push("不定積分: 微分して戻ることを記号で確かめた"),
        other => {
            rep.outcome = Outcome::Rejected(format!("原始関数を微分しても中身に戻りません（{other:?}）"));
            return Some(rep);
        }
    }
    if let Err(e) = check_numeric(&ri.term, &ri.sums, &n, &d, var) {
        rep.outcome = Outcome::Rejected(format!("原始関数を微分しても中身に戻りません（{e}）"));
        return Some(rep);
    }
    rep.rules.push("不定積分: 微分して戻ることを数値で確かめた");
    rep.rules.push("有理関数の積分: 留数を根号で書けない対数の部分は、分母の根の和");
    let st = super::latex::Style { decimal, input: false };
    let mut latex = if ri.term.is_zero() { String::new() } else { super::latex::to_latex(&ri.term, &st) };
    for s in &ri.sums {
        let l = s.latex(var);
        if !latex.is_empty() && !l.starts_with('-') {
            latex.push('+');
        }
        latex.push_str(&l);
    }
    rep.latex = format!("{latex}+C");
    rep.outcome = Outcome::Found(ri.term);
    Some(rep)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(c: &[i64]) -> Poly {
        Poly::new(c.iter().map(|&a| ri(a)).collect())
    }

    #[test]
    fn resultant_matches_roots() {
        // res(x² − 1, x − 2) = (1 − 2)(−1 − 2) = 3
        assert_eq!(resultant(&p(&[-1, 0, 1]), &p(&[-2, 1])), ri(3));
        // R(z) for 1/(x² + 1): Π (1 − 2zζ) = 1 + 4z²
        let r = rt_resultant(&p(&[1]), &p(&[1, 0, 1]), &Budget::unlimited()).unwrap();
        assert_eq!(r, p(&[1, 0, 4]));
    }

    #[test]
    fn quartic_roots_of_x4_plus_1() {
        // 256 z⁴ + 1（1/(x⁴ + 1) の留数）は Q(i, √2) の中
        let r = nice_roots(&p(&[1, 0, 0, 0, 256]), &Budget::unlimited()).unwrap();
        assert_eq!(r.len(), 4);
        // x⁴ − 2 の根は 4 乗根なので、根号の体の 2 次の合成には入らない
        assert!(nice_roots(&p(&[-2, 0, 0, 0, 1]), &Budget::unlimited()).is_none());
    }

    #[test]
    fn rational_roots_with_big_coefficients() {
        // 1/(x⁴ + 3x² + 1) の部分の分解方程式（乱数の例の 1 つ）。約数の組は 2835 × 7203 個あるが、スツルムの二分ならすぐ
        let big = |s: &str| Rat::from(s.parse::<Int>().unwrap());
        let cubic = Poly::new(vec![
            big("-770769703434350670400"),
            big("-557631340261660252273140"),
            big("-10616015975805697562114661"),
            big("23230023417938870579201796"),
        ]);
        let q = |n: i64, d: i64| Rat::from_parts_signed(Int::from(n), Int::from(d));
        let want = vec![q(-8317456, 179747649), q(-255380, 179747649), q(362866805, 718990596)];
        assert_eq!(rational_roots_by_sturm(&cubic, &Budget::new(100_000)), Some(want));
        // 重なった根・0 の根・無理数の根
        assert_eq!(rational_roots_by_sturm(&p(&[0, 0, -2, 0, 1]).mul(&p(&[-3, 2]).pow(2)), &Budget::unlimited()), Some(vec![ri(0), q(3, 2)]));
        assert_eq!(rational_roots_by_sturm(&p(&[-2, 0, 1]), &Budget::unlimited()), Some(vec![]));
    }

    #[test]
    fn qrad_sign_is_exact() {
        // √2 + √3 − √10 ≈ −0.0164（f64 でなく符号をちょうど決める）
        let s = |n: i64| QRad::sqrt_rational(&ri(n)).unwrap();
        assert_eq!(s(2).add(&s(3)).sub(&s(10)).sign(), -1);
        assert_eq!(s(2).add(&s(3)).sub(&s(9)).sign(), 1);
        assert_eq!(s(2).mul(&s(2)).sub(&QRad::rational(ri(2))).sign(), 0);
    }
}
