//! 等角写像の行 `z ↦ f(z)`（文書 4 `docs/plan-visual-extras.md` の C0）。
//!
//! 複素数の関数 $w = f(z)$ で、$z$ 平面の方眼（長方形 $z = u + iv$ か、極 $z = u e^{iv}$）を移した網を描く。
//! 線ごとに、元の位置 $z$ と移した先 $f(z)$ の両方を返し、画面が移行の値 $s$ で $(1 - s)\,z + s\,f(z)$ と混ぜる
//! （座標系の移行 S37 と同じ。$s$ を動かしても計算し直さない）。
//!
//! 1 本の線は 64 点から始め、移した後の弦と、元の中点の像との距離が表示範囲の $10^{-3}$ 倍を超える区間を二分する（8 回まで）。
//! 弦の長さも見て二分する（値が跳ぶ所（$\sqrt z$・$\log z$ の枝の切れ目）は、像の中点が端の片方に寄るので距離だけでは見つからない）。
//! 8 回分けても弦が長い区間・像が有限でない点・像が表示範囲の $10^3$ 倍より遠い点は、線を切る（NaN）。

use crate::eval::{Params, Program};
use crate::parser::{BinOp, Expr};
use num_complex::Complex64 as C;

/// 範囲の欄の名前。長方形は Re z・Im z（欄の名前は re, im。新しい行に最初からある u, v の欄（0〜2π）とぶつからないように）、極は r・θ
pub const RECT_NAMES: [&str; 2] = ["re", "im"];
pub const POLAR_NAMES: [&str; 2] = ["r", "theta"];

/// 命令列の変数の名前（利用者のパラメータの名前と重ならないよう、式には書けない名前にする）
const VARS: [&str; 2] = ["@u", "@v"];

/// 1 本の線の初めの点の数
const START_POINTS: usize = 64;
/// 二分する回数の上限
const MAX_DEPTH: u32 = 8;
/// 弦の長さの上限（曲がりの許し `tol` の何倍か）。跳ぶ所を見つけるため
const CHORD_FACTOR: f64 = 16.0;

/// 写像の行
#[derive(Clone)]
pub struct Conformal {
    /// $f(z(u, v))$（変数は [`VARS`]）
    pub map: Program,
    /// $z$ の式 $f$（展開した後。C1 で微分する）
    pub f: Expr,
    /// 極の格子 $z = u e^{iv}$ か
    pub polar: bool,
    /// 範囲を何等分した所に線を引くか（族ごとに lines + 1 本）
    pub lines: usize,
    /// 説明の式（書いた文字のまま）
    pub label: String,
}

