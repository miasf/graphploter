//! 跳びの前後の値 $F(x-)$・$F(x+)$（文書 41 の CG1）。`latex.ts` は `@lim(t,x,-1) F(t)`・`@lim(t,x,1) F(t)` にする。
//!
//! 標本で近づけるのでなく、**式のまま**答える: 跳ぶ関数（$\lfloor\cdot\rfloor$・$\lceil\cdot\rceil$・$\operatorname{sign}$・$H$・$\operatorname{mod}$・場合分け）の
//! 中身 $u$ が、近づくときに上から来るか下から来るかを導関数の符号で決めて、
//!
//! - $\lfloor u\rfloor$ は、上から $\lfloor u\rfloor$・下から $\lceil u\rceil-1$
//! - 場合分けの条件の余裕 $m$ は、上から来るなら $m\ge0$・下から来るなら $m>0$
//!
//! に替える。連続な関数は中に入るだけ。答えは $x$ の式なので、$\sum_n(F(n)-F(n-))$・$\int F(x-)\,dF(x)$ にもそのまま使える。
//! 近づく先が数なら、床と場合分けを決めてしまい（[`settled`]。数の近さでなく [`crate::belongs::order`] で）、そばの点の値と合うかも確かめる

use crate::diff::{add, diff, div, mul, neg, sub};
use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Expr};

/// 近づき方を決めるのに見る導関数の階数（$u'=0$ の点では $u''$ …）
const ORDERS: usize = 4;

fn num(v: f64) -> Expr {
    Expr::Num(v)
}

fn call(f: Func, args: Vec<Expr>) -> Expr {
    Expr::Call(f, args)
}

/// 場合分け: 余裕 `m`（`strict` なら $m>0$、でなければ $m\ge0$）が成り立てば `yes`、でなければ `no`
fn choose(m: Expr, strict: bool, yes: Expr, no: Expr) -> Expr {
    if yes == no {
        return yes;
    }
    call(Func::Piece, vec![num(1.0), num(f64::from(u8::from(strict))), m, yes, num(0.0), num(0.0), no])
}

/// 変数 `v` で跳ぶかもしれない関数が、式の中にあるか
pub(crate) fn jumps(e: &Expr, v: &str) -> bool {
    match e {
        Expr::Neg(a) => jumps(a, v),
        Expr::Bin(_, a, b) => jumps(a, v) || jumps(b, v),
        Expr::Call(f, args) => {
            let own = matches!(f, Func::Floor | Func::Ceil | Func::Round | Func::Sign | Func::Heaviside | Func::Mod | Func::Piece | Func::Guard);
            own && args.iter().any(|a| a.uses_var(v)) || args.iter().any(|a| jumps(a, v))
        }
        _ => false,
    }
}

/// 片側から近づくときの式を作る
struct Side<'a> {
    v: &'a str,
    /// 右から近づくか（$x+$）
    right: bool,
    params: &'a Params,
}

/// 中身の近づき方の 3 通り（上から・下から・動かない）の答え
struct Ways {
    above: Expr,
    below: Expr,
    still: Expr,
}

const UNREAD: &str = "この関数の片側の極限は、式のままではまだ書けません";

