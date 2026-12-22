//! 1 次元の時間発展の 1 歩（文書 25 の FV3）: 高い階の微分は陰的（帯行列）、保存の形 $(G)_x$ は有限体積、残りは陽的。
//!
//! 空間は幅 $h$ のマス $n$ 個で、値はマスの真ん中（$x_i = a + (i + \frac12)h$）に置く。端の外の値は折り返しで作る
//! （値を決めた端は $2g - u$、傾きを決めた端は $u - gh$、周期は反対側）ので、傾き 0 の端と周期の端では和 $\sum u_i h$ が丸めの桁で保たれる。
//!
//! 時間の進め方は 3 つ（[`Spec`] から決まる）
//! - 陰的に解く項が無い: 3 段 3 次のルンゲ・クッタ（SSP）
//! - ある: 陰と陽を組にした 4 段 3 次のルンゲ・クッタ（ケネディ・カーペンターの ARK3(2)4L\[2\]SA）。初めの形に跳びがあっても揺れが残らない
//! - 波動（[`Spec::unitary`]）: 陽の項と、線形の項の 2 次のパデ近似（大きさがちょうど 1）を交互に。$\int|\psi|^2$ が保たれる
//!
//! 刻みは、誤差の見積もりと、波の進む速さから決める。1 コマの $2^{-k}$ 倍だけを使うので、コマの時刻にちょうど着く

use std::ops::{Add, Div, Mul, Neg, Sub};

/// 値（実数か複素数）
pub trait Num:
    Copy + Default + PartialEq + std::fmt::Debug + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Div<Output = Self> + Neg<Output = Self> + 'static
{
    fn real(v: f64) -> Self;
    fn abs(self) -> f64;
    /// 両どなりとの差 `a`・`b` から決める傾き（山や谷では 0。跳びのそばで揺れないため）
    fn limited(a: Self, b: Self) -> Self;
    /// ビットの並び（同じ数かを調べる鍵）
    fn bits(self) -> [u64; 2];
}

impl Num for f64 {
    fn real(v: f64) -> f64 {
        v
    }
    fn abs(self) -> f64 {
        f64::abs(self)
    }
    fn limited(a: f64, b: f64) -> f64 {
        if a * b <= 0.0 {
            return 0.0;
        }
        a.signum() * (0.5 * (a + b).abs()).min(2.0 * a.abs()).min(2.0 * b.abs())
    }
    fn bits(self) -> [u64; 2] {
        [self.to_bits(), 0]
    }
}

/// 複素数（依存を足さないため、要る分だけ）
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Cx {
    pub re: f64,
    pub im: f64,
}

impl Cx {
    pub fn new(re: f64, im: f64) -> Cx {
        Cx { re, im }
    }
    pub fn norm2(self) -> f64 {
        self.re * self.re + self.im * self.im
    }
}

impl Add for Cx {
    type Output = Cx;
    fn add(self, o: Cx) -> Cx {
        Cx::new(self.re + o.re, self.im + o.im)
    }
}
impl Sub for Cx {
    type Output = Cx;
    fn sub(self, o: Cx) -> Cx {
        Cx::new(self.re - o.re, self.im - o.im)
    }
}
impl Mul for Cx {
    type Output = Cx;
    fn mul(self, o: Cx) -> Cx {
        Cx::new(self.re * o.re - self.im * o.im, self.re * o.im + self.im * o.re)
    }
}
impl Div for Cx {
    type Output = Cx;
    fn div(self, o: Cx) -> Cx {
        let d = o.norm2();
        Cx::new((self.re * o.re + self.im * o.im) / d, (self.im * o.re - self.re * o.im) / d)
    }
}
impl Neg for Cx {
    type Output = Cx;
    fn neg(self) -> Cx {
        Cx::new(-self.re, -self.im)
    }
}
impl Num for Cx {
    fn real(v: f64) -> Cx {
        Cx::new(v, 0.0)
    }
    fn abs(self) -> f64 {
        self.norm2().sqrt()
    }
    fn limited(a: Cx, b: Cx) -> Cx {
        (a + b) * Cx::real(0.5)
    }
    fn bits(self) -> [u64; 2] {
        [self.re.to_bits(), self.im.to_bits()]
    }
}

/// 空間のマス
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Grid {
    pub a: f64,
    pub b: f64,
    pub n: usize,
    pub periodic: bool,
}

impl Grid {
    pub fn h(&self) -> f64 {
        (self.b - self.a) / self.n as f64
    }
    /// i 番目のマスの真ん中（端の外の番号でもよい）
    pub fn center(&self, i: isize) -> f64 {
        self.a + (i as f64 + 0.5) * self.h()
    }
    pub fn centers(&self) -> Vec<f64> {
        (0..self.n as isize).map(|i| self.center(i)).collect()
    }
}

/// 端の条件（値は [`Fun::End`] で聞く）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// 値を決めた端 $u = g(t)$
    Fixed,
    /// 傾きを決めた端 $u_x = g(t)$（流れ出さない端は $g = 0$）
    Slope,
}

/// 係数が定数の項: 式 `eq` の中の `coef` × （状態 `of` の `order` 階微分）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lin<T> {
    pub eq: usize,
    pub of: usize,
    pub order: usize,
    pub coef: T,
}

/// 保存の形の項 $(G)_x$
#[derive(Debug, Clone, PartialEq)]
pub struct Flux {
    pub eq: usize,
    /// $G$ が（微分を除いても）値によるか。よるなら、跳びの左右の値から流れを決める
    pub advective: bool,
    /// $G$ が使う微分のうち、陰的に解くもの（状態, 階数）。[`Fun::FluxCoef`] の番号の順
    pub coefs: Vec<(usize, usize)>,
    /// 式の残りの項の中で使うなら、その列の番号（`None` なら、そのまま足す）
    pub column: Option<usize>,
}

/// 解く問題の形。式の値は [`Model`] に聞く
#[derive(Debug, Clone)]
pub struct Spec<T> {
    /// 状態の数（$u_{tt}$ の式は $u$ と $u_t$ の 2 つ）
    pub states: usize,
    /// いちばん高い空間の微分の階数
    pub order: usize,
    pub grid: Grid,
    /// 状態ごとの左右の端
    pub ends: Vec<[End; 2]>,
    pub lin: Vec<Lin<T>>,
    /// 残りの項（[`Fun::Rest`]）がある式
    pub rest: Vec<bool>,
    /// 残りの項の中の、2 階より高い微分（式, 状態, 階数）。その係数が [`Fun::Node`]
    pub nodes: Vec<(usize, usize, usize)>,
    pub fluxes: Vec<Flux>,
    /// 波の進む速さの行列の成分（式, 状態）。値は [`Fun::Speed`]
    pub speeds: Vec<(usize, usize)>,
    /// 風上（跳びで揺れない形）にするか。偽なら中心差分
    pub upwind: bool,
    /// 波の組（$u$ の番号, $u_t$ の番号）
    pub waves: Vec<(usize, usize)>,
    /// 大きさを変えない進め方にするか（$i\psi_t = \dots$）
    pub unitary: bool,
    /// マスの真ん中・境目で使う微分の列（状態 × (order + 1) + 階数）
    pub need_node: Vec<bool>,
    pub need_face: Vec<bool>,
}

/// [`Model`] に聞く値
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fun {
    /// 端の値か傾き（状態, 0: 左・1: 右）
    End(usize, usize),
    /// 式の残りの項
    Rest(usize),
    /// 残りの項の、`nodes` の微分での係数
    Node(usize),
    /// 流れ $G$（境目で）
    Flux(usize),
    /// $G$ の、`coefs` の微分での係数（境目で）
    FluxCoef(usize, usize),
    /// 流れの列（[`Flux::column`]）での、式の係数
    Scale(usize),
    /// 速さの行列の成分
    Speed(usize),
}

/// 式の値。`cols` は状態ごとの微分の列（状態 × (order + 1) + 階数。その後ろに [`Flux::column`] の列）で、要らない列は空
pub trait Model<T> {
    fn eval(&self, f: Fun, t: f64, x: &[f64], cols: &[Vec<T>], out: &mut [T]);
}

// ---------------------------------------------------------------------------
// 差分の重み
// ---------------------------------------------------------------------------

