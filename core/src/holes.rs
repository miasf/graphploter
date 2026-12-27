//! Finite endpoints omitted from explicit graphs.

use crate::critical::{self, Class};
use crate::eval::{as_real, Params, Program};
use crate::functions::Func;
use crate::limit::{finite_ray, removable_quotient};
use crate::mesh::Domain;
use crate::parser::{BinOp, Expr};
use num_complex::Complex64;

const CURVE_SAMPLES: usize = 400;
const MAX_MARKS: usize = 128;

#[derive(Clone)]
pub(crate) struct Break {
    pub x: f64,
    pub sides: [Option<f64>; 2],
    /// その点だけで定義された値（場合分けの `x = 0.025` の行。左右の極限のどちらとも違う。#158）。黒丸で描く
    pub value: Option<f64>,
    /// 跳びの端（[`jumps`]。文書 25 の FV20）なら、左右の端がその点の値を含むか。含む端は ●、含まない端は ○
    pub ends: Option<[bool; 2]>,
    /// `value` の所に、○ と同じ大きさの ● を描くか（跳びの値が左右どちらの極限とも違うとき）
    pub dot: bool,
}

fn samples(program: &Program, inputs: &[&[f64]]) -> Vec<f64> {
    let mut values = vec![Complex64::default(); inputs[0].len()];
    program.eval_batch(inputs, &mut values);
    values.into_iter().map(as_real).collect()
}

pub(crate) fn curve_samples(program: &Program, xs: &[f64]) -> Vec<f64> {
    samples(program, &[xs, &vec![0.0; xs.len()]])
}

/// Extend the finite endpoints of a one-variable graph along its unused axis.
pub(crate) fn extruded_lines(
    expr: &Expr, program: &Program, names: &[String; 3], axis: usize,
    params: &Params, domain: Domain, projected: bool,
) -> Vec<f32> {
    let input = match [program.uses_var_index(0), program.uses_var_index(1)] {
        [true, false] => 0,
        [false, true] => 1,
        _ => return Vec::new(),
    };
    let (a, b) = crate::equation::others(axis);
    let [variable, free] = if input == 0 { [a, b] } else { [b, a] };
    let section = expr.substitute(&|name| (name == names[free]).then_some(Expr::Num(0.0)));
    let breaks = curve(&section, &names[variable], params, (domain.lo[variable], domain.hi[variable]), |xs| {
        let zeros = vec![0.0; xs.len()];
        let inputs = if input == 0 { [xs, zeros.as_slice()] } else { [zeros.as_slice(), xs] };
        samples(program, &inputs)
    });
    let mut lines = Vec::new();
    for hole in breaks {
        let [left, right] = hole.sides;
        for height in left.into_iter().chain(right.filter(|v| Some(*v as f32) != left.map(|y| y as f32))) {
            if !(height as f32).is_finite() || !(projected || (domain.lo[axis]..=domain.hi[axis]).contains(&height)) {
                continue;
            }
            // Keep intermediate points for nonlinear coordinate maps.
            for i in 0..=32 {
                let mut p = [0.0; 3];
                p[axis] = height;
                p[variable] = hole.x;
                p[free] = domain.lo[free] + (domain.hi[free] - domain.lo[free]) * (f64::from(i) / 32.0);
                let mut point = crate::origin::p32(p);
                if projected {
                    point[2] = 0.0;
                }
                lines.extend(point);
            }
            lines.extend([f32::NAN; 3]);
        }
    }
    lines
}

fn add_factors(expr: &Expr, out: &mut Vec<Expr>) {
    match expr {
        Expr::Bin(BinOp::Mul, a, b) => {
            add_factors(a, out);
            add_factors(b, out);
        }
        Expr::Neg(a) | Expr::Bin(BinOp::Pow, a, _) => add_factors(a, out),
        Expr::Call(Func::Abs | Func::Sqrt, args) => add_factors(&args[0], out),
        Expr::Call(Func::Surd, args) if args.len() == 2 => add_factors(&args[0], out),
        Expr::Num(_) | Expr::Const(_) => {}
        _ if !out.contains(expr) => out.push(expr.clone()),
        _ => {}
    }
}

/// 指数が正の整数の数（`a^2`・`a^3`）か
fn positive_integer(exp: &Expr) -> bool {
    matches!(exp, Expr::Num(k) if *k >= 1.0 && k.fract() == 0.0)
}

