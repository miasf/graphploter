//! 範囲で重ねる・∃・∀（$a \in [a_0, a_1]$）の、動かす文字 a についての最小・最大の式。
//!
//! 等式 $F(\mathbf p, a) = 0$ を重ねた集合は、F が a について連続なら $\min_a F \le 0 \le \max_a F$（中間値の定理）。
//! 不等式 $G \le 0$ は、∃ なら $\min_a G \le 0$、∀ なら $\max_a G \le 0$。
//! - a について 2 次以下の多項式（式の形で分かるとき）: 両端と、区間に収めた頂点の値で正確に。
//!   2 次の係数が座標によるときは、両端と中点の 3 点の放物線（元の式そのもの）で [`SweepMin`] の 2 等分
//! - 2 次以下の多項式を絶対値・max・min・和でつないだ式（$\lvert x\rvert+\lvert a\rvert-1$・$\max(\lvert x-a\rvert,\lvert a\rvert)$）: 両端・片の頂点・
//!   片の入れ替わる点のどれかで最小になるので、その点を式で書いて正確に（[`piecewise`]）
//! - それ以外（3 次以上・三角関数・指数など）: a を等分した点の値と、隣り合う 3 点を通る放物線の区間の中の最小（近似。
//!   式の形では書けないので、1 つの命令 [`SweepMin`] にして点ごとに計算する）

use crate::diff::{diff, div, neg};
use crate::eval::{Params, Program, ProgramSet};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};
use num_complex::Complex64 as C;

/// 区間の最小・最大の式。端の無い区間では、符号だけが下限と同じ（−∞ の所は負の数）
pub(crate) struct Extremum {
    /// 式（変数は元の式から a を除いたもの）
    pub expr: Expr,
    /// 正確か（等分した点での近似でないか）
    pub exact: bool,
}

/// $\min_{a \in [a_0, a_1]} e$ の式（`range` は $a_0 \le a_1$ の区間。±∞ でもよい。`n` は近似のときの等分の数）
pub(crate) fn minimum(e: &Expr, var: &str, range: (f64, f64), n: usize, params: &Params) -> Extremum {
    least(e, var, range, n, params, false)
}

/// [`minimum`] で近似になる式のうち、絶対値・max・min の折れ目があるもの（$\lvert x\rvert+\lvert a\rvert-1$）も正確に（[`piecewise`]）。
/// 式は長くなるので、集合の中の ∃・∀（画素ごとに描く式になる）は、今までどおり [`minimum`]
pub(crate) fn sharp_minimum(e: &Expr, var: &str, range: (f64, f64), n: usize, params: &Params) -> Extremum {
    let m = least(e, var, range, n, params, false);
    if m.exact { m } else { least(e, var, range, n, params, true) }
}

fn least(e: &Expr, var: &str, range: (f64, f64), n: usize, params: &Params, sharp: bool) -> Extremum {
    if !e.uses_var(var) {
        return Extremum { expr: e.clone(), exact: true };
    }
    // min は min どうしに分けられる（∃ の中身の「または」）
    if let Expr::Call(Func::Min, args) = e {
        if let [x, y] = args.as_slice() {
            let (x, y) = (least(x, var, range, n, params, sharp), least(y, var, range, n, params, sharp));
            return Extremum { expr: min2(x.expr, y.expr), exact: x.exact && y.exact };
        }
    }
    // max の中の a を含まない項は外へ出せる: $\min_a \max(c, h) = \max(c, \min_a h)$（∃ の中身の「かつ」の、a を含まない条件。文書 13 の RL3）
    if matches!(e, Expr::Call(Func::Max, _)) {
        let mut leaves = Vec::new();
        max_leaves(e, &mut leaves);
        let (with, free): (Vec<&Expr>, Vec<&Expr>) = leaves.into_iter().partition(|x| x.uses_var(var));
        if !free.is_empty() {
            let inner = with.into_iter().cloned().reduce(max2).unwrap_or(Expr::Num(f64::NEG_INFINITY));
            let m = least(&inner, var, range, n, params, sharp);
            let outer = free.into_iter().cloned().reduce(max2).unwrap_or(Expr::Num(f64::NEG_INFINITY));
            return Extremum { expr: max2(outer, m.expr), exact: m.exact };
        }
    }
    let open = range.0.is_infinite() || range.1.is_infinite();
    if let Some(expr) = if open { open_polynomial(e, var, range, params) } else { polynomial(e, var, range, params) } {
        return Extremum { expr, exact: true };
    }
    // a が偶数乗でしか出てこなければ、u = a² の式として（4 次のトーラスの式も u の 2 次で正確になる）
    if let Some((f, to)) = squares(e, var, range) {
        if degree(&f, SQUARE).is_some() {
            return least(&f, SQUARE, to, n, params, sharp);
        }
    }
    if let Some(expr) = if sharp { piecewise(e, var, (range.0.max(-FAR), range.1.min(FAR)), params) } else { None } {
        return Extremum { expr, exact: true };
    }
    if open {
        return compact(e, var, range, n);
    }
    Extremum { expr: sampled(e, var, range, n, false), exact: false }
}

/// 端の無い範囲で、折れ目のある式の「無限に遠い所」の代わりにする値（折れ目・頂点の値はそのまま使うので、効くのは遠くでの符号だけ）
const FAR: f64 = 1e6;
/// $u = a^2$ の名前（入力では書けない）
const SQUARE: &str = "#u";

/// e の中の a が偶数乗だけなら、u = a² の式と u の範囲
fn squares(e: &Expr, var: &str, (lo, hi): (f64, f64)) -> Option<(Expr, (f64, f64))> {
    let is = |x: &Expr| matches!(x, Expr::Var(n) if n == var);
    let f = e.rewrite(&|x| match x {
        Expr::Bin(BinOp::Pow, b, p) if is(b) => match **p {
            Expr::Num(k) if k == 2.0 => Some(Expr::Var(SQUARE.into())),
            Expr::Num(k) if k > 0.0 && k % 2.0 == 0.0 => Some(Expr::Bin(BinOp::Pow, Box::new(Expr::Var(SQUARE.into())), Box::new(Expr::Num(k / 2.0)))),
            _ => None,
        },
        Expr::Bin(BinOp::Mul, a, b) if is(a) && is(b) => Some(Expr::Var(SQUARE.into())),
        _ => None,
    });
    if f.uses_var(var) {
        return None;
    }
    let (a, b) = (lo * lo, hi * hi);
    let least = if lo <= 0.0 && hi >= 0.0 { 0.0 } else { a.min(b) };
    Some((f, (least, a.max(b))))
}

