//! 複素平面の経路（`docs/plan-locus-complex-integral.md` の Z1）。
//!
//! 複素積分 $\int_C f(z)\,dz$ を、経路 $C$ を媒介変数 $t$ で書いた片 $\gamma_k(t)$（$a_k \le t \le b_k$）に分けて、
//! 1 変数の積分の和 $\sum_k \int_{a_k}^{b_k} f(\gamma_k(t))\,\gamma_k'(t)\,dt$ に落とす（`|dz|` なら $\lvert\gamma_k'(t)\rvert$）。
//! $\gamma'$ は記号微分（[`crate::diff::diff`]）。経路の読み取り（どの書き方が複素数の経路か）は、定義・パラメータの値が要るので
//! 展開の段（`expand.rs` の `complex_path`）で行い、ここでは経路の形から片を作るだけ。
//!
//! 経路の書き方（計算エンジンの文字列。`latex.ts` が写す）:
//! - 円 `@intset(z, abs(z − a) = r; {d_z})(f)`: $\gamma(t) = a + r e^{it}$、$0 \le t \le 2\pi$（反時計回り）
//! - 媒介変数 `@intset(e^(it), 0 ≤ t ≤ 2π; {d_z})(f)`
//! - 線分 `@int(z, a, b)(f)`（端が複素数）・`@intset(z, a ≤ z ≤ b; {d_z})(f)`（端が複素数）
//! - 折れ線 `@intset([z₀, z₁, …]; {d_z})(f)`
//! - 名前で定義した経路 `@intset({gamma}; {d_z})(f)`（`γ(t) = …` の定義。範囲は $0 \le t \le 2\pi$）
//! - 弧長 `|dz|` は印 `{absd_z}`
//!
//! ## 特異点を探す（Z2。Z3 の留数・回転数、Z4 の印がつなぐ所。中身はこのファイルの最後の 1 か所）
//!
//! - [`near_path`]`(f: &Expr, var: &str, c: &Contour, params: &Params) -> Option<Vec<NearSingularity>>`:
//!   経路 `c` の近くにある、式 `f`（複素数の変数 `var` の式。展開した後のもの）の特異点。経路からの距離の順。
//!   `f` か経路を数にできない（座標など、パラメータ以外の文字を使う）ときは None（探せない）
//! - [`singularities`]`(f: &Expr, var: &str, params: &Params, seeds: &[C], scale: f64) -> Option<Vec<Singularity>>`:
//!   種の点 `seeds` から探す形（経路が無いとき。留数の半径 ρ を決める「a の周りのほかの特異点」は、a の周りの点を種にする）。
//!   `scale` は長さの目安（まとめる距離 $10^{-9}$ scale・確かめる円の半径 $10^{-3}$ scale・種から 0.5 scale より遠くへは行かない）
//! - 返す型: [`Singularity`] `{ z: C, kind: SingularKind }`。[`SingularKind`] は `Pole(m)`（m 位の極）か
//!   `Other`（真性特異点・分岐点・正則でない関数の特異点か、極かどうか確かめられなかったもの）。
//!   [`NearSingularity`] `{ s: Singularity, piece: usize, t: f64, dist: f64, on_path: bool, rounding: f64 }`（一番近い経路の点の片の番号・
//!   媒介変数・距離。`on_path` は距離 ≤ [`ON_PATH`]（$10^{-10}$）× 経路の長さ。`rounding` はその特異点のために積分の値に出うる丸めの誤差の目安）
//! - [`Traced`]`::new(c, params) -> Option<Traced>`: 経路を数にしたもの（`pieces[k].points` に (t, γ(t)) の 513 点、`length`、
//!   `at(片, t)`、`closest(s) -> (片, t, 距離)`）。回転数・描き方の点の列に使える
//! - [`seam_terms`]`(f, var, c, params, arc) -> Option<C>`: 片のつなぎ目・閉じた経路の始めと終わりの、t の丸めの隙間（$10^{-16}$）を閉じる項
//!   （特異点がつなぎ目の近くにあると、隙間の分 $10^{-16}/\delta^m$ が抜ける。`contour_integral` が積分の値に足す）
//!
//! 探し方: 経路の点の列で |f| が両隣より大きい点（大きい順に 32 個）と、そこから法線の向きに ±(長さの 1/64) ずらした点を種にして、
//! $g = 1/f$ の零点を複素数のニュートン法で探し、周りの 3 つの円（半径 r, r/4, r/16）の上の |f| の比 $4^m$ で極と位数を確かめる。
//! 見つかるのは $g = 1/f$ がニュートン法で 0 に収束する特異点（極）と、種がちょうど乗った点だけ。
//! 真性特異点（$e^{1/z}$ の 0）・分岐点（$1/\sqrt z$ の 0）は、種がちょうど乗らない限り見つからない（Z3 で留数を出す点は、利用者が書く）。
//! 積分（`expand.rs` の `contour_integral`）は、経路の上の極を誤りにし、近くの特異点の t で区間を分ける。
//! 見つからなかった特異点は、適応型の求積（`quad::integrate_split_c`）の端の検査・誤差の見積もりで「…の近くに特異点がある可能性」の誤りになる

use crate::diff::{add, diff, div, mul, sub};
use crate::functions::Func;
use crate::parser::{Constant, Expr};

/// 経路の媒介変数の名前（利用者が書けない名前。被積分関数の中の `t` とぶつからない）
pub const PATH_VAR: &str = "#t";

/// 複素積分の変数（`dz` の z）。範囲の積分（`@intset`）では、経路が複素数の書き方のときだけ、z を座標ではなく束縛変数にする
pub const COMPLEX_VAR: &str = "z";

/// 別の z がある複素積分の印（積分の文字が w なら `mode:inner_w`。w は `#w`。[`lettered`]）と、その $\lvert dw\rvert$ の形
pub(crate) const INNER: &str = "mode:inner_";
const INNER_ARC: &str = "mode:absinner_";