fn boundaries(expr: &Expr) -> Vec<Expr> {
    let guards = std::cell::RefCell::new(Vec::new());
    // Expanded piecewise branches store their comparison margins in the call.
    let _ = expr.rewrite(&|node| {
        let mut out = guards.borrow_mut();
        match node {
            Expr::Bin(BinOp::Div, _, den) => add_factors(den, &mut out),
            // 正の整数乗 a^n は、a が定義される所ではどこでも定義される（境目にならない。a の中の割り算・根は別に拾う）。
            // 底を境目に入れると、底の零点・停留点を探す手間（[`isolated_zeros`] の停留点探し）が無駄にかかる
            // （(2J₁(r)/r)² で 3.4 秒。底の停留点が同心円に並んで、ニュートン法が収束しない。#372）
            Expr::Bin(BinOp::Pow, den, exp) if !positive_integer(exp) => add_factors(den, &mut out),
            Expr::Call(Func::Ln | Func::Sqrt, args) => {
                for arg in args {
                    add_factors(arg, &mut out);
                }
            }
            // 導関数の段差の印（`diff.rs` の `jump`）: |s| − 10⁻³⁰⁰ < 0 の所で NaN
            // （`times_jump` で、掛けた式 a が 0 の所を除いたもの |s| − min(|a|, 10⁻³⁰⁰) も。その点で値があれば白丸にしない）
            Expr::Call(Func::Guard, args) => {
                if let [_, Expr::Bin(BinOp::Sub, abs, _)] = args.as_slice() {
                    if let Expr::Call(Func::Abs, s) = &**abs {
                        add_factors(&s[0], &mut out);
                    }
                }
            }
            Expr::Call(Func::Piece, args) => {
                let mut rest = args.as_slice();
                while let [Expr::Num(count), _, tail @ ..] = rest {
                    let count = *count as usize;
                    for margin in &tail[..count] {
                        add_factors(margin, &mut out);
                    }
                    rest = &tail[count + 1..];
                }
            }
            _ => {}
        }
        None
    });
    guards.into_inner()
}

/// 導関数の折れ目の印（`diff.rs` の `kink`。余裕が |s| の [`Func::Guard`]）の s。s = 0 の所で導関数の片側の値が違えば、
/// 導関数はそこに無い（$\frac{d}{dx}|x|$ の原点。#161）
fn kinks(expr: &Expr) -> Vec<Expr> {
    let found = std::cell::RefCell::new(Vec::new());
    let _ = expr.rewrite(&|node| {
        if let Expr::Call(Func::Guard, args) = node {
            if let [_, Expr::Call(Func::Abs, s)] = args.as_slice() {
                add_factors(&s[0], &mut found.borrow_mut());
            }
        }
        None
    });
    found.into_inner()
}

fn roots_on_grid(guard: &Program, grid: &[f64]) -> Vec<(f64, bool)> {
    let values = samples(guard, &[grid]);
    let mut roots = Vec::new();
    for (xs, ys) in grid.windows(2).zip(values.windows(2)) {
        let [mut a, mut b] = [xs[0], xs[1]];
        let [mut fa, mut fb] = [ys[0], ys[1]];
        if fa == 0.0 && fb.is_finite() && fb != 0.0 {
            roots.push((a, true));
        }
        if fb == 0.0 && fa.is_finite() && fa != 0.0 {
            roots.push((b, true));
        }
        if !fa.is_finite()
            || !fb.is_finite()
            || fa == 0.0
            || fb == 0.0
            || fa.is_sign_positive() == fb.is_sign_positive()
        {
            continue;
        }
        let initial = fa.abs().max(fb.abs());
        for _ in 0..64 {
            let m = a.midpoint(b);
            if m == a || m == b {
                break;
            }
            let fm = samples(guard, &[&[m]])[0];
            if fm == 0.0 {
                a = m;
                fa = 0.0;
                break;
            }
            if !fm.is_finite() {
                break;
            }
            if fm.is_sign_positive() == fa.is_sign_positive() {
                a = m;
                fa = fm;
            } else {
                b = m;
                fb = fm;
            }
        }
        if fa == 0.0 {
            roots.push((a, true));
        } else if fa.abs().max(fb.abs()) <= 1e-10 * initial {
            // A sign change across a pole or a jump does not converge to zero.
            roots.push((if fa.abs() < fb.abs() { a } else { b }, false));
        }
    }
    roots
}