/// 格子線（族ごと）。点は 3 つずつ（縦は 0）、線の間は NaN
#[derive(Default, Debug, Clone)]
pub struct Grid {
    /// [族 0（$v$ 一定）, 族 1（$u$ 一定）] の元の位置 $z$
    pub source: [Vec<f32>; 2],
    /// 同じ並びの、移した先 $f(z)$
    pub target: [Vec<f32>; 2],
    /// 引いた線の数（族ごと）
    pub count: [usize; 2],
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

/// $z(u, v)$ の式
fn z_of(polar: bool) -> Expr {
    let (u, v) = (Expr::Var(VARS[0].into()), Expr::Var(VARS[1].into()));
    let i = Expr::Const(crate::parser::Constant::I);
    if polar {
        bin(BinOp::Mul, u, Expr::Call(crate::functions::Func::Exp, vec![bin(BinOp::Mul, i, v)]))
    } else {
        bin(BinOp::Add, u, bin(BinOp::Mul, i, v))
    }
}

/// $z(u, v)$ の値
pub fn z_at(polar: bool, u: f64, v: f64) -> C {
    if polar {
        C::from_polar(u, v)
    } else {
        C::new(u, v)
    }
}

/// 範囲の欄の名前（長方形か極か）
pub fn range_names(polar: bool) -> [&'static str; 2] {
    if polar {
        POLAR_NAMES
    } else {
        RECT_NAMES
    }
}

/// 範囲の欄が無いときの範囲（長方形は $[-2, 2]^2$、極は $r \in [0, 2]$・$\theta \in [-\pi, \pi]$）
pub fn default_ranges(polar: bool) -> [(f64, f64); 2] {
    if polar {
        [(0.0, 2.0), (-std::f64::consts::PI, std::f64::consts::PI)]
    } else {
        [(-2.0, 2.0), (-2.0, 2.0)]
    }
}

/// $z$ の式 $f$（展開した後）から写像の行を作る。`z` 以外の名前はパラメータ
pub fn build(f: &Expr, params: &Params, polar: bool, lines: usize, label: String) -> Result<Conformal, String> {
    let z = z_of(polar);
    let put = f.substitute(&|name: &str| (name == "z").then(|| z.clone()));
    let map = Program::compile_with(&put, &VARS, params)?;
    Ok(Conformal { map, f: f.clone(), polar, lines: lines.clamp(1, 64), label })
}

impl Conformal {
    /// 点 $(u_k, v_k)$ でまとめて $f(z)$ を計算する
    pub fn eval(&self, us: &[f64], vs: &[f64]) -> Vec<C> {
        let mut out = vec![C::new(0.0, 0.0); us.len()];
        if !us.is_empty() {
            self.map.eval_batch(&[us, vs], &mut out);
        }
        out
    }
}

/// 点 `p` と線分 `a`〜`b` の距離
fn segment_distance(p: C, a: C, b: C) -> f64 {
    let d = b - a;
    let l2 = d.norm_sqr();
    let t = if l2 > 0.0 { (((p - a) * d.conj()).re / l2).clamp(0.0, 1.0) } else { 0.0 };
    (p - (a + d * t)).norm()
}

/// 1 本の線の点（媒介変数 $t$・像 $w$）。`cut` は、その点と次の点の間で線を切るか
struct Line {
    t: Vec<f64>,
    w: Vec<C>,
    cut: Vec<bool>,
}

/// 格子線を作る。`ranges` は [u の最小, 最大, v の最小, 最大]、`span` は表示範囲の大きさ（縦横の大きいほう）。
/// 曲がりの許し `tol` = `span` × 10⁻³
pub fn grid(c: &Conformal, ranges: [f64; 4], span: f64) -> Grid {
    let span = if span.is_finite() && span > 0.0 { span } else { 1.0 };
    let tol = 1e-3 * span;
    let far = 1e3 * span;
    let mut out = Grid::default();
    for family in 0..2 {
        // 族 0: v 一定（u を動かす）、族 1: u 一定（v を動かす）
        let (moving, fixed) = if family == 0 { ((ranges[0], ranges[1]), (ranges[2], ranges[3])) } else { ((ranges[2], ranges[3]), (ranges[0], ranges[1])) };
        let mut lines: Vec<(f64, Line)> = Vec::with_capacity(c.lines + 1);
        for k in 0..=c.lines {
            let h = fixed.0 + (fixed.1 - fixed.0) * k as f64 / c.lines as f64;
            let t: Vec<f64> = (0..START_POINTS).map(|j| moving.0 + (moving.1 - moving.0) * j as f64 / (START_POINTS - 1) as f64).collect();
            lines.push((h, Line { t, w: Vec::new(), cut: Vec::new() }));
        }
        let uv = |h: f64, t: f64| if family == 0 { (t, h) } else { (h, t) };
        // 初めの点の像を、全部の線でまとめて計算する
        {
            let (mut us, mut vs) = (Vec::new(), Vec::new());
            for (h, l) in &lines {
                for &t in &l.t {
                    let (u, v) = uv(*h, t);
                    us.push(u);
                    vs.push(v);
                }
            }
            let ws = c.eval(&us, &vs);
            let mut k = 0;
            for (_, l) in lines.iter_mut() {
                l.w = ws[k..k + l.t.len()].to_vec();
                l.cut = vec![false; l.t.len()];
                k += l.t.len();
            }
        }
        let good = |w: C| w.re.is_finite() && w.im.is_finite() && w.norm() <= far;
        // 二分: 区間ごとに「まだ見る」印を持ち、段ごとに中点をまとめて計算する
        let mut active: Vec<Vec<bool>> = lines.iter().map(|(_, l)| (0..l.t.len()).map(|j| j + 1 < l.t.len() && good(l.w[j]) && good(l.w[j + 1])).collect()).collect();
        for depth in 0..=MAX_DEPTH {
            let (mut us, mut vs, mut at) = (Vec::new(), Vec::new(), Vec::new());
            for (li, (h, l)) in lines.iter().enumerate() {
                for (j, &on) in active[li].iter().enumerate() {
                    if on {
                        let tm = 0.5 * (l.t[j] + l.t[j + 1]);
                        let (u, v) = uv(*h, tm);
                        us.push(u);
                        vs.push(v);
                        at.push((li, j, tm));
                    }
                }
            }
            if at.is_empty() {
                break;
            }
            let ws = c.eval(&us, &vs);
            // 線ごとに、分ける区間（中点の t・像）を集める
            let mut splits: Vec<Vec<(usize, f64, C)>> = vec![Vec::new(); lines.len()];
            for (&(li, j, tm), &wm) in at.iter().zip(&ws) {
                let l = &lines[li].1;
                let (a, b) = (l.w[j], l.w[j + 1]);
                let chord = (b - a).norm();
                let bent = !good(wm) || segment_distance(wm, a, b) > tol || chord > CHORD_FACTOR * tol;
                if !bent {
                    active[li][j] = false;
                } else if depth == MAX_DEPTH {
                    // 分けきれない: 跳ぶ所・極のそば。線を切る
                    active[li][j] = false;
                    lines[li].1.cut[j] = true;
                } else {
                    splits[li].push((j, tm, wm));
                }
            }
            for (li, sp) in splits.into_iter().enumerate() {
                if sp.is_empty() {
                    continue;
                }
                let l = &mut lines[li].1;
                let n = l.t.len() + sp.len();
                let (mut t, mut w, mut cut, mut act) = (Vec::with_capacity(n), Vec::with_capacity(n), Vec::with_capacity(n), Vec::with_capacity(n));
                let mut s = sp.into_iter().peekable();
                #[allow(clippy::needless_range_loop)] // 点・区間の 4 つの並びを同じ番号で読む
                for j in 0..l.t.len() {
                    t.push(l.t[j]);
                    w.push(l.w[j]);
                    if s.peek().is_some_and(|&(k, _, _)| k == j) {
                        let (_, tm, wm) = s.next().unwrap();
                        // 左の半分・右の半分。中点の像が有限でなければ、その点で線が切れる（出力のとき）
                        let ok = good(wm);
                        cut.push(false);
                        act.push(ok);
                        t.push(tm);
                        w.push(wm);
                        cut.push(false);
                        act.push(ok);
                    } else {
                        cut.push(l.cut[j]);
                        act.push(active[li][j]);
                    }
                }
                l.t = t;
                l.w = w;
                l.cut = cut;
                active[li] = act;
            }
        }
        // 点の列にする: 有限でない点・遠すぎる点・切る区間・長すぎる区間で線を切る。1 点だけ残った所は捨てる
        let (src, dst) = (&mut out.source[family], &mut out.target[family]);
        for (h, l) in &lines {
            let mut run: Vec<(C, C)> = Vec::new();
            let flush = |run: &mut Vec<(C, C)>, src: &mut Vec<f32>, dst: &mut Vec<f32>| {
                if run.len() >= 2 {
                    for &(z, w) in run.iter() {
                        src.extend([z.re as f32, z.im as f32, 0.0]);
                        dst.extend([w.re as f32, w.im as f32, 0.0]);
                    }
                    src.extend([f32::NAN; 3]);
                    dst.extend([f32::NAN; 3]);
                }
                run.clear();
            };
            for j in 0..l.t.len() {
                let (u, v) = uv(*h, l.t[j]);
                if !good(l.w[j]) {
                    flush(&mut run, src, dst);
                    continue;
                }
                run.push((z_at(c.polar, u, v), l.w[j]));
                let next_long = j + 1 < l.t.len() && good(l.w[j + 1]) && (l.w[j + 1] - l.w[j]).norm() > 0.5 * span;
                if l.cut[j] || next_long {
                    flush(&mut run, src, dst);
                }
            }
            flush(&mut run, src, dst);
        }
        out.count[family] = lines.len();
    }
    out
}
