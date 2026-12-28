//! 2D 表示の対数の軸（文書 25 の FV23b）。
//!
//! 画面の横は $X = \log_{10} x$、縦は $Y = \log_{10} y$（対数にした軸だけ）。[`crate::plot`] に渡る表示範囲は $X, Y$ の値で、
//! 式・媒介変数・スライダー・注目する点は、どれも本当の値 $x, y$ のまま。写し方は 3 通り（[`Drawn`]）:
//!
//! - **式を置き換える**（[`rewrite`] の [`Drawn::Plot`]）: $y = f(x)$ は $Y = \log_{10} f(10^X)$、陰関数・領域は $x \to 10^X$・$y \to 10^Y$、
//!   媒介変数の曲線は成分の $\log_{10}$。標本が $X$ に等間隔になるので、今の適応する取り方・GLSL の道がそのまま使える
//! - **本当の値で描いてから写す**（[`Drawn::Real`]。解曲線・像集合・極限・数列の軌道。[`map_built`]）と、機能の絵（[`scene`]）:
//!   線分と三角形は、写した先で曲がる分だけ細かくしてから写す
//! - **描かない**（[`Drawn::Refuse`]）: ベクトル場・等角写像など、写しても意味の合う絵にならないもの
//!
//! 0 以下の所は対数の軸に無いので描かない。そういう点があったら [`note_lost`] が説明に足す

use crate::equation::{others, GpuImplicit, GpuSystem, Plot, Space};
use crate::eval::Program;
use crate::interval::Interval;
use crate::mesh::{Domain, Mesh};
use crate::parser::{BinOp, Expr};
use crate::raster::Raster;
use crate::scene::{Act, Cells, Layer, Part, Scene, Target, Track};
use crate::{Built, Ctx};
use std::cell::Cell;

/// 0 以下の点・値があったときの説明
pub const LOST: &str = "対数の軸では、0 以下の所は描けません";
/// 描かない種類の行の説明（種類の後ろに付ける）
pub const REFUSED: &str = "対数の軸では描きません";

thread_local! {
    static NEXT: Cell<[bool; 2]> = const { Cell::new([false; 2]) };
    /// 今の行を読んでいる間の軸（[`spread`] が見る）
    static NOW: Cell<[bool; 2]> = const { Cell::new([false; 2]) };
}

/// 次の [`crate::plot`] だけに効く: 2D 表示の横・縦を対数の軸にするか（渡す表示範囲は $\log_{10}$ の値）
pub fn set(x: bool, y: bool) {
    NEXT.with(|n| n.set([x, y]));
}

/// 頼みを取り出す（2D 表示でなければ、どちらもふつうの軸）
pub(crate) fn take(flat: bool) -> Logs {
    let on = NEXT.with(|n| n.replace([false; 2]));
    Logs(if flat { on } else { [false; 2] })
}

/// 今の頼み（取り出さない。図を作る途中の状態の鍵と、基準点を決めるのに使う）
pub(crate) fn peek() -> [bool; 2] {
    NEXT.with(Cell::get)
}

/// 行を読む間だけ、機能に軸を知らせる（捨てると戻る）
pub(crate) struct Reading([bool; 2]);
impl Drop for Reading {
    fn drop(&mut self) {
        NOW.with(|n| n.set(self.0));
    }
}
pub(crate) fn reading(l: Logs) -> Reading {
    Reading(NOW.with(|n| n.replace(l.0)))
}

/// 今読んでいる行の軸（機能の途中の計算を覚える鍵に使う）
pub(crate) fn now() -> [bool; 2] {
    NOW.with(Cell::get)
}

/// 機能の曲線の標本: 横の範囲 [lo, hi] の n 等分の点（n + 1 個）。横が対数の軸なら、画面で等間隔になるように取る
pub(crate) fn spread(lo: f64, hi: f64, n: usize) -> Vec<f64> {
    let geometric = now()[0] && lo > 0.0 && hi > lo;
    let at = |k: usize| if geometric { lo * (hi / lo).powf(k as f64 / n as f64) } else { lo + (hi - lo) * k as f64 / n as f64 };
    (0..=n).map(at).collect()
}

/// 横・縦が対数の軸か
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Logs(pub [bool; 2]);

/// [`rewrite`] の答え
pub enum Drawn {
    /// 置き換えた式で描く
    Plot(Plot),
    /// 本当の値の範囲で描いてから写す
    Real,
    /// 図形が無い行（スライダーの定義など）。そのまま
    Keep,
    /// 描かない
    Refuse,
}

impl Logs {
    pub fn any(self) -> bool {
        self.0[0] || self.0[1]
    }

    pub(crate) fn on(self, axis: usize) -> bool {
        axis < 2 && self.0[axis]
    }

    /// 画面の範囲（$\log_{10}$ の値。軸ごとに [最小, 最大]）→ 本当の値の範囲
    pub fn real<const N: usize>(self, d: [f64; N]) -> [f64; N] {
        std::array::from_fn(|k| if self.on(k / 2) { 10f64.powf(d[k]) } else { d[k] })
    }

    pub(crate) fn real_domain(self, d: Domain) -> Domain {
        let up = |a: usize, v: f64| if self.on(a) { 10f64.powf(v) } else { v };
        Domain { lo: std::array::from_fn(|a| up(a, d.lo[a])), hi: std::array::from_fn(|a| up(a, d.hi[a])) }
    }

