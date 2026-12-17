//! 被積分関数の、値が発散する・飛ぶ・折れる所（積分の区間を分ける点）を、式の形から探す
//! （計画 `docs/plan-stage2b-integrals.md` の 2.1。#110 #159 #109）。
//!
//! 適応型の積分は、誤差の大きい所だけを細かくするので、特異点や場合分けの境目に点が乗らないと気づかない
//! （$\int_0^1 |t - 1/4|^{-1/2} dt$ が 10% ずれる・幅 0.01 のパルスが 0 になる）。そこで、式の中の
//! 分母・負の累乗・ln・tan（発散する所）、√・絶対値・符号・場合分けの条件・min・max（折れる・飛ぶ所）、
//! floor・mod など（整数をまたぐ所）の「もとになる式」 g を集め、区間の中で g = 0 になる点を求める。
//! その点で区間を分けると、特異点・境目が小区間の端に来るので、端の扱い（`quad.rs` の端の検査）で正しく計算できる
//! （QUADPACK の QAGP と同じ考え方。分ける点を、利用者が書く代わりに式から見つける）

use crate::eval::{as_real, Params, Program};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};
use num_complex::Complex64 as C;

/// 区間を分ける点の数の上限
pub const MAX_POINTS: usize = 200;
/// 符号の変わり目を探すときの、区間の分け方の数
const SAMPLES: usize = 512;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    /// g = 0 で値が発散しうる（分母・負の累乗・ln・tan）
    Singular,
    /// g = 0 で折れる・飛ぶ（√・絶対値・符号・場合分けの条件・min・max）
    Jump,
    /// g が整数をまたぐ所で飛ぶ（floor・ceil・round・mod）
    Integer,
}

/// 見つけた点
pub struct Found {
    /// 区間の中（端は除く）の、分ける点（小さい順）
    pub points: Vec<f64>,
    /// 発散しうる点が多すぎて、全部は分けられない（tan t を長い区間で積分したなど）
    pub too_many_singular: bool,
}

/// 式 `e` から、区間を分ける点のもとになる式を集める（変数 `var` を使うものだけ）
fn collect(e: &Expr, var: &str, out: &mut Vec<(Expr, Kind)>) {
    if out.len() > 64 {
        return;
    }
    let push = |g: Expr, k: Kind, out: &mut Vec<(Expr, Kind)>| {
        if g.uses_var(var) && !out.iter().any(|(h, j)| *j == k && *h == g) {
            out.push((g, k));
        }
    };
    match e {
        Expr::Bin(BinOp::Div, a, b) => {
            push((**b).clone(), Kind::Singular, out);
            collect(a, var, out);
            collect(b, var, out);
        }
        Expr::Bin(BinOp::Pow, a, c) => {
            match &**c {
                // 正の整数乗は、どこでも有限でなめらか
                Expr::Num(n) if *n >= 0.0 && n.fract() == 0.0 => {}
                Expr::Num(n) if *n < 0.0 => push((**a).clone(), Kind::Singular, out),
                // 整数でない正の累乗（√ の形）・式の累乗は、底が 0 の所で折れる・定義の端になる
                _ if a.uses_var(var) => push((**a).clone(), if c.uses_var(var) { Kind::Singular } else { Kind::Jump }, out),
                _ => {}
            }
            collect(a, var, out);
            collect(c, var, out);
        }
        Expr::Bin(_, a, b) => {
            collect(a, var, out);
            collect(b, var, out);
        }
        Expr::Neg(a) => collect(a, var, out),
        Expr::Call(f, args) => {
            let arg = |k: usize| args.get(k).cloned().unwrap_or(Expr::Num(0.0));
            match f {
                Func::Ln | Func::Log10 => push(arg(0), Kind::Singular, out),
                Func::Tan | Func::Sec => push(Expr::Call(Func::Cos, vec![arg(0)]), Kind::Singular, out),
                Func::Cot | Func::Csc => push(Expr::Call(Func::Sin, vec![arg(0)]), Kind::Singular, out),
                Func::Sqrt | Func::Abs | Func::Sign | Func::Heaviside | Func::Dirac => push(arg(0), Kind::Jump, out),
                // n 乗根は中身が 0 の所で傾きが無限大（積分をそこで分ける）
                Func::Surd | Func::Cbrt => push(arg(0), Kind::Jump, out),
                Func::Floor | Func::Ceil | Func::Round => push(arg(0), Kind::Integer, out),
                Func::Mod if args.len() == 2 => push(Expr::Bin(BinOp::Div, Box::new(arg(0)), Box::new(arg(1))), Kind::Integer, out),
                Func::Min | Func::Max if args.len() <= 6 => {
                    for i in 0..args.len() {
                        for j in i + 1..args.len() {
                            push(Expr::Bin(BinOp::Sub, Box::new(arg(i)), Box::new(arg(j))), Kind::Jump, out);
                        }
                    }
                }
                Func::Piece => {
                    // [条件の数 k, 厳密の印, 余裕 m₁, …, m_k, 値] の並び。余裕 m = 0 の所が境目
                    let mut pos = 0;
                    while pos + 2 < args.len() {
                        let Expr::Num(k) = args[pos] else { break };
                        let k = k as usize;
                        for m in args.iter().skip(pos + 2).take(k) {
                            push(m.clone(), Kind::Jump, out);
                        }
                        pos += 3 + k;
                    }
                }
                _ => {}
            }
            for a in args {
                collect(a, var, out);
            }
        }
        Expr::Tuple(items) | Expr::List(items) => {
            for a in items {
                collect(a, var, out);
            }
        }
        _ => {}
    }
}

