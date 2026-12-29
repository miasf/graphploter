//! 数論の和・関数の入る漸近の主張（文書 36 の RG9）: $\pi_{\mathbb P}(x)\sim\frac x{\ln x}$・$\sum_{n\le x}\varphi(n)\sim\frac3{\pi^2}x^2$・$\varphi(n)=O(n)$。
//!
//! 数値で調べた比が 1 に近いことは、証明ではない。ここでは、証明された定理の「主な項 $M$ と、誤差の大きさ $E$」の表（[`sum_theorem`]・[`Known`]）を使い、
//! 使った定理の名前を必ず書く。比 $\frac{f-h}g$ の中の関数を $M+O(E)$ に替えて計算し（[`Approx`]）、誤差の項が 0 に近づくときだけ極限を言う。
//! 誤差が消えない主張（$\pi_{\mathbb P}(x)=\operatorname{li}(x)+O(\sqrt x\ln x)$ など）は「決められません」。
//!
//! $\varphi(n)$・$d(n)$ のように、番号ごとに大きく揺れる関数は、主な項が無い。上からの大きさ・何度も届く大きさの表（[`Wild`]）で決める。
//!
//! 表に置くのは、名前の付いた定理だけ。使う側の文字・係数・$h$・$g$ は何でもよい。

use super::{exact_limit, factors, terms, Limit, Ratio, Sign, Toward};
use crate::diff::{add, div, mul, sub};
use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use std::cell::RefCell;

fn n(v: f64) -> Expr {
    Expr::Num(v)
}

fn ln(e: &Expr) -> Expr {
    Expr::Call(Func::Ln, vec![e.clone()])
}

fn pow(e: &Expr, k: f64) -> Expr {
    if k == 1.0 { e.clone() } else { Expr::Bin(BinOp::Pow, Box::new(e.clone()), Box::new(n(k))) }
}

/// オイラーの定数 $\gamma=-\psi(1)$
fn gamma() -> Expr {
    Expr::Neg(Box::new(Expr::Call(Func::Digamma, vec![n(1.0)])))
}

fn over_pi_squared(k: f64) -> Expr {
    div(n(k), pow(&Expr::Const(Constant::Pi), 2.0))
}

/// 関数の値 = 主な項 + O(誤差)
struct Known {
    main: Expr,
    errors: Vec<Expr>,
    theorem: &'static str,
}

/// $\int_2^u\frac{dt}{\ln t}$ の主な項と誤差（部分積分のくり返し）
fn logarithmic_integral(u: &Expr) -> (Expr, Expr) {
    let l = ln(u);
    let mut sum = n(1.0);
    let mut factorial = 1.0;
    for k in 1..=5 {
        factorial *= f64::from(k);
        sum = add(sum, div(n(factorial), pow(&l, f64::from(k))));
    }
    (div(mul(u.clone(), sum), l.clone()), div(u.clone(), pow(&l, 7.0)))
}

/// 和 $\sum_{v\le u}a(v)$ の項 $a(v)=c\,v^k F(v)$
struct Term {
    scale: Expr,
    power: i32,
    inner: Option<(Func, Option<f64>)>,
    /// $F^2$
    squared: bool,
}

fn read_term(e: &Expr, v: &str) -> Option<Term> {
    let mut fs = Vec::new();
    factors(e, false, &mut fs);
    let mut t = Term { scale: n(1.0), power: 0, inner: None, squared: false };
    for (f, under) in fs {
        match &f {
            f if !f.uses_var(v) => t.scale = if under { div(t.scale, f.clone()) } else { mul(t.scale, f.clone()) },
            Expr::Var(_) => t.power += if under { -1 } else { 1 },
            Expr::Call(func, args) if !under => {
                let (last, before) = args.split_last()?;
                let kind = match before {
                    [] => None,
                    [Expr::Num(k)] => Some(*k),
                    _ => return None,
                };
                if !matches!(last, Expr::Var(x) if x == v) {
                    return None;
                }
                match t.inner {
                    None => t.inner = Some((*func, kind)),
                    Some(i) if i == (*func, kind) && !t.squared => t.squared = true,
                    _ => return None,
                }
            }
            _ => return None,
        }
    }
    Some(t)
}

