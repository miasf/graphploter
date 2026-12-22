//! 2 次元の時間発展の 1 歩（文書 25 の FV15）: 係数が定数の偶数階の項（$\Delta u$ など）は**変換で対角にして厳密に**、残りは陽的に進める。
//!
//! 空間は $n_x \times n_y$ 個のマスで、値はマスの真ん中に置く（並びは下の行から。端の外の値の作り方は `pde1.rs` と同じ折り返し）。
//! この格子の 2 階差分は、端が傾き 0 なら余弦、値 0 なら正弦、くり返しならフーリエの波でちょうど対角になる（[`waves`]）。
//! だから $u_t = Lu + N(u)$ の $L$ は $e^{tL}$ をそのまま掛ければよく、向きごとに分ける誤差も、$h^2$ に比例する刻みの制限も無い。
//! 波 $u_{tt} = c^2\Delta u$ も、$(u, u_t)$ の 2×2 の行列の指数で厳密に進む（大きさが減らない）
//!
//! 時間の進め方（[`Spec`] から決まる）
//! - $N$ が無い: $e^{\tau L}$ を掛けるだけ（1 コマ 1 歩）
//! - $L$ がある: 指数型の 4 段 4 次のルンゲ・クッタ（ETDRK4。コックス・マシューズ）。誤差は、次の歩の 1 段目を使う 3 次の公式との差
//! - 係数が場所や値で変わる拡散がある: 段の数を増やすほど安定な範囲が $s^2$ で広がる、陽的なルンゲ・クッタ・チェビシェフ（RKC。2 次）。
//!   段の数は $1/h$ にしか比例しない
//! - どちらも無い: 流れ（跳びができる）は 3 段 3 次のルンゲ・クッタ（SSP）、ほかは 4 段 4 次のルンゲ・クッタ
//!
//! 流れ $(G)_x$・$(G)_y$ は 1 次元と同じ、境目での左右の値を使う保存の形

use std::rc::Rc;

use crate::pde1::{node_stencil, radius, End, Num, Outcome};

pub mod waves;
use waves::{transpose, Basis, Transform};

type Fields = Vec<Vec<f64>>;

/// 端の外に作る値の数
const GHOST: usize = 2;
/// 刻みを半分にしていく回数の終わり（ここまで縮めても進めなければ、発散か、値が決まらない）
const DEEPEST: i32 = 40;
/// 変換の丸めで付いた、値の無い所の細かな数を 0 と見る大きさ（いちばん大きな値との比）。u(1 − u) のような式で、−10⁻¹⁷ から育たないように
const DUST: f64 = 1e-13;

/// 空間のマス（[横, 縦]）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Grid {
    /// 横・縦の両端
    pub span: [[f64; 2]; 2],
    pub n: [usize; 2],
    pub periodic: [bool; 2],
}

impl Grid {
    pub fn h(&self, d: usize) -> f64 {
        (self.span[d][1] - self.span[d][0]) / self.n[d] as f64
    }
    /// 向き d の、マスの真ん中の座標
    pub fn centers(&self, d: usize) -> Vec<f64> {
        (0..self.n[d]).map(|i| self.span[d][0] + (i as f64 + 0.5) * self.h(d)).collect()
    }
    /// 向き d の、マスの境目の座標（両端も）
    fn faces(&self, d: usize) -> Vec<f64> {
        (0..=self.n[d]).map(|i| self.span[d][0] + i as f64 * self.h(d)).collect()
    }
    /// マスの数
    pub fn cells(&self) -> usize {
        self.n[0] * self.n[1]
    }
    /// 全部のマスの真ん中（x の列, y の列。下の行から）
    pub fn points(&self) -> [Vec<f64>; 2] {
        product(&self.centers(0), &self.centers(1))
    }
}

/// 横の座標の列 × 縦の座標の列の、全部の組（下の行から）
pub fn product(xs: &[f64], ys: &[f64]) -> [Vec<f64>; 2] {
    [ys.iter().flat_map(|_| xs.iter().copied()).collect(), ys.iter().flat_map(|y| xs.iter().map(move |_| *y)).collect()]
}

/// 係数が定数の項: 式 `eq` の中の `coef` × （状態 `of` の $\partial_x^a\partial_y^b$。$a$・$b$ は偶数で 4 まで）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lin {
    pub eq: usize,
    pub of: usize,
    pub orders: [usize; 2],
    pub coef: f64,
}

/// 保存の形の項 $(G)_x$・$(G)_y$
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flux {
    pub eq: usize,
    /// 0: 横・1: 縦
    pub dir: usize,
    /// $G$ が（微分を除いても）値によるか。よるなら、境目の左右の値から流れを決める
    pub advective: bool,
}

/// 解く問題の形。式の値は [`Model`] に聞く
#[derive(Debug, Clone)]
pub struct Spec {
    pub grid: Grid,
    pub states: usize,
    /// 状態ごとの端 [左, 右]・[下, 上]
    pub ends: Vec<[[End; 2]; 2]>,
    /// 端の値・傾きに 0 でないものがあるか・時刻で変わるか
    pub edges: bool,
    pub moving_edges: bool,
    /// 端の組が違う状態どうしの項は入れない（同じ波で対角にならない）
    pub lin: Vec<Lin>,
    /// 残りの項（[`Fun::Rest`]）がある式
    pub rest: Vec<bool>,
    pub fluxes: Vec<Flux>,
    /// 波の進む速さの行列の成分（式, 状態, 向き）。値は [`Fun::Speed`]
    pub speeds: Vec<(usize, usize, usize)>,
    /// 係数が場所や値で変わる拡散（状態, 向き）。係数は [`Fun::Spread`]
    pub spreads: Vec<(usize, usize)>,
    /// 波の組（$u$ の番号, $u_t$ の番号）
    pub waves: Vec<(usize, usize)>,
    /// 式の中で使う列（状態, 横の階数, 縦の階数）。[`Model::eval`] の `cols` の順
    pub cols: Vec<[usize; 3]>,
    /// 係数が定数の 2 階微分を、4 次の精度（$\delta^2 - \delta^4/12$）にするか。端の値・傾きが 0 のときだけ
    pub fourth: bool,
}