/// z でない文字の複素積分 $\oint_{\lvert w\rvert=1}\frac{dw}w$（文書 36 の RG9）の、積分の文字を z にそろえる。積分の文字は中だけの名前なので、
/// 円や等式の曲線の条件（$\lvert w-a\rvert=r$・$\lvert w-1\rvert+\lvert w+1\rvert=4$）・折れ線・名前の経路のときに限る。条件か中身に別の z がある
/// （$\oint_{\lvert w\rvert=1}\oint_{\lvert z\rvert=1}\frac{dz\,dw}{zw}$・$f(z)=\frac1{2\pi i}\oint_{\lvert w-z\rvert=1}\frac{f(w)}{w-z}dw$）なら、
/// 関数の引数の z と混ざらないよう、w を `#w` にして印 `inner_w` を付け、経路を読むときに直す（`expand.rs` の `lettered_path`）。`args` は `@intset` の引数
pub(crate) fn lettered(args: &mut [Expr]) {
    let marks: Vec<usize> = (1..args.len().saturating_sub(1)).filter(|k| matches!(&args[*k], Expr::Op { op, .. } if op.starts_with("mode:"))).collect();
    let [mark] = marks.as_slice() else { return };
    let Expr::Op { op, .. } = &args[*mark] else { return };
    let Some((head, v)) = ["mode:d_", "mode:absd_"].iter().find_map(|h| Some((*h, op.strip_prefix(h)?.to_string()))) else { return };
    // d の後の印の字（s・A・V は弧長・面積・体積。x・y は座標）
    if v.is_empty() || matches!(v.as_str(), "x" | "y" | "z" | "s" | "S" | "A" | "V" | "r" | "t") {
        return;
    }
    // 複素数の文字として使っている等式（|w − a| = r・|w − 1| + |w + 1| = 4・Re w = 0）
    fn complex_use(e: &Expr, v: &str) -> bool {
        match e {
            Expr::Call(f, a) => (matches!(f, Func::Abs | Func::Re | Func::Im | Func::Conj | Func::Arg) && a.iter().any(|a| a.uses_var(v))) || a.iter().any(|a| complex_use(a, v)),
            Expr::Bin(_, a, b) => complex_use(a, v) || complex_use(b, v),
            Expr::Neg(a) => complex_use(a, v),
            _ => false,
        }
    }
    let curve = |a: &Expr| matches!(a, Expr::Op { op, args } if op == "rel:=" && args.len() == 2 && args.iter().any(|s| complex_use(s, &v)));
    let path = match &args[0] {
        Expr::Var(p) if *p == v => args[1..args.len() - 1].iter().any(curve),
        Expr::Var(_) | Expr::List(..) => args.len() == 3,
        _ => false,
    };
    if !path {
        return;
    }
    let mark = *mark;
    let (op, name) = if args.iter().any(|a| a.uses_var(COMPLEX_VAR)) {
        (format!("{}{v}", if head == "mode:d_" { INNER } else { INNER_ARC }), format!("#{v}"))
    } else {
        (format!("{head}{COMPLEX_VAR}"), COMPLEX_VAR.to_string())
    };
    args[mark] = Expr::Op { op, args: Vec::new() };
    for a in args.iter_mut() {
        *a = a.substitute(&|n| (n == v).then(|| Expr::Var(name.clone())));
    }
}

/// 経路の 1 片: $\gamma(t)$（`var` の式）と $\gamma'(t)$、範囲 $a \le t \le b$（端はパラメータを使ってよい式）
#[derive(Debug, Clone)]
pub struct Piece {
    pub gamma: Expr,
    pub dgamma: Expr,
    pub var: String,
    pub a: Expr,
    pub b: Expr,
}

/// 経路の形（説明と、後の段階（Z2〜Z4）の描き方のため）
#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    /// 円 $\lvert z - a\rvert = r$（反時計回り）
    Circle,
    /// 媒介変数で書いた曲線
    Param,
    /// 線分
    Segment,
    /// 折れ線（点の数）
    Polyline(usize),
    /// 名前で定義した経路
    Named(String),
    /// 等式で書いた曲線（[`crate::level_curve`]。輪・弧の数）
    Level(usize),
}

#[derive(Debug, Clone)]
pub struct Contour {
    pub pieces: Vec<Piece>,
    pub shape: Shape,
}

impl Contour {
    /// 向きを逆にした経路 $-C$: 片を逆の順に、$\gamma(a+b-t)$ で
    pub fn reversed(mut self) -> Contour {
        self.pieces.reverse();
        for p in &mut self.pieces {
            let back = add(add(p.a.clone(), p.b.clone()), mul(n(-1.0), var()));
            let turn = |e: &Expr| e.substitute(&|v: &str| (v == p.var).then(|| back.clone()));
            let (gamma, slope) = (turn(&p.gamma), mul(n(-1.0), turn(&p.dgamma)));
            (p.gamma, p.dgamma) = (gamma, slope);
        }
        self
    }
}

/// 経路の名前の表示（`gamma` → γ・`C1` → C_1。文言に出すため）
pub fn name_label(name: &str) -> String {
    const CAPITAL: &[(&str, &str)] = &[("Gamma", "Γ"), ("Omega", "Ω"), ("Delta", "Δ"), ("Sigma", "Σ"), ("Phi", "Φ"), ("Psi", "Ψ"), ("Lambda", "Λ"), ("Theta", "Θ")];
    // gamma2 → γ_2・Gamma_R → Γ_R
    let n = crate::expand::screen_name(name);
    let (head, rest) = n.split_at(n.find('_').unwrap_or(n.len()));
    CAPITAL.iter().find(|(k, _)| *k == head).map_or(n.clone(), |(_, v)| format!("{v}{rest}"))
}

fn n(v: f64) -> Expr {
    Expr::Num(v)
}

fn i() -> Expr {
    Expr::Const(Constant::I)
}

fn var() -> Expr {
    Expr::Var(PATH_VAR.into())
}

/// $\gamma$（`PATH_VAR` の式）から片を作る（$\gamma'$ は記号微分）
pub fn piece(gamma: Expr, a: Expr, b: Expr) -> Result<Piece, String> {
    let dgamma = diff(&gamma, PATH_VAR)?;
    Ok(Piece { gamma, dgamma, var: PATH_VAR.into(), a, b })
}

/// 円 $\lvert c z + d\rvert = r$（`arg` は $c z + d$、`zvar` の 1 次式）。$c z + d = r e^{it}$ を解いて
/// $\gamma(t) = (r e^{it} - d) / c$、$0 \le t \le 2\pi$（$c$ で割っても向きは変わらないので反時計回り）。
/// `arg` が `zvar` の 1 次式でなければ None
pub fn circle(arg: &Expr, r: &Expr, zvar: &str) -> Result<Option<Contour>, String> {
    if !arg.uses_var(zvar) || r.uses_var(zvar) {
        return Ok(None);
    }
    let Ok(c) = diff(arg, zvar) else { return Ok(None) };
    if c.uses_var(zvar) || matches!(c, Expr::Num(v) if v == 0.0) {
        return Ok(None);
    }
    let d = arg.substitute(&|v: &str| (v == zvar).then(|| n(0.0)));
    let unit = Expr::Call(Func::Exp, vec![mul(i(), var())]);
    let gamma = div(sub(mul(r.clone(), unit), d), c);
    Ok(Some(Contour { pieces: vec![piece(gamma, n(0.0), mul(n(2.0), Expr::Const(Constant::Pi)))?], shape: Shape::Circle }))
}