/// 和の定理の表。$u$ は上の端
fn sum_theorem(prime: bool, t: &Term, u: &Expr) -> Option<Known> {
    let l = ln(u);
    let one = || n(1.0);
    let quick = |k: f64| div(pow(u, k), pow(&l, 7.0));
    let known = |main: Expr, error: Expr, theorem: &'static str| Some(Known { main, errors: vec![error], theorem });
    let k = f64::from(t.power);
    if t.squared && !(t.inner == Some((Func::Moebius, None)) && t.power == 0 && !prime) {
        return None;
    }
    if prime {
        return match (t.inner, t.power) {
            // Σ p^k = li(x^{k+1}) + …
            (None, 0..=4) => {
                let (main, error) = logarithmic_integral(&pow(u, k + 1.0));
                known(main, error, "素数定理")
            }
            (None, -1) => known(ln(&l), one(), "メルテンスの定理"),
            (Some((Func::Ln, None)), 0..=4) => known(div(pow(u, k + 1.0), n(k + 1.0)), quick(k + 1.0), "素数定理"),
            (Some((Func::Ln, None)), -1) => known(l, one(), "メルテンスの定理"),
            _ => None,
        };
    }
    match (t.inner, t.power) {
        (None, 0..=4) => known(div(pow(u, k + 1.0), n(k + 1.0)), pow(u, k), "整数のべきの和と積分の比べ"),
        (None, -1) => known(add(l, gamma()), div(one(), u.clone()), "調和数の公式"),
        (Some((Func::Ln, None)), 0) => known(sub(mul(u.clone(), l.clone()), u.clone()), l, "スターリングの公式"),
        (Some((Func::Totient, None)), 0) => known(mul(over_pi_squared(3.0), pow(u, 2.0)), mul(u.clone(), l), "メルテンスの定理（φ の和）"),
        (Some((Func::Totient, None)), -1) => known(mul(over_pi_squared(6.0), u.clone()), l, "メルテンスの定理（φ の和）"),
        (Some((Func::DivisorSigma, Some(k))), 0) if k == 1.0 => {
            known(mul(div(pow(&Expr::Const(Constant::Pi), 2.0), n(12.0)), pow(u, 2.0)), mul(u.clone(), l), "約数の和の平均の定理")
        }
        (Some((Func::DivisorSigma, Some(k))), 0) if k == 0.0 => {
            known(add(mul(u.clone(), l), mul(sub(mul(n(2.0), gamma()), n(1.0)), u.clone())), pow(u, 0.5), "ディリクレの約数の定理")
        }
        (Some((Func::Mangoldt, None)), 0) => known(u.clone(), quick(1.0), "素数定理"),
        (Some((Func::Mangoldt, None)), -1) => known(l, one(), "メルテンスの定理"),
        (Some((Func::Moebius, None)), 0) if t.squared => known(mul(over_pi_squared(6.0), u.clone()), pow(u, 0.5), "平方因子の無い数の密度"),
        (Some((Func::Moebius, None)), 0) => known(n(0.0), quick(1.0), "素数定理"),
        (Some((Func::Moebius, None)), -1) => known(n(0.0), quick(0.0), "素数定理"),
        (Some((Func::PrimeOmega | Func::PrimeBigOmega, None)), 0) => known(mul(u.clone(), ln(&l)), u.clone(), "ハーディ・ラマヌジャンの定理"),
        _ => None,
    }
}

/// 番号ごとに揺れる関数の大きさ（番号 v が大きいとき、定数倍を除いて）
struct Wild {
    /// いつもこれ以下・以上
    upper: Expr,
    lower: Expr,
    /// 限りなく多くの番号で、これ以上・以下になる
    high: Expr,
    low: Expr,
    why: &'static str,
}

