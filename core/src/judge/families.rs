//! 母数の文字を残したままの、定積分・無限和・番号までの和の閉じた形。確率の密度と確率関数の和・積分が 1、平均・分散・母関数の式を、
//! 教科書の定義の式のまま（$\forall\sigma>0\ \forall\mu\in\mathbb R\ \int_{-\infty}^\infty\frac1{\sigma\sqrt{2\pi}}e^{-\frac{(x-\mu)^2}{2\sigma^2}}dx=1$）調べるため。
//!
//! 中身を「係数 × $x^s(1-x)^t$ × $e^{Ax^2+Bx+C}$」の項の和（係数・指数は、積分の変数を含まない式）に開いて、項ごとに
//!
//! | 範囲 | 項 | 値 | 条件 |
//! |---|---|---|---|
//! | $(0,\infty)$ | $x^se^{-bx}$ | $\Gamma(s+1)b^{-s-1}$ | $b>0,\ s>-1$ |
//! | $(0,\infty)$ | $x^se^{-ax^2}$ | $\frac12\Gamma(\frac{s+1}2)a^{-\frac{s+1}2}$ | $a>0,\ s>-1$ |
//! | $(-\infty,\infty)$ | $x^ne^{-ax^2+bx}$ | $\sqrt{\frac\pi a}e^{\frac{b^2}{4a}}\sum_j\binom n{2j}\left(\frac b{2a}\right)^{n-2j}\frac{(2j-1)!!}{(2a)^j}$ | $a>0$ |
//! | $(-\infty,\infty)$ | $\frac1{px^2+qx+r}$ | $\frac{2\pi}{\sqrt{4pr-q^2}}$ | $p>0,\ 4pr>q^2$ |
//! | $(0,1)$ | $x^s(1-x)^t$ | $\frac{\Gamma(s+1)\Gamma(t+1)}{\Gamma(s+t+2)}$ | $s,t>-1$ |
//! | 端の決まった範囲・片側の無限 | $x^ne^{bx}$ | 部分積分の原始関数の差 | $b=0$ か $b\ne0$ と分かる |
//!
//! 和は、番号のべきを下降階乗で書き直して（$k^s=\sum_jS(s,j)k^{\underline j}$）
//! $\sum_kk^{\underline j}\rho^k=\frac{j!\rho^j}{(1-\rho)^{j+1}}$（$|\rho|<1$）・$\sum_k\frac{k^{\underline j}\rho^k}{k!}=\rho^je^\rho$・
//! $\frac1{k!(n-k)!}$ は $\frac1{n!}\binom nk$ に。
//! $\sum_kk^{\underline j}\binom{k+r-1}k\rho^k=\frac{r^{\overline j}\rho^j}{(1-\rho)^{r+j}}$・$\sum_{k=0}^nk^{\underline j}\binom nka^kb^{n-k}=n^{\underline j}a^j(a+b)^{n-j}$。
//!
//! 条件は呼ぶ側に問い、言えなければ直さない（ほかの道に任せる）。どの公式も、条件のもとで絶対収束する

use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

/// 項の数・べきの次数の目安
const TERMS: usize = 64;
const DEGREE: u32 = 8;

/// 範囲の中の文字について、呼ぶ側が答えること
pub(crate) struct Ask<'a> {
    pub positive: &'a dyn Fn(&Expr) -> bool,
    pub nonzero: &'a dyn Fn(&Expr) -> bool,
    /// どこでも実数の値があるか
    pub real: &'a dyn Fn(&Expr) -> bool,
    /// 式の計算で同じか
    pub same: &'a dyn Fn(&Expr, &Expr) -> bool,
    /// いつも 0 以上の整数か
    pub counts: &'a dyn Fn(&Expr) -> bool,
    /// いつも 0 以上か
    pub nonnegative: &'a dyn Fn(&Expr) -> bool,
}

fn num(v: f64) -> Expr {
    Expr::Num(v)
}