/// 動く跳びを分ける点の上限（文書 22 の D7。小さい順に並べる式を入れ子の min・max で作るので、4 つまで）
pub const MAX_MOVING_JUMPS: usize = 4;

/// 座標を含む積分の、積分の変数 `var` の 1 次式で跳ぶ・折れる所（文書 22 の RC7・D7）。
/// 中身の sign・abs・heaviside の引数と、場合分けの条件の余裕 $g(t, x)$ のうち、$\partial_t g$ が $t$ を使わず、
/// 座標も使わない（数とパラメータだけで、今の値が 0 でない）もの。その根 $t_0(x) = -g(0, x) / \partial_t g$ を式で返す（見つけた順。重なりは除かない）。
/// floor・ceil・round・mod は整数ごとに跳ぶ（根が無数）ので入れない。√ の中身の 0 は定義の端なので入れない
pub fn linear_jump_roots(f: &Expr, var: &str, params: &Params) -> Vec<Expr> {
    fn walk(e: &Expr, var: &str, out: &mut Vec<Expr>) {
        if out.len() > 64 {
            return;
        }
        let push = |g: &Expr, out: &mut Vec<Expr>| {
            if g.uses_var(var) && !out.contains(g) {
                out.push(g.clone());
            }
        };
        match e {
            Expr::Bin(_, a, b) => {
                walk(a, var, out);
                walk(b, var, out);
            }
            Expr::Neg(a) => walk(a, var, out),
            Expr::Call(f, args) => {
                match f {
                    Func::Abs | Func::Sign | Func::Heaviside if args.len() == 1 => push(&args[0], out),
                    Func::Piece => {
                        // [条件の数 k, 厳密の印, 余裕 m₁, …, m_k, 値] の並び（`collect` と同じ）
                        let mut pos = 0;
                        while pos + 2 < args.len() {
                            let Expr::Num(k) = args[pos] else { break };
                            let k = k as usize;
                            for m in args.iter().skip(pos + 2).take(k) {
                                push(m, out);
                            }
                            pos += 3 + k;
                        }
                    }
                    _ => {}
                }
                for a in args {
                    walk(a, var, out);
                }
            }
            _ => {}
        }
    }
    let mut gs = Vec::new();
    walk(f, var, &mut gs);
    gs.iter()
        .filter_map(|g| {
            let d = crate::diff::diff(g, var).ok()?;
            let mut used = Vec::new();
            d.collect_vars(&mut used);
            if used.iter().any(|v| !params.contains_key(v.as_str())) {
                return None;
            }
            // 傾きの今の値が 0 でない（パラメータが 0 の所では、跳びが無いか、どこでも跳ぶ）
            let p = Program::compile_with(&d, &[], params).ok()?;
            let mut out = [C::new(0.0, 0.0)];
            p.eval_batch(&[], &mut out);
            let slope = as_real(out[0]);
            if !(slope.is_finite() && slope != 0.0) {
                return None;
            }
            let g0 = g.substitute(&|v| (v == var).then(|| Expr::Num(0.0)));
            Some(crate::diff::neg(crate::diff::div(g0, d)))
        })
        .collect()
}