fn wild(f: Func, kind: Option<f64>, v: &Expr) -> Option<Wild> {
    let l = ln(v);
    let ll = ln(&l);
    let made = |upper: Expr, lower: Expr, high: Expr, low: Expr, why: &'static str| Some(Wild { upper, lower, high, low, why });
    match (f, kind) {
        (Func::Totient, None) => made(v.clone(), div(v.clone(), l), v.clone(), div(v.clone(), ll), "素数 p で φ(p) = p − 1、小さい素数の積では n/ln ln n の大きさまで下がる"),
        (Func::DivisorSigma, Some(k)) if k == 0.0 => made(pow(v, 0.05), n(1.0), l, n(1.0), "素数では 2、2 のべき 2^k では k + 1。どんな小さなべき n^ε よりも小さい"),
        (Func::DivisorSigma, Some(k)) if k == 1.0 => made(mul(v.clone(), ll.clone()), v.clone(), mul(v.clone(), ll), v.clone(), "素数では p + 1、多いときは n ln ln n の大きさ（グロンウォールの定理）"),
        (Func::PrimeOmega, None) => made(div(l.clone(), ll.clone()), n(1.0), div(l, ll), n(1.0), "素数では 1、小さい素数の積では ln n/ln ln n の大きさ"),
        (Func::PrimeBigOmega, None) => made(l.clone(), n(1.0), l, n(1.0), "素数では 1、2 のべきでは log₂ n"),
        (Func::Mangoldt, None) => made(l.clone(), n(0.0), l, n(0.0), "素数では ln p、6 の倍数では 0"),
        (Func::Moebius, None) => made(n(1.0), n(0.0), n(1.0), n(0.0), "素数では −1、4 の倍数では 0"),
        _ => None,
    }
}

/// 主な項と、足し合わせる誤差（どれも定数倍を除いた大きさ）
struct Approx {
    main: Expr,
    errors: Vec<Expr>,
}

struct Reader<'a> {
    toward: &'a Toward,
    params: &'a Params,
    used: RefCell<Vec<&'static str>>,
}

