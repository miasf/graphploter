//! 記号微分（計画 `docs/plan-math-notation.md` の M3）。今までの節だけの式（展開の後）を、変数で微分した式にする。
//!
//! - 変数は実数として扱う。値が複素数の式も微分できる（実の変数での微分。$\frac{d}{dx}|u| = \frac{\operatorname{Re}(\bar u\,u')}{|u|}$ など）
//! - 導関数の表に無い関数（ゼータ関数・楕円関数など）は、中心差分の式
//!   $\dfrac{g(u + h) - g(u - h)}{2h}$、$h = 10^{-5}\max(1, |u|)$ に置き換える。これも式なので、同じ道（区間演算・段差の切り分け）を通る
//! - 微分できない点（`abs` の折れ目・`floor` の段差）は、片側の値（段差の上では 0）。段差の上での微分を δ 関数にはしない。
//!   利用者が書いた微分（`d/dx`・`f′`。[`diff_n_marked`]）では、そういう点に印を付ける（#161。[`kink`]・[`jump`]）
//! - 節を作るたびに簡約する（$0 + u$、$0 \cdot u$、$1 \cdot u$、$u^1$、定数どうし）。簡約しないと、高い階の微分で式が大きくなりすぎる

use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use std::cell::Cell;

thread_local! {
    /// 導関数が存在しない点の印を付けるか（[`diff_n_marked`] の間だけ）
    static MARK: Cell<bool> = const { Cell::new(false) };
}

/// 折れ目の印: 値は v のまま（余裕 |s| ≥ 0 の [`Func::Guard`]）。s = 0 の所で導関数の片側の値が違えば、
/// 描くときにその点を除いて白丸にする（`holes.rs` の `kinks`）。|x|³ の導関数 3x|x| のように、
/// 外の掛け算で跳びが消えれば、そのまま描く
pub(crate) fn kink(v: Expr, s: Expr) -> Expr {
    if MARK.get() {
        call(Func::Guard, vec![v, c1(Func::Abs, &s)])
    } else {
        v
    }
}

/// 段差の印: s = 0 の所（`floor` の引数が整数の所など）で値を NaN にする（余裕 |s| − 10⁻³⁰⁰ の [`Func::Guard`]）。
/// 関数そのものが跳ぶので、導関数は存在しない
pub(crate) fn jump(v: Expr, s: Expr) -> Expr {
    if MARK.get() {
        call(Func::Guard, vec![v, sub(c1(Func::Abs, &s), num(1e-300))])
    } else {
        v
    }
}

/// |u| と同じ値の式（実数の u の `abs(u)`・`sqrt(u^2)`）なら u
fn abs_base(e: &Expr) -> Option<Expr> {
    let u = match e {
        Expr::Call(Func::Abs, args) if args.len() == 1 => &args[0],
        Expr::Call(Func::Sqrt, args) if args.len() == 1 => match &args[0] {
            Expr::Bin(BinOp::Pow, u, two) if as_num(two) == Some(2.0) => &**u,
            _ => return None,
        },
        _ => return None,
    };
    real_valued(u).then(|| u.clone())
}

/// 実数の変数・実数のパラメータで、値がいつも実数の式か（`abs` の微分を実数の速い形 sign(u)·u′ にしてよいかの判断に使う。#344）。
/// 実数から複素数を返しうる関数（√x・ln x・x^{1/2}・arcsin など）を含めば false（√x は x < 0 で虚数で、|√x|′ = Re(ū u′)/|u|
/// が sign(u)·u′ と符号まで違う）。分からないものは false（一般の形でも値は同じで、遅くなるだけ）
fn real_valued(e: &Expr) -> bool {
    use Func::*;
    match e {
        Expr::Num(_) | Expr::Var(_) => true,
        Expr::Const(c) => !matches!(c, Constant::I),
        Expr::Neg(a) => real_valued(a),
        Expr::Bin(BinOp::Pow, a, b) => {
            // 整数のべき・正の数の底
            real_valued(a) && real_valued(b) && (as_num(b).is_some_and(|n| n.fract() == 0.0) || as_num(a).is_some_and(|c| c > 0.0) || matches!(**a, Expr::Const(Constant::E)))
        }
        Expr::Bin(_, a, b) => real_valued(a) && real_valued(b),
        // 値をそのまま返すもの（場合分けは値だけでなく余裕・条件の数も実数）
        Expr::Call(Guard | Piece, args) => args.iter().all(real_valued),
        Expr::Call(f, args) => match f {
            Re | Im | Abs | Arg => true,
            Sin | Cos | Tan | Sec | Csc | Cot | Atan | Sinh | Cosh | Tanh | Asinh | Exp | Sinc | Floor | Ceil | Round | Sign | Heaviside
            | Mod | Min | Max | Surd | Cbrt | Erf | Erfc | Erfi | Dawson | FresnelS | FresnelC | SinInt | SinhInt | Gamma | Digamma => {
                args.iter().all(real_valued)
            }
            _ => false,
        },
        _ => false,
    }
}