pub(crate) fn curve(
    expr: &Expr,
    variable: &str,
    params: &Params,
    range: (f64, f64),
    sample: impl Fn(&[f64]) -> Vec<f64>,
) -> Vec<Break> {
    let (lo, hi) = range;
    let width = hi - lo;
    if !width.is_finite() || width <= 0.0 {
        return Vec::new();
    }
    let grid: Vec<_> = (0..CURVE_SAMPLES)
        .map(|i| lo + width * (i as f64 / CURVE_SAMPLES as f64))
        .chain(std::iter::once(hi))
        .collect();
    let values = sample(&grid);
    let mut candidates: Vec<_> = values
        .windows(3)
        .zip(&grid[1..])
        .filter_map(|(ys, &x)| (ys[0].is_finite() && !ys[1].is_finite() && ys[2].is_finite()).then_some(x))
        .collect();
    let mut approximate = Vec::new();
    for boundary in boundaries(expr) {
        if let Ok(guard) = Program::compile_with(&boundary, &[variable], params) {
            if guard.uses_var_index(0) {
                let mut at_zero = None;
                for (x, exact) in roots_on_grid(&guard, &grid) {
                    if exact {
                        candidates.push(x);
                    } else {
                        let program = at_zero.get_or_insert_with(|| {
                            let zeroed = expr.rewrite(&|e| (*e == boundary).then_some(Expr::Num(0.0)));
                            Program::compile_with(&zeroed, &[variable], params).ok()
                        });
                        if program.as_ref().is_some_and(|p| !samples(p, &[&[x]])[0].is_finite()) {
                            approximate.push(x);
                        }
                    }
                }
            }
        }
        for root in crate::solve::roots(&boundary, variable, &[variable], params).into_iter().flatten() {
            if let Ok(program) = Program::compile_with(&root, &[], params) {
                let mut value = [Complex64::default()];
                program.eval_batch(&[], &mut value);
                let x = as_real(value[0]);
                if (lo..=hi).contains(&x) {
                    candidates.push(x);
                }
            }
        }
    }
    // 導関数の折れ目の候補（値はあるので、左右の極限が違うときだけ残す）
    let mut corners = Vec::new();
    for kink in kinks(expr) {
        let Ok(guard) = Program::compile_with(&kink, &[variable], params) else { continue };
        if !guard.uses_var_index(0) {
            continue;
        }
        corners.extend(roots_on_grid(&guard, &grid).into_iter().map(|(x, _)| x));
        for root in crate::solve::roots(&kink, variable, &[variable], params).into_iter().flatten() {
            if let Ok(program) = Program::compile_with(&root, &[], params) {
                let mut value = [Complex64::default()];
                program.eval_batch(&[], &mut value);
                let x = as_real(value[0]);
                if (lo..=hi).contains(&x) {
                    corners.push(x);
                }
            }
        }
    }
    candidates.sort_by(f64::total_cmp);
    candidates.dedup();
    let defined = sample(&candidates);
    // 値がある境目の候補（場合分けの条件の境目など）: その点だけで定義された値かもしれない（下で左右の極限とくらべる。#158）
    let isolated: Vec<(f64, f64)> = candidates.iter().zip(&defined).filter(|(_, y)| y.is_finite()).map(|(&x, &y)| (x, y)).collect();
    let mut candidates: Vec<_> =
        candidates.into_iter().zip(defined).filter_map(|(x, y)| (!y.is_finite()).then_some(x)).collect();
    // 式から解いた根が丸めで隣の数にずれて値が無くても、すぐ横に、その点だけ値のある点（√(x−a)+√(a−x) の x = a）があれば、そちらを使う
    let near = |x: f64, y: f64| (x - y).abs() <= 8.0 * f64::EPSILON * x.abs().max(1.0);
    let single: Vec<f64> = isolated
        .iter()
        .map(|p| p.0)
        .filter(|&x| candidates.iter().any(|&y| near(x, y)))
        .filter(|&x| {
            let d = 1e-9 * x.abs().max(1.0);
            sample(&[x - d, x + d]).iter().all(|v| !v.is_finite())
        })
        .collect();
    candidates.retain(|&x| !single.iter().any(|&y| near(x, y)));
    // 二分法が隣の数で止まった点は、式から正確に求めた点（値の無い点も、その点だけ値のある √(x−a)+√(a−x) の x = a も）があれば、そちらを使う
    approximate.retain(|x| !candidates.iter().chain(isolated.iter().map(|(y, _)| y)).any(|y| (x - y).abs() <= 8.0 * f64::EPSILON * x.abs().max(1.0)));
    candidates.extend(approximate);
    let undefined = candidates.len();
    corners.retain(|x| !candidates.iter().any(|y| (x - y).abs() <= 8.0 * f64::EPSILON * x.abs().max(1.0)));
    candidates.extend(corners);
    let undefined_or_corner = candidates.len();
    candidates.extend(isolated.iter().map(|&(x, _)| x));
    // 候補の種類（並べ替えても分かるように、印を付けて並べる）: 0 は値の無い点、1 は折れ目、2 は値のある境目。
    // 同じ点が何度も出たら、番号の小さいほう（値の無い点 > 折れ目 > 値のある境目）
    let mut candidates: Vec<(f64, u8)> = candidates
        .into_iter()
        .enumerate()
        .map(|(i, x)| (x, if i < undefined { 0 } else if i < undefined_or_corner { 1 } else { 2 }))
        .collect();
    candidates.sort_by(|a, b| a.0.total_cmp(&b.0));
    candidates.dedup_by(|a, b| (a.0 as f32) == (b.0 as f32) && {
        b.1 = b.1.min(a.1);
        true
    });
    let corner: Vec<bool> = candidates.iter().map(|c| c.1 == 1).collect();
    let valued: Vec<bool> = candidates.iter().map(|c| c.1 == 2).collect();
    // −0 は 0 にする（白丸の座標）
    let candidates: Vec<f64> = candidates.into_iter().map(|c| c.0 + 0.0).collect();
    candidates
        .iter()
        .enumerate()
        .filter_map(|(i, &x)| {
            let removable = removable_quotient(expr, variable, x, params);
            let sides = [-1.0, 1.0].map(|direction| {
                let neighbor = if direction < 0.0 {
                    i.checked_sub(1).map(|i| candidates[i])
                } else {
                    candidates.get(i + 1).copied()
                };
                let radius = neighbor.map_or(width, |other| (other - x).abs()).min(x.abs().max(1.0)) / 8.0;
                removable.or_else(|| {
                    finite_ray(radius, |ds| {
                        let xs: Vec<_> = ds.iter().map(|d| x + direction * d).collect();
                        sample(&xs).into_iter().zip(xs).map(|(y, t)| if t == x { f64::NAN } else { y }).collect()
                    })
                })
            });
            let differs = |a: f64, b: f64| (a - b).abs() > 1e-7 * a.abs().max(b.abs()).max(1.0);
            // 値のある境目: その点の値が、左右の極限のどちらとも違うときだけ（1 点だけ定義された値。白丸の間に黒丸）
            if valued[i] {
                let y = isolated.iter().find(|(ix, _)| (*ix as f32) == (x as f32)).map_or(f64::NAN, |c| c.1);
                let alone = y.is_finite() && sides.iter().all(|s| s.is_none_or(|v| differs(v, y)));
                return alone.then_some(Break { x, sides, value: Some(y), ends: None, dot: false });
            }
            if corner[i] {
                // 折れ目: 左右の極限が違う（片側だけ無い）ときだけ、導関数が無い点として除く
                let differ = match sides {
                    [Some(l), Some(r)] => differs(l, r),
                    [l, r] => l.is_some() != r.is_some(),
                };
                return differ.then_some(Break { x, sides, value: None, ends: None, dot: false });
            }
            sides.iter().any(Option::is_some).then_some(Break { x, sides, value: None, ends: None, dot: false })
        })
        .take(MAX_MARKS)
        .collect()
}