/// 座標を含む積分の中身の、積分の変数 `var` の 2 次式 $q(t)$ が作る山・谷の中心（文書 22 の RC15。#364）。
/// 指数・関数の引数・分母・整数でない累乗の底・累乗の指数にある 2 次式 $q$ のうち、$\partial_t^2 q$ が $t$ も座標も使わず
/// （数とパラメータだけで、今の値が 0 でない）、中心 $c = -\partial_t q(0) / \partial_t^2 q$ も座標を使わないもの
/// （$e^{-(t-5)^2/0.01}$ なら $c = 5$）。見つけた順、同じ中心は 1 つ。
/// 多項式の中の 2 乗（$(t - 1)^2$ だけの中身）は山にならないので入れない。座標で動く中心（$e^{-(t-x)^2}$ の $t = x$）も入れない
/// （区間の端が min・max の式になり、描くときの白丸・細い山の探し（`holes.rs`・`add_narrow_extrema`）が重くなる。0 章の RC15）
pub fn quadratic_peaks(f: &Expr, var: &str, params: &Params) -> Vec<Expr> {
    fn walk(e: &Expr, var: &str, out: &mut Vec<Expr>) {
        if out.len() > 64 {
            return;
        }
        let push = |g: &Expr, out: &mut Vec<Expr>| {
            if g.uses_var(var) && !out.contains(g) {
                out.push(g.clone());
            }
        };
        match e {
            Expr::Bin(BinOp::Div, a, b) => {
                push(b, out);
                walk(a, var, out);
                walk(b, var, out);
            }
            Expr::Bin(BinOp::Pow, a, c) => {
                if !matches!(&**c, Expr::Num(n) if *n >= 0.0 && n.fract() == 0.0) {
                    push(a, out);
                }
                push(c, out);
                walk(a, var, out);
                walk(c, var, out);
            }
            Expr::Bin(_, a, b) => {
                walk(a, var, out);
                walk(b, var, out);
            }
            Expr::Neg(a) => walk(a, var, out),
            Expr::Call(_, args) => {
                for a in args {
                    push(a, out);
                    walk(a, var, out);
                }
            }
            _ => {}
        }
    }
    let mut qs = Vec::new();
    walk(f, var, &mut qs);
    let only_params = |e: &Expr| {
        let mut used = Vec::new();
        e.collect_vars(&mut used);
        used.iter().all(|v| params.contains_key(v.as_str()))
    };
    let mut out: Vec<Expr> = Vec::new();
    for q in &qs {
        let Ok(d1) = crate::diff::diff(q, var) else { continue };
        let Ok(d2) = crate::diff::diff(&d1, var) else { continue };
        if !only_params(&d2) {
            continue;
        }
        let Ok(p) = Program::compile_with(&d2, &[], params) else { continue };
        let mut v = [C::new(0.0, 0.0)];
        p.eval_batch(&[], &mut v);
        let curve = as_real(v[0]);
        if !(curve.is_finite() && curve != 0.0) {
            continue;
        }
        let slope0 = d1.substitute(&|v| (v == var).then(|| Expr::Num(0.0)));
        let center = crate::diff::neg(crate::diff::div(slope0, d2));
        if only_params(&center) && !out.contains(&center) {
            out.push(center);
        }
    }
    out
}

/// 標本の点（`n` 等分。有限の区間は等分、∞ の端は t = a + L s/(1 − s) で写す）
fn sample_points(a: f64, b: f64, n: usize) -> Vec<f64> {
    match (a.is_finite(), b.is_finite()) {
        (true, true) => (0..=n).map(|k| a + (b - a) * k as f64 / n as f64).collect(),
        (true, false) => {
            let l = a.abs().max(1.0);
            (0..n).map(|k| {
                let s = k as f64 / n as f64;
                a + l * s / (1.0 - s)
            }).collect()
        }
        (false, true) => {
            let l = b.abs().max(1.0);
            let mut v: Vec<f64> = (0..n).map(|k| {
                let s = k as f64 / n as f64;
                b - l * s / (1.0 - s)
            }).collect();
            v.reverse();
            v
        }
        (false, false) => {
            let mut v = sample_points(f64::NEG_INFINITY, 0.0, n);
            v.pop();
            v.extend(sample_points(0.0, f64::INFINITY, n));
            v
        }
    }
}