/// `h^k` で割る前の、マスの真ん中での k 階微分の重み（番号のずれ, 重み）
pub(crate) fn node_stencil(k: usize) -> Vec<(isize, f64)> {
    let conv = |a: &[(isize, f64)], b: &[(isize, f64)]| {
        let mut out: Vec<(isize, f64)> = Vec::new();
        for &(i, p) in a {
            for &(j, q) in b {
                match out.iter_mut().find(|e| e.0 == i + j) {
                    Some(e) => e.1 += p * q,
                    None => out.push((i + j, p * q)),
                }
            }
        }
        out.sort_by_key(|e| e.0);
        out
    };
    let mut s = if k % 2 == 1 { vec![(-1, -0.5), (1, 0.5)] } else { vec![(0, 1.0)] };
    for _ in 0..k / 2 {
        s = conv(&s, &[(-1, 1.0), (0, -2.0), (1, 1.0)]);
    }
    s
}

/// マス i と i + 1 の境目での k 階微分の重み（i からのずれ, 重み）
fn face_stencil(k: usize) -> Vec<(isize, f64)> {
    let (base, left, right) = if k % 2 == 1 { (node_stencil(k - 1), -1.0, 1.0) } else { (node_stencil(k), 0.5, 0.5) };
    let mut out: Vec<(isize, f64)> = Vec::new();
    for (shift, w) in [(0, left), (1, right)] {
        for &(j, q) in &base {
            match out.iter_mut().find(|e| e.0 == j + shift) {
                Some(e) => e.1 += w * q,
                None => out.push((j + shift, w * q)),
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 帯行列
// ---------------------------------------------------------------------------

/// 帯行列（`rows` 行、対角の両側に `q` 本）
#[derive(Debug, Clone)]
struct Band<T> {
    q: usize,
    rows: usize,
    a: Vec<T>,
}

impl<T: Num> Band<T> {
    fn new(rows: usize, q: usize) -> Band<T> {
        Band { q, rows, a: vec![T::default(); rows * (2 * q + 1)] }
    }

    fn add(&mut self, i: usize, j: usize, v: T) {
        let k = i * (2 * self.q + 1) + j + self.q - i;
        self.a[k] = self.a[k] + v;
    }

    fn mul(&self, y: &[T], out: &mut [T]) {
        let w = 2 * self.q + 1;
        for (i, o) in out.iter_mut().enumerate() {
            let (lo, hi) = (i.saturating_sub(self.q), (i + self.q + 1).min(self.rows));
            let row = &self.a[i * w + lo + self.q - i..i * w + hi + self.q - i];
            *o = row.iter().zip(&y[lo..hi]).fold(T::default(), |s, (a, b)| s + *a * *b);
        }
    }

    /// `c I − d A` を LU に分ける（対角が勝つ形なので、行の入れ替えはしない）
    fn factor(&self, c: T, d: T) -> Band<T> {
        let w = 2 * self.q + 1;
        let mut f = Band { q: self.q, rows: self.rows, a: self.a.iter().map(|v| -(*v * d)).collect() };
        for i in 0..self.rows {
            f.a[i * w + self.q] = f.a[i * w + self.q] + c;
        }
        for k in 0..self.rows {
            let p = T::real(1.0) / f.a[k * w + self.q];
            f.a[k * w + self.q] = p;
            for i in k + 1..(k + self.q + 1).min(self.rows) {
                let at = i * w + k + self.q - i;
                if f.a[at] == T::default() {
                    continue;
                }
                let m = f.a[at] * p;
                f.a[at] = m;
                for j in 1..=self.q.min(self.rows - 1 - k) {
                    f.a[at + j] = f.a[at + j] - m * f.a[k * w + self.q + j];
                }
            }
        }
        f
    }

    /// [`Band::factor`] の結果で解く
    fn solve(&self, y: &mut [T]) {
        let w = 2 * self.q + 1;
        for i in 0..self.rows {
            let lo = i.saturating_sub(self.q);
            let row = &self.a[i * w + lo + self.q - i..i * w + self.q];
            y[i] = row.iter().zip(&y[lo..i]).fold(y[i], |s, (a, b)| s - *a * *b);
        }
        for i in (0..self.rows).rev() {
            let hi = (i + self.q + 1).min(self.rows);
            let row = &self.a[i * w + self.q + 1..i * w + hi + self.q - i];
            let s = row.iter().zip(&y[i + 1..hi]).fold(y[i], |s, (a, b)| s - *a * *b);
            y[i] = s * self.a[i * w + self.q];
        }
    }
}

// ---------------------------------------------------------------------------
// 1 歩の公式
// ---------------------------------------------------------------------------

/// ルンゲ・クッタの係数（`explicit` と `implicit` は段ごとの下三角。`implicit` の対角は `gamma`）
struct Tableau {
    c: &'static [f64],
    explicit: &'static [&'static [f64]],
    implicit: &'static [&'static [f64]],
    gamma: f64,
    b: &'static [f64],
    /// b − b̂（低い次数の公式との差 = 誤差の見積もり）
    e: &'static [f64],
}

const SSP3: Tableau = Tableau {
    c: &[0.0, 1.0, 0.5],
    explicit: &[&[], &[1.0], &[0.25, 0.25]],
    implicit: &[&[], &[0.0], &[0.0, 0.0]],
    gamma: 0.0,
    b: &[1.0 / 6.0, 1.0 / 6.0, 2.0 / 3.0],
    e: &[-1.0 / 3.0, -1.0 / 3.0, 2.0 / 3.0],
};

const G: f64 = 1767732205903.0 / 4055673282236.0;
const B1: f64 = 1471266399579.0 / 7840856788654.0;
const B2: f64 = -4482444167858.0 / 7529755066697.0;
const B3: f64 = 11266239266428.0 / 11593286722821.0;

const ARK3: Tableau = Tableau {
    c: &[0.0, 1767732205903.0 / 2027836641118.0, 0.6, 1.0],
    explicit: &[
        &[],
        &[1767732205903.0 / 2027836641118.0],
        &[5535828885825.0 / 10492691773637.0, 788022342437.0 / 10882634858940.0],
        &[6485989280629.0 / 16251701735622.0, -4246266847089.0 / 9704473918619.0, 10755448449292.0 / 10357097424841.0],
    ],
    implicit: &[&[], &[G], &[2746238789719.0 / 10658868560708.0, -640167445237.0 / 6845629431997.0], &[B1, B2, B3]],
    gamma: G,
    b: &[B1, B2, B3, G],
    e: &[
        B1 - 2756255671327.0 / 12835298489170.0,
        B2 + 10771552573575.0 / 22201958757719.0,
        B3 - 9247589265047.0 / 10645013368117.0,
        G - 2193209047091.0 / 5459859503100.0,
    ],
};

/// 状態ごとの列
pub type Fields<T> = Vec<Vec<T>>;

/// 進めた結果
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Outcome {
    /// コマの時刻に着いた
    Reached,
    /// 途中で止めた（続きから進められる）
    Paused,
    /// この時刻の先へ進めない（値が限りなく大きくなった）
    Blown(f64),
    /// この時刻で、値が数でなくなった（右辺が決まらない）
    Undefined(f64),
}

/// 解いている途中の状態
#[derive(Debug, Clone)]
pub struct State<T> {
    pub y: Fields<T>,
    /// コマの中で進んだ割合（0〜1。2 の累乗の刻みの和なので、丸めは無い）
    frac: f64,
    /// 刻みは 1 コマの 2^(−level)
    level: i32,
    /// 今までのいちばん大きな値（状態ごと）
    peak: Vec<f64>,
    /// 進めた歩の数
    pub steps: usize,
}

impl<T: Num> State<T> {
    pub fn new(y: Fields<T>) -> State<T> {
        let peak = y.iter().map(|c| largest(c)).collect();
        State { y, frac: 0.0, level: 0, peak, steps: 0 }
    }
}

fn largest<T: Num>(v: &[T]) -> f64 {
    v.iter().fold(0.0, |m, x| if x.abs() > m || x.abs().is_nan() { x.abs() } else { m })
}

/// 刻みをこれより細かくしても進めないなら、その時刻で止まる（1 コマの 2^(−40) = 10⁻¹² 倍）
const DEEPEST: i32 = 40;

/// 問題と式をまとめたもの（1 つの刻みの幅で解く間だけ作る）
pub struct Solver<'a, T: Num, M: Model<T>> {
    spec: &'a Spec<T>,
    model: &'a M,
    h: f64,
    ghosts: usize,
    /// マスの真ん中・境目の x（周期なら、右の端の境目は左の端と同じ x）
    x: Vec<f64>,
    xf: Vec<f64>,
    node: Vec<Vec<(isize, f64)>>,
    face: Vec<Vec<(isize, f64)>>,
    implicit: Option<Implicit<T>>,
    /// 波の組も陰的に解くか（$u_{tt} = -u_{xxxx}$ のように 3 階以上なら、陽的な刻みが細かくなりすぎるため）
    stiff_waves: bool,
}

/// 陰的に解く所の行列（`fixed` なら時刻・値によらない）
struct Implicit<T> {
    fixed: bool,
    matrix: Option<Band<T>>,
    /// 端の値・傾きが行に入れる量（行, 状態, 左右, 重み）。時刻で変わる端も陰的に解くため（陽的にすると、
    /// $g/h^2$ の大きな数が段ごとにずれて、刻みがとても細かくなる）
    edges: Vec<(usize, usize, usize, T)>,
    /// 刻みごとの LU（`fixed` のときに使い回す）
    lu: Vec<([u64; 2], [u64; 2], Band<T>)>,
}

impl<'a, T: Num, M: Model<T>> Solver<'a, T, M> {
    pub fn new(spec: &'a Spec<T>, model: &'a M) -> Solver<'a, T, M> {
        let g = &spec.grid;
        let h = g.h();
        let mut xf: Vec<f64> = (0..=g.n).map(|i| g.a + i as f64 * h).collect();
        xf[g.n] = if g.periodic { g.a } else { g.b };
        let mut s = Solver {
            spec,
            model,
            h,
            ghosts: spec.order / 2 + 2,
            x: g.centers(),
            xf,
            node: (0..=spec.order).map(node_stencil).collect(),
            face: (0..=spec.order).map(|k| if k == 0 { vec![(0, 0.5), (1, 0.5)] } else { face_stencil(k) }).collect(),
            implicit: None,
            stiff_waves: false,
        };
        let pair = |eq: usize, of: usize| spec.waves.contains(&(of, eq));
        s.stiff_waves = spec.lin.iter().any(|l| l.order > 2 && pair(l.eq, l.of))
            || spec.nodes.iter().any(|n| n.2 > 2 && pair(n.0, n.1))
            || spec.fluxes.iter().any(|f| f.coefs.iter().any(|c| c.1 > 1 && pair(f.eq, c.0)));
        let lin = spec.lin.iter().any(|l| s.implicit_pair(l.eq, l.of) && l.order >= 2);
        let varying = spec.nodes.iter().any(|n| s.implicit_pair(n.0, n.1)) || spec.fluxes.iter().any(|f| f.coefs.iter().any(|c| s.implicit_pair(f.eq, c.0)));
        if lin || varying {
            s.implicit = Some(Implicit { fixed: !varying, matrix: None, edges: Vec::new(), lu: Vec::new() });
        }
        s
    }

    /// 式 `eq` の中の状態 `of` の高い階の微分を、陰的に解くか（波 $u_{tt} = u_{xx}$ の組は陽的に）
    fn implicit_pair(&self, eq: usize, of: usize) -> bool {
        self.stiff_waves || !self.spec.waves.contains(&(of, eq))
    }

    fn col(&self, state: usize, order: usize) -> usize {
        state * (self.spec.order + 1) + order
    }

    fn end(&self, state: usize, side: usize, t: f64) -> T {
        let mut out = [T::default()];
        let x = if side == 0 { self.spec.grid.a } else { self.spec.grid.b };
        self.model.eval(Fun::End(state, side), t, &[x], &[], &mut out);
        out[0]
    }

    /// 端の外まで延ばした列（前後に `ghosts` 個）
    fn extend(&self, state: usize, y: &[T], t: f64) -> Vec<T> {
        let (n, g) = (y.len(), self.ghosts);
        let mut e = vec![T::default(); n + 2 * g];
        e[g..g + n].copy_from_slice(y);
        if self.spec.grid.periodic {
            for k in 0..g {
                e[g - 1 - k] = y[(n * g - 1 - k) % n];
                e[g + n + k] = y[k % n];
            }
            return e;
        }
        let ends = [self.end(state, 0, t), self.end(state, 1, t)];
        for k in 0..g {
            for (side, v) in ends.iter().enumerate() {
                let (at, from) = if side == 0 { (g - 1 - k, k.min(n - 1)) } else { (g + n + k, n - 1 - k.min(n - 1)) };
                e[at] = match self.spec.ends[state][side] {
                    End::Fixed => *v + *v - y[from],
                    End::Slope => {
                        let d = *v * T::real((2 * k + 1) as f64 * self.h);
                        if side == 0 { y[from] - d } else { y[from] + d }
                    }
                };
            }
        }
        e
    }

    fn apply(&self, stencil: &[(isize, f64)], order: usize, e: &[T], first: usize, count: usize) -> Vec<T> {
        let mut out = vec![T::default(); count];
        let scale = self.h.powi(-(order as i32));
        for &(j, w) in stencil {
            let at = (first as isize + j) as usize;
            let w = T::real(w * scale);
            for (o, v) in out.iter_mut().zip(&e[at..at + count]) {
                *o = *o + *v * w;
            }
        }
        out
    }

    /// マスの真ん中での微分の列（1 階は中心差分）
    fn node_cols(&self, ext: &[Vec<T>], need: &dyn Fn(usize) -> bool) -> Fields<T> {
        let (s, g, n) = (self.spec, self.ghosts, self.spec.grid.n);
        let mut cols: Fields<T> = vec![Vec::new(); s.states * (s.order + 1) + s.fluxes.iter().filter(|f| f.column.is_some()).count()];
        for c in 0..s.states {
            for k in 0..=s.order {
                if need(self.col(c, k)) {
                    cols[self.col(c, k)] = self.apply(&self.node[k], k, &ext[c], g, n);
                }
            }
        }
        cols
    }

    /// 境目での微分の列（値は両どなりの真ん中）
    fn face_cols(&self, ext: &[Vec<T>]) -> Fields<T> {
        let (s, g, n) = (self.spec, self.ghosts, self.spec.grid.n);
        let mut cols: Fields<T> = vec![Vec::new(); s.states * (s.order + 1) + s.fluxes.iter().filter(|f| f.column.is_some()).count()];
        for c in 0..s.states {
            for k in 0..=s.order {
                if s.need_face[self.col(c, k)] {
                    cols[self.col(c, k)] = self.apply(&self.face[k], k, &ext[c], g - 1, n + 1);
                }
            }
        }
        cols
    }

    /// 境目の左右の値（風上なら傾きで延ばした値、でなければ両どなりの値。値を決めた端の外は、その値）
    fn sides(&self, state: usize, e: &[T], t: f64) -> (Vec<T>, Vec<T>) {
        let (g, n) = (self.ghosts, self.spec.grid.n);
        let half = T::real(0.5);
        let slope = |i: usize| if self.spec.upwind { T::limited(e[i] - e[i - 1], e[i + 1] - e[i]) * half } else { T::default() };
        let slopes: Vec<T> = (g - 1..=g + n).map(slope).collect();
        let mut l: Vec<T> = (0..=n).map(|i| e[g - 1 + i] + slopes[i]).collect();
        let mut r: Vec<T> = (0..=n).map(|i| e[g + i] - slopes[i + 1]).collect();
        if !self.spec.grid.periodic {
            if self.spec.ends[state][0] == End::Fixed {
                l[0] = self.end(state, 0, t);
            }
            if self.spec.ends[state][1] == End::Fixed {
                r[n] = self.end(state, 1, t);
            }
        }
        (l, r)
    }

    /// 右辺の全部。`alpha` は境目ごとの波の速さ（[`Solver::speeds`]）
    fn rhs(&self, t: f64, y: &Fields<T>, alpha: &[f64]) -> Fields<T> {
        self.right_side(t, y, alpha, true)
    }

    /// 右辺。`linear` が偽なら、係数が定数の高い階の項（行列で解く分）を除く
    fn right_side(&self, t: f64, y: &Fields<T>, alpha: &[f64], linear: bool) -> Fields<T> {
        let (s, g, n) = (self.spec, self.ghosts, self.spec.grid.n);
        let ext: Vec<Vec<T>> = (0..s.states).map(|c| self.extend(c, &y[c], t)).collect();
        let mut out: Fields<T> = vec![vec![T::default(); n]; s.states];
        let mut cols = self.node_cols(&ext, &|k| s.need_node[k]);
        let sided = s.upwind && !s.speeds.is_empty() || s.fluxes.iter().any(|f| f.advective);
        let sides: Vec<(Vec<T>, Vec<T>)> = if sided { (0..s.states).map(|c| self.sides(c, &ext[c], t)).collect() } else { Vec::new() };
        let inv = T::real(1.0 / self.h);
        if s.upwind && !s.speeds.is_empty() {
            for c in 0..s.states {
                let (l, r) = &sides[c];
                // 残りの項の中の u_x も、延ばした値の差で
                if s.order >= 1 && s.need_node[self.col(c, 1)] {
                    let mid: Vec<T> = l.iter().zip(r).map(|(a, b)| (*a + *b) * T::real(0.5)).collect();
                    cols[self.col(c, 1)] = mid.windows(2).map(|w| (w[1] - w[0]) * inv).collect();
                }
                if s.speeds.iter().any(|v| v.0 == c) {
                    let d: Vec<T> = (0..=n).map(|i| (r[i] - l[i]) * T::real(0.5 * alpha[i])).collect();
                    for (o, w) in out[c].iter_mut().zip(d.windows(2)) {
                        *o = *o + (w[1] - w[0]) * inv;
                    }
                }
            }
        }
        if !s.fluxes.is_empty() {
            let mut faces = self.face_cols(&ext);
            let base = s.states * (s.order + 1);
            let mut flow = vec![T::default(); n + 1];
            for (k, f) in s.fluxes.iter().enumerate() {
                if f.advective {
                    let mid: Vec<Vec<T>> = (0..s.states).map(|c| std::mem::take(&mut faces[self.col(c, 0)])).collect();
                    let mut other = vec![T::default(); n + 1];
                    for (c, side) in sides.iter().enumerate() {
                        faces[self.col(c, 0)] = side.0.clone();
                    }
                    self.model.eval(Fun::Flux(k), t, &self.xf, &faces, &mut flow);
                    for (c, side) in sides.iter().enumerate() {
                        faces[self.col(c, 0)] = side.1.clone();
                    }
                    self.model.eval(Fun::Flux(k), t, &self.xf, &faces, &mut other);
                    for (a, b) in flow.iter_mut().zip(&other) {
                        *a = (*a + *b) * T::real(0.5);
                    }
                    for (c, m) in mid.into_iter().enumerate() {
                        faces[self.col(c, 0)] = m;
                    }
                } else {
                    self.model.eval(Fun::Flux(k), t, &self.xf, &faces, &mut flow);
                }
                let d = flow.windows(2).map(|w| (w[1] - w[0]) * inv);
                match f.column {
                    Some(j) => cols[base + j] = d.collect(),
                    None => out[f.eq].iter_mut().zip(d).for_each(|(o, v)| *o = *o + v),
                }
            }
        }
        let mut part = vec![T::default(); n];
        for eq in (0..s.states).filter(|&e| s.rest[e]) {
            self.model.eval(Fun::Rest(eq), t, &self.x, &cols, &mut part);
            out[eq].iter_mut().zip(&part).for_each(|(o, v)| *o = *o + *v);
        }
        for l in s.lin.iter().filter(|_| linear) {
            let scale = l.coef * T::real(self.h.powi(-(l.order as i32)));
            for &(j, w) in &self.node[l.order] {
                let at = (g as isize + j) as usize;
                let w = scale * T::real(w);
                out[l.eq].iter_mut().zip(&ext[l.of][at..at + n]).for_each(|(o, v)| *o = *o + *v * w);
            }
        }
        out
    }

    /// 境目ごとの波の速さ（行列の固有値の大きさの、いちばん大きいもの）と、陽に解く高い階の項の速さ [1/時間]
    fn speeds(&self, t: f64, y: &Fields<T>) -> (Vec<f64>, f64) {
        let (s, n) = (self.spec, self.spec.grid.n);
        let mut alpha = vec![0.0; n + 1];
        // 陽に解く高い階の項（波の組 u_t = w, w_t = c² u_xx）
        let mut fast = vec![0.0f64; s.states * s.states];
        let mut any = false;
        let mut note = |eq: usize, of: usize, order: usize, size: f64| {
            fast[eq * s.states + of] += size * (2.0 / self.h).powi(order as i32);
            any = true;
        };
        for l in s.lin.iter().filter(|l| !self.implicit_pair(l.eq, l.of)) {
            note(l.eq, l.of, l.order, l.coef.abs());
        }
        let nodes: Vec<usize> = (0..s.nodes.len()).filter(|&k| !self.implicit_pair(s.nodes[k].0, s.nodes[k].1)).collect();
        let fluxes: Vec<(usize, usize)> =
            s.fluxes.iter().enumerate().flat_map(|(k, f)| (0..f.coefs.len()).filter(|&i| !self.implicit_pair(f.eq, f.coefs[i].0)).map(move |i| (k, i))).collect();
        if !s.speeds.is_empty() || !nodes.is_empty() || !fluxes.is_empty() {
            let ext: Vec<Vec<T>> = (0..s.states).map(|c| self.extend(c, &y[c], t)).collect();
            let mut out = vec![T::default(); n];
            let cols = self.all_node_cols(&ext, t);
            for k in nodes {
                self.model.eval(Fun::Node(k), t, &self.x, &cols, &mut out);
                note(s.nodes[k].0, s.nodes[k].1, s.nodes[k].2, largest(&out));
            }
            if !fluxes.is_empty() {
                let faces = self.face_cols(&ext);
                let mut at = vec![T::default(); n + 1];
                for (k, i) in fluxes {
                    self.model.eval(Fun::FluxCoef(k, i), t, &self.xf, &faces, &mut at);
                    let mut size = largest(&at);
                    if s.fluxes[k].column.is_some() {
                        self.model.eval(Fun::Scale(k), t, &self.x, &cols, &mut out);
                        size *= largest(&out);
                    }
                    note(s.fluxes[k].eq, s.fluxes[k].coefs[i].0, s.fluxes[k].coefs[i].1 + 1, size);
                }
            }
            if !s.speeds.is_empty() {
                let mut m = vec![vec![0.0; n]; s.states * s.states];
                for (k, &(eq, of)) in s.speeds.iter().enumerate() {
                    self.model.eval(Fun::Speed(k), t, &self.x, &cols, &mut out);
                    m[eq * s.states + of].iter_mut().zip(&out).for_each(|(a, v)| *a += signed(*v));
                }
                let mut one = vec![0.0; s.states * s.states];
                let rho: Vec<f64> = (0..n)
                    .map(|i| {
                        one.iter_mut().zip(&m).for_each(|(o, c)| *o = c[i]);
                        radius(&one, s.states)
                    })
                    .collect();
                // 跳びの間の速さも覆うように、両側 2 マスずつの大きいほう
                for (f, a) in alpha.iter_mut().enumerate() {
                    for d in -2isize..2 {
                        let i = f as isize + d;
                        let i = if s.grid.periodic { i.rem_euclid(n as isize) } else { i.clamp(0, n as isize - 1) };
                        *a = f64::max(*a, rho[i as usize]);
                    }
                }
            }
        }
        if any {
            for &(u, w) in &s.waves {
                fast[u * s.states + w] = 1.0;
            }
        }
        (alpha, if any { radius(&fast, s.states) } else { 0.0 })
    }

    /// 高い階の微分の係数（式, 状態, 全体の階数, 場所ごとの値。定数なら 1 個）。向きが解けるものかを調べるため
    pub fn coefficients(&self, t: f64, y: &Fields<T>) -> Vec<(usize, usize, usize, Vec<T>)> {
        let (s, n) = (self.spec, self.spec.grid.n);
        let mut out: Vec<(usize, usize, usize, Vec<T>)> = s.lin.iter().map(|l| (l.eq, l.of, l.order, vec![l.coef])).collect();
        if s.nodes.is_empty() && s.fluxes.iter().all(|f| f.coefs.is_empty()) {
            return out;
        }
        let ext: Vec<Vec<T>> = (0..s.states).map(|c| self.extend(c, &y[c], t)).collect();
        let cols = self.all_node_cols(&ext, t);
        let faces = self.face_cols(&ext);
        for (k, &(eq, of, order)) in s.nodes.iter().enumerate() {
            let mut v = vec![T::default(); n];
            self.model.eval(Fun::Node(k), t, &self.x, &cols, &mut v);
            out.push((eq, of, order, v));
        }
        for (k, f) in s.fluxes.iter().enumerate() {
            let mut scale = vec![T::real(1.0); n];
            if f.column.is_some() {
                self.model.eval(Fun::Scale(k), t, &self.x, &cols, &mut scale);
            }
            for (i, &(of, order)) in f.coefs.iter().enumerate() {
                let mut v = vec![T::default(); n + 1];
                self.model.eval(Fun::FluxCoef(k, i), t, &self.xf, &faces, &mut v);
                out.push((f.eq, of, order + 1, v.iter().zip(&scale).map(|(a, b)| *a * *b).collect()));
            }
        }
        out
    }

    /// 式の係数を聞くための、全部の列（流れの列も）
    fn all_node_cols(&self, ext: &[Vec<T>], t: f64) -> Fields<T> {
        let s = self.spec;
        let mut cols = self.node_cols(ext, &|_| true);
        if s.fluxes.iter().any(|f| f.column.is_some()) {
            let faces = self.face_cols(ext);
            let mut flow = vec![T::default(); s.grid.n + 1];
            for (k, f) in s.fluxes.iter().enumerate() {
                if let Some(j) = f.column {
                    self.model.eval(Fun::Flux(k), t, &self.xf, &faces, &mut flow);
                    cols[s.states * (s.order + 1) + j] = flow.windows(2).map(|w| (w[1] - w[0]) * T::real(1.0 / self.h)).collect();
                }
            }
        }
        cols
    }

    /// 状態を交互に並べた番号（周期なら、両端から折りたたんで帯を細くする）
    fn place(&self, state: usize, cell: usize) -> usize {
        let n = self.spec.grid.n;
        let p = if !self.spec.grid.periodic {
            cell
        } else if cell < n.div_ceil(2) {
            2 * cell
        } else {
            2 * (n - 1 - cell) + 1
        };
        p * self.spec.states + state
    }

    fn gather(&self, y: &Fields<T>) -> Vec<T> {
        let mut out = vec![T::default(); self.spec.states * self.spec.grid.n];
        for (c, col) in y.iter().enumerate() {
            for (i, v) in col.iter().enumerate() {
                out[self.place(c, i)] = *v;
            }
        }
        out
    }

    fn scatter(&self, v: &[T]) -> Fields<T> {
        (0..self.spec.states).map(|c| (0..self.spec.grid.n).map(|i| v[self.place(c, i)]).collect()).collect()
    }

    /// 陰的に解く項の行列（値を固めた線形の部分。端の外は折り返して畳む）
    fn matrix(&self, t: f64, y: &Fields<T>) -> (Band<T>, Vec<(usize, usize, usize, T)>) {
        let (s, n) = (self.spec, self.spec.grid.n);
        let reach = s.order / 2 + 1;
        let wide = if s.grid.periodic { 2 * reach } else { reach };
        let rows = n * s.states;
        let mut m = Band::new(rows, (wide * s.states + s.states - 1).min(rows - 1));
        let mut edges = Vec::new();
        let mut put = |eq: usize, i: usize, of: usize, j: isize, v: T| {
            let (n, mut j, mut v) = (n as isize, j, v);
            if s.grid.periodic {
                j = j.rem_euclid(n);
            } else if j < 0 || j >= n {
                // 端の外の値 2g − u、u ∓ (2k + 1) h g（[`Solver::extend`] と同じ）
                let side = usize::from(j >= n);
                j = if side == 0 { -1 - j } else { 2 * n - 1 - j };
                let far = if side == 0 { -(2 * j + 1) } else { 2 * (n - 1 - j) + 1 };
                let weight = if s.ends[of][side] == End::Fixed { 2.0 } else { far as f64 * self.h };
                edges.push((self.place(eq, i), of, side, v * T::real(weight)));
                if s.ends[of][side] == End::Fixed {
                    v = -v;
                }
            }
            m.add(self.place(eq, i), self.place(of, j as usize), v);
        };
        for l in s.lin.iter().filter(|l| l.order >= 2 && self.implicit_pair(l.eq, l.of)) {
            let scale = l.coef * T::real(self.h.powi(-(l.order as i32)));
            for i in 0..n {
                for &(j, w) in &self.node[l.order] {
                    put(l.eq, i, l.of, i as isize + j, scale * T::real(w));
                }
            }
        }
        if self.stiff_waves {
            for &(u, w) in &s.waves {
                (0..n).for_each(|i| put(u, i, w, i as isize, T::real(1.0)));
            }
        }
        let nodes: Vec<usize> = (0..s.nodes.len()).filter(|&k| self.implicit_pair(s.nodes[k].0, s.nodes[k].1)).collect();
        if nodes.is_empty() && s.fluxes.iter().all(|f| f.coefs.is_empty()) {
            return (m, edges);
        }
        let ext: Vec<Vec<T>> = (0..s.states).map(|c| self.extend(c, &y[c], t)).collect();
        let cols = self.all_node_cols(&ext, t);
        let mut at = vec![T::default(); n];
        for k in nodes {
            let (eq, of, order) = s.nodes[k];
            self.model.eval(Fun::Node(k), t, &self.x, &cols, &mut at);
            let scale = self.h.powi(-(order as i32));
            for (i, a) in at.iter().enumerate().filter(|(_, a)| a.abs().is_finite()) {
                for &(j, w) in &self.node[order] {
                    put(eq, i, of, i as isize + j, *a * T::real(w * scale));
                }
            }
        }
        let faces = self.face_cols(&ext);
        let mut af = vec![T::default(); n + 1];
        for (k, f) in s.fluxes.iter().enumerate() {
            if f.column.is_some() {
                self.model.eval(Fun::Scale(k), t, &self.x, &cols, &mut at);
            } else {
                at.fill(T::real(1.0));
            }
            for (c, &(of, order)) in f.coefs.iter().enumerate().filter(|(_, c)| self.implicit_pair(f.eq, c.0)) {
                self.model.eval(Fun::FluxCoef(k, c), t, &self.xf, &faces, &mut af);
                let scale = self.h.powi(-(order as i32) - 1);
                for i in 0..n {
                    for (face, sign) in [(i, -1.0), (i + 1, 1.0)] {
                        let a = af[face] * at[i];
                        if a.abs().is_finite() {
                            for &(j, w) in &self.face[order] {
                                put(f.eq, i, of, face as isize - 1 + j, a * T::real(sign * w * scale));
                            }
                        }
                    }
                }
            }
        }
        (m, edges)
    }

    /// 行列に、端の値・傾きが入れる量を足す
    fn add_edges(&self, t: f64, w: T, out: &mut [T]) {
        let Some(imp) = self.implicit.as_ref().filter(|p| !p.edges.is_empty()) else { return };
        let g: Vec<[T; 2]> = (0..self.spec.states).map(|c| [self.end(c, 0, t), self.end(c, 1, t)]).collect();
        for &(row, of, side, weight) in &imp.edges {
            out[row] = out[row] + weight * g[of][side] * w;
        }
    }

    /// `c I − d A` の LU（使い回せるなら覚えたもの）の番号
    fn factored(&mut self, c: T, d: T) -> usize {
        let imp = self.implicit.as_mut().expect("陰的な項");
        let key = (c.bits(), d.bits());
        if let Some(k) = imp.lu.iter().position(|e| (e.0, e.1) == key) {
            return k;
        }
        if imp.lu.len() >= 8 {
            imp.lu.remove(0);
        }
        let f = imp.matrix.as_ref().expect("行列").factor(c, d);
        imp.lu.push((key.0, key.1, f));
        imp.lu.len() - 1
    }

    /// 行列を今の値に合わせる
    fn refresh(&mut self, t: f64, y: &Fields<T>) {
        let Some(imp) = &self.implicit else { return };
        if imp.matrix.is_some() && imp.fixed {
            return;
        }
        let (m, edges) = self.matrix(t, y);
        let imp = self.implicit.as_mut().expect("陰的な項");
        imp.matrix = Some(m);
        imp.edges = edges;
        imp.lu.clear();
    }

    /// 1 歩の公式で進めた値と、誤差の見積もり（状態ごと）
    fn runge_kutta(&mut self, t: f64, y: &Fields<T>, dt: f64, alpha: &[f64]) -> (Fields<T>, Vec<f64>) {
        let tab = if self.implicit.is_some() { &ARK3 } else { &SSP3 };
        let (states, n) = (self.spec.states, self.spec.grid.n);
        let mut f: Vec<Fields<T>> = Vec::new();
        // 陰的な部分 A Y（段ごと。並べ替えた列）
        let mut z: Vec<Vec<T>> = Vec::new();
        let y0 = if self.implicit.is_some() { self.gather(y) } else { Vec::new() };
        let lu = self.implicit.is_some().then(|| self.factored(T::real(1.0), T::real(tab.gamma * dt)));
        for i in 0..tab.c.len() {
            let stage: Fields<T> = match (&self.implicit, lu) {
                _ if i == 0 => y.clone(),
                (Some(imp), Some(lu)) => {
                    // Y = y + dt Σ (aᴱ f + (aᴵ − aᴱ) (A Y + b)) + dt γ (A Y + b)（b は端の量）
                    let mut v = y0.clone();
                    for j in 0..i {
                        let (e, m) = (T::real(dt * tab.explicit[i][j]), T::real(dt * (tab.implicit[i][j] - tab.explicit[i][j])));
                        let fj = self.gather(&f[j]);
                        for ((o, a), b) in v.iter_mut().zip(&fj).zip(&z[j]) {
                            *o = *o + *a * e + *b * m;
                        }
                    }
                    self.add_edges(t + tab.c[i] * dt, T::real(dt * tab.gamma), &mut v);
                    imp.lu[lu].2.solve(&mut v);
                    self.scatter(&v)
                }
                _ => {
                    let mut v = y.clone();
                    for (fj, a) in f.iter().zip(tab.explicit[i]) {
                        add(&mut v, fj, dt * a);
                    }
                    v
                }
            };
            if let Some(m) = self.implicit.as_ref().and_then(|p| p.matrix.as_ref()) {
                let mut o = vec![T::default(); states * n];
                m.mul(&self.gather(&stage), &mut o);
                self.add_edges(t + tab.c[i] * dt, T::real(1.0), &mut o);
                z.push(o);
            }
            f.push(self.rhs(t + tab.c[i] * dt, &stage, alpha));
        }
        let mut next = y.clone();
        let mut err: Fields<T> = vec![vec![T::default(); n]; states];
        for (k, fk) in f.iter().enumerate() {
            add(&mut next, fk, dt * tab.b[k]);
            add(&mut err, fk, dt * tab.e[k]);
        }
        let rms = err.iter().map(|c| (c.iter().map(|v| v.abs().powi(2)).sum::<f64>() / n as f64).sqrt()).collect();
        (next, rms)
    }

    /// 残りの項だけを、4 段のルンゲ・クッタで dt 進める
    fn kick(&self, t: f64, y: &mut Fields<T>, dt: f64, alpha: &[f64]) {
        let k1 = self.right_side(t, y, alpha, false);
        // 値に掛かる速さ |N| / |ψ| から、分ける数を決める（位相が 1 度に 0.15 より多く回らないように）
        let top = y.iter().map(|c| largest(c)).fold(0.0, f64::max);
        let turn = y.iter().zip(&k1).flat_map(|(c, k)| c.iter().zip(k)).filter(|(v, _)| v.abs() > 1e-4 * top).map(|(v, k)| k.abs() / v.abs()).fold(0.0, f64::max);
        let parts = (turn * dt / 0.15).ceil().clamp(1.0, 1e6) as usize;
        let dt = dt / parts as f64;
        let mut first = Some(k1);
        for p in 0..parts {
            let t = t + p as f64 * dt;
            let k1 = first.take().unwrap_or_else(|| self.right_side(t, y, alpha, false));
            let at = |k: &Fields<T>, s: f64| {
                let mut v = y.clone();
                add(&mut v, k, s * dt);
                v
            };
            let k2 = self.right_side(t + 0.5 * dt, &at(&k1, 0.5), alpha, false);
            let k3 = self.right_side(t + 0.5 * dt, &at(&k2, 0.5), alpha, false);
            let k4 = self.right_side(t + dt, &at(&k3, 1.0), alpha, false);
            for (k, w) in [(k1, 1.0), (k2, 2.0), (k3, 2.0), (k4, 1.0)] {
                add(y, &k, w * dt / 6.0);
            }
        }
    }

    /// 大きさを変えない進め方で `count` 歩（残り 1/2 → 線形 → 残り 1 → 線形 → … → 残り 1/2。係数が定数の項だけの問題で使う）
    fn unitary_steps(&mut self, t: f64, y: &Fields<T>, dt: f64, count: usize, turn: [T; 2], alpha: &[f64]) -> Fields<T> {
        let mut y = y.clone();
        let idle = !self.spec.rest.iter().any(|r| *r) && self.spec.fluxes.is_empty();
        if !idle {
            self.kick(t, &mut y, 0.5 * dt, alpha);
        }
        for k in 0..count {
            // e^z ≒ (12 + 6z + z²)/(12 − 6z + z²) = Π (r + z)/(r − z)、r = 3 ± i√3
            let mut v = self.gather(&y);
            for r in turn {
                let k = self.factored(r, T::real(dt));
                let mut s = v.clone();
                self.implicit.as_ref().expect("陰的な項").lu[k].2.solve(&mut s);
                for (o, s) in v.iter_mut().zip(&s) {
                    *o = *s * (r + r) - *o;
                }
            }
            y = self.scatter(&v);
            if !idle {
                // となりの歩の半分ずつを 1 回にまとめる
                let last = k + 1 == count;
                self.kick(t + (k as f64 + 0.5) * dt, &mut y, if last { 0.5 * dt } else { dt }, alpha);
            }
        }
        y
    }

    /// コマの始めの時刻 `t0` から `t0 + span` まで進める。`stop` が真を返したら、途中で止める（次に呼ぶと続きから）。
    /// `turn` は大きさを変えない進め方の係数（[`padé`]。複素数のときだけ）
    pub fn advance(&mut self, s: &mut State<T>, t0: f64, span: f64, substeps: i32, turn: Option<[T; 2]>, stop: &dyn Fn() -> bool) -> Outcome {
        let unitary = turn.filter(|_| self.spec.unitary && self.implicit.is_some());
        // 跳び・折れ目のある流れと波は、進む速さで決まる刻みがもうマスの幅の誤差に見合う（細かくしても解は良くならない）
        let tol = if self.spec.upwind && !self.spec.speeds.is_empty() {
            1e-3
        } else if !self.spec.waves.is_empty() && self.implicit.is_none() {
            1e-4
        } else {
            1e-6
        };
        let mut first = true;
        let finite = |y: &Fields<T>| y.iter().flatten().all(|v| v.abs().is_finite());
        while s.frac < 1.0 {
            // 1 回の頼みで、少なくとも 1 歩は進める
            if !first && stop() {
                return Outcome::Paused;
            }
            first = false;
            let t = t0 + s.frac * span;
            self.refresh(t, &s.y);
            let (alpha, fast) = self.speeds(t, &s.y);
            let top = alpha.iter().fold(0.0f64, |m, a| m.max(*a));
            // 波が 1 歩で進むのは半マスまで。陽に解く高い階の項は、公式が安定な所まで
            let most = (0.5 * self.h / top).min(1.4 / fast);
            if let Some(turn) = unitary {
                s.level = s.level.max(substeps);
                while span * f64::powi(2.0, -s.level) > most && s.level < DEEPEST {
                    s.level += 1;
                }
                // 1 度に 16 歩まで（となりの歩の計算をまとめながら、途中でも止められるように）
                let batch = s.level.min(4);
                let part = f64::powi(2.0, -s.level);
                let next = self.unitary_steps(t, &s.y, span * part, 1 << batch, turn, &alpha);
                if !finite(&next) {
                    return if largest_of(&s.y) > 1e6 * s.peak.iter().fold(0.0, |m, p| f64::max(m, *p)) { Outcome::Blown(t) } else { Outcome::Undefined(t) };
                }
                s.y = next;
                s.frac += part * f64::powi(2.0, batch);
                s.steps += 1 << batch;
                continue;
            }
            loop {
                while span * f64::powi(2.0, -s.level) > most && s.level < DEEPEST {
                    s.level += 1;
                }
                if s.level >= DEEPEST {
                    // 大きくなって止まったのか、右辺が数でなくなったのか
                    let grown = s.y.iter().zip(&s.peak).any(|(c, p)| largest(c) >= 0.999 * p && largest(c) > 0.0);
                    let f = self.rhs(t, &s.y, &alpha);
                    return if finite(&f) && grown { Outcome::Blown(t) } else { Outcome::Undefined(t) };
                }
                let part = f64::powi(2.0, -s.level);
                let (next, err) = self.runge_kutta(t, &s.y, span * part, &alpha);
                let scale_all = s.peak.iter().fold(0.0f64, |m, p| m.max(*p));
                let size = |c: usize| largest(&s.y[c]).max(1e-3 * s.peak[c]).max(1e-6 * scale_all).max(1e-300);
                // 初めは 0 の列（u_t など）は、1 歩で変わった大きさも見る
                let ratio = (0..s.y.len()).map(|c| err[c] / (tol * size(c).max(largest(&next[c])))).fold(0.0, |m, r| if r > m || r.is_nan() { r } else { m });
                if !(ratio <= 1.0) || !finite(&next) {
                    s.level += if ratio > 30.0 || !ratio.is_finite() { 2 } else { 1 };
                    continue;
                }
                s.y = next;
                for (p, c) in s.peak.iter_mut().zip(&s.y) {
                    *p = p.max(largest(c));
                }
                s.frac += part;
                s.steps += 1;
                // 誤差に余裕があれば、刻みを 2 倍に戻す（コマの時刻にちょうど着く位置でだけ）
                let twice = f64::powi(2.0, 1 - s.level);
                if s.level > 0 && ratio < 0.06 && (s.frac / twice).fract() == 0.0 {
                    s.level -= 1;
                }
                break;
            }
        }
        s.frac = 0.0;
        Outcome::Reached
    }
}