/// 跳びの端の ○● を既定で出すか（文書 25 の FV20）。画面の ⚙ の既定と同じ 1 つのファイルから読む
/// （`true` か `false` を書き換えるだけで、両方が切り替わる）
pub(crate) const JUMP_ENDS: bool = include_bytes!("../../web/src/lib/views/jumpEnds.json")[0] == b't';

/// 隣の跳びとの間がこれより狭い跳びには、丸を描かない（窓の幅に対する割合。画面の横が 1,200 画素のときの 12 画素。
/// 計算エンジンは画素の数を知らないので、窓の幅だけから決める）
const JUMP_GAP: f64 = 0.01;
/// 1 次式でない中身の、跳ぶ所を探す格子の数（1 マスは [`JUMP_GAP`] よりずっと狭い）
const JUMP_CELLS: usize = 800;
/// 跳ぶ関数の中身を集める数の上限
const MAX_STEPS: usize = 64;

/// 跳ぶ関数の中身 $g$。$g$ が 0（`integers` なら整数）になる所で、値が跳びうる
struct Step {
    g: Expr,
    integers: bool,
    /// 見つけた所 $x$ と、そこでの $g$ の値
    roots: Vec<(f64, f64)>,
    /// 山・谷の頂上だけで届く所（`roots` にも入れる）と、頂上との差が丸めで消えない、いちばん近い距離
    tops: Vec<(f64, f64)>,
}