/// 積の微分の項 a · d。d が段差の印（s = 0 で NaN）を含み、a が変数を含むときは、a = 0 の所では段差が消えるので
/// （x² sign(x) = x|x| は原点で微分できる）、NaN にするのを「s = 0 かつ a ≠ 0」の所だけにする（#205）。
/// そこは折れ目にもなりうるので、折れ目の印も付ける（左右の値が違えば、描くときに白丸）
fn times_jump(a: &Expr, d: Expr, var: &str) -> Expr {
    fn soften(a: &Expr, d: &Expr) -> Option<Expr> {
        match d {
            Expr::Call(Func::Guard, args) if args.len() == 2 => match &args[1] {
                // 折れ目の印の中
                Expr::Call(Func::Abs, _) => Some(call(Func::Guard, vec![soften(a, &args[0])?, args[1].clone()])),
                Expr::Bin(BinOp::Sub, abs, _) => {
                    let Expr::Call(Func::Abs, _) = &**abs else { return None };
                    let value = call(Func::Guard, vec![mul(a.clone(), args[0].clone()), abs.as_ref().clone()]);
                    let tol = call(Func::Min, vec![c1(Func::Abs, a), num(1e-300)]);
                    Some(call(Func::Guard, vec![value, sub(abs.as_ref().clone(), tol)]))
                }
                _ => None,
            },
            Expr::Bin(BinOp::Mul, x, y) if as_num(x).is_some() => soften(a, y).map(|g| mul((**x).clone(), g)),
            Expr::Bin(BinOp::Mul, x, y) if as_num(y).is_some() => soften(a, x).map(|g| mul(g, (**y).clone())),
            Expr::Neg(x) => soften(a, x).map(neg),
            _ => None,
        }
    }
    if MARK.get() && a.uses_var(var) {
        if let Some(g) = soften(a, &d) {
            return g;
        }
    }
    mul(a.clone(), d)
}

/// 印を付けるときに、u が区間ごとに定数（⌊x⌋/2・sign(⌊x⌋) のように、変数が段差の関数の中にだけある）か: 印なしの導関数が 0。
/// そういう u では「u が整数・0 の所」が点でなく区間なので、そこを段差の印にすると区間ごと値が消える（#347）。
/// 跳ぶのは u が跳ぶ所だけなので、印は u の導関数（u の段差の上で NaN）に任せる
fn flat(u: &Expr, var: &str) -> bool {
    if !MARK.get() {
        return false;
    }
    MARK.set(false);
    let d = diff(u, var);
    MARK.set(true);
    matches!(d, Ok(Expr::Num(v)) if v == 0.0)
}

/// 整数との差 u − round(u)（整数で 0、そこで符号が変わる）
pub(crate) fn off_integer(u: &Expr) -> Expr {
    sub(u.clone(), c1(Func::Round, u))
}

// ---------------------------------------------------------------------------
// 簡約しながら節を作る
// ---------------------------------------------------------------------------

fn num(v: f64) -> Expr {
    Expr::Num(v)
}

