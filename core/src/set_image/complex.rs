//! 複素数の要素（文書 26 の SN9）: 要素の式を実部と虚部に分け、複素平面の像 (Re, Im) にする。
//!
//! 四則・小さな整数乗・$e^z$・$|z|$ は式のまま分ける（1 次式なら縁の線の種類が決まり、消去・範囲の計算もそのまま効く）。
//! ほかの関数は $\operatorname{Re}$・$\operatorname{Im}$ を付けて、値で分ける。

use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{uses_i, BinOp, Chain, Constant, Expr, Formula, Rel, SetE};

/// 要素と条件を実数の式にしたもの
pub(super) struct Real {
    pub items: Vec<Expr>,
    pub cond: Formula,
    /// 複素平面の図か
    pub plane: bool,
}

/// 要素が虚数単位（か、値が実数でないスライダー）を含む式 1 つなら (Re, Im) の 2 成分に、条件 $z \in \mathbb C$ の入力は実部と虚部の 2 つの入力にする。
/// どちらでもなければ None
pub(super) fn real(items: &[Expr], cond: &Formula, params: &Params) -> Option<Real> {
    let mut inputs = Vec::new();
    complex_inputs(cond, &mut inputs);
    // 双曲距離・双曲の角は、式に開いてから実部と虚部に分ける（開かないと、値の全体を複素数のまま計算する）
    let opened = (!inputs.is_empty()).then(|| {
        cond.rewrite_exprs(&|e| match e {
            Expr::Op { op, .. } if crate::hyperbolic::VALUE_NAMES.contains(&op.as_str()) => crate::expand::expand(e, params).ok(),
            _ => None,
        })
    });
    let cond = opened.as_ref().unwrap_or(cond);
    let real = |n: &str| params.get(n).is_none_or(|v| v.im == 0.0);
    let imaginary = |e: &Expr| {
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        uses_i(e) || names.iter().any(|n| !real(n))
    };
    let given = matches!(items, [z] if imaginary(z));
    if !given && inputs.is_empty() {
        return None;
    }
    let var = |z: &str, part: &str| Expr::Var(format!(" {part} {z}"));
    let put = |n: &str| inputs.iter().any(|z| z == n).then(|| bin(BinOp::Add, var(n, "Re"), bin(BinOp::Mul, Expr::Const(Constant::I), var(n, "Im"))));
    let mut out = Vec::new();
    let mut plane = false;
    for e in items {
        let e = if inputs.is_empty() { e.clone() } else { e.substitute(&put) };
        let (re, im) = if imaginary(&e) { parts(&e, &real) } else { (e, ZERO) };
        if items.len() == 1 && (given || !is(&im, 0.0)) {
            out = vec![re, im];
            plane = true;
        } else if is(&im, 0.0) {
            out.push(re);
        } else {
            // 組の成分は実数だけ（今までの道の誤り・空の図のまま）
            return None;
        }
    }
    let cond = if inputs.is_empty() {
        cond.clone()
    } else {
        let mut all = vec![real_condition(&crate::logic::substitute(&without(cond, &inputs), &put), &real)];
        all.extend(inputs.iter().flat_map(|z| [var(z, "Re"), var(z, "Im")]).map(|v| Formula::In(v, SetE::Numbers('ℝ'))));
        Formula::And(all)
    };
    Some(Real { items: out, cond, plane })
}

/// 条件 $z \in \mathbb C$ で宣言した名前
fn complex_inputs(f: &Formula, out: &mut Vec<String>) {
    match f {
        Formula::And(v) => v.iter().for_each(|g| complex_inputs(g, out)),
        Formula::In(Expr::Var(z), SetE::Numbers('ℂ')) if !out.contains(z) => out.push(z.clone()),
        _ => {}
    }
}

fn without(f: &Formula, inputs: &[String]) -> Formula {
    match f {
        Formula::And(v) => Formula::And(v.iter().map(|g| without(g, inputs)).collect()),
        Formula::In(Expr::Var(z), SetE::Numbers('ℂ')) if inputs.contains(z) => Formula::True,
        _ => f.clone(),
    }
}

