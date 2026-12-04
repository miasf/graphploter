//! 記号で 0 か確かめる（文書 8 の IG0 の 7: 不定積分の答えを微分して中身に戻ること）。
//!
//! 式を「x と核（$\sin\theta$・$\cos\theta$・$e^{hx}$・根号・そのほかの関数）の多項式の分数」に直し、
//! 分子を核の間の関係（$\sin^2\theta = 1 - \cos^2\theta$、$(b^{1/q})^q = b$、$i^2 = -1$）で簡約して 0 になるかを見る。
//! - 三角関数は、引数が $ax$（$a$ は有理数）なら共通の元 $\theta = gx$ の倍角に直す（チェビシェフの式）。ほかの引数は引数ごとの組
//! - $\tan$・$\sec$・$\csc$・$\cot$ は $\sin$・$\cos$ の分数に、$\sinh$・$\cosh$・$\tanh$ は指数関数に直す
//! - $B^{ax + c + r}$（$B$ は $e$ か正の有理数）は $(B^{hx})^{a/h} \cdot B^c \cdot B^r$。$e^{c\ln v}$ は $v^c$
//! - $\lvert u\rvert^{2k}$ は $u^{2k}$（実数の変数）
//!
//! 0 になれば「0」（使った変形は全部恒等式なので確か）。ならなければ「示せない」（関係の足りない所があるかもしれないので、
//! 0 でないとは言わない。呼ぶ側は数値で確かめる）

use super::mpoly::{Big, Frac, MPoly};
use super::num::{self, Int, Rat};
use dashu::base::Abs;
use super::term::{add, call, mul, neg, pow, Atom, Term};
use crate::functions::Func;

/// 変数の数の上限（x と核）
const NV: usize = 32;

/// 結果
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// 記号で 0 と示せた
    Zero,
    /// 0 と示せない（理由）
    NotShown(String),
}

/// 核（多項式の変数）
#[derive(Debug, Clone, PartialEq)]
pub enum Kernel {
    X,
    /// $\sin\theta$・$\cos\theta$（θ は元の引数）
    Sin(Term),
    Cos(Term),
    /// $B^{hx}$（B は e か正の有理数、h は刻み）
    Exp(Term, Rat),
    /// $b^{1/q}$（b は数）
    Root(Term, u32),
    /// $P^{1/q}$（P は核の多項式を、係数が互いに素な整数になるよう正の数で割ったもの。
    /// $\sqrt{4-x^2}$ と $\sqrt{1-x^2/4}$、$\sqrt{2x-x^2}$ と $\sqrt{1-(x-1)^2}$ を同じ核にする）
    RootPoly(MPoly, u32),
    /// そのほか（文字・定数・関数の値）
    Opaque(Term),
}

fn has(t: &Term, x: &str) -> bool {
    match t {
        Term::Sym(s) => s == x,
        Term::Num(_) | Term::Atom(_) => false,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().any(|a| has(a, x)),
        Term::Pow(b, e) => has(b, x) || has(e, x),
    }
}

/// 有理数の最大公約数（分子の gcd / 分母の lcm）
fn rat_gcd(a: &Rat, b: &Rat) -> Rat {
    let (a, b) = (a.clone().abs(), b.clone().abs());
    if a.is_zero() {
        return b;
    }
    if b.is_zero() {
        return a;
    }
    let n = num::gcd(&Int::from(a.numerator().clone()), &Int::from(b.numerator().clone()));
    let d = num::lcm(&Int::from(a.denominator().clone()), &Int::from(b.denominator().clone()));
    Rat::from_parts_signed(n, d)
}

/// $u = ax + c + r$ に分ける（a は有理数、c は x を含まない、r はそのほか）
pub fn split_linear(u: &Term, x: &str) -> (Rat, Term, Term) {
    let parts: Vec<Term> = match u {
        Term::Add(v) => v.clone(),
        other => vec![other.clone()],
    };
    let (mut a, mut c, mut r) = (Rat::ZERO, Vec::new(), Vec::new());
    for p in parts {
        if !has(&p, x) {
            c.push(p);
            continue;
        }
        match &p {
            Term::Sym(s) if s == x => a += Rat::ONE,
            Term::Mul(v) if v.len() == 2 && matches!(&v[0], Term::Num(_)) && v[1] == Term::Sym(x.into()) => a += v[0].as_rat().unwrap().clone(),
            _ => r.push(p),
        }
    }
    (a, add(c), add(r))
}