impl Reader<'_> {
    fn limit(&self, e: &Expr) -> Limit {
        // 変数の無い式も、足し算の形にして同じ道へ
        let e = if e.uses_var(&self.toward.var) { e.clone() } else { Expr::Bin(BinOp::Add, Box::new(e.clone()), Box::new(n(0.0))) };
        exact_limit(&e, &self.toward.var, &self.toward.target, self.toward.side, self.params)
    }

    fn vanishes(&self, e: &Expr) -> bool {
        self.limit(e) == Limit::Value(0.0)
    }

    fn expanded(&self, e: &Expr) -> Option<Expr> {
        crate::expand::expand(e, self.params).ok()
    }

    /// 上の端 $\lfloor u\rfloor$・$\lceil u\rceil-1$・番号そのもの。$u\to\infty$ のときだけ
    fn top(&self, hi: &Expr) -> Option<Expr> {
        let u = match hi {
            Expr::Call(Func::Floor, a) => a.first()?.clone(),
            Expr::Bin(BinOp::Sub, a, b) if **b == n(1.0) && matches!(&**a, Expr::Call(Func::Ceil, _)) => {
                let Expr::Call(_, a) = &**a else { return None };
                a.first()?.clone()
            }
            e => e.clone(),
        };
        (self.limit(&u) == Limit::Infinite(true)).then_some(u)
    }

    /// 定理の表にある節なら、主な項と誤差
    fn known(&self, e: &Expr) -> Option<Known> {
        match e {
            Expr::Call(Func::PrimePi, a) => {
                let (main, error) = logarithmic_integral(&self.top(a.first()?)?);
                Some(Known { main, errors: vec![error], theorem: "素数定理" })
            }
            Expr::Call(Func::LogInt, a) => {
                let (main, error) = logarithmic_integral(&self.top(a.first()?)?);
                Some(Known { main, errors: vec![error], theorem: "対数積分の漸近展開" })
            }
            // 定理は要らない。部分積分
            Expr::Binder { op, var, args, body } if op == "int" && args.len() == 2 => {
                let plain = matches!(&**body, Expr::Bin(BinOp::Div, a, b) if **a == n(1.0) && matches!(&**b, Expr::Call(Func::Ln, t) if t.len() == 1 && t[0] == Expr::Var(var.clone())));
                let from = matches!(args[0], Expr::Num(a) if a > 1.0);
                if !(plain && from) {
                    return None;
                }
                let (main, error) = logarithmic_integral(&self.top(&args[1])?);
                Some(Known { main, errors: vec![error], theorem: "対数積分の漸近展開" })
            }
            Expr::Op { op, .. } if op == "sumset" => self.ranged(&self.expanded(e)?),
            Expr::Binder { op, var, args, body } if op == "sum" && args.len() == 2 => {
                let from = self.expanded(&args[0])?;
                let term = self.expanded(body)?;
                self.summed(false, &from, &self.top(&args[1])?, &term, var)
            }
            _ => self.ranged(e),
        }
    }

    /// 展開した、範囲に座標の入る Σ の節
    fn ranged(&self, e: &Expr) -> Option<Known> {
        let (prime, lo, hi, var, term) = crate::pointwise::ranged::simple_sum(e)?;
        self.summed(prime, lo, &self.top(hi)?, term, var)
    }

    fn summed(&self, prime: bool, from: &Expr, u: &Expr, term: &Expr, var: &str) -> Option<Known> {
        let from = match from {
            Expr::Num(v) => v,
            Expr::Call(Func::Ceil | Func::Floor, a) if matches!(a.as_slice(), [Expr::Num(v)] if v.fract() == 0.0) => {
                let Expr::Num(v) = &a[0] else { return None };
                v
            }
            _ => return None,
        };
        if !(0.0..=1e6).contains(from) || term.uses_var(&self.toward.var) && self.toward.var != var {
            return None;
        }
        let t = read_term(term, var)?;
        if *from < 1.0 && (t.inner.is_some() || t.power < 0) {
            return None;
        }
        let mut k = sum_theorem(prime, &t, u)?;
        if *from > if prime { 2.0 } else { 1.0 } {
            // 始めのほうの有限個の項の分
            k.errors.push(n(1.0));
        }
        k.main = mul(t.scale.clone(), k.main);
        k.errors = k.errors.into_iter().map(|e| mul(t.scale.clone(), e)).collect();
        Some(k)
    }

    /// 自分で決めた関数の呼び出しのうち、開くと表の節が出るものを開く
    fn unfolded(&self, e: &Expr) -> Expr {
        e.rewrite(&|x| match x {
            Expr::Apply { .. } => self.expanded(x).filter(|open| self.touched(open)),
            _ => None,
        })
    }

    /// 中に、表の節があるか
    fn touched(&self, e: &Expr) -> bool {
        let found = std::cell::Cell::new(false);
        let _ = e.rewrite(&|x| {
            if !found.get() && matches!(x, Expr::Call(Func::PrimePi | Func::LogInt, _) | Expr::Binder { .. } | Expr::Op { .. }) && self.known(x).is_some() {
                found.set(true);
            }
            None
        });
        found.get()
    }

    /// 式を、主な項と誤差に
    fn approx(&self, e: &Expr) -> Option<Approx> {
        if let Some(k) = self.known(e) {
            let mut used = self.used.borrow_mut();
            if !used.contains(&k.theorem) {
                used.push(k.theorem);
            }
            return Some(Approx { main: k.main, errors: k.errors });
        }
        if !self.touched(e) {
            return Some(Approx { main: e.clone(), errors: Vec::new() });
        }
        // 割った比が 0 に近づくときだけ、逆数・対数・べきに進める
        let small = |a: &Approx| -> Option<Vec<Expr>> {
            let r: Vec<Expr> = a.errors.iter().map(|e| div(e.clone(), a.main.clone())).collect();
            r.iter().all(|r| self.vanishes(r)).then_some(r)
        };
        match e {
            Expr::Neg(a) => {
                let a = self.approx(a)?;
                Some(Approx { main: Expr::Neg(Box::new(a.main)), errors: a.errors })
            }
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
                let (a, b) = (self.approx(a)?, self.approx(b)?);
                let main = if *op == BinOp::Add { add(a.main, b.main) } else { sub(a.main, b.main) };
                Some(Approx { main, errors: a.errors.into_iter().chain(b.errors).collect() })
            }
            Expr::Bin(BinOp::Mul, a, b) => {
                let (a, b) = (self.approx(a)?, self.approx(b)?);
                let mut errors: Vec<Expr> = a.errors.iter().map(|e| mul(e.clone(), b.main.clone())).collect();
                errors.extend(b.errors.iter().map(|e| mul(e.clone(), a.main.clone())));
                errors.extend(a.errors.iter().flat_map(|e| b.errors.iter().map(move |d| mul(e.clone(), d.clone()))));
                Some(Approx { main: mul(a.main, b.main), errors })
            }
            Expr::Bin(BinOp::Div, a, b) => {
                let (a, b) = (self.approx(a)?, self.approx(b)?);
                let main = div(a.main, b.main.clone());
                let mut errors: Vec<Expr> = a.errors.iter().map(|e| div(e.clone(), b.main.clone())).collect();
                if !b.errors.is_empty() {
                    errors.extend(small(&b)?.into_iter().map(|r| mul(main.clone(), r)));
                }
                Some(Approx { main, errors })
            }
            Expr::Bin(BinOp::Pow, a, k) if matches!(**k, Expr::Num(_)) => {
                let a = self.approx(a)?;
                let main = Expr::Bin(BinOp::Pow, Box::new(a.main.clone()), k.clone());
                let errors = small(&a)?.into_iter().map(|r| mul(main.clone(), r)).collect();
                Some(Approx { main, errors })
            }
            Expr::Call(Func::Ln, a) if a.len() == 1 => {
                let a = self.approx(&a[0])?;
                Some(Approx { main: ln(&a.main), errors: small(&a)? })
            }
            Expr::Call(Func::Sqrt, a) if a.len() == 1 => {
                let a = self.approx(&a[0])?;
                let main = Expr::Call(Func::Sqrt, vec![a.main.clone()]);
                let errors = small(&a)?.into_iter().map(|r| mul(main.clone(), r)).collect();
                Some(Approx { main, errors })
            }
            _ => None,
        }
    }
}