fn is(e: &Expr, v: f64) -> bool {
    matches!(e, Expr::Num(x) if *x == v)
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

fn neg(a: Expr) -> Expr {
    match a {
        Expr::Num(v) => num(-v),
        Expr::Neg(a) => *a,
        a => Expr::Neg(Box::new(a)),
    }
}

fn add(a: Expr, b: Expr) -> Expr {
    match (&a, &b) {
        (Expr::Num(x), Expr::Num(y)) if x.fract() == 0.0 && y.fract() == 0.0 => num(x + y),
        _ if is(&a, 0.0) => b,
        _ if is(&b, 0.0) => a,
        _ => bin(BinOp::Add, a, b),
    }
}

fn mul(a: Expr, b: Expr) -> Expr {
    match (&a, &b) {
        (Expr::Num(x), Expr::Num(y)) if x.fract() == 0.0 && y.fract() == 0.0 && (x * y).abs() < 1e15 => num(x * y),
        _ if is(&a, 0.0) || is(&b, 0.0) => num(0.0),
        _ if is(&a, 1.0) => b,
        _ if is(&b, 1.0) => a,
        _ => bin(BinOp::Mul, a, b),
    }
}

fn div(a: Expr, b: Expr) -> Expr {
    if is(&b, 1.0) || is(&a, 0.0) { a } else { bin(BinOp::Div, a, b) }
}

fn pow(a: Expr, k: Expr) -> Expr {
    if is(&k, 0.0) || is(&a, 1.0) {
        num(1.0)
    } else if is(&k, 1.0) {
        a
    } else {
        bin(BinOp::Pow, a, k)
    }
}

fn call(f: Func, a: Expr) -> Expr {
    Expr::Call(f, vec![a])
}

fn exp(a: Expr) -> Expr {
    if is(&a, 0.0) { num(1.0) } else { bin(BinOp::Pow, Expr::Const(Constant::E), a) }
}

/// 整数の数
fn whole(e: &Expr) -> Option<i64> {
    match e {
        Expr::Num(v) if v.fract() == 0.0 && v.abs() < 1e6 => Some(*v as i64),
        Expr::Neg(a) => whole(a).map(|v| -v),
        Expr::Bin(op, a, b) => {
            let (a, b) = (whole(a)?, whole(b)?);
            match op {
                BinOp::Add => Some(a + b),
                BinOp::Sub => Some(a - b),
                BinOp::Mul => a.checked_mul(b),
                _ => None,
            }
        }
        _ => None,
    }
}

fn factorial(n: i64) -> f64 {
    (1..=n).map(|k| k as f64).product()
}

/// 変数 `x` を含まない部分のどれにも、いつも実数の値があるか（分母なら 0 でないことも）
fn sound(e: &Expr, x: &str, ask: &Ask) -> bool {
    if !e.uses_var(x) {
        return (ask.real)(e);
    }
    let go = |e: &Expr| sound(e, x, ask);
    match e {
        Expr::Var(_) => true,
        Expr::Neg(a) => go(a),
        Expr::Bin(BinOp::Div, a, b) => go(a) && go(b) && (b.uses_var(x) || (ask.nonzero)(b)),
        Expr::Bin(_, a, b) => go(a) && go(b),
        Expr::Call(_, v) => v.iter().all(go),
        _ => false,
    }
}

/// 式の中の、開ける積分・和を全部閉じた形にした式。1 つも無ければ None
pub(crate) fn closed(e: &Expr, ask: &Ask) -> Option<Expr> {
    // 双曲線関数は、指数関数の和に
    let e = &e.rewrite(&|x| match x {
        Expr::Call(f @ (Func::Sinh | Func::Cosh), v) => {
            let (a, b) = (exp(v[0].clone()), exp(neg(v[0].clone())));
            Some(div(if *f == Func::Cosh { add(a, b) } else { bin(BinOp::Sub, a, b) }, num(2.0)))
        }
        _ => None,
    });
    let hit = std::cell::Cell::new(false);
    let out = e.rewrite(&|x| {
        let Expr::Binder { op, var, args, body } = x else { return None };
        if matches!(op.as_str(), "lim" | "seqlim" | "limsup" | "liminf") {
            // 中の和は、極限の道が主な部分で追う
            let plain = body.rewrite(&|x| matches!(x, Expr::Binder { op, .. } if op == "sum").then(|| Expr::Var(var.clone())));
            if !sound(&plain, var, ask) {
                return None;
            }
            // 部分和の極限 $\lim_{n\to\infty}\sum_{k=0}^nr^k$ は、級数の和の定義
            let whole = matches!(args.as_slice(), [to] if to.infinity_sign() == Some(1));
            let endless = if whole { crate::exact::convert::endless_sums(&crate::expand::current_defs(), var, body).and_then(|e| closed(&e, ask)) } else { None };
            let found = endless.or_else(|| super::letter_limits::closed(op, var, args, body, ask))?;
            hit.set(true);
            return Some(found);
        }
        let [lo, hi] = args.as_slice() else { return None };
        // 内側から
        let body = closed(body, ask).unwrap_or_else(|| (**body).clone());
        // 係数・指数・端に、値の無い所があれば直さない（∫ x/a dx は、a = 0 では 0 でない）
        if !(sound(&body, var, ask) && [lo, hi].iter().all(|e| e.infinity_sign().is_some() || (ask.real)(e))) {
            return None;
        }
        let found = match op.as_str() {
            "int" => integral(var, lo, hi, &body, ask)?,
            "sum" => {
                let endless = hi.infinity_sign() == Some(1);
                sum(var, lo, hi, &body, ask).or_else(|| if endless { super::letter_series::sum(var, lo, &body, ask) } else { None })?
            }
            "prod" if hi.infinity_sign() == Some(1) => super::letter_series::prod(var, lo, &body, ask)?,
            _ => return None,
        };
        hit.set(true);
        Some(found)
    });
    hit.get().then_some(out)
}

// ---------------------------------------------------------------------------
// 積分
// ---------------------------------------------------------------------------

/// 積分の項 1 つ: `c`·$x^s(1-x)^t e^{Ax^2+Bx+C}\,/\,(px^2+qx+r)$
#[derive(Clone)]
struct Piece {
    c: Expr,
    s: Expr,
    t: Expr,
    /// 指数の、$x^0,x^1,x^2$ の係数
    up: [Expr; 3],
    below: Option<[Expr; 3]>,
}

impl Piece {
    fn constant(c: Expr) -> Piece {
        Piece { c, s: num(0.0), t: num(0.0), up: [num(0.0), num(0.0), num(0.0)], below: None }
    }

    fn times(&self, o: &Piece) -> Option<Piece> {
        let [a, b, c] = self.up.clone();
        let [d, e, f] = o.up.clone();
        Some(Piece {
            c: mul(self.c.clone(), o.c.clone()),
            s: add(self.s.clone(), o.s.clone()),
            t: add(self.t.clone(), o.t.clone()),
            up: [add(a, d), add(b, e), add(c, f)],
            below: match (&self.below, &o.below) {
                (Some(_), Some(_)) => return None,
                (a, b) => a.clone().or_else(|| b.clone()),
            },
        })
    }
}

fn spread(a: &[Piece], b: &[Piece]) -> Option<Vec<Piece>> {
    (a.len() * b.len() <= TERMS).then_some(())?;
    a.iter().flat_map(|x| b.iter().map(move |y| x.times(y))).collect()
}

/// $x$ の多項式の係数（2 次まで）
fn quadratic(e: &Expr, x: &str) -> Option<[Expr; 3]> {
    let mut c = crate::expand::polynomial_coefficients(e, x).filter(|c| c.len() <= 3)?;
    c.resize(3, num(0.0));
    c.try_into().ok()
}

fn read(e: &Expr, x: &str, ask: &Ask) -> Option<Vec<Piece>> {
    if !e.uses_var(x) {
        return Some(vec![Piece::constant(e.clone())]);
    }
    let go = |e: &Expr| read(e, x, ask);
    match e {
        Expr::Var(_) => Some(vec![Piece { s: num(1.0), ..Piece::constant(num(1.0)) }]),
        Expr::Neg(a) => Some(go(a)?.into_iter().map(|p| Piece { c: neg(p.c.clone()), ..p }).collect()),
        // 1 − x は、ひとまとまりで（指数が文字のべきのため）
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => {
            let minus = matches!(e, Expr::Bin(BinOp::Sub, ..));
            let mut out = go(a)?;
            out.extend(go(b)?.into_iter().map(|p| if minus { Piece { c: neg(p.c.clone()), ..p } } else { p }));
            (out.len() <= TERMS).then_some(out)
        }
        Expr::Bin(BinOp::Mul, a, b) => spread(&go(a)?, &go(b)?),
        Expr::Bin(BinOp::Div, a, b) => {
            let top = go(a)?;
            if !b.uses_var(x) {
                return Some(top.into_iter().map(|p| Piece { c: div(p.c.clone(), (**b).clone()), ..p }).collect());
            }
            if let Some([one]) = go(b).as_deref().filter(|_| !matches!(&**b, Expr::Bin(BinOp::Add | BinOp::Sub, ..))) {
                if one.below.is_none() {
                    let back = Piece { c: div(num(1.0), one.c.clone()), s: neg(one.s.clone()), t: neg(one.t.clone()), up: one.up.clone().map(neg), below: None };
                    return spread(&top, &[back]);
                }
            }
            // 定数倍の 2 次式の分母 π(1 + x²)
            let q = quadratic(b, x)?;
            spread(&top, &[Piece { below: Some(q), ..Piece::constant(num(1.0)) }])
        }
        Expr::Call(Func::Exp, v) => Some(vec![Piece { up: quadratic(&v[0], x)?, ..Piece::constant(num(1.0)) }]),
        Expr::Bin(BinOp::Pow, a, k) => {
            if matches!(**a, Expr::Const(Constant::E)) {
                return Some(vec![Piece { up: quadratic(k, x)?, ..Piece::constant(num(1.0)) }]);
            }
            if k.uses_var(x) {
                // b^x = e^{x ln b}
                if a.uses_var(x) || !(ask.positive)(a) {
                    return None;
                }
                let l = call(Func::Ln, (**a).clone());
                return Some(vec![Piece { up: quadratic(k, x)?.map(|c| mul(c, l.clone())), ..Piece::constant(num(1.0)) }]);
            }
            match &**a {
                Expr::Var(_) => return Some(vec![Piece { s: (**k).clone(), ..Piece::constant(num(1.0)) }]),
                Expr::Bin(BinOp::Sub, o, v) if is(o, 1.0) && matches!(&**v, Expr::Var(n) if n == x) && whole(k).is_none_or(|k| k < 0) => {
                    return Some(vec![Piece { t: (**k).clone(), ..Piece::constant(num(1.0)) }]);
                }
                _ => {}
            }
            match whole(k) {
                Some(k @ 0..=8) => {
                    let one = go(a)?;
                    (0..k).try_fold(vec![Piece::constant(num(1.0))], |p, _| spread(&p, &one))
                }
                // (cx)^s は、c > 0 なら c^s x^s
                _ => {
                    let v = go(a)?;
                    let [one] = v.as_slice() else { return None };
                    (one.below.is_none() && is(&one.t, 0.0) && (ask.positive)(&one.c)).then_some(())?;
                    let by = |e: &Expr| mul(e.clone(), (**k).clone());
                    Some(vec![Piece { c: pow(one.c.clone(), (**k).clone()), s: by(&one.s), t: num(0.0), up: [by(&one.up[0]), by(&one.up[1]), by(&one.up[2])], below: None }])
                }
            }
        }
        _ => None,
    }
}

/// $|u|$（$u$ は $x$ の 1 次式で、傾きが数）の中身
fn absolute(e: &Expr, x: &str) -> Option<Expr> {
    let found = std::cell::RefCell::new(None);
    e.rewrite(&|n| {
        if let Expr::Call(Func::Abs, v) = n {
            if v[0].uses_var(x) && found.borrow().is_none() {
                *found.borrow_mut() = Some(v[0].clone());
            }
        }
        None
    });
    found.into_inner()
}

/// 1 次式 `u` の根と、傾きが正か（0 でないと分からなければ None）
fn root(u: &Expr, x: &str, ask: &Ask) -> Option<(Expr, bool)> {
    let c = crate::expand::polynomial_coefficients(u, x)?;
    let [b, a] = c.as_slice() else { return None };
    let up = if (ask.positive)(a) { true } else if (ask.positive)(&neg(a.clone())) { false } else { return None };
    Some((if is(b, 0.0) { num(0.0) } else { div(neg(b.clone()), a.clone()) }, up))
}

fn integral(x: &str, lo: &Expr, hi: &Expr, body: &Expr, ask: &Ask) -> Option<Expr> {
    // |x − m| は、m で範囲を分ける（m が範囲の中か端のとき）
    if let Some(u) = absolute(body, x) {
        let (m, up) = root(&u, x, ask)?;
        // 折れる点が範囲の外なら、片側の式だけ。上端が下端より小さいこともあるので（∫_0^x の x < 0）、両端とも同じ側にあるときだけ
        let below = |a: &Expr, b: &Expr| match (a.infinity_sign(), b.infinity_sign()) {
            (Some(s), _) => s < 0,
            (_, Some(s)) => s > 0,
            _ => (ask.same)(a, b) || (ask.positive)(&bin(BinOp::Sub, b.clone(), a.clone())),
        };
        for (out, plus) in [(below(&m, lo) && below(&m, hi), up), (below(lo, &m) && below(hi, &m), !up)] {
            if out {
                let one = if plus { u.clone() } else { neg(u.clone()) };
                return integral(x, lo, hi, &body.rewrite(&|n| (*n == call(Func::Abs, u.clone())).then(|| one.clone())), ask);
            }
        }
        let inside = |e: &Expr, a: &Expr, b: &Expr| e.infinity_sign().is_some() || (ask.same)(a, b) || (ask.positive)(&bin(BinOp::Sub, b.clone(), a.clone()));
        if !inside(lo, lo, &m) || !inside(hi, &m, hi) {
            return None;
        }
        let side = |plus: bool| body.rewrite(&|n| (*n == call(Func::Abs, u.clone())).then(|| if plus { u.clone() } else { neg(u.clone()) }));
        return Some(add(integral(x, lo, &m, &side(!up), ask)?, integral(x, &m, hi, &side(up), ask)?));
    }
    let pieces = read(body, x, ask)?;
    pieces.iter().map(|p| piece(x, lo, hi, p, ask)).try_fold(num(0.0), |s, v| Some(add(s, v?)))
}

/// $x^s\ (s=0,1,2,\dots)$ なら s
fn count(e: &Expr) -> Option<u32> {
    whole(e).and_then(|k| u32::try_from(k).ok()).filter(|k| *k <= DEGREE)
}

fn piece(x: &str, lo: &Expr, hi: &Expr, p: &Piece, ask: &Ask) -> Option<Expr> {
    if is(&p.c, 0.0) {
        return Some(num(0.0));
    }
    let zero = |e: &Expr| is(e, 0.0) || (ask.same)(e, &num(0.0));
    let [c0, b, a] = &p.up;
    let (ends, square) = ((lo.infinity_sign(), hi.infinity_sign()), zero(a));
    let outer = |v: Expr| mul(mul(p.c.clone(), exp(c0.clone())), v);
    if let Some([r, q, k]) = &p.below {
        // 1/(kx² + qx + r) の全体の積分
        let plain = is(&p.s, 0.0) && is(&p.t, 0.0) && square && zero(b);
        let gap = bin(BinOp::Sub, mul(num(4.0), mul(k.clone(), r.clone())), pow(q.clone(), num(2.0)));
        return (plain && ends == (Some(-1), Some(1)) && (ask.positive)(k) && (ask.positive)(&gap))
            .then(|| outer(div(mul(num(2.0), Expr::Const(Constant::Pi)), call(Func::Sqrt, gap))));
    }
    if ends == (None, None) && is(lo, 0.0) && is(hi, 1.0) && square && zero(b) && (count(&p.s).is_none() || !is(&p.t, 0.0)) {
        let (s, t) = (add(p.s.clone(), num(1.0)), add(p.t.clone(), num(1.0)));
        if !(ask.positive)(&s) || !(ask.positive)(&t) {
            return None;
        }
        return Some(outer(div(mul(call(Func::Gamma, s.clone()), call(Func::Gamma, t.clone())), call(Func::Gamma, add(s, t)))));
    }
    if !is(&p.t, 0.0) {
        return None;
    }
    if !square {
        let k = neg(a.clone());
        if !(ask.positive)(&k) {
            return None;
        }
        return match ends {
            (Some(-1), Some(1)) => {
                let n = count(&p.s)?;
                // 平方完成: m = b/2k
                let m = if zero(b) { num(0.0) } else { div(b.clone(), mul(num(2.0), k.clone())) };
                let mut total = num(0.0);
                for j in 0..=n / 2 {
                    let rest = n - 2 * j;
                    if rest > 0 && is(&m, 0.0) {
                        continue;
                    }
                    let ways = factorial(i64::from(n)) / (factorial(i64::from(2 * j)) * factorial(i64::from(rest)));
                    let odd: f64 = (0..j).map(|i| f64::from(2 * i + 1)).product();
                    total = add(total, mul(num(ways * odd), div(pow(m.clone(), num(f64::from(rest))), pow(mul(num(2.0), k.clone()), num(f64::from(j))))));
                }
                let peak = if is(&m, 0.0) { num(1.0) } else { exp(div(pow(b.clone(), num(2.0)), mul(num(4.0), k.clone()))) };
                Some(outer(mul(mul(div(call(Func::Sqrt, Expr::Const(Constant::Pi)), call(Func::Sqrt, k)), peak), total)))
            }
            (None, Some(1)) if is(lo, 0.0) && zero(b) => {
                let s = div(add(p.s.clone(), num(1.0)), num(2.0));
                (ask.positive)(&s).then(|| outer(div(call(Func::Gamma, s.clone()), mul(num(2.0), pow(k, s)))))
            }
            (Some(-1), None) if is(hi, 0.0) && zero(b) => {
                let n = count(&p.s)?;
                let s = div(num(f64::from(n) + 1.0), num(2.0));
                let v = div(call(Func::Gamma, s.clone()), mul(num(2.0), pow(k, s)));
                Some(outer(if n % 2 == 0 { v } else { neg(v) }))
            }
            _ => None,
        };
    }
    let flat = zero(b);
    if ends == (None, Some(1)) && is(lo, 0.0) && !flat {
        let (k, s) = (neg(b.clone()), add(p.s.clone(), num(1.0)));
        if !(ask.positive)(&k) || !(ask.positive)(&s) {
            return None;
        }
        return Some(outer(div(call(Func::Gamma, s.clone()), pow(k, s))));
    }
    // 端の決まった範囲・片側の無限: x^n e^{bx}
    let n = count(&p.s)?;
    if flat {
        if ends != (None, None) {
            return None;
        }
        let at = |v: &Expr| div(pow(v.clone(), num(f64::from(n) + 1.0)), num(f64::from(n) + 1.0));
        return Some(outer(bin(BinOp::Sub, at(hi), at(lo))));
    }
    if !(ask.positive)(b) && !(ask.positive)(&neg(b.clone())) && !(ask.nonzero)(b) {
        return None;
    }
    // e^{bx} Σ_j (−1)^j n!/(n−j)! x^{n−j}/b^{j+1}
    let at = |v: &Expr| -> Option<Expr> {
        if let Some(sign) = v.infinity_sign() {
            let falls = if sign > 0 { neg(b.clone()) } else { b.clone() };
            return (ask.positive)(&falls).then(|| num(0.0));
        }
        let mut total = num(0.0);
        for j in 0..=n {
            let c = factorial(i64::from(n)) / factorial(i64::from(n - j)) * if j % 2 == 0 { 1.0 } else { -1.0 };
            total = add(total, mul(num(c), div(pow(v.clone(), num(f64::from(n - j))), pow(b.clone(), num(f64::from(j) + 1.0)))));
        }
        Some(mul(exp(mul(b.clone(), v.clone())), total))
    };
    let (top, low) = (at(hi)?, at(lo)?);
    let _ = x;
    Some(outer(if is(&low, 0.0) { top } else { bin(BinOp::Sub, top, low) }))
}

// ---------------------------------------------------------------------------
// 和
// ---------------------------------------------------------------------------

/// 和の項 1 つ: `c`·$k^s\rho^k$ に、$\frac1{k!}$・$\binom{k+r-1}k$・$\binom nk$ のどれか 1 つが掛かったもの
#[derive(Clone)]
struct Term {
    c: Expr,
    s: u32,
    /// 掛け合わせて ρ になる底
    ratio: Vec<Expr>,
    /// $b^{n-k}$（n は和の上の端）の底
    rest: Vec<Expr>,
    kind: Kind,
}

#[derive(Clone, PartialEq)]
enum Kind {
    Plain,
    /// 1/k!
    Over,
    /// C(k + r − 1, k) の r
    Back(Expr),
    /// C(n, k) の n
    Choose(Expr),
    /// 1/(n − k)! の n。1/k! と掛け合わせると C(n, k)/n!
    Left(Expr),
}

impl Term {
    fn constant(c: Expr) -> Term {
        Term { c, s: 0, ratio: Vec::new(), rest: Vec::new(), kind: Kind::Plain }
    }

    fn times(&self, o: &Term) -> Option<Term> {
        let mut c = mul(self.c.clone(), o.c.clone());
        let kind = match (&self.kind, &o.kind) {
            (Kind::Plain, k) | (k, Kind::Plain) => k.clone(),
            (Kind::Over, Kind::Left(n)) | (Kind::Left(n), Kind::Over) => {
                c = div(c, Expr::Call(Func::Gamma, vec![add(n.clone(), num(1.0))]));
                Kind::Choose(n.clone())
            }
            _ => return None,
        };
        (self.s + o.s <= DEGREE).then(|| Term { c, s: self.s + o.s, ratio: [self.ratio.clone(), o.ratio.clone()].concat(), rest: [self.rest.clone(), o.rest.clone()].concat(), kind })
    }
}

fn many(a: &[Term], b: &[Term]) -> Option<Vec<Term>> {
    (a.len() * b.len() <= TERMS).then_some(())?;
    a.iter().flat_map(|x| b.iter().map(move |y| x.times(y))).collect()
}

/// `e` = c·k + d
pub(super) fn linear(e: &Expr, k: &str) -> Option<(Expr, Expr)> {
    let mut c = crate::expand::polynomial_coefficients(e, k).filter(|c| c.len() <= 2)?;
    c.resize(2, num(0.0));
    let slope = c.pop()?;
    Some((slope, c.pop()?))
}

fn terms(e: &Expr, k: &str, last: &Expr, ask: &Ask) -> Option<Vec<Term>> {
    if !e.uses_var(k) {
        return Some(vec![Term::constant(e.clone())]);
    }
    let go = |e: &Expr| terms(e, k, last, ask);
    match e {
        Expr::Var(_) => Some(vec![Term { s: 1, ..Term::constant(num(1.0)) }]),
        Expr::Neg(a) => Some(go(a)?.into_iter().map(|t| Term { c: neg(t.c.clone()), ..t }).collect()),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => {
            let minus = matches!(e, Expr::Bin(BinOp::Sub, ..));
            let mut out = go(a)?;
            out.extend(go(b)?.into_iter().map(|t| if minus { Term { c: neg(t.c.clone()), ..t } } else { t }));
            (out.len() <= TERMS).then_some(out)
        }
        Expr::Bin(BinOp::Mul, a, b) => many(&go(a)?, &go(b)?),
        Expr::Bin(BinOp::Div, a, b) => {
            let top = go(a)?;
            if !b.uses_var(k) {
                return Some(top.into_iter().map(|t| Term { c: div(t.c.clone(), (**b).clone()), ..t }).collect());
            }
            // k! は Γ(k + 1)
            let factorial = |e: &Expr| matches!(e, Expr::Call(Func::Gamma, v) if linear(&v[0], k).is_some_and(|(c, d)| is(&c, 1.0) && is(&d, 1.0)));
            // (n − k)! は Γ(n − k + 1)（n は和の端）
            let left = |e: &Expr| matches!(e, Expr::Call(Func::Gamma, v) if last.infinity_sign().is_none() && linear(&v[0], k).is_some_and(|(c, d)| is(&c, -1.0) && (ask.same)(&d, &add(last.clone(), num(1.0)))));
            let mut parts = vec![(**b).clone()];
            let mut under = vec![Term::constant(num(1.0))];
            while let Some(p) = parts.pop() {
                match p {
                    Expr::Bin(BinOp::Mul, a, b) => parts.extend([*a, *b]),
                    p if factorial(&p) => under = many(&under, &[Term { kind: Kind::Over, ..Term::constant(num(1.0)) }])?,
                    p if left(&p) => under = many(&under, &[Term { kind: Kind::Left(last.clone()), ..Term::constant(num(1.0)) }])?,
                    p => {
                        let v = go(&p)?;
                        let [one] = v.as_slice() else { return None };
                        (one.s == 0 && one.kind == Kind::Plain && one.rest.is_empty()).then_some(())?;
                        let back = Term { c: div(num(1.0), one.c.clone()), s: 0, ratio: one.ratio.iter().map(|r| div(num(1.0), r.clone())).collect(), rest: Vec::new(), kind: Kind::Plain };
                        under = many(&under, &[back])?;
                    }
                }
            }
            many(&top, &under)
        }
        Expr::Call(Func::Exp, v) => {
            let (c, d) = linear(&v[0], k)?;
            Some(vec![Term { ratio: vec![exp(c)], ..Term::constant(exp(d)) }])
        }
        Expr::Call(Func::NCr, v) => {
            let ((c, d), (p, q)) = (linear(&v[0], k)?, linear(&v[1], k)?);
            let kind = if is(&c, 0.0) && is(&p, 1.0) && is(&q, 0.0) {
                Kind::Choose(d)
            } else if is(&c, 1.0) && is(&p, 1.0) && is(&q, 0.0) {
                Kind::Back(add(d, num(1.0)))
            } else if is(&c, 1.0) && is(&p, 0.0) && (ask.same)(&d, &q) {
                // C(k + r − 1, r − 1)
                Kind::Back(add(d, num(1.0)))
            } else {
                return None;
            };
            Some(vec![Term { kind, ..Term::constant(num(1.0)) }])
        }
        Expr::Bin(BinOp::Pow, a, p) => {
            if !a.uses_var(k) {
                // b^{ck + d}: 底は、指数が整数なら 0 でない数か正の数
                let (c, d) = linear(p, k)?;
                let base = (**a).clone();
                let slope = whole(&c);
                // (1 − p)^{n−k} は、0 のべきの分けられない所があるので、ひとまとまりで
                if slope == Some(-1) && last.infinity_sign().is_none() && (ask.same)(&d, last) {
                    return Some(vec![Term { rest: vec![base], ..Term::constant(num(1.0)) }]);
                }
                if slope.is_none() && !matches!(base, Expr::Const(Constant::E)) && !(ask.positive)(&base) {
                    return None;
                }
                let lead = if is(&d, 0.0) { num(1.0) } else { pow(base.clone(), d.clone()) };
                // 指数の定数の部分が 0 以上の整数でなければ、底は 0 でないと分かるときだけ
                if !is(&d, 0.0) && whole(&d).is_none_or(|d| d < 0) && !matches!(base, Expr::Const(Constant::E)) && !(ask.counts)(&d) && !(ask.positive)(&base) && !(ask.nonzero)(&base) {
                    return None;
                }
                let ratio = match slope {
                    Some(c) if c < 0 => vec![div(num(1.0), pow(base, num(-c as f64)))],
                    _ => vec![pow(base, c)],
                };
                return Some(vec![Term { ratio, ..Term::constant(lead) }]);
            }
            match whole(p) {
                Some(n) if (0..=i64::from(DEGREE)).contains(&n) => {
                    let one = go(a)?;
                    (0..n).try_fold(vec![Term::constant(num(1.0))], |t, _| many(&t, &one))
                }
                _ => None,
            }
        }
        _ => None,
    }
}

/// 第 2 種スターリング数
pub(super) fn stirling(n: u32, j: u32) -> f64 {
    if n == j {
        1.0
    } else if j == 0 || j > n {
        0.0
    } else {
        f64::from(j) * stirling(n - 1, j) + stirling(n - 1, j - 1)
    }
}

fn sum(k: &str, lo: &Expr, hi: &Expr, body: &Expr, ask: &Ask) -> Option<Expr> {
    let from = whole(lo).filter(|v| (0..=12).contains(v))?;
    let endless = hi.infinity_sign() == Some(1);
    let all = terms(body, k, hi, ask)?;
    // 番号までの和は、C(n, k) の和だけ（ほかは、今までの道がたたみ込む）
    if !endless && !all.iter().all(|t| matches!(&t.kind, Kind::Choose(n) if (ask.same)(n, hi))) {
        return None;
    }
    let mut total = num(0.0);
    for t in &all {
        let v = if endless { series(t, ask)? } else { chosen(t, hi, ask)? };
        total = add(total, mul(t.c.clone(), v));
    }
    // k = from から始まる和は、初めの項を引く
    for j in 0..from {
        let first = body.substitute(&|v| (v == k).then(|| num(j as f64)));
        total = bin(BinOp::Sub, total, first);
    }
    Some(total)
}

/// 下降階乗ごとの和 $\sum_jS(s,j)f(j)$
fn by_falling(s: u32, f: impl Fn(u32) -> Expr) -> Expr {
    (0..=s).fold(num(0.0), |out, j| match stirling(s, j) {
        0.0 => out,
        c => add(out, mul(num(c), f(j))),
    })
}

/// $\sum_{k=0}^\infty$ の、係数を除いた値
fn series(t: &Term, ask: &Ask) -> Option<Expr> {
    t.rest.is_empty().then_some(())?;
    let rho = t.ratio.iter().cloned().fold(num(1.0), mul);
    let j = |j: u32| num(f64::from(j));
    let less = bin(BinOp::Sub, num(1.0), rho.clone());
    let inside = || {
        let more = bin(BinOp::Add, num(1.0), rho.clone());
        (ask.positive)(&less) && ((ask.positive)(&rho) || (ask.positive)(&more))
    };
    Some(match &t.kind {
        Kind::Over => mul(exp(rho.clone()), by_falling(t.s, |k| pow(rho.clone(), j(k)))),
        Kind::Plain if inside() => by_falling(t.s, |k| div(mul(num(factorial(i64::from(k))), pow(rho.clone(), j(k))), pow(less.clone(), j(k + 1)))),
        Kind::Back(r) if inside() && (ask.positive)(r) => by_falling(t.s, |k| {
            let rising = (0..k).fold(num(1.0), |p, i| mul(p, add(r.clone(), num(f64::from(i)))));
            div(mul(rising, pow(rho.clone(), j(k))), pow(less.clone(), add(r.clone(), j(k))))
        }),
        _ => return None,
    })
}

/// $\sum_{k=0}^nk^s\binom nka^kb^{n-k}=\sum_jS(s,j)\,n^{\underline j}a^j(a+b)^{n-j}$
fn chosen(t: &Term, n: &Expr, ask: &Ask) -> Option<Expr> {
    if !(ask.counts)(n) {
        return None;
    }
    let product = |v: &[Expr]| v.iter().cloned().fold(num(1.0), mul);
    let (a, b) = (product(&t.ratio), product(&t.rest));
    let whole = add(a.clone(), b);
    let unit = (ask.same)(&whole, &num(1.0));
    // n < j の (a + b)^{n−j} は、下降階乗の 0 が掛かるので、a + b が 0 でなければよい
    if !unit && t.s > 0 && !(ask.positive)(&whole) && !(ask.nonzero)(&whole) {
        return None;
    }
    Some(by_falling(t.s, |j| {
        let falling = (0..j).fold(num(1.0), |p, i| mul(p, bin(BinOp::Sub, n.clone(), num(f64::from(i)))));
        let rest = if unit { num(1.0) } else { pow(whole.clone(), if j == 0 { n.clone() } else { bin(BinOp::Sub, n.clone(), num(f64::from(j))) }) };
        mul(mul(falling, pow(a.clone(), num(f64::from(j)))), rest)
    }))
}
