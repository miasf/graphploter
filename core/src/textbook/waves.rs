//! 番号の式の中の、周期で回る部分と、値の詰まる波（文書 33 の残りの組 2）。
//!
//! - **周期で回る**: $\sin(\alpha n+\beta)$ は $\alpha/\pi$ が有理数なら、$(-1)^{\alpha n+\beta}$・$\operatorname{mod}(\alpha n+\beta,q)$ は番号の係数が分数なら、
//!   番号を周期 $p$ の類 $n=pm+j$ に分けると、類ごとに定数になる（[`period`]・[`on_class`]）。標本の値でなく、係数の比が有理数かで決める
//! - **詰まる**: $\alpha/\pi$ が無理数なら、$\sin(\alpha n+\beta)$ の値は $[-1,1]$ に詰まる（クロネッカーの定理）。同じ値 $\pm1$ を取る番号は
//!   多くて 1 つで、$\alpha n+\beta=\frac\pi2+2k\pi$ を $\pi$ の倍数とほかの部分に分けて決める（[`Wave::hits`]。$\pi$ は超越数）

use crate::belongs;
use crate::diff::{add, diff, div, mul, sub};
use crate::eval::Params;
use crate::exact::num::{self, gcd, Int, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

/// ちょうどの値を取る番号を試す限り
const NEAR: i64 = 12;
/// 分ける類の数の限り
const CLASSES: i64 = 360;

fn num(v: f64) -> Expr {
    Expr::Num(v)
}

fn put(e: &Expr, n: &str, to: &Expr) -> Expr {
    e.substitute(&|v: &str| (v == n).then(|| to.clone()))
}

/// 番号について 1 次の式の、係数と定数の項
fn line(e: &Expr, n: &str) -> Option<(Expr, Expr)> {
    let a = diff(e, n).ok().filter(|a| !a.uses_var(n))?;
    let zero = |e: &Expr| matches!(e, Expr::Num(v) if *v == 0.0);
    // 0 を掛けた項を消す（n/(n+1)·0 に番号を残さない）
    fn cleaned(e: &Expr, zero: &dyn Fn(&Expr) -> bool) -> Expr {
        match e {
            Expr::Neg(a) => sub(num(0.0), cleaned(a, zero)),
            Expr::Bin(BinOp::Add, a, b) => add(cleaned(a, zero), cleaned(b, zero)),
            Expr::Bin(BinOp::Sub, a, b) => sub(cleaned(a, zero), cleaned(b, zero)),
            Expr::Bin(BinOp::Mul, a, b) if zero(&cleaned(a, zero)) || zero(&cleaned(b, zero)) => num(0.0),
            Expr::Bin(BinOp::Div, a, _) if zero(&cleaned(a, zero)) => num(0.0),
            e => e.clone(),
        }
    }
    Some((a, cleaned(&put(e, n, &num(0.0)), &zero)))
}

fn small(k: &Int) -> Option<i64> {
    i64::try_from(k.clone()).ok()
}

/// 番号を $p$ 進めると同じ値に戻る、いちばん小さい正の $p$。`step` は番号 1 つで回る量（1 で 1 周）
fn turn(step: &Rat) -> Option<i64> {
    small(&Int::from(step.denominator().clone())).filter(|p| *p <= CLASSES)
}

/// 式 1 つが番号の周期の部分なら、その周期
fn own_period(e: &Expr, n: &str, params: &Params) -> Option<i64> {
    let half = |a: &Expr, turns: i64| -> Option<i64> {
        let (a, _) = line(a, n)?;
        let r = belongs::exact_rational(&div(a, mul(num(turns as f64), Expr::Const(Constant::Pi))), params)?;
        turn(&r)
    };
    match e {
        Expr::Call(Func::Sin | Func::Cos | Func::Sec | Func::Csc, a) if a.len() == 1 => half(&a[0], 2),
        Expr::Call(Func::Tan | Func::Cot, a) if a.len() == 1 => half(&a[0], 1),
        Expr::Call(Func::Mod, a) if a.len() == 2 && !a[1].uses_var(n) => {
            let (k, _) = line(&a[0], n)?;
            turn(&belongs::exact_rational(&div(k, a[1].clone()), params)?)
        }
        Expr::Bin(BinOp::Pow, b, k) if !b.uses_var(n) => {
            (belongs::exact_rational(b, params)? == -Rat::ONE).then_some(())?;
            let (a, c) = line(k, n)?;
            let (a, c) = (belongs::exact_rational(&a, params)?, belongs::exact_rational(&c, params)?);
            (num::as_int(&a).is_some() && num::as_int(&c).is_some()).then_some(())?;
            turn(&(a / Rat::from(Int::from(2))))
        }
        _ => None,
    }
}

/// 番号の式の、周期で回る部分の全部に共通の周期（無ければ 1）
pub(crate) fn period(e: &Expr, n: &str, params: &Params) -> i64 {
    let all = std::cell::Cell::new(1i64);
    e.rewrite(&|x| {
        if x.uses_var(n) {
            if let Some(p) = own_period(x, n, params) {
                let g = small(&gcd(&Int::from(p), &Int::from(all.get()))).unwrap_or(1).max(1);
                all.set((all.get() / g).saturating_mul(p));
            }
        }
        None
    });
    all.get()
}

/// 番号 $n=pm+j$ の類での式（`m` は同じ文字 n で書く）。周期の部分は値にする。`p` は [`period`] の倍数
pub(crate) fn on_class(e: &Expr, n: &str, (p, j): (i64, i64), params: &Params) -> Expr {
    let still = e.rewrite(&|x| (x.uses_var(n) && own_period(x, n, params).is_some_and(|q| p % q == 0)).then(|| put(x, n, &num(j as f64))));
    if p == 1 && j == 0 {
        return still;
    }
    put(&still, n, &add(mul(num(p as f64), Expr::Var(n.into())), num(j as f64)))
}

/// 数の式が、有理数から四則と有理数の累乗だけでできている（代数的数）か
fn algebraic(e: &Expr, params: &Params) -> bool {
    match e {
        Expr::Num(_) => belongs::exact_rational(e, params).is_some(),
        Expr::Var(_) => belongs::exact_rational(e, params).is_some(),
        Expr::Neg(a) => algebraic(a, params),
        Expr::Bin(BinOp::Pow, a, k) => algebraic(a, params) && belongs::exact_rational(k, params).is_some(),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div, a, b) => algebraic(a, params) && algebraic(b, params),
        Expr::Call(Func::Sqrt, a) => a.len() == 1 && algebraic(&a[0], params),
        _ => false,
    }
}