    /// 本当の値の点 → 画面の点。0 以下の成分があれば `None`
    pub fn point(self, p: [f64; 3]) -> Option<[f64; 3]> {
        if (0..2).any(|a| self.0[a] && !(p[a] > 0.0)) {
            return None;
        }
        Some(std::array::from_fn(|a| if self.on(a) { p[a].log10() } else { p[a] }))
    }

    fn prog(self, p: &Program, axes: &[usize], out: Option<usize>) -> Program {
        let inputs: Vec<bool> = axes.iter().map(|&a| self.on(a)).collect();
        p.log_axes(&inputs, out.is_some_and(|a| self.on(a)))
    }

    /// 表示中の 3 つの座標の式
    pub(crate) fn field(self, p: &Program) -> Program {
        self.prog(p, &[0, 1, 2], None)
    }

    /// 陽関数 axis = f(残りの 2 つ)
    fn explicit(self, axis: usize, p: &Program) -> Program {
        let (a, b) = others(axis);
        self.prog(p, &[a, b], Some(axis))
    }

    /// 式の木で、座標の名前を 10^名前 に
    pub(crate) fn expr(self, e: &Expr, names: &[String; 3]) -> Expr {
        e.substitute(&|v| {
            let k = names.iter().position(|n| n == v)?;
            self.on(k).then(|| Expr::Bin(BinOp::Pow, Box::new(Expr::Num(10.0)), Box::new(Expr::Var(v.into()))))
        })
    }

    /// 元の座標の順の成分（媒介変数表示の点）
    fn components(self, sets: &[Vec<Program>], space: &Space) -> Vec<Vec<Program>> {
        let one = |k: usize, p: &Program| p.log_axes(&[], (0..2).any(|a| self.0[a] && space.axes[a] == k));
        sets.iter().map(|s| s.iter().enumerate().map(|(k, p)| one(k, p)).collect()).collect()
    }

    /// 元の座標とスライダーの式（GPU に渡す形）
    fn gpu(self, p: &Program, space: &Space) -> Program {
        let inputs: Vec<bool> = (0..space.dims).map(|k| (0..2).any(|a| self.0[a] && space.axes[a] == k)).collect();
        p.log_axes(&inputs, false)
    }
}

/// 0 以下の所があったことを、説明に足す（同じ文は 1 回だけ出る）
pub(crate) fn note_lost() {
    crate::expand::add_note(LOST);
}