/// 前の書き換え: tan・sec・csc・cot を sin・cos に、双曲線関数を指数関数に、|u|^{2k} を u^{2k} に
pub fn prepare(t: &Term) -> Term {
    match t {
        Term::Add(v) => add(v.iter().map(prepare).collect()),
        Term::Mul(v) => mul(v.iter().map(prepare).collect()),
        Term::Pow(b, e) => {
            if let (Term::Fn(Func::Abs, a), Some(k)) = (&**b, e.as_rat().and_then(num::as_int)) {
                if a.len() == 1 && (&k % Int::from(2)).is_zero() {
                    return pow(prepare(&a[0]), (**e).clone());
                }
            }
            pow(prepare(b), prepare(e))
        }
        Term::Fn(f, a) if a.len() == 1 => {
            let u = prepare(&a[0]);
            let s = || call(Func::Sin, vec![u.clone()]);
            let c = || call(Func::Cos, vec![u.clone()]);
            let inv = |t: Term| pow(t, Term::int(-1));
            let ep = || pow(Term::Atom(Atom::E), u.clone());
            let em = || pow(Term::Atom(Atom::E), neg(u.clone()));
            match f {
                Func::Tan => mul(vec![s(), inv(c())]),
                Func::Sec => inv(c()),
                Func::Csc => inv(s()),
                Func::Cot => mul(vec![c(), inv(s())]),
                Func::Sinh => mul(vec![Term::rat(1, 2), add(vec![ep(), neg(em())])]),
                Func::Cosh => mul(vec![Term::rat(1, 2), add(vec![ep(), em()])]),
                Func::Tanh => mul(vec![add(vec![ep(), neg(em())]), inv(add(vec![ep(), em()]))]),
                Func::Exp => ep(),
                Func::Sqrt => pow(u, Term::rat(1, 2)),
                Func::Abs => {
                    // |e^u| = e^u（実数の u）
                    if matches!(&u, Term::Pow(b, _) if **b == Term::Atom(Atom::E)) {
                        return u;
                    }
                    call(*f, vec![u])
                }
                Func::Ln => {
                    // ln e^u = u
                    if let Term::Pow(b, e) = &u {
                        if **b == Term::Atom(Atom::E) {
                            return (**e).clone();
                        }
                    }
                    call(*f, vec![u])
                }
                _ => call(*f, vec![u]),
            }
        }
        Term::Fn(f, a) => call(*f, a.iter().map(prepare).collect()),
        _ => t.clone(),
    }
}

/// 式から核の多項式の分数を作る道具
pub struct Kernels {
    x: String,
    pub vars: Vec<Kernel>,
    /// 関係 $v_i^k = r$
    rels: Vec<(usize, u32, MPoly)>,
    /// 三角関数の引数 → (元 θ, 倍数 k, ずれ b)。引数 = kθ + b
    trig: Vec<(Term, Term, i64, Term)>,
    /// 指数関数の底 → 刻み
    exps: Vec<(Term, Rat)>,
    /// 根号の底 → 根の次数
    roots: Vec<(Term, u32)>,
}

#[derive(Debug)]
pub enum Fail {
    Unsupported(String),
    Big,
}

impl From<Big> for Fail {
    fn from(_: Big) -> Fail {
        Fail::Big
    }
}