/// 線分 $\gamma(t) = p + t(q - p)$、$0 \le t \le 1$
fn segment_piece(p: &Expr, q: &Expr) -> Result<Piece, String> {
    piece(add(p.clone(), mul(var(), sub(q.clone(), p.clone()))), n(0.0), n(1.0))
}

/// 折れ線（点が 2 つなら線分）
pub fn polyline(points: &[Expr]) -> Result<Contour, String> {
    if points.len() < 2 {
        return Err("折れ線の経路には、点を 2 つ以上並べてください（例: 0 → 1 → 1 + i）".into());
    }
    let pieces = points.windows(2).map(|w| segment_piece(&w[0], &w[1])).collect::<Result<_, _>>()?;
    let shape = if points.len() == 2 { Shape::Segment } else { Shape::Polyline(points.len()) };
    Ok(Contour { pieces, shape })
}

/// 媒介変数で書いた経路 $\gamma(t)$（`t` は利用者の名前。`PATH_VAR` に付け替える）
pub fn param(gamma: &Expr, t: &str, a: Expr, b: Expr, shape: Shape) -> Result<Contour, String> {
    let g = gamma.substitute(&|v: &str| (v == t).then(var));
    Ok(Contour { pieces: vec![piece(g, a, b)?], shape })
}

/// 等式で書いた曲線をたどった道（[`crate::level_curve::trace`]）の、多項式の片の列
pub fn level(paths: &[crate::level_curve::Path]) -> Contour {
    let poly = |coef: &[C]| -> Expr {
        let num = |c: &C| if c.im == 0.0 { n(c.re) } else { add(n(c.re), mul(n(c.im), i())) };
        let mut it = coef.iter().rev();
        let first = it.next().map_or_else(|| n(0.0), num);
        it.fold(first, |s, c| add(mul(s, var()), num(c)))
    };
    let pieces = paths
        .iter()
        .flat_map(|p| &p.segs)
        .map(|s| {
            let slope: Vec<C> = s.coef.iter().enumerate().skip(1).map(|(k, c)| c * k as f64).collect();
            Piece { gamma: poly(&s.coef), dgamma: poly(&slope), var: PATH_VAR.into(), a: n(-1.0), b: n(1.0) }
        })
        .collect();
    Contour { pieces, shape: Shape::Level(paths.len()) }
}

/// 片の端の列（始め, 終わり）が、閉じた輪いくつかになっているか（`tol` より近い端は同じ点）。
/// 輪が 2 つ以上の経路（$\lvert z^2-1\rvert=\frac12$）では、次の片が続かない所で新しい輪が始まる
pub fn all_closed(ends: &[(C, C)], tol: f64) -> bool {
    let Some(&(mut start, _)) = ends.first() else { return false };
    for (k, (_, to)) in ends.iter().enumerate() {
        let next = ends.get(k + 1).map(|e| e.0);
        if next.is_some_and(|n| (n - to).norm() <= tol) {
            continue;
        }
        if (to - start).norm() > tol {
            return false;
        }
        if let Some(n) = next {
            start = n;
        }
    }
    true
}

/// 片ごとの中身 $f(\gamma(t))\,\gamma'(t)$（`arc` なら $f(\gamma(t))\,\lvert\gamma'(t)\rvert$）。`body` は展開した後の式で、
/// `zvar` を $\gamma(t)$ に置き換える（`conj(z)`・`re(z)`・`abs(z)` もそのまま置き換えれば意味が合う）
pub fn integrand(c: &Contour, body: &Expr, zvar: &str, arc: bool) -> Vec<(Expr, Expr, Expr)> {
    c.pieces
        .iter()
        .map(|p| {
            let f = body.substitute(&|v: &str| (v == zvar).then(|| p.gamma.clone()));
            let d = if arc { Expr::Call(Func::Abs, vec![p.dgamma.clone()]) } else { p.dgamma.clone() };
            (mul(f, d), p.a.clone(), p.b.clone())
        })
        .collect()
}

// ---- 経路の近く・上の特異点（文書 6 の Z2。Z3 の留数・回転数、Z4 の印も使う。使い方は頭の説明） ----

use crate::eval::{Params, Program};
use num_complex::Complex64 as C;

/// 特異点が経路の上にあるとみなす距離（経路の長さに対する比）。これより近い極は「経路の上の特異点」の誤り
pub const ON_PATH: f64 = 1e-10;

/// 特異点の種類
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SingularKind {
    /// 極。位数 m ≥ 1（$z_0$ の周りの小さな円の上で、|f| が半径の −m 乗に比例する）
    Pole(u32),
    /// 極ではない特異点（真性特異点・分岐点・正則でない関数の特異点）か、極かどうかを確かめられなかったもの
    Other,
}

/// 見つけた特異点
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Singularity {
    pub z: C,
    pub kind: SingularKind,
}

/// 経路の近くの特異点（[`near_path`] の結果）: 特異点と、それに一番近い経路の点（片の番号・媒介変数 t）・その距離
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NearSingularity {
    pub s: Singularity,
    pub piece: usize,
    pub t: f64,
    pub dist: f64,
    /// 経路の上（距離 ≤ [`ON_PATH`] × 経路の長さ）
    pub on_path: bool,
    /// この特異点のために積分の値に出うる、丸めの誤差の目安 $4\,\lvert f(\gamma(t))\gamma'(t)\rvert\,\varepsilon \max(\lvert a\rvert, \lvert b\rvert)$
    /// （求積の点 t は片の端の大きさの ε 倍の間隔でしか置けないので、特異点に一番近い所の大きな値が、その分ずれた点で計算される。
    /// 円 |z| = 1 の始点の近くの 2 位の極（距離 10⁻⁵）で 10⁻⁵ 程度）
    pub rounding: f64,
}

/// 数にした経路の 1 片
pub struct TracedPiece {
    gamma: Program,
    dgamma: Program,
    pub a: f64,
    pub b: f64,
    /// 細かく取った点 (t, γ(t))（[`TRACE_STEPS`] 等分）
    pub points: Vec<(f64, C)>,
}

/// 数にした経路（片ごとの γ・γ′ の Program、範囲の両端の値、点の列）
pub struct Traced {
    pub pieces: Vec<TracedPiece>,
    /// 経路の長さ（点の列の折れ線の長さ）
    pub length: f64,
}

/// 経路の片を細かく取る数
pub const TRACE_STEPS: usize = 512;

fn eval1(p: &Program, t: f64) -> C {
    let mut o = [C::new(0.0, 0.0)];
    p.eval_batch(&[&[t]], &mut o);
    o[0]
}

fn c_finite(v: C) -> bool {
    v.re.is_finite() && v.im.is_finite()
}