/// 式を、画面の座標 $(X, Y)$ の式に置き換える。`dom` は画面の座標の範囲
pub(crate) fn rewrite(plot: &Plot, l: Logs, space: &Space, dom: Domain) -> Drawn {
    use Plot as P;
    let boxes: [Interval; 3] = std::array::from_fn(|a| Interval::new(dom.lo[a], dom.hi[a]));
    // 符号と零点だけを見る式（陰関数・領域）
    let level = |p: &Program| l.field(p).balanced(&boxes);
    let boxed = |p: &Plot| -> Result<Box<Plot>, Drawn> {
        match rewrite(p, l, space, dom) {
            Drawn::Plot(p) => Ok(Box::new(p)),
            other => Err(other),
        }
    };
    Drawn::Plot(match plot {
        P::Param { .. } => return Drawn::Keep,
        P::Multi(ps) => {
            let mut out = Vec::with_capacity(ps.len());
            let mut real = false;
            for p in ps {
                match rewrite(p, l, space, dom) {
                    Drawn::Plot(p) => out.push(p),
                    Drawn::Real => real = true,
                    other => return other,
                }
            }
            if real {
                return Drawn::Real;
            }
            P::Multi(out)
        }
        P::Explicit { axis, names, prog, expr, rotated: false } => {
            let e = l.expr(expr, names);
            let e = if l.on(*axis) { Expr::Call(crate::functions::Func::Log10, vec![e]) } else { e };
            let mut prog = l.explicit(*axis, prog);
            // 切り口 z = f(x, y) は、曲線 f = 0
            if *axis == 2 && space.flat_slice {
                prog = prog.balanced(&boxes[..2]);
            }
            P::Explicit { axis: *axis, names: names.clone(), prog, expr: Box::new(e), rotated: false }
        }
        P::Implicit { prog, from, gpu, sides, .. } => {
            let shown = space.shown();
            P::Implicit {
                prog: level(prog),
                from: from.clone(),
                local: None,
                gpu: gpu.as_ref().map(|g| Box::new(GpuImplicit { prog: l.gpu(&g.prog, space), params: g.params.clone(), dims: g.dims })),
                slice_source: None,
                sides: sides.as_ref().map(|s| Box::new([l.expr(&s[0], &shown), l.expr(&s[1], &shown)])),
            }
        }
        P::Scalar { prog, expr, gpu } => P::Scalar {
            prog: l.field(prog),
            expr: Box::new(l.expr(expr, &space.shown())),
            gpu: gpu.as_ref().map(|g| Box::new(GpuImplicit { prog: l.gpu(&g.prog, space), params: g.params.clone(), dims: g.dims })),
        },
        // 変数を消した内壁・外壁・正確な判定は、座標をじかに読むので使わない（所属の式だけで塗る）
        P::Solid { prog, ranges, names, pair, .. } => P::Solid { pair: pair.as_ref().map(|c| c.iter().map(level).collect()), prog: level(prog), ranges: ranges.clone(), names: names.clone(), bounds: None, exact: None },
        P::Curve { sets, vars } => P::Curve { sets: l.components(sets, space), vars: vars.clone() },
        P::Surface { sets, vars } => P::Surface { sets: l.components(sets, space), vars: vars.clone() },
        P::Volume { sets, vars } => P::Volume { sets: l.components(sets, space), vars: vars.clone() },
        P::Sheets { sets, vars } => P::Sheets { sets: l.components(sets, space), vars: vars.clone() },
        P::ComplexPlane { inner, label } => match boxed(inner) {
            Ok(inner) => P::ComplexPlane { inner, label: label.clone() },
            Err(other) => return other,
        },
        P::Envelope { inner, label, equation } => match boxed(inner) {
            Ok(inner) => P::Envelope { inner, label: label.clone(), equation: equation.clone() },
            Err(other) => return other,
        },
        P::Locus(locus) => {
            if !locus.segments.is_empty() {
                crate::expand::add_note("対数の軸では、作図の線は描きません");
            }
            let mut out = (**locus).clone();
            out.sets = l.components(&out.sets, space);
            out.named = out.named.iter().map(|(n, p)| (n.clone(), l.components(std::slice::from_ref(p), space).remove(0))).collect();
            out.segments.clear();
            P::Locus(Box::new(out))
        }
        P::System { base, eqs, cuts, strict, faces, exact, gpu, scene, .. } => {
            let base = match base.as_deref().map(boxed).transpose() {
                Ok(b) => b,
                Err(other) => return other,
            };
            let all = |ps: &[Program]| ps.iter().map(level).collect::<Vec<_>>();
            P::System {
                base,
                eqs: all(eqs),
                cuts: all(cuts),
                strict: strict.clone(),
                faces: faces.iter().map(|f| f.iter().map(|(a, p)| (*a, l.explicit(*a, p))).collect()).collect(),
                exact: std::array::from_fn(|k| exact[k].as_ref().map(|ps| ps.iter().filter_map(|&p| l.point(p)).collect())),
                gpu: gpu.as_ref().map(|g| {
                    let all = |ps: &[Program]| ps.iter().map(|p| l.gpu(p, space)).collect::<Vec<_>>();
                    Box::new(GpuSystem { eqs: all(&g.eqs), cuts: all(&g.cuts), params: g.params.clone(), dims: g.dims })
                }),
                local: None,
                scene: scene.as_ref().map(|s| {
                    let mut s = s.clone();
                    let shown = space.shown();
                    for a in &mut s.atoms {
                        a.g = level(&a.g);
                        a.expr = a.expr.as_ref().map(|e| l.expr(e, &shown));
                    }
                    s
                }),
                subst: None,
            }
        }
        P::SetImage(_) | P::Ode(_) | P::Points { .. } | P::Limit { .. } => return Drawn::Real,
        // 機能の絵は [`scene`] で写す
        P::Scene(_) => return Drawn::Keep,
        P::Explicit { .. }
        | P::Tilted { .. }
        | P::Field { .. }
        | P::Arrows { .. }
        | P::Oriented { .. }
        | P::MultiLimit(_)
        | P::VectorLimit(_)
        | P::Distance(_)
        | P::PreimageLimit(_)
        | P::Weierstrass(_)
        | P::Knot(_)
        | P::Conformal(_)
        | P::Linear { .. }
        | P::Epicycles { .. } => return Drawn::Refuse,
    })
}

/// 置き換えて描く行に、対数の軸に出せない所（値・成分が 0 以下）があるか。`real` は本当の値の範囲、`range` は媒介変数の範囲
pub(crate) fn loses(plot: &Plot, l: Logs, real: Domain, space: &Space, range: &dyn Fn(&str) -> (f64, f64)) -> bool {
    use Plot as P;
    const N: usize = 400;
    let some_lost = |p: &Program, inputs: &[&[f64]]| {
        let mut out = vec![num_complex::Complex64::new(0.0, 0.0); N + 1];
        p.eval_batch(inputs, &mut out);
        out.into_iter().map(crate::eval::as_real).any(|v| v.is_finite() && v <= 0.0)
    };
    match plot {
        P::Explicit { axis: axis @ (0 | 1), prog, .. } if l.on(*axis) => {
            let free = 1 - axis;
            let (a, b) = (real.lo[free], real.hi[free]);
            let at = |t: f64| if l.on(free) { a * (b / a).powf(t) } else { a + (b - a) * t };
            let xs: Vec<f64> = (0..=N).map(|k| at(k as f64 / N as f64)).collect();
            some_lost(prog, &[&xs, &[0.0; N + 1]])
        }
        P::Curve { sets, vars } => {
            let (a, b) = range(&vars[0]);
            let ts: Vec<f64> = (0..=N).map(|k| a + (b - a) * k as f64 / N as f64).collect();
            sets.iter().any(|s| (0..2).filter(|&k| l.0[k]).any(|k| s.get(space.axes[k]).is_some_and(|p| some_lost(p, &[&ts]))))
        }
        P::Multi(ps) => ps.iter().any(|p| loses(p, l, real, space, range)),
        P::ComplexPlane { inner, .. } => loses(inner, l, real, space, range),
        P::System { base: Some(b), .. } => loses(b, l, real, space, range),
        _ => false,
    }
}

/// 解曲線を解くときの、誤差の許しの床: 見えている一番小さい値より 4 桁下（`real` は本当の値の範囲）
pub(crate) fn least(l: Logs, real: &Domain) -> f64 {
    (0..2).filter(|&a| l.0[a]).map(|a| 1e-4 * real.lo[a]).fold(f64::INFINITY, f64::min).max(1e-300)
}