/// 虚数単位の入った条件を、実数の式の条件にする（= は実部と虚部のどちらも等しい、≠ はどちらかが違う）
fn real_condition(f: &Formula, real: &dyn Fn(&str) -> bool) -> Formula {
    let go = |g: &Formula| real_condition(g, real);
    let bx = |g: &Formula| Box::new(real_condition(g, real));
    let split = |e: &Expr| if uses_i(e) { parts(e, real) } else { (e.clone(), ZERO) };
    let chain = |a: Expr, rel: Rel, b: Expr| Formula::Chain(Chain { exprs: vec![a, b], rels: vec![rel], pos: vec![0; 2] });
    match f {
        Formula::And(v) => Formula::And(v.iter().map(go).collect()),
        Formula::Or(v) => Formula::Or(v.iter().map(go).collect()),
        Formula::Not(a) => Formula::Not(bx(a)),
        Formula::Xor(a, b) => Formula::Xor(bx(a), bx(b)),
        Formula::Iff(a, b) => Formula::Iff(bx(a), bx(b)),
        Formula::Implies(a, b) => Formula::Implies(bx(a), bx(b)),
        Formula::Nand(a, b) => Formula::Nand(bx(a), bx(b)),
        Formula::Nor(a, b) => Formula::Nor(bx(a), bx(b)),
        Formula::Ne(a, b) if uses_i(a) || uses_i(b) => {
            let ((p, q), (r, s)) = (split(a), split(b));
            if is(&q, 0.0) && is(&s, 0.0) { Formula::Ne(p, r) } else { Formula::Or(vec![Formula::Ne(p, r), Formula::Ne(q, s)]) }
        }
        Formula::Chain(c) if c.exprs.iter().any(uses_i) => {
            let sides: Vec<(Expr, Expr)> = c.exprs.iter().map(split).collect();
            let mut out = Vec::new();
            for (k, rel) in c.rels.iter().enumerate() {
                let ((p, q), (r, s)) = (&sides[k], &sides[k + 1]);
                let plain = is(q, 0.0) && is(s, 0.0);
                if plain {
                    out.push(chain(p.clone(), *rel, r.clone()));
                } else if *rel == Rel::Eq {
                    out.push(chain(p.clone(), *rel, r.clone()));
                    out.push(chain(q.clone(), *rel, s.clone()));
                } else {
                    // 大小は実数だけ: 式のまま渡す（値が実数でなければ成り立たない）
                    out.push(chain(c.exprs[k].clone(), *rel, c.exprs[k + 1].clone()));
                }
            }
            Formula::And(out)
        }
        _ => f.clone(),
    }
}

pub(crate) const ZERO: Expr = Expr::Num(0.0);
/// 式のまま展開する整数乗の上限（1 回掛けるごとに式の長さが 2 倍になる）
const POWER: f64 = 4.0;

pub(crate) fn is(e: &Expr, v: f64) -> bool {
    matches!(e, Expr::Num(n) if *n == v)
}

/// 0・1 を畳んだ四則
pub(crate) fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    match op {
        BinOp::Add if is(&a, 0.0) => b,
        BinOp::Add | BinOp::Sub if is(&b, 0.0) => a,
        BinOp::Sub if is(&a, 0.0) => neg(b),
        BinOp::Mul if is(&a, 0.0) || is(&b, 0.0) => ZERO,
        BinOp::Mul if is(&a, 1.0) => b,
        BinOp::Mul | BinOp::Div if is(&b, 1.0) => a,
        BinOp::Div if is(&a, 0.0) => ZERO,
        _ => match (op, a) {
            // 負の数は外へ出す（−1 · t を −t に）
            (BinOp::Mul, Expr::Neg(a)) => neg(bin(BinOp::Mul, *a, b)),
            (op, a) => Expr::Bin(op, Box::new(a), Box::new(b)),
        },
    }
}

pub(crate) fn neg(e: Expr) -> Expr {
    match e {
        Expr::Num(v) if v == 0.0 => ZERO,
        Expr::Neg(a) => *a,
        e => Expr::Neg(Box::new(e)),
    }
}

pub(crate) fn call(f: Func, e: Expr) -> Expr {
    Expr::Call(f, vec![e])
}

fn square(e: &Expr) -> Expr {
    if is(e, 0.0) { ZERO } else { bin(BinOp::Pow, e.clone(), Expr::Num(2.0)) }
}