/// [`Model`] に聞く値
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fun {
    /// 端の値か傾き（状態, 向き, 0: 左か下・1: 右か上）
    End(usize, usize, usize),
    /// 式の残りの項
    Rest(usize),
    /// 流れ $G$（境目で）
    Flux(usize),
    /// 速さの行列の成分
    Speed(usize),
    /// 変わる拡散の係数
    Spread(usize),
    /// 向きを調べる、いちばん高い階の微分の係数（[`Solver::nodes`] で聞くだけ。計算には使わない）
    Top(usize),
}

/// 式の値。`cols` は [`Spec::cols`] の順の列（端では空）
pub trait Model {
    fn eval(&self, f: Fun, t: f64, x: &[f64], y: &[f64], cols: &[Vec<f64>], out: &mut [f64]);
}

/// 計算の途中（続きから進めるために覚える）
#[derive(Debug, Clone)]
pub struct State {
    pub y: Fields,
    /// 変換した値（対角にする道のとき）と、今の値での N
    hat: Fields,
    first: Option<Fields>,
    /// コマの中で進んだ割合と、刻み（コマの $2^{-level}$ 倍）
    frac: f64,
    level: i32,
    peak: Vec<f64>,
    /// 進めた歩の数
    pub steps: usize,
}

impl State {
    pub fn new(y: Fields) -> State {
        let peak = y.iter().map(|c| largest(c)).collect::<Vec<_>>();
        State { y, hat: Vec::new(), first: None, frac: 0.0, level: 0, peak, steps: 0 }
    }
}

/// 一緒に進める状態の組の、1 つの刻みでの係数（状態の組 × 波の数）
struct Block {
    states: Vec<usize>,
    /// $e^z$・$e^{z/2}$・$\frac12\varphi_1(z/2)$・3 つの重み（どれも 状態² × 波の数）
    tables: [Vec<f64>; 6],
}
const FULL: usize = 0;
const HALF: usize = 1;
const PUSH: usize = 2;
const W1: usize = 3;
const W2: usize = 4;
const W3: usize = 5;

/// 1 つの刻みの係数
struct Step {
    level: i32,
    span: u64,
    blocks: Vec<Block>,
}

pub struct Solver<'a> {
    spec: &'a Spec,
    model: &'a dyn Model,
    h: [f64; 2],
    points: [Vec<f64>; 2],
    /// 横・縦の境目の点
    faces: [[Vec<f64>; 2]; 2],
    /// 対角にする道か
    spectral: bool,
    /// 状態ごとの変換 [横, 縦]
    transforms: Vec<[Rc<Transform>; 2]>,
    steps: Vec<Rc<Step>>,
    /// 端の値・傾きから L に加わる量（時刻で変わらないとき）
    lift: Option<Fields>,
    work: [Vec<f64>; 2],
    turned: Vec<f64>,
}