/// 解曲線を区切る時刻（`t0` より後、`t1` まで。向きの順）。独立変数の軸 `axis` が対数なら範囲 `span` を対数で等分し、ほかは等分する
pub(crate) fn times(l: Logs, axis: Option<usize>, span: (f64, f64), t0: f64, t1: f64) -> Vec<f64> {
    const N: usize = 400;
    let geometric = axis.is_some_and(|a| l.on(a)) && span.0 > 0.0;
    let at = |k: usize| {
        let s = k as f64 / N as f64;
        if geometric { span.0 * (span.1 / span.0).powf(s) } else { span.0 + (span.1 - span.0) * s }
    };
    let (a, b) = (t0.min(t1), t0.max(t1));
    let mut out: Vec<f64> = (0..=N).map(at).filter(|&t| t > a && t < b).collect();
    if t1 < t0 {
        out.reverse();
    }
    out.push(t1);
    out
}

// ---- 注目する点 ----

/// 注目する点を調べる長方形（本当の値。[x0, x1, y0, y1]）: 対数の軸を 10 倍ごとに区切る。`only_x` なら縦は区切らない（y = f(x)）
pub(crate) fn tiles(l: Logs, v: [f64; 4], only_x: bool) -> Vec<[f64; 4]> {
    let cut = |a: usize| -> Vec<[f64; 2]> {
        let (lo, hi) = (v[2 * a], v[2 * a + 1]);
        if !l.0[a] || (a == 1 && only_x) {
            return vec![[lo, hi]];
        }
        let n = (hi / lo).log10().ceil().clamp(1.0, 40.0) as usize;
        let at = |k: usize| if k == 0 { lo } else if k == n { hi } else { lo * (hi / lo).powf(k as f64 / n as f64) };
        (0..n).map(|k| [at(k), at(k + 1)]).collect()
    };
    let ys = cut(1);
    cut(0).into_iter().flat_map(|x| ys.iter().map(move |y| [x[0], x[1], y[0], y[1]]).collect::<Vec<_>>()).collect()
}

/// 区切りごとの点（6 個ずつ [x, y, z, 種類, 塗り, 相手]）をつなぐ。区切りの線の上で 2 回見つかった点は 1 つにする
pub(crate) fn join_points(all: &mut Vec<f64>, new: &[f64]) {
    for p in new.chunks_exact(6) {
        let near = |a: f64, b: f64| (a - b).abs() <= 1e-7 * a.abs().max(b.abs());
        if !all.chunks_exact(6).any(|q| (0..2).all(|k| near(p[k], q[k])) && p[3] == q[3] && p[5] == q[5]) {
            all.extend_from_slice(p);
        }
    }
}

/// 区切りごとの知らせ [途中で切ったか, 相手の数, 相手ごとに (id, 途中で切ったか, 重なり)] をまとめる
pub(crate) fn join_info(all: &mut Vec<f64>, new: &[f64]) {
    all[0] = all[0].max(new[0]);
    for p in new[2..].chunks_exact(3) {
        match all[2..].chunks_exact_mut(3).find(|q| q[0] == p[0]) {
            // 重なり（2 は全部）は、どの区切りでも同じときだけそのまま
            Some(q) => (q[1], q[2]) = (q[1].max(p[1]), if q[2] == p[2] { q[2] } else { 1.0 }),
            None => {
                all.extend_from_slice(p);
                all[1] += 1.0;
            }
        }
    }
}

// ---- 本当の値で描いた形を写す ----

/// 写し方: 対数の軸・下の端（これより小さい所は画面の外なので切る。本当の値）・許す曲がり（画面の座標）
#[derive(Clone, Copy)]
struct Bend {
    l: Logs,
    floor: [f64; 2],
    tol: [f64; 2],
}

/// 二等分をくり返す深さの上限
const DEPTH: u32 = 14;

impl Bend {
    fn new(l: Logs, dom: Domain) -> Bend {
        let wide = |a: usize| (dom.hi[a] - dom.lo[a]).abs().max(f64::MIN_POSITIVE);
        let floor = |a: usize| if l.0[a] { 10f64.powf(dom.lo[a] - wide(a).max(1.0)).max(1e-300) } else { f64::NEG_INFINITY };
        Bend { l, floor: [floor(0), floor(1)], tol: [wide(0) / 3000.0, wide(1) / 3000.0] }
    }

    /// 画面の座標（正の値だけ）
    fn to(&self, a: usize, v: f64) -> f64 {
        if self.l.on(a) { v.log10() } else { v }
    }

    /// 下の端より小さい所を、下の端にそろえる
    fn raise(&self, a: usize, v: f64) -> f64 {
        if self.l.on(a) && v < self.floor[a] { self.floor[a] } else { v }
    }

    /// 下の端にそろえてから写す（塗りの底）
    fn clamp(&self, p: [f64; 3]) -> [f64; 3] {
        std::array::from_fn(|a| self.to(a, self.raise(a, p[a])))
    }

    /// 辺 ab を分ける割合と、曲がりの大きさ（許しの何倍か）。許しに収まっていれば `None`。両端を入れ替えても同じ点で分かれる
    fn split(&self, a: &[f64], b: &[f64]) -> Option<(f64, f64)> {
        let wide = |k: usize| (self.to(k, a[k]) - self.to(k, b[k])).abs() / self.tol[k];
        let k = (0..2).filter(|&k| self.l.0[k]).max_by(|&i, &j| wide(i).total_cmp(&wide(j)))?;
        if a[k] == b[k] {
            return None;
        }
        // 対数で見たまん中
        let t = ((a[k] * b[k]).sqrt() - a[k]) / (b[k] - a[k]);
        let off = |j: usize| (self.to(j, a[j] + (b[j] - a[j]) * t) - 0.5 * (self.to(j, a[j]) + self.to(j, b[j]))).abs() / self.tol[j];
        let worst = off(0).max(off(1));
        (worst > 1.0).then_some((t, worst))
    }