impl Traced {
    /// 経路を数にする。範囲の端・γ が、座標などパラメータ以外の文字を使う（値が 1 つに決まらない）ときは None
    pub fn new(c: &Contour, params: &Params) -> Option<Traced> {
        let mut pieces = Vec::with_capacity(c.pieces.len());
        let mut length = 0.0;
        for p in &c.pieces {
            let end = |e: &Expr| -> Option<f64> {
                let prog = Program::compile_with(e, &[], params).ok()?;
                let mut o = [C::new(0.0, 0.0)];
                prog.eval_batch(&[], &mut o);
                (o[0].im == 0.0 && o[0].re.is_finite()).then_some(o[0].re)
            };
            let (a, b) = (end(&p.a)?, end(&p.b)?);
            let gamma = Program::compile_with(&p.gamma, &[p.var.as_str()], params).ok()?;
            let dgamma = Program::compile_with(&p.dgamma, &[p.var.as_str()], params).ok()?;
            // 等式の曲線の片は短い（曲がりの小さい弧ごと）ので、点は少なくてよい
            let steps = if matches!(c.shape, Shape::Level(_)) { 48 } else { TRACE_STEPS };
            let ts: Vec<f64> = (0..=steps).map(|k| a + (b - a) * k as f64 / steps as f64).collect();
            let mut zs = vec![C::new(0.0, 0.0); ts.len()];
            gamma.eval_batch(&[&ts], &mut zs);
            if !zs.iter().all(|z| c_finite(*z)) {
                return None;
            }
            length += zs.windows(2).map(|w| (w[1] - w[0]).norm()).sum::<f64>();
            pieces.push(TracedPiece { gamma, dgamma, a, b, points: ts.into_iter().zip(zs).collect() });
        }
        Some(Traced { pieces, length })
    }

    /// 片 `piece` の t での点 γ(t)
    pub fn at(&self, piece: usize, t: f64) -> C {
        eval1(&self.pieces[piece].gamma, t)
    }

    /// 点 s に一番近い経路の点の (片の番号, t, 距離)。点の列で一番近い点を探し、その両隣の間で
    /// $\operatorname{Re}((\gamma(t) - s)\overline{\gamma'(t)}) = 0$（距離の 2 乗の微分）を二分法で詰める
    /// （距離の 2 乗の最小を探すより正確: 経路の上の点の距離が $10^{-16}$ の桁まで 0 になる）
    pub fn closest(&self, s: C) -> (usize, f64, f64) {
        let mut best = (0, 0, f64::INFINITY);
        for (k, p) in self.pieces.iter().enumerate() {
            for (j, (_, z)) in p.points.iter().enumerate() {
                let d = (z - s).norm();
                if d < best.2 {
                    best = (k, j, d);
                }
            }
        }
        let (k, j, _) = best;
        let p = &self.pieces[k];
        let n = p.points.len() - 1;
        let (lo, hi) = (p.points[j.saturating_sub(1)].0, p.points[(j + 1).min(n)].0);
        let phi = |t: f64| ((eval1(&p.gamma, t) - s) * eval1(&p.dgamma, t).conj()).re;
        let dist = |t: f64| (eval1(&p.gamma, t) - s).norm();
        // 向き（a > b の範囲もある）に合わせて、φ が負から正に変わる区間を作る
        let (mut l, mut h) = if lo <= hi { (lo, hi) } else { (hi, lo) };
        let (fl, fh) = (phi(l), phi(h));
        let mut cands = vec![p.points[j].0, l, h];
        if fl < 0.0 && fh > 0.0 {
            for _ in 0..80 {
                let m = 0.5 * (l + h);
                if m <= l || m >= h {
                    break;
                }
                if phi(m) < 0.0 { l = m } else { h = m }
            }
            cands.push(0.5 * (l + h));
        } else {
            // 角・端の近く: 細かく取った点で一番近い所
            cands.extend((1..64).map(|q| l + (h - l) * q as f64 / 64.0));
        }
        let (t, d) = cands.into_iter().map(|t| (t, dist(t))).fold((p.points[j].0, f64::INFINITY), |acc, x| if x.1 < acc.1 { x } else { acc });
        (k, t, d)
    }
}

/// 特異点を探す式（`var` を $x + iy$ に置き換えて、2 つの実数の変数の Program にしたもの）
struct Field {
    prog: Program,
}

const FX: &str = "#sx";
const FY: &str = "#sy";

impl Field {
    fn new(f: &Expr, var: &str, params: &Params) -> Option<Field> {
        let z = add(Expr::Var(FX.into()), mul(i(), Expr::Var(FY.into())));
        let fz = f.substitute(&|v: &str| (v == var).then(|| z.clone()));
        Some(Field { prog: Program::compile_with(&fz, &[FX, FY], params).ok()? })
    }

    fn at(&self, z: C) -> C {
        let mut o = [C::new(0.0, 0.0)];
        self.prog.eval_batch(&[&[z.re], &[z.im]], &mut o);
        o[0]
    }

    fn many(&self, zs: &[C]) -> Vec<C> {
        let (xs, ys): (Vec<f64>, Vec<f64>) = zs.iter().map(|z| (z.re, z.im)).unzip();
        let mut o = vec![C::new(0.0, 0.0); zs.len()];
        self.prog.eval_batch(&[&xs, &ys], &mut o);
        o
    }
}

/// $g = 1/f$ の零点を、複素数のニュートン法 $z \leftarrow z - m\,g(z)/g'(z)$ で探す（m は極の位数。分からなければ 1。
/// m ≥ 2 の極にも 1 で収束するが、遅い）。$g'$ は中心差分 $(g(z + h) - g(z - h))/2h$（正則なら向きによらない）で、h は直前の歩幅の
/// $10^{-3}$ 倍（極に近づいても差分の誤差が歩幅より小さい）。f の値が数でない点に着いたら、その点を返す（特異点の上にちょうど乗った。
/// 本当に特異点かは [`classify`] で確かめる）。f = 0（零点）・種から `reach` より遠くへ行く・収束しないときは None。
///
/// `slope` なら、$1/f$ の代わりに $g = 1/f'$ の零点（m 位の極で m + 1 重）を $z \leftarrow z + (m + 1)\,f'/f''$ で探す
/// （$f'$・$f''$ は中心差分）。$f = c + \varepsilon/(z - a)$ のように定数の項が極の部分より大きいと、$1/f$ は $\lvert z - a\rvert < \varepsilon$ の
/// 外でニュートン法が収束しないが、微分で定数の項が消えるので、1 位の極なら 1 歩で着く（#309）
fn newton(field: &Field, seed: C, scale: f64, m: f64, reach: f64, iters: usize, slope: bool) -> Option<C> {
    let mut z = seed;
    let mut step = 1e-3 * scale;
    let mut last = f64::INFINITY;
    for _ in 0..iters {
        let f0 = field.at(z);
        if !c_finite(f0) {
            return Some(z);
        }
        if f0.norm() == 0.0 && !slope {
            return None;
        }
        let size = z.norm() + scale;
        let h = (1e-3 * step).clamp(1e-15 * size, 1e-6 * size);
        let (fp, fm) = (field.at(z + h), field.at(z - h));
        if !c_finite(fp) || !c_finite(fm) {
            return Some(z);
        }
        let dz = if slope {
            let d1 = (fp - fm) / (2.0 * h);
            let d2 = (fp - 2.0 * f0 + fm) / (h * h);
            -(m + 1.0) * d1 / d2
        } else {
            if fp.norm() == 0.0 || fm.norm() == 0.0 {
                return None;
            }
            let dg = (1.0 / fp - 1.0 / fm) / (2.0 * h);
            m * (1.0 / f0) / dg
        };
        if !c_finite(dz) {
            return None;
        }
        z -= dz;
        if (z - seed).norm() > reach {
            return None;
        }
        last = dz.norm();
        if last <= 1e-14 * size {
            return Some(z);
        }
        step = last;
    }
    // 位数の高い極（ゆっくり収束する）: 最後の歩幅が十分小さければ採る（位数を知った後で [`search`] が詰め直す）
    (last <= 1e-9 * (z.norm() + scale)).then_some(z)
}