/// 端の無い範囲（$a\in\mathbb R$・$a\ge a_0$・$a\le a_1$）での、2 次以下の式 $e = k a^2 + b a + c$ の下限。値が要るのは符号だけなので、
/// 下限が $-\infty$ の所では負の数を返す。
/// - k が正の定数: 頂点を範囲に収めた値（そのまま最小）。負の定数: いつも −∞
/// - k が座標による: $\inf\le0$ となるのは、$k<0$、有限の端の値が 0 以下、または頂点が範囲の中で $4kc-b^2\le0$ のとき
///   （k = 0 では $-b^2\le0$ で、1 次の式の「b ≠ 0 なら −∞」と合う）
fn open_polynomial(e: &Expr, var: &str, (lo, hi): (f64, f64), params: &Params) -> Option<Expr> {
    let deg = degree(e, var)?;
    let num = |v: f64| Expr::Num(v);
    let bin = |op, x: Expr, y: Expr| Expr::Bin(op, Box::new(x), Box::new(y));
    let at = |t: &Expr| e.substitute(&|name| (name == var).then(|| t.clone()));
    let zero = |x: &Expr| x.substitute(&|name| (name == var).then_some(num(0.0)));
    let slope = diff(e, var).ok()?;
    let b = zero(&slope);
    let ends = [lo, hi].into_iter().filter(|v| v.is_finite()).map(|v| at(&num(v)));
    if deg <= 1 {
        // 遠い端での符号は傾きで決まる
        let far = [(hi, b.clone()), (lo, neg(b.clone()))].into_iter().filter(|(v, _)| v.is_infinite()).map(|(_, s)| s);
        return match constant(&b, params) {
            Some(k) if k > 0.0 && lo.is_finite() || k < 0.0 && hi.is_finite() => ends.reduce(min2),
            Some(k) if k != 0.0 => Some(num(-1.0)),
            _ => ends.chain(far).reduce(min2),
        };
    }
    // 2k
    let curv = zero(&diff(&slope, var).ok()?);
    match constant(&curv, params) {
        Some(k) if k > 0.0 => {
            let t = div(neg(b), num(k));
            let t = if lo.is_finite() { max2(num(lo), t) } else if hi.is_finite() { min2(num(hi), t) } else { t };
            Some(at(&t))
        }
        Some(k) if k < 0.0 => Some(num(-1.0)),
        _ => {
            // 4kc − b²
            let disc = bin(BinOp::Sub, bin(BinOp::Mul, bin(BinOp::Mul, num(2.0), curv.clone()), zero(e)), bin(BinOp::Pow, b.clone(), num(2.0)));
            // 頂点が範囲の中: 有限の端での傾きの符号
            let inner = [(lo, 1.0), (hi, -1.0)].into_iter().filter(|(v, _)| v.is_finite()).fold(disc, |d, (v, s)| {
                let slope = bin(BinOp::Add, b.clone(), bin(BinOp::Mul, curv.clone(), num(v)));
                max2(d, if s > 0.0 { slope } else { neg(slope) })
            });
            Some(ends.fold(min2(inner, curv), min2))
        }
    }
}

/// 端の無い範囲での、多項式でない式の近似: $a = 4s/(1-s^2)$（片側だけなら $a_0 \pm 4s/(1-s)$）で有限の範囲に写して、等分した点で
fn compact(e: &Expr, var: &str, (lo, hi): (f64, f64), n: usize) -> Extremum {
    const END: f64 = 0.99;
    let num = |v: f64| Box::new(Expr::Num(v));
    let s = || Box::new(Expr::Var(var.to_string()));
    let bin = |op, x, y| Expr::Bin(op, x, y);
    let one_less = |x| Box::new(bin(BinOp::Sub, num(1.0), x));
    let top = |k: f64| Box::new(bin(BinOp::Mul, num(k), s()));
    let (to, range) = if lo.is_finite() || hi.is_finite() {
        let (from, k) = if lo.is_finite() { (lo, 4.0) } else { (hi, -4.0) };
        (bin(BinOp::Add, num(from), Box::new(bin(BinOp::Div, top(k), one_less(s())))), (0.0, END))
    } else {
        (bin(BinOp::Div, top(4.0), one_less(Box::new(bin(BinOp::Pow, s(), num(2.0))))), (-END, END))
    };
    let f = e.substitute(&|name| (name == var).then(|| to.clone()));
    Extremum { expr: sampled(&f, var, range, n.max(96), false), exact: false }
}

/// $\max_{a \in [a_0, a_1]} e = -\min_a (-e)$（[`minimum`]）
#[cfg(test)]
pub(crate) fn maximum(e: &Expr, var: &str, range: (f64, f64), n: usize, params: &Params) -> Extremum {
    let m = minimum(&negate(e), var, range, n, params);
    Extremum { expr: negate(&m.expr), exact: m.exact }
}

/// [`sharp_minimum`] の最大
pub(crate) fn sharp_maximum(e: &Expr, var: &str, range: (f64, f64), n: usize, params: &Params) -> Extremum {
    let m = sharp_minimum(&negate(e), var, range, n, params);
    Extremum { expr: negate(&m.expr), exact: m.exact }
}

/// −e。min・max の中へ入れる（max の「かつ」を min に分けられるように）
fn negate(e: &Expr) -> Expr {
    match e {
        Expr::Call(Func::Min, args) if args.len() == 2 => Expr::Call(Func::Max, args.iter().map(negate).collect()),
        Expr::Call(Func::Max, args) if args.len() == 2 => Expr::Call(Func::Min, args.iter().map(negate).collect()),
        _ => neg(e.clone()),
    }
}

/// min(x, y)。[`Func::Min`] は y が NaN なら x を返す
fn min2(x: Expr, y: Expr) -> Expr {
    Expr::Call(Func::Min, vec![x, y])
}

fn max2(x: Expr, y: Expr) -> Expr {
    Expr::Call(Func::Max, vec![x, y])
}

/// 入れ子の max（2 つの引数）を平らにした項の並び
fn max_leaves<'a>(e: &'a Expr, out: &mut Vec<&'a Expr>) {
    match e {
        Expr::Call(Func::Max, args) if args.len() == 2 => args.iter().for_each(|a| max_leaves(a, out)),
        _ => out.push(e),
    }
}

/// t を [lo, hi] に収める。t が NaN（0/0）なら hi
fn clamp(t: Expr, lo: f64, hi: f64) -> Expr {
    max2(Expr::Num(lo), min2(Expr::Num(hi), t))
}