/// 比の、定理から分かったこと
pub(super) struct Told {
    pub answer: (bool, Ratio),
    /// 使った定理の文
    pub why: String,
}

/// 極限 $\lim_{x\to\infty}$ の中身を、数論の関数を主な項に替えた式に。誤差の項がすべて 0 に近づくときだけ（そのとき極限は同じ）。
/// 数論の関数が無い中身は、今までの道のまま（`None`）
///
/// 切り捨ての中身が整数に近づく極限も、ここで数に替える（[`crate::limit::steps`]）
pub(crate) fn main_part(var: &str, args: &[Expr], body: &Expr, params: &Params) -> Option<Expr> {
    if let Some(settled) = crate::limit::steps::settled(var, args, body, params) {
        return Some(settled);
    }
    let [target] = args else { return None };
    if target.infinity_sign() != Some(1) {
        return None;
    }
    let toward = Toward { var: var.into(), target: target.clone(), side: 0, implied: false };
    let r = Reader { toward: &toward, params, used: RefCell::new(Vec::new()) };
    let body = r.unfolded(body);
    if !r.touched(&body) {
        return None;
    }
    let a = r.approx(&body)?;
    let used = r.used.borrow().iter().filter(|t| t.contains("の定理") || t.contains("素数定理") || t.contains("密度")).copied().collect::<Vec<_>>();
    if used.is_empty() || !a.errors.iter().all(|e| r.vanishes(e)) {
        return None;
    }
    crate::expand::add_note(&format!("極限は、{}の主な項から（数値の一致でなく、証明された定理を使いました）", used.join("・")));
    Some(a.main)
}