    /// 線分 ab を、下の端で切り、写した先で曲がる分だけ細かくした割合（両端を含む）。描く所が無ければ空
    fn steps(&self, a: &[f64; 3], b: &[f64; 3]) -> Vec<f64> {
        let (mut t0, mut t1) = (0.0f64, 1.0f64);
        for k in (0..2).filter(|&k| self.l.0[k]) {
            let (p, q, f) = (a[k], b[k], self.floor[k]);
            match (p >= f, q >= f) {
                (true, true) => {}
                (false, false) => return Vec::new(),
                (false, true) => t0 = t0.max((f - p) / (q - p)),
                (true, false) => t1 = t1.min((f - p) / (q - p)),
            }
        }
        if t0 > t1 {
            return Vec::new();
        }
        let at = |t: f64| -> [f64; 2] { std::array::from_fn(|k| self.raise(k, lerp(a[k], b[k], t))) };
        let mut out = vec![t0];
        let mut stack = vec![(t0, t1, 0u32)];
        while let Some((p, q, depth)) = stack.pop() {
            match self.split(&at(p), &at(q)) {
                Some((t, _)) if depth < DEPTH && t > 0.0 && t < 1.0 => {
                    let m = p + (q - p) * t;
                    stack.push((m, q, depth + 1));
                    stack.push((p, m, depth + 1));
                }
                _ => out.push(q),
            }
        }
        out
    }
}

/// a と b を 1 − t : t に混ぜる（端はちょうど）
fn lerp(a: f64, b: f64, t: f64) -> f64 {
    if t == 0.0 {
        a
    } else if t == 1.0 {
        b
    } else {
        a + (b - a) * t
    }
}

/// 対数の軸の成分が 0 以下か（切れ目は数えない）
fn lost(l: Logs, p: &[f64; 3]) -> bool {
    p[0].is_finite() && p[1].is_finite() && (0..2).any(|a| l.0[a] && p[a] <= 0.0)
}

/// 折れ線（NaN で切る）を細かくする手順
struct Plan {
    /// 新しい頂点: 元の頂点 a と b を 1 − t : t に混ぜる。切れ目は `None`
    points: Vec<Option<(usize, usize, f64)>>,
    /// 元の頂点の、新しい番号
    first: Vec<usize>,
}

fn plan(points: &[[f64; 3]], steps: &dyn Fn(&[f64; 3], &[f64; 3]) -> Vec<f64>) -> Plan {
    let ok = |p: &[f64; 3]| p.iter().all(|v| v.is_finite());
    let mut out = Vec::with_capacity(points.len());
    let mut first = Vec::with_capacity(points.len());
    for i in 0..points.len() {
        if i > 0 && ok(&points[i - 1]) && ok(&points[i]) {
            match steps(&points[i - 1], &points[i]).split_first() {
                Some((&t0, rest)) => {
                    if t0 > 0.0 {
                        out.push(None);
                        out.push(Some((i - 1, i, t0)));
                    }
                    out.extend(rest.iter().map(|&t| Some((i - 1, i, t))));
                }
                None => out.push(None),
            }
            first.push(out.len() - 1);
        } else {
            first.push(out.len());
            out.push(ok(&points[i]).then_some((i, i, 0.0)));
        }
    }
    Plan { points: out, first }
}

impl Plan {
    /// 頂点ごとの数を混ぜる
    fn values(&self, v: &dyn Fn(usize) -> f64) -> Vec<f64> {
        self.points.iter().map(|m| m.map_or(f64::NAN, |(a, b, t)| lerp(v(a), v(b), t))).collect()
    }

    /// 頂点の座標を混ぜて写す。0 以下（下の端より下）は切れ目
    fn mapped(&self, b: &Bend, at: &dyn Fn(usize) -> [f64; 3]) -> Vec<[f64; 3]> {
        let point = |m: &Option<(usize, usize, f64)>| {
            let (i, j, t) = (*m)?;
            let (p, q) = (at(i), at(j));
            let r: [f64; 3] = std::array::from_fn(|k| lerp(p[k], q[k], t));
            // 切った端は、丸めで下の端をわずかに割ることがある
            let above = (0..2).all(|k| !b.l.0[k] || r[k] >= b.floor[k] * (1.0 - 1e-6) - f64::EPSILON * p[k].abs().max(q[k].abs()) && (r[k] > 0.0 || t > 0.0 && t < 1.0));
            above.then(|| b.clamp(r))
        };
        self.points.iter().map(|m| point(m).unwrap_or([f64::NAN; 3])).collect()
    }
}

fn triples(v: &[f32]) -> Vec<[f64; 3]> {
    v.chunks_exact(3).map(crate::origin::abs3).collect()
}