/// 点 z₀ が特異点か・その種類。半径 r, r/4, r/16 の円の上の 16 点の |f| の平均 M の比 $4^m$ から位数 m を見積もり、
/// 3 つの円でそろった整数 m ≥ 1 で、いちばん小さい円の上で |f| がほぼ一定なら極。|f| が大きくなっていくが極の形でなければ Other。
/// 大きくならなければ特異点ではない（None。取り除ける特異点 sin z / z の 0 など）
fn classify(field: &Field, z0: C, r: f64) -> Option<SingularKind> {
    let ring = |r: f64| -> Vec<C> {
        let zs: Vec<C> = (0..16).map(|k| z0 + C::from_polar(r, 0.1 + std::f64::consts::TAU * k as f64 / 16.0)).collect();
        field.many(&zs)
    };
    let rings: Vec<Vec<C>> = [r, r / 4.0, r / 16.0].iter().map(|&r| ring(r)).collect();
    let counts: Vec<usize> = rings.iter().map(|v| v.iter().filter(|f| c_finite(**f)).count()).collect();
    let mean = |v: &[C]| v.iter().filter(|f| c_finite(**f)).map(|f| f.norm()).sum::<f64>() / v.len() as f64;
    let biggest = |v: &[C]| v.iter().filter(|f| c_finite(**f)).fold(0.0f64, |m, f| m.max(f.norm()));
    if counts.iter().any(|&c| c == 0) {
        // 周りで値が出ない（複素数の引数に対応していない関数を、実軸から外して計算した）: 特異点かどうか分からないので採らない
        return None;
    }
    if counts.iter().any(|&c| c < 16) {
        // 小さな円の上の一部で値が数でない: 円を小さくするほど数でない点が増えるか、|f| が大きくなっていくなら特異点
        // （真性特異点 e^{1/z} の近くで大きくなりすぎる）
        return (counts[2] < counts[0] || biggest(&rings[2]) > 2.0 * biggest(&rings[0])).then_some(SingularKind::Other);
    }
    let (m0, m1, m2) = (mean(&rings[0]), mean(&rings[1]), mean(&rings[2]));
    if !(m0 > 0.0 && m1 > 0.0 && m2 > 0.0) {
        return None;
    }
    if let Some(m) = pole_order(&rings) {
        return Some(SingularKind::Pole(m));
    }
    // 留数の小さい極（1 + 10⁻³/(z − 0.5)）は、確かめる円の上で極の部分が定数の項より小さく、|f| の比が 4^m にならない（#309）。
    // 円ごとに 16 点の平均（ローラン展開の定数の項 $a_0$。16 等分の点の上で $(z - z_0)^k$ の平均は、k が 16 の倍数でなければ 0）を引いた
    // |f − a₀| で、もう一度位数を見る
    let centred: Vec<Vec<C>> = rings
        .iter()
        .map(|v| {
            let c = v.iter().sum::<C>() / v.len() as f64;
            v.iter().map(|f| f - c).collect()
        })
        .collect();
    if let Some(m) = pole_order(&centred) {
        return Some(SingularKind::Pole(m));
    }
    (m2 > 2.0 * m0).then_some(SingularKind::Other)
}

/// 半径 r, r/4, r/16 の円の上の値から、極の位数 m（|f| の平均の比が 3 つの円でそろって $4^m$、いちばん小さい円の上で |f| がほぼ一定）。
/// 極の形でなければ None
fn pole_order(rings: &[Vec<C>]) -> Option<u32> {
    let mean = |v: &[C]| v.iter().map(|f| f.norm()).sum::<f64>() / v.len() as f64;
    let (m0, m1, m2) = (mean(&rings[0]), mean(&rings[1]), mean(&rings[2]));
    if !(m0 > 0.0 && m1 > 0.0 && m2 > 0.0) {
        return None;
    }
    let (o1, o2) = ((m1 / m0).log(4.0), (m2 / m1).log(4.0));
    let k = o2.round();
    let least = rings[2].iter().fold(f64::INFINITY, |m, f| m.min(f.norm()));
    let biggest = rings[2].iter().fold(0.0f64, |m, f| m.max(f.norm()));
    ((1.0..=16.0).contains(&k) && (o1 - k).abs() < 0.1 && (o2 - k).abs() < 0.02 && biggest <= 1.5 * least).then_some(k as u32)
}

/// 種の点からニュートン法で特異点を探し、近い点（`scale` の $10^{-9}$ 倍）をまとめ、[`classify`] で確かめる
fn search(field: &Field, seeds: &[C], scale: f64) -> Vec<Singularity> {
    let reach = 0.5 * scale;
    let mut found: Vec<C> = Vec::new();
    for &s in seeds {
        // 1/f で着かなければ 1/f′ で（留数の小さい極が定数の項に隠れている。#309）
        if let Some(z) = newton(field, s, scale, 1.0, reach, 100, false).or_else(|| newton(field, s, scale, 1.0, reach, 100, true)) {
            if !found.iter().any(|w| (w - z).norm() <= 1e-9 * scale) {
                found.push(z);
            }
        }
    }
    let mut out: Vec<Singularity> = Vec::new();
    for (k, &z) in found.iter().enumerate() {
        // 確かめる円の半径: 長さの目安の 10⁻³ 倍か、ほかの候補までの距離の 1/4 の小さい方
        let other = found.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, w)| (w - z).norm()).fold(f64::INFINITY, f64::min);
        let r = (1e-3 * scale).min(0.25 * other);
        let Some(kind) = classify(field, z, r) else { continue };
        // 位数 m ≥ 2 の極は、m を使ったニュートン法で詰め直す（2 乗で収束する）
        let z = match kind {
            SingularKind::Pole(m) if m >= 2 => newton(field, z, scale, m as f64, r, 30, false).or_else(|| newton(field, z, scale, m as f64, r, 30, true)).unwrap_or(z),
            _ => z,
        };
        if !out.iter().any(|s| (s.z - z).norm() <= 1e-9 * scale) {
            out.push(Singularity { z, kind });
        }
    }
    out
}