/// 式の中の、跳ぶ関数（床・天井・四捨五入・余り・符号・ヘヴィサイド・場合分け）の中身
fn steps(expr: &Expr, variable: &str) -> Vec<Step> {
    let found = std::cell::RefCell::new(Vec::<Step>::new());
    let push = |g: Expr, integers: bool| {
        let mut out = found.borrow_mut();
        if g.uses_var(variable) && out.len() < MAX_STEPS && !out.iter().any(|s| s.integers == integers && s.g == g) {
            out.push(Step { g, integers, roots: Vec::new(), tops: Vec::new() });
        }
    };
    let _ = expr.rewrite(&|node| {
        match node {
            Expr::Call(Func::Piece, args) => {
                let mut factors = Vec::new();
                piece_margins(args).for_each(|m| add_factors(m, &mut factors));
                factors.into_iter().for_each(|g| push(g, false));
            }
            Expr::Call(f, args) => {
                if let Some((g, integers)) = step_argument(*f, args) {
                    push(g, integers);
                }
            }
            _ => {}
        }
        None
    });
    found.into_inner()
}

/// 場合分け [条件の数 k, 厳密の印, 余裕 m₁, …, m_k, 値] の並びの、余裕の全部
fn piece_margins(args: &[Expr]) -> impl Iterator<Item = &Expr> {
    let mut rest = args;
    std::iter::from_fn(move || {
        let [Expr::Num(count), _, tail @ ..] = rest else { return None };
        let count = *count as usize;
        rest = tail.get(count + 1..)?;
        Some(&tail[..count])
    })
    .flatten()
}

/// 場合分けのほかの跳ぶ関数の、中身と、整数ごとに跳ぶか
fn step_argument(f: Func, args: &[Expr]) -> Option<(Expr, bool)> {
    match (f, args) {
        (Func::Floor | Func::Ceil | Func::PrimePi, [g]) => Some((g.clone(), true)),
        (Func::Round, [g]) => Some((crate::diff::add(g.clone(), Expr::Num(0.5)), true)),
        (Func::Mod, [a, b]) => Some((crate::diff::div(a.clone(), b.clone()), true)),
        (Func::Sign | Func::Heaviside, [g]) => Some((g.clone(), false)),
        _ => None,
    }
}

/// 傾きが定数の $g$ なら（傾き, $g(0)$）
pub(crate) fn line_of(g: &Expr, variable: &str, params: &Params) -> Option<(f64, f64)> {
    let slope = crate::diff::diff(g, variable).ok().filter(|d| !d.uses_var(variable))?;
    let number = |e: &Expr| Program::compile_with(e, &[variable], params).ok().map(|p| samples(&p, &[&[0.0]])[0]).filter(|v| v.is_finite());
    Some((number(&slope).filter(|m| *m != 0.0)?, number(g)?))
}

/// 符号の変わる 2 点の間の零点を、f64 の隣どうしまで詰める。極・跳びで符号が変わるだけの所は `None`
fn bisect(f: impl Fn(f64) -> f64, [mut a, mut b]: [f64; 2]) -> Option<f64> {
    let (mut fa, mut fb) = (f(a), f(b));
    let start = fa.abs().max(fb.abs());
    loop {
        let m = a.midpoint(b);
        if m == a || m == b {
            break;
        }
        let fm = f(m);
        if fm == 0.0 {
            return Some(m);
        }
        if !fm.is_finite() {
            return None;
        }
        if (fm > 0.0) == (fa > 0.0) {
            (a, fa) = (m, fm);
        } else {
            (b, fb) = (m, fm);
        }
    }
    (fa.abs().max(fb.abs()) <= 1e-9 * start).then_some(if fa.abs() < fb.abs() { a } else { b })
}