/// 線（NaN で切った点の列）を写す
pub(crate) fn map_line(v: &mut Vec<f32>, l: Logs, dom: Domain) {
    if v.is_empty() {
        return;
    }
    let b = Bend::new(l, dom);
    let pts = triples(v);
    // 0 にとても近い所（画面の下の外）は、計算の誤差で負になっただけのことがあるので数えない
    if pts.iter().any(|p| lost(l, p) && (0..2).any(|a| l.0[a] && p[a] < -b.floor[a])) {
        note_lost();
    }
    let p = plan(&pts, &|a, c| b.steps(a, c));
    *v = p.mapped(&b, &|i| pts[i]).into_iter().flat_map(crate::origin::p32).collect();
}

/// 点（3 つずつ）を写す。0 以下の点は捨てる
pub(crate) fn map_dots(v: &mut Vec<f32>, l: Logs) {
    let pts = triples(v);
    if pts.iter().any(|p| lost(l, p)) {
        note_lost();
    }
    *v = pts.into_iter().filter_map(|p| l.point(p)).flat_map(crate::origin::p32).collect();
}

/// 三角形の頂点（座標の後ろに、混ぜる値）
type Corner = [f64; 6];

fn mix(a: &Corner, b: &Corner, t: f64) -> Corner {
    std::array::from_fn(|k| lerp(a[k], b[k], t))
}

/// 下の端で切ってから、写した先で曲がる辺を分けた三角形（座標は本当の値）。隣り合う三角形は、共有する辺を同じ所で分ける
fn bend_triangle(b: &Bend, tri: [Corner; 3], out: &mut Vec<[Corner; 3]>) {
    let mut poly = tri.to_vec();
    for k in (0..2).filter(|&k| b.l.0[k]) {
        let f = b.floor[k];
        if poly.iter().all(|p| p[k] >= f) {
            continue;
        }
        let mut next = Vec::with_capacity(poly.len() + 1);
        for i in 0..poly.len() {
            let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
            if p[k] >= f {
                next.push(p);
            }
            if (p[k] >= f) != (q[k] >= f) {
                let mut c = mix(&p, &q, (f - p[k]) / (q[k] - p[k]));
                c[k] = f;
                next.push(c);
            }
        }
        poly = next;
    }
    for i in 2..poly.len() {
        let mut stack = vec![([poly[0], poly[i - 1], poly[i]], 0u32)];
        while let Some((t, depth)) = stack.pop() {
            let worst = (0..3).filter_map(|e| b.split(&t[e], &t[(e + 1) % 3]).map(|(s, off)| (e, s, off))).max_by(|x, y| x.2.total_cmp(&y.2));
            match worst {
                Some((e, s, _)) if depth < 3 * DEPTH && s > 0.0 && s < 1.0 => {
                    let (p, q, r) = (t[e], t[(e + 1) % 3], t[(e + 2) % 3]);
                    let m = mix(&p, &q, s);
                    stack.push(([p, m, r], depth + 1));
                    stack.push(([m, q, r], depth + 1));
                }
                _ => out.push(t),
            }
        }
    }
}

/// 塗り（三角形）を写す。頂点の色は混ぜる
fn map_surface(m: &mut Mesh, l: Logs, dom: Domain) {
    let b = Bend::new(l, dom);
    let pts = triples(&m.positions);
    if pts.iter().any(|p| lost(l, p)) {
        note_lost();
    }
    let colored = m.complex.len() == m.positions.len();
    let corner = |i: u32| -> Corner {
        let i = i as usize;
        let c = |k: usize| if colored { f64::from(m.complex[3 * i + k]) } else { 0.0 };
        [pts[i][0], pts[i][1], pts[i][2], c(0), c(1), c(2)]
    };
    let mut out = Vec::new();
    for t in m.indices.chunks_exact(3) {
        let t = [corner(t[0]), corner(t[1]), corner(t[2])];
        if t.iter().flatten().all(|v| v.is_finite()) {
            bend_triangle(&b, t, &mut out);
        }
    }
    let mut new = Mesh { keep_full: m.keep_full, note: std::mem::take(&mut m.note), stats: m.stats, ..Default::default() };
    for (i, c) in out.iter().flatten().enumerate() {
        new.positions.extend(crate::origin::p32(b.clamp([c[0], c[1], c[2]])));
        if colored {
            new.complex.extend([c[3] as f32, c[4] as f32, c[5] as f32]);
        }
        new.indices.push(i as u32);
    }
    crate::mesh::compute_normals(&mut new);
    *m = new;
}

/// 本当の値の範囲 `real` で作った図形を、画面の座標に写す（[`Drawn::Real`]）。GPU の道・画像は本当の値の絵なので使わない
pub(crate) fn map_built(b: &mut Built, l: Logs, ctx: &Ctx, real: Domain) {
    if let Some(sh) = b.shape.take() {
        b.inner = crate::flat_finish(crate::mesh::project(&sh, &ctx.view, real), b.curve, ctx.flat_slice, ctx.flat_pos());
        b.curve |= ctx.flat_slice;
    }
    let dom = ctx.dom;
    if b.curve || b.inner.indices.is_empty() {
        map_line(&mut b.inner.positions, l, dom);
    } else {
        map_surface(&mut b.inner, l, dom);
    }
    let Built { inner, outline, extra, .. } = b;
    for v in [&mut inner.edge_lines, &mut outline.0, &mut outline.1, extra] {
        map_line(v, l, dom);
    }
    map_dots(&mut b.holes, l);
    map_dots(&mut b.marks.0, l);
    b.marks.1 = b.marks.0.clone();
    b.source_holes.clear();
    b.source_dashed.clear();
    b.fields.clear();
    b.gpu2d = None;
    b.set_raster = None;
}

// ---- 機能の絵（Scene）を写す ----