/// 式 `f`（複素数の変数 `var` の式。展開した後のもの）の特異点を、種の点 `seeds` からニュートン法で探す。
/// `scale` は長さの目安（収束の判定・まとめる距離・確かめる円の半径に使う。経路の長さなど）。
/// f を $x + iy$ の 2 変数の Program にできない（座標など、パラメータ以外の文字を使う）ときは None
pub fn singularities(f: &Expr, var: &str, params: &Params, seeds: &[C], scale: f64) -> Option<Vec<Singularity>> {
    if !(scale > 0.0 && scale.is_finite()) {
        return None;
    }
    let field = Field::new(f, var, params)?;
    Some(search(&field, seeds, scale))
}

/// 経路 `c` の近くにある、式 `f`（変数 `var`）の特異点。種は、経路の点の列で |f| が両隣より大きい点（数でない点を含む。大きい順に 32 個まで）と、
/// そこから法線の向きに ±(経路の長さの 1/64) ずらした点。結果は経路からの距離の順。
/// 経路か f を数にできないときは None（探せない。呼ぶ側は今の適応型の求積のまま、値が有限でなければ誤りにする）
pub fn near_path(f: &Expr, var: &str, c: &Contour, params: &Params) -> Option<Vec<NearSingularity>> {
    let traced = Traced::new(c, params)?;
    let scale = traced.length;
    if !(scale > 0.0 && scale.is_finite()) {
        return None;
    }
    let field = Field::new(f, var, params)?;
    // 種の候補 (|f|, 点, 法線)
    let mut peaks: Vec<(f64, C, C)> = Vec::new();
    for p in &traced.pieces {
        let zs: Vec<C> = p.points.iter().map(|(_, z)| *z).collect();
        let size: Vec<f64> = field.many(&zs).iter().map(|v| if c_finite(*v) { v.norm() } else { f64::INFINITY }).collect();
        let n = zs.len();
        for k in 0..n {
            let left = if k > 0 { size[k - 1] } else { 0.0 };
            let right = if k + 1 < n { size[k + 1] } else { 0.0 };
            if size[k].is_nan() || !(size[k] > left && size[k] >= right) {
                continue;
            }
            let d = eval1(&p.dgamma, p.points[k].0);
            let normal = if d.norm() > 0.0 && c_finite(d) { C::new(0.0, 1.0) * d / d.norm() } else { C::new(0.0, 0.0) };
            peaks.push((size[k], zs[k], normal));
        }
    }
    peaks.sort_by(|a, b| b.0.total_cmp(&a.0));
    peaks.truncate(32);
    let off = scale / 64.0;
    let mut seeds = Vec::with_capacity(3 * peaks.len());
    for (_, z, nrm) in peaks {
        seeds.push(z);
        if nrm.norm() > 0.0 {
            seeds.push(z + nrm * off);
            seeds.push(z - nrm * off);
        }
    }
    let mut out: Vec<NearSingularity> = search(&field, &seeds, scale)
        .into_iter()
        .map(|s| {
            let (piece, t, dist) = traced.closest(s.z);
            let p = &traced.pieces[piece];
            let peak = (field.at(eval1(&p.gamma, t)) * eval1(&p.dgamma, t)).norm();
            let rounding = if peak.is_finite() { 4.0 * peak * f64::EPSILON * p.a.abs().max(p.b.abs()) } else { f64::INFINITY };
            NearSingularity { s, piece, t, dist, on_path: dist <= ON_PATH * scale, rounding }
        })
        .collect();
    out.sort_by(|a, b| a.dist.total_cmp(&b.dist));
    Some(out)
}

/// 経路の片のつなぎ目の、浮動小数点の隙間を閉じる項。片 k の終わり $\gamma_k(b_k)$ と次の片の始め $\gamma_{k+1}(a_{k+1})$（閉じた経路なら、
/// 最後の片の終わりと最初の片の始め）は数学では同じ点だが、t の丸め（2π が正確に表せない）で $10^{-16}$ ほど離れる。特異点がつなぎ目の
/// 近く（距離 δ）にあると、隙間の分 $|f| \times 10^{-16}$（1 位の極で $10^{-16}/\delta$、2 位の極で $10^{-16}/\delta^2$）が抜ける
/// （円 |z| = 1 と極 1 − 10⁻⁶ の 2 位の極で 10⁻⁴）。隙間を線分とみなして f(中点) × 隙間（`arc` なら × |隙間|）を足す。
/// 隙間が経路の長さの 10⁻¹² 倍より大きい（閉じていない経路の始めと終わり）所は足さない。f か経路を数にできなければ None
pub fn seam_terms(f: &Expr, var: &str, c: &Contour, params: &Params, arc: bool) -> Option<C> {
    let traced = Traced::new(c, params)?;
    let field = Field::new(f, var, params)?;
    let ends: Vec<(C, C)> = traced.pieces.iter().map(|p| (p.points[0].1, p.points[p.points.len() - 1].1)).collect();
    let n = ends.len();
    let mut sum = C::new(0.0, 0.0);
    for k in 0..n {
        let (from, to) = (ends[k].1, ends[(k + 1) % n].0);
        let gap = to - from;
        if gap.norm() == 0.0 || gap.norm() > 1e-12 * traced.length {
            continue;
        }
        let v = field.at(0.5 * (from + to));
        if !c_finite(v) {
            return None;
        }
        sum += if arc { v * gap.norm() } else { v * gap };
    }
    Some(sum)
}

/// 経路の上の積分の、丸めの誤差の目安: |f| の最大 × 経路の長さ × 10⁻¹⁵。これより小さい実部・虚部は、打ち消し合いの残り
pub fn rounding_floor(f: &Expr, var: &str, c: &Contour, params: &Params) -> Option<f64> {
    let traced = Traced::new(c, params)?;
    let field = Field::new(f, var, params)?;
    let top = traced.pieces.iter().map(|p| {
        let zs: Vec<C> = p.points.iter().map(|(_, z)| *z).collect();
        field.many(&zs).iter().map(|v| v.norm()).fold(0.0, f64::max)
    });
    Some(1e-15 * top.fold(0.0, f64::max) * traced.length).filter(|v| v.is_finite())
}

// ---- 回転数（文書 6 の Z3）----