/// 値がいつも実数と分かる式か（`real`: 名前の値が実数か）
pub(crate) fn always_real(e: &Expr, real: &dyn Fn(&str) -> bool) -> bool {
    use Func::*;
    match e {
        Expr::Num(_) => true,
        Expr::Const(c) => !matches!(c, Constant::I),
        Expr::Var(n) => real(n),
        Expr::Neg(a) => always_real(a, real),
        Expr::Bin(BinOp::Pow, a, b) => {
            let whole = matches!(**b, Expr::Num(n) if n.fract() == 0.0) || matches!(&**b, Expr::Neg(n) if matches!(**n, Expr::Num(n) if n.fract() == 0.0));
            always_real(a, real) && (whole || (positive(a) && always_real(b, real)))
        }
        Expr::Bin(_, a, b) => always_real(a, real) && always_real(b, real),
        Expr::Call(Abs | Re | Im | Arg, _) => true,
        // 条件つきの値（双曲距離 hdist の Re(…)）と、絶対値の対数・根。artanh|w| は |w| < 1 でだけ値がある実数の関数として使う（値の実部だけを取ることは無い。文書 33 の TS6）
        Expr::Call(Guard, args) => args.first().is_some_and(|a| always_real(a, real)),
        Expr::Call(Ln | Sqrt | Atanh, args) if matches!(args.as_slice(), [Expr::Call(Abs, _)]) => true,
        Expr::Call(Sin | Cos | Tan | Sinh | Cosh | Tanh | Atan | Exp | Floor | Ceil | Round | Sign | Min | Max | Mod | Gcd | Lcm, args) => args.iter().all(|a| always_real(a, real)),
        _ => false,
    }
}

/// 正の数の定数（底にすると、実数乗がいつも実数）
fn positive(e: &Expr) -> bool {
    match e {
        Expr::Num(v) => *v > 0.0,
        Expr::Const(c) => !matches!(c, Constant::I),
        _ => false,
    }
}

/// 式の (実部, 虚部)
pub(crate) fn parts(e: &Expr, real: &dyn Fn(&str) -> bool) -> (Expr, Expr) {
    use BinOp::{Add, Div, Mul, Pow, Sub};
    let go = |e: &Expr| parts(e, real);
    let times = |(a, b): (Expr, Expr), (c, d): (Expr, Expr)| {
        (bin(Sub, bin(Mul, a.clone(), c.clone()), bin(Mul, b.clone(), d.clone())), bin(Add, bin(Mul, a, d), bin(Mul, b, c)))
    };
    let over = |(a, b): (Expr, Expr), (c, d): (Expr, Expr)| {
        if is(&d, 0.0) {
            return (bin(Div, a, c.clone()), bin(Div, b, c));
        }
        let size = bin(Add, square(&c), square(&d));
        let (re, im) = times((a, b), (c, neg(d)));
        (bin(Div, re, size.clone()), bin(Div, im, size))
    };
    // e^(a + bi) = e^a (cos b + i sin b)
    let exp = |(a, b): (Expr, Expr)| {
        let r = if is(&a, 0.0) { Expr::Num(1.0) } else { call(Func::Exp, a) };
        if is(&b, 0.0) {
            return (r, ZERO);
        }
        (bin(Mul, r.clone(), call(Func::Cos, b.clone())), bin(Mul, r, call(Func::Sin, b)))
    };
    if always_real(e, real) {
        return (if uses_i(e) { open_real(e, real) } else { e.clone() }, ZERO);
    }
    match e {
        Expr::Const(Constant::I) => (ZERO, Expr::Num(1.0)),
        Expr::Neg(a) => {
            let (a, b) = go(a);
            (neg(a), neg(b))
        }
        Expr::Bin(op @ (Add | Sub), a, b) => {
            let ((a, b), (c, d)) = (go(a), go(b));
            (bin(*op, a, c), bin(*op, b, d))
        }
        Expr::Bin(Mul, a, b) => times(go(a), go(b)),
        Expr::Bin(Div, a, b) => over(go(a), go(b)),
        Expr::Bin(Pow, a, b) => match (&**a, &**b) {
            (_, Expr::Num(n)) if n.fract() == 0.0 && (1.0..=POWER).contains(n) => {
                let z = go(a);
                (1..*n as usize).fold(z.clone(), |w, _| times(w, z.clone()))
            }
            (_, Expr::Neg(m)) if matches!(**m, Expr::Num(n) if n.fract() == 0.0 && (1.0..=POWER).contains(&n)) => {
                over((Expr::Num(1.0), ZERO), go(&Expr::Bin(Pow, a.clone(), m.clone())))
            }
            (Expr::Const(Constant::E), _) => exp(go(b)),
            (base, _) if positive(base) => {
                let ln = call(Func::Ln, base.clone());
                let (c, d) = go(b);
                exp((bin(Mul, c, ln.clone()), bin(Mul, d, ln)))
            }
            _ => valued(e),
        },
        Expr::Call(Func::Exp, args) if args.len() == 1 => exp(go(&args[0])),
        // 正の数の平方根 √3 は実数（ほかの式の √ は、値で分ける）
        Expr::Call(Func::Sqrt, args) if args.len() == 1 && positive(&args[0]) => (e.clone(), ZERO),
        Expr::Call(Func::Conj, args) if args.len() == 1 => {
            let (a, b) = go(&args[0]);
            (a, neg(b))
        }
        _ => valued(e),
    }
}