impl Kernels {
    /// 式 t（[`prepare`] した後）を前もって見て、三角関数の元・指数関数の刻み・根の次数を決める
    pub fn new(t: &Term, x: &str) -> Kernels {
        let mut k = Kernels { x: x.into(), vars: vec![Kernel::X], rels: Vec::new(), trig: Vec::new(), exps: Vec::new(), roots: Vec::new() };
        let mut args = Vec::new();
        k.scan(t, &mut args);
        // 三角関数: 引数を c·U + b（c は有理数、b は値の分かる定数）に分け、同じ U のものは共通の元 gU の倍数に
        // （U = x なら sin 2x と sin x、U = √x なら sin 2√x と sin √x、ずれ b: sin(x + π/6) = sin x cos(π/6) + cos x sin(π/6)）
        let mut parts: Vec<(Term, Rat, Term, Term)> = Vec::new(); // (引数, c, U, b)
        for a in &args {
            let (c, k0, r) = split_linear(a, x);
            // ずれ b は cos b が数になるもの（π/6 など）だけ外す。cos 1 のようなものは外さない
            let cb = call(Func::Cos, vec![k0.clone()]);
            let nice = k0.is_zero() || (cb.is_number() && !matches!(cb, Term::Fn(..)));
            let (b, body) = if nice { (k0.clone(), add(vec![mul(vec![Term::Num(c.clone()), Term::Sym(x.into())]), r.clone()])) } else { (Term::zero(), a.clone()) };
            let (cu, u) = if nice && r.is_zero() {
                (c.clone(), Term::Sym(x.into()))
            } else if matches!(body, Term::Add(_)) {
                (Rat::ONE, body.clone())
            } else {
                super::term::split_coeff(&body)
            };
            if cu.is_zero() {
                continue;
            }
            parts.push((a.clone(), cu, u, b));
        }
        for (a, c, u, b) in &parts {
            let g = parts.iter().filter(|p| p.2 == *u).fold(Rat::ZERO, |g, p| rat_gcd(&g, &p.1));
            let m = num::as_int(&(c.clone() / g.clone())).and_then(|m| i64::try_from(&m).ok()).unwrap_or(0);
            if m != 0 && m.abs() <= 24 {
                k.trig.push((a.clone(), mul(vec![Term::Num(g), u.clone()]), m, b.clone()));
            } else {
                k.trig.push((a.clone(), a.clone(), 1, Term::zero()));
            }
        }
        k
    }