impl Side<'_> {
    /// `u` の近づき方で答えを選ぶ
    fn pick(&self, u: &Expr, w: Ways) -> Result<Expr, String> {
        if w.above == w.below && w.below == w.still {
            return Ok(w.above);
        }
        // d_k の符号（左から近づくなら、奇数階は逆）
        let mut signs = Vec::new();
        let mut d = u.clone();
        let mut closed = false;
        for k in 1..=ORDERS {
            d = diff(&d, self.v)?;
            if matches!(d, Expr::Num(v) if v == 0.0) {
                closed = true;
                break;
            }
            let at = self.of(&d)?;
            signs.push(if !self.right && k % 2 == 1 { neg(at) } else { at });
            if !d.uses_var(self.v) {
                closed = true;
                break;
            }
        }
        // どの階も 0 なら動かない。4 階まで 0 の点では、決めない
        let mut out = if closed { w.still } else { num(f64::NAN) };
        for s in signs.into_iter().rev() {
            out = match &s {
                Expr::Num(v) if *v > 0.0 => w.above.clone(),
                Expr::Num(v) if *v < 0.0 => w.below.clone(),
                _ => choose(s.clone(), true, w.above.clone(), choose(neg(s), true, w.below.clone(), out)),
            };
        }
        Ok(out)
    }

    fn floor(&self, u: &Expr) -> Result<Expr, String> {
        let at = self.of(u)?;
        let still = call(Func::Floor, vec![at.clone()]);
        self.pick(u, Ways { above: still.clone(), below: sub(call(Func::Ceil, vec![at]), num(1.0)), still })
    }

    fn ceil(&self, u: &Expr) -> Result<Expr, String> {
        let at = self.of(u)?;
        let still = call(Func::Ceil, vec![at.clone()]);
        self.pick(u, Ways { above: add(call(Func::Floor, vec![at]), num(1.0)), below: still.clone(), still })
    }

    fn sign(&self, u: &Expr) -> Result<Expr, String> {
        let at = self.of(u)?;
        let (one, minus) = (num(1.0), num(-1.0));
        self.pick(
            u,
            Ways {
                above: choose(at.clone(), false, one.clone(), minus.clone()),
                below: choose(at.clone(), true, one, minus),
                still: call(Func::Sign, vec![at]),
            },
        )
    }

    fn piece(&self, args: &[Expr]) -> Result<Expr, String> {
        let mut out = Vec::with_capacity(args.len());
        let mut k = 0;
        while k + 2 < args.len() {
            let (Expr::Num(n), Expr::Num(strict)) = (&args[k], &args[k + 1]) else { return Err(UNREAD.into()) };
            let (n, strict) = (*n as usize, *strict as u64);
            let Some(value) = args.get(k + 2 + n) else { return Err(UNREAD.into()) };
            let (mut bits, mut margins) = (0u64, Vec::new());
            for (j, m) in args[k + 2..k + 2 + n].iter().enumerate() {
                let open = strict >> j & 1 == 1;
                let (m, open) = self.margin(m, open)?;
                bits |= u64::from(open) << j;
                margins.push(m);
            }
            out.extend([num(n as f64), num(bits as f64)]);
            out.extend(margins);
            out.push(self.of(value)?);
            k += n + 3;
        }
        Ok(call(Func::Piece, out))
    }

    /// 条件の余裕 `m` の、近づくときの余裕と、0 を含まないか
    fn margin(&self, m: &Expr, open: bool) -> Result<(Expr, bool), String> {
        if !m.uses_var(self.v) {
            return Ok((m.clone(), open));
        }
        let at = self.of(m)?;
        let (yes, no) = (num(1.0), num(-1.0));
        let holds = |strict: bool| choose(at.clone(), strict, yes.clone(), no.clone());
        let picked = self.pick(m, Ways { above: holds(false), below: holds(true), still: holds(open) })?;
        // 近づき方が 1 つに決まれば、もとの余裕のまま、0 を含むかだけを替える
        Ok(if picked == holds(false) {
            (at, false)
        } else if picked == holds(true) {
            (at, true)
        } else {
            (picked, false)
        })
    }

    fn of(&self, e: &Expr) -> Result<Expr, String> {
        if !jumps(e, self.v) {
            return Ok(e.clone());
        }
        Ok(match e {
            Expr::Neg(a) => neg(self.of(a)?),
            Expr::Bin(op, a, b) => {
                let (a, b) = (self.of(a)?, self.of(b)?);
                match op {
                    BinOp::Add => add(a, b),
                    BinOp::Sub => sub(a, b),
                    BinOp::Mul => mul(a, b),
                    BinOp::Div => div(a, b),
                    BinOp::Pow => Expr::Bin(*op, Box::new(a), Box::new(b)),
                }
            }
            Expr::Call(f, args) => match (f, args.as_slice()) {
                (Func::Floor, [u]) => self.floor(u)?,
                (Func::Ceil, [u]) => self.ceil(u)?,
                // 半分は 0 から遠いほうへ丸めるが、片側からなら ⌊u + 1/2⌋
                (Func::Round, [u]) => {
                    let half = add(u.clone(), num(0.5));
                    self.floor(&half)?
                }
                (Func::Sign, [u]) => self.sign(u)?,
                (Func::Heaviside, [u]) => div(add(num(1.0), self.sign(u)?), num(2.0)),
                (Func::Mod, [a, b]) => {
                    let turns = self.floor(&div(a.clone(), b.clone()))?;
                    sub(self.of(a)?, mul(self.of(b)?, turns))
                }
                (Func::Piece, args) => self.piece(args)?,
                // 折れ目の 1 点だけを抜く印は、近づくときには要らない
                (Func::Guard, [a, _]) => self.of(a)?,
                (Func::Guard, _) => return Err(UNREAD.into()),
                (f, args) => call(*f, args.iter().map(|a| self.of(a)).collect::<Result<_, _>>()?),
            },
            e => e.clone(),
        })
    }
}

/// 展開した式 `e` の、変数 `v` を片側から近づけた極限を、`v` の式で（跳びの無い式ならそのまま）
pub(crate) fn sided(e: &Expr, v: &str, right: bool, params: &Params) -> Result<Expr, String> {
    Side { v, right, params }.of(e)
}