/// e の v についての次数（2 以下の多項式と式の形で分かるときだけ）。
/// 標本での一致だけでは、周期関数や高次の式を誤って 2 次と判断しかねない
pub(crate) fn degree(e: &Expr, v: &str) -> Option<u8> {
    if !e.uses_var(v) {
        return Some(0);
    }
    let n = match e {
        Expr::Var(_) => 1,
        Expr::Neg(x) => degree(x, v)?,
        Expr::Bin(BinOp::Add | BinOp::Sub, x, y) => degree(x, v)?.max(degree(y, v)?),
        Expr::Bin(BinOp::Mul, x, y) => degree(x, v)? + degree(y, v)?,
        Expr::Bin(BinOp::Div, x, y) if !y.uses_var(v) => degree(x, v)?,
        Expr::Bin(BinOp::Pow, x, y) if matches!(**y, Expr::Num(2.0)) => 2 * degree(x, v)?,
        _ => return None,
    };
    (n <= 2).then_some(n)
}

/// 座標を含まない式の値（含めば None）
pub(crate) fn constant(e: &Expr, params: &Params) -> Option<f64> {
    let p = Program::compile_with(e, &[], params).ok()?;
    let mut value = [C::default()];
    p.eval_batch(&[], &mut value);
    let k = crate::eval::as_real(value[0]);
    k.is_finite().then_some(k)
}

/// e が a について 2 次以下なら、区間の最小の正確な式。
/// $e = k a^2 + b a + c$ の最小は、両端と頂点 $t^* = \operatorname{clamp}(-b / 2k, a_0, a_1)$ の値の最小
/// （k の符号・k = 0 の所によらない。k = 0 で $-b/0 = \pm\infty$ は端に収まり、0/0 は [`clamp`] が端にする）。
/// 係数が定数なら、要る値だけにする（1 次は端の片方、下に凸の 2 次は頂点だけ、上に凸の 2 次は端の 2 つ）
fn polynomial(e: &Expr, var: &str, (lo, hi): (f64, f64), params: &Params) -> Option<Expr> {
    let n = degree(e, var)?;
    let at = |t: &Expr| e.substitute(&|name| (name == var).then(|| t.clone()));
    let (left, right) = (at(&Expr::Num(lo)), at(&Expr::Num(hi)));
    let ends = || min2(left.clone(), right.clone());
    let slope = diff(e, var).ok()?;
    if n <= 1 {
        return Some(match constant(&slope, params) {
            Some(k) if k > 0.0 => left,
            Some(k) if k < 0.0 => right,
            _ => ends(),
        });
    }
    let zero = |x: &Expr| x.substitute(&|name| (name == var).then_some(Expr::Num(0.0)));
    // 2 階微分 2k（a を含まない）と、a = 0 での傾き b
    let curv = zero(&diff(&slope, var).ok()?);
    Some(match constant(&curv, params) {
        Some(k) if k > 0.0 => at(&clamp(div(neg(zero(&slope)), curv), lo, hi)),
        Some(_) => ends(),
        // 2 次の係数が座標による: 両端と中点を通る放物線は元の式そのものなので、[`SweepMin`] の 2 等分で正確。
        // 頂点 $-b/2k$ を式で書くと、k が 0 をまたぐ箱で区間演算が分からなくなり、ブロックを飛ばせない
        None => sampled(e, var, (lo, hi), 2, true),
    })
}

/// 絶対値・max・min で 2 次以下の多項式をつないだ式の片の数、候補の点の数、できる式の節の数の上限（超えたら等分した点での近似）
const MAX_PIECES: usize = 16;
const MAX_STOPS: usize = 24;
const MAX_NODES: usize = 6000;

/// 節の数
fn nodes(e: &Expr) -> usize {
    let n = std::cell::Cell::new(0);
    let _ = e.rewrite(&|_| {
        n.set(n.get() + 1);
        None
    });
    n.get()
}

/// 虚数の入る式か（絶対値が ± に分かれない）
fn imaginary(e: &Expr, params: &Params) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        let hit = match x {
            Expr::Const(crate::parser::Constant::I) => true,
            Expr::Var(n) => params.get(n).is_some_and(|v| v.im != 0.0),
            _ => false,
        };
        found.set(found.get() || hit);
        None
    });
    found.get()
}

/// e が a のどの区間でも、返す多項式（a について 2 次以下）のどれかに等しいときの、その多項式の並び。
/// 入れ替わるのは `breaks` の式が 0 になる a だけ。この形でなければ None
fn pieces(e: &Expr, var: &str, params: &Params, breaks: &mut Vec<Expr>) -> Option<Vec<Expr>> {
    if degree(e, var).is_some() {
        return Some(vec![e.clone()]);
    }
    let mut out: Vec<Expr> = Vec::new();
    let mut add = |x: Expr| {
        if !out.contains(&x) {
            out.push(x);
        }
    };
    match e {
        Expr::Neg(x) => pieces(x, var, params, breaks)?.into_iter().for_each(|p| add(neg(p))),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub | BinOp::Mul), x, y) => {
            let (xs, ys) = (pieces(x, var, params, breaks)?, pieces(y, var, params, breaks)?);
            if xs.len() * ys.len() > MAX_PIECES {
                return None;
            }
            for p in &xs {
                for q in &ys {
                    add(Expr::Bin(*op, Box::new(p.clone()), Box::new(q.clone())));
                }
            }
        }
        Expr::Bin(BinOp::Div, x, y) if !y.uses_var(var) => pieces(x, var, params, breaks)?.into_iter().for_each(|p| add(div(p, (**y).clone()))),
        Expr::Bin(BinOp::Pow, x, y) if matches!(**y, Expr::Num(2.0)) => {
            pieces(x, var, params, breaks)?.into_iter().for_each(|p| add(Expr::Bin(BinOp::Pow, Box::new(p), y.clone())))
        }
        Expr::Call(Func::Abs, args) if args.len() == 1 && !imaginary(&args[0], params) => {
            let ps = pieces(&args[0], var, params, breaks)?;
            breaks.extend(ps.iter().filter(|p| p.uses_var(var)).cloned());
            ps.iter().for_each(|p| add(neg(p.clone())));
            ps.into_iter().for_each(add);
        }
        // 値の無い所を外にする min(+∞, g)（[`crate::diff::nan_outside`]）は、g のまま
        Expr::Call(Func::Min | Func::Max, args) if args.len() == 2 => {
            let real: Vec<&Expr> = args.iter().filter(|a| !matches!(a, Expr::Num(v) if v.is_infinite())).collect();
            let each = real.iter().map(|a| pieces(a, var, params, breaks)).collect::<Option<Vec<_>>>()?;
            if let [xs, ys] = each.as_slice() {
                for p in xs {
                    for q in ys {
                        let d = crate::diff::sub(p.clone(), q.clone());
                        if d.uses_var(var) {
                            breaks.push(d);
                        }
                    }
                }
            }
            each.into_iter().flatten().for_each(add);
        }
        _ => return None,
    }
    (out.len() <= MAX_PIECES && breaks.len() <= MAX_STOPS && out.iter().all(|p| degree(p, var).is_some())).then_some(out)
}