/// 回転数 $\operatorname{ind}_\gamma(a) = \frac{1}{2\pi i}\oint_\gamma \frac{dz}{z - a}$（経路が点 `a` のまわりを反時計回りに回る回数）。
/// 経路を片ごとに 256 に分けた点 $\gamma_k$ の $\arg(\gamma_{k+1} - a) - \arg(\gamma_k - a)$ を $(-\pi, \pi]$ に直して足し、$2\pi$ で割る。
/// 区間の弦で測った角を足してよいのは、その区間の曲線が a のまわりを回らないときだけなので、次の 2 つを満たさない区間は 2 つに分けてやり直す
/// （a が経路に近い所・曲線が速く動く所だけ細かくなる）:
/// - a から弦までの距離が、弦の中点と曲線の中点のずれの 3 倍より大きい
/// - 区間の曲線の長さの見積もり（$\lvert\gamma'\rvert$ の端と中点の最大 × 区間の幅）が、a から区間の端までの距離以下
///   （曲線は端を中心にその半径の円の中にとどまるので、区間で回る角は $\frac{\pi}{2}$ より小さい）。
///   中点 1 つのずれだけでは、1 区間に何周もする経路（$e^{500it}$）でずれが小さく見えて、周を見落とす（#308）
///
/// 最初の分け方の内側の点は、等分点から少しずらす（等分点だけだと、$e^{512it}$ の 256 等分の点が全部 1 に重なり、経路の大きさを 0 と見て
/// 「閉じていない」になる。#308）。閉じていない経路・`a` が経路の上なら誤り
pub fn winding(c: &Contour, a: num_complex::Complex64, params: &crate::eval::Params) -> Result<i64, String> {
    use crate::eval::Program;
    use num_complex::Complex64 as C;
    use std::f64::consts::PI;
    const START: usize = 256;
    let value = |e: &Expr| -> Result<f64, String> {
        let p = Program::compile_with(e, &[], params)?;
        let mut o = [C::new(0.0, 0.0)];
        p.eval_batch(&[], &mut o);
        if o[0].im != 0.0 || !o[0].re.is_finite() {
            return Err("経路の媒介変数の範囲の端は、実数にしてください".into());
        }
        Ok(o[0].re)
    };
    let mut pieces = Vec::new();
    for p in &c.pieces {
        let prog = Program::compile_with(&p.gamma, &[p.var.as_str()], params)?;
        // γ' の命令列（作れなければ、長さは折れ線で見積もる）
        let dprog = Program::compile_with(&p.dgamma, &[p.var.as_str()], params).ok();
        pieces.push((prog, dprog, value(&p.a)?, value(&p.b)?));
    }
    let at = |prog: &Program, ts: &[f64]| -> Result<Vec<C>, String> {
        let mut zs = vec![C::new(0.0, 0.0); ts.len()];
        prog.eval_batch(&[ts], &mut zs);
        if zs.iter().any(|z| !z.re.is_finite() || !z.im.is_finite()) {
            return Err("経路の点が数になりません".into());
        }
        Ok(zs)
    };
    // 速さ |γ'(t)|（数にならない所は NaN）
    let speed = |dprog: &Option<Program>, ts: &[f64]| -> Vec<f64> {
        let Some(d) = dprog else { return vec![f64::NAN; ts.len()] };
        let mut ds = vec![C::new(0.0, 0.0); ts.len()];
        d.eval_batch(&[ts], &mut ds);
        ds.iter().map(|v| if v.re.is_finite() && v.im.is_finite() { v.norm() } else { f64::NAN }).collect()
    };
    // 片ごとの最初の分け方。内側の点は等分点から幅の ±1/8 までずらす（黄金比の小数部の並び。単調なまま）
    let mut first_pts = Vec::new();
    for (prog, dprog, t0, t1) in &pieces {
        let ts: Vec<f64> = (0..=START)
            .map(|k| {
                let j = if k == 0 || k == START { 0.0 } else { 0.25 * ((k as f64 * 0.618_033_988_749_894_9).fract() - 0.5) };
                if k == START { *t1 } else { t0 + (t1 - t0) * (k as f64 + j) / START as f64 }
            })
            .collect();
        let zs = at(prog, &ts)?;
        let ss = speed(dprog, &ts);
        first_pts.push((ts, zs, ss));
    }
    let all: Vec<C> = first_pts.iter().flat_map(|(_, z, _)| z.iter().copied()).collect();
    let Some(&start) = all.first() else { return Err("内部エラー: 経路の片が無い".into()) };
    let scale = all.iter().fold(0.0f64, |m, z| m.max((z - start).norm())).max(1e-300);
    let ends: Vec<(C, C)> = first_pts.iter().map(|(_, z, _)| (z[0], z[z.len() - 1])).collect();
    if !all_closed(&ends, 1e-9 * scale) {
        return Err("回転数は閉じた経路で決まります（経路の始めと終わりが違います）".into());
    }
    let on_path = 1e-10 * scale;
    let turn = |z0: C, z1: C| {
        let mut d = (z1 - a).arg() - (z0 - a).arg();
        if d > PI {
            d -= 2.0 * PI;
        } else if d <= -PI {
            d += 2.0 * PI;
        }
        d
    };
    // a から線分 z0–z1 までの距離
    let seg_dist = |z0: C, z1: C| {
        let d = z1 - z0;
        let s = if d.norm_sqr() == 0.0 { 0.0 } else { (((a - z0) * d.conj()).re / d.norm_sqr()).clamp(0.0, 1.0) };
        (z0 + d * s - a).norm()
    };
    // 区間の点 (t, γ(t), |γ'(t)|)
    type Pt = (f64, C, f64);
    let mut total = 0.0;
    for ((prog, dprog, _, _), (ts, zs, ss)) in pieces.iter().zip(&first_pts) {
        let mut todo: Vec<(Pt, Pt)> = (0..ts.len() - 1).map(|k| ((ts[k], zs[k], ss[k]), (ts[k + 1], zs[k + 1], ss[k + 1]))).collect();
        for _ in 0..64 {
            if todo.is_empty() {
                break;
            }
            let mids: Vec<f64> = todo.iter().map(|((t0, ..), (t1, ..))| 0.5 * (t0 + t1)).collect();
            let zm = at(prog, &mids)?;
            let sm = speed(dprog, &mids);
            let mut next = Vec::new();
            for (k, &((t0, z0, s0), (t1, z1, s1))) in todo.iter().enumerate() {
                let near = (z0 - a).norm().min((z1 - a).norm());
                if near.min((zm[k] - a).norm()) <= on_path {
                    return Err("点が経路の上にあります（回転数は決まりません）".into());
                }
                let dev = (zm[k] - 0.5 * (z0 + z1)).norm();
                let fastest = s0.max(sm[k]).max(s1);
                let length = if [s0, sm[k], s1].iter().all(|s| s.is_finite()) {
                    (t1 - t0) * fastest
                } else {
                    (zm[k] - z0).norm() + (z1 - zm[k]).norm()
                };
                if seg_dist(z0, z1) > 3.0 * dev && length <= near {
                    total += turn(z0, z1);
                } else {
                    let m = (mids[k], zm[k], sm[k]);
                    next.push(((t0, z0, s0), m));
                    next.push((m, (t1, z1, s1)));
                }
            }
            todo = next;
        }
        if !todo.is_empty() {
            return Err("点が経路にとても近いので、回転数が決まりません".into());
        }
    }
    let k = total / (2.0 * PI);
    if (k - k.round()).abs() > 1e-6 {
        return Err("回転数が整数になりません（経路が閉じていない可能性があります）".into());
    }
    Ok(k.round() as i64)
}