// ---------------------------------------------------------------------------
// 近づく先が数のとき
// ---------------------------------------------------------------------------

/// 数とスライダーだけの式の、床・場合分け・符号を決めたもの。丸めた近さでしか決まらなければ `None`
pub(crate) fn settled(e: &Expr, params: &Params) -> Option<Expr> {
    let go = |e: &Expr| settled(e, params);
    let value = |e: &Expr| super::measure::number(e, params).filter(|v| v.is_finite());
    let order = |e: &Expr, to: f64| -> Option<i32> {
        let v = value(e)?;
        if (v - to).abs() > 1e-9 * (1.0 + v.abs()) {
            return Some(if v > to { 1 } else { -1 });
        }
        if let Expr::Num(v) = e {
            return Some(if *v > to { 1 } else if *v < to { -1 } else { 0 });
        }
        crate::belongs::order(e, &num(to), params)
    };
    let floor = |u: &Expr| -> Option<f64> {
        let near = value(u)?.round();
        Some(match order(u, near)? {
            -1 => near - 1.0,
            _ => near.min(if value(u)? < near - 1e-9 { near - 1.0 } else { near }),
        })
    };
    Some(match e {
        Expr::Neg(a) => neg(go(a)?),
        Expr::Bin(op, a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            match op {
                BinOp::Add => add(a, b),
                BinOp::Sub => sub(a, b),
                BinOp::Mul => mul(a, b),
                // 0 で割る所を、0/b = 0 の簡単化で消さない
                BinOp::Div | BinOp::Pow => Expr::Bin(*op, Box::new(a), Box::new(b)),
            }
        }
        Expr::Call(f, args) => match (f, args.as_slice()) {
            (Func::Floor, [u]) => num(floor(&go(u)?)?),
            (Func::Ceil, [u]) => num(-floor(&neg(go(u)?))?),
            (Func::Sign, [u]) => num(f64::from(order(&go(u)?, 0.0)?)),
            (Func::Heaviside, [u]) => match order(&go(u)?, 0.0)? {
                0 => div(num(1.0), num(2.0)),
                s => num(f64::from(u8::from(s > 0))),
            },
            (Func::Piece, args) => {
                let mut k = 0;
                while k + 2 < args.len() {
                    let (Expr::Num(n), Expr::Num(strict)) = (&args[k], &args[k + 1]) else { return None };
                    let (n, strict) = (*n as usize, *strict as u64);
                    let mut holds = true;
                    for (j, m) in args.get(k + 2..k + 2 + n)?.iter().enumerate() {
                        let s = order(&go(m)?, 0.0)?;
                        holds &= s > 0 || s == 0 && strict >> j & 1 == 0;
                        if !holds {
                            break;
                        }
                    }
                    if holds {
                        return go(args.get(k + 2 + n)?);
                    }
                    k += n + 3;
                }
                num(f64::NAN)
            }
            (f, args) => call(*f, args.iter().map(go).collect::<Option<_>>()?),
        },
        e => e.clone(),
    })
}

/// 展開した式 `e` の、`v` を数 `at` へ片側から近づけた極限。±∞ なら `Num(±∞)`
pub(crate) fn at_number(e: &Expr, v: &str, at: &Expr, right: bool, params: &Params) -> Result<Expr, String> {
    let side = if right { "右" } else { "左" };
    let place = super::measure::number(at, params).filter(|x| x.is_finite()).ok_or("近づく先を、数にしてください")?;
    let near: Vec<f64> = (0..24).map(|k| place + if right { 1.0 } else { -1.0 } * (1.0 + place.abs()) * 0.5f64.powi(6 + k)).collect();
    let around = super::measure::numbers(e, v, &near, params).ok_or("関数の値を計算できません")?;
    let tail = &around[8..];
    if tail.iter().any(|y| y.is_nan()) {
        return Err(format!("x = {} の{side}側に、関数の値の無い所があります", super::measure::shown_number(place)));
    }
    let open = sided(e, v, right, params)?;
    // 場合分けを先に決めてから、式が値を持たない点（0/0・1/0）は、厳密値の道の極限で
    let put = |e: &Expr| e.substitute(&|n: &str| (n == v).then(|| at.clone()));
    let found = settled(&put(&open), params).filter(|e| super::measure::number(e, params).is_some_and(f64::is_finite));
    let limit = match found {
        Some(e) => e,
        None => match super::measure::side_limit(&branch(&open, v, near[12], params), v, at, right, params) {
            Some(Ok(e)) => e,
            Some(Err(s)) => return Ok(num(f64::from(s) * f64::INFINITY)),
            None => return Err(format!("x = {} の{side}からの極限を、式の形では決められません", super::measure::shown_number(place))),
        },
    };
    // そばの点の値が、近づいていくか（式の形から分からない跳びを見落とさない）
    let to = super::measure::number(&limit, params).ok_or("極限の値を計算できません")?;
    let gap = |k: usize| (around[k] - to).abs();
    let size = 1.0 + to.abs();
    if gap(23) > 1e-9 * size && !(gap(23) < 0.9 * gap(17) && gap(17) < 0.95 * gap(11)) {
        return Err(format!("x = {} の{side}からの極限を、数値では決められません", super::measure::shown_number(place)));
    }
    Ok(limit)
}