/// 2 次以下の多項式を絶対値・max・min・和でつないだ式の、区間の最小の正確な式。最小になるのは、両端・片の頂点・片の入れ替わる点のどれかなので、
/// その全部での e の値の最小（区間に収めた余分な点が混ざっても、最小より小さくはならない）
fn piecewise(e: &Expr, var: &str, (lo, hi): (f64, f64), params: &Params) -> Option<Expr> {
    let mut breaks = Vec::new();
    let ps = pieces(e, var, params, &mut breaks)?;
    let zero = |x: &Expr| x.substitute(&|name| (name == var).then_some(Expr::Num(0.0)));
    // (a² の係数の 2 倍, a = 0 での傾き, a = 0 での値)
    let parts = |p: &Expr| -> Option<(Expr, Expr, Expr)> {
        let slope = diff(p, var).ok()?;
        Some((if degree(p, var)? == 2 { zero(&diff(&slope, var).ok()?) } else { Expr::Num(0.0) }, zero(&slope), zero(p)))
    };
    let none = |x: &Expr| constant(x, params) == Some(0.0);
    let mut stops = vec![Expr::Num(lo), Expr::Num(hi)];
    let mut seen: Vec<Expr> = Vec::new();
    // 点の数はスライダーの値で変えない（画素ごとに描く式の形が変わると、動かすたびに組み立て直しになる）。
    // 値の無い点（0 で割る・判別式が負）は、[`clamp`] と同じく大きい端に
    let mut stop = |t: Expr| {
        if seen.contains(&t) {
            return;
        }
        let mut names = Vec::new();
        t.collect_vars(&mut names);
        stops.push(match constant(&t, params) {
            Some(v) if names.is_empty() => Expr::Num(v.clamp(lo, hi)),
            None if names.is_empty() => Expr::Num(hi),
            _ => clamp(t.clone(), lo, hi),
        });
        seen.push(t);
    };
    for p in &ps {
        let (curv, slope, _) = parts(p)?;
        if !none(&curv) {
            stop(div(neg(slope), curv));
        }
    }
    for b in &breaks {
        let (curv, slope, c) = parts(b)?;
        // 2 次の係数が 0 になりうるときも、1 次の解を候補に入れる
        if constant(&curv, params).is_none_or(|k| k == 0.0) && !none(&slope) {
            stop(div(neg(c.clone()), slope.clone()));
        }
        if !none(&curv) {
            let square = Expr::Bin(BinOp::Pow, Box::new(slope.clone()), Box::new(Expr::Num(2.0)));
            let root = Expr::Call(Func::Sqrt, vec![crate::diff::sub(square, crate::diff::mul(crate::diff::mul(Expr::Num(2.0), curv.clone()), c))]);
            stop(div(crate::diff::sub(root.clone(), slope.clone()), curv.clone()));
            stop(div(neg(Expr::Bin(BinOp::Add, Box::new(slope), Box::new(root))), curv));
        }
    }
    if stops.len() > MAX_STOPS || stops.iter().map(|t| nodes(t) * 2 + nodes(e)).sum::<usize>() > MAX_NODES {
        return None;
    }
    stops.into_iter().map(|t| e.substitute(&|name| (name == var).then(|| t.clone()))).reduce(min2)
}

/// 等分した点での最小の節の名前。[`sampled`] が作る `@#sweep_min(a, lo, hi, n, 正確か) F` を、命令列（[`crate::eval`]）が 1 つの命令 [`SweepMin`] にする
pub(crate) const OP: &str = "#sweep_min";
/// [`OP`] の節の 4 つ目の引数がこれなら、最小でなく「F ≤ 0 になる a のうち、いちばん大きいもの」（無ければ値なし。文書 32 の BA1）
pub(crate) const LAST: f64 = 2.0;

/// a を `n` 等分した点で $\min_a e$ を求める節（[`SweepMin`]。式の形では書けないので、命令列が点ごとに計算する）。
/// `exact` は、e が a について 2 次以下で `n` = 2（放物線が元の式そのもの）のとき
fn sampled(e: &Expr, var: &str, (lo, hi): (f64, f64), n: usize, exact: bool) -> Expr {
    let args = vec![Expr::Num(lo), Expr::Num(hi), Expr::Num(n.max(1) as f64), Expr::Num(exact as u8 as f64)];
    Expr::Binder { op: OP.into(), var: var.into(), args, body: Box::new(e.clone()) }
}

/// 点ごとに、a を [lo, hi] で `n` 等分した点の値 $f_k = F(\mathbf p, a_k)$ と、隣り合う 3 点を通る放物線の区間の中の最小から
/// $\min_a F(\mathbf p, a)$ を求める命令（誤差は刻み h の 3 乗ほど。等分した点だけなら 2 乗）。
/// - 値の無い点（NaN・±∞）は飛ばす（今までの範囲で重ねる道と同じ）。全部無ければ NaN
/// - 放物線の頂点は、F が a について滑らか（折れ目・段差の関数を含まない。[`smooth_in`]）で、2 階微分を式にできるときだけ使う
///   （頂点は本当の最小より少し下に出ることがあり、区間演算の下限をその分（[`SweepMin::interval`]）下げるのに 2 階微分の上限が要る）
/// - 区間演算は [`SweepMin::interval`]
#[derive(Debug)]
pub struct SweepMin {
    /// F（変数は使う座標と、最後に a）
    body: Program,
    /// 等分点ごとに a を数にした F（変数は使う座標。a だけの部分式（sin a など）は畳み込まれて、点ごとには計算しない）
    slices: Vec<Program>,
    lo: f64,
    hi: f64,
    n: usize,
    /// F が a について 2 次以下で `n` = 2（値が正確な最小。区間演算で、放物線の頂点も使える）
    exact: bool,
    /// 放物線の頂点を使うか
    dips: bool,
    /// $\partial^2 F / \partial a^2$（変数は [`SweepMin::body`] と同じ）。頂点を使う近似のときだけ
    curv: Option<Program>,
    /// 最小でなく、F ≤ 0 になるいちばん大きい a を求める（[`LAST`]）
    last: bool,
    /// `last` のとき: a によらない重い部分と残り（[`Program::split_early`]）・等分点ごとの F を 1 つにまとめたもの
    early: Option<(ProgramSet, Program, ProgramSet)>,
}