impl<'a> Solver<'a> {
    pub fn new(spec: &'a Spec, model: &'a dyn Model) -> Solver<'a> {
        let g = &spec.grid;
        let (xs, ys) = (g.centers(0), g.centers(1));
        let used = |d: usize| spec.fluxes.iter().any(|f| f.dir == d);
        let faces = [
            if used(0) { product(&g.faces(0), &ys) } else { [Vec::new(), Vec::new()] },
            if used(1) { product(&xs, &g.faces(1)) } else { [Vec::new(), Vec::new()] },
        ];
        let spectral = !spec.lin.is_empty() && spec.spreads.is_empty();
        let mut made: Vec<(usize, Basis, Rc<Transform>)> = Vec::new();
        let mut make = |d: usize, basis: Basis| {
            if let Some(m) = made.iter().find(|m| m.0 == d && m.1 == basis) {
                return m.2.clone();
            }
            let t = Rc::new(Transform::new(g.n[d], g.n[1 - d], basis));
            made.push((d, basis, t.clone()));
            t
        };
        let transforms = if spectral { spec.ends.iter().map(|e| [0, 1].map(|d| make(d, Basis::of(e[d], g.periodic[d])))).collect() } else { Vec::new() };
        Solver {
            h: [g.h(0), g.h(1)],
            points: g.points(),
            faces,
            spectral,
            transforms,
            steps: Vec::new(),
            lift: None,
            work: [Vec::new(), Vec::new()],
            turned: vec![0.0; if spectral { g.cells() } else { 0 }],
            spec,
            model,
        }
    }

    // -----------------------------------------------------------------------
    // 変換
    // -----------------------------------------------------------------------

    /// マスの値 → 波の大きさ（横の波の番号ごとの行）
    fn forward(&mut self, c: usize, v: &[f64]) -> Vec<f64> {
        let [nx, ny] = self.spec.grid.n;
        let [tx, ty] = self.transforms[c].clone();
        self.turned.copy_from_slice(v);
        ty.apply(&mut self.turned, nx, false, &mut self.work);
        let mut out = vec![0.0; v.len()];
        transpose(&self.turned, ny, nx, &mut out);
        tx.apply(&mut out, ny, false, &mut self.work);
        out
    }

    /// 波の大きさ → マスの値
    fn inverse(&mut self, c: usize, v: &[f64]) -> Vec<f64> {
        let [nx, ny] = self.spec.grid.n;
        let [tx, ty] = self.transforms[c].clone();
        self.turned.copy_from_slice(v);
        tx.apply(&mut self.turned, ny, true, &mut self.work);
        let mut out = vec![0.0; v.len()];
        transpose(&self.turned, nx, ny, &mut out);
        ty.apply(&mut out, nx, true, &mut self.work);
        out
    }

    /// 全部の状態の [`Solver::inverse`]。変換の丸めで付いた細かな数（[`DUST`]）は 0 にする
    fn inverse_all(&mut self, hat: &Fields, peak: &[f64]) -> Fields {
        let mut out: Fields = (0..hat.len()).map(|c| self.inverse(c, &hat[c])).collect();
        for (c, p) in out.iter_mut().zip(peak) {
            c.iter_mut().filter(|v| v.abs() < DUST * p).for_each(|v| *v = 0.0);
        }
        out
    }

    /// 波 [横の番号, 縦の番号] での、状態 c の 2 階差分（÷ h²。負の数）
    fn symbols(&self, c: usize) -> [Vec<f64>; 2] {
        [0, 1].map(|d| self.transforms[c][d].eigen.iter().map(|e| -e / (self.h[d] * self.h[d])).collect())
    }

    /// 一緒に進める状態の組（L の中でつながっているもの）
    fn groups(&self) -> Vec<Vec<usize>> {
        let n = self.spec.states;
        let mut of: Vec<usize> = (0..n).collect();
        let links = self.spec.lin.iter().map(|l| (l.eq, l.of)).chain(self.spec.waves.iter().copied());
        for (a, b) in links {
            let (a, b) = (of[a], of[b]);
            of.iter_mut().filter(|v| **v == b).for_each(|v| *v = a);
        }
        let mut out: Vec<Vec<usize>> = Vec::new();
        for c in 0..n {
            match out.iter_mut().find(|g| of[g[0]] == of[c]) {
                Some(g) => g.push(c),
                None => out.push(vec![c]),
            }
        }
        out
    }

    /// 刻み span × 2^(−level) の係数
    fn step(&mut self, span: f64, level: i32) -> Rc<Step> {
        if let Some(s) = self.steps.iter().find(|s| s.level == level && s.span == span.to_bits()) {
            return s.clone();
        }
        let dt = span * f64::powi(2.0, -level);
        let [nx, ny] = self.spec.grid.n;
        let blocks = self
            .groups()
            .into_iter()
            .map(|states| {
                let s = states.len();
                let mut tables: [Vec<f64>; 6] = std::array::from_fn(|_| vec![0.0; s * s * nx * ny]);
                let [lx, ly] = self.symbols(states[0]);
                let at = |c: usize| states.iter().position(|&v| v == c);
                // 項を、組の中の番号で
                let lin: Vec<(usize, usize, [usize; 2], f64)> = self.spec.lin.iter().filter_map(|l| Some((at(l.eq)?, at(l.of)?, l.orders, l.coef))).collect();
                let links: Vec<(usize, usize)> = self.spec.waves.iter().filter_map(|&(u, w)| Some((at(u)?, at(w)?))).collect();
                let mut m = vec![0.0; s * s];
                let mut phi = Phi::new(s);
                for kx in 0..nx {
                    for ky in 0..ny {
                        let l = [lx[kx], ly[ky]];
                        m.fill(0.0);
                        for &(eq, of, orders, coef) in &lin {
                            let v = match orders {
                                [2, 0] | [0, 2] if self.spec.fourth => {
                                    let d = usize::from(orders[1] == 2);
                                    l[d] - self.h[d] * self.h[d] / 12.0 * l[d] * l[d]
                                }
                                [a, b] => l[0].powi(a as i32 / 2) * l[1].powi(b as i32 / 2),
                            };
                            m[eq * s + of] += coef * v;
                        }
                        for &(u, w) in &links {
                            m[u * s + w] += 1.0;
                        }
                        m.iter_mut().for_each(|v| *v *= dt);
                        phi.set(&m);
                        let k = kx * ny + ky;
                        for rc in 0..s * s {
                            let [e, p1, p2, p3] = [0, 1, 2, 3].map(|j| phi.whole[j][rc]);
                            let put = [e, phi.half[0][rc], 0.5 * phi.half[1][rc], p1 - 3.0 * p2 + 4.0 * p3, 2.0 * p2 - 4.0 * p3, 4.0 * p3 - p2];
                            for (t, v) in tables.iter_mut().zip(put) {
                                t[rc * nx * ny + k] = v;
                            }
                        }
                    }
                }
                Block { states, tables }
            })
            .collect();
        if self.steps.len() >= 6 {
            self.steps.remove(0);
        }
        let step = Rc::new(Step { level, span: span.to_bits(), blocks });
        self.steps.push(step.clone());
        step
    }

    // -----------------------------------------------------------------------
    // 端の外の値・列
    // -----------------------------------------------------------------------

    /// 端の外の値を足した並び（幅・高さとも + 4）
    fn extend(&self, c: usize, u: &[f64], t: f64) -> Vec<f64> {
        let g = &self.spec.grid;
        let [nx, ny] = g.n;
        let w = nx + 2 * GHOST;
        let mut e = vec![0.0; w * (ny + 2 * GHOST)];
        for j in 0..ny {
            e[(j + GHOST) * w + GHOST..][..nx].copy_from_slice(&u[j * nx..][..nx]);
        }
        for d in 0..2 {
            let (n, stride) = (g.n[d], [1, w][d]);
            // 端に沿った並び。縦の端では、横に足した所も埋める（斜めの差分のため）
            let along = if d == 0 { g.centers(1) } else { (0..w).map(|i| (g.span[0][0] + (i as f64 - GHOST as f64 + 0.5) * self.h[0]).clamp(g.span[0][0], g.span[0][1])).collect() };
            let start = |q: usize| if d == 0 { (q + GHOST) * w } else { q };
            if g.periodic[d] {
                for q in 0..along.len() {
                    let s = start(q);
                    for k in 0..GHOST {
                        e[s + k * stride] = e[s + (k + n) * stride];
                        e[s + (GHOST + n + k) * stride] = e[s + (GHOST + k) * stride];
                    }
                }
                continue;
            }
            for side in 0..2 {
                let value = if self.spec.edges { self.edge(c, d, side, t, &along) } else { vec![0.0; along.len()] };
                for (q, g) in value.iter().enumerate() {
                    let s = start(q);
                    for k in 0..GHOST {
                        // 端から k 番目の中のマスと、外のマス
                        let (inner, outer) = if side == 0 { (GHOST + k, GHOST - 1 - k) } else { (GHOST + n - 1 - k, GHOST + n + k) };
                        let v = e[s + inner.min(GHOST + n - 1).max(GHOST) * stride];
                        e[s + outer * stride] = match self.spec.ends[c][d][side] {
                            End::Fixed => 2.0 * g - v,
                            End::Slope => v + (2 * k + 1) as f64 * self.h[d] * if side == 0 { -g } else { *g },
                        };
                    }
                }
            }
        }
        e
    }

    /// 端の値か傾き（端に沿った座標の列での）
    pub fn edge(&self, c: usize, d: usize, side: usize, t: f64, along: &[f64]) -> Vec<f64> {
        let fixed = vec![self.spec.grid.span[d][side]; along.len()];
        let (x, y) = if d == 0 { (&fixed[..], along) } else { (along, &fixed[..]) };
        let mut out = vec![0.0; along.len()];
        self.model.eval(Fun::End(c, d, side), t, x, y, &[], &mut out);
        out
    }

    /// 微分の列（マスの真ん中で）
    fn derivative(&self, e: &[f64], orders: [usize; 2]) -> Vec<f64> {
        let [nx, ny] = self.spec.grid.n;
        let w = nx + 2 * GHOST;
        let scale = self.h[0].powi(-(orders[0] as i32)) * self.h[1].powi(-(orders[1] as i32));
        let (sx, sy) = (node_stencil(orders[0]), node_stencil(orders[1]));
        let mut out = vec![0.0; nx * ny];
        for &(dy, wy) in &sy {
            for &(dx, wx) in &sx {
                let c = wx * wy * scale;
                for (j, row) in out.chunks_exact_mut(nx).enumerate() {
                    let at = (j + GHOST).wrapping_add_signed(dy) * w + GHOST.wrapping_add_signed(dx);
                    row.iter_mut().zip(&e[at..at + nx]).for_each(|(o, v)| *o += c * v);
                }
            }
        }
        out
    }

    fn columns(&self, ext: &Fields) -> Fields {
        self.spec.cols.iter().map(|&[c, a, b]| self.derivative(&ext[c], [a, b])).collect()
    }

    /// 境目（向き d）での列。値は左右の 2 通り（なだらかな傾きで延ばした値）、微分は 1 通り
    fn face_columns(&self, ext: &Fields, d: usize, t: f64) -> [Fields; 2] {
        let g = &self.spec.grid;
        let [nx, ny] = g.n;
        let w = nx + 2 * GHOST;
        let (stride, across) = ([1, w][d], [w, 1][d]);
        let (cx, cy) = (nx + usize::from(d == 0), ny + usize::from(d == 1));
        let mut out: [Fields; 2] = [Vec::new(), Vec::new()];
        for &[c, a, b] in &self.spec.cols {
            let e = &ext[c];
            let (mut left, mut right) = (vec![0.0; cx * cy], Vec::new());
            if [a, b] == [0, 0] {
                right = vec![0.0; cx * cy];
                for j in 0..cy {
                    for i in 0..cx {
                        // 境目の右（上）のマス
                        let k = (j + GHOST) * w + i + GHOST;
                        let (m2, m1, p0, p1) = (e[k - 2 * stride], e[k - stride], e[k], e[k + stride]);
                        left[j * cx + i] = m1 + 0.5 * f64::limited(m1 - m2, p0 - m1);
                        right[j * cx + i] = p0 - 0.5 * f64::limited(p0 - m1, p1 - p0);
                    }
                }
                // 値を決めた端では、外の側はその値
                for side in (0..2).filter(|&s| !g.periodic[d] && self.spec.ends[c][d][s] == End::Fixed) {
                    let along = g.centers(1 - d);
                    let v = if self.spec.edges { self.edge(c, d, side, t, &along) } else { vec![0.0; along.len()] };
                    let to = if side == 0 { &mut left } else { &mut right };
                    for (q, v) in v.iter().enumerate() {
                        let k = side * g.n[d];
                        to[if d == 0 { q * cx + k } else { k * cx + q }] = *v;
                    }
                }
            } else {
                let normal = [a, b][d] == 1 && a + b == 1;
                let turned = [a, b][1 - d] == 1 && a + b == 1;
                for j in 0..cy {
                    for i in 0..cx {
                        let k = (j + GHOST) * w + i + GHOST;
                        left[j * cx + i] = if normal {
                            (e[k] - e[k - stride]) / self.h[d]
                        } else if turned {
                            0.25 * (e[k + across] - e[k - across] + e[k + across - stride] - e[k - across - stride]) / self.h[1 - d]
                        } else {
                            0.0
                        };
                    }
                }
            }
            if right.is_empty() {
                right = left.clone();
            }
            out[0].push(left);
            out[1].push(right);
        }
        out
    }

    // -----------------------------------------------------------------------
    // 右辺
    // -----------------------------------------------------------------------

    /// 右辺（マスの値で）。対角にする道では、変換で解く項を除いた N。`alpha` は向きごとの、境目での速さ
    fn right_side(&self, t: f64, y: &Fields, alpha: &[Vec<f64>; 2]) -> Fields {
        let s = self.spec;
        let [nx, ny] = s.grid.n;
        let cells = nx * ny;
        let mut out = vec![vec![0.0; cells]; s.states];
        if !self.spectral {
            for &(u, w) in &s.waves {
                out[u].copy_from_slice(&y[w]);
            }
        }
        let direct = !self.spectral && !s.lin.is_empty();
        if !direct && !s.rest.iter().any(|r| *r) && s.fluxes.is_empty() {
            return out;
        }
        let ext: Fields = (0..s.states).map(|c| self.extend(c, &y[c], t)).collect();
        for l in s.lin.iter().filter(|_| direct) {
            out[l.eq].iter_mut().zip(self.derivative(&ext[l.of], l.orders)).for_each(|(o, v)| *o += l.coef * v);
        }
        for d in 0..2 {
            if !s.fluxes.iter().any(|f| f.dir == d) {
                continue;
            }
            let [left, right] = self.face_columns(&ext, d, t);
            let middle: Fields = left.iter().zip(&right).map(|(a, b)| a.iter().zip(b).map(|(a, b)| 0.5 * (a + b)).collect()).collect();
            let [fx, fy] = &self.faces[d];
            let mut flow = vec![0.0; fx.len()];
            let mut other = vec![0.0; fx.len()];
            for (k, f) in s.fluxes.iter().enumerate().filter(|(_, f)| f.dir == d) {
                if f.advective {
                    self.model.eval(Fun::Flux(k), t, fx, fy, &left, &mut flow);
                    self.model.eval(Fun::Flux(k), t, fx, fy, &right, &mut other);
                    flow.iter_mut().zip(&other).for_each(|(a, b)| *a = 0.5 * (*a + b));
                    // 左右の値の食い違いをならす（風上から来る値だけが効くように）
                    if let Some(q) = s.cols.iter().position(|c| *c == [f.eq, 0, 0]) {
                        for (((o, a), l), r) in flow.iter_mut().zip(&alpha[d]).zip(&left[q]).zip(&right[q]) {
                            *o += 0.5 * a * (r - l);
                        }
                    }
                } else {
                    self.model.eval(Fun::Flux(k), t, fx, fy, &middle, &mut flow);
                }
                let (w, step) = (nx + usize::from(d == 0), [1, nx][d]);
                let c = 1.0 / self.h[d];
                for (j, row) in out[f.eq].chunks_exact_mut(nx).enumerate() {
                    let at = j * w;
                    for (i, o) in row.iter_mut().enumerate() {
                        *o += c * (flow[at + i + step] - flow[at + i]);
                    }
                }
            }
        }
        if s.rest.iter().any(|r| *r) {
            let cols = self.columns(&ext);
            let mut part = vec![0.0; cells];
            for eq in (0..s.states).filter(|&e| s.rest[e]) {
                self.model.eval(Fun::Rest(eq), t, &self.points[0], &self.points[1], &cols, &mut part);
                out[eq].iter_mut().zip(&part).for_each(|(o, v)| *o += v);
            }
        }
        out
    }

    /// 端の値・傾きから L に加わる量（値が 0 の場の、端の外の値だけの差分）
    fn lifted(&mut self, t: f64) -> Option<Fields> {
        if !self.spec.edges || !self.spectral {
            return None;
        }
        if self.lift.is_none() || self.spec.moving_edges {
            let zero = vec![0.0; self.spec.grid.cells()];
            let mut out = vec![zero.clone(); self.spec.states];
            for c in 0..self.spec.states {
                let e = self.extend(c, &zero, t);
                for l in self.spec.lin.iter().filter(|l| l.of == c) {
                    out[l.eq].iter_mut().zip(self.derivative(&e, l.orders)).for_each(|(o, v)| *o += l.coef * v);
                }
            }
            self.lift = Some(out);
        }
        self.lift.clone()
    }

    /// N を変換したもの（対角にする道）
    fn push(&mut self, t: f64, y: &Fields, alpha: &[Vec<f64>; 2]) -> Fields {
        let mut f = self.right_side(t, y, alpha);
        if !self.spectral {
            return f;
        }
        if let Some(l) = self.lifted(t) {
            for (o, v) in f.iter_mut().zip(&l) {
                o.iter_mut().zip(v).for_each(|(o, v)| *o += v);
            }
        }
        (0..f.len()).map(|c| self.forward(c, &f[c])).collect()
    }

    /// 向きごとの、境目での波の速さと、速さ ÷ マスの幅の和のいちばん大きいもの
    fn speeds(&self, t: f64, y: &Fields) -> ([Vec<f64>; 2], f64) {
        let s = self.spec;
        let mut alpha = [vec![0.0; self.faces[0][0].len()], vec![0.0; self.faces[1][0].len()]];
        if s.speeds.is_empty() {
            return (alpha, 0.0);
        }
        let [nx, ny] = s.grid.n;
        let ext: Fields = (0..s.states).map(|c| self.extend(c, &y[c], t)).collect();
        let cols = self.columns(&ext);
        let mut total = vec![0.0; nx * ny];
        let mut out = vec![0.0; nx * ny];
        for d in 0..2 {
            let list: Vec<usize> = (0..s.speeds.len()).filter(|&k| s.speeds[k].2 == d).collect();
            if list.is_empty() {
                continue;
            }
            let mut m = vec![vec![0.0; nx * ny]; s.states * s.states];
            for k in list {
                self.model.eval(Fun::Speed(k), t, &self.points[0], &self.points[1], &cols, &mut out);
                m[s.speeds[k].0 * s.states + s.speeds[k].1].iter_mut().zip(&out).for_each(|(a, v)| *a += v);
            }
            let mut one = vec![0.0; s.states * s.states];
            let rho: Vec<f64> = (0..nx * ny)
                .map(|i| {
                    one.iter_mut().zip(&m).for_each(|(o, c)| *o = c[i]);
                    radius(&one, s.states)
                })
                .collect();
            total.iter_mut().zip(&rho).for_each(|(o, r)| *o += r / self.h[d]);
            if alpha[d].is_empty() {
                continue;
            }
            // 跳びの間の速さも覆うように、両側 2 マスずつの大きいほう
            let (n, w) = (s.grid.n[d] as isize, nx + usize::from(d == 0));
            for (f, a) in alpha[d].iter_mut().enumerate() {
                let (i, j) = (f % w, f / w);
                for back in -2isize..2 {
                    let p = [i, j][d] as isize + back;
                    let p = if s.grid.periodic[d] { p.rem_euclid(n) } else { p.clamp(0, n - 1) } as usize;
                    *a = f64::max(*a, rho[if d == 0 { j * nx + p } else { p * nx + i }]);
                }
            }
        }
        (alpha, largest(&total))
    }

    /// 式の値（マスの真ん中で）
    pub fn nodes(&self, f: Fun, t: f64, y: &Fields) -> Vec<f64> {
        let ext: Fields = (0..self.spec.states).map(|c| self.extend(c, &y[c], t)).collect();
        let mut out = vec![0.0; self.spec.grid.cells()];
        self.model.eval(f, t, &self.points[0], &self.points[1], &self.columns(&ext), &mut out);
        out
    }

    /// 値の細かさ: 隣どうしの 4 階の差 ÷ いちばん大きな値（なめらかな形は 0 に近く、跳びは 1 より大きい）
    pub fn roughness(&self, c: usize, u: &[f64], t: f64) -> f64 {
        let e = self.extend(c, u, t);
        let top = [[4, 0], [0, 4]].map(|o| largest(&self.derivative(&e, o)) * self.h[usize::from(o[1] == 4)].powi(4));
        let size = largest(u);
        if size == 0.0 { 0.0 } else { top[0].max(top[1]) / size }
    }

    /// 刻みが 2 倍の格子のマスの真ん中での値（4 点ずつの 3 次の補間）。2 つの格子の解を比べるため
    pub fn halved(&self, c: usize, u: &[f64], t: f64) -> Vec<f64> {
        const W: [f64; 4] = [-1.0 / 16.0, 9.0 / 16.0, 9.0 / 16.0, -1.0 / 16.0];
        let e = self.extend(c, u, t);
        let [nx, ny] = self.spec.grid.n;
        let w = nx + 2 * GHOST;
        let mut out = Vec::with_capacity((nx / 2) * (ny / 2));
        for j in 0..ny / 2 {
            for i in 0..nx / 2 {
                let corner = (2 * j + GHOST - 1) * w + 2 * i + GHOST - 1;
                out.push((0..4).map(|q| W[q] * (0..4).map(|p| W[p] * e[corner + q * w + p]).sum::<f64>()).sum());
            }
        }
        out
    }

    /// 拡散の項の、細かい波が減る速さのいちばん大きいもの [1/時間]（式ごとの和の、大きいほう）
    fn decay(&self, t: f64, y: &Fields) -> f64 {
        let mut sums = vec![0.0; self.spec.states];
        let top = |orders: [usize; 2]| (2.0 / self.h[0]).powi(orders[0] as i32) * (2.0 / self.h[1]).powi(orders[1] as i32);
        for l in &self.spec.lin {
            sums[l.eq] += l.coef.abs() * top(l.orders);
        }
        for (k, &(c, d)) in self.spec.spreads.iter().enumerate() {
            sums[c] += largest(&self.nodes(Fun::Spread(k), t, y)) * top([2 * (1 - d), 2 * d]);
        }
        largest(&sums)
    }

    // -----------------------------------------------------------------------
    // 1 歩
    // -----------------------------------------------------------------------

    /// 表 `table` を掛けて足す: `out` += `scale` × 表 × `v`
    fn act(&self, step: &Step, table: usize, scale: f64, v: &Fields, out: &mut Fields) {
        for b in &step.blocks {
            let s = b.states.len();
            for (r, &eq) in b.states.iter().enumerate() {
                for (c, &of) in b.states.iter().enumerate() {
                    let cells = v[of].len();
                    let t = &b.tables[table][(r * s + c) * cells..][..cells];
                    out[eq].iter_mut().zip(t).zip(&v[of]).for_each(|((o, t), v)| *o += scale * t * v);
                }
            }
        }
    }

    /// 残りの項がどこにも無いか（L を掛けるだけで進むか）
    fn quiet(&self) -> bool {
        self.spectral && !self.spec.rest.iter().any(|r| *r) && self.spec.fluxes.is_empty() && !self.spec.edges
    }

    /// 指数型（L が無ければ、ふつう）の 4 段 4 次のルンゲ・クッタ。次の値・変換した値・次の歩の 1 段目・誤差（状態ごと）
    fn exponential(&mut self, t: f64, s: &State, span: f64, level: i32, alpha: &[Vec<f64>; 2]) -> (Fields, Fields, Option<Fields>, Vec<f64>) {
        let dt = span * f64::powi(2.0, -level);
        let zero = || vec![vec![0.0; self.spec.grid.cells()]; self.spec.states];
        if self.quiet() {
            let step = self.step(span, level);
            let mut next = zero();
            self.act(&step, FULL, 1.0, &s.hat, &mut next);
            return (self.inverse_all(&next, &s.peak), next, None, vec![0.0; self.spec.states]);
        }
        let u = if self.spectral { &s.hat } else { &s.y };
        let n0 = match &s.first {
            Some(f) => f.clone(),
            None => self.push(t, &s.y, alpha),
        };
        let step = self.spectral.then(|| self.step(span, level));
        // L が無いときは、表がどれも同じ数
        let act = |me: &Self, table: usize, scale: f64, v: &Fields, out: &mut Fields| match &step {
            Some(step) => me.act(step, table, scale, v, out),
            None => {
                let c = scale * [1.0, 1.0, 0.5, 1.0 / 6.0, 1.0 / 3.0, 1.0 / 6.0][table];
                out.iter_mut().zip(v).for_each(|(o, v)| o.iter_mut().zip(v).for_each(|(o, v)| *o += c * v));
            }
        };
        let show = |me: &mut Self, v: &Fields| if me.spectral { me.inverse_all(v, &s.peak) } else { v.clone() };
        let mut rest = zero();
        act(self, HALF, 1.0, u, &mut rest);
        let mut a = rest.clone();
        act(self, PUSH, dt, &n0, &mut a);
        let ya = show(self, &a);
        let na = self.push(t + 0.5 * dt, &ya, alpha);
        let mut b = rest;
        act(self, PUSH, dt, &na, &mut b);
        let yb = show(self, &b);
        let nb = self.push(t + 0.5 * dt, &yb, alpha);
        let mut c = zero();
        act(self, HALF, 1.0, &a, &mut c);
        act(self, PUSH, 2.0 * dt, &nb, &mut c);
        act(self, PUSH, -dt, &n0, &mut c);
        let yc = show(self, &c);
        let nc = self.push(t + dt, &yc, alpha);
        let mut next = zero();
        act(self, FULL, 1.0, u, &mut next);
        act(self, W1, dt, &n0, &mut next);
        act(self, W2, dt, &na, &mut next);
        act(self, W2, dt, &nb, &mut next);
        act(self, W3, dt, &nc, &mut next);
        let y = show(self, &next);
        let last = self.push(t + dt, &y, alpha);
        // 3 次の公式との差: W3 (N(c) − N(次の値))
        let mut err = zero();
        act(self, W3, dt, &nc, &mut err);
        act(self, W3, -dt, &last, &mut err);
        let err = show(self, &err);
        (y, next, Some(last), err.iter().map(|c| rms(c)).collect())
    }

    /// 安定な範囲の広い 2 次の公式（RKC。ゾンマイヤー・シャンパイン・フェルヴェル）。`stages` 段。次の値・次の歩の 1 段目・誤差（状態ごと）
    fn chebyshev(&self, t: f64, s: &State, dt: f64, stages: usize, alpha: &[Vec<f64>; 2]) -> (Fields, Option<Fields>, Vec<f64>) {
        let w0 = 1.0 + 2.0 / 13.0 / (stages * stages) as f64;
        // チェビシェフの多項式 T_j(w0) と、その 1 階・2 階の微分
        let mut p = vec![[1.0, 0.0, 0.0], [w0, 1.0, 0.0]];
        for j in 2..=stages {
            let ([a, a1, a2], [b, b1, b2]) = (p[j - 1], p[j - 2]);
            p.push([2.0 * w0 * a - b, 2.0 * a + 2.0 * w0 * a1 - b1, 4.0 * a1 + 2.0 * w0 * a2 - b2]);
        }
        let w1 = p[stages][1] / p[stages][2];
        let b = |j: usize| p[j.max(2)][2] / p[j.max(2)][1].powi(2);
        let c = |j: usize| if j == 1 { w1 * p[2][2] / p[2][1] / (4.0 * w0) } else { w1 * p[j][2] / p[j][1] };
        let f0 = match &s.first {
            Some(f) => f.clone(),
            None => self.right_side(t, &s.y, alpha),
        };
        let y0 = &s.y;
        let mut before = y0.clone();
        let mut now = y0.clone();
        now.iter_mut().zip(&f0).for_each(|(o, f)| o.iter_mut().zip(f).for_each(|(o, f)| *o += b(1) * w1 * dt * f));
        for j in 2..=stages {
            let f = self.right_side(t + c(j - 1) * dt, &now, alpha);
            let (m, n) = (2.0 * b(j) * w0 / b(j - 1), -b(j) / b(j - 2));
            let push = 2.0 * b(j) * w1 / b(j - 1);
            let back = -(1.0 - b(j - 1) * p[j - 1][0]) * push;
            for k in 0..now.len() {
                for i in 0..now[k].len() {
                    let v = (1.0 - m - n) * y0[k][i] + m * now[k][i] + n * before[k][i] + dt * (push * f[k][i] + back * f0[k][i]);
                    before[k][i] = now[k][i];
                    now[k][i] = v;
                }
            }
        }
        let last = self.right_side(t + dt, &now, alpha);
        let err = (0..now.len())
            .map(|k| rms(&(0..now[k].len()).map(|i| 0.8 * (y0[k][i] - now[k][i]) + 0.4 * dt * (f0[k][i] + last[k][i])).collect::<Vec<_>>()))
            .collect();
        (now, Some(last), err)
    }

    /// 3 段 3 次のルンゲ・クッタ（跳びで揺れない形）
    fn plain(&self, t: f64, y: &Fields, dt: f64, alpha: &[Vec<f64>; 2]) -> (Fields, Vec<f64>) {
        let add = |a: &Fields, list: &[(&Fields, f64)]| -> Fields {
            let mut out = a.clone();
            for (f, w) in list {
                out.iter_mut().zip(*f).for_each(|(o, v)| o.iter_mut().zip(v).for_each(|(o, v)| *o += w * dt * v));
            }
            out
        };
        let k1 = self.right_side(t, y, alpha);
        let k2 = self.right_side(t + dt, &add(y, &[(&k1, 1.0)]), alpha);
        let k3 = self.right_side(t + 0.5 * dt, &add(y, &[(&k1, 0.25), (&k2, 0.25)]), alpha);
        let next = add(y, &[(&k1, 1.0 / 6.0), (&k2, 1.0 / 6.0), (&k3, 2.0 / 3.0)]);
        // 2 段の公式（1/2, 1/2, 0）との差
        let zero = vec![vec![0.0; self.spec.grid.cells()]; self.spec.states];
        let err = add(&zero, &[(&k1, -1.0 / 3.0), (&k2, -1.0 / 3.0), (&k3, 2.0 / 3.0)]);
        (next, err.iter().map(|c| rms(c)).collect())
    }

    /// コマの始めの時刻 `t0` から `t0 + span` まで進める。`stop` が真を返したら、途中で止める（次に呼ぶと続きから）
    pub fn advance(&mut self, s: &mut State, t0: f64, span: f64, stop: &dyn Fn() -> bool) -> Outcome {
        if self.spectral && s.hat.is_empty() {
            s.hat = (0..s.y.len()).map(|c| self.forward(c, &s.y[c])).collect();
        }
        let flowing = !self.spec.speeds.is_empty();
        // 跳び・折れ目のある流れは、進む速さで決まる刻みがもうマスの幅の誤差に見合う（細かくしても解は良くならない）
        let tol = if flowing && !self.spectral && self.spec.spreads.is_empty() { 1e-3 } else { 1e-5 };
        let finite = |y: &Fields| y.iter().flatten().all(|v| v.is_finite());
        let mut going = false;
        while s.frac < 1.0 {
            // 1 回の頼みで、少なくとも 1 歩は進める
            if going && stop() {
                return Outcome::Paused;
            }
            going = true;
            let t = t0 + s.frac * span;
            let (alpha, fast) = self.speeds(t, &s.y);
            // 波が 1 歩で進むのは半マスまで
            let most = 0.5 / fast;
            let decay = if self.spec.spreads.is_empty() { 0.0 } else { self.decay(t, &s.y) };
            loop {
                while span * f64::powi(2.0, -s.level) > most && s.level < DEEPEST {
                    s.level += 1;
                }
                if s.level >= DEEPEST {
                    // 大きくなって止まったのか、右辺が数でなくなったのか
                    let grown = s.y.iter().zip(&s.peak).any(|(c, p)| largest(c) >= 0.999 * p && largest(c) > 0.0);
                    // 少し先の時刻でも、今の値のまま右辺が決まるか（√(1 − 2t) のような式は、値が大きくなくても止まる）
                    let f = self.right_side(t + span * f64::powi(2.0, -20), &s.y, &alpha);
                    return if finite(&f) && grown { Outcome::Blown(t) } else { Outcome::Undefined(t) };
                }
                let part = f64::powi(2.0, -s.level);
                let (next, hat, last, err) = if !self.spec.spreads.is_empty() {
                    // 安定な範囲 0.65 s² に、刻み × 減る速さ（1 割の余裕）が入る段の数
                    let stages = 2 + (1.0 + 1.7 * span * part * decay).sqrt() as usize;
                    let (next, last, err) = self.chebyshev(t, s, span * part, stages, &alpha);
                    (next, Vec::new(), last, err)
                } else if flowing && !self.spectral {
                    let (next, err) = self.plain(t, &s.y, span * part, &alpha);
                    (next, Vec::new(), None, err)
                } else {
                    self.exponential(t, s, span, s.level, &alpha)
                };
                let scale_all = s.peak.iter().fold(0.0f64, |m, p| m.max(*p));
                let size = |c: usize| largest(&s.y[c]).max(1e-3 * s.peak[c]).max(1e-6 * scale_all).max(1e-300);
                // 初めは 0 の列（u_t など）は、1 歩で変わった大きさも見る
                let ratio = (0..s.y.len()).map(|c| err[c] / (tol * size(c).max(largest(&next[c])))).fold(0.0, |m, r| if r > m || r.is_nan() { r } else { m });
                if !(ratio <= 1.0) || !finite(&next) {
                    s.level += if ratio > 100.0 || !ratio.is_finite() { 2 } else { 1 };
                    continue;
                }
                for (p, c) in s.peak.iter_mut().zip(&next) {
                    *p = p.max(largest(c));
                }
                (s.y, s.hat, s.first) = (next, hat, last);
                s.frac += part;
                s.steps += 1;
                // 誤差に余裕があれば、刻みを 2 倍に戻す（コマの時刻にちょうど着く位置でだけ）
                let twice = f64::powi(2.0, 1 - s.level);
                if s.level > 0 && ratio < 0.04 && (s.frac / twice).fract() == 0.0 {
                    s.level -= 1;
                }
                break;
            }
        }
        s.frac = 0.0;
        Outcome::Reached
    }
}