// ---- 描き方（文書 6 の Z4）----

/// 図に印を付ける特異点（[`Report::marks`]）: 特異点と、極なら留数、閉じた経路なら回転数
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mark {
    pub s: Singularity,
    /// 留数（極で、求められたときだけ）
    pub residue: Option<C>,
    /// 回転数（閉じた経路で、決まったときだけ）
    pub index: Option<i64>,
}

/// 複素積分の図のための記録（`expand.rs` の `contour_integral` が、行の最初の値の出た複素積分で作る。`lib.rs` が
/// `MeshResult::contour`・`residues`・`residue_theorem` にする）
#[derive(Debug, Clone, Default)]
pub struct Report {
    /// 閉じた経路か（始めと終わりの距離が経路の大きさの 10⁻⁹ 倍以下）
    pub closed: bool,
    /// 経路の点の列（[`Traced`] の点。片ごとに続けて並べる。向きは積分の向き）
    pub path: Vec<C>,
    /// 途中までの積分: (経路の点 $\gamma$, そこまでの積分の値)。最初は (始点, 0)、最後は (終点, 積分の値)。
    /// 経路の長さで 256 個ほどの区間に分けた端ごと。求められない・終点の値が積分の値と合わない（$10^{-8}$）ときは空
    pub partial: Vec<(C, C)>,
    /// 見つけた特異点（経路の近く・閉じた経路の中）
    pub marks: Vec<Mark>,
    /// 積分の値
    pub value: C,
    /// 留数定理の内訳（閉じた経路で、正則な関数の極だけが見つかり、和が積分の値と合うときだけ）
    pub theorem: Option<crate::residue::Theorem>,
}

impl Report {
    /// 画面へ渡す並び（`MeshResult::contour`）:
    /// `[閉じた経路か, 経路の点の数 n, 途中の値の数 m, 特異点の数 k, Re 値, Im 値, 留数定理の表があるか, Re 和, Im 和,
    /// (x, y) × n, (γ の x, γ の y, Re 途中の値, Im 途中の値) × m, (Re a, Im a, 極の位数（極でなければ 0）, Re 留数, Im 留数, 回転数) × k]`。
    /// 留数・回転数が無ければ NaN
    pub fn flatten(&self) -> Vec<f64> {
        let mut out = vec![
            if self.closed { 1.0 } else { 0.0 },
            self.path.len() as f64,
            self.partial.len() as f64,
            self.marks.len() as f64,
            self.value.re,
            self.value.im,
            if self.theorem.is_some() { 1.0 } else { 0.0 },
            self.theorem.as_ref().map_or(f64::NAN, |t| t.value.re),
            self.theorem.as_ref().map_or(f64::NAN, |t| t.value.im),
        ];
        for z in &self.path {
            out.extend([z.re, z.im]);
        }
        for (g, v) in &self.partial {
            out.extend([g.re, g.im, v.re, v.im]);
        }
        // 0 の点が −3.9e−31 と出ないように、経路の大きさに比べて桁落ちの分しか無い成分は 0
        let size = self.path.iter().map(|z| z.norm()).fold(0.0, f64::max);
        let clean = |v: f64| if v.abs() <= 1e-13 * size { 0.0 } else { v };
        for m in &self.marks {
            let order = match m.s.kind {
                SingularKind::Pole(k) => k as f64,
                SingularKind::Other => 0.0,
            };
            let (rr, ri) = m.residue.map_or((f64::NAN, f64::NAN), |r| (r.re, r.im));
            out.extend([clean(m.s.z.re), clean(m.s.z.im), order, rr, ri, m.index.map_or(f64::NAN, |k| k as f64)]);
        }
        out
    }
}

/// 閉じた経路の中を探す種: 経路の点の列を囲む長方形の 9 × 9 の格子（端を除く）と、その中心
pub fn inside_seeds(path: &[C]) -> Vec<C> {
    let (mut lo, mut hi) = (C::new(f64::INFINITY, f64::INFINITY), C::new(f64::NEG_INFINITY, f64::NEG_INFINITY));
    for z in path {
        lo = C::new(lo.re.min(z.re), lo.im.min(z.im));
        hi = C::new(hi.re.max(z.re), hi.im.max(z.im));
    }
    if !(c_finite(lo) && c_finite(hi)) {
        return Vec::new();
    }
    const N: usize = 10;
    let mut out = vec![0.5 * (lo + hi)];
    for j in 1..N {
        for i in 1..N {
            out.push(C::new(lo.re + (hi.re - lo.re) * i as f64 / N as f64, lo.im + (hi.im - lo.im) * j as f64 / N as f64));
        }
    }
    out
}

/// 式 `f` が、変数 `var` について正則でない関数（|z|・Re・Im・共役・偏角・切り捨てなど）を使うか（留数定理の表を出さない）
pub fn uses_nonholomorphic(f: &Expr, var: &str) -> bool {
    match f {
        Expr::Num(_) | Expr::Const(_) => false,
        Expr::Var(_) => false,
        Expr::Neg(a) => uses_nonholomorphic(a, var),
        Expr::Bin(_, a, b) => uses_nonholomorphic(a, var) || uses_nonholomorphic(b, var),
        Expr::Call(func, args) => {
            let bad = matches!(
                func,
                Func::Abs | Func::Re | Func::Im | Func::Conj | Func::Arg | Func::Floor | Func::Ceil | Func::Round | Func::Sign | Func::Heaviside
                    | Func::Mod | Func::Min | Func::Max | Func::Piece | Func::Guard
            );
            (bad && args.iter().any(|a| a.uses_var(var))) || args.iter().any(|a| uses_nonholomorphic(a, var))
        }
        // 展開の後に残らない節（残っていれば、確かめられないので正則でないとみなす）
        _ => true,
    }
}

// ---- 多価関数を経路に沿って続ける（文書 6 の Z5）----

/// 多価関数（√・log・有理数でない累乗など）を経路に沿って続けた値（Z5。入口は [`continued::along`]。`expand.rs` の `contour_integral` が使う）
pub mod continued;