/// 値の詰まる波 $\sin(\alpha n+\beta)$。$\alpha n+\beta=\pi(rn+a)+(sn+b)$ と分けたもの（$r$・$a$・$s$・$b$ は代数的数）
pub(crate) struct Wave {
    parts: [Expr; 4],
}

/// 波が ±1・0 を取るか
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum At {
    Top,
    Bottom,
    Middle,
}

impl Wave {
    /// `e` が sin・cos で、値が $[-1,1]$ に詰まるなら
    fn of(e: &Expr, n: &str, params: &Params) -> Option<Wave> {
        let Expr::Call(f @ (Func::Sin | Func::Cos), a) = e else { return None };
        let (k, c) = line(a.first()?, n)?;
        // π の倍数の部分と、ほか
        let split = |e: &Expr| -> Option<(Expr, Expr)> {
            const P: &str = "#pi";
            let open = e.rewrite(&|x| matches!(x, Expr::Const(Constant::Pi)).then(|| Expr::Var(P.into())));
            let (a, b) = line(&open, P)?;
            (algebraic(&a, params) && algebraic(&b, params)).then_some((a, b))
        };
        let ((r, s), (a, b)) = (split(&k)?, split(&c)?);
        let a = if *f == Func::Cos { add(a, div(num(1.0), num(2.0))) } else { a };
        // α/π = r + s/π: s ≠ 0 なら超越数、s = 0 なら r が無理数のとき
        let zero = belongs::order(&s, &num(0.0), params)? == 0;
        let irrational = !zero || matches!(belongs::rational(&r), Some(Ok(false)));
        irrational.then_some(Wave { parts: [r, a, s, b] })
    }

    /// 0 以上の番号（類の番号。`from` から）で、ちょうど `at` の値を取るか
    pub fn hits(&self, at: At, from: i64, params: &Params) -> Option<bool> {
        let [r, a, s, b] = &self.parts;
        // sn + b = 0 と、rn + a が 1/2 + 2k（谷は −1/2 + 2k、0 は k）
        let good = |n: &Expr| -> Option<bool> {
            let turn = match belongs::rational(&add(mul(r.clone(), n.clone()), a.clone())) {
                Some(Ok(true)) => belongs::exact_rational(&add(mul(r.clone(), n.clone()), a.clone()), params)?,
                Some(Ok(false)) => return Some(false),
                _ => return None,
            };
            let two = Rat::from(Int::from(2));
            Some(match at {
                At::Top => num::as_int(&((turn - Rat::ONE / two.clone()) / two)).is_some(),
                At::Bottom => num::as_int(&((turn + Rat::ONE / two.clone()) / two)).is_some(),
                At::Middle => num::as_int(&turn).is_some(),
            })
        };
        if belongs::order(s, &num(0.0), params)? != 0 {
            // 番号は −b/s の 1 つだけ
            let k = div(sub(num(0.0), b.clone()), s.clone());
            let k = match belongs::rational(&k) {
                Some(Ok(true)) => belongs::exact_rational(&k, params)?,
                Some(Ok(false)) => return Some(false),
                _ => return None,
            };
            return match num::as_int(&k) {
                Some(k) if k >= Int::from(from) => good(&num(small(&k)? as f64)),
                _ => Some(false),
            };
        }
        if belongs::order(b, &num(0.0), params)? != 0 {
            return Some(false);
        }
        // r は無理数なので、rn + a が有理数になる n は多くて 1 つ。a = q − r·k（q は有理数）と分かれば、その k
        let near = (0..=NEAR).flat_map(|k| if k == 0 { vec![0] } else { vec![-k, k] });
        let k = near.into_iter().find(|k| belongs::exact_rational(&add(a.clone(), mul(r.clone(), num(*k as f64))), params).is_some())?;
        if k < from { Some(false) } else { good(&num(k as f64)) }
    }
}