fn largest(v: &[f64]) -> f64 {
    v.iter().fold(0.0, |m, v| f64::max(m, v.abs()))
}

fn rms(v: &[f64]) -> f64 {
    (v.iter().map(|v| v * v).sum::<f64>() / v.len() as f64).sqrt()
}

// ---------------------------------------------------------------------------
// 行列の指数と φ
// ---------------------------------------------------------------------------

/// $\varphi_0(z) = e^z$、$\varphi_{k+1}(z) = (\varphi_k(z) - 1/k!)/z$ の、$z$ と $z/2$ での値（$z$ は s × s の行列）
struct Phi {
    s: usize,
    whole: [Vec<f64>; 4],
    half: [Vec<f64>; 4],
    small: Vec<f64>,
}

impl Phi {
    fn new(s: usize) -> Phi {
        let blank = || std::array::from_fn(|_| vec![0.0; s * s]);
        Phi { s, whole: blank(), half: blank(), small: vec![0.0; s * s] }
    }

    fn set(&mut self, z: &[f64]) {
        let s = self.s;
        if s == 1 {
            for (out, z) in [(&mut self.whole, z[0]), (&mut self.half, 0.5 * z[0])] {
                out.iter_mut().zip(scalar_phi(z)).for_each(|(o, v)| o[0] = v);
            }
            return;
        }
        // 小さくしてから級数で求め、2 倍の公式で戻す。最後の 1 回の前が z/2 での値
        let norm = z.chunks_exact(s).map(|r| r.iter().map(|v| v.abs()).sum::<f64>()).fold(0.0, f64::max);
        let halvings = if norm > 0.25 { (norm / 0.25).log2().ceil() as i32 } else { 0 }.max(1);
        self.small.iter_mut().zip(z).for_each(|(o, v)| *o = v * f64::powi(2.0, -halvings));
        let one = |i: usize| if i.is_multiple_of(s + 1) { 1.0 } else { 0.0 };
        // φ₃ = Σ zʲ/(j + 3)!（ホーナー）
        let mut p = vec![0.0; s * s];
        for j in (0..10).rev() {
            let q = product_of(&self.small, &p, s);
            p.iter_mut().zip(q).enumerate().for_each(|(i, (o, v))| *o = v + one(i) / FACTORIAL[j + 3]);
        }
        self.whole[3].copy_from_slice(&p);
        for k in (0..3).rev() {
            let q = product_of(&self.small, &self.whole[k + 1], s);
            self.whole[k].iter_mut().zip(q).enumerate().for_each(|(i, (o, v))| *o = v + one(i) / FACTORIAL[k]);
        }
        for step in 0..halvings {
            if step + 1 == halvings {
                for (h, w) in self.half.iter_mut().zip(&self.whole) {
                    h.copy_from_slice(w);
                }
            }
            let [e, p1, p2, p3] = &self.whole;
            let next = [product_of(e, e, s), product_of(e, p1, s), product_of(e, p2, s), product_of(e, p3, s)];
            let [e2, mut q1, mut q2, mut q3] = next;
            for i in 0..s * s {
                q1[i] = 0.5 * (q1[i] + p1[i]);
                q2[i] = 0.25 * (q2[i] + p1[i] + p2[i]);
                q3[i] = 0.125 * (q3[i] + 0.5 * p1[i] + p2[i] + p3[i]);
            }
            self.whole = [e2, q1, q2, q3];
        }
    }
}

const FACTORIAL: [f64; 13] = [1.0, 1.0, 2.0, 6.0, 24.0, 120.0, 720.0, 5040.0, 40320.0, 362880.0, 3628800.0, 39916800.0, 479001600.0];

fn scalar_phi(z: f64) -> [f64; 4] {
    if z.abs() < 0.5 {
        let p3 = (0..10).rev().fold(0.0, |p, j| p * z + 1.0 / FACTORIAL[j + 3]);
        let p2 = z * p3 + 0.5;
        let p1 = z * p2 + 1.0;
        return [z * p1 + 1.0, p1, p2, p3];
    }
    let p1 = z.exp_m1() / z;
    let p2 = (p1 - 1.0) / z;
    [z.exp(), p1, p2, (p2 - 0.5) / z]
}

fn product_of(a: &[f64], b: &[f64], s: usize) -> Vec<f64> {
    let mut out = vec![0.0; s * s];
    for i in 0..s {
        for k in 0..s {
            for j in 0..s {
                out[i * s + j] += a[i * s + k] * b[k * s + j];
            }
        }
    }
    out
}

#[cfg(test)]
mod tests;