/// 絵の全部を写す。`dom` は画面の座標の範囲。写せない部分（字や番号のあるマス目）は消して、説明に足す
pub fn scene(s: &mut Scene, l: Logs, dom: Domain) {
    let b = Bend::new(l, dom);
    let mut missing = false;
    let mut tracks = s.frames.as_mut().map(|f| std::mem::take(&mut f.tracks)).unwrap_or_default();
    for (k, layer) in s.lines.iter_mut().enumerate() {
        line_layer(layer, &b, of(&mut tracks, Target::Lines(k)), &mut missing);
    }
    for (k, layer) in s.points.iter_mut().enumerate() {
        dots_layer(layer, &b, of(&mut tracks, Target::Points(k)), &mut missing);
    }
    for (k, layer) in s.fills.iter_mut().enumerate() {
        let own = of(&mut tracks, Target::Fills(k));
        if layer.grid.is_none() && own.is_empty() {
            fill_layer(layer, &b);
        } else {
            clamp_layer(layer, &b, own);
        }
    }
    let arrow = |p: [f64; 3]| l.point(p).unwrap_or([f64::NAN; 3]);
    let own = of(&mut tracks, Target::Arrows);
    if own.is_empty() {
        let n = s.arrows.len();
        s.arrows.retain_mut(|a| match (l.point(a.from), l.point(a.to)) {
            (Some(p), Some(q)) => {
                (a.from, a.to) = (p, q);
                true
            }
            _ => false,
        });
        missing |= s.arrows.len() < n;
    } else {
        for a in &mut s.arrows {
            (a.from, a.to) = (arrow(a.from), arrow(a.to));
        }
        for t in own.into_iter().filter(|t| t.part == Part::All) {
            t.data.chunks_exact_mut(3).for_each(|p| p.copy_from_slice(&arrow([p[0], p[1], p[2]])));
        }
    }
    if let Some(c) = s.cells.take() {
        if c.numbers || !c.texts.is_empty() || c.index.is_some() {
            s.notes.push(format!("マス目は、{REFUSED}"));
            tracks.retain(|t| t.target != Target::Cells);
        } else {
            let from = bins(&c.raster, l, &b, dom);
            let one = c.raster.data.len().max(1);
            for t in of(&mut tracks, Target::Cells) {
                t.data = t.data.chunks_exact(one).flat_map(|f| from.pick(f, c.raster.channels, f64::NAN)).collect();
            }
            let data = from.pick(&c.raster.data, c.raster.channels, f32::NAN);
            let raster = Raster { w: from.xs.len(), h: from.ys.len(), rect: from.rect, data, blobs: Vec::new(), blob_class: Vec::new(), ..c.raster };
            s.cells = Some(Cells { raster, numbers: false, texts: Vec::new(), index: None });
        }
    }
    s.labels.retain_mut(|t| l.point(t.at).map(|p| t.at = p).is_some());
    // つかめる点は、画面との受け渡しがどれも本当の値なので、写さない（画面が置くときに写す）
    s.handles.retain(|h| l.point(h.at).is_some());
    s.actions.retain(|a| !matches!(a.what, Act::Zoom(_)));
    if let Some(f) = &mut s.frames {
        f.tracks = tracks;
    }
    if missing {
        note_lost();
    }
}

/// ある層のコマ
fn of(tracks: &mut [Track], target: Target) -> Vec<&mut Track> {
    tracks.iter_mut().filter(|t| t.target == target).collect()
}

fn points_of(layer: &Layer) -> Vec<[f64; 3]> {
    layer.points.chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect()
}

/// コマごとに動く線の、元の点の間を分ける数（どのコマでも同じ分け方。点の数がコマで変わらないように）
const MOVING: usize = 8;

fn line_layer(layer: &mut Layer, b: &Bend, tracks: Vec<&mut Track>, missing: &mut bool) {
    let pts = points_of(layer);
    *missing |= pts.iter().any(|p| lost(b.l, p));
    let one = pts.len();
    let n = if one > 400 { 1 } else { MOVING };
    let moving = tracks.iter().any(|t| matches!(t.part, Part::All | Part::Axis(_)));
    let p = if moving { plan(&pts, &|_, _| (0..=n).map(|k| k as f64 / n as f64).collect()) } else { plan(&pts, &|x, y| b.steps(x, y)) };
    for t in tracks {
        let per = |k: usize| t.data.chunks_exact((k * one).max(1));
        t.data = match t.part {
            Part::All => per(3).flat_map(|f| p.mapped(b, &|i| [f[3 * i], f[3 * i + 1], f[3 * i + 2]])).flatten().collect(),
            Part::Axis(a) => {
                let a = a as usize;
                let to = |v: f64| if b.l.on(a) && !(v > 0.0) { f64::NAN } else { b.to(a, v) };
                per(1).flat_map(|f| p.values(&|i| f[i])).map(to).collect()
            }
            Part::Values | Part::Raised => per(1).flat_map(|f| p.values(&|i| f[i])).collect(),
            Part::Shown => t.data.chunks_exact(2).flat_map(|r| shown(r[0] as usize, r[1] as usize, &p)).collect(),
        };
    }
    if !layer.values.is_empty() {
        layer.values = p.values(&|i| f64::from(layer.values[i])).into_iter().map(|v| v as f32).collect();
    }
    for k in &mut layer.pieces {
        *k = p.first.get(*k as usize).map_or(p.points.len(), |&v| v) as u32;
    }
    layer.points = p.mapped(b, &|i| pts[i]).into_iter().flatten().collect();
}