/// 区間演算で a の区間を分ける細かさ（等分の数 n がこれより小さいとき。下限を確かめるときだけ）
const SPLIT: usize = 16;

impl SweepMin {
    /// 中身 `body` を、座標 `coords`（この順の列で計算する）と動かす文字 `var` の式としてコンパイルする
    pub(crate) fn compile(body: &Expr, coords: &[&str], var: &str, params: &Params, (lo, hi): (f64, f64), n: usize, exact: bool) -> Result<SweepMin, String> {
        let n = n.max(1);
        let mut vars = coords.to_vec();
        vars.push(var);
        let generic = Program::compile_with(body, &vars, params)?;
        let slices = (0..=n)
            .map(|k| {
                let a = Expr::Num(point(lo, hi, n, k));
                Program::compile_with(&body.substitute(&|name| (name == var).then(|| a.clone())), coords, params)
            })
            .collect::<Result<_, _>>()?;
        let curv = if exact || !smooth_in(body, var) {
            None
        } else {
            crate::diff::diff_n(body, var, 2).ok().and_then(|d| Program::compile_with(&d, &vars, params).ok())
        };
        let dips = exact || curv.is_some();
        Ok(SweepMin { body: generic, slices, lo, hi, n, exact, dips, curv, last: false, early: None })
    }

    /// F ≤ 0 になるいちばん大きい a を求める命令にする
    pub(crate) fn with_last(self, last: bool) -> SweepMin {
        // a によらない根・べき（a の範囲を決める式など）を、a を動かすたびに計算し直さない
        let early = if last { self.body.split_early(self.body.vars().len() - 1).map(|(first, rest)| (first, rest, ProgramSet::new(&self.slices))) } else { None };
        SweepMin { last, early, ..self }
    }

    /// 等分点で F ≤ 0 のいちばん大きい所を見つけ、次の等分点（F > 0）との間を二分法で詰める
    fn eval_last(&self, cols: &[&[f64]], dst: &mut [f64]) {
        let len = dst.len();
        let mut cur = vec![0.0; len];
        let mut found: Vec<Option<usize>> = vec![None; len];
        let blank: Vec<f64> = Vec::new();
        let known = self.early.as_ref().and_then(|(first, rest, slices)| {
            let with: Vec<&[f64]> = cols.iter().copied().chain([blank.as_slice()]).collect();
            Some((crate::eval::early::columns(first, &with, len)?, rest, slices))
        });
        if let Some((_, _, slices)) = &known {
            let mut values = Vec::new();
            slices.eval_points(cols, len, &mut values);
            for (found, values) in found.iter_mut().zip(values.chunks_exact(slices.len())) {
                *found = values.iter().rposition(|v| *v <= 0.0);
            }
        } else {
            for (k, slice) in self.slices.iter().enumerate() {
                slice.eval_batch_real(cols, &mut cur);
                for p in 0..len {
                    if cur[p] <= 0.0 {
                        found[p] = Some(k);
                    }
                }
            }
        }
        let mut good: Vec<f64> = found.iter().map(|k| k.map_or(f64::NAN, |k| self.at(k))).collect();
        let mut bad: Vec<f64> = found.iter().map(|k| k.map_or(f64::NAN, |k| self.at((k + 1).min(self.n)))).collect();
        for _ in 0..50 {
            let mid: Vec<f64> = good.iter().zip(&bad).map(|(a, b)| 0.5 * (a + b)).collect();
            let mut inputs = cols.to_vec();
            inputs.push(&mid);
            match &known {
                Some((first, rest, _)) => {
                    inputs.extend(first.iter().map(Vec::as_slice));
                    rest.eval_batch_real(&inputs, &mut cur);
                }
                None => self.body.eval_batch_real(&inputs, &mut cur),
            }
            for p in 0..len {
                if cur[p] <= 0.0 {
                    good[p] = mid[p];
                } else {
                    bad[p] = mid[p];
                }
            }
        }
        dst.copy_from_slice(&good);
    }

    /// 中身で使ったパラメータ
    pub(crate) fn used_params(&self) -> &[String] {
        self.body.used_params()
    }

    /// k 番目の等分点
    fn at(&self, k: usize) -> f64 {
        point(self.lo, self.hi, self.n, k)
    }

    /// `cols` は座標の列（[`SweepMin::body`] の a 以外の変数の順）。結果は `dst`（同じ長さ）
    pub(crate) fn eval(&self, cols: &[&[f64]], dst: &mut [f64]) {
        if self.last {
            return self.eval_last(cols, dst);
        }
        let len = dst.len();
        // 続いた 5 つの等分点の値。真ん中の 3 点の放物線を、両隣も見て使う（最後に値の無い 1 列を足して、終わりの 3 点も見る）
        let mut rows: [Vec<f64>; 5] = std::array::from_fn(|_| vec![f64::NAN; len]);
        dst.fill(f64::NAN);
        let after = self.dips.then_some(None);
        for slice in self.slices.iter().map(Some).chain(after) {
            rows.rotate_left(1);
            match slice {
                Some(s) => s.eval_batch_real(cols, &mut rows[4]),
                None => rows[4].fill(f64::NAN),
            }
            for p in 0..len {
                let v = rows[4][p];
                // dst が NaN（まだ値が無い）なら v
                if v.is_finite() && !(dst[p] <= v) {
                    dst[p] = v;
                }
                if self.dips {
                    let d = dip(rows[0][p], [rows[1][p], rows[2][p], rows[3][p]], rows[4][p]);
                    if d < dst[p] {
                        dst[p] = d;
                    }
                }
            }
        }
    }

    /// 1 点での値
    pub(crate) fn eval_one(&self, coords: &[f64]) -> f64 {
        let cols: Vec<[f64; 1]> = coords.iter().map(|&c| [c]).collect();
        let refs: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
        let mut out = [0.0];
        self.eval(&refs, &mut out);
        out[0]
    }

