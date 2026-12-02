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
    /// 臨界点・極を探す命令列（C1）。微分できない式なら無い（格子は描く）
    pub derivs: Option<Derivs>,
}

/// 臨界点・極を探す命令列。変数は [`VARS`] で、どれも $z = u + iv$（格子が極でも長方形の $z$）
#[derive(Clone)]
pub struct Derivs {
    /// $f', f'', f''', f''''$
    pub d: [Program; 4],
    /// $1/f$ と $(1/f)'$・$(1/f)''$（極は $1/f$ の零点）
    pub inv: [Program; 3],
}

/// 等角でない点（$f'(z_0) = 0$）と極
#[derive(Default, Debug, Clone)]
pub struct Marks {
    /// 臨界点 $z_0$ と、$f^{(k)}(z_0) \ne 0$ になる最初の $k$（角が $k$ 倍。4 まで調べ、それでも 0 なら 5）
    pub critical: Vec<(C, usize)>,
    /// 極
    pub poles: Vec<C>,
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
    let derivs = derivatives(f, params).ok();
    Ok(Conformal { map, f: f.clone(), polar, lines: lines.clamp(1, 64), label, derivs })
}

/// $f', \dots, f''''$ と $1/f$、$(1/f)'$ を、$z = u + iv$ の命令列にする
fn derivatives(f: &Expr, params: &Params) -> Result<Derivs, String> {
    let z = z_of(false);
    let compile = |e: &Expr| Program::compile_with(&e.substitute(&|name: &str| (name == "z").then(|| z.clone())), &VARS, params);
    let d1 = crate::diff::diff(f, "z")?;
    let d2 = crate::diff::diff(&d1, "z")?;
    let d3 = crate::diff::diff(&d2, "z")?;
    let d4 = crate::diff::diff(&d3, "z")?;
    let inv = bin(BinOp::Div, Expr::Num(1.0), f.clone());
    let dinv = crate::diff::diff(&inv, "z")?;
    let ddinv = crate::diff::diff(&dinv, "z")?;
    Ok(Derivs { d: [compile(&d1)?, compile(&d2)?, compile(&d3)?, compile(&d4)?], inv: [compile(&inv)?, compile(&dinv)?, compile(&ddinv)?] })
}

/// 命令列（変数 [`VARS`]、$z = u + iv$）を複素数の点の列で計算する
fn eval_at(p: &Program, zs: &[C]) -> Vec<C> {
    let us: Vec<f64> = zs.iter().map(|z| z.re).collect();
    let vs: Vec<f64> = zs.iter().map(|z| z.im).collect();
    let mut out = vec![C::new(0.0, 0.0); zs.len()];
    if !zs.is_empty() {
        p.eval_batch(&[&us, &vs], &mut out);
    }
    out
}

/// $z$ が範囲（`ranges` = [u の最小, 最大, v の最小, 最大]）の中か。極の格子では $r = |z|$・$\theta = \arg z$（$2\pi$ ずらしても見る）
fn inside(polar: bool, ranges: [f64; 4], z: C) -> bool {
    let within = |x: f64, a: f64, b: f64| {
        let pad = 1e-9 * (b - a).abs().max(1.0);
        x >= a.min(b) - pad && x <= a.max(b) + pad
    };
    if polar {
        let (r, t) = (z.norm(), z.arg());
        let tau = std::f64::consts::TAU;
        within(r, ranges[0], ranges[1]) && (r == 0.0 || [-2.0, -1.0, 0.0, 1.0, 2.0].iter().any(|k| within(t + k * tau, ranges[2], ranges[3])))
    } else {
        within(z.re, ranges[0], ranges[1]) && within(z.im, ranges[2], ranges[3])
    }
}