/// 値で分ける
fn valued(e: &Expr) -> (Expr, Expr) {
    (call(Func::Re, e.clone()), call(Func::Im, e.clone()))
}

/// 実数の値の式の中の $|z|$・$\operatorname{Re}z$・$\operatorname{Im}z$ を、実部と虚部の式にする
fn open_real(e: &Expr, real: &dyn Fn(&str) -> bool) -> Expr {
    e.rewrite(&|e| match e {
        // 双曲距離のような、値のある範囲を付けた実部: 中が実数の式だけでできていれば、実部を取らずに実数のまま計算する
        // （複素数の計算は、実数の計算の数倍かかる。文書 33 の残りの組 2）
        Expr::Call(Func::Guard, args) if matches!(args.as_slice(), [Expr::Call(Func::Re, u), _] if u.len() == 1 && uses_i(&u[0])) => {
            let [Expr::Call(_, u), least] = args.as_slice() else { return None };
            let mut known = Vec::new();
            smallest(least, &mut known);
            let value = real_form(&u[0], &known, real)?;
            Some(Expr::Call(Func::Guard, vec![value, open_real(least, real)]))
        }
        Expr::Call(f @ (Func::Abs | Func::Re | Func::Im), args) if args.len() == 1 && uses_i(&args[0]) => {
            let (a, b) = parts(&args[0], real);
            Some(match f {
                Func::Re => a,
                Func::Im => b,
                _ if is(&b, 0.0) => call(Func::Abs, a),
                _ => call(Func::Sqrt, bin(BinOp::Add, square(&a), square(&b))),
            })
        }
        _ => None,
    })
}

/// 最小の式 min(a, min(b, …)) の項
fn smallest<'a>(e: &'a Expr, out: &mut Vec<&'a Expr>) {
    match e {
        Expr::Call(Func::Min, args) => args.iter().for_each(|a| smallest(a, out)),
        e => out.push(e),
    }
}

/// `known` の式がどれも 0 以上の所で、0 以上と分かる式か
fn not_negative(e: &Expr, known: &[&Expr]) -> bool {
    let go = |e: &Expr| not_negative(e, known);
    known.contains(&e)
        || match e {
            Expr::Num(v) => *v >= 0.0,
            Expr::Const(c) => !matches!(c, Constant::I),
            Expr::Bin(BinOp::Add | BinOp::Mul | BinOp::Div, a, b) => go(a) && go(b),
            Expr::Call(Func::Abs, _) => true,
            Expr::Call(Func::Sqrt, a) => a.iter().all(go),
            _ => false,
        }
}

/// `known` の式がどれも 0 以上の所で、`e` と同じ値になる実数の式。実数の部品だけでできていなければ None。
/// 根の中には絶対値を付ける（ほかの所では値を使わないので、負の数の根を作らないように）
fn real_form(e: &Expr, known: &[&Expr], real: &dyn Fn(&str) -> bool) -> Option<Expr> {
    let go = |e: &Expr| real_form(e, known, real);
    if always_real(e, real) {
        return Some(if uses_i(e) { open_real(e, real) } else { e.clone() });
    }
    Some(match e {
        Expr::Neg(a) => neg(go(a)?),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div), a, b) => bin(*op, go(a)?, go(b)?),
        Expr::Call(Func::Ln, a) if a.len() == 1 && not_negative(&a[0], known) => call(Func::Ln, go(&a[0])?),
        Expr::Call(Func::Sqrt, a) if a.len() == 1 && not_negative(&a[0], known) => call(Func::Sqrt, call(Func::Abs, go(&a[0])?)),
        _ => return None,
    })
}