/// `step` の跳びうる所を [lo, hi] で探す。1 マスに 2 つ以上ある所（どれも隣との間が狭い）は、求めずに `crowd` へ入れる。
/// 全部の跳びの間が `gap` より狭ければ偽
fn find_roots(step: &mut Step, variable: &str, params: &Params, [lo, hi]: [f64; 2], gap: f64, crowd: &mut Vec<f64>) -> bool {
    // 1 次式: 割り算 1 回で求める（窓の動かし方・格子によらない）
    if let Some((slope, start)) = line_of(&step.g, variable, params) {
        if !step.integers {
            step.roots.push((-start / slope + 0.0, 0.0));
            return true;
        }
        if 1.0 < gap * slope.abs() {
            return false;
        }
        let ends = [slope * lo + start, slope * hi + start];
        let (first, last) = (ends[0].min(ends[1]).floor(), ends[0].max(ends[1]).ceil());
        for n in (0..=(last - first) as usize).map(|k| first + k as f64) {
            step.roots.push(((n - start) / slope + 0.0, n));
        }
        return true;
    }
    let Ok(program) = Program::compile_with(&step.g, &[variable], params) else { return true };
    let g = |x: f64| samples(&program, &[&[x]])[0];
    let xs: Vec<f64> = (0..=JUMP_CELLS).map(|i| lo + (hi - lo) * (i as f64 / JUMP_CELLS as f64)).collect();
    let ys = samples(&program, &[&xs]);
    // y にいちばん近い、跳びうる値
    let level = |y: f64| if step.integers { y.round() } else { 0.0 };
    for (x, y) in xs.windows(2).zip(ys.windows(2)) {
        let (low, high) = (y[0].min(y[1]), y[0].max(y[1]));
        if !low.is_finite() || !high.is_finite() {
            continue;
        }
        // 間にある、跳びうる値の最初と最後（端の点にちょうど乗るものは下で見る）
        let (first, last) = if step.integers { (low.floor() + 1.0, high.ceil() - 1.0) } else { (0.0, 0.0) };
        if !(low < first && first <= last && last < high) {
            continue;
        }
        if first < last {
            crowd.extend(x);
        } else if let Some(root) = bisect(|t| g(t) - first, [x[0], x[1]]) {
            step.roots.push((root, first));
        }
    }
    let slope = std::cell::OnceCell::new();
    for (x, y) in xs.windows(3).zip(ys.windows(3)) {
        if !y.iter().all(|v| v.is_finite()) || y[0] == y[1] || y[1] == y[2] {
            continue;
        }
        let n = level(y[1]);
        if y[1] == n {
            step.roots.push((x[1], n));
            continue;
        }
        // 山・谷の頂上だけで届く所（⌊sin x⌋ の x = π/2）: 傾きが 0 の点を詰めて、値がちょうど n か見る
        let (before, after) = (y[1] - y[0], y[2] - y[1]);
        if (before > 0.0) == (after > 0.0) || (y[1] - n).abs() > (after - before).abs() {
            continue;
        }
        let slope = slope.get_or_init(|| crate::diff::diff(&step.g, variable).ok().and_then(|d| Program::compile_with(&d, &[variable], params).ok()));
        let Some(slope) = slope else { continue };
        let at = |t: f64| samples(slope, &[&[t]])[0];
        if (at(x[0]) > 0.0) == (at(x[2]) > 0.0) {
            continue;
        }
        if let Some(top) = bisect(at, [x[0], x[2]]).filter(|&t| (g(t) - n).abs() <= 1e-12 * n.abs().max(1.0)) {
            step.roots.push((top, n));
            // 頂上から h 離れると |after − before| h² / (2 (マスの幅)²) だけ下がる
            step.tops.push((top, (x[1] - x[0]) * (1e-13 * n.abs().max(1.0) / (after - before).abs()).sqrt()));
        }
    }
    true
}

/// 跳びの点での式: `near` の所で跳ぶ関数の中身を、跳ぶ値ちょうどに置き換える（$3 \cdot \frac13$ のような丸めで、値を取り違えないように）
fn snapped(expr: &Expr, steps: &[Step], near: &dyn Fn(f64) -> bool) -> Expr {
    let root = |g: &Expr, integers: bool| {
        let step = steps.iter().find(|s| s.integers == integers && s.g == *g)?;
        step.roots.iter().find(|(x, _)| near(*x)).map(|(_, n)| *n)
    };
    expr.rewrite(&|node| match node {
        Expr::Call(Func::Piece, args) => {
            let mut out: Vec<Expr> = args.iter().map(|a| snapped(a, steps, near)).collect();
            let mut at = 0;
            while let Some(Expr::Num(count)) = args.get(at) {
                let count = *count as usize;
                for k in at + 2..(at + 2 + count).min(args.len()) {
                    let mut factors = Vec::new();
                    add_factors(&args[k], &mut factors);
                    if factors.iter().any(|g| root(g, false).is_some()) {
                        out[k] = Expr::Num(0.0);
                    }
                }
                at += count + 3;
            }
            Some(Expr::Call(Func::Piece, out))
        }
        Expr::Call(f, args) => {
            let (g, integers) = step_argument(*f, args)?;
            let n = root(&g, integers)?;
            Some(Expr::Num(match f {
                Func::Round => (n - 0.5).round(),
                Func::Mod | Func::Sign => 0.0,
                Func::Heaviside => 0.5,
                Func::PrimePi => crate::arith::prime_count(n),
                _ => n,
            }))
        }
        _ => None,
    })
}