/// $g = 0$ を、格子の升の中心（1 辺 `lines` 升・32 升まで）から探す。重根（$z^3$ の臨界点 $0$ など）でも 2 次で収束するよう、
/// ニュートン法ではなくシュレーダーの方法 $z \leftarrow z - g g' / (g'^2 - g g'')$ を 20 回まで。
/// $|g| < 10^{-10}$ か、根までの見積もりの距離（1 歩の大きさ）が $10^{-12}$ 以下になって範囲の中にあるものを、$10^{-6}$ 以内で同じとみなしてまとめる。
/// その点で $g$ が計算できないとき（極 $z_0$ での $1/f$ は $1/(1/0)$ で NaN）は、$10^{-8}$ ずらした点の見積もりの距離で見る
fn newton_roots(g: &[Program; 3], polar: bool, ranges: [f64; 4], cells: usize) -> Vec<C> {
    let n = cells.clamp(1, 32);
    let mut zs: Vec<C> = Vec::with_capacity(n * n);
    for j in 0..n {
        for i in 0..n {
            let u = ranges[0] + (ranges[1] - ranges[0]) * (i as f64 + 0.5) / n as f64;
            let v = ranges[2] + (ranges[3] - ranges[2]) * (j as f64 + 0.5) / n as f64;
            zs.push(z_at(polar, u, v));
        }
    }
    // 範囲から大きく離れた点は追わない（範囲の中の根には戻ってこない）
    let corners = [z_at(polar, ranges[0], ranges[2]), z_at(polar, ranges[1], ranges[3]), z_at(polar, ranges[0], ranges[3]), z_at(polar, ranges[1], ranges[2])];
    let reach = 10.0 * corners.iter().map(|z| z.norm()).fold(1.0, f64::max);
    let mut live: Vec<usize> = (0..zs.len()).collect();
    for _ in 0..20 {
        let pts: Vec<C> = live.iter().map(|&k| zs[k]).collect();
        let [gv, dv, ddv] = [0, 1, 2].map(|k| eval_at(&g[k], &pts));
        let mut next = Vec::with_capacity(live.len());
        for (m, &k) in live.iter().enumerate() {
            let step = gv[m] * dv[m] / (dv[m] * dv[m] - gv[m] * ddv[m]);
            if !(step.re.is_finite() && step.im.is_finite()) {
                continue;
            }
            zs[k] -= step;
            let done = step.norm() <= 1e-15 * zs[k].norm().max(1.0);
            if !done && zs[k].re.is_finite() && zs[k].im.is_finite() && zs[k].norm() < reach {
                next.push(k);
            }
        }
        live = next;
        if live.is_empty() {
            break;
        }
    }
    // 根までの距離の見積もり（シュレーダーの 1 歩の大きさ）。その点で計算できなければ（関数の極ちょうど）、δ = 10⁻⁸ ずらした点で見る
    let distance = |pts: &[C]| -> Vec<(f64, f64)> {
        let [gv, dv, ddv] = [0, 1, 2].map(|k| eval_at(&g[k], pts));
        (0..pts.len())
            .map(|m| {
                let step = gv[m] * dv[m] / (dv[m] * dv[m] - gv[m] * ddv[m]);
                let d = if gv[m].norm() == 0.0 { 0.0 } else { step.norm() };
                (gv[m].norm(), d)
            })
            .collect()
    };
    let here = distance(&zs);
    let near: Vec<C> = zs.iter().map(|z| z + C::new(1e-8 * z.norm().max(1.0), 0.0)).collect();
    let there = distance(&near);
    let mut out: Vec<C> = Vec::new();
    for (k, z) in zs.iter().enumerate() {
        let scale = z.norm().max(1.0);
        // 距離の見積もりは g の極のそば（g ∝ (z − p)⁻ᵏ）でも小さくなるので、|g| も小さいことを見る
        let root = match here[k] {
            (g, d) if g.is_finite() && d.is_finite() => g < 1e-10 || (d <= 1e-12 * scale && g < 1e-4),
            _ => there[k].1 <= 2e-8 * scale && there[k].0 < 1e-4,
        };
        if root && inside(polar, ranges, *z) && !out.iter().any(|w| (w - z).norm() <= 1e-6) {
            out.push(*z);
        }
    }
    out.sort_by(|a, b| a.re.total_cmp(&b.re).then(a.im.total_cmp(&b.im)));
    out
}