/// 1 変数の式の値（複素数なら NaN）
fn value(p: &Program, t: f64) -> f64 {
    let mut out = [C::new(0.0, 0.0)];
    p.eval_batch(&[&[t]], &mut out);
    as_real(out[0])
}

/// g(m) = 0 で、g(l) ≠ 0・g(r) ≠ 0（l < m < r）のとき、m を含む g = 0 の幅の両端を二分法で詰めて、その真ん中
fn zero_run_center(value: &dyn Fn(f64) -> f64, l: f64, m: f64, r: f64) -> f64 {
    let edge = |mut nonzero: f64, mut zero: f64| {
        for _ in 0..200 {
            let t = 0.5 * (nonzero + zero);
            if t == nonzero || t == zero {
                break;
            }
            if value(t) == 0.0 { zero = t } else { nonzero = t }
        }
        zero
    };
    0.5 * (edge(l, m) + edge(r, m))
}

/// 区間 [a, b]（端は ±∞ でもよい）の中で、被積分関数 `f`（変数 `var`）の区間を分ける点を探す
pub fn find(f: &Expr, var: &str, params: &Params, a: f64, b: f64) -> Found {
    let mut parts = Vec::new();
    collect(f, var, &mut parts);
    let progs: Vec<(Program, Kind)> = parts.iter().filter_map(|(g, kind)| Program::compile_with(g, &[var], params).ok().map(|p| (p, *kind))).collect();
    search(&progs, a, b, SAMPLES, &|p: &Program, xs: &[f64]| xs.iter().map(|&t| value(p, t)).collect(), &value, false)
}

/// 累次積分のいちばん内側の積分の、外側の変数で動く区間を分ける点（#356。$\int_0^1\int_0^1 |x - y|^{-1/2}\,dx\,dy$ の $x = y$）。
/// もとになる式を外側の変数も入れて一度だけ命令列にし、外側の変数の値ごとに [`Moving::find`] で区間の中の点を探す
pub struct Moving {
    parts: Vec<(Program, Kind)>,
    outer: usize,
}

/// [`Moving::find`] の標本の数（外側の変数の値ごとに探すので、1 重の積分の [`SAMPLES`] より少なくする）
const MOVING_SAMPLES: usize = 64;

impl Moving {
    /// 中身 `f`、変数 `names`（外側から。最後が内側の積分の変数）
    pub fn new(f: &Expr, names: &[&str], params: &Params) -> Moving {
        let Some((var, _)) = names.split_last() else { return Moving { parts: Vec::new(), outer: 0 } };
        let mut parts = Vec::new();
        collect(f, var, &mut parts);
        let parts = parts.iter().filter_map(|(g, kind)| Program::compile_with(g, names, params).ok().map(|p| (p, *kind))).collect();
        Moving { parts, outer: names.len() - 1 }
    }

    /// 分ける点のもとになる式が無い（中身がなめらか）
    pub fn is_empty(&self) -> bool {
        self.parts.is_empty()
    }

    /// 外側の変数が `outer` のときの、区間 [a, b] の中の分ける点
    pub fn find(&self, outer: &[f64], a: f64, b: f64) -> Found {
        self.find_with(outer, a, b, false)
    }

    /// [`Moving::find`]。`fine` なら、内側の端・0 のすぐ近く（区間の幅の 10⁻¹² より近く）の点も、丸めで区別できる限り残す
    /// （外側の変数が分ける点の重なる所・分ける点が端から出ていく所のすぐ近くでは、特異点が端から 10⁻¹³ の所にあることがある。#360）
    pub fn find_with(&self, outer: &[f64], a: f64, b: f64, fine: bool) -> Found {
        let n = self.outer;
        let batch = |p: &Program, ts: &[f64]| -> Vec<f64> {
            let cols: Vec<Vec<f64>> = (0..=n).map(|k| if k == n { ts.to_vec() } else { vec![outer[k]; ts.len()] }).collect();
            let inputs: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
            let mut vals = vec![C::new(0.0, 0.0); ts.len()];
            p.eval_batch(&inputs, &mut vals);
            vals.into_iter().map(as_real).collect()
        };
        let one = |p: &Program, t: f64| batch(p, &[t])[0];
        search(&self.parts, a, b, MOVING_SAMPLES, &batch, &one, fine)
    }