/// 見せる頂点の範囲 [始まり, 数] を、細かくした後の番号に
fn shown(start: usize, count: usize, p: &Plan) -> [f64; 2] {
    let at = |i: usize| p.first.get(i).copied().unwrap_or(p.points.len());
    let end = if count == 0 { at(start) } else { (at(start + count - 1) + 1).min(p.points.len()) };
    [at(start) as f64, end.saturating_sub(at(start)) as f64]
}

/// 点の層。0 以下の点は値なしにする（番号を保つ）
fn dots_layer(layer: &mut Layer, b: &Bend, tracks: Vec<&mut Track>, missing: &mut bool) {
    let to = |p: [f64; 3]| b.l.point(p).unwrap_or([f64::NAN; 3]);
    let pts = points_of(layer);
    *missing |= pts.iter().any(|p| lost(b.l, p));
    layer.points = pts.into_iter().flat_map(to).collect();
    for t in tracks {
        match t.part {
            Part::All => t.data.chunks_exact_mut(3).for_each(|p| p.copy_from_slice(&to([p[0], p[1], p[2]]))),
            Part::Axis(a) if b.l.on(a as usize) => t.data.iter_mut().for_each(|v| *v = if *v > 0.0 { v.log10() } else { f64::NAN }),
            _ => {}
        }
    }
}

/// 動かない塗り: 切って、細かくして写す（棒の底の 0 は、画面の下の外まで伸びる）
fn fill_layer(layer: &mut Layer, b: &Bend) {
    let pts = points_of(layer);
    let value = |i: usize| layer.values.get(i).map_or(0.0, |&v| f64::from(v));
    let (mut points, mut values) = (Vec::with_capacity(layer.points.len()), Vec::new());
    let mut starts = Vec::with_capacity(pts.len() / 3 + 1);
    let mut out = Vec::new();
    for (k, t) in pts.chunks_exact(3).enumerate() {
        starts.push(points.len() / 3);
        let tri: [Corner; 3] = std::array::from_fn(|j| [t[j][0], t[j][1], t[j][2], value(3 * k + j), 0.0, 0.0]);
        if !tri.iter().flatten().all(|v| v.is_finite()) {
            continue;
        }
        out.clear();
        bend_triangle(b, tri, &mut out);
        for c in out.iter().flatten() {
            points.extend(b.clamp([c[0], c[1], c[2]]));
            values.push(c[3] as f32);
        }
    }
    starts.push(points.len() / 3);
    for k in &mut layer.pieces {
        *k = starts[(*k as usize / 3).min(starts.len() - 1)] as u32;
    }
    if !layer.values.is_empty() {
        layer.values = values;
    }
    layer.points = points;
}

/// 動く塗り・格子の面: 頂点の数を変えずに写す
fn clamp_layer(layer: &mut Layer, b: &Bend, tracks: Vec<&mut Track>) {
    layer.points = points_of(layer).into_iter().flat_map(|p| b.clamp(p)).collect();
    for t in tracks {
        match t.part {
            Part::All => t.data.chunks_exact_mut(3).for_each(|p| p.copy_from_slice(&b.clamp([p[0], p[1], p[2]]))),
            Part::Axis(a) => t.data.iter_mut().for_each(|v| *v = b.to(a as usize, b.raise(a as usize, *v))),
            _ => {}
        }
    }
}

/// 画像を対数の軸に置き直す: 新しい画素の、横・縦の元の画素の番号
struct Bins {
    xs: Vec<Option<usize>>,
    ys: Vec<Option<usize>>,
    /// 元の横の画素の数
    w: usize,
    /// 新しい範囲（画面の座標）
    rect: [f64; 4],
}

fn bins(r: &Raster, l: Logs, b: &Bend, dom: Domain) -> Bins {
    let side = |a: usize, n: usize| -> (Vec<Option<usize>>, f64, f64) {
        let (lo, hi) = (r.rect[2 * a], r.rect[2 * a + 1]);
        if !l.0[a] {
            return ((0..n).map(Some).collect(), lo, hi);
        }
        // 描く範囲と重なる所だけ
        let (p, q) = (b.to(a, b.raise(a, lo)).max(dom.lo[a]), b.to(a, b.raise(a, hi)).min(dom.hi[a]));
        if q <= p {
            return (vec![None], dom.lo[a], dom.hi[a]);
        }
        let m = n.clamp(1024, 4096);
        let at = |k: usize| {
            let v = 10f64.powf(p + (q - p) * (k as f64 + 0.5) / m as f64);
            let i = ((v - lo) / (hi - lo) * n as f64).floor();
            (i >= 0.0 && i < n as f64).then_some(i as usize)
        };
        ((0..m).map(at).collect(), p, q)
    };
    let (xs, x0, x1) = side(0, r.w);
    let (ys, y0, y1) = side(1, r.h);
    Bins { xs, ys, w: r.w, rect: [x0, x1, y0, y1] }
}

impl Bins {
    fn pick<T: Copy>(&self, data: &[T], channels: usize, none: T) -> Vec<T> {
        let mut out = Vec::with_capacity(self.xs.len() * self.ys.len() * channels);
        for y in &self.ys {
            for x in &self.xs {
                out.extend((0..channels).map(|c| match (x, y) {
                    (Some(x), Some(y)) => data[(y * self.w + x) * channels + c],
                    _ => none,
                }));
            }
        }
        out
    }
}