/// 場合分け・床を、点 `x` のそばの枝の値にした式（厳密値の道の極限に渡す）
fn branch(e: &Expr, v: &str, x: f64, params: &Params) -> Expr {
    e.rewrite(&|n| match n {
        Expr::Call(Func::Piece, args) => {
            let at = |m: &Expr| super::measure::numbers(m, v, &[x], params).map_or(f64::NAN, |y| y[0]);
            let mut k = 0;
            while k + 2 < args.len() {
                let (Expr::Num(n), Expr::Num(strict)) = (&args[k], &args[k + 1]) else { return None };
                let (n, strict) = (*n as usize, *strict as u64);
                if args.get(k + 2..k + 2 + n)?.iter().enumerate().all(|(j, m)| if strict >> j & 1 == 1 { at(m) > 0.0 } else { at(m) >= 0.0 }) {
                    return Some(branch(args.get(k + 2 + n)?, v, x, params));
                }
                k += n + 3;
            }
            None
        }
        Expr::Call(Func::Floor | Func::Ceil | Func::Sign | Func::Heaviside, args) if args[0].uses_var(v) => super::measure::numbers(n, v, &[x], params).map(|y| num(y[0])),
        _ => None,
    })
}

/// 片側の極限 $\lim_{t\to a\pm}$ の中身が跳ぶ式のときの値（`expand.rs` の `lim` から）。跳ばない式・今までの道の仕事なら `None`
pub(crate) fn value(e: &Expr, v: &str, at: &Expr, right: bool, params: &Params) -> Option<Expr> {
    if !jumps(e, v) || at.infinity_sign().is_some() {
        return None;
    }
    super::measure::note_sliders(e, params);
    super::measure::note_sliders(at, params);
    if super::measure::number(at, params).is_some() {
        return at_number(e, v, at, right, params).ok();
    }
    let open = sided(e, v, right, params).ok()?;
    Some(open.substitute(&|n: &str| (n == v).then(|| at.clone())))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str, x: &str, right: bool) -> Result<f64, String> {
        let params = Params::new();
        let e = crate::expand::expand(&crate::parser::parse(text).unwrap(), &params).unwrap();
        let p = crate::parser::parse(x).unwrap();
        at_number(&e, "x", &p, right, &params).map(|e| super::super::measure::number(&e, &params).unwrap())
    }

    #[test]
    fn both_sides_of_a_jump() {
        for (f, x, left, right) in [
            ("floor(x)", "2", 1.0, 2.0),
            ("floor(-x)", "2", -2.0, -3.0),
            ("ceil(x)", "2", 2.0, 3.0),
            ("floor(x)", "2.5", 2.0, 2.0),
            // 頂点では、両側とも下から
            ("floor(-x^2)", "0", -1.0, -1.0),
            ("floor(x^2)", "0", 0.0, 0.0),
            ("floor(x^2)", "sqrt(2)", 1.0, 2.0),
            ("sign(x-1)", "1", -1.0, 1.0),
            ("heaviside(1-x)", "1", 1.0, 0.0),
            ("mod(x,3)", "3", 3.0, 0.0),
            ("round(x)", "-0.5", -1.0, 0.0),
            ("@cases(x^2, x<1; 5, x=1; x+7)", "1", 1.0, 8.0),
            ("@cases(sin(x)/x, x≠0; 9)", "0", 1.0, 1.0),
            ("x floor(x)+x^2", "3", 15.0, 18.0),
            ("floor(floor(x)/2)", "2", 0.0, 1.0),
        ] {
            assert_eq!((at(f, x, false), at(f, x, true)), (Ok(left), Ok(right)), "{f} の {x}");
        }
    }

    #[test]
    fn no_value_beside_the_point_is_an_error() {
        assert!(at("sqrt(x) floor(x+1)", "0", false).unwrap_err().contains("左側"));
        assert_eq!(at("sqrt(x) floor(x+1)", "0", true), Ok(0.0));
        // 極限の無い振動
        assert!(at("@cases(sin(1/x), x>0; 0)", "0", true).is_err());
        assert_eq!(at("@cases(1/x, x>0; 0)", "0", true), Ok(f64::INFINITY));
    }
}