    /// 外側の変数（いちばん内側のすぐ外。それより外の変数は `fixed` に決めた値）が [lo, hi] を動くとき、
    /// 内側の分ける点の並びが変わる所（#360）: 分ける点どうし・分ける点と内側の端 `ends(t)` が重なる所と、分ける点の数が変わる所。
    /// $\int_{-1}^1\int_{-1}^1 |x^2 - y^2|^{-1/3}\,dx\,dy$ の $x = \pm y$ は $y = 0$ で重なり、内側の積分の値（外側の中身）は
    /// そこで $|y|^{1/3}$ の形に尖る。外側の積分をそこで分けると、尖りが外側の小区間の端に来て、端の扱いで計算できる。
    /// 外側の区間・内側の端が数で決まらない（∞）ときは探さない（空）
    pub fn merges(&self, fixed: &[f64], ends: &dyn Fn(f64) -> (f64, f64), lo: f64, hi: f64) -> Vec<f64> {
        let (lo, hi) = (lo.min(hi), lo.max(hi));
        if self.parts.is_empty() || fixed.len() + 1 != self.outer || !(lo < hi) || !lo.is_finite() || !hi.is_finite() {
            return Vec::new();
        }
        // 外側の変数が t のときの (分ける点の数, 隣り合う点（内側の端を含む）の間のいちばん狭い幅 ÷ 内側の区間の幅)
        let shape = |t: f64| -> Option<(usize, f64)> {
            let (a, b) = ends(t);
            if !(a.is_finite() && b.is_finite()) || a == b {
                return None;
            }
            let mut outer = fixed.to_vec();
            outer.push(t);
            let (a, b) = (a.min(b), a.max(b));
            let points = self.find(&outer, a, b).points;
            let mut all = vec![a];
            all.extend(&points);
            all.push(b);
            let gap = all.windows(2).map(|w| w[1] - w[0]).fold(f64::INFINITY, f64::min);
            Some((points.len(), gap / (b - a)))
        };
        let n = MOVING_SAMPLES;
        let ts: Vec<f64> = (0..=n).map(|k| lo + (hi - lo) * k as f64 / n as f64).collect();
        let shapes: Vec<Option<(usize, f64)>> = ts.iter().map(|&t| shape(t)).collect();
        let mut out = Vec::new();
        for k in 0..n {
            // 分ける点の数が変わる所を二分法で詰める（y = 0 の標本では ±y が 1 点になる・点が内側の端から出ていく）
            let (Some((c0, _)), Some((c1, _))) = (shapes[k], shapes[k + 1]) else { continue };
            if c0 != c1 {
                let (mut l, mut r) = (ts[k], ts[k + 1]);
                for _ in 0..80 {
                    let m = 0.5 * (l + r);
                    if m == l || m == r {
                        break;
                    }
                    if shape(m).is_some_and(|(c, _)| c == c0) { l = m } else { r = m }
                }
                out.push(0.5 * (l + r));
            }
        }
        for k in 1..n {
            // 幅がはっきり小さくなっていく所（標本の間で重なる）: 黄金分割で幅のいちばん狭い所を詰め、0 に近ければ重なる所
            let (Some((_, g0)), Some((_, g1)), Some((_, g2))) = (shapes[k - 1], shapes[k], shapes[k + 1]) else { continue };
            if !(g1 < g0 && g1 < g2 && g1 <= 0.9 * g0.max(g2)) {
                continue;
            }
            let (mut l, mut r) = (ts[k - 1], ts[k + 1]);
            let (mut best, mut best_gap) = (ts[k], g1);
            let gap = |t: f64| shape(t).map_or(f64::INFINITY, |s| s.1);
            let phi = 0.618_033_988_749_895;
            for _ in 0..160 {
                let (m1, m2) = (r - phi * (r - l), l + phi * (r - l));
                let (h1, h2) = (gap(m1), gap(m2));
                for (m, h) in [(m1, h1), (m2, h2)] {
                    if h < best_gap {
                        (best, best_gap) = (m, h);
                    }
                }
                if h1 <= h2 { r = m2 } else { l = m1 }
                if r - l <= 1e-15 * (hi - lo).max(l.abs()) {
                    break;
                }
            }
            if best_gap <= 1e-9 {
                out.push(best);
            }
        }
        // 分ける点が内側の端から出ていく所は、内側の端から 10⁻¹² ほどの所で点が除かれるので、上の探し方ではその分ずれる。
        // もとになる式を内側の端で計算した値 g(a(t), t)（の符号・整数の部分）が近くで変わるなら、その変わり目を二分法で詰める
        let near = 1e-6 * (hi - lo);
        for x in out.iter_mut() {
            let (l0, r0) = ((*x - near).max(lo), (*x + near).min(hi));
            'refine: for (p, kind) in &self.parts {
                for side in [0, 1] {
                    let h = |t: f64| -> f64 {
                        let (a, b) = ends(t);
                        let e = if side == 0 { a.min(b) } else { a.max(b) };
                        let mut cols: Vec<Vec<f64>> = fixed.iter().map(|&v| vec![v]).collect();
                        cols.push(vec![t]);
                        cols.push(vec![e]);
                        let inputs: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
                        let mut out = [C::new(0.0, 0.0)];
                        p.eval_batch(&inputs, &mut out);
                        let v = as_real(out[0]);
                        if *kind == Kind::Integer { v.floor() } else { v.signum() }
                    };
                    let (hl, hr) = (h(l0), h(r0));
                    if !(hl.is_finite() && hr.is_finite()) || hl == hr {
                        continue;
                    }
                    let (mut l, mut r) = (l0, r0);
                    for _ in 0..80 {
                        let m = 0.5 * (l + r);
                        if m == l || m == r {
                            break;
                        }
                        if h(m) == hl { l = m } else { r = m }
                    }
                    *x = 0.5 * (l + r);
                    break 'refine;
                }
            }
        }
        // 外側の区間の端と、ほぼ同じ所の点を除く（区間の幅に比べてとても小さい点は 0 にそろえる）。内側の分ける点は、
        // 内側の端から 10⁻¹² ほどの所で除かれる（[`search`]）ので、端で重なる点は、黄金分割で端から少し離れた所に見えることがある
        let width = hi - lo;
        let tiny = |x: f64| 1e-9 * width.max(x.abs());
        for x in out.iter_mut() {
            if x.abs() <= 1e-9 * width {
                *x = 0.0;
            }
        }
        out.retain(|&x| x > lo + tiny(lo) && x < hi - tiny(hi));
        out.sort_by(f64::total_cmp);
        out.dedup_by(|x, y| (*x - *y).abs() <= tiny(*y));
        if out.len() > MAX_POINTS {
            out.clear();
        }
        out
    }
}