fn as_num(e: &Expr) -> Option<f64> {
    match e {
        Expr::Num(v) => Some(*v),
        Expr::Neg(a) => as_num(a).map(|v| -v),
        _ => None,
    }
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

thread_local! {
    /// 丸めの入る数の計算をしない（[`exactly`]）
    static EXACT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// `f` の間、数どうしの計算は、丸めの無い整数の答えになるときだけにする。文の判定で式を開くため（丸めた 0.30000000000000004 を
/// 正確な値と取り違えると、正しい等式が「偽」になる。文書 33 の TI11）
pub(crate) fn exactly<T>(f: impl FnOnce() -> T) -> T {
    struct Back(bool);
    impl Drop for Back {
        fn drop(&mut self) {
            EXACT.set(self.0);
        }
    }
    let _back = Back(EXACT.replace(true));
    f()
}

pub(crate) fn exact_only() -> bool {
    EXACT.get()
}

/// 数 x・y の計算の答え r を、数のまま使ってよいか
pub(crate) fn clean(x: f64, y: f64, r: f64) -> bool {
    !exact_only() || x.fract() == 0.0 && y.fract() == 0.0 && r.fract() == 0.0 && x.abs().max(y.abs()).max(r.abs()) <= 9_007_199_254_740_992.0
}

pub fn add(a: Expr, b: Expr) -> Expr {
    match (as_num(&a), as_num(&b)) {
        (Some(x), Some(y)) if clean(x, y, x + y) => num(x + y),
        (Some(x), _) if x == 0.0 => b,
        (_, Some(y)) if y == 0.0 => a,
        _ => bin(BinOp::Add, a, b),
    }
}

pub fn sub(a: Expr, b: Expr) -> Expr {
    match (as_num(&a), as_num(&b)) {
        (Some(x), Some(y)) if clean(x, y, x - y) => num(x - y),
        (Some(x), _) if x == 0.0 => neg(b),
        (_, Some(y)) if y == 0.0 => a,
        _ => bin(BinOp::Sub, a, b),
    }
}

/// 領域の条件の不等式 1 本の値 `g`（`inside_le` なら g ≤ 0 が中、でなければ g ≥ 0 が中）を、値の無い所（NaN。実数の式の約束で
/// 途中の値が実数でない所など。文書 22 の D11）で外になる値（+∞・−∞）にする。min・max は NaN を引数の順で拾ったり捨てたりする
/// （min(a, b) = b < a ? b : a）ので、「かつ」「または」でまとめる前に包む（x < 0 で y ≤ √x を捨てて、ほかの条件だけで中にしない）
pub fn nan_outside(g: Expr, inside_le: bool) -> Expr {
    // min(+∞, g) = g < +∞ ? g : +∞（NaN は +∞）、max(−∞, g) = g > −∞ ? g : −∞（NaN は −∞）
    if inside_le {
        Expr::Call(Func::Min, vec![num(f64::INFINITY), g])
    } else {
        Expr::Call(Func::Max, vec![num(f64::NEG_INFINITY), g])
    }
}

pub fn mul(a: Expr, b: Expr) -> Expr {
    match (as_num(&a), as_num(&b)) {
        (Some(x), Some(y)) if clean(x, y, x * y) => num(x * y),
        (Some(x), _) | (_, Some(x)) if x == 0.0 => num(0.0),
        (Some(x), _) if x == 1.0 => b,
        (_, Some(y)) if y == 1.0 => a,
        (Some(x), _) if x == -1.0 => neg(b),
        (_, Some(y)) if y == -1.0 => neg(a),
        _ => bin(BinOp::Mul, a, b),
    }
}

pub fn div(a: Expr, b: Expr) -> Expr {
    match (as_num(&a), as_num(&b)) {
        (Some(x), Some(y)) if y != 0.0 && clean(x, y, x / y) => num(x / y),
        (Some(x), _) if x == 0.0 => num(0.0),
        (_, Some(y)) if y == 1.0 => a,
        _ => bin(BinOp::Div, a, b),
    }
}

pub fn neg(a: Expr) -> Expr {
    match a {
        Expr::Num(v) => num(-v),
        Expr::Neg(x) => *x,
        _ => Expr::Neg(Box::new(a)),
    }
}

pub fn pow(a: Expr, b: Expr) -> Expr {
    match as_num(&b) {
        Some(y) if y == 1.0 => a,
        Some(y) if y == 0.0 => num(1.0),
        _ => bin(BinOp::Pow, a, b),
    }
}

fn call(f: Func, args: Vec<Expr>) -> Expr {
    Expr::Call(f, args)
}

fn c1(f: Func, a: &Expr) -> Expr {
    call(f, vec![a.clone()])
}

fn sq(a: &Expr) -> Expr {
    pow(a.clone(), num(2.0))
}

/// 式が虚数単位 i を含むか（`abs` の微分を、実数の速い形にしてよいかの判断に使う）
fn has_i(e: &Expr) -> bool {
    match e {
        Expr::Const(Constant::I) => true,
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => false,
        Expr::Neg(a) => has_i(a),
        Expr::Bin(_, a, b) => has_i(a) || has_i(b),
        Expr::Call(f, args) => matches!(f, Func::Conj | Func::Arg) || args.iter().any(has_i),
        Expr::Tuple(a) | Expr::List(a, ..) => a.iter().any(has_i),
        _ => false,
    }
}

// ---------------------------------------------------------------------------
// 微分
// ---------------------------------------------------------------------------

/// 中心差分の刻み $h = 10^{-5}\max(1, |u|)$
fn step(u: &Expr) -> Expr {
    mul(num(1e-5), call(Func::Max, vec![num(1.0), c1(Func::Abs, u)]))
}

/// 関数 f の、k 番目の引数での偏微分を中心差分で
fn numeric_partial(f: Func, args: &[Expr], k: usize) -> Expr {
    crate::expand::mark_numeric();
    let h = step(&args[k]);
    let shifted = |s: f64| {
        let mut a = args.to_vec();
        a[k] = add(args[k].clone(), mul(num(s), h.clone()));
        call(f, a)
    };
    div(sub(shifted(1.0), shifted(-1.0)), mul(num(2.0), h))
}

/// 引数 1 つの関数の導関数 f'(u)。表に無ければ None
fn derivative1(f: Func, u: &Expr) -> Option<Expr> {
    use Func::*;
    let over_root = |c: f64| div(num(c), c1(Sqrt, &Expr::Const(crate::parser::Constant::Pi)));
    Some(match f {
        Sin => c1(Cos, u),
        Cos => neg(c1(Sin, u)),
        Tan => div(num(1.0), sq(&c1(Cos, u))),
        Sec => mul(c1(Sec, u), c1(Tan, u)),
        Csc => neg(mul(c1(Csc, u), c1(Cot, u))),
        Cot => neg(div(num(1.0), sq(&c1(Sin, u)))),
        Asin => div(num(1.0), c1(Sqrt, &sub(num(1.0), sq(u)))),
        Acos => neg(div(num(1.0), c1(Sqrt, &sub(num(1.0), sq(u))))),
        Atan => div(num(1.0), add(num(1.0), sq(u))),
        Sinh => c1(Cosh, u),
        Cosh => c1(Sinh, u),
        Tanh => div(num(1.0), sq(&c1(Cosh, u))),
        Asinh => div(num(1.0), c1(Sqrt, &add(sq(u), num(1.0)))),
        Acosh => div(num(1.0), mul(c1(Sqrt, &sub(u.clone(), num(1.0))), c1(Sqrt, &add(u.clone(), num(1.0))))),
        Atanh => div(num(1.0), sub(num(1.0), sq(u))),
        Exp => c1(Exp, u),
        Ln => div(num(1.0), u.clone()),
        Log10 => div(num(1.0), mul(u.clone(), num(std::f64::consts::LN_10))),
        Sqrt => div(num(1.0), mul(num(2.0), c1(Sqrt, u))),
        Floor | Ceil | Round | Sign => num(0.0),
        Re | Im | Conj => return None, // 線形なので、呼び出し側で中身の微分に掛ける
        Gamma => mul(c1(Gamma, u), c1(Digamma, u)),
        LogGamma => c1(Digamma, u),
        Digamma => call(Polygamma, vec![num(1.0), u.clone()]),
        // 2/√π は、式のまま（小数にすると、厳密な比べができない）
        Erf => mul(over_root(2.0), c1(Exp, &neg(sq(u)))),
        Erfc => mul(over_root(-2.0), c1(Exp, &neg(sq(u)))),
        Erfi => mul(over_root(2.0), c1(Exp, &sq(u))),
        Dawson => sub(num(1.0), mul(mul(num(2.0), u.clone()), c1(Dawson, u))),
        FresnelS => c1(Sin, &mul(num(std::f64::consts::FRAC_PI_2), sq(u))),
        FresnelC => c1(Cos, &mul(num(std::f64::consts::FRAC_PI_2), sq(u))),
        Ei => div(c1(Exp, u), u.clone()),
        LogInt => div(num(1.0), c1(Ln, u)),
        // Si′(u) = sin u / u（0 で 1。#349）
        SinInt => c1(Sinc, u),
        CosInt => div(c1(Cos, u), u.clone()),
        // Shi′(u) = sinh u / u。0 の近く（|u| < 10⁻⁸）は 1 + u²/6（0/0 にしない。#349）
        SinhInt => call(
            Piece,
            vec![
                num(1.0),
                num(0.0),
                sub(c1(Abs, u), num(1e-8)),
                div(c1(Sinh, u), u.clone()),
                num(0.0),
                num(0.0),
                add(num(1.0), div(sq(u), num(6.0))),
            ],
        ),
        CoshInt => div(c1(Cosh, u), u.clone()),
        AiryAi => c1(AiryAiPrime, u),
        AiryBi => c1(AiryBiPrime, u),
        AiryAiPrime => mul(u.clone(), c1(AiryAi, u)),
        AiryBiPrime => mul(u.clone(), c1(AiryBi, u)),
        _ => return None,
    })
}

/// 関数 f の、k 番目の引数での偏微分（表に無ければ中心差分）
fn partial(f: Func, args: &[Expr], k: usize) -> Expr {
    use Func::*;
    if args.len() == 1 {
        return derivative1(f, &args[0]).unwrap_or_else(|| numeric_partial(f, args, 0));
    }
    let (a, b) = (&args[0], &args[1]);
    let half = |s: f64| div(add(num(1.0), mul(num(s), c1(Sign, &sub(a.clone(), b.clone())))), num(2.0));
    match (f, k, args.len()) {
        // mod(a, b) = a − b ⌊a/b⌋
        (Mod, 0, 2) => num(1.0),
        (Mod, 1, 2) => neg(c1(Floor, &div(a.clone(), b.clone()))),
        // max(a, b) = (a + b + |a − b|)/2
        (Max, 0, 2) => half(1.0),
        (Max, 1, 2) => half(-1.0),
        (Min, 0, 2) => half(-1.0),
        (Min, 1, 2) => half(1.0),
        // ベッセル関数の z での微分（漸化式）。次数 ν での微分は中心差分
        (BesselJ | BesselY, 1, 2) => {
            div(sub(call(f, vec![sub(a.clone(), num(1.0)), b.clone()]), call(f, vec![add(a.clone(), num(1.0)), b.clone()])), num(2.0))
        }
        (BesselI, 1, 2) => {
            div(add(call(f, vec![sub(a.clone(), num(1.0)), b.clone()]), call(f, vec![add(a.clone(), num(1.0)), b.clone()])), num(2.0))
        }
        (BesselK, 1, 2) => neg(div(
            add(call(f, vec![sub(a.clone(), num(1.0)), b.clone()]), call(f, vec![add(a.clone(), num(1.0)), b.clone()])),
            num(2.0),
        )),
        // ヤコビの楕円関数の u での微分。m での微分は中心差分
        (JacobiSN | JacobiCN | JacobiDN, 0, 2) => {
            let of = |g: Func| call(g, vec![a.clone(), b.clone()]);
            match f {
                JacobiSN => mul(of(JacobiCN), of(JacobiDN)),
                JacobiCN => neg(mul(of(JacobiSN), of(JacobiDN))),
                _ => neg(mul(b.clone(), mul(of(JacobiSN), of(JacobiCN)))),
            }
        }
        (Polygamma, 1, 2) => call(Polygamma, vec![add(a.clone(), num(1.0)), b.clone()]),
        _ => numeric_partial(f, args, k),
    }
}

/// `e` を変数 `var` で微分する（`e` は展開の後の、今までの節だけの式）
pub fn diff(e: &Expr, var: &str) -> Result<Expr, String> {
    if !e.uses_var(var) {
        return Ok(match e {
            Expr::Tuple(items) => Expr::Tuple(items.iter().map(|_| num(0.0)).collect()),
            Expr::List(items, from) => Expr::List(items.iter().map(|_| num(0.0)).collect(), from.clone()),
            // 定数の行列は零行列（数の 0 にしない。#348）
            Expr::Matrix { rows, cols, items } => Expr::Matrix { rows: *rows, cols: *cols, items: items.iter().map(|_| num(0.0)).collect() },
            _ => num(0.0),
        });
    }
    Ok(match e {
        Expr::Num(_) | Expr::Const(_) => num(0.0),
        Expr::Var(v) => num(if v == var { 1.0 } else { 0.0 }),
        Expr::Neg(a) => neg(diff(a, var)?),
        Expr::Bin(op, a, b) => {
            let (da, db) = (diff(a, var)?, diff(b, var)?);
            let (a, b) = ((**a).clone(), (**b).clone());
            match op {
                BinOp::Add => add(da, db),
                BinOp::Sub => sub(da, db),
                BinOp::Mul => add(times_jump(&b, da, var), times_jump(&a, db, var)),
                // (a/b)' = (a' b − a b') / b²
                BinOp::Div => div(sub(mul(da, b.clone()), mul(a, db)), sq(&b)),
                BinOp::Pow => {
                    // |u|²ᵏ = u²ᵏ（√(u²) も |u|）: 折れ目は無い。|u| の導関数 sign(u) を通すと、原点で sign(0)² = 0 になる（#205）
                    if let (Some(u), Some(n)) = (abs_base(&a), as_num(&b)) {
                        if n > 0.0 && n % 2.0 == 0.0 {
                            return diff(&pow(u, b), var);
                        }
                    }
                    // 複素数の値の |u|²ᵏ = (ū u)ᵏ も、原点で微分できる: (|u|²ᵏ)' = 2k |u|²ᵏ⁻² Re(ū u')
                    if let (Expr::Call(Func::Abs, v), Some(n)) = (&a, as_num(&b)) {
                        if n > 0.0 && n % 2.0 == 0.0 && v.len() == 1 && has_i(&v[0]) {
                            let turned = c1(Func::Re, &mul(c1(Func::Conj, &v[0]), diff(&v[0], var)?));
                            return Ok(mul(num(n), if n == 2.0 { turned } else { mul(pow(a.clone(), num(n - 2.0)), turned) }));
                        }
                    }
                    if !b.uses_var(var) {
                        // (u^c)' = c u^(c−1) u'
                        mul(mul(b.clone(), pow(a, sub(b, num(1.0)))), da)
                    } else if !a.uses_var(var) {
                        // (c^v)' = c^v ln(c) v'
                        mul(mul(pow(a.clone(), b), c1(Func::Ln, &a)), db)
                    } else {
                        // (u^v)' = u^v (v' ln u + v u'/u)
                        mul(pow(a.clone(), b.clone()), add(mul(db, c1(Func::Ln, &a)), div(mul(b, da), a)))
                    }
                }
            }
        }
        // 描かない点の印 Guard(v, m) は、v だけを微分する
        Expr::Call(Func::Guard, args) if args.len() == 2 => call(Func::Guard, vec![diff(&args[0], var)?, args[1].clone()]),
        // 場合分けは、値だけを微分する（条件はそのまま）
        Expr::Call(Func::Piece, args) => {
            let mut out = args.clone();
            let mut pos = 0;
            while pos + 2 < args.len() {
                let k = as_num(&args[pos]).unwrap_or(0.0) as usize;
                let v = pos + 2 + k;
                if v >= args.len() {
                    break;
                }
                out[v] = diff(&args[v], var)?;
                pos = v + 1;
            }
            // 条件の境目（余裕 = 0）は、枝の導関数がそろわなければ折れ目
            let mut d = call(Func::Piece, out);
            let mut pos = 0;
            while pos + 2 < args.len() {
                let k = as_num(&args[pos]).unwrap_or(0.0) as usize;
                for margin in args.iter().skip(pos + 2).take(k) {
                    if margin.uses_var(var) {
                        d = kink(d, margin.clone());
                    }
                }
                pos += 2 + k + 1;
            }
            d
        }
        // 0・1 だけの演算（文書 32 の BA1）: 式の全体なら差分（[`diff_n_marked`]）。ほかの式の一部では、傾きが無い
        Expr::Call(f, _) if crate::value_logic::is_op(*f) => return Err("∧・∨・⊕・¬ の値は 0・1 の点だけにあるので、ほかの式と混ぜては微分できません（式の全体が ∧・∨・⊕・¬ なら、差分 f(0) ⊕ f(1) になります）".into()),
        Expr::Call(Func::Cantor, a) if a.iter().any(|a| a.uses_var(var)) => {
            return Err("カントール関数は、増える所（長さ 0 の集合）では微分できず、ほかの所では傾き 0 です。導関数を積分しても元に戻りません（増分による積分なら ∫ f dC と書いてください）".into())
        }
        Expr::Call(Func::CondInt, _) => return Err("整数の値の写像は、文字では微分できません".into()),
        Expr::Call(Func::Perm, _) => return Err("置換の値は番号だけで決まるので、番号の文字では微分できません".into()),
        Expr::Call(f, args) => {
            match (f, args.as_slice()) {
                (Func::Re | Func::Im | Func::Conj, [u]) => return Ok(c1(*f, &diff(u, var)?)),
                // |u|' = Re(ū u')/|u|（実数の式なら sign(u) u'）
                (Func::Abs, [u]) => {
                    let du = diff(u, var)?;
                    return Ok(if has_i(u) || has_i(&du) {
                        div(c1(Func::Re, &mul(c1(Func::Conj, u), du)), c1(Func::Abs, u))
                    } else if real_valued(u) {
                        kink(mul(c1(Func::Sign, u), du), u.clone())
                    } else {
                        // 実数から複素数を返しうる式（|√x| など。#344）: Re(ū u′)/|u| = Re(conj(sign u)·u′)（複素数の sign は u/|u|）。
                        // u = 0 で sign(0) = 0 の片側の値になるのは実数の形と同じなので、折れ目の印も付ける
                        kink(c1(Func::Re, &mul(c1(Func::Conj, &c1(Func::Sign, u)), du)), u.clone())
                    });
                }
                // 実数の u なら ln|u| の導関数は u'/u（u < 0 でも同じ）
                (Func::Ln | Func::Log10, [Expr::Call(Func::Abs, v)]) if matches!(v.as_slice(), [u] if real_valued(u) && !has_i(u)) => return diff(&call(*f, v.clone()), var),
                // arg(u)' = Im(u'/u)
                (Func::Arg, [u]) => return Ok(c1(Func::Im, &div(diff(u, var)?, u.clone()))),
                // 区間ごとに定数の中身（#347）: 跳ぶのは中身が跳ぶ所だけ（中身の導関数の印。値は 0）
                (Func::Floor | Func::Ceil | Func::Round | Func::Sign | Func::Heaviside, [u]) if flat(u, var) => return diff(u, var),
                // 段差の上では導関数が無い（round は半整数、sign は 0 で跳ぶ）
                (Func::Floor | Func::Ceil, [u]) => return Ok(jump(num(0.0), off_integer(u))),
                (Func::Round, [u]) => return Ok(jump(num(0.0), off_integer(&sub(u.clone(), num(0.5))))),
                (Func::Sign | Func::Heaviside | Func::Dirac, [u]) => return Ok(jump(num(0.0), u.clone())),
                // n 乗根（#165）: surd(u, n)' = u' / (n surd(u, n)^(n−1))（負の u でも実数。複素数の式では主値の累乗になる）
                (Func::Surd, [u, n]) if !n.uses_var(var) => {
                    let du = diff(u, var)?;
                    return Ok(div(du, mul(n.clone(), pow(e.clone(), sub(n.clone(), num(1.0))))));
                }
                // 分位・経験分布（文書 30 の DF1）: 式のある分布の分位は 1/密度、表から引くものは段か折れ線
                (Func::RandAt, a) if a[1..].iter().any(|a| a.uses_var(var)) && crate::views::spread::is_stair(a) => {
                    return match crate::views::spread::slope_of(a) {
                        Some(slope) => Ok(mul(slope, diff(&a[4], var)?)),
                        None => Err("標本・データの分位や経験分布は、細かく見ると段か折れ線なので微分できません（密度は、⚙ の見せ方「滑らかな密度」で見られます）".into()),
                    };
                }
                (Func::Cbrt, [u]) => return diff(&call(Func::Surd, vec![u.clone(), num(3.0)]), var),
                _ => {}
            }
            let mut total = num(0.0);
            for (k, a) in args.iter().enumerate() {
                if !a.uses_var(var) {
                    continue;
                }
                total = add(total, mul(partial(*f, args, k), diff(a, var)?));
            }
            match (f, args.as_slice()) {
                // min・max は a = b の所で折れる。mod(a, b) は a/b が整数の所で跳ぶ
                (Func::Min | Func::Max, [a, b]) => kink(total, sub(a.clone(), b.clone())),
                (Func::Mod, [a, b]) if flat(&div(a.clone(), b.clone()), var) => total,
                (Func::Mod, [a, b]) => jump(total, off_integer(&div(a.clone(), b.clone()))),
                _ => total,
            }
        }
        Expr::Tuple(items) => Expr::Tuple(items.iter().map(|a| diff(a, var)).collect::<Result<_, _>>()?),
        Expr::List(items, from) => Expr::List(items.iter().map(|a| diff(a, var)).collect::<Result<_, _>>()?, from.clone()),
        // 行列は成分ごと（#348）
        Expr::Matrix { rows, cols, items } => {
            Expr::Matrix { rows: *rows, cols: *cols, items: items.iter().map(|a| diff(a, var)).collect::<Result<_, _>>()? }
        }
        // 式で解けない写像の値 y（g(…, y) = 0 の根。文書 13 の RL9）: 陰関数の微分 y' = −g_x / g_y（g の中の y はこの節）
        Expr::Binder { op, var: y, body, .. } if op == crate::relation::implicit::OP => {
            let put = |d: Expr| d.substitute(&|n: &str| (n == y).then(|| e.clone()));
            neg(div(put(diff(body, var)?), put(diff(body, y)?)))
        }
        // 点ごとに積む積分（#378）
        Expr::Binder { op, var: t, args, body } if op == crate::pointwise::integral::OP => integral_derivative(e, var, t, args, body)?,
        // 端に座標の入る Σ・Π は階段（bg1）
        Expr::Binder { body, .. } if matches!(&**body, Expr::Op { op, .. } if op == crate::pointwise::ranged::OP) => crate::pointwise::ranged::derivative(e, var)?,
        _ => return Err("内部エラー: 展開されていない式は微分できません".into()),
    })
}

/// 点ごとに積む積分 $\int_{a(x)}^{b(x)} f(t, x)\,dt$ の微分（#378）: $f(b, x)\,b' - f(a, x)\,a' + \int_a^b \partial_x f\,dt$。
/// 跳びの位置が `var` で動く中身（$\mathbf 1_{[0,x]}(f(t))$）は $\partial_x f$ が跳びの分を落とすので、この式は使えない。
/// 利用者が書いた微分では中心差分にし（導関数の表に無い関数と同じ）、内部の調べもの（細い山の探しなど）では誤り（導関数なし）にする
fn integral_derivative(e: &Expr, var: &str, t: &str, args: &[Expr], body: &Expr) -> Result<Expr, String> {
    let (lo, hi) = match args {
        [lo, hi] => (lo, hi),
        // 複素数の積分の実部・虚部の組（$\int \operatorname{Re}g + i\int \operatorname{Im}g$）: 組にしてから微分したのと同じになるよう、中身を先に微分する
        [lo, hi, _] if !lo.uses_var(var) && !hi.uses_var(var) => {
            let Expr::Call(part, inner) = body else { return Err("内部エラー: 点ごとに積む積分の形".into()) };
            let before = MARK.replace(false);
            let inner = inner.iter().map(|g| diff(g, var)).collect::<Result<Vec<_>, _>>();
            MARK.set(before);
            return Ok(Expr::Binder { op: crate::pointwise::integral::OP.into(), var: t.to_string(), args: args.to_vec(), body: Box::new(Expr::Call(*part, inner?)) });
        }
        _ => return Err("内部エラー: 点ごとに積む積分の形".into()),
    };
    if jumps_with(body, var, t) {
        if !MARK.get() {
            return Err("跳びの位置が動く積分の導関数は、式になりません".into());
        }
        let x = Expr::Var(var.to_string());
        let h = mul(num(1e-5), call(Func::Max, vec![num(1.0), c1(Func::Abs, &x)]));
        let at = |p: Expr| e.substitute(&|v: &str| (v == var).then(|| p.clone()));
        return Ok(div(sub(at(add(x.clone(), h.clone())), at(sub(x, h.clone()))), mul(num(2.0), h)));
    }
    let end = |b: &Expr| -> Result<Expr, String> {
        if b.infinity_sign().is_some() || !b.uses_var(var) {
            return Ok(num(0.0));
        }
        Ok(mul(body.substitute(&|v: &str| (v == t).then(|| b.clone())), diff(b, var)?))
    };
    let mut out = sub(end(hi)?, end(lo)?);
    if body.uses_var(var) {
        // 中身の折れ目の印は、積分の中では長さ 0 の所なので付けない
        let before = MARK.replace(false);
        let inner = diff(body, var);
        MARK.set(before);
        out = add(out, Expr::Binder { op: crate::pointwise::integral::OP.into(), var: t.to_string(), args: args.to_vec(), body: Box::new(inner?) });
    }
    Ok(out)
}

/// 積分の変数 `t` の跳ぶ関数（床・符号・場合分けなど）で、跳びの位置が `var` で動くものがあるか
fn jumps_with(e: &Expr, var: &str, t: &str) -> bool {
    match e {
        Expr::Neg(a) => jumps_with(a, var, t),
        Expr::Bin(_, a, b) => jumps_with(a, var, t) || jumps_with(b, var, t),
        Expr::Call(f, args) => {
            let moves = |a: &Expr| a.uses_var(var) && a.uses_var(t);
            let own = match f {
                Func::Floor | Func::Ceil | Func::Round | Func::Sign | Func::Heaviside => args.iter().any(moves),
                Func::Mod => args.iter().any(|a| a.uses_var(var)) && args.iter().any(|a| a.uses_var(t)),
                // 条件だけを見る（値は下で調べる）
                Func::Piece => {
                    let mut pos = 0;
                    let mut found = false;
                    while pos + 2 < args.len() {
                        let k = as_num(&args[pos]).unwrap_or(0.0) as usize;
                        found |= args.iter().skip(pos + 2).take(k).any(moves);
                        pos += 3 + k;
                    }
                    found
                }
                _ => false,
            };
            own || args.iter().any(|a| jumps_with(a, var, t))
        }
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => false,
        // 展開の後に残る節（点ごとの極限など）は、跳ばないと言えない
        _ => e.uses_var(var),
    }
}

/// k 回微分する
pub fn diff_n(e: &Expr, var: &str, k: usize) -> Result<Expr, String> {
    let mut out = e.clone();
    for n in 0..k {
        out = diff(&out, var)?;
        // 1 回ごとに何倍にもなる式（分数の 200 階の導関数）は、メモリを使い切る前に止める
        if out.node_count() > 2 * crate::expand::MAX_NODES {
            return Err(format!("微分した式が大きくなりすぎます（{k} 階のうち {} 階まで計算しました）。微分の回数を減らしてください", n + 1));
        }
    }
    Ok(out)
}

/// 利用者が書いた微分（`d/dx`・`f′`）: [`diff_n`] に、導関数が存在しない点の印を付ける（#161）。
/// 印は値を変えないか（折れ目）、段差の上だけ NaN にする。停留点・テイラー展開などの中の微分には付けない
pub fn diff_n_marked(e: &Expr, var: &str, k: usize) -> Result<Expr, String> {
    // ブール関数の微分は、0・1 を入れた値の差（文書 32 の D3。どちらで読んだかを注に書く）
    if k > 0 && crate::value_logic::is_boolean(e) {
        crate::expand::add_note("微分は、0・1 を入れた 2 つの値の ⊕（ブール微分）として");
        return Ok((0..k).fold(e.clone(), |e, _| crate::value_logic::difference(&e, var)));
    }
    let before = MARK.replace(true);
    let out = diff_n(e, var, k);
    MARK.set(before);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eval::Program;
    use crate::parser::parse;
    use num_complex::Complex64 as C;

    fn eval_at(e: &Expr, x: f64) -> C {
        let p = Program::compile(e, &["x"]).unwrap();
        let mut out = [C::new(0.0, 0.0)];
        p.eval_batch(&[&[x]], &mut out);
        out[0]
    }

    /// 記号微分と中心差分（h = 1e-6）を、点 xs で比べる
    fn check(src: &str, xs: &[f64]) {
        let e = parse(src).unwrap();
        let d = diff(&e, "x").unwrap();
        for &x in xs {
            let h = 1e-6 * x.abs().max(1.0);
            let num = (eval_at(&e, x + h) - eval_at(&e, x - h)) / (2.0 * h);
            let sym = eval_at(&d, x);
            let err = (num - sym).norm() / sym.norm().max(1.0);
            assert!(err < 1e-6, "{src} の x = {x}: 記号 {sym}, 差分 {num}");
        }
    }

    #[test]
    fn elementary_functions() {
        let xs = [0.3, 0.7, 1.3, 2.1];
        for f in ["sin", "cos", "tan", "sec", "csc", "cot", "sinh", "cosh", "tanh", "asinh", "exp", "ln", "log", "sqrt", "atan"] {
            check(&format!("{f}(x^2 + 0.5 x)"), &xs);
        }
        for f in ["arcsin", "arccos", "arctanh"] {
            check(&format!("{f}(x/3)"), &xs);
        }
        check("arccosh(x + 1.5)", &xs);
        check("x^3 - 2x + 1/x", &xs);
        check("2^x + x^x + x^(1/3)", &xs);
        check("abs(x - 1) + floor(x) + sign(x - 1)", &[0.3, 0.7, 1.4, 2.1]);
        check("mod(3x, 2) + max(x, 1) + min(x^2, 1)", &[0.3, 0.7, 1.3, 2.1]);
    }

    #[test]
    fn complex_values() {
        let xs = [0.3, 0.7, 1.3];
        check("abs(x + 2i)", &xs);
        check("arg(x + 2i) + Re(exp(i x)) + Im(x^2 i) + conj(x + i x)", &xs);
        check("exp(i x^2)", &xs);
    }

    #[test]
    fn special_functions() {
        let xs = [0.4, 1.2, 2.3];
        for f in ["gamma", "loggamma", "digamma", "erf", "erfc", "erfi", "dawson", "fresnelS", "fresnelC", "Ei", "Si", "Ci", "Shi", "Chi", "airyAi", "airyBi", "airyAiPrime", "airyBiPrime", "zeta", "ellipticK"] {
            check(&format!("{f}(x/2 + 0.3)"), &xs);
        }
        check("li(x + 1.5)", &xs);
        for f in ["besselJ", "besselY", "besselI", "besselK"] {
            check(&format!("{f}(1.5, x + 0.5)"), &xs);
            check(&format!("{f}(x, 2.5)"), &xs);
        }
        check("polygamma(2, x + 0.5)", &xs);
    }

    #[test]
    fn simplification_keeps_size_small() {
        let e = parse("sin(x^2) cos(x)").unwrap();
        let d4 = diff_n(&e, "x", 4).unwrap();
        assert!(d4.node_count() < 3_000, "{}", d4.node_count());
        assert_eq!(diff(&parse("y^2 + 3").unwrap(), "x").unwrap(), num(0.0));
        assert_eq!(diff(&parse("x").unwrap(), "x").unwrap(), num(1.0));
    }
}