/// 波 1 つと、番号の無い式からできた式
pub(crate) struct Swing {
    pub wave: Wave,
    /// $c+d\,w$・$c+d\,w^2$・$c+d\lvert w\rvert$ の c と d
    pub base: Expr,
    pub scale: Expr,
    /// w² か |w| か（値の範囲が [0, 1]）
    pub folded: bool,
}

/// 番号の式を、値の詰まる波 1 つの式として読む（$d$ は番号の式のままでもよい）
pub(crate) fn swing(e: &Expr, n: &str, params: &Params) -> Option<Swing> {
    const W: &str = "#w";
    let found: std::cell::RefCell<Option<Expr>> = std::cell::RefCell::new(None);
    let several = std::cell::Cell::new(false);
    let open = e.rewrite(&|x| {
        if !matches!(x, Expr::Call(Func::Sin | Func::Cos, _)) || !x.uses_var(n) {
            return None;
        }
        let mut f = found.borrow_mut();
        match &*f {
            Some(w) if w != x => several.set(true),
            _ => *f = Some(x.clone()),
        }
        Some(Expr::Var(W.into()))
    });
    let wave = found.into_inner()?;
    if several.get() {
        return None;
    }
    let wave = Wave::of(&wave, n, params)?;
    // w² と |w| を 1 つの文字に
    const V: &str = "#v";
    let is_w = |e: &Expr| matches!(e, Expr::Var(v) if v == W);
    let two = |k: &Expr| matches!(k, Expr::Num(v) if *v == 2.0);
    let square = open.rewrite(&|x| matches!(x, Expr::Bin(BinOp::Pow, a, k) if is_w(a) && two(k)).then(|| Expr::Var(V.into())));
    let bent = open.rewrite(&|x| matches!(x, Expr::Call(Func::Abs, a) if a.len() == 1 && is_w(&a[0])).then(|| Expr::Var(V.into())));
    for (form, letter, folded) in [(&open, W, false), (&square, V, true), (&bent, V, true)] {
        let other = if folded { W } else { V };
        if form.uses_var(other) || !form.uses_var(letter) {
            continue;
        }
        if let Some((scale, base)) = line(form, letter).filter(|(_, c)| !c.uses_var(n)) {
            return Some(Swing { wave, base, scale, folded });
        }
    }
    None
}

/// 2 つの式の波が、同じ sin・cos か
pub(crate) fn same_wave(a: &Expr, b: &Expr, n: &str) -> bool {
    let wave = |e: &Expr| {
        let found = std::cell::RefCell::new(None);
        e.rewrite(&|x| {
            if matches!(x, Expr::Call(Func::Sin | Func::Cos, _)) && x.uses_var(n) {
                *found.borrow_mut() = Some(x.clone());
            }
            None
        });
        found.into_inner()
    };
    wave(a).is_some() && wave(a) == wave(b)
}

impl Swing {
    /// 上の端（`up` でなければ下の端）の値と、そこを取る波の値（`d` は番号の無い正・負の式）
    pub fn end(&self, up: bool, d: &Expr, params: &Params) -> Option<(Expr, Vec<At>)> {
        let positive = match belongs::order(d, &num(0.0), params)? {
            0 => return Some((self.base.clone(), vec![At::Middle])),
            s => s > 0,
        };
        let high = up == positive;
        let top = match (self.folded, high) {
            (true, true) => (1.0, vec![At::Top, At::Bottom]),
            (true, false) => (0.0, vec![At::Middle]),
            (false, true) => (1.0, vec![At::Top]),
            (false, false) => (-1.0, vec![At::Bottom]),
        };
        Some((if top.0 == 0.0 { self.base.clone() } else { add(self.base.clone(), mul(num(top.0), d.clone())) }, top.1))
    }

    /// `at` のどれかを取る番号があるか
    pub fn hits(&self, at: &[At], from: i64, params: &Params) -> Option<bool> {
        let all: Vec<Option<bool>> = at.iter().map(|a| self.wave.hits(*a, from, params)).collect();
        if all.contains(&Some(true)) { Some(true) } else { all.into_iter().collect::<Option<Vec<_>>>().map(|_| false) }
    }
}