    /// 箱の中心 `center` で F を最小にする a の候補（等分点の最小。正確な 2 次なら放物線の頂点も）。
    /// どの候補 $a^*$ でも、箱の中の点 p で（求める最小）$\le F(p, a^*)$
    fn argmin(&self, center: &[f64]) -> Vec<f64> {
        let n = self.n;
        let cols: Vec<Vec<f64>> = center.iter().map(|&c| vec![c; n + 1]).collect();
        let a: Vec<f64> = (0..=n).map(|k| self.at(k)).collect();
        let mut inputs: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
        inputs.push(&a);
        let mut f = vec![0.0; n + 1];
        self.body.eval_batch_real(&inputs, &mut f);
        let mut out: Vec<f64> = (0..=n).filter(|&k| f[k].is_finite()).min_by(|&i, &j| f[i].total_cmp(&f[j])).map(|k| a[k]).into_iter().collect();
        if self.exact {
            let h = (self.hi - self.lo) / n as f64;
            for k in 1..n {
                let (c, d) = (f[k - 1] - 2.0 * f[k] + f[k + 1], f[k + 1] - f[k - 1]);
                if c > 0.0 && d.abs() < 2.0 * c {
                    out.push(a[k] - h * d / (2.0 * c));
                }
            }
        }
        out
    }

    /// 座標の箱の上での値の範囲（$\min_a F$ がこの中に入る）。分からなければ None。
    /// 0 を含むかどうか（ブロック・箱を飛ばせるか）が決まる所までだけ狭める:
    /// - まず $F(\text{箱} \times [lo, hi])$。0 を含まなければこれ
    /// - 上限: 箱の中心で最小になる a（[`SweepMin::argmin`]）での $F(\text{箱}, a^*)$ の上限。
    ///   箱が小さくなれば縮むので、領域の内側の深い所の箱を「0 を含まない」と飛ばせる
    ///   （区間全体の上限だけでは、通過した所の全部が 0 を含むことになり、細かい図形探しが全体を調べてしまう）
    /// - 下限: a の区間を半分ずつに分け、下限が 0 以下の所だけさらに分ける（幅が max(n, [`SPLIT`]) 等分の 1 つになるまで）。
    ///   全部の小区間で下限が正なら、その最小
    /// - 放物線の頂点は本当の最小より下に出ることがある（3 点の 2 階差分を c として、頂点の値 $\ge f_1 - c/2$、
    ///   $c = h^2 \partial^2 F / \partial a^2(\xi) \le h^2 K$）ので、下限は $K h^2 / 2$ 下げる（K は 2 階微分の上限。0 以上）
    pub(crate) fn interval(&self, boxes: &[crate::interval::Interval]) -> Option<crate::interval::Interval> {
        use crate::interval::{Interval, Range};
        if self.last {
            return None;
        }
        let (lo, hi) = (self.lo, self.hi);
        let mut all = boxes.to_vec();
        all.push(Interval::new(lo, hi));
        let last = all.len() - 1;
        let margin = match &self.curv {
            Some(c) => match c.eval_interval(&all) {
                Range::Known(k) => {
                    let h = (hi - lo) / self.n as f64;
                    k.hi.max(0.0) * h * h / 2.0
                }
                Range::Unknown => return None,
            },
            None => 0.0,
        };
        let mut range = |a0: f64, a1: f64| {
            all[last] = Interval::new(a0, a1);
            match self.body.eval_interval(&all) {
                Range::Known(i) => Some(Interval::new(i.lo - margin, i.hi)),
                Range::Unknown => None,
            }
        };
        let whole = range(lo, hi)?;
        if whole.lo > 0.0 || whole.hi < 0.0 {
            return Some(whole);
        }
        let center: Vec<f64> = boxes.iter().map(|b| 0.5 * (b.lo + b.hi)).collect();
        let near = self.argmin(&center);
        let mut high = whole.hi;
        for &a in &near {
            if let Some(i) = range(a, a) {
                high = high.min(i.hi);
            }
        }
        let loose = Interval::new(whole.lo, high);
        if high < 0.0 {
            return Some(loose);
        }
        let m = self.n.max(SPLIT);
        let x = |j: usize| if j == m { hi } else { lo + (hi - lo) * j as f64 / m as f64 };
        // 中心で最小の a を含む側から調べる（0 を含めば早く終わる）
        let target = near.first().map_or(0, |&a| ((a - lo) / (hi - lo) * m as f64).floor().clamp(0.0, (m - 1) as f64) as usize);
        let mut low = f64::INFINITY;
        let mut stack = vec![(0, m / 2), (m / 2, m)];
        if target < m / 2 {
            stack.swap(0, 1);
        }
        while let Some((j0, j1)) = stack.pop() {
            let Some(i) = range(x(j0), x(j1)) else {
                return Some(loose);
            };
            if i.lo > 0.0 {
                low = low.min(i.lo);
                continue;
            }
            if j1 - j0 <= 1 {
                return Some(loose);
            }
            let mid = (j0 + j1) / 2;
            if target < mid {
                stack.push((mid, j1));
                stack.push((j0, mid));
            } else {
                stack.push((j0, mid));
                stack.push((mid, j1));
            }
        }
        Some(Interval::new(low.min(high), high))
    }

    /// 飾り付きの区間演算: 値の範囲は [`SweepMin::interval`]、飾りは F の 箱 × [lo, hi] の上の飾り。
    /// F がそこで定義されていて連続なら、等分点の値の最小も、放物線の頂点の値も連続（頂点が 3 点の端に来ると、その端の値に一致する）
    pub(crate) fn interval_dec(&self, boxes: &[crate::interval::Interval]) -> crate::interval::DecInterval {
        use crate::interval::{dec_of, Dec, DecInterval, Interval};
        let mut all = boxes.to_vec();
        all.push(Interval::new(self.lo, self.hi));
        let d = self.body.eval_interval_dec(&all);
        if d.is_empty() {
            return DecInterval::empty();
        }
        dec_of(self.interval(boxes), d.dec, d.dec.min(Dec::Dac))
    }
}

/// e が var について滑らか（var を含む所に、折れ目・段差のある関数（abs・floor・min・mod・場合分けなど）が無い）か
fn smooth_in(e: &Expr, var: &str) -> bool {
    if !e.uses_var(var) {
        return true;
    }
    match e {
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => true,
        Expr::Neg(x) => smooth_in(x, var),
        Expr::Bin(_, x, y) => smooth_in(x, var) && smooth_in(y, var),
        Expr::Call(f, args) => {
            !matches!(
                f,
                Func::Abs
                    | Func::Floor
                    | Func::Ceil
                    | Func::Round
                    | Func::Sign
                    | Func::Heaviside
                    | Func::Dirac
                    | Func::Min
                    | Func::Max
                    | Func::Mod
                    | Func::Piece
                    | Func::Guard
                    | Func::Re
                    | Func::Im
                    | Func::Conj
                    | Func::Arg
            ) && args.iter().all(|a| smooth_in(a, var))
        }
        _ => false,
    }
}