/// 大きさを変えない進め方の係数 $3 \pm i\sqrt3$
pub fn pade() -> [Cx; 2] {
    [Cx::new(3.0, 3f64.sqrt()), Cx::new(3.0, -(3f64.sqrt()))]
}

fn add<T: Num>(y: &mut Fields<T>, f: &Fields<T>, w: f64) {
    let w = T::real(w);
    for (a, b) in y.iter_mut().zip(f) {
        for (o, v) in a.iter_mut().zip(b) {
            *o = *o + *v * w;
        }
    }
}

fn largest_of<T: Num>(y: &Fields<T>) -> f64 {
    y.iter().map(|c| largest(c)).fold(0.0, f64::max)
}

/// 実数ならその値、複素数なら大きさ（速さの行列の成分）
fn signed<T: Num>(v: T) -> f64 {
    if v == T::real(v.abs()) {
        v.abs()
    } else if v == T::real(-v.abs()) {
        -v.abs()
    } else {
        v.abs()
    }
}

/// 行列の固有値の大きさのいちばん大きいもの（2 次までは式で、大きければ $\|A^{16}\|^{1/16}$ で少し大きめに）
pub(crate) fn radius(m: &[f64], n: usize) -> f64 {
    match n {
        0 => 0.0,
        1 => m[0].abs(),
        2 => {
            let (half, det) = (0.5 * (m[0] + m[3]), m[0] * m[3] - m[1] * m[2]);
            let d = half * half - det;
            if d >= 0.0 { half.abs() + d.sqrt() } else { det.max(0.0).sqrt() }
        }
        _ => {
            let norm = |a: &[f64]| (0..n).map(|i| a[i * n..(i + 1) * n].iter().map(|v| v.abs()).sum::<f64>()).fold(0.0, f64::max);
            let first = norm(m);
            if first == 0.0 || !first.is_finite() {
                return first;
            }
            let mut a: Vec<f64> = m.iter().map(|v| v / first).collect();
            // 桁があふれないように、2 乗するたびに大きさを外に出す: log‖A^(2^k)‖
            let mut log = 0.0;
            for _ in 0..4 {
                let mut b = vec![0.0; n * n];
                for i in 0..n {
                    for k in 0..n {
                        for j in 0..n {
                            b[i * n + j] += a[i * n + k] * a[k * n + j];
                        }
                    }
                }
                let size = norm(&b);
                if size == 0.0 {
                    return 0.0;
                }
                log = 2.0 * log + size.ln();
                a = b.iter().map(|v| v / size).collect();
            }
            first * (log / 16.0).exp()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    /// 式を関数で書いた模型
    struct Fake<F>(F);
    impl<T: Num, F: Fn(Fun, f64, f64, &dyn Fn(usize) -> T) -> T> Model<T> for Fake<F> {
        fn eval(&self, f: Fun, t: f64, x: &[f64], cols: &[Vec<T>], out: &mut [T]) {
            for (i, o) in out.iter_mut().enumerate() {
                *o = (self.0)(f, t, x[i], &|c| cols[c][i]);
            }
        }
    }

    fn spec<T: Num>(order: usize, grid: Grid, end: End) -> Spec<T> {
        Spec {
            states: 1,
            order,
            grid,
            ends: vec![[end; 2]],
            lin: Vec::new(),
            rest: vec![false],
            nodes: Vec::new(),
            fluxes: Vec::new(),
            speeds: Vec::new(),
            upwind: false,
            waves: Vec::new(),
            unitary: false,
            need_node: vec![true; order + 1],
            need_face: vec![true; order + 1],
        }
    }

    fn run<T: Num, M: Model<T>>(s: &Spec<T>, m: &M, y: Fields<T>, frames: usize, span: f64, turn: Option<[T; 2]>) -> State<T> {
        let mut st = State::new(y);
        let mut solver = Solver::new(s, m);
        for k in 0..frames {
            assert_eq!(solver.advance(&mut st, k as f64 * span, span, 2, turn, &|| false), Outcome::Reached);
        }
        st
    }

    #[test]
    fn stencils_are_exact_on_polynomials() {
        // k 階の差分は x^k で k!、x^(k−1) で 0。境目の差分は x = 1/2 での値
        for k in 1..=6usize {
            let fact: f64 = (1..=k).map(|v| v as f64).product();
            let at = |s: &[(isize, f64)], p: i32, x0: f64| s.iter().map(|(j, w)| w * (*j as f64 - x0).powi(p)).sum::<f64>();
            assert!((at(&node_stencil(k), k as i32, 0.0) - fact).abs() < 1e-9, "{k}");
            assert!((at(&face_stencil(k), k as i32, 0.5) - fact).abs() < 1e-9, "{k}");
            assert!(at(&node_stencil(k), k as i32 - 1, 0.0).abs() < 1e-9 && at(&face_stencil(k), k as i32 - 1, 0.5).abs() < 1e-9, "{k}");
            assert!(at(&node_stencil(k), k as i32 + 1, 0.0).abs() < 1e-9 && at(&face_stencil(k), k as i32 + 1, 0.5).abs() < 1e-9, "{k}: 2 次の精度");
        }
    }

    #[test]
    fn the_tableaus_satisfy_the_order_conditions() {
        for tab in [&SSP3, &ARK3] {
            let n = tab.c.len();
            let imp = |i: usize, j: usize| if j < i { tab.implicit[i][j] } else if i == j && i > 0 { tab.gamma } else { 0.0 };
            let exp = |i: usize, j: usize| if j < i { tab.explicit[i][j] } else { 0.0 };
            let dot = |v: &dyn Fn(usize) -> f64| (0..n).map(|i| tab.b[i] * v(i)).sum::<f64>();
            assert!((dot(&|_| 1.0) - 1.0).abs() < 1e-12 && (dot(&|i| tab.c[i]) - 0.5).abs() < 1e-12 && (dot(&|i| tab.c[i].powi(2)) - 1.0 / 3.0).abs() < 1e-12);
            assert!(tab.e.iter().sum::<f64>().abs() < 1e-12 && (0..n).map(|i| tab.e[i] * tab.c[i]).sum::<f64>().abs() < 1e-12);
            for a in [&exp as &dyn Fn(usize, usize) -> f64, &imp] {
                if tab.gamma == 0.0 && a(1, 0) == 0.0 {
                    continue;
                }
                assert!((0..n).all(|i| ((0..n).map(|j| a(i, j)).sum::<f64>() - tab.c[i]).abs() < 1e-12));
                assert!((dot(&|i| (0..n).map(|j| a(i, j) * tab.c[j]).sum::<f64>()) - 1.0 / 6.0).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn band_solve_matches_the_product() {
        let n = 23;
        let mut m: Band<f64> = Band::new(n, 3);
        for i in 0..n {
            for j in i.saturating_sub(3)..(i + 4).min(n) {
                m.add(i, j, ((i * 7 + j * 3) % 5) as f64 - 2.0);
            }
        }
        let x: Vec<f64> = (0..n).map(|i| (i as f64).sin()).collect();
        let mut y = vec![0.0; n];
        m.mul(&x, &mut y);
        // (20 I − A) x
        let mut b: Vec<f64> = x.iter().zip(&y).map(|(x, y)| 20.0 * x - y).collect();
        m.factor(20.0, 1.0).solve(&mut b);
        assert!(b.iter().zip(&x).all(|(a, b)| (a - b).abs() < 1e-12));
    }

    #[test]
    fn the_spectral_radius() {
        assert_eq!(radius(&[-3.0], 1), 3.0);
        // 浅い水の波: 0 と 1、gh − v² と 2v → v ± √(gh)
        assert!((radius(&[0.0, 1.0, 9.0 - 1.0, 2.0], 2) - 4.0).abs() < 1e-12);
        let r = radius(&[1.0, 0.0, 0.0, 5.0, 2.0, 0.0, 1.0, 1.0, -4.0], 3);
        assert!((4.0..4.8).contains(&r), "{r}");
        assert_eq!(radius(&[0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0], 3), 0.0);
    }

    #[test]
    fn heat_with_cold_ends() {
        // u = e^(−4t) sin 2x。刻みを半分にすると誤差は 1/4
        let err = |n: usize| {
            let g = Grid { a: 0.0, b: PI, n, periodic: false };
            let mut s = spec(2, g, End::Fixed);
            s.lin = vec![Lin { eq: 0, of: 0, order: 2, coef: 1.0 }];
            let y = run(&s, &Fake(|_: Fun, _, _, _: &dyn Fn(usize) -> f64| 0.0), vec![g.centers().iter().map(|x| (2.0 * x).sin()).collect()], 10, 0.05, None).y;
            g.centers().iter().zip(&y[0]).map(|(x, u)| (u - (-2.0f64).exp() * (2.0 * x).sin()).abs()).fold(0.0, f64::max)
        };
        let (a, b) = (err(64), err(128));
        assert!(b < 1e-4 && (3.6..4.4).contains(&(a / b)), "{a} {b}");
    }

    #[test]
    fn moving_ends_do_not_need_tiny_steps() {
        // u = x + sin t（u_t = u_xx + cos t）。右は傾き 1、左は値
        let g = Grid { a: 0.0, b: 1.0, n: 1024, periodic: false };
        let mut s = spec(2, g, End::Fixed);
        s.ends = vec![[End::Fixed, End::Slope]];
        s.lin = vec![Lin { eq: 0, of: 0, order: 2, coef: 1.0 }];
        s.rest = vec![true];
        let m = Fake(|f: Fun, t: f64, _, _: &dyn Fn(usize) -> f64| match f {
            Fun::End(_, 0) => t.sin(),
            Fun::End(..) => 1.0,
            _ => t.cos(),
        });
        let go = |frames: usize| {
            let st = run(&s, &m, vec![g.centers()], frames, 5.0 / frames as f64, None);
            (st.y[0].iter().zip(g.centers()).map(|(u, x)| (u - x - 5f64.sin()).abs()).fold(0.0, f64::max), st.steps)
        };
        // 刻みは誤差の見積もりで決まり（マスの幅の 2 乗には縛られない）、細かくすれば正解に近づく
        let ((e1, n1), (e2, _)) = (go(50), go(2000));
        assert!(e1 < 1e-4 && n1 < 2000 && e2 < e1 / 10.0, "{e1} {n1} {e2}");
    }

    #[test]
    fn a_jump_does_not_ring() {
        // 跳びのある初めの形を陰的に: 値は初めの範囲から出ない（クランク・ニコルソンだけだと揺れる）
        let g = Grid { a: -5.0, b: 5.0, n: 400, periodic: false };
        let mut s = spec(2, g, End::Slope);
        s.lin = vec![Lin { eq: 0, of: 0, order: 2, coef: 1.0 }];
        let y = run(&s, &Fake(|_: Fun, _, _, _: &dyn Fn(usize) -> f64| 0.0), vec![g.centers().iter().map(|x| f64::from(*x < 0.0)).collect()], 1, 0.02, None).y;
        assert!(y[0].iter().all(|u| (-1e-3..1.001).contains(u)));
        assert!(y[0].windows(2).all(|w| w[1] <= w[0] + 1e-4));
    }

    #[test]
    fn periodic_sums_are_kept() {
        // u_t = (u²/2 + u_x)_x + u_xxx、周期
        let g = Grid { a: 0.0, b: 2.0 * PI, n: 101, periodic: true };
        let mut s = spec(3, g, End::Slope);
        s.lin = vec![Lin { eq: 0, of: 0, order: 3, coef: 1.0 }];
        s.fluxes = vec![Flux { eq: 0, advective: true, coefs: vec![(0, 1)], column: None }];
        s.speeds = vec![(0, 0)];
        let m = Fake(|f: Fun, _, _, c: &dyn Fn(usize) -> f64| match f {
            Fun::Flux(_) => c(0) * c(0) / 2.0 + c(1),
            Fun::FluxCoef(..) => 1.0,
            Fun::Speed(_) => c(0),
            _ => 0.0,
        });
        let y0: Vec<f64> = g.centers().iter().map(|x| 1.5 + x.sin()).collect();
        let sum = y0.iter().sum::<f64>();
        let y = run(&s, &m, vec![y0], 20, 0.05, None).y;
        assert!((y[0].iter().sum::<f64>() - sum).abs() < 1e-10 * sum && y[0].iter().all(|v| v.is_finite()));
    }

    #[test]
    fn waves_keep_their_size() {
        // i ψ_t = −ψ_xx + x² ψ の |ψ|² の和。V = x² の底の状態 e^(−x²/2) は e^(−it) で回るだけ
        let g = Grid { a: -10.0, b: 10.0, n: 512, periodic: false };
        let mut s = spec(2, g, End::Slope);
        s.lin = vec![Lin { eq: 0, of: 0, order: 2, coef: Cx::new(0.0, 1.0) }];
        s.rest = vec![true];
        s.unitary = true;
        let m = Fake(|f: Fun, _, x: f64, c: &dyn Fn(usize) -> Cx| if f == Fun::Rest(0) { Cx::new(0.0, -x * x) * c(0) } else { Cx::default() });
        let y0: Vec<Cx> = g.centers().iter().map(|x| Cx::real((-x * x / 2.0).exp())).collect();
        let sum = y0.iter().map(|v| v.norm2()).sum::<f64>();
        let y = run(&s, &m, vec![y0.clone()], 100, 0.02, Some(pade())).y;
        assert!((y[0].iter().map(|v| v.norm2()).sum::<f64>() / sum - 1.0).abs() < 1e-7);
        let turned = Cx::new(2f64.cos(), -(2f64.sin()));
        assert!(y[0].iter().zip(&y0).all(|(a, b)| (*a - *b * turned).abs() < 2e-3));
    }

    #[test]
    fn growth_without_end_stops() {
        // u_t = u² は u₀ = 2 なら t = 1/2 で限りなく大きくなる
        let g = Grid { a: 0.0, b: 1.0, n: 16, periodic: false };
        let mut s = spec(0, g, End::Slope);
        s.rest = vec![true];
        let m = Fake(|f: Fun, _, _, c: &dyn Fn(usize) -> f64| if f == Fun::Rest(0) { c(0) * c(0) } else { 0.0 });
        let mut st = State::new(vec![vec![2.0; 16]]);
        let mut solver = Solver::new(&s, &m);
        let mut k = 0;
        let end = loop {
            match solver.advance(&mut st, k as f64 * 0.02, 0.02, 0, None, &|| false) {
                Outcome::Reached => k += 1,
                o => break o,
            }
        };
        let Outcome::Blown(t) = end else { panic!("{end:?}") };
        assert!((t - 0.5).abs() < 1e-4 && k >= 24, "{t}");
    }

    #[test]
    fn stopping_and_going_on_gives_the_same_numbers() {
        let g = Grid { a: -4.0, b: 4.0, n: 100, periodic: false };
        let mut s = spec(2, g, End::Slope);
        s.lin = vec![Lin { eq: 0, of: 0, order: 2, coef: 1.0 }];
        s.rest = vec![true];
        let m = Fake(|f: Fun, _, _, c: &dyn Fn(usize) -> f64| if f == Fun::Rest(0) { c(0) * (1.0 - c(0)) } else { 0.0 });
        let y0: Vec<f64> = g.centers().iter().map(|x| f64::from(x.abs() < 1.0)).collect();
        let whole = run(&s, &m, vec![y0.clone()], 1, 0.5, None);
        let mut st = State::new(vec![y0]);
        let mut calls = 0;
        // 1 歩ごとに止めて、解く道具も作り直す
        while Solver::new(&s, &m).advance(&mut st, 0.0, 0.5, 0, None, &|| true) == Outcome::Paused {
            calls += 1;
        }
        assert!(calls > 3);
        assert_eq!(st.y, whole.y);
    }
}