/// 等角でない点（$f' = 0$）と極（$1/f = 0$）を探す（C1）。`ranges` は格子の範囲
pub fn marks(c: &Conformal, ranges: [f64; 4]) -> Marks {
    let Some(d) = &c.derivs else { return Marks::default() };
    let critical = newton_roots(&[d.d[0].clone(), d.d[1].clone(), d.d[2].clone()], c.polar, ranges, c.lines)
        .into_iter()
        .map(|z| {
            // 角が何倍になるか: f^{(k)}(z₀) ≠ 0 になる最初の k
            let k = (1..4).find(|&k| eval_at(&d.d[k], &[z])[0].norm() > 1e-8).map_or(5, |k| k + 1);
            (z, k)
        })
        .collect();
    let poles = newton_roots(&d.inv, c.polar, ranges, c.lines);
    Marks { critical, poles }
}

/// 複素数の点 $z$ での $f(z)$（格子が極なら $r = |z|$、$\theta = \arg z$ に直して計算する）
pub fn map_points(c: &Conformal, zs: &[C]) -> Vec<C> {
    let (us, vs): (Vec<f64>, Vec<f64>) = zs.iter().map(|z| if c.polar { (z.norm(), z.arg()) } else { (z.re, z.im) }).unzip();
    c.eval(&us, &vs)
}

/// 点 $z(u, v)$ を通る、格子の $u$ の向きと $v$ の向きの線の像の、接線どうしの角（度。0〜180）。
/// 差分は片側で幅 $h = 10^{-6}$（臨界点でも、$u$ の向き・$v$ の向きに進んだ像の向きの角になる）
pub fn angle_at(c: &Conformal, u: f64, v: f64) -> f64 {
    let h = 1e-6;
    let w = c.eval(&[u, u + h, u], &[v, v, v + h]);
    let (tu, tv) = (w[1] - w[0], w[2] - w[0]);
    (tv / tu).arg().abs().to_degrees()
}

/// 説明の文に出す複素数（小数 4 桁まで。0 に近い部分は書かない）
pub fn format_z(z: C) -> String {
    let scale = z.norm().max(1.0);
    let f = |x: f64| {
        let s = format!("{x:.4}");
        let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s };
        if s == "-0" { "0".to_string() } else { s.replace('-', "−") }
    };
    let (re, im) = (if z.re.abs() < 1e-9 * scale { 0.0 } else { z.re }, if z.im.abs() < 1e-9 * scale { 0.0 } else { z.im });
    let imag = |y: f64| match f(y.abs()).as_str() {
        "1" => "i".to_string(),
        t => format!("{t}i"),
    };
    match (re == 0.0, im == 0.0) {
        (_, true) => f(re),
        (true, false) => format!("{}{}", if im < 0.0 { "−" } else { "" }, imag(im)),
        (false, false) => format!("{} {} {}", f(re), if im < 0.0 { "−" } else { "+" }, imag(im)),
    }
}

/// 説明の文（「等角でない点: z = 0（角が 2 倍）」「極: z = 0」）。点が多ければ 6 つまで書く
pub fn notes(m: &Marks) -> Vec<String> {
    let list = |zs: Vec<String>| {
        let n = zs.len();
        let shown: Vec<String> = zs.into_iter().take(6).collect();
        let more = if n > 6 { format!(" ほか {} 個", n - 6) } else { String::new() };
        format!("{}{more}", shown.join(", "))
    };
    let mut out = Vec::new();
    if !m.critical.is_empty() {
        let mut ks: Vec<usize> = m.critical.iter().map(|&(_, k)| k).collect();
        ks.sort_unstable();
        ks.dedup();
        let angle = |k: usize| if k >= 5 { "角が 5 倍以上".to_string() } else { format!("角が {k} 倍") };
        let body = if ks.len() == 1 {
            format!("{}（{}）", list(m.critical.iter().map(|&(z, _)| format_z(z)).collect()), angle(ks[0]))
        } else {
            // 点ごとに倍率が違う: 点ごとに書く
            list(m.critical.iter().map(|&(z, k)| format!("{}（{}）", format_z(z), angle(k))).collect())
        };
        out.push(format!("等角でない点: z = {body}"));
    }
    if !m.poles.is_empty() {
        out.push(format!("極: z = {}", list(m.poles.iter().map(|&z| format_z(z)).collect())));
    }
    out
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