/// [lo, hi] を n 等分した k 番目の点（k = n はちょうど hi）
fn point(lo: f64, hi: f64, n: usize, k: usize) -> f64 {
    if k == n {
        hi
    } else {
        lo + (hi - lo) * k as f64 / n as f64
    }
}

/// 等間隔の 3 点 $(-1, f_0), (0, f_1), (1, f_2)$ を通る放物線が下に凸で、頂点が 3 点の間にあれば、頂点の値 $f_1 - d^2 / 8c$
/// （$d = f_2 - f_0$、$c = f_0 - 2f_1 + f_2$）。そうでなければ（3 点の最小が端か点の上）+∞。値の無い点を含めば +∞。
/// `left`・`right` は 3 点の外の両隣（無ければ NaN）。隣から頂点のある区間まで増える（減る）一方なら、そこに最小は無い
/// （$e^a$ のように急に大きくなる所では、値が桁で違う 3 点の放物線の頂点が、どの値よりもずっと下に出る）
fn dip(left: f64, [f0, f1, f2]: [f64; 3], right: f64) -> f64 {
    let (c, d) = (f0 - 2.0 * f1 + f2, f2 - f0);
    if (d > 0.0 && left < f0 && f0 <= f1) || (d < 0.0 && right < f2 && f2 <= f1) {
        f64::INFINITY
    } else if c > 0.0 && d.abs() < 2.0 * c {
        f1 - d * d / (8.0 * c)
    } else {
        f64::INFINITY
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn value(e: &Expr, vars: &[&str], at: &[f64]) -> f64 {
        let p = Program::compile_with(e, vars, &Params::new()).unwrap();
        let cols: Vec<Vec<f64>> = at.iter().map(|&v| vec![v]).collect();
        let inputs: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
        let mut out = [C::default()];
        p.eval_batch(&inputs, &mut out);
        out[0].re
    }

    fn parse(s: &str) -> Expr {
        crate::parser::parse(s).unwrap()
    }

    /// 細かく刻んだ最小・最大
    fn brute(f: impl Fn(f64) -> f64, lo: f64, hi: f64) -> (f64, f64) {
        (0..=20000).map(|k| f(lo + (hi - lo) * k as f64 / 20000.0)).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(v), b.max(v)))
    }

    #[test]
    fn exact_quadratics_with_coordinate_coefficients() {
        // 係数が座標による 1 次・2 次（k の符号が変わる所・k = 0・頂点が区間の外）
        for (src, f) in [
            ("z - a*x", (|x: f64, _y: f64, z: f64, a: f64| z - a * x) as fn(f64, f64, f64, f64) -> f64),
            ("z - a^2*x - a*y", |x, y, z, a| z - a * a * x - a * y),
            ("x^2+y^2+(z-a)^2-1", |x, y, z, a| x * x + y * y + (z - a).powi(2) - 1.0),
            ("(x-a)*(y+a) - z", |x, y, z, a| (x - a) * (y + a) - z),
        ] {
            let e = parse(src);
            assert!(degree(&e, "a").is_some(), "{src}");
            for (lo, hi) in [(0.0, 1.0), (-1.0, 1.0), (-2.0, -0.5)] {
                let low = minimum(&e, "a", (lo, hi), 4, &Params::new());
                let high = maximum(&e, "a", (lo, hi), 4, &Params::new());
                assert!(low.exact && high.exact, "{src}");
                for p in [[0.3, -0.7, 0.2], [0.0, 0.0, 0.0], [-1.5, 0.4, 2.0], [0.0, 1.0, -1.0], [2.0, -3.0, 0.5]] {
                    let (mn, mx) = brute(|a| f(p[0], p[1], p[2], a), lo, hi);
                    let got = (value(&low.expr, &["x", "y", "z"], &p), value(&high.expr, &["x", "y", "z"], &p));
                    assert!((got.0 - mn).abs() < 1e-6 && (got.1 - mx).abs() < 1e-6, "{src} [{lo}, {hi}] {p:?}: {got:?} ≠ ({mn}, {mx})");
                }
            }
        }
    }

    /// 絶対値・max・min の折れ目での最小も正確（等分した点に折れ目が乗らない区間で見る）
    #[test]
    fn folded_quadratics_are_exact() {
        for (src, f) in [
            ("abs(x)+abs(y)+abs(a)-2", (|x: f64, y: f64, _z: f64, a: f64| x.abs() + y.abs() + a.abs() - 2.0) as fn(f64, f64, f64, f64) -> f64),
            ("max(abs(x-a),abs(y+2a))-1", |x, y, _z, a| (x - a).abs().max((y + 2.0 * a).abs()) - 1.0),
            ("max(x^2+a^2-1,z-a)", |x, _y, z, a| (x * x + a * a - 1.0).max(z - a)),
            ("abs(a^2-x)-y", |x, y, _z, a| (a * a - x).abs() - y),
            ("max(x*a^2-1,y-a)", |x, y, _z, a| (x * a * a - 1.0).max(y - a)),
            ("2abs(x-a)-3abs(a-y)", |x, y, _z, a| 2.0 * (x - a).abs() - 3.0 * (a - y).abs()),
        ] {
            let e = parse(src);
            for (lo, hi) in [(-0.7, 1.3), (-2.0, -0.45), (0.1, 3.0)] {
                let low = sharp_minimum(&e, "a", (lo, hi), 4, &Params::new());
                let high = sharp_maximum(&e, "a", (lo, hi), 4, &Params::new());
                assert!(low.exact && high.exact, "{src}");
                for p in [[0.3, -0.7, 0.2], [0.0, 0.0, 0.0], [-1.5, 0.4, 2.0], [0.0, 1.0, -1.0], [2.0, -3.0, 0.5]] {
                    let (mn, mx) = brute(|a| f(p[0], p[1], p[2], a), lo, hi);
                    let got = (value(&low.expr, &["x", "y", "z"], &p), value(&high.expr, &["x", "y", "z"], &p));
                    let near = (got.0 - mn).abs() < 2e-3 && (got.1 - mx).abs() < 2e-3;
                    assert!(near && got.0 <= mn + 1e-9 && got.1 >= mx - 1e-9, "{src} [{lo}, {hi}] {p:?}: {got:?} ≠ ({mn}, {mx})");
                }
            }
        }
        // 虚数の入る絶対値は ± に分けない
        assert!(!sharp_minimum(&parse("abs(x+i*a)-1"), "a", (-1.0, 1.0), 4, &Params::new()).exact);
    }

    /// 端の無い範囲: 判別式で書いた答えと、広い範囲を総当たりした符号が同じ
    #[test]
    fn open_ranges_keep_the_sign() {
        const INF: f64 = f64::INFINITY;
        for (src, exact) in [
            ("sin(x)*cos(y)+sin(y)*cos(z)+sin(z)*cos(x)-a^2", true),
            ("a^2-2*x*a+y^2+z^2", true),
            ("(x-a)^2+y^2+z^2-1-a^2/4", true),
            ("x^2*a^2+y*a+z^2", true),
            ("x^2+y^2+z^2-a^2-1", true),
            ("x*a+y-z", true),
            ("(x^2+y^2+z^2+a^2+3)^2-16*(x^2+y^2)", true),
            ("max(max(abs(x),abs(y)),abs(a))-1", true),
            ("exp(a)*x+y^2-z", false),
        ] {
            let e = parse(src);
            for (lo, hi) in [(-INF, INF), (0.5, INF), (-INF, -0.25)] {
                for e in [e.clone(), neg(e.clone())] {
                    let m = sharp_minimum(&e, "a", (lo, hi), 24, &Params::new());
                    assert_eq!(m.exact, exact, "{src}");
                    let f = Program::compile_with(&e, &["x", "y", "z", "a"], &Params::new()).unwrap();
                    let mut p = 0.37;
                    for k in 0..120 {
                        let mut next = || {
                            p = (p * 7.13 + 0.211 + k as f64 * 0.017) % 1.0;
                            4.0 * p - 2.0
                        };
                        // x ≈ 0 では解が遠すぎて、総当たりの範囲に入らない
                        let q = [next(), next(), next()];
                        if q[0].abs() < 0.2 {
                            continue;
                        }
                        // 0 の近くから遠くまで、対数の刻みで
                        let real = (-400..=400)
                            .map(|i| (i as f64).signum() * ((i as f64).abs() * 0.03).exp_m1() * 0.05)
                            .filter(|a| *a >= lo && *a <= hi)
                            .chain([lo, hi].into_iter().filter(|a| a.is_finite()))
                            .map(|a| {
                                let mut v = [0.0];
                                f.eval_batch_real(&[&[q[0]], &[q[1]], &[q[2]], &[a]], &mut v);
                                v[0]
                            })
                            .filter(|v| !v.is_nan())
                            .fold(INF, f64::min);
                        let got = value(&m.expr, &["x", "y", "z"], &q);
                        if real.abs() > 0.05 {
                            assert_eq!(got <= 0.0, real <= 0.0, "{src} [{lo}, {hi}] {q:?}: {got} と {real}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn sampled_extrema_are_close() {
        for (src, f, lo, hi) in [
            ("z - sin(x + a)", (|x: f64, _y: f64, z: f64, a: f64| z - (x + a).sin()) as fn(f64, f64, f64, f64) -> f64, 0.0, 2.0),
            ("x^2+y^2+(z-a^3)^2-1", |x, y, z, a| x * x + y * y + (z - a.powi(3)).powi(2) - 1.0, 0.0, 1.2),
            ("exp(a*x) - y", |x, y, _z, a| (a * x).exp() - y, -1.0, 1.0),
        ] {
            let e = parse(src);
            // 放物線の頂点は 4 次の形（3 次の球）では少し下に出る。等分の数を 4 倍にしたら、許す誤差は 1/20（刻みの 2 乗より速く減ること）
            for (n, tol) in [(24, 2e-3), (96, 1e-4)] {
                let low = minimum(&e, "a", (lo, hi), n, &Params::new());
                let high = maximum(&e, "a", (lo, hi), n, &Params::new());
                assert!(!low.exact && !high.exact, "{src}");
                for p in [[0.3, -0.7, 0.2], [0.0, 0.0, 0.0], [-1.5, 0.4, 0.9], [1.0, 1.0, -1.0]] {
                    let (mn, mx) = brute(|a| f(p[0], p[1], p[2], a), lo, hi);
                    let got = (value(&low.expr, &["x", "y", "z"], &p), value(&high.expr, &["x", "y", "z"], &p));
                    assert!((got.0 - mn).abs() < tol && (got.1 - mx).abs() < tol, "{src} n = {n} {p:?}: {got:?} ≠ ({mn}, {mx})");
                }
            }
        }
    }

    /// 区間演算（[`SweepMin::interval`]）は、箱の中の点の値を必ず含む（0 を含むかで箱を飛ばすので、狭めすぎてはいけない）
    #[test]
    fn interval_encloses_values() {
        let mut seed = 12345u64;
        let mut rand = move || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 11) as f64 / (1u64 << 53) as f64
        };
        let (mut known, mut checked) = (0, 0);
        for (src, lo, hi) in [
            ("x^2+y^2+(z-a^3)^2-1", 0.0, 1.2),
            ("z - x*cos(a) - y*sin(a)", 0.0, 2.0),
            ("z - a^2*x - a*y", -1.0, 1.0),
            ("(x-cos(a))^2+(y-sin(a))^2+z^2-0.5", 0.0, 1.5),
            // 折れ目のある族（放物線の頂点を使わない）
            ("abs(z - a) + x^2 - 1", -1.0, 1.0),
        ] {
            let e = parse(src);
            for m in [minimum(&e, "a", (lo, hi), 24, &Params::new()), maximum(&e, "a", (lo, hi), 24, &Params::new())] {
                let p = Program::compile_with(&m.expr, &["x", "y", "z"], &Params::new()).unwrap();
                for _ in 0..300 {
                    let size = [0.02, 0.2, 1.0][(rand() * 3.0) as usize];
                    let corner: Vec<f64> = (0..3).map(|_| -2.0 + 4.0 * rand()).collect();
                    let boxes: Vec<crate::interval::Interval> = corner.iter().map(|&c| crate::interval::Interval::new(c, c + size)).collect();
                    let crate::interval::Range::Known(i) = p.eval_interval(&boxes) else { continue };
                    known += 1;
                    let cols: Vec<Vec<f64>> = corner.iter().map(|&c| (0..20).map(|_| c + size * rand()).collect()).collect();
                    let inputs: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
                    let mut vals = vec![0.0; 20];
                    p.eval_batch_real(&inputs, &mut vals);
                    for (k, v) in vals.into_iter().enumerate() {
                        let tol = 1e-9 * (1.0 + v.abs());
                        assert!(i.lo - tol <= v && v <= i.hi + tol, "{src} {:?}: {v} ∉ [{}, {}]", [cols[0][k], cols[1][k], cols[2][k]], i.lo, i.hi);
                        checked += 1;
                    }
                }
            }
        }
        assert!(known > 1000 && checked > 20000, "区間が分かった箱 {known}");
    }
}