/// [`find`]・[`Moving::find`] の本体: もとになる式 `parts` の命令列ごとに、`n` 等分の標本の値（`batch`）から g = 0 の所を探す（1 点の値は `one`）
fn search(
    parts: &[(Program, Kind)],
    a: f64,
    b: f64,
    n: usize,
    batch: &dyn Fn(&Program, &[f64]) -> Vec<f64>,
    one: &dyn Fn(&Program, f64) -> f64,
    fine: bool,
) -> Found {
    let (a, b) = (a.min(b), a.max(b));
    let mut found = Found { points: Vec::new(), too_many_singular: false };
    if !(a < b) {
        return found;
    }
    let xs = sample_points(a, b, n);
    let width = if a.is_finite() && b.is_finite() { b - a } else { 1.0 };
    let mut singular = Vec::new();
    let mut other = Vec::new();
    for (p, kind) in parts {
        let value = |p: &Program, t: f64| one(p, t);
        let ys: Vec<f64> = batch(p, &xs);
        let scale = ys.iter().filter(|y| y.is_finite()).fold(0.0f64, |m, y| m.max(y.abs()));
        let target = if *kind == Kind::Singular { &mut singular } else { &mut other };
        for k in 0..xs.len() - 1 {
            let (x0, x1, y0, y1) = (xs[k], xs[k + 1], ys[k], ys[k + 1]);
            if !(y0.is_finite() && y1.is_finite()) {
                continue;
            }
            if *kind == Kind::Integer {
                if y0.floor() != y1.floor() {
                    // 整数をまたぐ所を、二分法で詰める
                    let (mut lo, mut hi, side) = (x0, x1, y0.floor());
                    for _ in 0..80 {
                        let m = 0.5 * (lo + hi);
                        if m == lo || m == hi {
                            break;
                        }
                        if value(p, m).floor() == side { lo = m } else { hi = m }
                    }
                    target.push(0.5 * (lo + hi));
                }
                continue;
            }
            if y0 == 0.0 {
                target.push(x0);
                continue;
            }
            if y0.signum() != y1.signum() && y1 != 0.0 {
                // 符号の変わり目を二分法で詰める
                let (mut lo, mut hi) = (x0, x1);
                for _ in 0..80 {
                    let m = 0.5 * (lo + hi);
                    if m == lo || m == hi {
                        break;
                    }
                    let ym = value(p, m);
                    if !ym.is_finite() {
                        break;
                    }
                    if ym.signum() == y0.signum() { lo = m } else { hi = m }
                }
                target.push(0.5 * (lo + hi));
                continue;
            }
            // 符号が変わらずに 0 に触れる所（t² の 0）: |g| の小さい所を黄金分割で詰める
            if k > 0 && ys[k - 1].is_finite() && y0.abs() <= ys[k - 1].abs() && y0.abs() <= y1.abs() && y0.abs() < 1e-3 * scale {
                let (mut lo, mut hi) = (xs[k - 1], x1);
                let phi = 0.618_033_988_749_895;
                for _ in 0..120 {
                    let (m1, m2) = (hi - phi * (hi - lo), lo + phi * (hi - lo));
                    if value(p, m1).abs() <= value(p, m2).abs() { hi = m2 } else { lo = m1 }
                    if hi - lo <= 1e-15 * width.max(lo.abs()) {
                        break;
                    }
                }
                let m = 0.5 * (lo + hi);
                if value(p, m).abs() <= 1e-10 * scale.max(f64::MIN_POSITIVE) {
                    // 丸めで g がちょうど 0 になる幅がある（1 − cos x は |x| < 1.05 × 10⁻⁸ で 0）: その幅の真ん中にする。
                    // 幅の端で分けると、点の片側だけで中身が ∞ になり、反対側は有限の大きな値で平らになる（#299）
                    let m = if value(p, m) == 0.0 { zero_run_center(&|t| one(p, t), xs[k - 1], m, x1) } else { m };
                    target.push(m);
                }
            }
        }
        if b.is_finite() && ys.last().is_some_and(|y| *y == 0.0) {
            target.push(b);
        }
    }
    // 端と、ほぼ同じ所の点を除く。区間の幅に比べてとても小さい点は 0 にそろえる（二分法で −1e−17 のようになる）
    // `fine` なら、端の数の ulp の 16 倍・二分法の詰め方（区間の幅の 2⁻⁸⁶ ほど）まで
    let (near, zero) = if fine { (16.0 * f64::EPSILON, 1e-24) } else { (1e-12, 1e-12) };
    let tiny = |x: f64| near * width.max(x.abs());
    // `fine` のとき、x と y が区別できる（間が ulp の 16 倍より広い）か
    let apart = |x: f64, y: f64| (x - y).abs() > near * x.abs().max(y.abs());
    let clean = |mut v: Vec<f64>| -> Vec<f64> {
        for x in v.iter_mut() {
            if x.abs() <= zero * width {
                *x = 0.0;
            }
        }
        if fine {
            v.retain(|&x| x > a && x < b && apart(x, a) && apart(x, b));
            v.sort_by(f64::total_cmp);
            v.dedup_by(|x, y| !apart(*x, *y));
        } else {
            v.retain(|&x| x > a + tiny(a) && x < b - tiny(b));
            v.sort_by(f64::total_cmp);
            v.dedup_by(|x, y| (*x - *y).abs() <= tiny(*y));
        }
        v
    };
    let singular = clean(singular);
    if singular.len() > MAX_POINTS {
        found.too_many_singular = true;
        return found;
    }
    let mut all = singular.clone();
    all.extend(clean(other));
    let mut all = clean(all);
    if all.len() > MAX_POINTS {
        // 飛ぶ・折れる所が多すぎる（floor を長い区間で積分した）: 発散しうる点だけで分ける
        all = singular;
    }
    found.points = all;
    found
}