/// 跳び（左右の極限が有限で違う点・そこだけ値が違う点）を `breaks`（[`curve`] の点）に足す（文書 25 の FV20）。
/// どちらの端が値を含むかは、跳びの点での値で決める。隣の跳びとの間が窓の幅の [`JUMP_GAP`] 倍より狭いものは足さない
/// （窓の少し外の跳びも隣に数えるので、窓を動かしても点いたり消えたりしない）。
/// 跳ぶ関数の無い式では、式を 1 回たどるだけ
pub(crate) fn jumps(
    expr: &Expr, variable: &str, params: &Params, (lo, hi): (f64, f64), mut breaks: Vec<Break>, sample: impl Fn(&[f64]) -> Vec<f64>,
) -> Vec<Break> {
    let mut steps = steps(expr, variable);
    let width = hi - lo;
    if steps.is_empty() || !width.is_finite() || width <= 0.0 {
        return breaks;
    }
    let gap = JUMP_GAP * width * (1.0 - 1e-9);
    let reach = 1.5 * JUMP_GAP * width;
    let mut crowd = Vec::new();
    for step in &mut steps {
        if !find_roots(step, variable, params, [lo - reach, hi + reach], gap, &mut crowd) {
            return breaks;
        }
    }
    let close = |a: f64, b: f64| (a - b).abs() <= 1e-12 * a.abs().max(width);
    let mut places: Vec<f64> = steps.iter().flat_map(|s| s.roots.iter().map(|r| r.0)).filter(|x| (lo - reach..=hi + reach).contains(x)).collect();
    places.sort_by(f64::total_cmp);
    places.dedup_by(|a, b| close(*a, *b));
    let mut others: Vec<f64> = places.iter().copied().chain(crowd.iter().copied()).chain(breaks.iter().map(|b| b.x)).collect();
    others.sort_by(f64::total_cmp);
    let differs = |a: f64, b: f64| (a - b).abs() > 1e-7 * a.abs().max(b.abs()).max(1.0);
    let mut found: Vec<Break> = Vec::new();
    for &x in &places {
        let nearest = others.iter().map(|o| (o - x).abs()).filter(|d| *d > 1e-12 * x.abs().max(width)).fold(width, f64::min);
        let radius = nearest.min(x.abs().max(1.0)) / 8.0;
        let nearby = steps.iter().flat_map(|s| &s.tops).filter(|t| close(t.0, x)).map(|t| t.1).fold(0.0, f64::max);
        let sides = [-1.0, 1.0].map(|direction| {
            finite_ray(radius, |ds| {
                let xs: Vec<f64> = ds.iter().map(|d| x + direction * d).collect();
                sample(&xs).into_iter().zip(xs).map(|(y, t)| if (t - x).abs() <= nearby { f64::NAN } else { y }).collect()
            })
        });
        let [Some(left), Some(right)] = sides else { continue };
        let value = Program::compile_with(&snapped(expr, &steps, &|r| close(x, r)), &[variable], params).ok().map(|p| samples(&p, &[&[x]])[0]).filter(|y| y.is_finite());
        let ends = [left, right].map(|side| value.is_some_and(|y| !differs(y, side)));
        let alone = value.filter(|_| ends == [false; 2]);
        if differs(left, right) || alone.is_some() {
            found.push(Break { x, sides, value: alone, ends: Some(ends), dot: alone.is_some() });
        }
    }
    let spots: Vec<f64> = found.iter().map(|b| b.x).chain(crowd).collect();
    for jump in found {
        if !(lo..=hi).contains(&jump.x) || spots.iter().any(|s| *s != jump.x && (s - jump.x).abs() < gap) {
            continue;
        }
        match breaks.iter_mut().find(|b| close(b.x, jump.x)) {
            // 値の無い点・1 点だけの値は、もう ○ を描いている。値の ● だけを足す
            Some(b) => b.dot = b.value.is_some(),
            None => breaks.push(jump),
        }
    }
    breaks.sort_by(|a, b| a.x.total_cmp(&b.x));
    breaks
}