/// $\frac{f-h}g$ を、定理の主な項から。表の関数が 1 つも無ければ `None`、あっても決まらなければ `Some(None)`
pub(super) fn judge(sign: Sign, ratio: &Expr, toward: &Toward, params: &Params) -> Option<Option<Told>> {
    if toward.target.infinity_sign() != Some(1) {
        return None;
    }
    let r = Reader { toward, params, used: RefCell::new(Vec::new()) };
    if let Some(t) = r.wild(sign, ratio) {
        return Some(t);
    }
    let ratio = r.unfolded(ratio);
    if !r.touched(&ratio) {
        return None;
    }
    let Some(a) = r.approx(&ratio) else { return Some(None) };
    let why = format!("{}から（数値の一致でなく、証明された定理を使いました）", r.used.borrow().join("・"));
    let whole = r.limit(&a.main);
    let errors: Vec<Limit> = a.errors.iter().map(|e| r.limit(e)).collect();
    let told = |t: bool, ratio: Ratio| Some(Some(Told { answer: (t, ratio), why: why.clone() }));
    if errors.iter().all(|e| *e == Limit::Value(0.0)) {
        let judge = super::Judge { toward, params, sequence: false };
        return Some(judge.side(sign, &[a.main], toward.side).map(|answer| Told { answer, why: why.clone() }));
    }
    // 誤差が消えなくても、比の大きさが抑えられれば O、主な項のほうがずっと大きければ有界でない
    match whole {
        Limit::Value(v) if matches!(sign, Sign::Big | Sign::Less) && errors.iter().all(|e| matches!(e, Limit::Value(_))) => told(true, Ratio::Near(v)),
        Limit::Infinite(up) if a.errors.iter().all(|e| r.vanishes(&div(e.clone(), a.main.clone()))) => told(false, Ratio::Limit(if up { f64::INFINITY } else { f64::NEG_INFINITY })),
        _ => Some(None),
    }
}

impl Reader<'_> {
    /// 揺れる関数 1 つと、極限の分かる残りの積
    fn wild(&self, sign: Sign, ratio: &Expr) -> Option<Option<Told>> {
        let ratio = self.expanded(ratio)?;
        let mut parts = Vec::new();
        terms(&ratio, false, &mut parts);
        let [(one, _)] = parts.as_slice() else { return None };
        let mut fs = Vec::new();
        factors(one, false, &mut fs);
        let var = Expr::Var(self.toward.var.clone());
        let is = |f: &Expr| -> Option<(Func, Option<f64>)> {
            let Expr::Call(func, args) = f else { return None };
            let (last, before) = args.split_last()?;
            let kind = match before {
                [] => None,
                [Expr::Num(k)] => Some(*k),
                _ => return None,
            };
            (*last == var).then_some((*func, kind)).filter(|k| wild(k.0, k.1, &var).is_some())
        };
        let at = fs.iter().position(|(f, under)| !under && is(f).is_some())?;
        let (func, kind) = is(&fs.remove(at).0)?;
        if fs.iter().any(|(f, _)| is(f).is_some()) {
            return Some(None);
        }
        let w = wild(func, kind, &var)?;
        let rest = super::product(fs);
        let size = |e: &Expr| match self.limit(&mul(e.clone(), rest.clone())) {
            Limit::Value(v) => Some(v.abs()),
            Limit::Infinite(_) => Some(f64::INFINITY),
            _ => None,
        };
        let (upper, lower, high, low) = (size(&w.upper), size(&w.lower), size(&w.high), size(&w.low));
        let finite = |v: Option<f64>| v.is_some_and(f64::is_finite);
        let up = |v: Option<f64>| v.is_some_and(|v| v > 0.0);
        let answer = match sign {
            Sign::Big | Sign::Less if finite(upper) => Some((true, Ratio::Bounded)),
            Sign::Big | Sign::Less if high == Some(f64::INFINITY) => Some((false, Ratio::Unbounded)),
            Sign::Small if upper == Some(0.0) => Some((true, Ratio::Limit(0.0))),
            Sign::Small if up(high) => Some((false, Ratio::Swings)),
            Sign::Theta if finite(upper) && up(lower) => Some((true, Ratio::Bounded)),
            Sign::Theta if low == Some(0.0) => Some((false, Ratio::Returns)),
            Sign::Theta if high == Some(f64::INFINITY) => Some((false, Ratio::Unbounded)),
            // 小さいままの番号と、大きいままの番号の両方があるので、1 つの値に近づかない
            Sign::Same if low == Some(0.0) || high == Some(f64::INFINITY) || high == Some(0.0) => Some((false, Ratio::Swings)),
            _ => None,
        };
        Some(answer.map(|answer| Told { answer, why: format!("{}（知られた大きさの評価から）", w.why) }))
    }
}