    fn scan(&mut self, t: &Term, args: &mut Vec<Term>) {
        match t {
            Term::Add(v) | Term::Mul(v) => v.iter().for_each(|a| self.scan(a, args)),
            Term::Fn(Func::Sin | Func::Cos, a) if a.len() == 1 => {
                if has(&a[0], &self.x) && !args.contains(&a[0]) {
                    args.push(a[0].clone());
                }
                self.scan(&a[0], args);
            }
            Term::Fn(_, a) => a.iter().for_each(|y| self.scan(y, args)),
            Term::Pow(b, e) => {
                self.scan(b, args);
                self.scan(e, args);
                if let Some(q) = e.as_rat() {
                    let d = u32::try_from(q.denominator()).unwrap_or(0);
                    if d > 1 {
                        match self.roots.iter_mut().find(|(c, _)| *c == **b) {
                            Some(r) => r.1 = lcm_u32(r.1, d),
                            None => self.roots.push(((**b).clone(), d)),
                        }
                    }
                } else if has(e, &self.x) && !has(b, &self.x) {
                    let (a, _, _) = split_linear(e, &self.x);
                    if !a.is_zero() {
                        match self.exps.iter_mut().find(|(c, _)| *c == **b) {
                            Some(r) => r.1 = rat_gcd(&r.1, &a),
                            None => self.exps.push(((**b).clone(), a.abs())),
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn var(&mut self, k: Kernel) -> Result<usize, Fail> {
        if let Some(i) = self.vars.iter().position(|v| *v == k) {
            return Ok(i);
        }
        if self.vars.len() >= NV {
            return Err(Fail::Unsupported("核が多すぎます".into()));
        }
        self.vars.push(k);
        Ok(self.vars.len() - 1)
    }

    fn v(&self, i: usize) -> Frac {
        Frac::of(MPoly::var(NV, i))
    }

    /// 三角関数の元 θ の sin・cos の変数（関係 sin² = 1 − cos² も足す）
    fn trig_vars(&mut self, theta: &Term) -> Result<(usize, usize), Fail> {
        let s = self.var(Kernel::Sin(theta.clone()))?;
        let c = self.var(Kernel::Cos(theta.clone()))?;
        if !self.rels.iter().any(|(i, _, _)| *i == s) {
            let rhs = MPoly::one(NV).sub(&MPoly::var(NV, c).pow(2)?)?;
            self.rels.push((s, 2, rhs));
        }
        Ok((s, c))
    }

    /// sin(kθ)・cos(kθ) を sin θ・cos θ の多項式に
    fn multiple(&mut self, theta: &Term, k: i64) -> Result<(MPoly, MPoly), Fail> {
        let (s, c) = self.trig_vars(theta)?;
        let (sv, cv) = (MPoly::var(NV, s), MPoly::var(NV, c));
        let two_c = cv.scale(&Rat::from(Int::from(2)));
        let (mut s0, mut c0) = (MPoly::zero(NV), MPoly::one(NV));
        let (mut s1, mut c1) = (sv, cv);
        let m = k.unsigned_abs();
        if m == 0 {
            return Ok((s0, c0));
        }
        for _ in 1..m {
            let s2 = two_c.mul(&s1)?.sub(&s0)?;
            let c2 = two_c.mul(&c1)?.sub(&c0)?;
            s0 = s1;
            c0 = c1;
            s1 = s2;
            c1 = c2;
        }
        Ok((if k < 0 { s1.neg() } else { s1 }, c1))
    }

    /// 式を核の多項式の分数に
    pub fn conv(&mut self, t: &Term) -> Result<Frac, Fail> {
        if super::exhausted() {
            return Err(Fail::Big);
        }
        Ok(match t {
            Term::Num(q) => Frac::constant(NV, q.clone()),
            Term::Sym(s) if *s == self.x => self.v(0),
            Term::Sym(_) => {
                let i = self.var(Kernel::Opaque(t.clone()))?;
                self.v(i)
            }
            Term::Atom(Atom::I) => return self.conv(&Term::Pow(Box::new(Term::int(-1)), Box::new(Term::rat(1, 2)))),
            Term::Atom(_) => {
                let i = self.var(Kernel::Opaque(t.clone()))?;
                self.v(i)
            }
            Term::Add(v) => {
                let mut acc = Frac::constant(NV, Rat::ZERO);
                for a in v {
                    acc = acc.add(&self.conv(a)?)?;
                }
                acc
            }
            Term::Mul(v) => {
                let mut acc = Frac::constant(NV, Rat::ONE);
                for a in v {
                    acc = acc.mul(&self.conv(a)?)?;
                }
                acc
            }
            Term::Pow(b, e) => self.power(b, e)?,
            Term::Fn(f @ (Func::Sin | Func::Cos), a) if a.len() == 1 && has(&a[0], &self.x) => {
                let (theta, k, off) = match self.trig.iter().find(|(b, _, _, _)| *b == a[0]) {
                    Some((_, th, k, off)) => (th.clone(), *k, off.clone()),
                    None => (a[0].clone(), 1, Term::zero()),
                };
                let (s, c) = self.multiple(&theta, k)?;
                if off.is_zero() {
                    Frac::of(if *f == Func::Sin { s } else { c })
                } else {
                    // sin(kθ + b) = sin kθ cos b + cos kθ sin b、cos(kθ + b) = cos kθ cos b − sin kθ sin b
                    let cb = self.conv(&call(Func::Cos, vec![off.clone()]))?;
                    let sb = self.conv(&call(Func::Sin, vec![off]))?;
                    let (s, c) = (Frac::of(s), Frac::of(c));
                    if *f == Func::Sin {
                        s.mul(&cb)?.add(&c.mul(&sb)?)?
                    } else {
                        c.mul(&cb)?.add(&s.mul(&sb)?.mul(&Frac::constant(NV, -Rat::ONE))?)?
                    }
                }
            }
            Term::Fn(..) => {
                let i = self.var(Kernel::Opaque(t.clone()))?;
                self.v(i)
            }
            _ => return Err(Fail::Unsupported(format!("{t:?}"))),
        })
    }

    fn power(&mut self, b: &Term, e: &Term) -> Result<Frac, Fail> {
        if let Some(q) = e.as_rat() {
            if let Some(k) = num::as_int(q).and_then(|k| i64::try_from(&k).ok()) {
                return self.conv(b)?.pow(k)?.ok_or_else(|| Fail::Unsupported("0 の負のべき".into()));
            }
            // b^{p/q}: 根 K = b^{1/Q}（Q は前もって見た次数）の K^{pQ/q}
            let big_q = self.roots.iter().find(|(c, _)| c == b).map(|r| r.1).unwrap_or(u32::try_from(q.denominator()).unwrap_or(0));
            if big_q == 0 {
                return Err(Fail::Unsupported("根の次数".into()));
            }
            let j = q.clone() * Rat::from(Int::from(big_q));
            let j = num::as_int(&j).and_then(|j| i64::try_from(&j).ok()).ok_or_else(|| Fail::Unsupported("根の次数".into()))?;
            if !has(b, &self.x) {
                let key = Kernel::Root(b.clone(), big_q);
                let i = match self.vars.iter().position(|v| *v == key) {
                    Some(i) => i,
                    None => {
                        let base = self.conv(b)?;
                        let Some(c) = base.den.as_constant() else { return Err(Fail::Unsupported("根号の中が分数".into())) };
                        let rhs = base.num.scale(&(Rat::ONE / c));
                        let i = self.var(key)?;
                        self.rels.push((i, big_q, rhs));
                        i
                    }
                };
                return self.v(i).pow(j)?.ok_or_else(|| Fail::Unsupported("0 の負のべき".into()));
            }
            // 文字を含む底: b = κ·P（κ > 0 は数、P は係数が互いに素な整数）、b^q = κ^q · K^{qQ}（K = P^{1/Q}）
            let base = self.conv(b)?;
            let Some(c) = base.den.as_constant() else { return Err(Fail::Unsupported("根号の中が分数".into())) };
            let p = base.num.scale(&(Rat::ONE / c));
            let kappa = content(&p);
            if kappa.is_zero() {
                return Err(Fail::Unsupported("0 の根".into()));
            }
            let p0 = p.scale(&(Rat::ONE / kappa.clone()));
            let key = Kernel::RootPoly(p0.clone(), big_q);
            let i = match self.vars.iter().position(|v| *v == key) {
                Some(i) => i,
                None => {
                    let i = self.var(key)?;
                    self.rels.push((i, big_q, p0));
                    i
                }
            };
            let k = self.v(i).pow(j)?.ok_or_else(|| Fail::Unsupported("0 の負のべき".into()))?;
            if kappa == Rat::ONE {
                return Ok(k);
            }
            let kq = self.conv(&pow(Term::Num(kappa), Term::Num(q.clone())))?;
            return Ok(k.mul(&kq)?);
        }
        if !has(e, &self.x) {
            if has(b, &self.x) {
                return Err(Fail::Unsupported("文字の指数".into()));
            }
            let i = self.var(Kernel::Opaque(Term::Pow(Box::new(b.clone()), Box::new(e.clone()))))?;
            return Ok(self.v(i));
        }
        if has(b, &self.x) {
            return Err(Fail::Unsupported("x^x の形".into()));
        }
        // B^{ax + c + r}
        let (a, c, r) = split_linear(e, &self.x);
        let mut acc = Frac::constant(NV, Rat::ONE);
        if !a.is_zero() {
            let h = self.exps.iter().find(|(d, _)| d == b).map(|r| r.1.clone()).unwrap_or(a.clone().abs());
            let k = num::as_int(&(a / h.clone())).and_then(|k| i64::try_from(&k).ok()).ok_or_else(|| Fail::Unsupported("指数の刻み".into()))?;
            let i = self.var(Kernel::Exp(b.clone(), h))?;
            acc = acc.mul(&self.v(i).pow(k)?.ok_or(Fail::Big)?)?;
        }
        if !c.is_zero() {
            acc = acc.mul(&self.conv(&pow(b.clone(), c))?)?;
        }
        if !r.is_zero() {
            // e^{c ln v} = v^c
            let parts: Vec<Term> = match &r {
                Term::Add(v) => v.clone(),
                other => vec![other.clone()],
            };
            let mut rest = Vec::new();
            for p in parts {
                let (cf, body) = super::term::split_coeff(&p);
                match (&body, b == &Term::Atom(Atom::E)) {
                    (Term::Fn(Func::Ln, v), true) if v.len() == 1 => acc = acc.mul(&self.conv(&pow(v[0].clone(), Term::Num(cf)))?)?,
                    _ => rest.push(p),
                }
            }
            if !rest.is_empty() {
                let i = self.var(Kernel::Opaque(pow(b.clone(), add(rest))))?;
                acc = acc.mul(&self.v(i))?;
            }
        }
        Ok(acc)
    }

    /// 関係で分子を簡約する
    pub fn reduce(&self, p: &MPoly) -> Result<MPoly, Big> {
        let mut cur = p.clone();
        for _ in 0..24 {
            let mut changed = false;
            for (i, k, r) in &self.rels {
                if cur.deg_in(*i) >= *k {
                    cur = cur.reduce(*i, *k, r)?;
                    changed = true;
                }
            }
            if !changed {
                return Ok(cur);
            }
        }
        Err(Big)
    }
}

/// 多項式の係数の正の「内容」（分子の gcd / 分母の lcm）。p を割ると係数が互いに素な整数になる
fn content(p: &MPoly) -> Rat {
    p.t.values().fold(Rat::ZERO, |g, c| rat_gcd(&g, c))
}

fn lcm_u32(a: u32, b: u32) -> u32 {
    fn g(a: u32, b: u32) -> u32 {
        if b == 0 { a } else { g(b, a % b) }
    }
    a / g(a, b) * b
}

/// 式 t（x の式）が恒等的に 0 か、記号で確かめる
pub fn is_zero(t: &Term, x: &str) -> Verdict {
    let p = prepare(t);
    if p.is_zero() {
        return Verdict::Zero;
    }
    let mut k = Kernels::new(&p, x);
    let f = match k.conv(&p) {
        Ok(f) => f,
        Err(Fail::Big) => return Verdict::NotShown("式が大きすぎます".into()),
        Err(Fail::Unsupported(s)) => return Verdict::NotShown(format!("扱えない形（{s}）")),
    };
    match k.reduce(&f.num) {
        Ok(n) if n.is_zero() => Verdict::Zero,
        Ok(n) => Verdict::NotShown(format!("簡約した分子の項が {} 個残ります", n.len())),
        Err(Big) => Verdict::NotShown("式が大きすぎます".into()),
    }
}

/// a = c·b となる有理数 c（b ≠ 0。記号で示せなければ None）。不定積分の $\int\frac{cD'}{D} = c\ln|D|$ に使う
pub fn ratio(a: &Term, b: &Term, x: &str) -> Option<Rat> {
    let (pa, pb) = (prepare(a), prepare(b));
    let mut k = Kernels::new(&add(vec![pa.clone(), pb.clone()]), x);
    let (fa, fb) = (k.conv(&pa).ok()?, k.conv(&pb).ok()?);
    let na = k.reduce(&fa.num.mul(&fb.den).ok()?).ok()?;
    let nb = k.reduce(&fb.num.mul(&fa.den).ok()?).ok()?;
    let (key, cb) = nb.t.iter().next_back()?;
    let c = na.t.get(key)?.clone() / cb.clone();
    let diff = k.reduce(&na.sub(&nb.scale(&c)).ok()?).ok()?;
    (diff.is_zero() && !c.is_zero()).then_some(c)
}

/// 原始関数 g を微分すると f に戻ることを記号で確かめる
pub fn derivative_is(g: &Term, f: &Term, x: &str) -> Verdict {
    match super::diff::diff(g, x) {
        Ok(d) => is_zero(&add(vec![d, neg(f.clone())]), x),
        Err(e) => Verdict::NotShown(format!("微分できません（{e:?}）")),
    }
}