fn isolated_zeros<const N: usize>(
    expr: &Expr,
    vars: &[String; N],
    bounds: &[(f64, f64); N],
    params: &Params,
) -> Vec<[f64; N]> {
    if !vars.iter().all(|var| expr.uses_var(var)) {
        return Vec::new();
    }
    // 停留点を探す段だけ特殊関数を代理で計算する（見つけた点は本物の式で詰め直し、値も本物の式で見る）。
    // J₀(√(x² + y²)) の境目で 0.7 → 0.1 秒（#372）
    let opts = critical::FindOpts { proxy: true, ..Default::default() };
    let Ok(found) = critical::find_with(expr, vars, bounds, params, opts) else { return Vec::new() };
    let names = vars.each_ref().map(String::as_str);
    let Ok(program) = Program::compile_with(expr, &names, params) else { return Vec::new() };
    let steps = bounds.map(|(lo, hi)| (hi - lo) * 1e-3);
    found
        .points
        .into_iter()
        .filter_map(|point| {
            if !matches!(point.class, Class::Min | Class::Max) {
                return None;
            }
            let center: [f64; N] = std::array::from_fn(|axis| point.point[axis]);
            let probes: [Vec<f64>; N] = std::array::from_fn(|axis| {
                let mut xs = vec![center[axis]; 2 * N];
                xs[2 * axis] -= steps[axis];
                xs[2 * axis + 1] += steps[axis];
                xs
            });
            let values = samples(&program, &probes.each_ref().map(Vec::as_slice));
            let sign = if point.class == Class::Min { 1.0 } else { -1.0 };
            values
                .iter()
                .all(|&value| {
                    value.is_finite() && sign * value > 0.0 && point.value.abs() <= 64.0 * f64::EPSILON * value.abs()
                })
                .then_some(center)
        })
        .collect()
}

pub(crate) fn curve_exclusions(
    expr: &Expr,
    program: &Program,
    names: &[String; 3],
    axis: usize,
    params: &Params,
    domain: Domain,
    exclusions: &[(Expr, Program)],
    slice: bool,
) -> Vec<[f64; 3]> {
    let free = usize::from(axis == 0);
    let vars = [names[free].clone()];
    let bounds = [(domain.lo[free], domain.hi[free])];
    let slice_value = |name: &str| (name == names[2]).then_some(Expr::Num(0.0));
    let expr = expr.substitute(&slice_value);
    let mut marks = Vec::new();
    for (exclusion, condition) in exclusions {
        if !slice && condition.uses_var_index(2) {
            continue;
        }
        let restricted = exclusion.substitute(&|name| {
            if name == names[axis] {
                Some(expr.clone())
            } else {
                slice_value(name)
            }
        });
        for [x] in isolated_zeros(&restricted, &vars, &bounds, params) {
            let y = curve_samples(program, &[x])[0];
            if y.is_finite() {
                let mut point = [0.0; 3];
                point[free] = x;
                point[axis] = y;
                marks.push(point);
            }
        }
    }
    marks
}

/// Compose the exclusion with the surface before testing for a tangent point.
/// Projecting the surface first loses the coordinate used by the exclusion.
pub(crate) fn surface(
    expr: &Expr,
    program: &Program,
    names: &[String; 3],
    axis: usize,
    params: &Params,
    domain: Domain,
    exclusions: &[(Expr, Program)],
) -> Vec<[f64; 3]> {
    let (a, b) = crate::equation::others(axis);
    let vars = [names[a].clone(), names[b].clone()];
    let bounds = [a, b].map(|k| (domain.lo[k], domain.hi[k]));
    let point = |[u, v]: [f64; 2], height| {
        let mut p = [0.0; 3];
        p[a] = u;
        p[b] = v;
        p[axis] = height;
        p
    };
    let mut marks = Vec::new();
    for (exclusion, _) in exclusions {
        let restricted = exclusion.substitute(&|name| (name == names[axis]).then(|| expr.clone()));
        for center in isolated_zeros(&restricted, &vars, &bounds, params) {
            let height = samples(program, &[&[center[0]], &[center[1]]])[0];
            if height.is_finite() {
                marks.push(point(center, height));
            }
        }
    }
    for guard in boundaries(expr) {
        for center in isolated_zeros(&guard, &vars, &bounds, params) {
            if samples(program, &[&[center[0]], &[center[1]]])[0].is_finite() {
                continue;
            }
            let radius = bounds.iter().map(|(lo, hi)| hi - lo).fold(f64::INFINITY, f64::min) / 8.0;
            let limits: Option<Vec<_>> = (0..12)
                .map(|i| {
                    let angle = std::f64::consts::TAU * i as f64 / 12.0;
                    finite_ray(radius, |ds| {
                        let xs: Vec<_> = ds.iter().map(|d| center[0] + d * angle.cos()).collect();
                        let ys: Vec<_> = ds.iter().map(|d| center[1] + d * angle.sin()).collect();
                        samples(program, &[&xs, &ys])
                            .into_iter()
                            .enumerate()
                            .map(|(j, value)| if xs[j] == center[0] && ys[j] == center[1] { f64::NAN } else { value })
                            .collect()
                    })
                })
                .collect();
            if let Some(values) = limits {
                let height = values[0];
                if values.iter().all(|v| (height - v).abs() <= 1e-7 * height.abs().max(1.0)) {
                    marks.push(point(center, height));
                }
            }
        }
    }
    marks
}
