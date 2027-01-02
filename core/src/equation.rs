//! 入力された式が「どの種類のグラフか」を判定して、コンパイルする。
//!
//! 座標は x, y, z, w（= w₁）, w₂, w₃, …（4次元目が w、5次元目が w₂）。
//! そのうち3つを画面の横・奥・縦の軸に表示し、残りの座標は値を固定する（断面）。
//! 以下の「表示中の座標」は、画面の軸に割り当てた3つの座標のこと（ふつうは x, y, z）。
//!
//! - `z = f(x, y)` のように、片側が表示中の座標1つだけ          → 陽関数の曲面
//!   （`=` が無ければ「縦の軸の座標 = 式」とみなす）
//! - それ以外の `左辺 = 右辺`                                 → 陰関数 左辺 − 右辺 = 0
//! - `(x(t), y(t), z(t), …)`                                  → 媒介変数表示の曲線
//! - `(x(u,v), y(u,v), z(u,v), …)`                            → 媒介変数表示の曲面
//! - `(x(u,v,t), y(u,v,t), z(u,v,t), …)`                      → 媒介変数表示の立体（媒介変数の直方体の6つの面を描く）
//! - `(x(t₁,…,t₄), y(t₁,…,t₄), …)`（媒介変数が4つ以上）       → 媒介変数表示の多変数の図形
//!   （媒介変数を2つずつ動かした面をたくさん描く。[`crate::mesh::parametric_sheets_nd`]）
//!   （媒介変数は t / u, v / u, v, t / t₁, t₂, t₃, t₄, …。成分が次元より少なければ残りは 0）
//! - `a = 1`（座標以外の名前 = 数）                            → パラメータ（スライダー）の定義
//!
//! 表示していない座標と、パラメータは、式の中では定数として扱う。
//! t, u, v も、組 (…, …) の外ではふつうのパラメータとして使える。
//!
//! **範囲で重ねる**: 表示していない座標やパラメータに範囲を付けると、その範囲で動かしたときに
//! 図形が通る領域を描く（曲面 → 立体、曲線 → 曲面）。
//!
//! **回転**: 中心 c と、座標の組 (i, j) ごとの回転角で回転 R を決め、図形上の点 p を
//! q = R (p − c) + c に動かしてから、断面・射影をとる。式は p = c + Rᵀ (q − c) を代入して q の式にする。

use crate::eval::{Params, Program};
use crate::parser::{parse_system_with, parse_with, BinOp, Expr, ParseError, Rel};
use num_complex::Complex64 as C;

/// 座標空間の設定
#[derive(Debug, Clone)]
pub struct Space {
    /// 次元（3 以上）
    pub dims: usize,
    /// 画面の横・奥・縦の軸に表示する座標の番号（0: x, 1: y, 2: z, 3: w, 4: w₂, …）
    pub axes: [usize; 3],
    /// 各座標の断面の値（表示していない座標だけが使われる）
    pub slice: Vec<f64>,
    /// 各座標の「範囲で重ねる」範囲（表示していない座標だけが使われる。None なら断面）
    pub ranges: Vec<Option<(f64, f64)>>,
    /// パラメータの「範囲で重ねる」範囲
    pub param_ranges: Vec<(String, f64, f64)>,
    /// 範囲を何等分して重ねるか
    pub samples: usize,
    /// 回転角（ラジアン）。座標の組 (0,1), (0,2), …, (0,m−1), (1,2), … の順に mC2 個。
    /// m = max(次元, 5)（次元が5未満でも、w, w₂ を使った5次元の回転ができる）。11 次元からは、使う組だけ（[`crate::many_axes`]）
    pub rotation: Vec<f64>,
    /// 回転の中心（m 個）
    pub center: Vec<f64>,
    /// 陽関数の複素数の色分けで、高さにするもの（|f| なら Abs、Re f なら Re、Im f なら Im。しないなら None）。
    /// 表示していない座標（w など）が絡む回転で陽関数を陰関数として計算し直すとき、f の代わりにこれを使う
    pub complex_height: Option<crate::functions::Func>,
    /// 複素平面の図形（[`complex_plane`]）で、縦の軸を媒介変数にするか（`complex_height` より優先）
    pub lift_param: bool,
    /// 複素数のパラメータ（スライダーを複素平面にしたもの）の名前。これを使った定数の式は複素平面の点になる
    pub complex_params: Vec<String>,
    /// 2D 表示の切り口を描くか。そうなら、縦の座標を使う陽関数（z = f(x, y) など）を回したときは、
    /// 点を計算して回すのではなく、陰関数として計算し直す（式から直接、縦の座標 = 0 の曲線を求める。
    /// 0 に接するだけの所も見つけられ、格子点の誤差でできる余計な線も出ない）
    pub flat_slice: bool,
    /// 2D の切り口の平面の位置 c（縦の座標 = c。文書 10 の SL1）。`flat_slice` のときだけ意味がある（ほかは 0）。
    /// 0 でなければ、関係の行は式の座標をずらしてから「縦 = 0」の道を通す（[`compile_chains`]）
    pub flat_pos: f64,
    /// 座標を複素数にする: 式の x, y, z を x + i w, y + i w₂, z + i w₃ に置き換える（6 次元以上で使う。[`complexify_coords`]）
    pub complex_coords: bool,
    /// 座標系の座標の名前（計画 9 章の S38。例: r, theta, phi）。式の中のこの名前を、表示中の 3 つの座標に置き換える（[`rename_coords`]）。
    /// 同じ名前のパラメータより優先する
    pub coord_names: Option<[String; 3]>,
    /// 座標系の座標面で切る（文書 10 の SL12）: 2D の切り口を、平面「縦 = c」ではなく、座標系の座標面「固定した座標 = c」にする。
    /// 関係の行・3 変数の関数は、元の座標に「座標系の値 → 元の座標」を代入した式にして、平面の上の図形として描く（[`compile_chains`]）
    pub surface: Option<std::rc::Rc<SurfaceMap>>,
    /// 影（通過範囲）を世界の見方で描く: 世界の座標（番号順）を、画面の 3 つの座標と奥行きの座標で表した式（[`Space::shaded`]）
    pub shade: Option<std::rc::Rc<Vec<Expr>>>,
}

/// 座標系の座標面（文書 10 の SL12）。式の変数 x, y, z は、画面の横・奥・縦に置いた座標系の座標の値（縦は固定した座標 = 切り口の位置 c）
#[derive(Debug)]
pub struct SurfaceMap {
    /// 座標系の写像 T の 3 つの成分（表示中の 3 つの座標の式。変数は x, y, z と実数のパラメータ）
    pub exprs: [Expr; 3],
    /// 座標系の座標の名前（座標系の順。名前が無ければ x, y, z）
    pub names: [String; 3],
    /// 画面の横・奥・縦に置く座標の番号（縦が固定した座標）
    pub order: [usize; 3],
    /// 断面の積分（文書 10 の SL13）の読み方: 平面の切り口（縦 = 位置 c に固定）ではなく、横・奥・縦 = 座標系の座標の値の 3 変数の式にする
    /// （[`compile_on_surface`] が代入した式を、回転なしの 3 次元の空間で読む）
    pub volume: bool,
}

impl SurfaceMap {
    /// 画面の横・奥・縦に置いた座標の名前
    pub fn placed_names(&self) -> [String; 3] {
        self.order.map(|k| self.names[k].clone())
    }
}

/// 座標面の断面の、画素ごとの描き方の式（文書 10 の SL12 の道 1。[`crate::gpu2d::scene_mapped`]）。
/// `map` は座標系の写像 T の成分（変数は画面の横・奥・縦の座標の値と、詰め物の変数で `dims` 個。その後がパラメータ）、
/// `eqs`・`cuts` は代入する前の、元の座標 x, y, z, w, …（`dims` 個）の式（その後がパラメータ）。
/// パラメータは全部の式で同じ並び（uniform の `uParam`）
#[derive(Debug, Clone)]
pub struct SurfaceGpu {
    pub map: [Program; 3],
    pub eqs: Vec<Program>,
    pub cuts: Vec<Program>,
    pub strict: Vec<bool>,
    pub params: Vec<String>,
    pub dims: usize,
    /// 値の塗り（3 変数の関数。`eqs` の 1 本が値）
    pub value: bool,
}

/// 4 次元以上の空間から見るときの、世界の座標から画面への変換（計画 ND の 2.3・2.4）。
/// 行の回転をした後の点 r を W (r − o) と回し、奥行き a の 1 つだけで透視する: y = v / (1 − a/D)。直線の像は直線のまま。
/// 視点は o から奥行きの向きに D の所。o を動かすと、視点と投影面が一緒に動く。
/// 5 次元以上では、1 段目を写した後の値をもう一度透視できる（[`World::second`]。倍率は 1/(1 − u/D₁ − w/D₂) で、やはり 1 次式の分母）
#[derive(Debug, Clone, Default)]
pub struct World {
    /// 世界の回転 W（座標の番号の並びの正方行列）
    pub turn: Vec<Vec<f64>>,
    /// 透視の奥行きにする座標の番号（回した後）
    pub depth: usize,
    /// 視点までの距離（0 なら透視なし）
    pub dist: f64,
    /// 世界の座標ごとの範囲（世界と一緒に回る n 次元の箱。無限大なら切らない）。空なら箱なし
    pub range: Vec<(f64, f64)>,
    /// 投影の基準点 o（世界の座標。足りない分は 0）
    pub at: Vec<f64>,
    /// 2 段目の透視: 奥行きにする座標の番号（回した後）と、視点までの距離。1 段だけなら None
    pub second: Option<(usize, f64)>,
}

impl World {
    /// 透視の段（奥行きの座標と距離）を、掛ける順に。透視なしなら空
    pub fn stages(&self) -> Vec<(usize, f64)> {
        let first = Some((self.depth, self.dist)).filter(|s| s.1 > 0.0);
        first.into_iter().chain(self.second.filter(|s| s.1 > 0.0 && s.0 != self.depth)).collect()
    }
}

/// 2 段の透視の、段ごとの「視点の手前」: 0 以上なら手前になる 1 次式 $1 - u/D_1 - \varepsilon$ と、
/// $1 - w'/D_2 \ge \varepsilon$（$w' = w/(1-u/D_1)$）の分母を払った $(1-\varepsilon)(1 - u/D_1) - w/D_2$
fn stage_fronts(u: &crate::mesh::ViewRow, w: &crate::mesh::ViewRow, d: (f64, f64), near: f64) -> [crate::mesh::ViewRow; 2] {
    let mix = |c: f64, a: f64, b: f64| (c + a * u.0 + b * w.0, u.1.iter().zip(&w.1).map(|(x, y)| a * x + b * y).collect());
    [mix(1.0 - near, -1.0 / d.0, 0.0), mix(1.0 - near, -(1.0 - near) / d.0, -1.0 / d.1)]
}

thread_local! {
    static WORLD: std::cell::RefCell<Option<World>> = const { std::cell::RefCell::new(None) };
}

/// 世界の見方を決める（None なら今までの射影）。依頼ごとに必ず呼ぶ
pub fn set_world(w: Option<World>) {
    crate::mesh::take_placed();
    WORLD.with(|c| *c.borrow_mut() = w);
}

/// 決めた世界の見方に、2 段目の透視を足す（世界の見方が無ければ何もしない）
pub fn set_second(depth: usize, dist: f64) {
    WORLD.with(|c| {
        if let Some(w) = c.borrow_mut().as_mut() {
            w.second = Some((depth, dist));
        }
    });
}

impl Space {
    /// ふつうの3次元（x, y, z をそのまま表示）
    pub fn standard() -> Space {
        Space::basic(3, [0, 1, 2], vec![0.0; 3])
    }

    /// 範囲・回転なしの空間
    pub fn basic(dims: usize, axes: [usize; 3], slice: Vec<f64>) -> Space {
        Space {
            dims,
            axes,
            slice,
            ranges: vec![None; dims],
            param_ranges: Vec::new(),
            samples: 24,
            rotation: if dims > crate::many_axes::DENSE { Vec::new() } else { vec![0.0; rot_dims(dims) * (rot_dims(dims) - 1) / 2] },
            center: vec![0.0; rot_dims(dims)],
            complex_height: None,
            lift_param: false,
            complex_params: Vec::new(),
            flat_slice: false,
            flat_pos: 0.0,
            complex_coords: false,
            coord_names: None,
            surface: None,
            shade: None,
        }
    }

    /// 2D の切り口の位置 c で、元の座標 k をずらす量（p_k を p_k + shift[k] に置き換える。文書 10 の 2.7）。
    /// 回転 q = R(p − m) + m で、p = p' + c Rᵀ e_縦 と置くと q(p) = q(p') + c e_縦 なので、
    /// 平面 q_縦 = c の上の図形は、F(p' + c Rᵀ e_縦) の「縦 = 0」の切り口と同じ（横・奥の位置は変わらない）
    pub fn flat_shift(&self) -> Vec<f64> {
        let c = self.flat_pos;
        match self.rotation_matrix() {
            None => (0..self.dims).map(|k| if k == self.axes[2] { c } else { 0.0 }).collect(),
            Some(m) => (0..rot_dims(self.dims)).map(|k| c * m[self.axes[2]][k]).collect(),
        }
    }

    /// 媒介変数表示の点 p（次元の数の成分）を、画面の横・奥・縦の座標に移す1次式。
    /// 回転していれば q_a = c_a + Σ_k R[a][k] (p_k − c_k)（次元より先の成分は 0）、していなければ q_a = p_a
    pub fn view_rows(&self) -> [crate::mesh::ViewRow; 3] {
        let m = self.rotation_matrix();
        self.axes.map(|a| self.view_row(a, &m))
    }

    /// 点 p（足りない成分は 0）を、画面の横・奥・縦の座標に移す（[`Space::view_rows`] の 1 次式の値。係数 0 の成分は、∞ でも掛けない）。
    /// 回転していなければ、行を作らずに成分を取る（1 点ごとに呼ぶ所が多く、行の配列を作るほうが重かった）
    pub(crate) fn place(&self, p: &[f64]) -> [f64; 3] {
        if self.is_unturned() {
            // 0 + (0 + … + p_a + … + 0) と同じビット（−0 は +0 になる）
            return self.axes.map(|a| if a < self.dims { 0.0 + p.get(a).copied().unwrap_or(0.0) } else { 0.0 });
        }
        self.view_rows().map(|(c, k)| c + k.iter().zip(p).map(|(k, v)| if *k == 0.0 { 0.0 } else { k * v }).sum::<f64>())
    }

    /// 断面（文書 16 の AC4）の隠れた座標: 次元 4 なら、表示していない 1 つの座標の番号と、回した後のその座標 q_w の 1 次式
    /// （[`Space::view_rows`] と同じ式）。ほかの次元では None
    pub(crate) fn hidden_row(&self) -> Option<(usize, crate::mesh::ViewRow)> {
        if self.dims != 4 {
            return None;
        }
        let h = (0..4).find(|k| !self.axes.contains(k))?;
        Some((h, self.view_row(h, &self.rotation_matrix())))
    }

    /// 回転後の座標 q_a を、点 p の1次式で表したもの（次元より先の成分 p は 0）
    pub(crate) fn view_row(&self, a: usize, m: &Option<Vec<Vec<f64>>>) -> crate::mesh::ViewRow {
        let n = self.dims;
        let rn = rot_dims(n);
        let c: Vec<f64> = (0..rn).map(|j| self.center.get(j).copied().unwrap_or(0.0)).collect();
        match m {
            None => (0.0, (0..n).map(|k| (k == a) as u8 as f64).collect()),
            Some(m) => {
                let c0 = c[a] - (0..rn).map(|k| m[a][k] * c[k]).sum::<f64>();
                (c0, (0..n).map(|k| m[a][k]).collect())
            }
        }
    }

    /// 射影の設定。`dist` は4次元の遠近法の視点までの距離（0 なら遠近法なし＝平行な射影）。
    /// 遠近法では、表示していない各座標 h の方向に、中心から距離 dist の所に視点を置き、
    /// 点を D / (D − (q_h − c_h)) 倍に縮める（視点から遠い＝奥にある点ほど小さく描く）
    pub fn view(&self, dist: f64) -> crate::mesh::View {
        if let Some(v) = WORLD.with(|w| w.borrow().as_ref().map(|w| self.world_view(w))) {
            return v;
        }
        let m = self.rotation_matrix();
        let rn = rot_dims(self.dims);
        let center = |k: usize| self.center.get(k).copied().unwrap_or(0.0);
        let hidden = if dist > 0.0 {
            (0..rn).filter(|k| !self.axes.contains(k)).map(|k| (self.view_row(k, &m), center(k))).collect()
        } else {
            Vec::new()
        };
        crate::mesh::View {
            rows: self.axes.map(|a| self.view_row(a, &m)),
            center: self.axes.map(center),
            hidden,
            dist,
            region: crate::clip_region::placed(|k| self.view_row(k, &m), rn, self.dims),
            ..Default::default()
        }
    }

    /// 見る向き（行の回転と、世界の回転）の行列。平行移動・透視は入れない。軸が多くて全部の行の無い世界（[`crate::many_axes`]）では None
    pub(crate) fn turn(&self) -> Option<Vec<Vec<f64>>> {
        if self.dims > crate::many_axes::DENSE {
            return None;
        }
        let m = self.rotation_matrix();
        let own: Vec<Vec<f64>> = (0..self.dims).map(|k| self.view_row(k, &m).1).collect();
        let world = WORLD.with(|w| w.borrow().as_ref().map(|w| w.turn.clone()));
        let Some(w) = world else { return Some(own) };
        Some((0..self.dims).map(|a| (0..self.dims).map(|j| (0..self.dims).map(|k| w.get(a).and_then(|r| r.get(k)).copied().unwrap_or(f64::from(u8::from(a == k))) * own[k][j]).sum()).collect()).collect())
    }

    /// [`World`] から見る射影: 行の回転 → 世界の回転 → 透視（中心は原点）。2 段の透視も、奥行き $u + (D_1/D_2)w$・距離 $D_1$ の 1 つの分母になる
    fn world_view(&self, w: &World) -> crate::mesh::View {
        if self.dims > crate::many_axes::DENSE {
            return crate::many_axes::world_view(self, w);
        }
        let m = self.rotation_matrix();
        let own: Vec<_> = (0..rot_dims(self.dims)).map(|k| self.view_row(k, &m)).collect();
        let mix = |c: &dyn Fn(usize) -> f64| {
            own.iter().enumerate().fold((0.0, vec![0.0; self.dims]), |(s, mut v), (k, (c0, cs))| {
                let a = c(k);
                v.iter_mut().zip(cs).for_each(|(v, x)| *v += a * x);
                (s + a * c0, v)
            })
        };
        let turned = |a: usize| {
            let c = |k: usize| w.turn.get(a).and_then(|r| r.get(k)).copied().unwrap_or((a == k) as u8 as f64);
            let (c0, cs) = mix(&c);
            (c0 - w.at.iter().enumerate().map(|(k, o)| c(k) * o).sum::<f64>(), cs)
        };
        let mut clip: Vec<_> = (0..own.len())
            .filter_map(|k| w.range.get(k).filter(|(a, b)| a.is_finite() || b.is_finite()).map(|&(a, b)| (own[k].clone(), a, b)))
            .collect();
        let mut near = Vec::new();
        let eye = match w.stages()[..] {
            [] => None,
            [(k, d)] => Some((turned(k), d)),
            [(j, a), (k, b), ..] => {
                let (u, v) = (turned(j), turned(k));
                near.extend(stage_fronts(&u, &v, (a, b), crate::mesh::NEAR));
                clip.extend(stage_fronts(&u, &v, (a, b), 1.0001 * crate::mesh::NEAR).map(|r| (r, 0.0, f64::INFINITY)));
                Some(((u.0 + a / b * v.0, u.1.iter().zip(&v.1).map(|(x, y)| x + a / b * y).collect()), a))
            }
        };
        if let Some((depth, dist)) = &eye {
            // 視点の手前（分母が NEAR より小さい所）も、線や面の途中で切る
            clip.push((depth.clone(), f64::NEG_INFINITY, dist * (1.0 - 1.0001 * crate::mesh::NEAR)));
        }
        let dist = eye.as_ref().map_or(0.0, |e| e.1);
        crate::mesh::View {
            rows: self.axes.map(turned),
            center: [0.0; 3],
            hidden: eye.into_iter().map(|e| (e.0, 0.0)).collect(),
            dist,
            clip,
            near,
            own: Some(self.axes.map(|a| own[a].clone())),
            region: crate::clip_region::placed(|k| own[k].clone(), own.len(), self.dims),
        }
    }

    /// 世界の見方（[`World`]）で見た影を描くための空間。世界の見方が無い・形が合わないなら None。
    /// `range_of` は隠れた座標（回した後の、奥行きとそのほか）ごとの動かす範囲（端は ±∞ でもよい。1 点なら断面の値）
    ///
    /// 画面の点 y と奥行き a に写る世界の点は $r = o + W^{\mathsf T}(y(1 - a/D),\ a,\ \text{残りは断面の値})$ の 1 つだけなので、
    /// F にこれを代入して a を [lo, hi] で動かせば、影（$\exists a$）が透視・回転ごと正確に決まる
    /// （F が 2 次式なら a についても 2 次のまま）。a は視点の手前（a < D）まで。
    /// 2 段の透視なら $1 - a/D$ が $1 - a/D_1 - c/D_2$ になる（c は 2 段目の奥行き。断面の値か、動かす範囲の中）
    pub fn shaded(&self, range_of: &dyn Fn(usize) -> (f64, f64)) -> Option<Space> {
        let w = WORLD.with(|w| w.borrow().clone())?;
        let n = rot_dims(self.dims);
        // 足りない行・列は単位行列（[`Space::world_view`] と同じ）
        let turn = |j: usize, k: usize| w.turn.get(j).and_then(|r| r.get(k)).copied().unwrap_or((j == k) as u8 as f64);
        if self.dims < 4 || self.dims > crate::many_axes::DENSE || w.depth >= self.dims || self.axes.contains(&w.depth) {
            return None;
        }
        let (lo, hi) = range_of(w.depth);
        /// 視点の手前の端（距離に対する割合）
        const KEEP: f64 = 0.95;
        let mut hi = if w.dist > 0.0 { hi.min(w.dist * KEEP) } else { hi };
        let at = |k: usize| w.at.get(k).copied().unwrap_or(0.0);
        let moves = |j: usize| j < self.dims && !self.axes.contains(&j) && j != w.depth && range_of(j).0 < range_of(j).1;
        let bin = |op, a: Expr, b: Expr| Expr::Bin(op, Box::new(a), Box::new(b));
        let deep = || Expr::Var(coord_name(w.depth));
        // 画面に出していない座標（1 段目の奥行きのほか）の値
        let rest = |j: usize| if moves(j) { Expr::Var(coord_name(j)) } else { Expr::Num(self.slice.get(j).copied().unwrap_or(0.0) - at(j)) };
        // 1 − a/D
        let mut shrink = (w.dist > 0.0).then(|| bin(BinOp::Sub, Expr::Num(1.0), bin(BinOp::Div, deep(), Expr::Num(w.dist))));
        // 2 段目の奥行きの座標・その値・動かす範囲の上の端
        let mut second: Option<(usize, Expr, f64)> = None;
        if let Some((k, d)) = w.second.filter(|s| s.1 > 0.0 && s.0 != w.depth && !self.axes.contains(&s.0)) {
            let fixed = self.slice.get(k).copied().unwrap_or(0.0) - at(k);
            let (low, high) = if moves(k) { range_of(k) } else { (fixed, fixed) };
            // 段ごとと全体の分母が正の所: c ≤ D₂(0.95 − a/D₁) と c ≤ 0.95 D₂(1 − a/D₁)。a が大きいほど狭い
            let cap = |a: f64| {
                let t = if w.dist > 0.0 { a / w.dist } else { 0.0 };
                d * (KEEP - t).min(KEEP * (1.0 - t))
            };
            if low > cap(lo) {
                return None;
            }
            if w.dist > 0.0 && low.is_finite() {
                hi = hi.min(w.dist * (KEEP - low / d)).min(w.dist * (1.0 - low / (KEEP * d)));
            }
            let mut value = rest(k);
            if moves(k) && w.dist > 0.0 && high > cap(hi) {
                // 視点の後ろに回る組は、手前の端の値に寄せる（手前の組の値は変わらない）
                for slope in [1.0, KEEP] {
                    let t = bin(BinOp::Div, deep(), Expr::Num(w.dist / slope));
                    value = Expr::Call(crate::functions::Func::Min, vec![value, bin(BinOp::Mul, Expr::Num(d), bin(BinOp::Sub, Expr::Num(KEEP), t))]);
                }
            }
            shrink = Some(bin(BinOp::Sub, shrink.unwrap_or(Expr::Num(1.0)), bin(BinOp::Div, value.clone(), Expr::Num(d))));
            second = Some((k, value, high.min(cap(lo))));
        }
        if !(lo < hi) {
            return None;
        }
        let turned: Vec<Expr> = (0..n)
            .map(|j| {
                let v = Expr::Var(coord_name(j));
                match (j == w.depth, self.axes.contains(&j)) {
                    (true, _) => v,
                    (_, true) => match &shrink {
                        Some(s) => bin(BinOp::Mul, v, s.clone()),
                        None => v,
                    },
                    _ => second.as_ref().filter(|s| s.0 == j).map_or_else(|| rest(j), |s| s.1.clone()),
                }
            })
            .collect();
        let back = (0..n).map(|k| linear(at(k), (0..n).map(|j| (turn(j, k), turned[j].clone())).collect())).collect();
        let mut out = Space { shade: Some(std::rc::Rc::new(back)), ..self.clone() };
        out.ranges.iter_mut().for_each(|r| *r = None);
        (0..self.dims).filter(|&j| moves(j)).for_each(|j| {
            let (a, b) = range_of(j);
            out.ranges[j] = Some((a, second.as_ref().filter(|s| s.0 == j).map_or(b, |s| s.2)));
        });
        out.ranges[w.depth] = Some((lo, hi));
        Some(out)
    }

    /// 回転が「表示中の座標どうし」と「式が使っていない、表示していない座標どうし」だけか。
    /// そうなら、表示中の3つの座標の空間は回転で自分自身に移るので、図形をそのまま回して描ける。
    /// `used` は式が使っている名前。
    pub fn rotation_keeps_shown(&self, used: &[String]) -> bool {
        if self.shade.is_some() {
            return false;
        }
        crate::many_axes::turns(self).into_iter().all(|(i, j, _)| {
            let (si, sj) = (self.axes.contains(&i), self.axes.contains(&j));
            let unused = |c: usize| !used.contains(&coord_name(c));
            si && sj || !si && !sj && unused(i) && unused(j)
        })
    }

    /// 範囲で重ねる名前と範囲（表示していない座標とパラメータ）
    pub(crate) fn ranged(&self) -> Vec<(String, f64, f64)> {
        let mut out: Vec<(String, f64, f64)> = (0..self.dims)
            .filter(|k| !self.axes.contains(k))
            .filter_map(|k| self.ranges.get(k).copied().flatten().map(|(a, b)| (coord_name(k), a, b)))
            .collect();
        out.extend(self.param_ranges.iter().cloned());
        out
    }

    /// 回転していないか（[`Space::rotation_matrix`] が None）
    fn is_unturned(&self) -> bool {
        self.shade.is_none() && self.rotation.iter().all(|&a| a == 0.0)
    }

    /// 回転していれば、回転行列 R（n × n）。回転していなければ None
    pub fn rotation_matrix(&self) -> Option<Vec<Vec<f64>>> {
        if self.is_unturned() {
            return None;
        }
        let n = rot_dims(self.dims);
        let mut m: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| (i == j) as u8 as f64).collect()).collect();
        for (i, j, a) in crate::many_axes::turns(self) {
            // 組 (i, j) の平面での回転を、これまでの回転の後にかける
            let (c, s) = (a.cos(), a.sin());
            let [ri, rj] = m.get_disjoint_mut([i, j]).expect("回転の組は別々の座標");
            for (x, y) in ri.iter_mut().zip(rj) {
                let (pi, pj) = (*x, *y);
                *x = c * pi - s * pj;
                *y = s * pi + c * pj;
            }
        }
        Some(m)
    }

    /// 表示中の座標 q（3 つ）から元の座標 P（`dims` 個）への 1 次式 P = A q + b（GPU の光線の描き方。[`GpuImplicit`]）。
    /// [`rotate_coords`] と同じ置き換え P_k = c_k − Σ_j m[j][k] c_j + Σ_j m[j][k] Q_j で、Q_j は表示中の座標なら q、
    /// 表示していない座標なら断面の値（次元より先の、回転のときだけ使う座標は 0）。戻り値は k ごとに [A_k0, A_k1, A_k2, b_k]
    pub fn gpu_affine(&self) -> Vec<f64> {
        let n = self.dims;
        let rn = rot_dims(n);
        let m = self.rotation_matrix().unwrap_or_else(|| (0..rn).map(|i| (0..rn).map(|j| (i == j) as u8 as f64).collect()).collect());
        let c: Vec<f64> = (0..rn).map(|j| self.center.get(j).copied().unwrap_or(0.0)).collect();
        let sigma = |j: usize| if j < n { self.slice.get(j).copied().unwrap_or(0.0) } else { 0.0 };
        let mut out = Vec::with_capacity(4 * n);
        for k in 0..n {
            let mut b = c[k] - (0..rn).map(|j| m[j][k] * c[j]).sum::<f64>();
            for j in 0..rn {
                if !self.axes.contains(&j) {
                    b += m[j][k] * sigma(j);
                }
            }
            out.extend(self.axes.map(|a| m[a][k]));
            out.push(b);
        }
        out
    }

    /// 表示していない座標の速い道（文書 10 の SL5 の 5）: [`gpu_affine`](Space::gpu_affine) の定数項 b_k のうち、
    /// 表示していない座標 j（次元の中で、範囲で重ねていないもの）の断面の値 σ_j が効く分 m[j][k] σ_j の係数。
    /// 座標ごとに [j, σ_j, m_j0, …, m_j(n−1)]（n は次元。n + 2 個ずつ）。断面の値を σ′_j にしたときの定数項は
    /// b_k + Σ_j (σ′_j − σ_j) m_jk なので、画面は GLSL も 1 次式も頼み直さずに uniform の uPb だけを直せる
    pub fn gpu_hidden(&self) -> Vec<f64> {
        let n = self.dims;
        let rn = rot_dims(n);
        let m = self.rotation_matrix().unwrap_or_else(|| (0..rn).map(|i| (0..rn).map(|j| (i == j) as u8 as f64).collect()).collect());
        let mut out = Vec::new();
        for j in 0..n {
            if self.axes.contains(&j) || self.ranges.get(j).copied().flatten().is_some() {
                continue;
            }
            out.push(j as f64);
            out.push(self.slice.get(j).copied().unwrap_or(0.0));
            out.extend((0..n).map(|k| m[j][k]));
        }
        out
    }

    /// 表示中の座標の名前（横・奥・縦の順）
    pub(crate) fn shown(&self) -> [String; 3] {
        self.axes.map(coord_name)
    }

    /// 表示していない座標を、断面の値の定数としてパラメータに足す（範囲で重ねるものは除く）。
    /// 次元より先の、回転のときだけ使う座標（3次元のときの w, w₂ など）の値は 0
    pub(crate) fn with_hidden(&self, params: &Params) -> Params {
        let mut ps = params.clone();
        for k in self.dims..rot_dims(self.dims) {
            ps.insert(coord_name(k), C::new(0.0, 0.0));
        }
        for k in 0..self.dims {
            if !self.axes.contains(&k) && self.ranges.get(k).copied().flatten().is_none() {
                ps.insert(coord_name(k), C::new(self.slice.get(k).copied().unwrap_or(0.0), 0.0));
            }
        }
        for (n, _, _) in &self.param_ranges {
            ps.remove(n);
        }
        ps
    }
}

/// 回転に使う次元（次元が5未満でも、5次元の回転ができるようにする）
pub fn rot_dims(dims: usize) -> usize {
    dims.max(5)
}

/// k 番目の座標の名前（0: x, 1: y, 2: z, 3: w, 4: w2, 5: w3, …）
pub fn coord_name(k: usize) -> String {
    match k {
        0 => "x".into(),
        1 => "y".into(),
        2 => "z".into(),
        3 => "w".into(),
        _ => format!("w{}", k - 2),
    }
}

/// 座標の名前 → 番号（座標でなければ None）。w1 は w と同じ
pub fn coord_index(name: &str) -> Option<usize> {
    match name {
        "x" => Some(0),
        "y" => Some(1),
        "z" => Some(2),
        "w" | "w1" => Some(3),
        _ => name.strip_prefix('w')?.parse::<usize>().ok().filter(|&n| n >= 2).map(|n| n + 2),
    }
}

/// 媒介変数（と、範囲で重ねるパラメータ）の数の上限
pub const MAX_PARAM_VARS: usize = 8;

/// 媒介変数として使える名前か（t, u, v, t1, t2, …）
pub(crate) fn is_param_var(name: &str) -> bool {
    matches!(name, "t" | "u" | "v")
        || name.strip_prefix('t').is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
}

/// 範囲で重ねた立体の、動かす文字を消去した $[\min_a F, -\max_a F]$（変数は表示中の 3 つの座標。[`sweep_bounds`]）。
/// 両方が 0 以下の所が通過領域
#[derive(Debug, Clone)]
pub struct SweepBounds {
    pub progs: [Program; 2],
    /// 等分した点での近似なら、式の説明に足す注意（正確なら None）
    pub note: Option<String>,
}

/// コンパイル済みのグラフ
pub enum Plot {
    /// 陽関数。表示中の `axis` 番目の座標（0: 横, 1: 奥, 2: 縦）が、残り2つの関数になっている。
    /// `prog` の変数は、残り2つの表示中の座標（軸の順）。
    /// `rotated` が true なら、表示中の座標どうしの回転だけをしているので、
    /// 媒介変数表示 (u, v, f(u, v)) と同じように点を計算してから回転・射影する（[`Space::view_rows`]）。
    Explicit { axis: usize, names: [String; 3], prog: Program, expr: Box<Expr>, rotated: bool },
    /// 陰関数 F = 0。`prog` の変数は表示中の3つの座標。
    /// `from` は、陽関数（z = f(x, y) など）を回して陰関数として計算し直したときの、元の陽関数の形
    /// `local` は、回転が表示中の座標どうしだけのときの、回す前の F（変数は表示中の 3 つの座標）。
    /// これでメッシュを作って回せば、角度が変わっても計算し直さずに済む（lib.rs の build）
    /// `gpu` は、GPU の光線の描き方（計画 12 章の G5・G7）に渡す F（[`GpuImplicit`]）
    Implicit {
        prog: Program, from: Option<String>, local: Option<Program>, gpu: Option<Box<GpuImplicit>>,
        /// 回転した 2D 断面の白丸を、断面に切る前の陽関数から求める。
        slice_source: Option<Box<Plot>>,
        /// F = 左辺 − 右辺 の両辺（回転は代入済み。変数は表示中の座標）。f64 で恒等式に見えた式を高い精度で確かめ直すのに使う（文書 21 の RD9）
        sides: Option<Box<[Expr; 2]>>,
    },
    /// 表示していない座標が絡む回転をした陽関数を、傾いた直交座標系 (u, v, t) の陽関数 t = g(u, v) として描くもの（[`tilted`]）。
    /// 表示中の点は q = u e₁ + v e₂ + t e₃（`frame` = [e₁, e₂, e₃]。正規直交・右手系）。
    /// `prog` の変数は (u, v)（利用者が打てない名前 [`TILT_U`]・[`TILT_V`]）。
    /// `color` は複素数の色分け用の f（色分けしないなら None）。
    /// `grid` は格子線用の 2 つの 1 次式 c₀ + c_u u + c_v v（f が使う座標がちょうど 2 つなら、その元の座標の値。None なら (u, v)）。
    /// `label` は元の陽関数の説明（z = f(x, y) など）
    Tilted { prog: Program, color: Option<Program>, frame: [[f64; 3]; 3], grid: Option<[[f64; 3]; 2]>, label: String },
    /// 3 変数の関数（スカラー場。文書 10 の SL3・D4）: `=` の無い、表示中の 3 つの座標を全部使う式（密度 1 − (x² + y² + z²)/4 など）。
    /// 3D では格子の値（伝達関数。見せ方 3 と同じ絵）、2D では断面（縦の座標 = 位置 c）の上の値の色で描く。
    /// `prog` の変数は表示中の 3 つの座標（回転は代入済み）。`expr` は回す前の元の式。
    /// `gpu` は、画素ごとに値を塗るための、回転・断面を入れる前の元の座標の式（[`GpuImplicit`] と同じ形。SL4 で使う）
    Scalar { prog: Program, expr: Box<Expr>, gpu: Option<Box<GpuImplicit>> },
    /// 範囲で重ねた立体。`prog` の変数は表示中の3つの座標と、範囲で動かす名前（`ranges` の順）。
    /// `exact` は、∃a ∈ [a₀, a₁] の中身が x, y の多項式の族の等式 1 本のときの、正確な判定（文書 6 の L6。2D で使う）
    /// `bounds` は、動かす文字が 1 つのときの、それを消去した [min F, −max F]（[`SweepBounds`]）。内壁と外壁を別々に描く。
    Solid {
        prog: Program,
        ranges: Vec<(f64, f64)>,
        names: Vec<String>,
        bounds: Option<Box<SweepBounds>>,
        exact: Option<Box<crate::eliminate::envelope::Sweep>>,
        /// `prog` が、実の等式 2 本 $u=v=0$ をまとめた $u+iv$ のとき、面を切り取る条件 $g\le0$（無ければ空の並び。変数は `prog` と同じ）
        pair: Option<Vec<Program>>,
    },
    /// 媒介変数表示の曲線。`sets` の1つ1つが1本の曲線で、すべての座標の成分（次元の数）の式。
    /// 変数は `vars`（1つ）。リスト [a, b] を使うと、組み合わせの数だけ曲線ができる。
    /// 回転・射影は、点を計算した後で [`Space::view`] を使って行う（式を計算し直さなくてよい）。
    Curve { sets: Vec<Vec<Program>>, vars: Vec<String> },
    /// 媒介変数表示の曲面。`sets` の1つ1つが1枚の曲面。変数は `vars`（2つ）。
    Surface { sets: Vec<Vec<Program>>, vars: Vec<String> },
    /// 媒介変数表示の立体。`sets` の1つ1つが1つの立体。変数は `vars`（3つ）。
    /// 媒介変数の範囲の直方体を写した形として、直方体の6つの面の像を描く
    Volume { sets: Vec<Vec<Program>>, vars: Vec<String> },
    /// 媒介変数が4つ以上の媒介変数表示。変数は `vars`（4つ以上）。
    /// 媒介変数を2つずつ動かした面（残りは固定）をたくさん描いて表す
    Sheets { sets: Vec<Vec<Program>>, vars: Vec<String> },
    /// ベクトル場（計画 M8）。`progs` は 3 つの成分（変数は表示中の 3 つの座標。回転していれば、回した後の座標の式）。
    /// `rot` は、場の向きに掛ける行列（表示中の座標どうしの回転）
    /// `flat` は 2D の流れの絵（LIC 以外。FTLE）用: 横・縦の成分を、変数 x, y（z は 0）で読む式。回転した場は空
    /// `progs` は表示中の座標（横・奥・縦）の順の 3 成分。`vertical` は、成分が 3 つか、どれかの成分が縦の座標を使うか
    /// （2D の切り口で、矢印が断面の位置によるか。文書 10 の SL8）
    Field { progs: Vec<Program>, rot: Option<[[f64; 3]; 3]>, flat: Vec<Program>, vertical: bool },
    /// 原点からのベクトルの矢印（行列の列ベクトル・ベクトルの定義。計画 M7・M8）
    Arrows { vectors: Vec<[f64; 3]> },
    /// 境界・縁の上の積分の向きの矢印（`@orient(…)(…)` の行。文書 11 の BD7）。点は値の計算と同じもの（選ぶのは描くとき）
    Oriented { samples: Vec<crate::expand::Oriented> },
    /// 点（数列の点 (n, aₙ)。`line` なら順に線で結ぶ: 複素数の数列の軌道）。表示中の座標の空間の点
    Points { points: Vec<[f64; 3]>, line: bool, sequence: Option<SequencePoints> },
    /// 極限だけの行。数値判定と、横を入力・縦を値とする関数のグラフ。
    Limit { graph: crate::limit::Graph, report: crate::limit::Report },
    /// 多変数の極限だけの行（文書 2 の X0）。経路ごとの判定と、図（3D は元の関数の曲面と経路の線、2D は経路の線）
    MultiLimit(Box<crate::multilimit::MultiLimit>),
    /// 中身がベクトルの極限だけの行（文書 2 の X6）。成分ごとの判定と、1 変数なら曲線 $t \mapsto \mathbf F(t)$ と極限の点
    VectorLimit(Box<crate::vectorlimit::VectorLimit>),
    /// 3D のフラクタル `@menger(n)`・`@mandelbulb(p, N)`（文書 3 の I3）。GPU の距離の見積もりの光線で描く。
    /// メッシュはメンガーのスポンジの浅い深さだけ（[`crate::fractal3d::MESH_TRIANGLES`]。GPU が使えないときの面）
    Distance(Box<crate::fractal3d::Distance>),
    /// → の左が式の極限だけの行（文書 2 の X5）。行き先ごとの判定と、図（1 変数は元の関数の点線と行き先の白丸、2 変数の 3D は中身の曲面）
    PreimageLimit(Box<crate::preimage::PreimageLimit>),
    /// 常微分方程式（計画 M9）。状態 $\mathbf y$ の右辺 `rhs`（変数は状態の名前と独立変数）、初期値の組（組み合わせの数だけ解く）
    Ode(Box<Ode>),
    /// パラメータの定義 `name = value`。`uses` は右辺で使われたほかのパラメータ。
    Param { name: String, value: C, uses: Vec<String> },
    /// リストを含む陽関数・陰関数（例: `z = [1, 2, 3] x`）。リストの要素ごとの図形（組み合わせの数だけ）
    Multi(Vec<Plot>),
    /// 条件を満たす入力点に式を適用した像集合。
    SetImage(Box<crate::set_image::Image>),
    /// 極小曲面（ワイエルシュトラス・エンネパーの表現。文書 4 の J0）。媒介変数 u, v の格子の上で積分して点にする
    Weierstrass(Box<crate::weierstrass::Weierstrass>),
    /// 管 `@tube(γ, r)`・絡み数 `@lk(γ₁, γ₂)` の行（文書 1 の U3。[`crate::tube`]）。点は作るとき（lib.rs の build）に t の範囲で計算する
    Knot(Box<crate::tube::Knot>),
    /// 等角写像の行 `z ↦ f(z)`（文書 4 の C0）。方眼の線の元の位置と移した先を返し、画面が移行の値で混ぜる
    Conformal(Box<crate::conformal::Conformal>),
    /// 線形写像の行 `x ↦ A x`（文書 14 の LX1）。図形は部品（格子・単位正方形・単位円・基底）で、画面が鍵の行列 $K(s)$ を掛けて動かす。
    /// `step` は格子の間隔（[`set_linear_style`]）
    Linear { map: Box<crate::linear_map::LinearMap>, step: f64 },
    /// 周転円 `@epicycles(γ, N, τ)`（文書 4 の E1）。`curve` は $t \in [0, \tau]$ の曲線、`extra` は全体の曲線・円・腕・ペン先（NaN で区切る。薄い色で描く）
    Epicycles { curve: Vec<f32>, extra: Vec<f32>, label: String },
    /// 分野ごとの見方の機能が描いた絵（文書 25。[`crate::views`]）。形は `lib.rs` がそのまま画面へ渡す
    Scene(Box<crate::scene::Scene>),
    /// 複素平面の図形（[`complex_plane`]）。中身は媒介変数表示 (Re f, Im f, 縦の値) で、`label` は画面に出す説明
    ComplexPlane { inner: Box<Plot>, label: String },
    /// 軌跡の行 `@locus(M, t)`（文書 6 の L2。[`crate::locus`]）: 曲線・今の点・作図の線。直線の族の包絡線 `@envelope(F, a)` も（L6）
    Locus(Box<crate::locus::Locus>),
    /// 直線でない族の包絡線 `@envelope(F, a)`（文書 6 の L6）: 媒介変数を消した多項式の陰関数 `inner` と、その方程式
    Envelope { inner: Box<Plot>, label: String, equation: crate::eliminate::Equation },
    /// 連立方程式・不等式（[`system`]）: 等式 F_i = 0 と不等式 G_j ≤ 0 を全部満たす所。
    /// 3 次元では、等式の数 m が 0 なら領域、1 なら曲面、2 なら曲線、3 なら点
    System {
        /// 等式が 1 本のとき: その行を今までの道でコンパイルしたもの（陽関数・回した陽関数・陰関数）
        base: Option<Box<Plot>>,
        /// 等式 F_i = 0（変数は表示中の 3 つの座標）
        eqs: Vec<Program>,
        /// 不等式 G_j ≤ 0（変数は表示中の 3 つの座標）
        cuts: Vec<Program>,
        /// 不等式ごとに、厳密（`<`・`>`）か
        strict: Vec<bool>,
        /// 不等式ごとの、境目の面 G_j = 0 を座標の 1 つについて解いた陽関数（軸, 式）の並び（解けなければ空。`solve.rs`）。
        /// 解けた面は、陰関数（格子）ではなく陽関数の道で細かく作る（[`crate::system::region_faces`]）
        faces: Vec<Vec<(usize, Program)>>,
        /// 等式が多項式で、解が有限個のときの、グレブナー基底で求めた解（`groebner.rs`）。
        /// [0] は 3 本の等式の 3D の点、[1] は 2 本の等式の 2D 表示の点（縦の座標を 0 にしたもの）。
        /// 符号が変わらない解（接するだけの交点）も入る。解けなければ None
        exact: [Option<Vec<[f64; 3]>>; 2],
        /// GPU の画素ごとの描き方（2D）に渡す、回転・断面を入れる前の元の座標の式（[`GpuSystem`]）
        gpu: Option<Box<GpuSystem>>,
        /// 不等式だけの領域か、不等式で切った陰関数の面で、回転が表示中の座標どうしだけなら、回す前の形（[`LocalRegion`]）。
        /// 回転の再生・ドラッグ中は、これで作った面を回すだけで描く（陰関数の `local` と同じ）
        local: Option<Box<LocalRegion>>,
        /// 論理式・集合の書き方から作った 2D の領域の所属の式（文書 11 の BD2。線の種類はこれで決める。
        /// 原子の変数は `cuts` と同じ表示中の 3 つの座標）。無ければ `lib.rs` が `cuts`・`strict` から作る
        scene: Option<Box<crate::boundary::SetScene>>,
        /// 等式が 2 本で、片方が「座標 = その座標を使わない式」なら、もう片方へ代入した平面の陰関数（文書 22 の RC5。
        /// [`crate::system::Substituted`]）。3D の交わる線が描けない・短いときだけ使う
        subst: Option<Box<crate::system::Substituted>>,
    },
}

/// 回す前の座標の不等式の領域（[`Plot::System`] の `local`）。`cuts`・`faces` は回す前の座標の式、
/// `max` は max G_j（領域が ≤ 0。切り口のふたに使う）
pub struct LocalRegion {
    pub cuts: Vec<Program>,
    pub faces: Vec<Vec<(usize, Program)>>,
    pub max: Program,
    /// 不等式で切る陰関数の面 F = 0 の、回す前の F（不等式だけの領域なら None）
    pub surface: Option<Program>,
}

/// GPU の画素ごとの描き方に渡す連立方程式・不等式（[`GpuImplicit`] と同じ形。等式・不等式で変数の並びをそろえる）。
/// 変数は元の座標 x, y, z, w, …（`dims` 個）の後に、どれかの式が使うスライダーの実数のパラメータ（`params` の順）
#[derive(Debug, Clone)]
pub struct GpuSystem {
    /// 等式 F_i = 0 と不等式 G_j ≤ 0（[`Plot::System`] の `eqs`・`cuts` と同じ順）
    pub eqs: Vec<Program>,
    pub cuts: Vec<Program>,
    pub params: Vec<String>,
    pub dims: usize,
}

/// GPU の光線の描き方に渡す陰関数の F（計画 12 章の G7）。回転も断面も入れる前の、元の座標の式で、
/// 変数は元の座標 x, y, z, w, …（`dims` 個。表示していない座標も変数）の後に、スライダーの実数のパラメータ（`params` の順）。
/// 表示中の座標 q から元の座標 P への 1 次式 P = A q + b（回転・中心・断面の値で決まる。[`Space::gpu_affine`]）と
/// パラメータの値を uniform にして、回転（表示していない座標が絡むものも）・断面・スライダーを動かしても GLSL を作り直さない
#[derive(Debug, Clone)]
pub struct GpuImplicit {
    pub prog: Program,
    pub params: Vec<String>,
    pub dims: usize,
}

impl Plot {
    /// 画面に出す説明
    pub fn kind_label(&self) -> String {
        match self {
            Plot::Explicit { axis, names, .. } => {
                let (a, b) = others(*axis);
                format!("{} = f({}, {})", names[*axis], names[a], names[b])
            }
            Plot::Implicit { from: Some(f), .. } => format!("陰関数（{f} を回したもの）"),
            Plot::Implicit { .. } => "陰関数".into(),
            Plot::Tilted { label, .. } => format!("{label}（回したもの）"),
            Plot::Scalar { .. } => "3 変数の関数".into(),
            Plot::Solid { .. } => "範囲で重ねた立体".into(),
            // 媒介変数を使わない組 (p, q)・(1, 2) は点（文書 18 の区切りの決めごと 10。リストで 2 つ以上なら「点 × 2」）
            Plot::Curve { sets, .. } if self.is_point() && sets.len() > 1 => format!("点 × {}", sets.len()),
            Plot::Curve { .. } if self.is_point() => "点".into(),
            Plot::Curve { .. } => "媒介変数表示の曲線".into(),
            Plot::Surface { .. } => "媒介変数表示の曲面".into(),
            Plot::Volume { .. } => "媒介変数表示の立体".into(),
            Plot::Sheets { vars, .. } => format!("媒介変数表示の多変数の図形（{} 変数）", vars.len()),
            Plot::Param { .. } => "パラメータ".into(),
            Plot::Field { .. } => "ベクトル場".into(),
            Plot::Ode(o) if o.one.is_some() => "常微分方程式の解曲線".into(),
            Plot::Ode(_) => "常微分方程式の解曲線".into(),
            Plot::Arrows { .. } => "ベクトル".into(),
            Plot::Oriented { .. } => "向きの矢印".into(),
            Plot::Points { line: true, .. } => "数列の軌道（複素平面）".into(),
            Plot::Points { .. } => "数列の点".into(),
            Plot::Limit { report, .. } => match report.convergence.as_deref() {
                Some(c) if c.product => "無限積（部分積の極限）".into(),
                Some(c) if c.series => "級数（部分和の極限）".into(),
                Some(_) => "広義積分（積分の端の極限）".into(),
                None => "極限".into(),
            },
            Plot::MultiLimit(_) => "多変数の極限".into(),
            Plot::VectorLimit(_) => "ベクトルの極限".into(),
            Plot::PreimageLimit(_) => "極限（→ の左が式）".into(),
            // 描く図形の無い行（空集合など）は、注記だけが続く
            Plot::Multi(ps) if ps.is_empty() => "図形なし".into(),
            // 条件の枝の数は、集合の要素の数でも部分の数でもないので書かない（文書 33 の TI13）
            Plot::Multi(ps) if ps.iter().all(|p| matches!(p, Plot::SetImage(_))) => ps[0].kind_label(),
            Plot::Multi(ps) => format!("{} × {}", ps[0].kind_label(), ps.len()),
            Plot::SetImage(image) => image.label().into(),
            Plot::ComplexPlane { label, .. } => label.clone(),
            Plot::Locus(l) => l.kind_label(),
            Plot::Envelope { label, .. } => label.clone(),
            Plot::Weierstrass(w) if w.label.is_empty() => "極小曲面（ワイエルシュトラス・エンネパー）".into(),
            Plot::Weierstrass(w) => format!("極小曲面（ワイエルシュトラス・エンネパー、{}）", w.label),
            Plot::Epicycles { label, .. } => label.clone(),
            Plot::Scene(s) => s.kind.clone(),
            Plot::Distance(d) => crate::fractal3d::label(&d.shape),
            Plot::Knot(k) => k.kind_label(),
            Plot::Conformal(c) => {
                let grid = if c.polar { "極の格子" } else { "格子" };
                format!("等角写像 w = {}（{grid} {} + {} 本）", c.label, c.lines + 1, c.lines + 1)
            }
            Plot::Linear { map, .. } => format!("線形写像 x ↦ {} x（{}×{}）", crate::linear_map::display_label(&map.label), map.rows, map.cols),
            Plot::System { base, eqs, cuts, .. } => {
                let cut = if cuts.is_empty() { "" } else { "（不等式で切り取り）" };
                match (eqs.len(), base) {
                    (0, Some(b)) => format!("{}{cut}", b.kind_label()),
                    (0, _) if cuts.len() > 1 => format!("不等式の領域（{} 本）", cuts.len()),
                    (0, _) => "不等式の領域".into(),
                    (1, Some(b)) => format!("{}{cut}", b.kind_label()),
                    (1, None) => format!("陰関数{cut}"),
                    (2, _) => format!("連立方程式の曲線{cut}"),
                    _ => "連立方程式の点".into(),
                }
            }
        }
    }

    /// 媒介変数を使わない組 (p, q)・(1, 2)・(a, 2b) の点か（計算エンジンでは媒介変数 t の定数の曲線。文書 18 の区切りの決めごと 10）。
    /// 説明は「点」で、範囲の欄を出さない（[`param_vars`] は t のまま: 切り取った点 `(1, 2), x > 0` を媒介変数表示の道で作るため）
    pub fn is_point(&self) -> bool {
        match self {
            Plot::Curve { sets, vars } => vars.len() == 1 && !sets.is_empty() && sets.iter().flatten().all(|p| !p.uses_var_index(0)),
            Plot::System { base: Some(b), .. } => b.is_point(),
            _ => false,
        }
    }

    /// 媒介変数の名前（媒介変数表示でなければ空）
    pub fn param_vars(&self) -> Vec<String> {
        match self {
            Plot::Ode(o) if o.one.is_none() => vec!["t".into()],
            Plot::Curve { vars, .. }
            | Plot::Surface { vars, .. }
            | Plot::Volume { vars, .. }
            | Plot::Sheets { vars, .. } => vars.clone(),
            Plot::Weierstrass(_) => crate::weierstrass::VARS.map(String::from).to_vec(),
            Plot::Knot(k) => vec![k.var.clone()],
            Plot::Conformal(c) => crate::conformal::range_names(c.polar).map(String::from).to_vec(),
            Plot::Multi(ps) => ps.first().map_or(Vec::new(), |p| p.param_vars()),
            // 点（媒介変数を使わない）なら、範囲の欄を出さない
            Plot::ComplexPlane { label, .. } if label.starts_with("複素平面の点") => Vec::new(),
            Plot::ComplexPlane { inner, .. } | Plot::Envelope { inner, .. } => inner.param_vars(),
            // 範囲を引数で書いた軌跡は、範囲の欄を出さない
            Plot::Locus(l) if l.range.is_some() => Vec::new(),
            Plot::Locus(l) => vec![l.var.clone()],
            Plot::System { base: Some(b), .. } => b.param_vars(),
            _ => Vec::new(),
        }
    }

    /// 使われたパラメータ（と、断面で値を固定した座標）の名前
    pub fn used_params(&self) -> Vec<String> {
        let progs: Vec<&Program> = match self {
            Plot::Explicit { prog, .. } | Plot::Implicit { prog, .. } | Plot::Scalar { prog, .. } | Plot::Limit { graph: crate::limit::Graph::Function(prog), .. } => vec![prog],
            Plot::Limit { .. } | Plot::VectorLimit(_) => return Vec::new(),
            Plot::MultiLimit(m) => {
                let mut out = m.body.used_params().to_vec();
                for n in m.surface.iter().flat_map(|s| s.used_params()) {
                    if !out.contains(&n) {
                        out.push(n);
                    }
                }
                return out;
            }
            Plot::PreimageLimit(p) => {
                let mut out = p.body.used_params().to_vec();
                for n in p.surface.iter().flat_map(|s| s.used_params()) {
                    if !out.contains(&n) {
                        out.push(n);
                    }
                }
                return out;
            }
            Plot::Tilted { prog, color, .. } => std::iter::once(prog).chain(color.as_ref()).collect(),
            Plot::Solid { prog, names, pair, .. } => {
                // 範囲で重ねている名前も「使ったもの」に含める（範囲が変わったら計算し直すため）
                let mut out = names.clone();
                for p in std::iter::once(prog).chain(pair.iter().flatten()) {
                    out.extend(p.used_params().iter().filter(|n| !names.contains(n)).cloned());
                }
                return out;
            }
            Plot::Curve { sets, .. }
            | Plot::Surface { sets, .. }
            | Plot::Volume { sets, .. }
            | Plot::Sheets { sets, .. } => sets.iter().flatten().collect(),
            Plot::Knot(k) => k.sets.iter().flatten().collect(),
            Plot::Param { uses, .. } => return uses.clone(),
            Plot::Field { progs, .. } => progs.iter().collect(),
            Plot::Weierstrass(w) => w.phi.iter().collect(),
            Plot::Conformal(c) => vec![&c.map],
            Plot::Ode(o) => {
                let mut out = o.uses.clone();
                for n in o.rhs.iter().flat_map(|p| p.used_params()) {
                    if !out.contains(n) {
                        out.push(n.clone());
                    }
                }
                return out;
            }
            // 線形写像の行の成分のパラメータは、行列を数にしたときに報告してある（expand::note_names）
            // 機能の絵（文書 25）が使ったパラメータも、読むときに報告してある（views::Row）
            Plot::Arrows { .. } | Plot::Oriented { .. } | Plot::Points { .. } | Plot::Epicycles { .. } | Plot::Linear { .. } | Plot::Scene(_) => return Vec::new(),
            Plot::Distance(d) => return d.uses.clone(),
            Plot::ComplexPlane { inner, .. } | Plot::Envelope { inner, .. } => return inner.used_params(),
            Plot::Locus(l) => return l.used_params(),
            Plot::SetImage(image) => return image.used_params(),
            Plot::System { base, eqs, cuts, .. } => {
                let mut out: Vec<String> = base.as_ref().map_or(Vec::new(), |b| b.used_params());
                for n in eqs.iter().chain(cuts).flat_map(|p| p.used_params()) {
                    if !out.contains(n) {
                        out.push(n.clone());
                    }
                }
                return out;
            }
            Plot::Multi(ps) => {
                let mut out: Vec<String> = Vec::new();
                for n in ps.iter().flat_map(|p| p.used_params()) {
                    if !out.contains(&n) {
                        out.push(n);
                    }
                }
                return out;
            }
        };
        let mut out: Vec<String> = Vec::new();
        for p in progs {
            for n in p.used_params() {
                if !out.contains(n) {
                    out.push(n.clone());
                }
            }
        }
        out
    }
}

/// axis 以外の2つの軸（小さい順）
pub fn others(axis: usize) -> (usize, usize) {
    match axis {
        0 => (1, 2),
        1 => (0, 2),
        _ => (0, 1),
    }
}

/// `offset` 文字目から始まる部分を解析する（エラーの位置を全体の位置に直す）
fn parse_at(src: &str, offset: usize, params: &Params) -> Result<Expr, String> {
    // 微分形式の積分・ベクトルの ∧（文書 36 の RG2）
    if let Some(text) = crate::forms::rewrite(src, params)? {
        return parse_at(&text, offset, params);
    }
    let e = parse_with(src, &crate::expand::names()).map_err(|e| ParseError { pos: e.pos + offset, ..e }.to_string())?;
    crate::expand::expand(&e, params)
}

/// 式を解析して、数学の記法を展開する（`expand.rs`）。定義の行（`f(x) = …`）は展開せずに、その印を返す
/// （定義の行は、[`compile_with`] が「縦 = f(横, 奥)」などの形にしてから描く）
fn parse_expanded(source: &str, params: &Params) -> Result<Vec<crate::parser::Chain>, String> {
    parse_expanded_forms(source, params).map(|(chains, _)| chains)
}

/// [`parse_expanded`] と同じ。2 次形式 `{vec_x}^(T) A {vec_x}`（文書 14 の LX10）を成分の行・列ベクトルに置き換えたものも返す
fn parse_expanded_forms(source: &str, params: &Params) -> Result<(Vec<crate::parser::Chain>, Vec<FormFound>), String> {
    let mut chains = parse_system_with(source, &crate::expand::names()).map_err(|e| e.to_string())?;
    // 2 次形式は、定義を展開する前に置き換える（左右の \vec{x} は束縛する文字。同じ名前のベクトルの定義があっても見ない）
    let found = if source.contains("vec_x") { quadratic_forms(&mut chains, params) } else { Vec::new() };
    expand_chains(&mut chains, params)?;
    Ok((chains, found))
}

/// 等式 1 つだけの行の、読んで展開した式（[`compile_chains`] に渡す形。隠れた座標の値には依らない）。ほかの行は None
pub(crate) fn one_equation(source: &str, params: &Params) -> Option<Vec<crate::parser::Chain>> {
    let (chains, forms) = parse_expanded_forms(source, params).ok()?;
    (forms.is_empty() && chains.len() == 1 && chains[0].rels == [Rel::Eq]).then_some(chains)
}

/// 読んだ行の関係の鎖を展開する（[`parse_expanded_forms`] の後半。主張の行の、恒等式を除いた残り（文書 21 の RD8）も同じ道で）
pub(crate) fn expand_chains(chains: &mut [crate::parser::Chain], params: &Params) -> Result<(), String> {
    if chains.iter().any(|c| c.exprs.iter().any(crate::expand::has_vector_operator)) {
        VECTOR_ROW.with(|f| f.set(true));
    }
    if chains.iter().any(|c| c.exprs.iter().any(|e| crate::expand::has_vector_operator(e) || crate::expand::has_field_cross(e))) {
        chains.iter_mut().flat_map(|c| &mut c.exprs).for_each(|e| *e = crate::expand::fields_at_coordinates(e));
    }
    for chain in chains {
        // 逆関数 y = f⁻¹(x) → f(y) = x
        if chain.rels == [Rel::Eq] {
            let (l, r) = (chain.exprs[0].clone(), chain.exprs[1].clone());
            let (l, r) = crate::expand::rewrite_inverse(l, r);
            chain.exprs = vec![l, r];
        }
        // 初項の行 `a_1 = 8`（字句では a1 = 8）の左辺は、数列の項ではなくパラメータの名前のまま
        let first_term = chain.rels == [Rel::Eq] && matches!(&chain.exprs[0], Expr::Var(v) if crate::expand::is_term_name(v));
        for (k, e) in chain.exprs.iter_mut().enumerate() {
            if k == 0 && first_term {
                continue;
            }
            *e = crate::expand::expand(e, params)?;
        }
    }
    Ok(())
}

/// 置き換えた 2 次形式 1 つ（[`quadratic_forms`]）
struct FormFound {
    /// 何本目の関係の、何番目の式か
    chain: usize,
    expr: usize,
    /// 式の全体が 2 次形式か（係数・ほかの項が無い）
    whole: bool,
    /// 行列の値（成分が数とパラメータだけのとき）と呼び名
    matrix: Option<crate::linalg::Matrix>,
    label: String,
}

/// 2 次形式（文書 14 の LX10）: 積 `{vec_x}^(T) M {vec_x}`（転置）・`{vec_x} M {vec_x}`（内積の形 `\vec{x}\cdot A\vec{x}`）の
/// 左右の $\vec x$ を、$M$ の大きさ（$2 \times 2$ なら $(x, y)$、$3 \times 3$ なら $(x, y, z)$）の行ベクトルと列ベクトルに置き換える。
/// 置き換えた式は、成分で書いた $\begin{pmatrix}x&y\end{pmatrix}M\begin{pmatrix}x\\y\end{pmatrix}$ とまったく同じ式になる
/// （だから描く点も同じ）。$M$ が $2 \times 2$・$3 \times 3$ の行列でなければ置き換えない（今までの読み方のまま）
fn quadratic_forms(chains: &mut [crate::parser::Chain], params: &Params) -> Vec<FormFound> {
    fn factors(e: &Expr, out: &mut Vec<Expr>) {
        match e {
            Expr::Bin(BinOp::Mul, a, b) => {
                factors(a, out);
                factors(b, out);
            }
            e => out.push(e.clone()),
        }
    }
    let vec_x = |e: &Expr| matches!(e, Expr::Var(v) if v == "vec_x");
    let transposed = |e: &Expr| matches!(e, Expr::Bin(BinOp::Pow, a, t) if vec_x(a) && matches!(&**t, Expr::Var(t) if t == "T"));
    let found = std::cell::RefCell::new(Vec::new());
    for (ci, chain) in chains.iter_mut().enumerate() {
        for (ei, e) in chain.exprs.iter_mut().enumerate() {
            let top = std::cell::Cell::new(true);
            *e = e.rewrite(&|node| {
                let at_top = top.replace(false);
                if !matches!(node, Expr::Bin(BinOp::Mul, ..)) {
                    return None;
                }
                let mut fs = Vec::new();
                factors(node, &mut fs);
                let i = fs.iter().position(|f| vec_x(f) || transposed(f))?;
                let j = fs.iter().rposition(|f| vec_x(f))?;
                if j < i + 2 || fs[i + 1..j].iter().any(|f| f.uses_var("vec_x")) || fs[j + 1..].iter().any(|f| f.uses_var("vec_x")) {
                    return None;
                }
                let middle = fs[i + 2..j].iter().fold(fs[i + 1].clone(), |acc, f| Expr::Bin(BinOp::Mul, Box::new(acc), Box::new(f.clone())));
                let (n, items) = match crate::expand::matrix_value(&middle, params) {
                    Ok(Some((r, c, items))) if r == c && (2..=3).contains(&r) => (r, items),
                    _ => return None,
                };
                crate::expand::note_names(&items);
                let matrix = crate::expand::numbers(&items, params).map(|a| crate::linalg::Matrix::new(n, n, a));
                let coords: Vec<Expr> = (0..n).map(|k| Expr::Var(coord_name(k))).collect();
                fs[i] = Expr::Matrix { rows: 1, cols: n, items: coords.clone() };
                fs[j] = Expr::Matrix { rows: n, cols: 1, items: coords };
                let whole = at_top && i == 0 && j + 1 == fs.len();
                found.borrow_mut().push(FormFound { chain: ci, expr: ei, whole, matrix, label: matrix_label(&middle) });
                let mut it = fs.into_iter();
                let first = it.next()?;
                Some(it.fold(first, |acc, f| Expr::Bin(BinOp::Mul, Box::new(acc), Box::new(f))))
            });
        }
    }
    found.into_inner()
}

thread_local! {
    /// 直前に描いた 2 次形式の行の数（文書 14 の LX10。主軸の部品を `lib.rs` が作る）。描くたびに [`take_quadratic_form`] で取り出す
    static QUADRATIC_FORM: std::cell::RefCell<Option<(crate::quadratic_form::QuadraticForm, bool)>> = const { std::cell::RefCell::new(None) };
}

/// 直前に描いた 2 次形式の行の数と、主軸を描けるか（x, y, z をそのまま表示しているか）。取り出す（2 回目は None）
pub fn take_quadratic_form() -> Option<(crate::quadratic_form::QuadraticForm, bool)> {
    QUADRATIC_FORM.with(|q| q.borrow_mut().take())
}

/// 2 次形式の行（関係 1 つで、片側が 2 次形式だけ、もう片側が数とパラメータだけ）なら、種類の文を説明にし、主軸の数を覚える
fn note_quadratic_form(chains: &[crate::parser::Chain], found: &[FormFound], params: &Params, space: &Space) {
    let [f] = found else { return };
    let [chain] = chains else { return };
    let (Some(m), true, [rel]) = (&f.matrix, f.whole, chain.rels.as_slice()) else { return };
    if f.chain != 0 || chain.exprs.len() != 2 {
        return;
    }
    let other = &chain.exprs[1 - f.expr];
    let Some(c) = crate::expand::numbers(std::slice::from_ref(other), params).and_then(|v| v.first().copied()).filter(|c| c.is_finite()) else { return };
    let q = crate::quadratic_form::QuadraticForm::new(m, c, &f.label, *rel != Rel::Eq);
    crate::expand::set_kind(q.text());
    let drawable = space.axes == [0, 1, 2] && space.rotation_matrix().is_none() && !space.complex_coords && space.surface.is_none() && space.coord_names.is_none();
    QUADRATIC_FORM.with(|s| *s.borrow_mut() = Some((q, drawable)));
}

thread_local! {
    /// 今の行が、値が定数の組でもベクトル場として描く行か（∇・∇× を座標を使う場に掛けた行・ベクトル場の定義の行。文書 21 の RD11）。
    /// [`compile_plain_row`] の始めに下ろし、[`compile_prepared`] が組の行を読み分けるときに見る
    static FIELD_ROW: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// ∇・∇·・∇×・Δ のある行か（等式なら、図の前に恒等式かを確かめる）
    static VECTOR_ROW: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// 今の行が、積分で始まる値だけの行（∫_0^π sin x dx。文書 21 の D11）か。`lib.rs` の `build` が、高さがその値の平面を描かない
    static INTEGRAL_VALUE_ROW: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// 今の行に重ねる絵が、高さが値の平面を描かないと決めたか（[`crate::scene::Scene::value_only`]）
    static VALUE_SCENE_ROW: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// 今の行に書いてある媒介変数の名前（t, u, v, t₁, …）。定義の中から来たスライダーの u・v と見分ける（[`set_by_slider`]）
    static WRITTEN_VARS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 媒介変数の名前 `name` が、行の媒介変数でなくスライダーの値か: スライダーがあり、行には書いてなく、使った定義（$M=uA+vB$）の中だけに出る。
/// 定義の行では u・v はスライダーの値なので（[`crate::expand::free_param_vars`]）、使う行 $M(\cos t,\sin t)$ でも同じ値にする。
/// 行に u か v を書いてあれば、どちらも今までどおり面の媒介変数
fn set_by_slider(name: &str, params: &Params) -> bool {
    params.contains_key(name)
        && WRITTEN_VARS.with(|w| {
            let w = w.borrow();
            if matches!(name, "u" | "v") { !w.iter().any(|n| n == "u" || n == "v") } else { !w.iter().any(|n| n == name) }
        })
}

/// 重ねる絵が、高さが値の平面を描かないと決めた印（`lib.rs` の `plot` が、絵を受け取ったときに立てる）
pub(crate) fn mark_value_scene(on: bool) {
    VALUE_SCENE_ROW.with(|f| f.set(on));
}

pub(crate) fn value_scene_row() -> bool {
    VALUE_SCENE_ROW.with(|f| f.get())
}

/// 直前に読んだ行が、積分で始まる値だけの行か（文書 21 の D11。画面は「∫ 積分を描く」の図を出して始めるので、
/// 高さがその値の平面（2D では塗らない）は描かない）
pub fn integral_value_row() -> bool {
    INTEGRAL_VALUE_ROW.with(|f| f.get())
}

/// 行ごとの印（[`integral_value_row`] など）を下ろす（`lib.rs` の `plot` の始め。行を読む道が [`compile_plain_row`] を通らない
/// 極限の行などで、前の行の印が残らないように）
pub fn reset_row_marks() {
    FIELD_ROW.with(|f| f.set(false));
    VALUE_SCENE_ROW.with(|f| f.set(false));
    INTEGRAL_VALUE_ROW.with(|f| f.set(false));
    VECTOR_ROW.with(|f| f.set(false));
}

/// 微分の演算子 ∇・∇× を、座標を使う場（か関数の名前）に掛けただけの行か（文書 21 の RD11。`\nabla \times (-y, x, 0)` の値は
/// 定数の組 (0, 0, 2) だが、点ではなくベクトル場）
fn field_operator_row(source: &str, params: &Params, space: &Space) -> bool {
    if !["@grad", "@rot", "@curl"].iter().any(|h| source.contains(h)) {
        return false;
    }
    let Ok(chains) = parse_system_with(source, &crate::expand::names()) else { return false };
    let [c] = chains.as_slice() else { return false };
    let [Expr::Op { op, args }] = c.exprs.as_slice() else { return false };
    if !c.rels.is_empty() || !matches!(op.as_str(), "grad" | "rot" | "curl") || args.len() != 1 {
        return false;
    }
    if let Expr::Var(name) = &args[0] {
        if crate::expand::function_arity(name).is_some() {
            return true;
        }
    }
    let Ok(arg) = crate::expand::expand(&args[0], params) else { return false };
    let mut vars = Vec::new();
    arg.collect_vars(&mut vars);
    vars.iter().any(|v| coord_index(v).is_some_and(|k| k < space.dims))
}

/// 定義の行（`f(x) = …`・`h = f + g`）を、描く形の式に置き換える。定義の行でなければ None。
/// 引数 1 つは「奥 = f(横)」、2 つは「縦 = f(横, 奥)」。値が組の関数は媒介変数表示（引数を t / u, v / u, v, t にする）。
/// 描けない定義（引数 3 つ以上・引数なし）は Some(None)
fn definition_source(source: &str, params: &Params, space: &Space) -> Option<Option<Vec<crate::parser::Chain>>> {
    let names = crate::expand::names();
    // 定義してある f の行 `f(x, y) = 4` は、定義でなく方程式（等高線）
    if names.is_empty() || crate::expand::repeated_definition(source) {
        return None;
    }
    let chains = parse_system_with(source, &names).ok()?;
    let [chain] = chains.as_slice() else { return None };
    if chain.rels != [Rel::Eq] {
        return None;
    }
    let (name, arity, tuple) = crate::expand::definition_line(&chain.exprs[0])?;
    let shown = space.shown();
    // 媒介変数 u, v, t を使う値の定義 `W = u + iv`（#370）: 誤りでなく、使う行で展開する式の定義（描かない）
    if arity == 0 && !tuple && matches!(chain.exprs[0], Expr::Var(_)) {
        if let Ok(body) = crate::expand::expand(&chain.exprs[0], params) {
            let free = crate::expand::free_param_vars(&body, params);
            if !free.is_empty() && !matches!(body, Expr::Tuple(_)) {
                crate::expand::mark_def_line(&name, Some(format!("{} を含む式。使う行で展開します", free.join(", "))));
                return Some(None);
            }
        }
    }
    // フラクタルの行（脱出時間・ニュートン法・収束・iterate）だけが使う定義は描かない（文書 3 の F7 の 2）。
    // y = f(x) の曲線・z = X(x, y) の面・写像の矢印が、フラクタルの図に重なって覆うため。ほかの行も使うなら今までどおり描く（画面が決めて渡す）
    if crate::fractal::fractal_def(&name) {
        crate::expand::mark_def_line(&name, Some("フラクタルの行で使う定義".into()));
        return Some(None);
    }
    // 複素数の値になる定義（i・Re・Im・conj・arg・複素数のスライダーを使う）は、y = f(x) として描かない（2026-12-11 に利用者が決めた）
    if !tuple && (1..=2).contains(&arity) && complex_definition(&name, arity, params, space) {
        crate::expand::mark_def_line(&name, Some("複素数の値".into()));
        return Some(None);
    }
    // 値が組で、仮引数が全部座標の名前（F(x, y, z) = (…)）なら、ベクトル場（計画 M8）
    if let (true, Expr::Apply { args, .. }) = (tuple, &chain.exprs[0]) {
        let coords = args.iter().all(|a| matches!(a, Expr::Var(v) if coord_index(v).is_some_and(|k| k < space.dims)));
        if coords && (2..=3).contains(&arity) {
            crate::expand::mark_def_line(&name, Some("ベクトル場".into()));
            // 値が定数の組（F(x, y, z) = (1, 0, 0)）でもベクトル場（文書 21 の RD11）
            FIELD_ROW.with(|f| f.set(true));
            return Some(Some(vec![crate::parser::Chain { exprs: vec![chain.exprs[0].clone()], rels: vec![], pos: vec![0] }]));
        }
    }
    // 隠れた名前（x(t) = … の行。`generic::edges`）は、利用者の書いた名前で見せる
    let seen = crate::generic::shown(&name);
    let drawn = match (arity, tuple) {
        (1, true) => Some(format!("曲線 {seen}(t)")),
        (2, true) => Some(format!("曲面 {seen}(u, v)")),
        (3, true) => Some(format!("立体 {seen}(u, v, t)")),
        (1, false) => Some(format!("{} = {seen}({})", shown[1], shown[0])),
        (2, false) => Some(format!("{} = {seen}({}, {})", shown[2], shown[0], shown[1])),
        _ => None,
    };
    // 組み込みの記号と同じ字の名前 {pi}・{Gamma} は、字のまま見せる
    let drawn = match crate::own_letters::face(&name) {
        Some(face) => drawn.map(|d| d.replace(&format!("{seen}("), &format!("{face}("))),
        None => drawn,
    };
    crate::expand::mark_def_line(&name, drawn);
    // 番号の式 P_n(x)=… があるときの P_2(x)=…: 番号の式と同じか
    if let Some(note) = crate::textbook::family_claims::member_note(source, params) {
        crate::expand::add_note(&note);
    }
    let call = |args: Vec<&str>| Expr::Apply { name: name.clone(), primes: 0, args: args.into_iter().map(|a| Expr::Var(a.into())).collect() };
    let one = |e: Expr| crate::parser::Chain { exprs: vec![e], rels: vec![], pos: vec![0] };
    let eq = |l: Expr, r: Expr| crate::parser::Chain { exprs: vec![l, r], rels: vec![Rel::Eq], pos: vec![0, 0] };
    Some(match (arity, tuple) {
        (1, true) => Some(vec![one(call(vec!["t"]))]),
        (2, true) => Some(vec![one(call(vec!["u", "v"]))]),
        (3, true) => Some(vec![one(call(vec!["u", "v", "t"]))]),
        (1, false) => Some(vec![eq(Expr::Var(shown[1].clone()), call(vec![&shown[0]]))]),
        (2, false) => Some(vec![eq(Expr::Var(shown[2].clone()), call(vec![&shown[0], &shown[1]]))]),
        _ => None,
    })
}

/// 描く整数の点の数の目安。表示範囲の点がこれより多ければ、同じ間隔で飛ばして描く（そう書く）
const LATTICE_POINTS: f64 = 20_000.0;

/// `y = 式` の式が x の整数の点でしか値を持たないとき（[`crate::pointwise::ranged::lattice`]）の、点の並び。そうでなければ None
fn lattice_points(chains: &[crate::parser::Chain], params: &Params, space: &Space, is_def: bool) -> Option<Plot> {
    let [chain] = chains else { return None };
    let shown = space.shown();
    let (x, y) = (&shown[0], &shown[1]);
    let is_y = |e: &Expr| matches!(e, Expr::Var(n) if n == y);
    let body = match (chain.exprs.as_slice(), chain.rels.as_slice()) {
        ([l, r], [Rel::Eq]) if is_y(l) => r,
        ([l, r], [Rel::Eq]) if is_y(r) => l,
        _ => return None,
    };
    let mut free = Vec::new();
    body.collect_vars(&mut free);
    if free.iter().any(|n| n != x && !params.contains_key(n)) {
        return None;
    }
    let (slope, start) = crate::pointwise::ranged::lattice(body, x, params)?;
    let prog = Program::compile_with(body, &[x.as_str()], params).ok()?;
    crate::expand::note_params(prog.used_params());
    let (lo, hi) = crate::expand::view_x();
    let ends = [slope * lo + start, slope * hi + start];
    let (first, last) = (ends[0].min(ends[1]).ceil(), ends[0].max(ends[1]).floor());
    if !(first.is_finite() && last.is_finite()) {
        return None;
    }
    let skip = ((last - first + 1.0) / LATTICE_POINTS).ceil().max(1.0);
    if skip > 1.0 {
        crate::expand::add_note(&format!("点が多いので {skip} 個おきに描いています"));
    }
    let xs: Vec<f64> = (0..=((last - first) / skip).floor().max(-1.0) as i64).map(|k| (first + skip * k as f64 - start) / slope + 0.0).collect();
    let mut out = vec![C::new(0.0, 0.0); xs.len()];
    if last >= first {
        prog.eval_batch(&[&xs], &mut out);
    }
    let points = xs.iter().zip(&out).filter(|(_, v)| last >= first && v.im == 0.0 && v.re.is_finite()).map(|(x, v)| [*x, v.re, 0.0]).collect();
    let what = "整数の点（ほかの所では値がありません）";
    match crate::expand::def_line().filter(|_| is_def) {
        Some(name) => crate::expand::mark_def_line(&name, Some(what.into())),
        None => crate::expand::set_kind(what.into()),
    }
    Some(Plot::Points { points, line: false, sequence: None })
}

/// 描かない値の定義の行 `p = (a, 1)`（引数なし）の右辺が、決めていない名前を使うなら、その名前の誤り（BF23）。
/// 前は誤りを出さず、使う行で初めて誤りになったので、定義の行に「a のスライダーを追加」が出なかった（関数の定義 f(x) = a x は、
/// 描くので定義の行で誤りになる）。座標・媒介変数 t, u, v・角度 θ, φ は、使う行が決める名前なので数えない
fn value_definition_error(source: &str, params: &Params) -> Option<String> {
    let chains = parse_system_with(source, &crate::expand::names()).ok()?;
    let [chain] = chains.as_slice() else { return None };
    let [Expr::Var(_), body] = chain.exprs.as_slice() else { return None };
    let body = crate::expand::expand(body, params).ok()?;
    let mut vars: Vec<String> = Vec::new();
    body.collect_vars(&mut vars);
    let allowed: Vec<&str> =
        vars.iter().map(String::as_str).filter(|v| coord_index(v).is_some() || is_param_var(v) || matches!(*v, "theta" | "phi")).collect();
    crate::eval::param_error_in(&body, &allowed, params)
}

/// 定義 `name`（引数 `arity` 個・値は組でない）が複素数の値の定義か（文書 3 の F7 の 2。2026-12-11 に利用者が決めた）:
/// 展開した右辺が `Re`・`Im`・`conj`・`arg`（引数を複素数として読む印）を使うか、
/// i・複素数のスライダーを使い、値が作りから実数でない（[`real_by_construction`] でない。`|x + i|` は実数）もの。
/// `B(z) = |Re z| + i|Im z|` は実数の x では |x| になるが、複素数の関数として書いた定義なので描かない
fn complex_definition(name: &str, arity: usize, params: &Params, space: &Space) -> bool {
    use crate::functions::Func;
    let shown = space.shown();
    let call = Expr::Apply { name: name.to_string(), primes: 0, args: shown.iter().take(arity).map(|a| Expr::Var(a.clone())).collect() };
    let Ok(body) = crate::expand::expand(&call, params) else { return false };
    let marked = std::cell::Cell::new(false);
    body.rewrite(&|e| {
        if matches!(e, Expr::Call(Func::Re | Func::Im | Func::Conj | Func::Arg, _)) {
            marked.set(true);
        }
        None
    });
    if marked.get() {
        return true;
    }
    let mut vars = Vec::new();
    body.collect_vars(&mut vars);
    let complex = uses_i(&body) || vars.iter().any(|v| space.complex_params.contains(v) || params.get(v).is_some_and(|c| c.im != 0.0));
    complex && !real_by_construction_in(&body, params, space)
}

/// [`real_by_construction`] の、座標も実数に数える形（定義の右辺 `|x + i|` を実数の値と読む。文書 3 の F7 の 2）
fn real_by_construction_in(e: &Expr, params: &Params, space: &Space) -> bool {
    use crate::functions::Func;
    use crate::parser::BinOp;
    let r = |x: &Expr| real_by_construction_in(x, params, space);
    match e {
        Expr::Var(v) if coord_index(v).is_some() => true,
        Expr::Neg(a) => r(a),
        Expr::Bin(BinOp::Pow, a, b) => r(a) && matches!(**b, Expr::Num(k) if k.fract() == 0.0),
        Expr::Bin(_, a, b) => r(a) && r(b),
        Expr::Call(Func::Guard, args) => args.first().is_some_and(r),
        Expr::Call(Func::Piece, args) => piece_values(args).is_some_and(|v| v.into_iter().all(r)),
        _ => real_by_construction(e, params, space),
    }
}

/// 次元より先の座標（3次元なのに w を使った など）を使っていたらエラーにする
fn check_dims(e: &Expr, space: &Space) -> Result<(), String> {
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    // いちばん後ろの座標で言う（w と w₂ を使う行で、次元を上げるボタンを 2 回押させない）
    match vars.iter().filter_map(|v| coord_index(v)).max() {
        Some(k) if k >= space.dims => Err(format!("{} を使うには、次元を {} 以上にしてください", coord_name(k), k + 1)),
        _ => Ok(()),
    }
}

/// 論理・集合の記号が、`@intset(…)`（積分する領域）・`@sumset(…)`・`@prodset(…)`（Σ・Π の添字の集合）・軌跡の範囲の引数の外にあるか
fn logic_outside_integrals(source: &str) -> bool {
    logic_outside(source, false)
}

/// [`logic_outside_integrals`] と同じ。`cases` なら場合分け `@cases(…)` の中（場合の条件の ≠・∈・∨ など）も飛ばす
fn logic_outside(source: &str, cases: bool) -> bool {
    let chars: Vec<char> = source.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        // 引用符の中（`@tsint(t,"2ℤ∩[0,4]")(t)` の集合）は、その命令が読む文
        if chars[i] == '"' {
            i += 1 + chars[i + 1..].iter().position(|c| *c == '"').map_or(0, |n| n + 1);
            continue;
        }
        if chars[i] == '@' {
            let name: String = chars[i + 1..].iter().take_while(|c| c.is_ascii_alphanumeric() || **c == '_').collect();
            // ∃・∀ は論理式の記号（条件の途中・入れ子も。行の先頭で RL0 の道が受けないものもここへ来る。文書 13 の RL3）
            if matches!(name.as_str(), "exists" | "forall" | "unique") {
                return true;
            }
            let mut open = i + 1 + name.chars().count();
            // LaTeX から変えた式は `@locus (…)` と空白を挟む
            while chars.get(open).is_some_and(|c| c.is_whitespace()) {
                open += 1;
            }
            // 軌跡の範囲 `t ∈ ℝ`（文書 6 の L5）も、その行の中だけの記号。
            // 集合の上の Σ・Π の添字の条件 `@sumset(n; n ∈ ⦃1, 4, 9⦄)` も、その和の中だけの記号（行を論理式にしない。2026-12-09 の AB3）。
            // 最小・最大の範囲 `@min(t∈(0,1)) f` も（文書 26 の SN13）。指示関数 1_ℚ(ζ_k) は数で、選んだ元の上限の下の集合 `@choicesup(c∈A)` も（文書 28）
            if (matches!(name.as_str(), "intset" | "locus" | "envelope" | "sumset" | "prodset" | "max" | "min" | "sup" | "inf" | "supof" | "infof" | "maxof" | "minof" | "indicator" | "iverson") || name.starts_with("choice") || (cases && name == "cases")) && chars.get(open) == Some(&'(') {
                // 対応する ')' まで飛ばす
                let mut depth = 0usize;
                let mut j = open;
                while j < chars.len() {
                    match chars[j] {
                        '(' => depth += 1,
                        ')' => {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        _ => {}
                    }
                    j += 1;
                }
                i = j + 1;
                continue;
            }
        }
        if crate::parser::LOGIC_CHARS.contains(chars[i]) {
            return true;
        }
        i += 1;
    }
    false
}

/// 行列どうしの等式の行の誤り
pub(crate) const MATRIX_EQUATION: &str = "の行列どうしの等式は描けません";

/// 行列の直和 `A ⊕ B`（ブロック対角。文書 21 の RD14・D21）の行か: 論理・集合の記号が ⊕ のほかに無く、⊕ を直和の節に読んだもの。
/// 数・論理の ⊕（XOR）は今までどおり論理式の道
pub(crate) fn direct_sum_row(source: &str) -> bool {
    fn has(e: &Expr) -> bool {
        let found = std::cell::Cell::new(false);
        e.rewrite(&|x| {
            if matches!(x, Expr::Op { op, .. } if op == crate::parser::DIRECT_SUM) {
                found.set(true);
            }
            None
        });
        found.get()
    }
    source.contains('⊕')
        && !source.chars().any(|c| c != '⊕' && crate::parser::LOGIC_CHARS.contains(c))
        && parse_system_with(source, &crate::expand::names()).is_ok_and(|chains| chains.iter().flat_map(|c| &c.exprs).any(has))
}

/// 場合分けの値だけの行 `@cases(1, a∈⦃0,1⦄^(5); 0)` と、場合分けの定義の行 `f(x) = @cases(x^2, x ≠ 0; 1, x = 0)`（文書 23 の ST2・D9）: 論理・集合の記号が場合分けの条件の中だけにある、
/// 定義した関数・値の定義の行。条件の ≠・= を行の論理式と読むと、定義の行でなく `f(x) = …` の恒等式（平面の全部の塗り）になっていた
/// （条件が ≥・< だけの場合分けは、前から定義の行）
fn cases_definition_row(source: &str) -> bool {
    if !source.contains("@cases") || logic_outside(source, true) {
        return false;
    }
    let Ok(chains) = parse_system_with(source, &crate::expand::names()) else { return false };
    // 関係の無い行は、場合分けの値（数は条件にならないので、論理式には読めない）
    matches!(chains.as_slice(), [chain] if chain.rels.is_empty() || chain.rels == [Rel::Eq] && crate::expand::definition_line(&chain.exprs[0]).is_some())
}

/// 集合を引数に取る命令の値の行 `mu([0,2]∪[3,4])`・`{length}(ℚ∩[0,1])+1`（文書 28 の 2.6）: 集合の記号が命令の引数の中だけにあり、
/// 行の全体が数の式（か等式）として読めるもの
fn set_value_row(source: &str) -> bool {
    fn takes_set(e: &Expr) -> bool {
        let found = std::cell::Cell::new(false);
        e.rewrite(&|x| {
            if let Expr::Op { op, args } | Expr::Binder { op, args, .. } = x {
                // 行の全体が数の `@maxof(⦃…⦄)+1` も（文書 32 の BA1。前は条件と読んで誤り）
                if (crate::views::has(op) || crate::parser::ORDER_VALUES.contains(&op.as_str())) && args.iter().any(|a| matches!(a, Expr::Cond(f) if matches!(**f, crate::parser::Formula::Set(_)))) {
                    found.set(true);
                }
            }
            None
        });
        found.get()
    }
    let ordered = ["@supof", "@infof", "@maxof", "@minof"].iter().any(|n| source.contains(n));
    source.contains('(') && parse_system_with(source, &crate::expand::names()).is_ok_and(|chains| (!ordered || chains.iter().all(|c| c.rels.is_empty())) && chains.iter().flat_map(|c| &c.exprs).any(takes_set))
}

/// 論理式として読む行か: 論理・集合の記号がある（[`logic_outside_integrals`]）か、関係の名前が中置の位置にある（`x R y`。文書 13 の RL1）
fn logic_line(source: &str) -> bool {
    logic_outside_integrals(source) || crate::expand::extremum::condition_row(source) || crate::parser::relation_infix(source, &crate::expand::relation_names())
}

/// パラメータなし・ふつうの3次元でコンパイルする
pub fn compile(source: &str) -> Result<Plot, String> {
    compile_with(source, &Params::new(), &Space::standard())
}

/// 式をコンパイルする。`params` はほかの行で定義されたパラメータ。
pub fn compile_with(source: &str, params: &Params, space: &Space) -> Result<Plot, String> {
    // 書き終えていない行・打ち間違えた名前（unfinished.rs）
    if let Some(why) = crate::unfinished::refused(source, params) {
        return Err(why);
    }
    let own = crate::missing_rows::own_row();
    let _names = crate::missing_rows::hold();
    // べき級数の微分方程式などの、ふつうの道では長くかかる文（late.rs）
    if let Some(p) = crate::late::early(source, params) {
        return p;
    }
    // 論理でつないだ文の真偽が、部分だけの行の答えと食い違わないように（consistent.rs）
    let given = crate::second_reading::kept(source, params, space);
    let phrased = crate::rephrased::kept(source);
    let seen = crate::unchecked::kept(source);
    let above = crate::case_check::kept(source);
    let declared = crate::declaration_rows::kept(source);
    let read = compile_one(source, params, space);
    let read = crate::consistent::settled(read, source, params, space);
    // 上の行の条件・文字の種類を確かめていない真偽は、言い切らない（unchecked.rs）。いつもの道の答えだけを見るので、証明・読み直しの段より前に
    let read = crate::unchecked::settled(read, seen, params, space);
    // どの段も決められなかった行の証明と、図になる行の真偽の注（late.rs）
    let read = crate::late::settled(read, source, params, space);
    // 教科書の約束（log は自然対数・F は f の原始関数）で読むと成り立つ公式（second_reading.rs）
    let read = crate::second_reading::settled(read, given, params, space);
    // 上の行の条件を満たさない反例で、偽と言わないように（case_check.rs）
    let read = crate::case_check::settled(read, above, params);
    // 誤りになった宣言の行 f:X→Y は、何を決めた行かを答える（declaration_rows.rs）
    let read = crate::declaration_rows::settled(read, declared, source, params, space);
    // (A)=(B)・A-B=0・B=A と書いた行（rephrased.rs）
    let read = crate::rephrased::settled(read, phrased, params, space);
    if let Ok(plot) = &read {
        crate::row_hints::remark(source, params, plot);
        let kind = || crate::expand::kind_label().unwrap_or_else(|| plot.kind_label());
        if let Some(why) = own.and_then(|row| crate::missing_rows::graph_without_a_row(&row, params, &kind())) {
            return Err(why);
        }
    }
    read.map_err(|e| crate::missing_rows::explain(source, params, crate::row_hints::explain(source, params, e)))
}

/// [`compile_with`] の、部分の答えとの見比べの前まで
pub(crate) fn compile_one(source: &str, params: &Params, space: &Space) -> Result<Plot, String> {
    crate::depth::check(source)?;
    // 判定の中で一覧を読み直すと忘れるので、先に取っておく
    let sizes = crate::matrix_letters::sizes(source);
    // 1 行に並べた定義 a=(1,2), b=(3,4)。画面が自分の行も定義に入れたときのほかは、今までの読みで読めない行だけ
    let read = if crate::many_definitions::itself(source, params) { Err(String::new()) } else { compile_named(source, params, space) };
    let read = read.or_else(|e| crate::many_definitions::plot(source, params, space, &compile_named).unwrap_or(Err(e)));
    // 数の宣言 a,b∈ℝ の下の文: 値の決まっていない文字のままで決まらなければ、∀ の文で（matrix_letters/scalars.rs）
    let open = || crate::expand::kind_label().is_some_and(|k| k.contains("決められません") || k.contains("組の値では成り立つ"));
    let read = match crate::matrix_letters::scalars::asked(source).filter(|_| read.is_err() || open()) {
        Some(all) if crate::expand::isolated(|| compile_named(&all, params, space).is_ok() && crate::expand::kind_label().is_some_and(|k| k.starts_with("成り立"))) => {
            crate::expand::clear_kind();
            crate::expand::clear_notes();
            compile_named(&all, params, space)
        }
        _ => read,
    };
    let read = unsaid(source, params, space, read);
    let read = everywhere(source, params, space, read);
    // 上の行を条件・文字の決め方にした、複素数の文（complex_given.rs）
    let read = crate::complex_given::settled(source, params, read, &|text| compile_named(text, params, space));
    let mut plot = read.map_err(|e| crate::generic::atoms::shown(&e))?;
    // 値を決めていない文字の元（文書 42 の ST1）の名前を戻す
    crate::generic::atoms::checked()?;
    if let Plot::Scene(s) = &mut plot {
        crate::generic::atoms::dress(s);
        crate::generic::atoms::explain(s);
    }
    if let Plot::ComplexPlane { label, .. } = &mut plot {
        *label = crate::generic::atoms::text(std::mem::take(label));
    }
    // 数だけの d(1): 外微分か、約数の個数か
    let label = crate::expand::kind_label().unwrap_or_else(|| plot.kind_label());
    if let Some(n) = crate::forms::read::constant_note(source, label.contains("微分形式") || label.contains("係数の差") || source.contains("{auto}"), params) {
        crate::ellipsis::forget_readings("約数の個数");
        crate::expand::add_note(n);
    }
    // 区間などから選んだ元を使った真偽は、選んだ値での答え
    if crate::expand::kind_label().is_some_and(|k| k.starts_with("成り立") && !k.contains("どの ")) {
        if let Some(n) = crate::views::choice::told() {
            crate::expand::add_note(&n);
        }
    }
    // ℝ^n のベクトルの文を、小さい n で調べた行（matrix_letters/vectors.rs）
    if let Some(k) = sizes.and_then(|z| crate::matrix_letters::limited(&z, &crate::expand::kind_label().unwrap_or_else(|| plot.kind_label()))) {
        crate::expand::set_kind(k);
    }
    Ok(plot)
}

/// ∀ を書かない公式 $\gcd(a,b)\operatorname{lcm}(a,b)=ab$・$a^2+b^2\ge2ab$ は、今までの読みで答えが出なければ、「どの値でも」の文で（`judge/unsaid.rs`）
fn unsaid(source: &str, params: &Params, space: &Space, read: Result<Plot, String>) -> Result<Plot, String> {
    let kind = read.as_ref().map_or_else(|_| String::new(), |p| crate::expand::kind_label().unwrap_or_else(|| p.kind_label()));
    // 座標の無い ab=0 ⇒ a=0 を、領域の式と読んだもの
    let region = kind.starts_with("不等式の領域") && source.contains(['⇒', '⇔']) && crate::generic::Scan::new(source).is_some_and(|s| s.names().iter().all(|n| n.len() == 1 && !matches!(n.as_str(), "x" | "y" | "z" | "w" | "t" | "u" | "v") && !params.contains_key(n)));
    let open = read.is_err() || region || kind.contains("決められません") || kind.contains("組の値では成り立つ");
    let wrong = kind.starts_with("成り立たない（偽）");
    if !open && !wrong {
        return read;
    }
    // どの読みでも決まらなければ、誤りの文の代わりに「調べた値では成り立つ」
    let mut partly: Option<crate::judge::unsaid::Full> = None;
    for full in crate::judge::unsaid::read(source, params) {
        if wrong && !full.integers {
            return read;
        }
        // 真のときだけ使う文で、偽だとすぐ分かるもの
        if !full.both && read.is_err() && crate::judge::unsaid::refuted(source, params) {
            break;
        }
        let (mut said, mut hollow) = (String::new(), false);
        let fine = crate::expand::isolated(|| {
            let plot = compile_named(&full.text, params, space);
            said = plot.as_ref().map_or_else(|_| String::new(), |p| crate::expand::kind_label().unwrap_or_else(|| p.kind_label()));
            // 値の無い点の「反例」は、分母に条件を足した文で確かめ直す
            hollow = crate::expand::notes().iter().any(|n| n.contains("値がありません"));
            plot.is_ok()
        });
        // 実数の反例は、整数の文の答えではない
        if fine && (said.starts_with("成り立つ") || full.both && said.starts_with("成り立たない") && !hollow || wrong && full.both) {
            crate::expand::clear_kind();
            crate::expand::clear_notes();
            let plot = compile_named(&full.text, params, space);
            crate::expand::add_note(&full.note);
            return plot;
        }
        if fine && read.is_err() && partly.is_none() && said.contains("値では成り立つ") {
            partly = Some(full);
        }
    }
    if let Some(full) = partly {
        crate::expand::clear_kind();
        crate::expand::clear_notes();
        let plot = compile_named(&full.text, params, space);
        crate::expand::add_note(&full.note);
        return plot;
    }
    read
}

/// 図の描けない主張 $\lvert z+w\rvert=\lvert z\rvert+\lvert w\rvert$（宣言した複素数が 2 つ以上）と、コーシー・リーマンの式
/// $u_x=v_y\land u_y=-v_x$ は、「どの点でも」の文として決まるなら、その答えに
fn everywhere(source: &str, params: &Params, space: &Space, read: Result<Plot, String>) -> Result<Plot, String> {
    if source.starts_with('@') && !source.starts_with("@diff(") || source.contains(['⇒', '⇔', '∨', '¬', '⦃', '∣', ';']) {
        return read;
    }
    let ask = match &read {
        Err(e) if e.starts_with("宣言 ") && e.contains("次元を") => {
            let names: Vec<String> = e.trim_start_matches("宣言 ").split('∈').next().unwrap_or("").split(',').map(|n| n.trim().to_string()).filter(|n| !n.is_empty()).collect();
            let given = crate::declare::given_line(source).unwrap_or_else(|| source.to_string());
            let source = given.as_str();
            // どの文字も左右の両方にある等式・不等式だけ（1 つの文字を決める式ではない）
            let at = source.find(['=', '<', '>', '≤', '≥']);
            let both = |n: &String| at.is_some_and(|at| crate::generic::uses(&source[..at], n) && crate::generic::uses(&source[at..].trim_start_matches(['=', '<', '>', '≤', '≥']), n));
            if names.len() < 2 || !names.iter().all(both) {
                return read;
            }
            names.iter().map(|n| format!("@forall({n}∈ℂ) ")).collect::<String>() + source
        }
        _ => {
            let partial = (source.contains("_(x)") || source.contains("@diff(x)")) && (source.contains("_(y)") || source.contains("@diff(y)"));
            let told = crate::expand::kind_label().is_some_and(|k| k.contains('真') || k.contains('偽')) || crate::expand::noted(&|n| n.contains("恒等式"));
            let parts = crate::views::set_of_sets::split(source, |c| matches!(c, '∧' | ','));
            // 片側が数だけの式 u_x=0, u_y=0 は、点を求める連立方程式
            let claims = |p: &&str| p.split_once('=').is_some_and(|(l, r)| [l, r].iter().all(|s| s.contains(|c: char| c.is_alphabetic())));
            if !partial || told || parts.len() < 2 || source.contains(['<', '>', '≤', '≥', '≠']) || !parts.iter().all(claims) || params.contains_key("x") || params.contains_key("y") {
                return read;
            }
            format!("@forall(x) @forall(y) {}", parts.iter().map(|p| p.trim()).collect::<Vec<_>>().join("∧"))
        }
    };
    let decided = |k: Option<String>| k.is_some_and(|k| k.starts_with("成り立"));
    if crate::expand::isolated(|| compile_named(&ask, params, space).is_ok() && decided(crate::expand::kind_label())) {
        crate::expand::clear_kind();
        crate::expand::clear_notes();
        return compile_named(&ask, params, space);
    }
    read
}

/// [`compile_with`] の、文字の元の名前を戻す前
fn compile_named(source: &str, params: &Params, space: &Space) -> Result<Plot, String> {
    // 決めていない行列の宣言 A,B∈M_2(ℝ) の行（matrix_letters.rs）
    if let Some(kind) = crate::matrix_letters::told(source, params) {
        crate::expand::set_kind(kind);
        return Ok(Plot::Multi(Vec::new()));
    }
    // 宣言した複素数の、∫・Σ のある等式: 座標でない字に替えて、今までの判定が「真」と示せればその答え
    if let Some((ask, letter, face)) = crate::declare::renamed(source) {
        let judged = compile_undeclared(&ask, params, space);
        let told = judged.as_ref().ok().map(|p| crate::expand::kind_label().unwrap_or_else(|| p.kind_label()));
        if let Some(k) = told.filter(|k| k.starts_with("成り立つ（真）")) {
            crate::expand::set_kind(k.replace(&format!("どの {letter} でも"), &format!("どの {face} でも")));
            return judged;
        }
        crate::expand::clear_kind();
    }
    if let Some(done) = crate::declare::row(source, space).filter(|d| d.is_ok() || !crate::views::root_shadow::on(source)) {
        return done.or_else(|e| crate::views::singular::alone(source, params, space).ok_or(e));
    }
    // 宣言した複素数の、いつも成り立ちそうな不等式: 今までの判定が「真」と示せなければ、書き直した式の領域
    if let Some(text) = crate::declare::asked(source) {
        let judged = compile_undeclared(source, params, space);
        let told = judged.as_ref().ok().map(|p| crate::expand::kind_label().unwrap_or_else(|| p.kind_label()));
        if told.is_some_and(|k| k.starts_with("成り立つ（真）")) {
            return judged;
        }
        crate::expand::clear_kind();
        return compile_named(&text, params, space);
    }
    // 実数と宣言した w が今の次元に無い: いつも成り立つ式でなければ、複素数の文字として判定せずに、足りない次元を言う
    if let Some(small) = crate::declare::beyond(source, space) {
        let judged = compile_undeclared(source, params, space);
        let told = judged.as_ref().ok().map(|p| crate::expand::kind_label().unwrap_or_else(|| p.kind_label()));
        return if told.is_some_and(|k| k.starts_with("いつでも成り立つ式ではありません")) { Err(small) } else { judged };
    }
    compile_undeclared(source, params, space)
}

/// [`compile_named`] の、宣言のほか
fn compile_undeclared(source: &str, params: &Params, space: &Space) -> Result<Plot, String> {
    let _sliders = crate::bound::family::sliders(params);
    let _row = crate::relation::order::row_scope(source);
    let cuts = crate::timing::cuts();
    if let Some(why) = crate::missing::row(source) {
        return Err(why);
    }
    // 自分自身を使う集合の定義の行（#387）は、その行の名前で誤りを書く
    if let Some(e) = crate::expand::self_use_error(source) {
        return Err(e);
    }
    // もう決めた行列の名前が左の A = LU は、2 つ目の定義でなく等式（文書 37 の LN9。新しく打った行だけ）
    let again = crate::views::matrix_rows::restated(source, params);
    let read = again.as_deref().unwrap_or(source);
    let go = |text: &str| crate::orbit::settle(|| crate::set_limit::explained(|| compile_row(text, params, space)));
    let old = crate::numbered::declared(read, params, space, &go).unwrap_or_else(|| go(read)).or_else(|e| crate::views::matrix_language::function_row(source, params, e)).or_else(|e| crate::views::matrix_claims::settle(source, params, e)).or_else(|e| crate::numbered::settle(source, params, space, e, &go)).or_else(|e| crate::declare::sliced(source, e, space));
    crate::high_rows::settle(source, params, old, &go).inspect(|_| {
        crate::textbook::explain(source);
        crate::relation::closure::explain(source);
        crate::axioms::explain();
        crate::space::explain(params);
        crate::rings::explain(source, params);
        crate::groups::explain(params);
        crate::homotopy::explain(params);
        crate::views::quotient::sheet::explain(params);
        crate::views::operators::explain(params);
        crate::views::function_spaces::explain(params);
        crate::exterior::explain(source);
        crate::tensors::explain(source);
        crate::views::exterior::lay(source, params, space);
        crate::implicit_maps::explain();
        crate::generic::letters::mark(source);
    }).map_err(|e| crate::missing::explained(crate::views::hurried(source, e, cuts))).inspect_err(|err| note_row_names(source, err, params))
}

/// 行の誤りが決めていない名前の誤りなら、行の全体（Σ の中身・漸化式の右辺など）の決めていない名前も覚える（BF23）。
/// コンパイルは最初の名前で止まり、Σ の上限・数列の初項は式の一部だけを先に計算するので、そこで止まった名前しか分からない。
/// 束縛された名前（Σ の添字など）・定義の左辺の添字 n・仮引数・座標・媒介変数 t, u, v・角度 θ, φ（と、それを使う行の r）・
/// 定義した名前は数えない
fn note_row_names(source: &str, err: &str, params: &Params) {
    if crate::views::sde::is_equation(source) {
        return;
    }
    let Some(first) = err.strip_prefix("変数 '").and_then(|r| r.split_once('\'')).filter(|(_, r)| r.starts_with(" はここでは使えません")).map(|(n, _)| n)
    else {
        return;
    };
    let defined = crate::expand::names();
    let Ok(chains) = parse_system_with(source, &defined) else { return };
    let (mut vars, mut bound) = (Vec::new(), Vec::new());
    for chain in &chains {
        chain.exprs.iter().for_each(|e| e.collect_vars(&mut vars));
        // 定義の行の左辺: 数列 a_n の添字、関数 f(x, y) の仮引数
        match chain.exprs.as_slice() {
            [Expr::Index { index, .. }, _, ..] => index.collect_vars(&mut bound),
            [Expr::Apply { args, .. }, _, ..] => args.iter().for_each(|a| a.collect_vars(&mut bound)),
            _ => {}
        }
    }
    // = 0 の形の漸化式 `a_(n+2) - 5a_(n+1) + 6a_(n) = 0` の添字 n も（文書 21 の RD6。左辺の形と同じ）
    if let Some(row) = crate::expand::sequence_row(&chains) {
        if let Expr::Index { index, .. } = &row.lhs {
            index.collect_vars(&mut bound);
        }
    }
    let angles = vars.iter().any(|v| v == "theta" || v == "phi");
    vars.retain(|v| {
        !bound.contains(v)
            && !defined.contains(v)
            && coord_index(v).is_none()
            && !is_param_var(v)
            && !matches!(v.as_str(), "theta" | "phi")
            && !(angles && v == "r")
    });
    crate::eval::note_more_unknown(first, vars, params);
}

/// [`compile_with`] の中身
fn compile_row(source: &str, params: &Params, space: &Space) -> Result<Plot, String> {
    if let Some(why) = crate::antiderivatives::refused(source) {
        return Err(why);
    }
    let Some(_rewriting) = crate::depth::Rewriting::enter() else {
        return Err("この行の書き方を読めません（別の書き方に直しても、同じ形が残り続けます）。括弧・記号の書き間違いがないか見てください".into());
    };
    // 矢印の書き方の行 `@arrow f = ⦃…⦄`（latex.ts が `f: A → B, x ↦ 式` から作る。文書 13 の RL2）は、頭を外した集合の定義の行
    if let Some(body) = crate::expand::arrow_body(source) {
        let plot = compile_with(body, params, space)?;
        // 構造の間の写像 f: G → H なら、演算を保つか（文書 31 の LF6）
        crate::structure::maps::note(source, params);
        return Ok(plot);
    }
    // ベクトルで書いた連立の微分方程式 d/dt (x,y) = B(x,y)・u'(t) = Bu(t)
    if let Some((text, note)) = crate::views::matrix_values::flow(source, params) {
        let plot = compile_row(&text, params, space)?;
        note.iter().for_each(|n| crate::expand::add_note(n));
        return Ok(plot);
    }
    // 複素数の成分の行列・対称でない行列の順序の入った論理の文
    match crate::views::matrix_order::in_logic(source, params) {
        Some(Ok(text)) => return compile_row(&text, params, space),
        Some(Err(kind)) => {
            crate::expand::set_kind(kind);
            return Ok(Plot::Multi(Vec::new()));
        }
        None => {}
    }
    // y 以外の名前の未知関数 −u''=1, u(0)=0, u(1)=0 と、(pu')' の形（文書 36 の RG2）は、y の行に直してから読む
    // 「複素の時間でたどる」図（views/motion）は、書いた文字のまま
    if let Some(o) = crate::ode::prepared(source, params).filter(|_| !crate::views::settings().on("motion", false)).filter(|o| o.name == "y" || !crate::forms::read::differential_of(source, &o.name)) {
        let named = |s: String| if o.name == "y" { s } else { s.replace('y', &crate::expand::screen_name(&o.name)) };
        let mut plot = compile_row(&o.text, params, space).map_err(named)?;
        crate::forms::note_names(source, &crate::expand::current_defs().views.lines(), params);
        if let Plot::Ode(p) = &mut plot {
            p.boundary = p.boundary.take().map(named);
        }
        if o.name != "y" {
            crate::expand::add_note(&format!("{} を縦の軸（y）に描きます", crate::expand::screen_name(&o.name)));
        }
        return Ok(plot);
    }
    // y' = f(x, y), x ∈ [0, 3]（文書 33 の残りの組 2）: ∈ のある行は論理式の道へ行くので、微分方程式なら先に受ける
    if let Some(row) = Some(source).filter(|s| crate::parser::may_have_derivative(s)).and_then(crate::ode::opened_ranges) {
        if let Ok(Some(p)) = ode_line(&row, params, space) {
            return Ok(p);
        }
    }
    // 右辺が数だけの微分方程式 dy/dx = 2・dx/dt = 3 は、y を止めた微分 0 と比べる主張ではない（y' = 2 と同じ）
    if constant_slope(source, params) {
        if let Ok(Some(p)) = ode_line(source, params, space) {
            return Ok(p);
        }
    }
    // 波括弧の並びの定義の行 `A = ⦃1, 2, 3⦄`（latex.ts の印。文書 13 の FN0・D2）: 丸括弧の組の行 `A = (1, 2, 3)` とまったく同じに描く。
    // 組の行が何も描かない並び（成分が 4 つ以上の定義）・誤りになる並びだけは、説明を「有限集合（n 個）」にする（描く図形は無い）
    // 新しく打った行（文書 26 の D2）は、いつも集合（views/lines.rs）
    if let Some((name, vector, set)) = crate::expand::brace_list_line(source).filter(|_| !crate::views::lines::marked(&crate::views::settings()) && !crate::views::spread::wanted(&crate::views::settings())) {
        let finite = || crate::relation::enumerate(&set, params).filter(|_| crate::expand::brace_list(&name));
        return match compile_with(&vector, params, space) {
            Ok(p) => {
                if matches!(&p, Plot::Multi(v) if v.is_empty()) {
                    if let Some(items) = finite() {
                        crate::expand::set_kind(format!("有限集合（{} 個）", items.len()));
                    }
                }
                Ok(p)
            }
            Err(e) => match finite() {
                Some(items) => {
                    crate::expand::mark_def_line(&name, None);
                    crate::expand::set_kind(format!("有限集合（{} 個）", items.len()));
                    Ok(Plot::Multi(Vec::new()))
                }
                None => Err(e),
            },
        };
    }
    // 順序回路の状態遷移表 \operatorname{fsm}（文書 9 の SQ0）: 描く図形は無い。最小化と図は厳密値の道
    if let Some(body) = crate::exact::sequential::unwrap(source) {
        crate::expand::set_kind(crate::exact::sequential::kind_label(body)?);
        return Ok(Plot::Multi(Vec::new()));
    }
    // 論理回路の記法の行（⚙「ブール代数として読む」。文書 9 の BL1）: 描く図形は無い。答えは厳密値の道
    if let Some(inner) = crate::exact::bool_notation::unwrap(source) {
        let (label, name) = crate::exact::bool_notation::kind_label(inner)?;
        // 左辺のある行は定義の行（ほかの ⚙ の行から名前で使える。BL6）
        if let Some(name) = name {
            crate::expand::mark_def_line(&name, None);
        }
        crate::expand::set_kind(label);
        return Ok(Plot::Multi(Vec::new()));
    }
    // L システム（文書 3 の I0）: 規則の文字列に = , [ ] | を含むので、行を = などで分ける道より先に受ける
    if source.trim_start().starts_with("@lsystem") {
        return crate::lsystem::lsystem_line(source, params);
    }
    // 微分形式の積分 ∮_C ω と、数のベクトルの u∧v は、今までの書き方に直してから読む（文書 36 の RG2）
    crate::forms::picture::take();
    if let Some(text) = crate::forms::rewrite(source, params)? {
        let drawn = crate::forms::picture::take();
        let plot = compile_row(&text, params, space)?;
        // 値に直した行の図（文書 39 の WF5）
        crate::views::form_pictures::lay(source, drawn, params, space);
        return Ok(plot);
    }
    // 値としての ∧・∨・⊕・¬（文書 32 の BA1）は、0・1 の演算の呼び出しに書き直してから読む
    if let Some(text) = crate::value_logic::row(source, params)? {
        return compile_row(&text, params, space);
    }
    // 名前の集合の冪 A^2 は、直積 A×A に書き直してから読む
    if let Some(text) = crate::set_power::row(source, params) {
        return compile_row(&text, params, space);
    }
    // 集合の列の極限 lim A_n・A_∞ は、数の極限と分けて読む
    if let Some(text) = crate::set_limit::row(source, params) {
        return compile_row(&text, params, space);
    }
    // ほかの行が決めた集合の A = ∅ は、定義のやり直しでなく主張（文書 33 の TI11）。
    // 数直線の集合の図（views/lines.rs）も `A = ∅` を定義と読むので、それより先に
    if let Some(name) = source.trim().strip_suffix("=∅").map(str::trim) {
        let name = crate::expand::set_def_name(name);
        if crate::expand::set_def_written(&name).is_some_and(|s| s != crate::parser::SetE::Empty) {
            if let Some(p) = judged(&format!("¬(@exists(t∈{}) t∈{0})", crate::views::written(&name)), params) {
                return p;
            }
        }
    }
    // 分野ごとの見方の機能（文書 25）。**入口はここ 1 つ**で、どの行をどう読むかは views の表が決める
    let rest = |source: &str| -> Result<Plot, String> {
        if let Some(plot) = limit_line(source, params, space)? {
            return Ok(plot);
        }
        match compile_plain(source, params, space) {
            // 1 行に Σ^∞・広義積分だけを書いて値が出なかった行は、部分和・F(R) の極限として出す（文書 2 の X3。D10）
            Err(e) => match convergence_line(source, params) {
                Some(Ok(plot)) => Ok(plot),
                _ => Err(e),
            },
            ok => ok,
        }
    };
    // 積分・級数・極限の値の状態（文書 41 の CG3）: 上の道で決まらなかった行だけを受ける
    // 積分で決めた関数の積分（反転公式・畳み込みの積分）は、点ごとの近似より先に
    if source.contains("@int(") && source.contains('=') {
        if let Some(p) = crate::judge::value_row(source, params, true) {
            return p;
        }
    }
    let row = || match crate::views::row(source, params, space)? {
        crate::views::Next::No => rest(source),
        crate::views::Next::Done(plot) => Ok(plot),
        // 番号ごとの線（文書 28 の 2.3）
        crate::views::Next::Each { texts, _passed } => texts.iter().map(|t| rest(t)).collect::<Result<_, _>>().map(Plot::Multi),
        crate::views::Next::Pass { text, defines, _passed } => {
            let plot = rest(&text)?;
            // 機能が引き受けた行を今までの道で描いた: 定義の行の印が無ければ付ける
            if let (Some(name), None) = (defines, crate::expand::def_line()) {
                crate::expand::mark_def_line(&name, Some(plot.kind_label()));
            }
            Ok(plot)
        }
    };
    // どの道も終わってから（途中で偽にすると、$z$ を実数と読む道が、続けて別の答えを出す）
    missing_limit(source, crate::limits_state::row::settle(source, params, row()))
}

/// 負の番号の係数の行 `c_{-1} = 2`（ローラン級数の係数）: $c_1=2$ と同じスライダーの行
fn negative_term_line(source: &str, params: &Params) -> Option<Result<Plot, String>> {
    if !source.contains("_(-") {
        return None;
    }
    let chains = parse_system_with(source, &crate::expand::names()).ok()?;
    let [chain] = chains.as_slice() else { return None };
    let ([Rel::Eq], [left, right]) = (chain.rels.as_slice(), chain.exprs.as_slice()) else { return None };
    let name = crate::expand::negative_term(left)?;
    let mut used = Vec::new();
    right.collect_vars(&mut used);
    if used.iter().any(|v| coord_index(v).is_some()) {
        return None;
    }
    Some(crate::expand::number_value(right, params).and_then(|v| v.ok_or_else(|| format!("{} の値は、数にしてください", crate::expand::screen_name(&name)))).and_then(|v| param(&name, &v, params)))
}

/// 座標を使う初項の行 `z_0 = x + iy`（文書 3 の F0・D2）: escape・項から使われる初項の定義で、行そのものは描かない
fn coordinate_start_line(source: &str) -> Option<Plot> {
    let (lhs, _) = source.split_once('=')?;
    if !lhs.trim().chars().all(|c| c.is_alphanumeric() || "_(){} ".contains(c)) {
        return None;
    }
    let chains = parse_system_with(source, &crate::expand::names()).ok()?;
    let [chain] = chains.as_slice() else { return None };
    if chain.rels != [Rel::Eq] {
        return None;
    }
    let (name, k) = match &chain.exprs[0] {
        Expr::Var(v) => {
            let split = v.char_indices().nth(1).map(|(i, _)| i)?;
            (v[..split].to_string(), v[split..].parse::<i64>().ok()?)
        }
        Expr::Index { name, index } => match **index {
            Expr::Num(k) if k.fract() == 0.0 && k.abs() < 1e15 => (name.clone(), k as i64),
            _ => return None,
        },
        _ => return None,
    };
    let coordinates = chain.exprs[1].uses_var("x") || chain.exprs[1].uses_var("y") || chain.exprs[1].uses_var("z");
    (coordinates && crate::expand::coordinate_start_defined(&name, k)).then(|| {
        crate::expand::mark_def_line(&name, None);
        crate::expand::set_kind(format!("初項 {name}_{k}（座標を使う）"));
        Plot::Multi(Vec::new())
    })
}

/// 引数の値が決まらないために数えられないときの誤り
const COUNT_NEEDS_VALUE: [&str; 3] = ["決められません", "値が決まらない", "はここでは使えません"];

/// [`compile_with`] の、極限だけの行より後の道
fn compile_plain(source: &str, params: &Params, space: &Space) -> Result<Plot, String> {
    let out = compile_plain_row(source, params, space);
    // 集合の定義の後ろにカンマで式を並べた行 `B_1 = ⦃…⦄, B̄_∞(0, 1)`（文書 21 の RD3 の 369）: 字句の誤り「ここに値が必要です」でなく、行を分ける案内
    match out {
        Err(e) if e.starts_with("ここに値が必要") && set_definition_with_items(source) => {
            Err("集合の定義は、1 行に 1 つだけ書いてください（カンマの後ろの式は、行を分けてください）".into())
        }
        Err(e) if e.starts_with("ここに値が必要") => Err(crate::numbered::unsettled(source, params).unwrap_or(e)),
        // 逆像の上の和の定義 w(u, v) = Σ_{F(x,y)=(u,v)} … は、点 w(3, 4) の値には使える
        Err(e) if e.contains(crate::discrete::real_index::OUTSIDE) => match crate::claim::waiting_definition(source) {
            Some(name) => {
                crate::expand::mark_def_line(&name, None);
                crate::expand::set_kind(format!("{name} の定義（引数に数を入れると値が決まります）"));
                Ok(Plot::Multi(Vec::new()))
            }
            None => Err(e),
        },
        // 個数の定義の行 c(n) = |{k ∈ ℕ ∣ k² ≤ n}| は、曲線には描けなくても、c(20) の値には使える
        Err(e) if COUNT_NEEDS_VALUE.iter().any(|w| e.contains(w)) => match crate::claim::counting_definition(source) {
            Some(name) => {
                crate::expand::mark_def_line(&name, None);
                crate::expand::set_kind(format!("{name} の定義（引数に数を入れると数えます）"));
                Ok(Plot::Multi(Vec::new()))
            }
            None => Err(e),
        },
        out => out,
    }
}

/// ∀・∃ の文と、名前を付けた文の答え（[`crate::judge::statement_row`]）。答えには式が残らないので、使ったスライダーをここで数える
/// （数えないと、スライダーを動かしても行が計算し直されず、前の値の答えが残る。文書 31 の LF8）
pub(crate) fn judged(source: &str, params: &Params) -> Option<Result<Plot, String>> {
    let out = crate::judge::statement_row(source, params)?;
    note_statement(source, params);
    Some(out)
}

fn note_statement(source: &str, params: &Params) {
    if let Ok(f) = crate::parser::parse_formula(source, &crate::expand::names()) {
        crate::expand::note_reached(&f, params);
    }
}

/// 勾配・偏微分・極限の値の主張を「かつ」でつないだ行 $f(0,0)=0\land\nabla f(0,0)=(0,0)$（特異点の定義）: 1 つずつの真偽から答える。
/// 1 つでも真偽の決まらない所（座標の式など）があれば None（今までの道で）
fn joined_claims(source: &str, params: &Params, space: &Space) -> Option<Plot> {
    if !source.contains('∧') || !source.contains('@') || source.contains(['∨', '¬', '⇒', '⇔', '⊕']) || ["@forall", "@exists", "@unique"].iter().any(|q| source.contains(q)) {
        return None;
    }
    let parts = crate::views::set_of_sets::split(source, |c| c == '∧');
    if parts.len() < 2 {
        return None;
    }
    let mut wrong = None;
    for (k, part) in parts.into_iter().enumerate() {
        let part = part.trim();
        let kind = crate::expand::isolated(|| {
            let plot = compile_undeclared(part, params, space).ok()?;
            Some(crate::expand::kind_label().unwrap_or_else(|| plot.kind_label()))
        })?;
        if kind.starts_with("成り立たない（偽）") {
            wrong = wrong.or(Some(k + 1));
        } else if !kind.starts_with("成り立つ（真）") {
            return None;
        }
    }
    crate::expand::set_kind(match wrong {
        Some(k) => format!("成り立たない（偽）。{k} つ目の式が成り立ちません"),
        None => "成り立つ（真）".into(),
    });
    Some(Plot::Multi(Vec::new()))
}

/// 「極限 = 値」と書いた主張で、極限が存在しないと分かったときは、誤りでなく偽（1 変数の極限と同じ答え方）
fn missing_limit(source: &str, out: Result<Plot, String>) -> Result<Plot, String> {
    let why = match &out {
        Err(e) if e.starts_with("極限は存在しません") => e.strip_prefix("極限は存在しません").unwrap_or("").to_string(),
        _ => return out,
    };
    let sides = crate::views::set_of_sets::split(source, |c| c == '=');
    let limit = |s: &str| ["@lim(", "@mlim("].iter().any(|h| s.trim_start().starts_with(h));
    // z = lim … はグラフの行、L = lim … は名前を決める行で、主張ではない
    let named = |s: &str| crate::generic::Scan::new(s).is_some_and(|s| s.len_tokens() == 1 && !s.names().is_empty());
    if sides.len() != 2 || sides.iter().any(|s| named(s)) || !(limit(sides[0]) || limit(sides[1])) || source.contains(['≠', '∧', '∨', '⇒', '⇔', '¬']) {
        return out;
    }
    crate::expand::set_kind(format!("成り立たない（偽）: 極限は存在しません{why}"));
    Ok(Plot::Multi(Vec::new()))
}

fn compile_plain_row(source: &str, params: &Params, space: &Space) -> Result<Plot, String> {
    FIELD_ROW.with(|f| f.set(false));
    VECTOR_ROW.with(|f| f.set(false));
    INTEGRAL_VALUE_ROW.with(|f| f.set(false));
    let written = crate::parser::tokenize(source).unwrap_or_default().into_iter().filter_map(|t| if let crate::parser::Tok::Var(v) = t.tok { Some(v) } else { None });
    WRITTEN_VARS.with(|w| *w.borrow_mut() = written.filter(|v| is_param_var(v)).collect());
    if let Some(p) = coordinate_start_line(source) {
        return Ok(p);
    }
    if let Some(p) = negative_term_line(source, params) {
        return p;
    }
    crate::views::matrix_language::begin(source);
    // 数の行列の等式・正定値の順序
    if let Some(p) = crate::views::matrix_rows::row(source, params) {
        return p.map(|()| Plot::Multi(Vec::new()));
    }
    // 固有方程式 det(A − λI) = 0 と、座標の名前の関数 x(r, θ) = …（文書 35 の DT2）
    if let Some(p) = crate::views::matrix_words::unknown_row(source, params).or_else(|| crate::views::coordinate_functions::row(source, params)) {
        return p.map(|()| Plot::Multi(Vec::new()));
    }
    // 極限で確かめる主張（漸近等価・一様収束・収束の矢印）と、集合の包含の主張（文書 21 の RD14・D20・D23）。
    // どちらも今までの道では読めなかった行（@asymp・@unif・@tends、括弧の外の ⊆ など）だけを受ける
    if let Some(p) = crate::claim::limit_claim_row(source, params).or_else(|| crate::claim::far_end_row(source, params)) {
        return p;
    }
    // 主値の対数の入った、複素数の文字の等式 e^(Log z) = z
    if let Some(p) = crate::claim::principal::row(source, params) {
        return p;
    }
    // ℚ・分数の格子・番号の消せる ⋃ の包含（図は描けなくても、真偽は決まる。文書 34 の NS2）
    if let Some(p) = crate::logic::inclusion::row(source, params) {
        return p;
    }
    if let Some(p) = crate::claim::subset_row(source, params) {
        return p;
    }
    if let Some(p) = divides_row(source, params) {
        return p;
    }
    // 境界・縁の上の積分の向きの矢印（文書 11 の BD7）。中の ∈・∂ は積分の範囲なので、論理式の道より先に受ける
    if source.trim_start().starts_with("@orient(") {
        return orient_line(source, params);
    }
    // 同値類 [a]_R の行・定義の行 C = [a]_R（文書 13 の QT0）
    if let Some(p) = class_line(source, params, space)? {
        return Ok(p);
    }
    // 順序の行 ub(S)・maximal(S)・sup S など（文書 13 の PO0）
    if let Some(p) = order_line(source, params, space)? {
        return Ok(p);
    }
    // 座標の無い ∀・∃ の文は、真か偽かを答える（文書 31 の LF2）
    // 値としての ∧・∨ を使う有限の範囲の文は、全部の組で調べる（文書 32 の BA1。ほかの文は、今までの判定が決められないときだけ）
    let open = || crate::expand::kind_label().is_some_and(|k| k.contains("決められません"));
    if let Some(p) = crate::value_logic::finite::statement(source, params, false) {

        return p;
    }
    if let Some(p) = judged(source, params) {
        return if open() { crate::value_logic::finite::statement(source, params, true).unwrap_or(p) } else { p };
    }
    // ∃・∀（計画 M12）。中身の ∧・∨ は作用域の中の論理なので、論理式の道より先に受ける（文書 13 の RL0。#145）
    if let Some(p) = quantified(source, params, space)? {
        return Ok(p);
    }
    // 主張の行（定数の関係の真偽・恒等式の並び・≈。文書 21 の RD8）: 連立方程式として解く前に読み分ける。
    // 定数の ≠（`1 ≠ 2`）も主張なので、論理式の道より先に見る
    // ただし = 0 の形の漸化式・同じ行の初項の行（文書 21 の RD6）は、添字 n と同じ名前のスライダーがあっても数列の定義（主張にしない）
    if source.contains("_(") {
        let new_form = parse_system_with(source, &crate::expand::names()).ok().and_then(|c| crate::expand::sequence_row(&c)).is_some_and(|r| r.solved || !r.starts.is_empty());
        if new_form {
            if let Some(p) = sequence_line(source, params, space)? {
                return Ok(p);
            }
        }
    }
    // 上限・最大の値の等式は、まず定義どおりの文で正確に調べる（文書 33 の TI11）
    if let Some(p) = crate::judge::extreme_row(source, params) {
        note_statement(source, params);
        return p;
    }
    // Σ F_n/2ⁿ = 2・lim (Pⁿ)₁₂ = 1/6 は、漸化式から分数で
    if let Some(p) = crate::judge::endless_row(source, params) {
        return p;
    }
    // |ℕ| = 3 など、要素の数を比べられない等式（文書 33 の TI13）
    // 個数で決めた関数の行 f(n) = #{k ≤ n ∣ …} は、比べる文でない（n の値が無いので、有限かは分からない）
    if let Some(e) = crate::claim::size_refusal(source).filter(|_| crate::parser::definition_head(source).is_none()) {
        return Err(e);
    }
    if let Some(p) = crate::claim::claim_row(source, params, space) {
        // 入れ子の積分は、内側を文字の式に直してから
        if p.is_err() || crate::expand::kind_label().is_some_and(|k| k.contains("決められません") || k.contains("すべてで成り立つかは")) {
            if let Some(q) = crate::judge::value_row(source, params, false) {
                return q;
            }
        }
        return p;
    }
    // 近似の積分が収束せず、値の決まらなかった等式も
    if source.contains("@int(") && source.contains('=') {
        if let Some(q) = crate::judge::value_row(source, params, false) {
            return q;
        }
    }
    // 論理・集合の記号があれば、論理式として描く（計画 M11）。
    // ただし積分する領域の条件（@intset(…) の中の ∧・∨・¬）は、その積分の中だけの記号なので数える所に入れない（#114）
    if let Some(p) = crate::judge::joined_row(source, params).or_else(|| joined_claims(source, params, space).map(Ok)) {
        return p;
    }
    if logic_line(source) && !direct_sum_row(source) && !cases_definition_row(source) && !set_value_row(source) && !crate::views::measure::value_row(source) {
        let out = compile_logic(source, params, space);
        // 座標の無い文（1+1=2 ∧ 2+2=4 ∧ 3+3=7）が成り立たないときは、空集合でなく偽
        if source.contains('∧') && matches!(&out, Ok(Plot::Multi(v)) if v.is_empty()) && crate::expand::notes().iter().any(|n| n == "空集合") {
            let plain = crate::parser::parse_formula(source, &crate::expand::names()).is_ok_and(|f| {
                let mut free = Vec::new();
                f.collect_vars(&mut free);
                // 式に開いても座標が出てこないか（集合の名前 A だけの部分は、図形）
                let fixed = |v: &String| {
                    let mut inner = vec![v.clone()];
                    if let Ok(e) = crate::expand::expand(&Expr::Var(v.clone()), params) {
                        e.collect_vars(&mut inner);
                    }
                    inner.iter().all(|v| params.contains_key(v) || coord_index(v).is_none())
                };
                matches!(&f, crate::parser::Formula::And(p) if !p.iter().any(|p| matches!(p, crate::parser::Formula::Set(_)))) && free.iter().all(fixed)
            });
            if plain {
                let kept: Vec<String> = crate::expand::notes().into_iter().filter(|n| n != "空集合").collect();
                crate::expand::clear_notes();
                kept.iter().for_each(|n| crate::expand::add_note(n));
                crate::expand::set_kind("成り立たない（偽）".into());
            }
        }
        return out;
    }
    // 逆関係・合成・像・逆像の行 R^(-1)・S ∘ R・f[A]・T = S ∘ R（文書 13 の RL4）
    if let Some(p) = derived_set_line(source, params, space)? {
        return Ok(p);
    }
    // 番号・点ごとの集合の 1 つだけの行 F_2・F(b)・conj(F_2)（文書 26 の SN16）
    if let Some(set) = crate::views::families::alone(source) {
        return compile_formula(&crate::parser::Formula::Set(set), params, space);
    }
    let name = source.trim().trim_start_matches('{').trim_end_matches('}');
    // 波括弧の並びで定義した名前だけの行は、今までどおり組（点・ベクトル）の行（文書 13 の FN0・D2）
    if let Some(set) = crate::expand::set_def(name).filter(|_| !crate::expand::brace_list(name)) {
        return compile_formula(&crate::parser::Formula::Set(set), params, space);
    }
    // 閉包・内部・外部の、論理・集合の記号の無い行 @cl(A)・conj(A)・A^(°)（文書 11 の BD3）
    if let Some(p) = topology_line(source, params, space)? {
        return Ok(p);
    }
    // 直交 u ⟂ v（u · v = 0）・平行 u ∥ v（u × v = 0）。計画 M13
    if let Some(p) = perp_line(source, params, space)? {
        return Ok(p);
    }
    // フーリエ級数の部分和で始まる、= の無い行（文書 4 の E0）: 1 変数の関数のグラフ y = S_N(x) として描く
    // （= の無い x の式は、2D 表示では z = f(x, y) の塗り分けになるため）
    if source.trim_start().starts_with("@fourier") && !source.contains('=') {
        let shown = space.shown();
        return compile_with(&format!("{} = {source}", shown[1]), params, space);
    }
    if source.trim_start().starts_with("@cobweb") {
        return cobweb_line(source, params);
    }
    if let Some((head, _)) = source.split_once('(') {
        match head.trim() {
            "@orbit" | "@orbitpoints" => return orbit_line(source, params),
            "@escape" => return crate::fractal::escape_line(source, params, space),
            // ニュートン法の図（文書 3 の F3）
            "@newton" => return crate::fractal::newton_line(source, params, space),
            // 反復の写像で点の群を動かす（文書 3 の F5）
            "@iterate" => return crate::fractal::iterate_line(source, params, space),
            // 収束で塗る一般の反復（文書 3 の F6 の 3）
            "@converge" => return crate::fractal::converge_line(source, params, space),
            // IFS（文書 3 の I1）
            "@ifs" => return crate::ifs::ifs_line(source, params),
            "@recurrence" => return recurrence_line(source, params),
            "@bifurcation" => return bifurcation_line(source, params),
            "@apollonius" => return apollonius_line(source, params),
            // 3D のフラクタル（文書 3 の I3）
            "@menger" | "@mandelbulb" => return crate::fractal3d::distance_line(source, params),
            "@weierstrass" => return weierstrass_line(source, params, space),
            "@conformal" => return conformal_line(source, params),
            // 線形写像の行（文書 14 の LX1）
            "@linear" => return linear_line(source, params, space),
            "@epicycles" => return epicycles_line(source, params),
            // 軌跡（文書 6 の L2）
            "@locus" => {
                if let Some(p) = crate::locus::locus_line(source, params, space)? {
                    return Ok(p);
                }
            }
            // 包絡線（文書 6 の L6）
            "@envelope" => {
                if let Some(p) = crate::locus::envelope_line(source, params, space)? {
                    return Ok(p);
                }
            }
            "@surface" => return surface_line(source, Some((params, space))),
            "@surfacetext" => return surface_line(&source.replacen("@surfacetext", "@surface", 1), None),
            "@tube" | "@lk" => return knot_line(source, params, space),
            // 双曲幾何の測地線・線分・多角形・円（文書 3 の Y0）
            "@hline" | "@hseg" | "@hpolygon" | "@hcircle" => return crate::hyperbolic::hyperbolic_line(source, params),
            // 敷き詰め {p, q}（文書 3 の Y1。2D は画素ごとの図、3D は辺の線）
            "@tiling" => return crate::hyperbolic::tiling_line(source, params),
            _ => {}
        }
    }
    // 数列の定義の行（計画 M10）
    if let Some(p) = sequence_line(source, params, space)? {
        return Ok(p);
    }
    // 終わりの無いリストだけの行 [1, 4, 9, …]（文書 19 の D10）
    if let Some(p) = infinite_list_line(source, params)? {
        return Ok(p);
    }
    // 常微分方程式（計画 M9）
    if let Some(p) = ode_line(source, params, space)? {
        return Ok(p);
    }
    // 停留点 `@crit f` だけの行（計画 N4 の前半）
    if let Some(p) = critical_line(source, params, space)? {
        return Ok(p);
    }
    // 行列を描く行（ker・Im・行列式だけの行・行列だけの行・行列やベクトルの定義。計画 M7）
    if let Some(p) = matrix_line(source, params, space)? {
        return Ok(p);
    }
    let definition = definition_source(source, params, space);
    // 定義の行（`v = (1, 2)` など）は値を出さない（パラメータの定義 `a = 2` と同じく、値は定義の側にある）
    let is_def = definition.is_some();
    let chains = match definition {
        // 定義の行: 描く形の式に置き換えて展開する（描けない定義は、図形なし）
        Some(Some(mut chains)) => {
            // 引数が Σ・Π の範囲に入る定義（S(n, k) = Σ_{j=0}^{k} …）は、整数の引数でしか値が無いので描かない（文書 21 の RD4。
            // 前は内部の名前の誤り「変数 '#1' はここでは使えません」）。S(5, 2) のように数を入れた呼び出しは、ほかの行で使える
            let shown = space.shown();
            let integer_only = |e: &str| shown.iter().any(|c| ["Σ", "Π"].iter().any(|s| e.starts_with(&format!("{s} の範囲に {c} は使えません"))));
            for chain in &mut chains {
                for e in &mut chain.exprs {
                    *e = match crate::expand::expand(e, params) {
                        Err(err) if integer_only(&err) => {
                            if let Some(name) = crate::expand::def_line() {
                                crate::expand::mark_def_line(&name, Some("引数が Σ・Π の範囲なので、整数の引数でだけ使えます。描きません".into()));
                            }
                            return Ok(Plot::Multi(Vec::new()));
                        }
                        r => r?,
                    };
                    // 端に引数の入る Σ・Π でも、整数の所にしか値が無い（$(-1)^{k-j}$ など）なら、描くものが無い
                    if crate::expand::ends::only_at_integers(e, params) {
                        if let Some(name) = crate::expand::def_line() {
                            crate::expand::mark_def_line(&name, Some("引数が Σ・Π の範囲なので、整数の引数でだけ使えます。描きません".into()));
                        }
                        return Ok(Plot::Multi(Vec::new()));
                    }
                }
            }
            chains
        }
        Some(None) => {
            if let Some(err) = value_definition_error(source, params) {
                return Err(err);
            }
            return Ok(Plot::Multi(Vec::new()));
        }
        None => {
            if field_operator_row(source, params, space) {
                FIELD_ROW.with(|f| f.set(true));
            }
            let (chains, found) = parse_expanded_forms(source, params)?;
            // 2 次形式 x^T A x = c（文書 14 の LX10）: 種類の文と主軸
            note_quadratic_form(&chains, &found, params, space);
            chains
        }
    };
    // 整数の点でしか値の無い式（$y=\varphi(x)$・$f(n)=\sum_{d\mid n}d$）は、整数の点で描く（文書 36 の RG3）
    if let Some(p) = lattice_points(&chains, params, space, is_def) {
        return Ok(p);
    }
    // = の無い 1 つの式は、定数なら値を出す（文書 2 の V0。定数かどうかは lib.rs の plot が value::of_exprs で決める）
    let lone = |cs: &[crate::parser::Chain]| match cs {
        [c] if !is_def && c.rels.is_empty() && c.exprs.len() == 1 => Some(c.exprs[0].clone()),
        _ => None,
    };
    // 数だけの等式の並び（成分に分けたベクトルの等式 Av = iv も）は、図でなく真偽
    if !is_def {
        if let Some(p) = constant_equations(source, &chains, params) {
            return Ok(p);
        }
    }
    // ± があれば、符号を +1 と −1 にした 2 つの図形（全部の ± がそろって動く）
    let pm = crate::expand::PM_SIGN;
    if chains.iter().any(|c| c.exprs.iter().any(|e| e.uses_var(pm))) {
        let mut plots = Vec::with_capacity(2);
        let mut values = Vec::new();
        for s in [1.0, -1.0] {
            let mut cs = chains.clone();
            for c in &mut cs {
                for e in &mut c.exprs {
                    *e = e.substitute(&|v: &str| (v == pm).then_some(Expr::Num(s)));
                }
            }
            values.extend(lone(&cs));
            plots.push(compile_chains(cs, params, space)?);
        }
        if values.len() == 2 {
            crate::value::remember(values);
        }
        if plots.iter().any(|p| matches!(p, Plot::Param { .. })) {
            return Err("± はパラメータの定義には使えません".into());
        }
        return Ok(Plot::Multi(plots));
    }
    // 座標に値としての ∧・∨・⊕・¬ を使う行は、0・1 の点を調べて点で描く（文書 32 の BA1）
    if let Some(p) = crate::value_logic::draw::chains(&chains, params, space)? {
        return Ok(p);
    }
    if let Some(e) = lone(&chains) {
        crate::value_logic::explain_value(&e, params);
        // 積分で始まる値だけの行（文書 21 の D11）: 座標を使わなければ、平面を描かない印を立てる（値・使うスライダーは今までどおり）
        let head = source.trim_start();
        if ["@int(", "@intset(", "@pvint(", "@fpint(", "@tsint(", "@qint("].iter().any(|h| head.starts_with(h)) {
            let mut vars = Vec::new();
            e.collect_vars(&mut vars);
            let shown = space.shown();
            INTEGRAL_VALUE_ROW.with(|f| f.set(!vars.iter().any(|v| shown.contains(v) || coord_index(v).is_some_and(|k| k < space.dims))));
        }
        // 打ち消し合って f64 の桁が足りない定数（$g(x)=\sum_k(-1)^k\binom{70}{k}x^k$ の $g(1)$）は、分数で計算した値の行にする
        if let Some(v) = crate::value::mended(&e, source, params).or_else(|| crate::value::sharper(&e, source, params).map(Expr::Num)) {
            let mut used = Vec::new();
            e.collect_vars(&mut used);
            used.iter().filter(|n| params.contains_key(*n)).for_each(|n| crate::expand::note_params(&[n.clone()]));
            crate::value::remember(vec![v.clone()]);
            let mut chains = chains;
            chains[0].exprs[0] = v;
            return compile_chains(chains, params, space);
        }
        if crate::value::short_of_digits(&e, params) {
            crate::expand::mark_numeric();
        }
        crate::value::remember(vec![e]);
    }
    compile_chains(chains, params, space)
}

/// 座標の無い等式 2 本以上（ベクトルの等式を成分に分けたもの・カンマで並べた等式）の真偽。1 つでも決められなければ None
fn constant_equations(source: &str, chains: &[crate::parser::Chain], params: &Params) -> Option<Plot> {
    let mut pairs: Vec<(&Expr, &Expr)> = Vec::new();
    for w in chains.iter().flat_map(|c| c.exprs.windows(2)) {
        match (&w[0], &w[1]) {
            (Expr::Tuple(a), Expr::Tuple(b)) if a.len() == b.len() => pairs.extend(a.iter().zip(b)),
            (a, b) => pairs.push((a, b)),
        }
    }
    if pairs.len() < 2 || source.contains("@cases") || !chains.iter().all(|c| !c.rels.is_empty() && c.rels.iter().all(|r| *r == Rel::Eq)) {
        return None;
    }
    let mut used = Vec::new();
    chains.iter().flat_map(|c| &c.exprs).for_each(|e| e.collect_vars(&mut used));
    // スライダーだけの辺 a = 2, b = 3 は、値を決める行
    if used.iter().any(|v| !params.contains_key(v)) || pairs.iter().any(|(l, r)| matches!(l, Expr::Var(_) | Expr::Tuple(_) | Expr::Matrix { .. }) || matches!(r, Expr::Tuple(_) | Expr::Matrix { .. })) {
        return None;
    }
    let mut wrong = None;
    for (k, (l, r)) in pairs.iter().enumerate() {
        if !crate::belongs::equal(l, r, params)? && wrong.is_none() {
            wrong = Some(k + 1);
        }
    }
    crate::expand::note_params(&used);
    let when = crate::claim::when_text(&crate::expand::used_params(), params);
    crate::expand::set_kind(match wrong {
        None => format!("成り立つ（真）{when}"),
        Some(k) if chains.len() == 1 || source.matches('=').count() == 1 => format!("成り立たない（偽）{when}。{k} つ目の成分が違います"),
        Some(k) => format!("成り立たない（偽）{when}。{k} つ目の等式が成り立ちません"),
    });
    Some(Plot::Multi(Vec::new()))
}

/// 行が「名前 = ⦃…⦄」の後ろに、括弧の外のカンマで式を並べた形か（文書 21 の RD3）
fn set_definition_with_items(source: &str) -> bool {
    let Some((lhs, rhs)) = source.split_once('=') else { return false };
    let lhs = lhs.trim();
    if lhs.is_empty() || !lhs.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '{' | '}')) {
        return false;
    }
    let rhs = rhs.trim_start();
    if !rhs.starts_with('⦃') {
        return false;
    }
    let mut depth = 0;
    for (k, c) in rhs.char_indices() {
        match c {
            '⦃' => depth += 1,
            '⦄' => {
                depth -= 1;
                if depth == 0 {
                    return rhs[k + c.len_utf8()..].trim_start().starts_with(',');
                }
            }
            _ => {}
        }
    }
    false
}

/// 向きの矢印の行 `@orient(範囲; 印)(中身)`（文書 11 の BD7。画面が「∫ 積分を描く」の図に添える行）。`@intset` と同じ式を、
/// 境界・縁の上の積分が値の代わりに点と向きを集める状態で展開する（値と同じ点・同じ向きの符号・`{rev}` の反転）。
/// 中身は使わない。境界・縁の上の積分でなければ、矢印は 0 本
fn orient_line(source: &str, params: &Params) -> Result<Plot, String> {
    let text = source.replace("@orient(", "@intset(");
    crate::expand::begin_orientation();
    let expanded = parse_expanded(&text, params);
    let samples = crate::expand::take_orientation();
    expanded?;
    let curves = samples.iter().any(|s| !s.surface);
    let surfaces = samples.iter().any(|s| s.surface);
    crate::expand::set_kind(
        match (curves, surfaces) {
            (true, true) => "向きの矢印（縁を回る向きと、曲面の法線）",
            (true, false) => "向きの矢印（境界を回る向き）",
            (false, true) => "向きの矢印（境界の曲面の外向きの法線）",
            (false, false) => "向きの矢印（境界・縁の上の積分ではないので、矢印はありません）",
        }
        .into(),
    );
    Ok(Plot::Oriented { samples })
}

/// 極限だけの行には、極限の判定と関数のグラフを出す。
/// 座標を使う極限（$\lim_{t\to x}$・$\lim_{h\to0}\frac{f(x+h)-f(x)}{h}$。文書 2 の X7）は、座標の関数としてふつうの式の道で描く:
/// 3D は「縦 = 式」の曲面。2D で横の座標だけを使うなら曲線 y = f(x)（= の無い式は 2D では塗り分けになるため、フーリエ級数の行と同じく y = を足す）
fn limit_line(source: &str, params: &Params, space: &Space) -> Result<Option<Plot>, String> {
    let start = source.trim_start_matches(|c: char| c.is_whitespace() || c == '(');
    // 入れ子の …（√(2 + √(2 + ⋯))）は数列の極限 @seqlim(m, ∞) に書き直される（文書 19 の EL3）
    // 周期の上線の連分数 `[1; conj(2) ]`（… が無くても同じ形に書き直される。EL6）
    let dots = ['…', '⋯', '⋱'].iter().any(|&c| source.contains(c)) || source.contains("...") || (source.contains('[') && source.contains(';'));
    if !start.starts_with("@lim") && !start.starts_with("@seqlim") && !start.starts_with("@mlim") && !dots {
        return Ok(None);
    }
    let Ok(chains) = parse_system_with(source, &crate::expand::names()) else { return Ok(None) };
    let [chain] = chains.as_slice() else { return Ok(None) };
    let ([], [Expr::Binder { op, var, args, body }]) = (chain.rels.as_slice(), chain.exprs.as_slice()) else { return Ok(None) };
    if op == crate::parser::MLIM {
        return multi_limit_line(source, var, args, body, params, space);
    }
    if op == crate::parser::PLIM {
        return preimage_limit_line(var, args, body, params, space).map(Some);
    }
    if !matches!(op.as_str(), "lim" | "seqlim") {
        return Ok(None);
    }
    // 数論の関数は、証明された定理の主な項に（遠くの点での個数の数え上げを何度もしない。文書 36 の RG9）
    let main = crate::views::landau::theorems::main_part(var, args, body, params);
    match crate::expand::limit_line(op, var, args, main.as_ref().unwrap_or(body), params)? {
        crate::expand::LimitLine::Panel(graph, mut report) => {
            // 切り捨てをそばの値に替えた中身は、左右の極限にだけ使う。図の曲線と f(a) は、書いた中身のまま
            let written = main.as_ref().filter(|_| crate::limit::steps::has_steps(body, var, params)).map(|_| crate::expand::limit_line(op, var, args, body, params));
            if let Some(Ok(crate::expand::LimitLine::Panel(graph, own))) = written {
                report.defined = own.defined;
                report.lesson = own.lesson;
                return Ok(Some(Plot::Limit { graph, report }));
            }
            Ok(Some(Plot::Limit { graph, report }))
        }
        crate::expand::LimitLine::Vector(v) => Ok(Some(Plot::VectorLimit(v))),
        crate::expand::LimitLine::Pointwise(names) => {
            // 表示中の座標のうち、横の座標だけを使うか（表示していない座標・外の極限の変数などは数えない）
            let shown = space.shown();
            let uses = |k: usize| names.iter().any(|n| *n == shown[k]);
            if flat_view() && space.coord_names.is_none() && uses(0) && !uses(1) && !uses(2) {
                return compile_with(&format!("{} = {source}", shown[1]), params, space).map(Some);
            }
            Ok(None)
        }
    }
}

/// 多変数の極限だけの行（文書 2 の X0）: 経路ごとの判定のパネルと図。3D 表示の 2 変数の極限は、元の関数の曲面
/// （極限の変数を表示中の横・奥の座標にした陽関数。回転・座標系・座標の複素数化をしていないときだけ）も描く。
/// 座標を使う多変数の極限（点ごとの極限。X7 の 5）は、1 変数の極限と同じく座標の関数としてふつうの式の道で描く
fn multi_limit_line(source: &str, var: &str, args: &[Expr], body: &Expr, params: &Params, space: &Space) -> Result<Option<Plot>, String> {
    match crate::expand::multi_limit_line(var, args, body, params)? {
        crate::expand::MultiLine::Panel(panel) => {
            let plain = space.rotation_matrix().is_none() && !space.complex_coords && space.coord_names.is_none();
            let surface = if panel.locals.len() == 2 && !flat_view() && plain {
                let shown = space.shown();
                let at = |name: &str| panel.locals.iter().position(|l| l == name).map(|i| Expr::Var(shown[i].clone()));
                let height = panel.expr.substitute(&at);
                let chain = crate::parser::Chain { exprs: vec![Expr::Var(shown[2].clone()), height], rels: vec![Rel::Eq], pos: vec![0, 0] };
                compile_chains(vec![chain], params, space).ok().filter(|p| matches!(p, Plot::Explicit { .. })).map(Box::new)
            } else {
                None
            };
            let panel = *panel;
            Ok(Some(Plot::MultiLimit(Box::new(crate::multilimit::MultiLimit { report: panel.report, body: panel.body, surface, own_paths: crate::views::approach::drawn() }))))
        }
        crate::expand::MultiLine::Vector(v) => Ok(Some(Plot::VectorLimit(v))),
        crate::expand::MultiLine::Pointwise(names) => {
            let shown = space.shown();
            let uses = |k: usize| names.iter().any(|n| *n == shown[k]);
            if flat_view() && space.coord_names.is_none() && uses(0) && !uses(1) && !uses(2) {
                return compile_with(&format!("{} = {source}", shown[1]), params, space).map(Some);
            }
            Ok(None)
        }
    }
}

/// → の左が式の極限だけの行（文書 2 の X5）: 行き先ごとの判定のパネルと図。3D 表示の 2 変数は、中身の曲面
/// （極限の変数を表示中の横・奥の座標にした陽関数。回転・座標系・座標の複素数化をしていないときだけ）も描く
fn preimage_limit_line(var: &str, args: &[Expr], body: &Expr, params: &Params, space: &Space) -> Result<Plot, String> {
    let panel = *crate::expand::preimage_limit_line(var, args, body, params)?;
    let mut limit = panel.limit;
    let plain = space.rotation_matrix().is_none() && !space.complex_coords && space.coord_names.is_none();
    if panel.locals.len() == 2 && !flat_view() && plain {
        let shown = space.shown();
        let at = |name: &str| panel.locals.iter().position(|l| l == name).map(|i| Expr::Var(shown[i].clone()));
        let height = panel.expr.substitute(&at);
        let chain = crate::parser::Chain { exprs: vec![Expr::Var(shown[2].clone()), height], rels: vec![Rel::Eq], pos: vec![0, 0] };
        limit.surface = compile_chains(vec![chain], params, space).ok().filter(|p| matches!(p, Plot::Explicit { .. })).map(Box::new);
    }
    Ok(Plot::PreimageLimit(Box::new(limit)))
}

/// 1 行に $\sum_{k=a}^{\infty}$・$\prod_{k=a}^{\infty}$（文書 19 の EL15）か広義積分 $\int_a^b$ だけがある行（値が出なかったとき。文書 2 の X3）:
/// 級数は部分和 $S_n$、積は部分積 $P_n$、積分は $F(R)$ の極限として、極限と同じ結果パネルに出す。当てはまらなければ None（今までの誤りのまま）
fn convergence_line(source: &str, params: &Params) -> Option<Result<Plot, String>> {
    let chains = parse_system_with(source, &crate::expand::names()).ok()?;
    let [chain] = chains.as_slice() else { return None };
    let ([], [e]) = (chain.rels.as_slice(), chain.exprs.as_slice()) else { return None };
    // 集合の上の Σ `@sumset(k; k ≥ 1)`・素数全体の Σ も（文書 19 の EL14）。∞ の Π は EL15
    if !matches!(e, Expr::Binder { op, .. } if matches!(op.as_str(), "sum" | "prod" | "int")) && !matches!(e, Expr::Op { op, .. } if op == "sumset") {
        return None;
    }
    let result = crate::expand::convergence_line(e, params)?;
    if result.is_ok() {
        // 値を出そうとした道の注意（「積分の誤差の見積もりが目標に届いていません」など）は、この行の説明にしない
        crate::expand::clear_notes();
    }
    Some(result.map(|(graph, report)| Plot::Limit { graph, report }))
}

/// 値だけの式（定積分など）と同じ高さの面。
pub(crate) fn constant_plot(value: f64, space: &Space) -> Result<Plot, String> {
    let chain = crate::parser::Chain { exprs: vec![Expr::Num(value)], rels: Vec::new(), pos: vec![0] };
    compile_chains(vec![chain], &Params::new(), space)
}

/// 停留点 `@crit f` だけの行（計画 N4 の前半。[`crate::critical`]）。f が使う表示中の座標（1〜3 個）について
/// $\nabla f = \mathbf 0$ の点を表示範囲の中で探し、極大・極小・鞍点に分けて説明に出す。図には点を描く:
/// 1 変数 f(x) は (x, f(x))、2 変数 f(x, y) は曲面 z = f(x, y) の上の点 (x, y, f)、3 変数はその点
fn critical_line(source: &str, params: &Params, space: &Space) -> Result<Option<Plot>, String> {
    if !source.contains("@crit") {
        return Ok(None);
    }
    let Ok(chains) = parse_system_with(source, &crate::expand::names()) else { return Ok(None) };
    let [chain] = chains.as_slice() else { return Err("@crit f は、1 行にそれだけを書いてください".into()) };
    let (rels, exprs) = (&chain.rels, &chain.exprs);
    let arg = match (rels.as_slice(), exprs.as_slice()) {
        ([], [Expr::Op { op, args }]) if op == "crit" && args.len() == 1 => &args[0],
        _ => return Err("@crit f は、1 行にそれだけを書いてください".into()),
    };
    // 関数の名前だけ（`@crit f`）なら、表示中の座標を引数にして呼ぶ（f(x)・f(x, y)・f(x, y, z) の、引数の数が合うもの）
    let f = match (arg, crate::expand::expand(arg, params)) {
        (_, Ok(f)) => f,
        (Expr::Var(name), Err(e)) => (1..=3)
            .find_map(|n| {
                let args = (0..n).map(|a| Expr::Var(coord_name(space.axes[a]))).collect();
                crate::expand::expand(&Expr::Apply { name: name.clone(), primes: 0, args }, params).ok()
            })
            .ok_or(e)?,
        (_, Err(e)) => return Err(e),
    };
    if matches!(f, Expr::Tuple(_) | Expr::List(..) | Expr::Matrix { .. }) {
        return Err("停留点は、値が数になる関数で求めます（ベクトル・リストは使えません）".into());
    }
    if space.rotation_matrix().is_some() || space.complex_coords || space.coord_names.is_some() {
        return Err("停留点は、回転・座標系・座標の複素数化をしていないときに求めます".into());
    }
    let mut used = Vec::new();
    f.collect_vars(&mut used);
    let mut axes: Vec<usize> = Vec::new();
    for v in &used {
        if let Some(c) = coord_index(v) {
            match space.axes.iter().position(|&a| a == c) {
                Some(a) if !axes.contains(&a) => axes.push(a),
                Some(_) => {}
                None => return Err(format!("停留点は、表示中の座標の関数で求めます（{v} は表示していません）")),
            }
        }
    }
    axes.sort();
    if axes.is_empty() {
        return Err("停留点を求める関数に、座標（x, y, z）がありません".into());
    }
    let vars: Vec<String> = axes.iter().map(|&a| coord_name(space.axes[a])).collect();
    let vb = crate::expand::view_box();
    let boxes: Vec<(f64, f64)> = axes.iter().map(|&a| (vb[2 * a].min(vb[2 * a + 1]), vb[2 * a].max(vb[2 * a + 1]))).collect();
    let found = crate::critical::find(&f, &vars, &boxes, params)?;
    // 値を置く軸（1 変数は、横なら奥（2D の縦）、それ以外は横。2 変数は残りの軸。3 変数は無し）
    let value_axis = match axes.len() {
        1 => Some(if axes[0] == 1 { 0 } else { 1 }),
        2 => (0..3).find(|a| !axes.contains(a)),
        _ => None,
    };
    let points: Vec<[f64; 3]> = found
        .points
        .iter()
        .filter(|c| c.value.is_finite())
        .map(|c| {
            let mut p = [0.0; 3];
            for (j, &a) in axes.iter().enumerate() {
                p[a] = c.point[j];
            }
            if let Some(a) = value_axis {
                p[a] = c.value;
            }
            p
        })
        .collect();
    let at = |c: &crate::critical::Critical| {
        let xs: Vec<String> = c.point.iter().map(|v| crate::critical::num_text(*v)).collect();
        if xs.len() == 1 { format!("{} = {}", vars[0], xs[0]) } else { format!("({})", xs.join(", ")) }
    };
    // 2 次の項で決まらない点がたくさんあれば（高い次数の項で種類が決まった点も）、停留点は孤立していない（(x − y)² の直線・sin x sin y sin z の座標軸など）
    let degenerate = found.points.iter().filter(|c| c.class == crate::critical::Class::Degenerate || c.reason.starts_with("det H = 0")).count();
    let spread = if degenerate >= 5 && !found.more { "。2 次の項で決まらない点が多いので、線・面に沿って続いている可能性" } else { "" };
    let mut parts = vec![format!(
        "停留点 ∇f = 0（{} の範囲で {} 個{}{spread}。種のマスより狭く固まった点は見落とすことがある）",
        boxes.iter().zip(&vars).map(|((lo, hi), v)| format!("{} ≤ {v} ≤ {}", crate::critical::num_text(*lo), crate::critical::num_text(*hi))).collect::<Vec<_>>().join(", "),
        found.points.len(),
        if found.more { " 以上（多すぎるので打ち切り。線・面に沿って続いている可能性もある）" } else { "" }
    )];
    for c in &found.points {
        parts.push(format!("{}: {} f = {}（{}）", at(c), crate::critical::class_name(c.class), crate::critical::num_text(c.value), c.reason));
    }
    crate::expand::set_kind(parts.join(" ／ "));
    Ok(Some(Plot::Points { points, line: false, sequence: None }))
}

/// 行列を描く行（計画 M7 の 3.4）。そうでなければ None（今までの道へ）
/// - `@ker(A)`・`Im(A)`: 零空間・像（原点を通る点・直線・平面・全体）。成分は数とパラメータ
/// - `@det(A)` だけの行: 列ベクトルが張る平行六面体（2×2 は平行四辺形）。成分に座標があれば、今までどおり「縦 = 式」
/// - 行列だけの行と、行列・ベクトルの定義 `A = …`: 列ベクトル（ベクトル）を原点からの線分で描く
fn matrix_line(source: &str, params: &Params, space: &Space) -> Result<Option<Plot>, String> {
    use crate::functions::Func;
    use crate::linalg::Matrix;
    let Ok(chains) = parse_system_with(source, &crate::expand::names()) else { return Ok(None) };
    let [chain] = chains.as_slice() else { return Ok(None) };
    let n = space.dims;
    let dim_word = |k: usize| match k {
        0 => "0 次元。原点".to_string(),
        1 => "1 次元。直線".to_string(),
        2 => "2 次元。平面".to_string(),
        k => format!("{k} 次元"),
    };
    // 定義の行 `A = …`（行列・ベクトル）: 右辺を描く
    let (expr, def) = match (chain.rels.as_slice(), chain.exprs.as_slice()) {
        ([], [e]) => (e, None),
        ([Rel::Eq], [Expr::Var(name), _]) if matches!(crate::expand::definition_line(&chain.exprs[0]), Some((_, 0, _))) => {
            (&chain.exprs[0], Some(name.clone()))
        }
        _ => return Ok(None),
    };
    let numeric = |e: &Expr| -> Result<Option<Matrix>, String> {
        // span{v₁, …}（文書 23 の ST4）は、列が v_i の行列
        let value = match e {
            Expr::Op { op, args } if op == "span" => Some(crate::expand::span_value(args, params)?),
            e => crate::expand::matrix_value(e, params)?,
        };
        Ok(match value {
            Some((rows, cols, items)) => {
                crate::expand::note_names(&items);
                Matrix::from_items(rows, cols, &items, params)
            }
            None => None,
        })
    };
    // tr A・det A・rank A などだけの行: 値を説明に出す（図形は今までどおり、高さがその値の平面）
    if let Expr::Op { op, args } = expr {
        if def.is_none() && args.len() == 1 && matches!(op.as_str(), "tr" | "det" | "rank" | "dim" | "norm" | "angle" | "dot") {
            if let Ok(Expr::Num(v)) = crate::expand::expand(expr, params) {
                let name = match op.as_str() {
                    "norm" => "‖ ‖".to_string(),
                    "angle" => "角".to_string(),
                    "dot" => "内積".to_string(),
                    o => o.to_string(),
                };
                // rank A・dim ker A・dim Im A で、丸め誤差より大きい特異値を 0 とみなしたら「≈」と判定基準（#124）
                let inner = match (op.as_str(), &args[0]) {
                    ("dim", Expr::Op { op: o, args: a }) if (o == "ker" || o == "im") && a.len() == 1 => Some(&a[0]),
                    ("dim" | "rank", e @ Expr::Op { op: o, .. }) if o == "span" => Some(e),
                    ("dim", Expr::Call(Func::Im, a)) if a.len() == 1 => Some(&a[0]),
                    ("rank", e) => Some(e),
                    _ => None,
                };
                let (value, note) = match (op.as_str(), numeric(&args[0])) {
                    ("det", Ok(Some(m))) => det_text(&m, v),
                    _ => match inner.map(|e| numeric(e)) {
                        Some(Ok(Some(m))) if !rank_note(&m).is_empty() => (format!("≈ {}", format_number(v)), format!("{}。", rank_note(&m))),
                        Some(Ok(Some(m))) if !rank_basis(&m).is_empty() => (format!("= {}", format_number(v)), format!("{}。", rank_basis(&m))),
                        _ => (format!("= {}", format_number(v)), String::new()),
                    },
                };
                crate::expand::set_kind(format!("{name} {value}（{note}高さがこの値の平面）"));
            }
        }
    }
    match expr {
        // 対角化・ジョルダン標準形も、今の道では固有値と固有空間（形は厳密値の道が出す。文書 8 の LA1）
        Expr::Op { op, args } if matches!(op.as_str(), "eig" | "diagonalize" | "jordan") && args.len() == 1 => {
            let label = matrix_label(&args[0]);
            let Some(m) = numeric(&args[0])? else {
                return Err(format!("{op} {label} の行列の成分は、数とパラメータだけで書いてください"));
            };
            eigen(&label, &m, params, space).map(Some)
        }
        Expr::Op { op, args } if op == "gramschmidt" && !args.is_empty() && !crate::views::decompose::values::indexed(args) => {
            // 引数はベクトルの並び、または行列 1 つ（列ベクトル）
            let mut vs: Vec<Vec<f64>> = Vec::new();
            // 成分が全部有理数なら、前のベクトルの 1 次結合かどうかを正確に決める（#354）
            let mut rats: Option<Vec<Vec<crate::groebner::Rat>>> = Some(Vec::new());
            for a in args {
                let Some(m) = numeric(a)? else { return Err("gramschmidt のベクトルの成分は、数とパラメータだけで書いてください".into()) };
                if args.len() == 1 && m.cols > 1 {
                    vs.extend((0..m.cols).map(|j| (0..m.rows).map(|i| m.at(i, j)).collect()));
                    let t = m.transpose().rationals();
                    rats = rats.zip(t).map(|(mut r, t)| {
                        r.extend(t.chunks(m.rows).map(<[_]>::to_vec));
                        r
                    });
                } else if m.cols == 1 || m.rows == 1 {
                    vs.push(m.a.clone());
                    rats = rats.zip(m.rationals()).map(|(mut r, t)| {
                        r.push(t);
                        r
                    });
                } else {
                    return Err("gramschmidt の引数はベクトルの並びか行列 1 つにしてください".into());
                }
            }
            let dim = vs.first().map_or(0, Vec::len);
            if vs.iter().any(|v| v.len() != dim) {
                return Err("gramschmidt のベクトルの成分の数がそろっていません".into());
            }
            let count = vs.len();
            let keep = rats.and_then(|r| crate::linalg::independent_rows(&r));
            let units = crate::linalg::orthonormalize_judged(vs, keep.as_deref());
            let mut parts: Vec<String> = units.iter().enumerate().map(|(k, u)| format!("u{} = ({})", "₁₂₃₄₅₆₇₈₉".chars().nth(k).map_or_else(|| (k + 1).to_string(), String::from), u.iter().map(|x| format_number(*x)).collect::<Vec<_>>().join(", "))).collect();
            if units.len() < count {
                parts.push(format!("{} 本は前のベクトルの 1 次結合なので除いた", count - units.len()));
            }
            crate::expand::set_kind(format!("グラム・シュミットの正規直交化 ／ {}", parts.join(" ／ ")));
            if dim > space.dims || units.is_empty() {
                return Ok(Some(Plot::Multi(Vec::new())));
            }
            if space.dims == 3 && space.axes == [0, 1, 2] && space.rotation_matrix().is_none() && !space.complex_coords {
                let vectors = units.iter().map(|v| [v[0], v.get(1).copied().unwrap_or(0.0), v.get(2).copied().unwrap_or(0.0)]).collect();
                return Ok(Some(Plot::Arrows { vectors }));
            }
            let vectors: Vec<Vec<f64>> = units.iter().map(|v| (0..space.dims).map(|i| v.get(i).copied().unwrap_or(0.0)).collect()).collect();
            segments(&vectors, params, space).map(Some)
        }
        Expr::Op { op, args } if (op == "ker" || op == "im") && args.len() == 1 => {
            let name = format!("{} {}", if op == "ker" { "ker" } else { "Im" }, matrix_label(&args[0]));
            let Some(m) = numeric(&args[0])? else {
                return Err(format!("{name} の行列の成分は、数とパラメータだけで書いてください"));
            };
            subspace(&name, &m, op == "ker", params, space, &dim_word).map(Some)
        }
        // 張る空間 span{v₁, …, v_k}（文書 23 の ST4・D11）: 列が v_i の行列の像と同じ図・説明。1 本（列が 1 つ）でも直線
        Expr::Op { op, args } if op == "span" => {
            let Some(m) = numeric(expr)? else {
                return Err("span{…} のベクトルの成分は、数とパラメータだけで書いてください".into());
            };
            let names: Vec<String> = args
                .iter()
                .enumerate()
                .map(|(j, a)| match a {
                    Expr::Var(v) => v.strip_prefix("vec_").unwrap_or(v).to_string(),
                    _ => vector_text(&(0..m.rows).map(|i| m.at(i, j)).collect::<Vec<_>>()),
                })
                .collect();
            subspace(&format!("span{{{}}}", names.join(", ")), &m, false, params, space, &dim_word).map(Some)
        }
        // 行全体が Im(行列) なら像。像にするのは、列が 2 つ以上で、成分が全部実数の行列だけ。
        // スカラー・ベクトル（列が 1 つ）・複素数の成分がある行列は、今までどおり虚部（成分ごと）
        Expr::Call(Func::Im, args) if args.len() == 1 => match crate::expand::matrix_value(&args[0], params) {
            Ok(Some((rows, cols, items))) if cols > 1 => match Matrix::from_items(rows, cols, &items, params) {
                Some(m) => subspace(&format!("Im {}", matrix_label(&args[0])), &m, false, params, space, &dim_word).map(Some),
                None => Ok(None),
            },
            _ => Ok(None),
        },
        Expr::Op { op, args } if op == "det" && args.len() == 1 => {
            let Some(m) = numeric(&args[0])? else { return Ok(None) };
            if m.rows != m.cols || !(2..=3).contains(&m.rows) || m.rows > n {
                return Ok(None);
            }
            // 列ベクトル a_k の u a₁ + v a₂ + t a₃（0 ≤ u, v, t ≤ 1）
            let names = ["u", "v", "t"];
            let items: Vec<Expr> = (0..m.rows).map(|i| linear(0.0, (0..m.cols).map(|j| (m.at(i, j), Expr::Var(names[j].into()))).collect())).collect();
            for v in &names[..m.cols] {
                crate::expand::set_param_range(v, 0.0, 1.0);
            }
            let det = match crate::expand::expand(expr, params)? {
                Expr::Num(v) => v,
                e => crate::expand::numbers(&[e], params).and_then(|v| v.first().copied()).unwrap_or(f64::NAN),
            };
            let shape = if m.rows == 3 { "平行六面体。体積は |det|" } else { "平行四辺形。面積は |det|" };
            let (value, note) = det_text(&m, det);
            crate::expand::set_kind(format!("det {value}（{note}列ベクトルが張る{shape}）"));
            parametric(items, params, space).map(Some)
        }
        _ => {
            let Some(m) = numeric(expr)? else { return Ok(None) };
            // 行列: 正方の 2×2・3×3 の列ベクトル。ベクトル: 2・3 成分
            // 名前の無い数の組 (1, 2, 3) は、今までどおり点（媒介変数表示）
            if m.cols == 1 && def.is_none() {
                return Ok(None);
            }
            let vectors: Vec<Vec<f64>> = if m.cols == 1 && (2..=3).contains(&m.rows) {
                vec![m.a.clone()]
            } else if (2..=3).contains(&m.rows) && m.cols >= 2 {
                // 2×2・3×3 に限らず、行が 2 か 3 なら列ベクトルを描く（2×3 の行列は平面の 3 本のベクトル）
                (0..m.cols).map(|j| (0..m.rows).map(|i| m.at(i, j)).collect()).collect()
            } else if let Some(name) = def {
                // そのほかの大きさは、図形なし
                crate::expand::mark_def_line(&name, None);
                return Ok(Some(Plot::Multi(Vec::new())));
            } else {
                return Ok(None);
            };
            if m.rows > n {
                return Ok(None);
            }
            let what = if m.cols == 1 { "ベクトル" } else { "列ベクトル" };
            match def {
                Some(name) => crate::expand::mark_def_line(&name, Some(if m.cols == 1 { what.into() } else { "行列。矢印は列ベクトル".into() })),
                None => crate::expand::set_kind(format!("行列の{what}")),
            }
            // ふつうの 3 次元・回転なしなら矢印。それ以外（4 次元以上・回転あり）は、射影できる線分のまま
            if n == 3 && space.axes == [0, 1, 2] && space.rotation_matrix().is_none() && !space.complex_coords {
                let vectors = vectors.iter().map(|v| [v[0], v[1], v.get(2).copied().unwrap_or(0.0)]).collect();
                return Ok(Some(Plot::Arrows { vectors }));
            }
            segments(&vectors, params, space).map(Some)
        }
    }
}

/// det A の値の書き方（#123）。成分が有限桁の小数なら正確な値。そうでなければ（√2・π・スライダーの値など）、
/// 丸め誤差の見積もりより小さい値を「= 0」と言い切らない。
/// (「= −1」・「≈ 0」, 説明に足す文)。線形写像の行（文書 14 の LX0。`linear_map::texts`）も同じ書き方
pub(crate) fn det_text(m: &crate::linalg::Matrix, v: f64) -> (String, String) {
    if m.rows != m.cols {
        return (format!("= {}", format_number(v)), String::new());
    }
    // 0 でない小さい値を、有効 6 桁で「0」と書かない（10⁻¹² は 1×10⁻¹²）
    let text = |v: f64| if v != 0.0 && v.abs() < 1e-4 { format_number_short(v.abs()).replace(".0×", "×").to_string() } else { format_number(v) };
    let signed = |v: f64| if v < 0.0 && v.abs() < 1e-4 { format!("−{}", text(v)) } else { text(v) };
    if let Some(exact) = m.exact_det() {
        return (format!("= {}", signed(exact)), String::new());
    }
    let bound = crate::linalg::det_rounding(&m.a, m.rows);
    if v.abs() <= bound {
        (format!("≈ {}", format_number(v)), format!("丸め誤差の見積もり {} より小さく、0 かどうかは確かめられない。", format_number_short(bound)))
    } else {
        (format!("= {}", signed(v)), String::new())
    }
}

/// 誤差の大きさなど、小さいかもしれない正の数を、有効 2 桁で書く（2.2×10⁻⁸）
fn format_number_short(v: f64) -> String {
    if !(v.is_finite() && v > 0.0) || (1e-3..1e6).contains(&v) {
        return format_number(v);
    }
    let e = v.log10().floor() as i32;
    let m = v / 10f64.powi(e);
    let sup: String = e.to_string().chars().map(|c| match c { '-' => '⁻', d => "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(d.to_digit(10).unwrap() as usize).unwrap() }).collect();
    format!("{m:.1}×10{sup}")
}

/// 数を、説明に出す短い文字列にする（整数はそのまま、ほかは有効 6 桁）
pub(crate) fn format_number(v: f64) -> String {
    if v.is_finite() && (v - v.round()).abs() < 1e-9 * v.abs().max(1.0) && v.abs() < 1e15 {
        format!("{}", v.round() as i64).replace('-', "−")
    } else {
        let s = format!("{v:.6}");
        s.trim_end_matches('0').trim_end_matches('.').replace('-', "−")
    }
}

/// 原点からのベクトルを、線分（媒介変数 t ∈ [0, 1] の曲線）で描く
fn segments(vectors: &[Vec<f64>], params: &Params, space: &Space) -> Result<Plot, String> {
    crate::expand::set_param_range("t", 0.0, 1.0);
    let mut all = Vec::new();
    for v in vectors {
        let items = v.iter().map(|c| linear(0.0, vec![(*c, Expr::Var("t".into()))])).collect();
        match parametric(items, params, space)? {
            Plot::Curve { sets, .. } => all.extend(sets),
            _ => return Err("内部エラー: ベクトルの線分".into()),
        }
    }
    Ok(Plot::Curve { sets: all, vars: vec!["t".into()] })
}

/// 固有値の文字: 小数 6 桁までなら [`format_number`]、それより多い `digits` 桁なら、その桁の小数
fn eigen_number(v: f64, digits: usize) -> String {
    if digits <= 6 {
        return format_number(v);
    }
    let s = format!("{v:.digits$}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.replace('-', "−") }
}

/// 0 と計算された固有値が `mult` 個あることが、三角行列の対角か、分数で求めた階数から分かるか
fn zeros_are_sure(m: &crate::linalg::Matrix, mult: usize) -> bool {
    let n = m.rows;
    let one_sided = |low: bool| (0..n).all(|i| (0..n).all(|j| (if low { j >= i } else { j <= i }) || m.at(i, j) == 0.0));
    one_sided(true) || one_sided(false) || m.reduce_exact().is_some_and(|r| n - r.pivots.len() >= mult)
}

/// 固有値と固有空間（`@eig(A)` だけの行）。説明に固有値ごとの重複度・固有空間の式を出し、図には実数の固有値の固有ベクトル
/// （固有空間の基底。長さは表示範囲の 1/3）を矢印で描く。実数でない固有値は説明だけ
fn eigen(label: &str, m: &crate::linalg::Matrix, params: &Params, space: &Space) -> Result<Plot, String> {
    if m.rows != m.cols {
        return Err(format!("固有値は正方行列で求めます（{label} は {}×{}）", m.rows, m.cols));
    }
    let n = m.rows;
    let mut parts: Vec<String> = Vec::new();
    let mut vectors: Vec<Vec<f64>> = Vec::new();
    if n > crate::linalg::ROOTS && (0..n * n).any(|k| m.at(k / n, k % n).abs() >= 9_007_199_254_740_992.0) {
        return Err(format!("成分の桁が多く、{n}×{n} の行列の固有値が小数の計算では決まりません"));
    }
    let all = m.eigenvalues();
    if all.is_empty() && n > crate::linalg::ROOTS {
        return Err(format!("対称でない行列の固有値は、{0}×{0} まで求めます（{label} は {n}×{n}）", crate::linalg::ROOTS));
    }
    // 近い固有値（1 と 1.00000001）が同じ文字にならないように、違う文字になるまで桁を増やす
    let digits = (6..=15).find(|d| {
        let texts: Vec<String> = all.iter().filter(|e| e.im == 0.0).map(|e| eigen_number(e.re, *d)).collect();
        (0..texts.len()).all(|i| !texts[..i].contains(&texts[i]))
    });
    let number = |v: f64| eigen_number(v, digits.unwrap_or(15));
    for ev in all {
        let mult = if ev.mult > 1 { format!("（{} 重）", ev.mult) } else { String::new() };
        if ev.im != 0.0 {
            // 共役の組は、虚部が正のほうだけ書く
            if ev.im > 0.0 {
                let im = if ev.im == 1.0 { "i".to_string() } else { format!("{}i", format_number(ev.im)) };
                let value = if ev.re == 0.0 { format!("±{im}") } else { format!("{} ± {im}", format_number(ev.re)) };
                parts.push(format!("λ = {value}{mult}（実数でないので固有空間は描かない）"));
            }
            continue;
        }
        // 大きい行列は、値と重複度だけ（固有空間の式が長すぎる）
        if n > crate::linalg::ROOTS {
            // 丸めの誤差に埋もれた固有値を 0 と言ってよいのは、階数が正確に分かるときだけ（1/(i+j) の 100×100 は、どの固有値も正）
            if number(ev.re) == "0" && !(ev.re == 0.0 && zeros_are_sure(m, ev.mult)) {
                parts.push(format!("λ ≈ 0（{} 個。丸めの誤差より小さいので、0 かどうかは数値では決められません）", ev.mult));
                continue;
            }
            parts.push(format!("λ = {}{mult}", number(ev.re)));
            continue;
        }
        let shifted = m.shifted(ev.re);
        let basis = shifted.null_space_basis_tol(1e-7);
        let eqs = shifted.reduced_rows_tol(1e-7);
        let geo = basis.len();
        let short = if geo < ev.mult { format!("（固有空間は {geo} 次元で、重複度より小さい。対角化できない）") } else { String::new() };
        if geo < ev.mult && m.defect(&ev, geo) == crate::linalg::Defect::Unsure {
            // 固有値の寄せ方・まとめ方の丸めのせいかもしれない。{0} の固有空間は書かない
            let space = if geo > 0 { format!(": {}", span_formula(&format!("E({})", number(ev.re)), n, &basis, &eqs)) } else { String::new() };
            parts.push(format!("λ ≈ {}{mult}{space}（固有空間の次元・対角化できるかは、数値では決められません）", number(ev.re)));
        } else {
            parts.push(format!("λ = {}{mult}: {}{short}", number(ev.re), span_formula(&format!("E({})", number(ev.re)), n, &basis, &eqs)));
        }
        for b in &basis {
            let len = b.iter().map(|x| x * x).sum::<f64>().sqrt();
            if len > 0.0 {
                vectors.push(b.iter().map(|x| x / len).collect());
            }
        }
    }
    crate::expand::set_kind(format!("{label} の固有値 ／ {}", parts.join(" ／ ")));
    if n > space.dims || vectors.is_empty() {
        return Ok(Plot::Multi(Vec::new()));
    }
    // 長さは表示範囲の 1/3（単位ベクトルでは小さすぎて見えない）
    let reach = crate::expand::reach() / 3.0;
    let vectors: Vec<Vec<f64>> = vectors.iter().map(|v| v.iter().map(|x| x * reach).collect()).collect();
    if space.dims == 3 && space.axes == [0, 1, 2] && space.rotation_matrix().is_none() && !space.complex_coords {
        let vectors = vectors.iter().map(|v| [v[0], v.get(1).copied().unwrap_or(0.0), v.get(2).copied().unwrap_or(0.0)]).collect();
        return Ok(Plot::Arrows { vectors });
    }
    let vectors: Vec<Vec<f64>> = vectors.iter().map(|v| (0..space.dims).map(|i| v.get(i).copied().unwrap_or(0.0)).collect()).collect();
    segments(&vectors, params, space)
}

/// 行列の引数の呼び名（名前ならその名前、A − 3I のような式なら括弧で囲んだ式、そのほかは A）
pub(crate) fn matrix_label(e: &Expr) -> String {
    fn text(e: &Expr) -> Option<String> {
        Some(match e {
            Expr::Var(n) => n.strip_prefix("vec_").unwrap_or(n).to_string(),
            Expr::Num(v) => format_number(*v),
            Expr::Const(_) => return None,
            Expr::Neg(x) => format!("−{}", text(x)?),
            Expr::Bin(BinOp::Add, a, b) => format!("{} + {}", text(a)?, text(b)?),
            Expr::Bin(BinOp::Sub, a, b) => format!("{} − {}", text(a)?, text(b)?),
            Expr::Bin(BinOp::Mul, a, b) => format!("{}{}", text(a)?, text(b)?),
            Expr::Bin(BinOp::Pow, a, b) => format!("{}^{}", text(a)?, text(b)?),
            _ => return None,
        })
    }
    match e {
        Expr::Var(_) => text(e).unwrap_or_else(|| "A".into()),
        e => text(e).map(|t| format!("({t})")).unwrap_or_else(|| "A".into()),
    }
}

/// ベクトルを見やすくする: 成分が小さい整数の比なら、その整数にする（公約数で割る）。そうでなければ、絶対値の最大の成分を 1 にする。
/// 向きは、最初の 0 でない成分が正になるようにそろえる
pub(crate) fn nice_vector(v: &[f64]) -> Vec<f64> {
    let max = v.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    if max == 0.0 {
        return v.to_vec();
    }
    let mut u: Vec<f64> = v.iter().map(|x| x / max).collect();
    if let Some(first) = u.iter().find(|x| x.abs() > 1e-9) {
        if *first < 0.0 {
            u.iter_mut().for_each(|x| *x = -*x);
        }
    }
    for d in 1..=24 {
        let k: Vec<f64> = u.iter().map(|x| x * d as f64).collect();
        if k.iter().all(|x| (x - x.round()).abs() < 1e-7) {
            let ints: Vec<i64> = k.iter().map(|x| x.round() as i64).collect();
            let g = ints.iter().fold(0i64, |g, &x| gcd(g, x.abs())).max(1);
            return ints.iter().map(|&x| (x / g) as f64).collect();
        }
    }
    u
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// ベクトルの見せ方 (−2, 1)
pub(crate) fn vector_text(v: &[f64]) -> String {
    format!("({})", v.iter().map(|x| format_number(*x)).collect::<Vec<_>>().join(", "))
}

/// 1 次式 = 0 の見せ方（x + 2y = 0・−2x + z = 0）。names は座標の名前
pub(crate) fn equation_text(c: &[f64], names: &[String]) -> String {
    let mut s = String::new();
    for (x, n) in c.iter().zip(names) {
        if x.abs() < 1e-12 {
            continue;
        }
        let mag = format_number(x.abs());
        let coef = if mag == "1" { String::new() } else { mag };
        if s.is_empty() {
            s = format!("{}{coef}{n}", if *x < 0.0 { "−" } else { "" });
        } else {
            s += &format!(" {} {coef}{n}", if *x < 0.0 { "−" } else { "+" });
        }
    }
    format!("{} = 0", if s.is_empty() { "0".into() } else { s })
}

/// 零空間・像の式（説明に出す）: 張るベクトル・媒介変数表示・方程式。
/// ker A は、掃き出した A の独立な行が方程式、自由変数ごとの解が張るベクトル。Im A は、ピボットの列が張るベクトル、
/// ker Aᵀ のベクトル n ごとの n · y = 0 が方程式
fn subspace_formula(name: &str, m: &crate::linalg::Matrix, ker: bool) -> String {
    use crate::linalg::Matrix;
    let ambient = if ker { m.cols } else { m.rows };
    let (red, how) = m.reduce_judged();
    let basis = if ker { m.null_basis_of(&red) } else { m.pivot_columns_of(&red) };
    let eqs = if ker {
        Matrix::rows_of(&red)
    } else {
        let t = m.transpose();
        t.null_basis_of(&t.reduce_judged().0)
    };
    let formula = span_formula(name, ambient, &basis, &eqs);
    // 丸め誤差より大きい特異値を 0 とみなしたら「=」と言い切らない（#124）
    if matches!(how, crate::linalg::RankHow::Approx(..)) {
        formula.replacen(&format!("{name} = "), &format!("{name} ≈ "), 1)
    } else {
        formula
    }
}

/// 数値の階数で、丸め誤差より大きい特異値を 0 とみなしたときの説明（#124。それ以外は空）
pub(crate) fn rank_note(m: &crate::linalg::Matrix) -> String {
    match m.reduce_judged().1 {
        crate::linalg::RankHow::Approx(zero, top) => format!(
            "数値の階数。特異値 {} が最大（{}）の 10⁻⁹ 倍以下なので 0 とみなした",
            format_number_short(zero),
            format_number_short(top)
        ),
        _ => String::new(),
    }
}

/// 階数を小数で決めたときの、使ったしきい値の文。[`rank_note`] が出るときはその文（しきい値も書いてある）。
/// 分数で正確に決めたとき・行か列が 1 つだけ（0 かどうかだけ）のときは空
fn rank_basis(m: &crate::linalg::Matrix) -> String {
    let note = rank_note(m);
    if !note.is_empty() || m.rows.min(m.cols) < 2 || matches!(m.reduce_judged().1, crate::linalg::RankHow::Exact) {
        return note;
    }
    "階数は小数で決めた。最大の特異値の 10⁻⁹ 倍以下の特異値を 0 とみなす".into()
}

/// 部分空間の式: 張るベクトル basis・方程式の係数 eqs（どちらも見やすくして出す）
fn span_formula(name: &str, ambient: usize, basis: &[Vec<f64>], eqs: &[Vec<f64>]) -> String {
    let names: Vec<String> = (0..ambient).map(coord_name).collect();
    let basis: Vec<Vec<f64>> = basis.iter().map(|v| nice_vector(v)).collect();
    let eqs: Vec<Vec<f64>> = eqs.iter().map(|v| nice_vector(v)).collect();
    let k = basis.len();
    let space_name = format!("ℝ{}", if ambient <= 9 { ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'][ambient].to_string() } else { format!("^{ambient}") });
    if k == 0 {
        return format!("{name} = {{0}}");
    }
    if k == ambient {
        return format!("{name} = {space_name}");
    }
    let ps: &[&str] = match k {
        1 => &["t"],
        2 => &["s", "t"],
        3 => &["r", "s", "t"],
        _ => &[],
    };
    let point = format!("({})", names.join(", "));
    let span = format!("span{{{}}}", basis.iter().map(|v| vector_text(v)).collect::<Vec<_>>().join(", "));
    let param = if ps.is_empty() {
        String::new()
    } else {
        format!("、{point} = {}", basis.iter().zip(ps).map(|(v, p)| format!("{p}{}", vector_text(v))).collect::<Vec<_>>().join(" + "))
    };
    let equations = eqs.iter().map(|c| equation_text(c, &names)).collect::<Vec<_>>().join(", ");
    // span{…} の行（文書 23 の ST4）で、張るベクトルが書いたままなら「= span{…}」を繰り返さない
    let head = if name == span { span } else { format!("{name} = {span}") };
    format!("{head}{param}、{equations}")
}

/// 零空間（`ker`）・像（`Im`）を、原点を通る点・直線・平面（表示範囲の箱で切る）・全体として描く。説明には式も出す
fn subspace(name: &str, m: &crate::linalg::Matrix, ker: bool, params: &Params, space: &Space, dim_word: &dyn Fn(usize) -> String) -> Result<Plot, String> {
    let n = space.dims;
    let ambient = if ker { m.cols } else { m.rows };
    let formula = subspace_formula(name, m, ker);
    // 次元より小さい空間の集合（2 列の行列の ker など）は、最初の座標の平面・直線の中に描く（2D 表示の平面の中の直線など）
    if ambient > n {
        if name.starts_with("span") {
            return Err(format!("{formula}。{ambient} 次元の空間の中の集合なので描けません（ベクトルの成分を {n} つ以下にするか、次元を {ambient} にしてください）"));
        }
        let side = if ker { "列" } else { "行" };
        let label = name.split(' ').nth(1).unwrap_or("A");
        return Err(format!(
            "{formula}。{ambient} 次元の空間の中の集合なので描けません（{label} の{side}を {n} つ以下にするか、次元を {ambient} にしてください）"
        ));
    }
    let red = m.reduce_judged().0;
    let mut basis = crate::linalg::orthonormalize(if ker { m.null_basis_of(&red) } else { m.pivot_columns_of(&red) });
    basis.iter_mut().for_each(|b| b.resize(n, 0.0));
    let k = basis.len();
    let note = if ker { rank_basis(m) } else { rank_note(m) };
    crate::expand::set_kind(format!("{formula}（{}{}）", dim_word(k), if note.is_empty() { String::new() } else { format!("。{note}") }));
    let reach = crate::expand::reach();
    let names = ["u", "v", "t"];
    // 表示中の 3 つの座標を全部含む（全体）なら、表示範囲の箱
    if k >= 3 && n == 3 {
        let x = Expr::Var(space.shown()[0].clone());
        let minus_one = Expr::Bin(BinOp::Sub, Box::new(Expr::Bin(BinOp::Sub, Box::new(x.clone()), Box::new(x))), Box::new(Expr::Num(1.0)));
        let chain = crate::parser::Chain { exprs: vec![minus_one, Expr::Num(0.0)], rels: vec![Rel::Le], pos: vec![0, 0] };
        return compile_chains(vec![chain], params, space);
    }
    if k > 3 {
        return Err(format!("{formula}。{k} 次元なので描けません（3 次元まで）"));
    }
    let used: Vec<&str> = match k {
        0 => vec![],
        1 => vec!["t"],
        2 => vec!["u", "v"],
        _ => names.to_vec(),
    };
    for v in &used {
        crate::expand::set_param_range(v, -reach, reach);
    }
    let items: Vec<Expr> = (0..n).map(|i| linear(0.0, basis.iter().zip(&used).map(|(b, v)| (b[i], Expr::Var((*v).into()))).collect())).collect();
    if k > 0 {
        crate::expand::request_trim();
    }
    parametric(items, params, space)
}

/// 集合どうしの等式 `⦃x∣x>0⦄ = ⦃x∣x>0⦄`（集合の書き方を並べた行。文書 21 の RD5 の 937）の誤りの文。
/// 集合の括弧の閉じ `⦄` のすぐ後に = があり、その右が集合の括弧で始まるときだけ。ほかは None（今の読み取りの誤り）
fn set_equality_error(source: &str) -> Option<String> {
    let squashed: String = source.chars().filter(|c| !c.is_whitespace()).collect();
    squashed.contains("⦄=⦃").then(|| "集合どうしの等式（{…} = {…}）は描けません。それぞれの集合を別の行に書くか、A = {…} と名前を付けてください".into())
}

/// 論理式・集合（計画 M11）を描く。選言標準形にして、かたまりが 1 つなら今の連立方程式・不等式の道で描く。
/// 領域（等式の無いかたまり）どうしの「または」は、1 本の不等式 $\min_k \max_j g_{kj} \le 0$ にまとめる
/// （重なった面を切り取らなくてよい。和集合の角は、格子の細かさの分だけ丸まる）。等式のあるかたまりは、それぞれ描いて重ねる。
/// ≠ は「かつ」の中では形を変えないので、除いた所（h = 0）を白丸（曲線）・点線（面・領域）で示す
fn compile_logic(source: &str, params: &Params, space: &Space) -> Result<Plot, String> {
    crate::bound::with_written_names(|| compile_logic_row(source, params, space))
}

/// [`compile_logic`] の中身。外の名前とぶつかる束縛の名前は、読んですぐに付け替える（[`crate::bound::freshen`]）
fn compile_logic_row(source: &str, params: &Params, space: &Space) -> Result<Plot, String> {
    let names = crate::expand::names();
    // ⇔ で関係を定義する行 `x ∼ y ⇔ 条件`（文書 13 の RL1）
    if let Some(p) = relation_definition_line(source, params, space) {
        return p;
    }
    // 同じ集合名が別の行にあっても、定義の行はその行の右辺を描く。
    if let Some((lhs, rhs)) = source.split_once('=') {
        // 添字の付いた名前 C_1 は、式の中と同じ C1（AB2c）
        let name = crate::expand::set_def_name(lhs);
        let name = name.as_str();
        if crate::expand::definable(name) && name.chars().all(|c| c.is_alphanumeric() || c == '_') {
            if let Ok(f) = crate::parser::parse_formula(rhs, &names) {
                let families = crate::bound::family::take_texts();
                let f = crate::views::picked::opened(crate::views::terms::open_formula(crate::bound::freshen(&f, params, space.coord_names.as_ref().map_or(&[][..], |c| c))), params);
                if let Some(set) = crate::logic::as_set(&f) {
                    if !params.contains_key(name) {
                        crate::expand::mark_def_line(name, None);
                    }
                    // 平面の点どうしの関係（4 つ組の集合）は描かない（文書 13 の RL1。写像なら点で使えることを書く。RL4）
                    if space.dims < 4 && matches!(crate::logic::arity(&set, &crate::expand::set_def), Ok(4)) {
                        // 台が平面の点の有限集合なら、⚙「見せ方」の有向グラフで描ける（文書 13 の FN1）
                        if let Some(p) = crate::diagram::finite_plot(&crate::parser::Formula::Set(set.clone()), params) {
                            return Ok(p);
                        }
                        crate::expand::set_kind(plane_text(name, params));
                        return Ok(Plot::Multi(Vec::new()));
                    }
                    families.iter().for_each(|t| crate::expand::add_note(t));
                    return compile_formula(&f, params, space);
                }
            }
        }
    }
    // 命題論理の式（原子が全部、定義されていない名前）: 描く図形は無い。簡約と真理値表は厳密値の道（文書 8 の DM3）
    if let Some((f, vars)) = crate::logic::propositional(source, &names, &crate::expand::set_def) {
        crate::expand::set_kind(format!("命題論理の式（変数 {}）{}", vars.join(", "), crate::logic::tautology(&f, &vars)));
        return Ok(Plot::Multi(Vec::new()));
    }
    let formula = crate::parser::parse_formula(source, &names).map_err(|e| set_equality_error(source).unwrap_or_else(|| e.to_string()))?;
    let families = crate::bound::family::take_texts();
    let formula = crate::views::picked::opened(crate::views::terms::open_formula(crate::bound::freshen(&formula, params, space.coord_names.as_ref().map_or(&[][..], |c| c))), params);
    if let Some(plot) = constant_membership(&formula, params, space) {
        return plot;
    }
    // 式の族の行は、何の和かを説明に出す（文書 26 の SN10）
    families.iter().for_each(|t| crate::expand::add_note(t));
    compile_formula(&formula, params, space)
}

/// 集合 {(x, y) ∣ ∃a ∈ [0, 2π], x cos a + y sin a = 1} の等式が a について解けないとき: 行の先頭の ∃ と同じ道（a を範囲で重ねる通過領域）で描く
/// （文書 26 の SN10。円の接線の族など）。点が表示中の座標の組で、∃ が 1 つで、a だけの条件が有限の区間になるときだけ
fn swept_set(formula: &crate::parser::Formula, params: &Params, space: &Space) -> Option<Plot> {
    use crate::parser::{Formula, SetE};
    let Formula::Set(set) = formula else { return None };
    // 名前の集合は、その定義
    let set = match set {
        SetE::Named(n) => crate::expand::set_def(n)?,
        s => s.clone(),
    };
    let SetE::Builder { point: Expr::Tuple(items), cond } = set else { return None };
    let shown = space.shown();
    let whole = items.len() == if flat_view() { 2 } else { 3 } && items.iter().zip(shown.iter()).all(|(e, c)| matches!(e, Expr::Var(v) if v == c));
    let Formula::Quant { exists: true, var, range, body } = &*cond else { return None };
    let lookup = crate::expand::set_def;
    if !whole || crate::logic::has_quantifier(body, &lookup) {
        return None;
    }
    let mut ps = params.clone();
    ps.remove(var);
    let mut parts = Vec::new();
    crate::relation::conjuncts(body, &mut parts);
    // a だけの条件は範囲に
    let alone = |f: &Formula| {
        let mut names = Vec::new();
        f.collect_vars(&mut names);
        names.contains(var) && names.iter().all(|n| n == var || ps.contains_key(n))
    };
    let (mut ends, rest): (Vec<Formula>, Vec<Formula>) = parts.into_iter().partition(alone);
    ends.extend(range.iter().map(|s| Formula::In(Expr::Var(var.clone()), (**s).clone())));
    let spans = crate::logic::line_spans(&Formula::And(ends), var, &ps, &lookup)?;
    let rest = Formula::And(rest);
    let mut plots = Vec::with_capacity(spans.len());
    for s in &spans {
        if !(s.lo.is_finite() && s.hi.is_finite()) {
            return None;
        }
        let plot = if s.is_point() {
            let at = crate::logic::substitute(&rest, &|v: &str| (v == var).then_some(Expr::Num(s.lo)));
            compile_formula(&at, &ps, space).ok()?
        } else {
            quantified_parts(&rest, &Quantifier { exists: true, sym: "∃", var, lo: s.lo, hi: s.hi }, &ps, space).ok()??
        };
        plots.push(plot);
    }
    if spans.iter().any(|s| !s.is_point() && (s.lo_open || s.hi_open)) {
        crate::expand::add_note(&format!("{var} の範囲の開いた端の点は描き分けていない"));
    }
    Some(if plots.len() == 1 { plots.pop()? } else { Plot::Multi(plots) })
}

/// 同値類 [a]_R の行 `@class(a, R)`・定義の行 `C = @class(a, R)`（文書 13 の QT0。[`crate::relation::class`]）。
/// 実数の台はファイバー F(a) の点（孤立した点）と区間（線分）を数直線の上に描く（計算する範囲 = 表示の箱の横）。
/// 平面は {(u, v) ∣ a ∼ (u, v)} を今の集合の道で描く。説明は類か「類ではありません」。当てはまらなければ None
fn class_line(source: &str, params: &Params, space: &Space) -> Result<Option<Plot>, String> {
    use crate::parser::{Formula, SetE};
    let Some((a, rel, name)) = crate::relation::class::class_of_line(source) else { return Ok(None) };
    if let Some(name) = &name {
        if !params.contains_key(name.as_str()) {
            crate::expand::mark_def_line(name, None);
        }
    }
    let b = crate::expand::view_box();
    let draw = (b[0], b[1]);
    let view = crate::relation::class::view().unwrap_or([b[0], b[1], b[2], b[3]]);
    let info = crate::relation::class::analyze(&a, &rel, params, draw, view)?;
    crate::expand::set_kind(crate::relation::class::kind_text(&info));
    if info.a.len() == 1 && (!info.points.is_empty() || !info.intervals.is_empty()) {
        let at = |x: f64| -> [f64; 3] {
            let mut p = [0.0; 3];
            if let Some(k) = space.axes.iter().position(|&c| c == 0) {
                p[k] = x;
            }
            p
        };
        let mut parts = Vec::new();
        if !info.points.is_empty() {
            parts.push(Plot::Points { points: info.points.iter().map(|&x| at(x)).collect(), line: false, sequence: None });
        }
        for &(lo, hi) in &info.intervals {
            parts.push(Plot::Points { points: vec![at(lo), at(hi)], line: true, sequence: None });
        }
        return Ok(Some(if parts.len() == 1 { parts.remove(0) } else { Plot::Multi(parts) }));
    }
    compile_formula(&Formula::Set(SetE::Class(Box::new(a), rel)), params, space).map(Some)
}

/// 順序の行（文書 13 の PO0。[`crate::relation::order`]）: 上界の集合 `@ub(S)`・下界の集合 `@lb(S)` は集合の道で描き、
/// 極大元・極小元 `@maximal(S)`・`@minimal(S)` は点か線（平面の成分ごとの順序のパレート前線）、上限など `@supof(S)` は点（実数は横軸の上）。
/// 説明は「上限 sup S（成分ごとの順序）· sup S = (1, 1) · max S は無い · 極大元は曲線（無限個）· 最大元は無い」。当てはまらなければ None
fn order_line(source: &str, params: &Params, space: &Space) -> Result<Option<Plot>, String> {
    use crate::parser::{Formula, OrderOp, SetE};
    use crate::relation::order::{self, Extremal, Line};
    let Some((line, name)) = order::line_of(source) else { return Ok(None) };
    if let Some(name) = &name {
        if !params.contains_key(name.as_str()) {
            crate::expand::mark_def_line(name, None);
        }
    }
    let (e, text) = order::line_extent(&line, params)?;
    // 点の座標（実数は横軸の上の点）
    let at = |v: &[f64]| -> [f64; 3] {
        let mut p = [0.0; 3];
        for (k, &c) in space.axes.iter().enumerate().take(3) {
            if let Some(x) = v.get(c) {
                p[k] = *x;
            }
        }
        p
    };
    let points = |pts: &[Vec<f64>]| Plot::Points { points: pts.iter().map(|v| at(v)).collect(), line: false, sequence: None };
    let plot = match &line {
        Line::Set(op @ (OrderOp::Ub | OrderOp::Lb), s, r) => compile_formula(&Formula::Set(SetE::Order(*op, Box::new(s.clone()), r.clone())), params, space)?,
        Line::Set(..) => match &e.extremal {
            Extremal::Points(p) if !p.is_empty() => points(p),
            Extremal::Curves(c) => {
                let mut parts: Vec<Plot> = c
                    .iter()
                    .map(|seg| {
                        let pts: Vec<[f64; 3]> = seg.iter().map(|q| at(q)).collect();
                        Plot::Points { line: pts.len() > 1, points: pts, sequence: None }
                    })
                    .collect();
                if parts.len() == 1 { parts.remove(0) } else { Plot::Multi(parts) }
            }
            _ => Plot::Multi(Vec::new()),
        },
        Line::Value(op, ..) => {
            let v = if matches!(op.as_str(), "supof" | "infof") { e.bounded().then(|| e.bound.clone()) } else { e.greatest().map(<[f64]>::to_vec) };
            match v {
                // 作用素ノルムの絵を重ねる行（文書 33 の TS3）は、値の点を図の中に置かない
                Some(v) if !crate::views::overlay_replaces_value() => points(&[v]),
                _ => Plot::Multi(Vec::new()),
            }
        }
    };
    crate::expand::set_kind(text);
    Ok(Some(plot))
}

/// 平面の点どうしの関係（4 つ組の集合）の定義の行の説明（文書 13 の RL1）
const PLANE_RELATION: &str = "平面の点どうしの関係（4 次元なので描きません。[a] や上の集合を描くか、4 次元の図形として見るには次元を 4 にしてください）";

/// 4 つ組の集合の定義の行 `name = …` の説明: 平面から平面への写像（`(u, v) = 式` に解ける。`F(1, 2)` で点の値が決まる）なら
/// 平面の写像、ほかは平面の点どうしの関係（文書 13 の RL4）
fn plane_text(name: &str, params: &Params) -> String {
    match crate::relation::of(name) {
        Some(r) if matches!(crate::relation::as_function(&r, params), Ok(Some(_))) => {
            format!("平面の写像（4 次元なので描きません。{name}(1, 2) のように点で使えます）")
        }
        _ => PLANE_RELATION.into(),
    }
}

/// 逆関係・合成・像・逆像の、論理・集合の記号の無い行（`R^(-1)`・`S ∘ R`・`f[A]`・`f(A)`・`f^(-1)[B]`、定義の行 `T = S ∘ R`。
/// 文書 13 の RL4）。中身が集合の名前（像・逆像の f は関数でもよい）のときだけ。当てはまらなければ None
/// （`h = f ∘ g`・`y = f^(-1)(x)`・`x^(-1)` は今までどおり）
fn derived_set_line(source: &str, params: &Params, space: &Space) -> Result<Option<Plot>, String> {
    use crate::parser::{Formula, SetE};
    if !crate::expand::DERIVED_MARKS.iter().any(|k| source.contains(k)) {
        return Ok(None);
    }
    let names = crate::expand::names();
    let is_set = |n: &str| crate::expand::set_def(n).is_some();
    let is_map = |n: &str| is_set(n) || crate::expand::function_sides(n).is_some();
    let read = |src: &str| -> Option<SetE> {
        match crate::parser::parse_formula(src, &names).ok()? {
            Formula::Set(s) if s.has_derived() && crate::logic::derived_operands(&s, &is_set, &is_map) => Some(s),
            // 複素数の集合の像・逆像 f(A) は、読んだときに {f(z) ∣ z ∈ A} に直してある（文書 26 の SN19）
            Formula::Set(s) if !src.contains(|c| crate::parser::LOGIC_CHARS.contains(c)) && crate::views::complex_sets::is_complex(&s) => Some(s),
            _ => None,
        }
    };
    let Some((lhs, rhs)) = source.split_once('=') else {
        return match read(source) {
            // 式で解ける写像どうしの合成 Q ∘ P は、代入した関数 y = Q(P(x)) の行（決めたこと 8）
            Some(s) => match map_composition(&s, params, space)? {
                Some((plot, text)) => {
                    crate::expand::set_kind(text);
                    Ok(Some(plot))
                }
                None => compile_formula(&Formula::Set(s), params, space).map(Some),
            },
            None => Ok(None),
        };
    };
    let name = crate::expand::set_def_name(lhs);
    if !crate::expand::definable(&name) || name.is_empty() || !name.chars().all(|c| c.is_alphanumeric()) {
        return Ok(None);
    }
    let Some(set) = read(rhs) else { return Ok(None) };
    if !params.contains_key(name.as_str()) {
        crate::expand::mark_def_line(&name, None);
    }
    if space.dims < 4 && matches!(crate::logic::arity(&set, &crate::expand::set_def), Ok(4)) {
        crate::expand::set_kind(plane_text(&name, params));
        return Ok(Some(Plot::Multi(Vec::new())));
    }
    // 定義の行 T = Q ∘ P も、写像どうしなら代入した関数の絵（説明は今までどおり「T の定義」）
    if let Some((plot, _)) = map_composition(&set, params, space)? {
        return Ok(Some(plot));
    }
    compile_formula(&Formula::Set(set), params, space).map(Some)
}

/// 式で解ける写像（RL2。[`crate::relation::as_function`]）どうしの合成 `Q ∘ P`（P で行ってから Q）を、代入した関数 y = Q(P(x)) の行として描く
/// （決めたこと 8）: (描いた形, 説明「写像の合成 Q ∘ P（P を Q に代入した関数 y = 2(x + 1)）」)。
/// 名前 2 つの合成で、どちらも 1 つの数から 1 つの数への写像（台が有限集合でない）のときだけ。ほかは None（今までどおり像集合）
fn map_composition(set: &crate::parser::SetE, params: &Params, space: &Space) -> Result<Option<(Plot, String)>, String> {
    use crate::parser::SetE;
    let SetE::Compose(outer, inner) = set else { return Ok(None) };
    let (SetE::Named(q), SetE::Named(p)) = (&**outer, &**inner) else { return Ok(None) };
    if space.dims < 2 {
        return Ok(None);
    }
    // (左の変数, 値の式)
    let map = |name: &str| -> Option<(String, Expr)> {
        let r = crate::relation::of(name)?;
        if r.left.vars.len() != 1 || r.right.vars.len() != 1 {
            return None;
        }
        // 台が有限集合の関係は矢印図・格子の点の道（文書 13 の FN3）
        let finite = |s: &Option<crate::parser::SetE>| s.as_ref().is_some_and(|s| crate::relation::enumerate(s, params).is_some());
        if finite(&r.left.set) || finite(&r.right.set) {
            return None;
        }
        let value = crate::relation::as_function(&r, params).ok()??;
        Some((r.left.vars[0].clone(), value))
    };
    let (Some((pv, pe)), Some((qv, qe))) = (map(p), map(q)) else { return Ok(None) };
    let plot = compile_with(&format!("y={q}({p}(x))"), params, space)?;
    // 説明の式: Q の値の式に、P の値の式（変数は x）を代入したもの。書けない形（場合分けなど）は y = Q(P(x))
    let x = Expr::Var("x".into());
    let pe = pe.substitute(&|v| (v == pv).then(|| x.clone()));
    let composed = qe.substitute(&|v| (v == qv).then(|| pe.clone()));
    let formula = composition_text(&composed, 0).unwrap_or_else(|| format!("{q}({p}(x))"));
    Ok(Some((plot, format!("写像の合成 {q} ∘ {p}（{p} を {q} に代入した関数 y = {formula}）"))))
}

/// 合成の説明の式の文字（2(x + 1)・x² でなく x^2）。`outer` は外側の結びつきの強さ（0 和・1 和の右・2 積・3 積の右と商の右・4 累乗）。
/// 数・変数・四則・累乗・名前の付いた関数のほかは None
fn composition_text(e: &Expr, outer: u8) -> Option<String> {
    let wrap = |s: String, own: u8| if own < outer { format!("({s})") } else { s };
    Some(match e {
        Expr::Num(v) if *v < 0.0 => wrap(format_number(*v), 1),
        Expr::Num(v) => format_number(*v),
        Expr::Var(v) => v.clone(),
        Expr::Const(_) => return None,
        Expr::Neg(a) => wrap(format!("−{}", composition_text(a, 3)?), 1),
        Expr::Bin(BinOp::Add, a, b) => wrap(format!("{} + {}", composition_text(a, 0)?, composition_text(b, 1)?), 0),
        Expr::Bin(BinOp::Sub, a, b) => wrap(format!("{} − {}", composition_text(a, 0)?, composition_text(b, 1)?), 0),
        Expr::Bin(BinOp::Mul, a, b) => {
            let (l, r) = (composition_text(a, 2)?, composition_text(b, 3)?);
            // 数の後の数・負の数は · でつなぐ（2·3、x·(−1)）。ほかは並べる（2x、2(x + 1)）
            let dot = r.starts_with(|c: char| c.is_ascii_digit() || c == '−');
            wrap(if dot { format!("{l}·{r}") } else { format!("{l}{r}") }, 2)
        }
        Expr::Bin(BinOp::Div, a, b) => wrap(format!("{}/{}", composition_text(a, 2)?, composition_text(b, 4)?), 2),
        Expr::Bin(BinOp::Pow, a, b) => wrap(format!("{}^{}", composition_text(a, 5)?, composition_text(b, 5)?), 4),
        Expr::Call(f, args) if !args.is_empty() && f.names().first().is_some_and(|n| n.chars().all(|c| c.is_ascii_alphabetic())) => {
            let args = args.iter().map(|a| composition_text(a, 0)).collect::<Option<Vec<_>>>()?;
            format!("{}({})", f.names()[0], args.join(", "))
        }
        _ => return None,
    })
}

/// 行に書いた逆関係・合成・像・逆像の集合（文書 13 の RL4）を、描ける {点 | 条件} に開く。写像 f の像 f[A] は像集合
/// {f(t) ∣ t ∈ A}（[`crate::set_image`] の道。正確で、入力の色が付く）。ほかは標準の点 x・(x, y) の {点 ∣ 所属の条件}
/// （合成・像の ∃ は、この後の [`eliminate_quantifiers`] が消す）。「または」・∪・名前の定義の中も開く
fn open_derived(f: &crate::parser::Formula, params: &Params) -> Result<crate::parser::Formula, String> {
    use crate::parser::{Formula, SetE};
    fn set(s: &SetE, params: &Params, depth: usize) -> Result<SetE, String> {
        let lookup = crate::expand::set_def;
        let generic = |s: &SetE| -> Result<SetE, String> {
            let point = crate::logic::standard_point(crate::logic::arity(s, &lookup)?)?;
            let cond = crate::logic::member(&point, s, &lookup)?;
            Ok(SetE::Builder { point, cond: Box::new(cond) })
        };
        Ok(match s {
            SetE::Union(a, b) => SetE::Union(Box::new(set(a, params, depth)?), Box::new(set(b, params, depth)?)),
            SetE::Named(n) if depth < 8 => match crate::expand::set_def(n) {
                Some(d) if d.has_derived() => set(&d, params, depth + 1)?,
                Some(d @ SetE::Builder { point: crate::parser::Expr::Var(_), .. }) if crate::logic::arity(&d, &lookup).is_ok_and(|k| k >= 2) => set(&d, params, depth + 1)?,
                _ => s.clone(),
            },
            SetE::Image(f, a) => match map_image(f, a, params) {
                Some(b) => b,
                None => generic(s)?,
            },
            SetE::Inverse(_) | SetE::Compose(..) | SetE::Preimage(..) | SetE::Class(..) | SetE::Order(..) => generic(s)?,
            // 点の名前 1 つで平面の点の集合 {p ∣ a ≼ p}（文書 13 の PO0）
            SetE::Builder { point: crate::parser::Expr::Var(v), cond } if crate::logic::point_var_dim(v, cond, &lookup).is_some() => generic(s)?,
            _ => s.clone(),
        })
    }
    Ok(match f {
        Formula::Set(s) => Formula::Set(set(s, params, 0)?),
        Formula::Or(v) => Formula::Or(v.iter().map(|g| open_derived(g, params)).collect::<Result<_, _>>()?),
        g => g.clone(),
    })
}

/// 写像 f（関数か、値に解ける関係）の像 f[A] の像集合 {f(t) ∣ t ∈ A}（入力は t・(u, v)・(t, u, v)。文書 13 の RL4）。写像でなければ None
pub(crate) fn map_image(f: &str, a: &crate::parser::SetE, params: &Params) -> Option<crate::parser::SetE> {
    use crate::parser::{Formula, SetE};
    let k = crate::logic::arity(a, &crate::expand::set_def).ok()?;
    let inputs = match crate::expand::function_sides(f) {
        Some((n, _)) => n,
        None => {
            let r = crate::relation::of(f)?;
            crate::relation::as_function(&r, params).ok()??;
            r.left.vars.len()
        }
    };
    if inputs != k {
        return None;
    }
    let names: &[&str] = match k {
        1 => &["t"],
        2 => &["u", "v"],
        3 => &["t", "u", "v"],
        _ => return None,
    };
    let args: Vec<Expr> = names.iter().map(|n| Expr::Var(n.to_string())).collect();
    let input = if args.len() == 1 { args[0].clone() } else { Expr::Tuple(args.clone()) };
    Some(SetE::Builder { point: Expr::Apply { name: f.to_string(), primes: 0, args }, cond: Box::new(Formula::In(input, a.clone())) })
}

/// ⇔ で関係を定義する行 `x ∼ y ⇔ 条件`・`(x, y) ≼ (u, v) ⇔ 条件`（文書 13 の RL1）。定義は [`crate::expand::Defs::parse`] が集める。
/// この行が定義なら、2 つ組の関係はそのグラフ（集合の定義の行と同じ）を描き、4 つ組（平面の点どうし）は描かずに説明を出す。
/// 名前がスライダー・関数・ほかの定義で使われていれば誤り。⇔ の定義の形でなければ None
fn relation_definition_line(source: &str, params: &Params, space: &Space) -> Option<Result<Plot, String>> {
    let (name, left, _, cond) = crate::parser::relation_head(source)?;
    if !crate::expand::definable(&name) {
        return None;
    }
    if crate::expand::relation_line(&name).as_deref() != Some(source.trim()) {
        let taken = params.contains_key(name.as_str()) || crate::expand::names().contains(&name);
        if taken {
            return Some(Err(format!("{name} はもう定義されています（関係の名前には、ほかの文字を使ってください）")));
        }
        // 条件が読めなかった（定義にならなかった）なら、その誤りを出す
        return Some(match crate::parser::parse_formula(&cond, &crate::expand::names()) {
            Err(e) => Err(e.to_string()),
            Ok(_) => Err(format!("{name} の定義を読めませんでした")),
        });
    }
    crate::expand::mark_def_line(&name, None);
    if left.len() == 2 {
        // 台が平面の点の有限集合なら、⚙「見せ方」の有向グラフで描ける（文書 13 の FN1）
        if let Some(p) = crate::expand::set_def(&name).and_then(|set| crate::diagram::finite_plot(&crate::parser::Formula::Set(set), params)) {
            return Some(Ok(p));
        }
        crate::expand::set_kind(PLANE_RELATION.into());
        return Some(Ok(Plot::Multi(Vec::new())));
    }
    let set = crate::expand::set_def(&name)?;
    Some(compile_formula(&crate::parser::Formula::Set(set), params, space))
}

/// 割り切る・割り切らないだけの行 `3 ∣ 12`・`5 ∤ 12`・`a ∣ 12`（a はスライダー・定義）と、複素数を並べた集合の上の ∀・∃: 座標などの決まらない文字が無ければ、成り立つか。ほかの行は None
fn divides_row(source: &str, params: &Params) -> Option<Result<Plot, String>> {
    // 複素数を並べた集合の上の ∀・∃ は、読んだときに要素ごとの条件に開いてある（`views/complex_sets.rs`）
    // 割り切るを条件に使う定義 `a H b ⇔ a ∣ b` は、別の道
    if source.contains('⇔') {
        return None;
    }
    let listed = source.starts_with("@forall(") || source.starts_with("@exists(");
    if listed && !crate::views::complex_sets::over_listed(source) || !listed && !source.contains(['∣', '∤']) {
        return None;
    }
    let mut depth = 0i32;
    let outside = source.chars().filter(|&c| {
        depth += i32::from("([{⟦⦃".contains(c)) - i32::from(")]}⟧⦄".contains(c));
        depth == 0 && matches!(c, '∣' | '∤')
    });
    if !listed && outside.count() != 1 {
        return None;
    }
    let cond = crate::parser::parse_formula(source, &crate::expand::names()).ok()?;
    // 1 点だけの集合 {t ∣ 条件} に、点が入るか
    let set = crate::parser::SetE::Builder { point: Expr::Var("#row".into()), cond: Box::new(cond) };
    let eliminate = |_: &crate::parser::Formula| Err("割り切るかどうかを決められません".to_string());
    let text = match crate::belongs::judge(&Expr::Num(0.0), &set, params, &eliminate)? {
        Ok(crate::belongs::Answer::Unsure(why)) => format!("真偽は決められません（{why}）"),
        Ok(answer) => {
            let yes = answer == crate::belongs::Answer::Yes;
            // 並べた元のうち、例（真の ∃）・反例（偽の ∀）になるもの
            let at = if listed && yes == source.starts_with("@exists(") { crate::views::complex_sets::counted::witness(source) } else { None };
            let at = at.map_or(String::new(), |t| format!("。{}: {t}", if yes { "例" } else { "反例" }));
            format!("{}{at}", if yes { "成り立つ（真）" } else { "成り立たない（偽）" })
        }
        Err(e) => return Some(Err(e)),
    };
    crate::views::note_sliders(source, params);
    crate::expand::set_kind(format!("{text}{}", crate::claim::when_text(&crate::expand::used_params(), params)));
    Some(Ok(Plot::Multi(Vec::new())))
}

/// 座標を使わない点の所属の行 `A ∈ C`・`(1, 0) ∈ C`・`A ∉ C`（A は点の定義。2026-12-09 の AB2c の Q7・Q10）:
/// 成り立つかを説明に出し、図形は描かない（点 A・図形 C はそれぞれの行が描く）。当てはまらなければ None。計算は [`crate::belongs`]
pub(crate) fn constant_membership(f: &crate::parser::Formula, params: &Params, space: &Space) -> Option<Result<Plot, String>> {
    use crate::parser::Formula;
    let (p, set, negated) = match f {
        Formula::In(p, s) => (p, s, false),
        Formula::Not(g) => match &**g {
            Formula::In(p, s) => (p, s, true),
            _ => return None,
        },
        _ => return None,
    };
    let eliminate = |g: &Formula| crate::logic::eliminate(g, params, &quant_options(space), &crate::expand::set_def);
    let before = crate::expand::notes();
    let mut answer = crate::belongs::judge(p, set, params, &eliminate)?;
    // 数値の近さで「入る」と見えた・決まらなかった数は、集合の端が取られるかで決め直す（1 ∈ {tanh t ∣ t ∈ ℝ} は偽）
    let numeric = crate::expand::notes().len() > before.len();
    let unsure = matches!(&answer, Ok(crate::belongs::Answer::Unsure(_)));
    if (unsure || numeric && matches!(&answer, Ok(crate::belongs::Answer::Yes))) && crate::belongs::short_number(p, params) {
        // 「入る」と確かめてあったものは、そのまま
        if let Some(sure) = crate::claim::number_in(p, set, params).filter(|sure| unsure || !sure) {
            crate::expand::clear_notes();
            before.iter().for_each(|n| crate::expand::add_note(n));
            answer = Ok(if sure { crate::belongs::Answer::Yes } else { crate::belongs::Answer::No });
        }
    }
    let text = match answer {
        Ok(crate::belongs::Answer::Unsure(why)) => format!("真偽は決められません（{why}）"),
        Ok(answer) => if (answer == crate::belongs::Answer::Yes) != negated { "成り立つ（真）".into() } else { "成り立たない（偽）".into() },
        Err(e) => return Some(Err(e)),
    };
    // 点と集合の定義の中のスライダーも、答えの条件（(1, 1) ∈ D の D の a）
    crate::expand::note_reached(f, params);
    crate::expand::set_kind(format!("{text}{}", crate::claim::when_text(&crate::expand::used_params(), params)));
    Some(Ok(Plot::Multi(Vec::new())))
}

/// 条件で決まる軌跡（`docs/plan-locus-complex-integral.md` の L3）: `⦃P ∣ |P − A| = 2|P − B|⦄` の点の名前 P が、
/// 座標・媒介変数・パラメータ・定義のどれでもなければ、P を表示中の座標の組 (x, y)（条件の中の点が 3 成分なら (x, y, z)）に置き換える。
/// 角の条件 ∠APB = π/2（`@angle(A, P, B) = π/2`）は、P = A・B で 0/0 にならないように、内積 (A − P)·(B − P) = 0 に直す
pub(crate) fn named_point_set(f: &crate::parser::Formula, params: &Params) -> crate::parser::Formula {
    use crate::parser::{Chain, Formula, SetE};
    let Formula::Set(SetE::Builder { point: Expr::Var(name), cond }) = f else { return f.clone() };
    let defined = crate::expand::expand(&Expr::Var(name.clone()), params).map_or(true, |e| e != Expr::Var(name.clone()));
    if coord_index(name).is_some() || is_param_var(name) || params.contains_key(name.as_str()) || defined {
        return f.clone();
    }
    // 条件が数と言っている名前（n ∈ ℤ・n ∈ [0, 5]・0 ≤ a ≤ 1）は、平面の点でなく数直線の数（文書 26 の SN4）
    if says_number(cond, name, params) {
        return f.clone();
    }
    // 範囲は書いていないが、数としてだけ使える形 {a ∣ a³ = 8}（点では誤りになる）: {x ∣ x³ = 8} と同じ
    let mut names = Vec::new();
    cond.collect_vars(&mut names);
    if (numeric_condition(cond, name, &[]) || put_in_numbers(cond, name, params)) && !names.iter().any(|n| n == "x") {
        let x = Expr::Var("x".into());
        let cond = crate::logic::substitute(cond, &|v: &str| (v == name).then(|| x.clone()));
        return Formula::Set(SetE::Builder { point: x, cond: Box::new(cond) });
    }
    // 条件の中の、定義された点の成分の数（無ければ 2）
    let mut names = Vec::new();
    cond.collect_vars(&mut names);
    let dims = names
        .iter()
        .filter(|n| *n != name)
        .find_map(|n| match crate::expand::expand(&Expr::Var(n.clone()), params) {
            Ok(Expr::Tuple(items)) if (2..=3).contains(&items.len()) => Some(items.len()),
            _ => None,
        })
        .unwrap_or(2);
    let coords: Vec<Expr> = ["x", "y", "z"][..dims].iter().map(|c| Expr::Var((*c).into())).collect();
    let point = Expr::Tuple(coords.clone());
    let right_angle = |e: &Expr| {
        Program::compile_with(&crate::expand::expand(e, params).ok()?, &[], params).ok().and_then(|p| {
            let mut o = [C::new(0.0, 0.0)];
            p.eval_batch(&[], &mut o);
            ((o[0].re - std::f64::consts::FRAC_PI_2).abs() < 1e-12 && o[0].im == 0.0).then_some(())
        })
    };
    let angle = |g: &Formula| -> Formula {
        match g {
            Formula::Chain(Chain { exprs, rels, pos }) if rels.len() == 1 && rels[0] == Rel::Eq => {
                let swap = |a: &Expr, b: &Expr| match a {
                    Expr::Op { op, args } if op == "angle" && args.len() == 3 && right_angle(b).is_some() => {
                        let sub = |u: &Expr, v: &Expr| Expr::Bin(BinOp::Sub, Box::new(u.clone()), Box::new(v.clone()));
                        Some(Expr::Op { op: "dot".into(), args: vec![sub(&args[0], &args[1]), sub(&args[2], &args[1])] })
                    }
                    _ => None,
                };
                match swap(&exprs[0], &exprs[1]).or_else(|| swap(&exprs[1], &exprs[0])) {
                    Some(d) => Formula::Chain(Chain { exprs: vec![d, Expr::Num(0.0)], rels: rels.clone(), pos: pos.clone() }),
                    None => g.clone(),
                }
            }
            _ => g.clone(),
        }
    };
    let cond = match &**cond {
        Formula::And(v) => Formula::And(v.iter().map(angle).collect()),
        g => angle(g),
    };
    let cond = crate::logic::substitute(&cond, &|v: &str| (v == name).then(|| point.clone()));
    Formula::Set(SetE::Builder { point, cond: Box::new(cond) })
}

/// 式の中で、名前 `name` を数としてだけ使える形で使っているか: 累乗 a³・e^a・数との和 a + 1・sin a（点では、どれも誤り）
/// `reals` は、数の範囲を動く束縛した名前（|a − t²| < 1 の t）
fn used_as_number(e: &Expr, name: &str, reals: &[String]) -> bool {
    let itself = |e: &Expr| matches!(e, Expr::Var(v) if v == name);
    fn scalar(e: &Expr, reals: &[String]) -> bool {
        match e {
            Expr::Num(_) | Expr::Const(_) => true,
            Expr::Var(v) => reals.contains(v),
            Expr::Neg(a) => scalar(a, reals),
            Expr::Bin(_, a, b) => scalar(a, reals) && scalar(b, reals),
            Expr::Call(_, v) => v.iter().all(|a| scalar(a, reals)),
            _ => false,
        }
    }
    let number = |e: &Expr| scalar(e, reals);
    let go = |e: &Expr| used_as_number(e, name, reals);
    match e {
        Expr::Bin(BinOp::Pow, a, b) if itself(a) && number(b) || number(a) && itself(b) => true,
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) if itself(a) && number(b) || number(a) && itself(b) => true,
        Expr::Bin(_, a, b) => go(a) || go(b),
        Expr::Neg(a) => go(a),
        // |P| は点の長さ、Re・Im・arg・共役は複素数の点にも
        Expr::Call(f, v) => {
            use crate::functions::Func;
            !matches!(f, Func::Abs | Func::Re | Func::Im | Func::Arg | Func::Conj) && matches!(v.as_slice(), [a] if itself(a)) || v.iter().any(go)
        }
        _ => false,
    }
}

/// 条件のどこかに、名前 `name` を数としてだけ使える形があるか
fn numeric_condition(cond: &crate::parser::Formula, name: &str, reals: &[String]) -> bool {
    use crate::parser::Formula;
    let used = |e: &Expr| used_as_number(e, name, reals);
    let go = |g: &Formula| numeric_condition(g, name, reals);
    match cond {
        Formula::Chain(c) => c.exprs.iter().any(used),
        Formula::Ne(a, b) => used(a) || used(b),
        Formula::And(v) | Formula::Or(v) => v.iter().any(go),
        Formula::Not(a) => go(a),
        Formula::Implies(a, b) | Formula::Iff(a, b) => go(a) || go(b),
        Formula::Quant { var, range, body, .. } if var != name => {
            let real = range.as_ref().is_none_or(|s| crate::logic::arity(s, &crate::expand::set_def) == Ok(1));
            let mut inner: Vec<String> = reals.iter().filter(|v| *v != var).cloned().collect();
            inner.extend(real.then(|| var.clone()));
            numeric_condition(body, name, &inner)
        }
        _ => false,
    }
}

/// 名前から作った数を、数の集合に入れる条件があるか: k − 2 ∈ S・g(k) ∈ S（S は 1 次元。文書 29）
fn put_in_numbers(cond: &crate::parser::Formula, name: &str, params: &Params) -> bool {
    use crate::parser::Formula;
    match cond {
        Formula::In(e, set) => stays_number(e, name, params) && crate::logic::arity(set, &crate::expand::set_def) == Ok(1),
        Formula::And(v) | Formula::Or(v) => v.iter().any(|g| put_in_numbers(g, name, params)),
        Formula::Not(a) => put_in_numbers(a, name, params),
        _ => false,
    }
}

/// 名前 `name` に数を入れると数になり、点を入れると点か誤りになる式か（|p|・p·A・p_1 は、点から数を作るので偽）
fn stays_number(e: &Expr, name: &str, params: &Params) -> bool {
    let go = |e: &Expr| stays_number(e, name, params);
    let number = |e: &Expr| Program::compile_with(e, &[], params).is_ok();
    match e {
        Expr::Var(v) => v == name,
        Expr::Neg(a) => go(a),
        Expr::Bin(_, a, b) => go(a) && (go(b) || number(b)) || go(b) && number(a),
        Expr::Call(f, v) => *f != crate::functions::Func::Abs && matches!(v.as_slice(), [a] if go(a)),
        Expr::Apply { name: f, args, .. } => matches!(args.as_slice(), [a] if go(a)) && crate::expand::function_sides(f).is_some_and(|(n, _)| n == 1),
        _ => false,
    }
}

/// 条件が、名前 `name` を数と言っているか: 1 次元の集合への所属か、数との大小（点には無い）。「かつ」はどれか 1 つ、「または」は全部の枝で
fn says_number(cond: &crate::parser::Formula, name: &str, params: &Params) -> bool {
    use crate::parser::Formula;
    let itself = |e: &Expr| matches!(e, Expr::Var(v) if v == name);
    match cond {
        Formula::In(e, set) => itself(e) && crate::logic::arity(set, &crate::expand::set_def) == Ok(1),
        Formula::Chain(c) => c.exprs.windows(2).zip(&c.rels).any(|(w, r)| {
            let number = |e: &Expr| Program::compile_with(e, &[], params).is_ok();
            *r != Rel::Eq && ((itself(&w[0]) && number(&w[1])) || (itself(&w[1]) && number(&w[0])))
        }),
        Formula::And(v) => v.iter().any(|g| says_number(g, name, params)),
        Formula::Or(v) => !v.is_empty() && v.iter().all(|g| says_number(g, name, params)),
        _ => false,
    }
}

/// 像として描く集合の要素式と条件。束縛した名前（[`crate::bound::names`]）だけの組は、通常の座標条件として扱う。
fn image_builder<'a>(f: &'a crate::parser::Formula, params: &Params) -> Option<(&'a Expr, &'a crate::parser::Formula)> {
    use crate::parser::{Formula, SetE};
    let Formula::Set(SetE::Builder { point, cond }) = f else { return None };
    let image = Some((point, &**cond));
    let Some(seen) = crate::bound::distinct_names(point).filter(|_| matches!(point, Expr::Tuple(_))) else { return image };
    let bound = crate::bound::names(point, cond, &|n| params.contains_key(n));
    let is_bound = |n: &&str| bound.iter().any(|b| b == n);
    // スライダーのままの名前がある
    if seen.iter().any(|n| params.contains_key(*n) && !is_bound(n)) {
        return image;
    }
    let coordinate = |n: &&str| coord_index(crate::bound::shown(n)).is_some();
    let standard = seen.iter().filter(|n| coordinate(n) || is_param_var(crate::bound::shown(n))).count();
    if standard == seen.len() {
        return None;
    }
    let declares = |f: fn(&Formula, &dyn Fn(&Expr) -> bool, &mut Vec<String>)| {
        let mut out = Vec::new();
        f(cond, &|e| Program::compile_with(e, &[], params).is_ok(), &mut out);
        seen.iter().filter(|n| out.iter().any(|d| d == **n)).count()
    };
    if standard > 0 {
        // 座標の名前の無い組 {(s, t) ∣ s² + t² < 1} は、宣言が足りなくても座標条件。ほかは像
        let whole = !seen.iter().any(|n| coordinate(&n)) && seen.iter().all(|n| is_bound(&n));
        return if whole && declares(crate::bound::declared) < seen.len() { None } else { image };
    }
    if !seen.iter().all(|n| is_bound(&n)) && declares(crate::bound::ranged) > 0 {
        return image;
    }
    None
}

/// 「または」（∪）を平らに並べる
fn flatten_or(f: &crate::parser::Formula, out: &mut Vec<crate::parser::Formula>, active: &mut Vec<String>) -> Result<(), String> {
    use crate::parser::{Formula, SetE};
    match f {
        Formula::Or(v) => v.iter().try_for_each(|g| flatten_or(g, out, active)),
        Formula::Set(SetE::Union(a, b)) => {
            flatten_or(&Formula::Set((**a).clone()), out, active)?;
            flatten_or(&Formula::Set((**b).clone()), out, active)
        }
        Formula::Set(SetE::Named(name)) => {
            if active.contains(name) {
                return Err(format!("集合 {name} の定義が循環しています"));
            }
            if let Some(set) = crate::expand::set_def(name) {
                active.push(name.clone());
                flatten_or(&Formula::Set(set), out, active)?;
                active.pop();
            } else {
                out.push(f.clone());
            }
            Ok(())
        }
        g => {
            out.push(g.clone());
            Ok(())
        }
    }
}

/// 二成分の集合を、座標条件から xy 平面上の像として描く。
fn planar_set(set: &crate::parser::SetE, params: &Params, space: &Space) -> Result<Plot, String> {
    let names = [" set planar first", " set planar second"];
    let at = Expr::Tuple(names.iter().map(|n| Expr::Var((*n).into())).collect());
    let condition = crate::logic::member(&at, set, &crate::expand::set_def)?;
    // 二成分目までの束縛名を置換してから、条件に残った高さなどを平面の値にする。
    // 例えば元の要素が (z,x) でも、束縛された z と外側の高さを混同しない。
    let condition = crate::logic::substitute(&condition, &|name| {
        if let Some(i) = names.iter().position(|n| *n == name) {
            Some(Expr::Var(coord_name(i)))
        } else {
            coord_index(name).filter(|&i| i >= 2).map(|_| Expr::Num(0.0))
        }
    });
    let point = Expr::Tuple((0..2).map(|i| Expr::Var(coord_name(i))).collect());
    crate::set_image::compile(&point, &condition, params, space)
}

/// 2 成分の集合の所属の条件（[`planar_set`] と同じ置き換え）。2D 表示で、領域として描くときに使う（文書 11 の BD2）
fn planar_condition(set: &crate::parser::SetE, space: &Space) -> Result<crate::parser::Formula, String> {
    let names = [" set planar first", " set planar second"];
    let at = Expr::Tuple(names.iter().map(|n| Expr::Var((*n).into())).collect());
    let condition = crate::logic::member(&at, set, &crate::expand::set_def)?;
    let shown = space.shown();
    Ok(crate::logic::substitute(&condition, &|name| {
        if let Some(i) = names.iter().position(|n| *n == name) {
            Some(Expr::Var(shown[i].clone()))
        } else {
            coord_index(name).filter(|_| name != shown[0] && name != shown[1]).map(|_| Expr::Num(0.0))
        }
    }))
}

/// 不等式の領域（[`Plot::System`] の等式なし）に、所属の式を持たせる（文書 11 の BD2。3D の面の型は BD4。`dims` は表示の次元）。
/// 原子は `cuts` と同じく、座標系の名前・回転・隠れた座標の値を入れて、表示中の 3 つの座標の式にする。作れなければそのまま
fn with_scene(mut plot: Plot, clauses: &[Vec<crate::logic::Lit>], params: &Params, space: &Space, dims: usize) -> Plot {
    let Plot::System { eqs, scene, .. } = &mut plot else { return plot };
    if !eqs.is_empty() {
        return plot;
    }
    let compile = |e: &Expr| shown_program(e, params, space);
    if let Ok(mut s) = crate::boundary::SetScene::from_lits(clauses, dims, &compile) {
        // 原子の式も、`g` と同じ表示中の 3 つの座標の式にしておく（注目する点で記号微分する。文書 15 の PI5）
        for a in &mut s.atoms {
            a.expr = a.expr.as_ref().map(|e| shown_expr(e, space));
        }
        *scene = Some(Box::new(s));
    }
    plot
}

/// 式を、座標系の名前・回転を入れて、表示中の 3 つの座標の式にする（[`shown_program`] の式の側）
fn shown_expr(e: &Expr, space: &Space) -> Expr {
    let e = rename_coords(e, space);
    match space.rotation_matrix() {
        Some(m) => rotate_coords(&e, &m, space),
        None => e,
    }
}

/// 式を、座標系の名前・回転・隠れた座標の値を入れて、表示中の 3 つの座標の式にする（`cuts` と同じ）
fn shown_program(e: &Expr, params: &Params, space: &Space) -> Result<Program, String> {
    let shown = space.shown();
    let refs: [&str; 3] = [&shown[0], &shown[1], &shown[2]];
    Program::compile_with(&shown_expr(e, space), &refs, &space.with_hidden(params))
}

/// 式が縦の座標（表示中の 3 つ目）を使うか。コンパイルできなければ使うとみなす
fn uses_vertical(e: &Expr, params: &Params, space: &Space) -> bool {
    shown_program(e, params, space).map_or(true, |p| p.uses_var_index(2))
}

/// ∃・∀ を消す設定（文書 13 の RL3）: 等分の数は「範囲で重ねる枚数」、範囲の無い ∃・∀ は表示範囲の横と縦（3D は 3 つ）の広いほうで探す（D10）
fn quant_options(space: &Space) -> crate::logic::QuantOptions {
    let b = crate::expand::view_box();
    let k = if flat_view() { 2 } else { 3 };
    let view = (0..k)
        .map(|i| (b[2 * i], b[2 * i + 1]))
        .filter(|(lo, hi)| lo.is_finite() && hi.is_finite() && hi > lo)
        .max_by(|p, q| (p.1 - p.0).total_cmp(&(q.1 - q.0)))
        .unwrap_or((-10.0, 10.0));
    // 座標ごとの表示範囲。式の座標が回っていれば、箱の角までの長さ
    let far = b.iter().fold(0.0f64, |m, v| m.max(v.abs())) * 3f64.sqrt();
    let turned = space.rotation_matrix().is_some();
    let ranges = (0..space.shown().len().min(3)).map(|i| if turned { (-far, far) } else { (b[2 * i], b[2 * i + 1]) }).collect();
    crate::logic::QuantOptions { samples: space.samples, view, coords: space.shown().to_vec(), ranges }
}

/// 論理式の中の ∃・∀ を消し（[`crate::logic::eliminate`]）、近似の注記を説明に足す
fn eliminate_quantifiers(f: &crate::parser::Formula, params: &Params, space: &Space) -> Result<crate::parser::Formula, String> {
    let (f, notes) = crate::logic::eliminate(f, params, &quant_options(space), &crate::expand::set_def)?;
    for n in notes {
        crate::expand::add_note(&n);
    }
    Ok(f)
}

/// 論理式・集合を描く（[`compile_logic`] の本体）。∃ の等式が解けない集合は、範囲で重ねる道（[`swept_set`]）で
fn compile_formula(formula: &crate::parser::Formula, params: &Params, space: &Space) -> Result<Plot, String> {
    // 座標に値としての ∧・∨・⊕・¬ を使う条件・集合は、0・1 の点を調べて点で描く（文書 32 の BA1）
    if let Some(plot) = crate::value_logic::draw::formula(formula, params, space)? {
        return Ok(plot);
    }
    let notes = crate::expand::notes();
    compile_solved(formula, params, space).or_else(|e| {
        // 途中までの注記は、別の道の図には付けない
        let failed = crate::expand::notes();
        let set_notes = |v: &[String]| {
            crate::expand::clear_notes();
            v.iter().for_each(|n| crate::expand::add_note(n));
        };
        set_notes(&notes);
        swept_set(formula, params, space).ok_or_else(|| {
            set_notes(&failed);
            e
        })
    })
}

/// [`compile_formula`] の、∃・∀ を消して描く道
fn compile_solved(formula: &crate::parser::Formula, params: &Params, space: &Space) -> Result<Plot, String> {
    use crate::logic::Op;
    use crate::parser::Formula;
    let lookup = crate::expand::set_def;
    // 台が有限集合の関係の逆関係・合成・像・逆像（文書 13 の FN3）: 全部の組を調べて、格子の点・数直線の点か ⚙「見せ方」の矢印図
    if let Some(plot) = crate::diagram::arrows::derived_plot(formula, params) {
        return Ok(plot);
    }
    // ⋃・⋂ の各項にも、通常の集合と同じ次元の扱いを適用する。
    let formula = crate::expand::expand_big(formula, params)?;
    // 複素数の方程式のある集合は、解の点に（文書 26 の SN19）
    crate::views::complex_sets::note(&formula);
    let formula = crate::views::complex_sets::points(&formula, params).unwrap_or(formula);
    // 行に書いた逆関係・合成・像・逆像（文書 13 の RL4）: 写像の像は像集合、ほかは標準の点の {点 ∣ 条件}
    let formula = open_derived(&formula, params)?;
    // 条件の途中・集合の中・入れ子の ∃・∀ を、代入・中間値の定理・等分点の最小と最大で消す（文書 13 の RL3）
    // 条件の中の像の所属（x ∈ {1/n ∣ n ∈ ℕ}）も、消すときに ∃ に開く
    // 集合の計算 A + B・rA（文書 26 の SN18）の中身は、スライダーの今の値で計算した数の式なので、∃ を消した式と同じに扱う
    let made = std::cell::Cell::new(false);
    let watch = |n: &str| {
        made.set(made.get() || crate::views::setmath::is_made(n));
        lookup(n)
    };
    let quantified = crate::logic::has_quantifier(&formula, &watch) || crate::logic::open_images(&formula, &lookup).is_some();
    let _loose = LooseNumbers::enter(match () {
        _ if params.is_empty() => Loose::No,
        _ if made.get() || crate::views::disc::condition::made() || crate::space::numbers_put() || crate::views::operators::numbers_put() || crate::views::function_spaces::numbers_put() => Loose::All,
        _ if quantified => Loose::Most,
        _ => Loose::No,
    });
    // ∃k ∈ ℤ, 7 = dk: 番号の範囲が決まれば、∃ を消さずに全部の組を調べる（文書 33 の残りの組 2）
    if quantified {
        if let Some(plot) = crate::set_image::whole_numbers(&formula, params, space)? {
            return Ok(plot);
        }
    }
    let formula = eliminate_quantifiers(&formula, params, space)?;
    // 項の多い ⋃_{n=1}^{100} U_n も
    if quantified || has_wide_or(&formula) {
        if let Some(mut plot) = wide_union(&formula, params, space)? {
            if let Plot::Multi(parts) = &mut plot {
                crate::set_image::join(parts, &[], params, space);
            }
            return Ok(plot);
        }
    }
    // 有向グラフ（文書 13 の FN1。⚙「見せ方」で選んだときだけ。有向グラフにできる行かも覚える）
    if let Some(plot) = crate::diagram::finite_plot(&formula, params) {
        return Ok(plot);
    }
    // 台が有限集合の集合 `⦃(a, b) ∣ ((a, b) ∈ A × A) ∧ 条件⦄`（文書 13 の FN0）: 台のすべての点を調べ、入る点を描く
    if let Some(plot) = finite_members(&formula, params) {
        return Ok(plot);
    }
    // 点の列・媒介変数 1 つの曲線（像集合）の閉包（文書 11 の PT3）: 集積点・開いた端に加わる点・線分を足す
    if let Some(plot) = image_closure(&formula, params, space)? {
        return Ok(plot);
    }
    // ∂・閉包・内部・外部（文書 11 の BD3）: 所属の式を木のまま持って描く
    if crate::logic::has_topology(&formula, &lookup) {
        return topology_formula(&formula, params, space);
    }
    let formula = named_point_set(&formula, params);
    // 和と集合名を開き、像集合を含むときは枝ごとに描く。
    let mut parts = Vec::new();
    flatten_or(&formula, &mut parts, &mut Vec::new())?;
    if let [single] = parts.as_slice() {
        if let Some((point, cond)) = image_builder(single, params) {
            return crate::set_image::compile(point, cond, params, space);
        }
    }
    let images = parts.iter().any(|p| image_builder(p, params).is_some());
    let arities: Vec<_> = parts.iter().map(|p| {
        crate::logic::as_set(p).and_then(|s| crate::logic::arity(&s, &lookup).ok())
    }).collect();
    let has_plane = arities.contains(&Some(2));
    if !images && has_plane && arities.iter().all(|a| matches!(a, Some(0 | 2))) {
        if let Some(set) = crate::logic::as_set(&Formula::Or(parts.clone())) {
            // 2D 表示では、像集合でなく所属の条件の領域として描く（境目の線の種類が付く。文書 11 の BD2・#128）
            // 等式だけの条件（整数の点・曲線）は、今までどおり像集合の道（点・曲線の描き方がそちらにある）
            if flat_view() && !space.complex_coords {
                let condition = planar_condition(&set, space)?;
                let shown: Vec<String> = space.shown().to_vec();
                if let Ok(cs) = crate::logic::clauses(&condition, &shown, &lookup) {
                    if cs.iter().flatten().all(|l| l.op != Op::Eq) {
                        return compile_formula(&condition, params, space);
                    }
                    // 領域と、曲線・点の和（文書 26 の SN8）: 縁の線の種類は和の全体の所属で決める
                    if let Some(plot) = region_union(&cs, params, space)? {
                        return Ok(plot);
                    }
                }
            }
            return planar_set(&set, params, space);
        }
    }
    if parts.len() > 1 && (images || has_plane) {
        let mut plots = parts.iter().map(|part| crate::set_image::in_union(compile_formula(part, params, space)?)).collect::<Result<Vec<_>, _>>()?;
        // 曲線の端の ○ は、和の全体で決める（文書 26 の SN11）
        crate::set_image::join(&mut plots, &parts, params, space);
        return Ok(Plot::Multi(plots));
    }
    let clauses = crate::logic::clauses(&formula, &point_coords(&formula, space), &lookup)?;
    compile_clauses(clauses, params, space)
}

/// 集合の点の成分に当てる座標の名前。ふつうは表示中の座標（横・奥・縦の順）。表示中の座標が x, y, z の並べ替え（2D の yz・zx 平面の切り口）で、
/// 点が 3 成分の集合なら、いつも $(x, y, z)$: 表示の順に当てると、`⦃(x,y,z)∣…⦄` の座標が入れ替わり、同じ条件の不等式の行と違う図になる
/// （文書 30 の DF12 で見つけた）
fn point_coords(formula: &crate::parser::Formula, space: &Space) -> Vec<String> {
    let shown = space.shown().to_vec();
    let mut order = space.axes;
    order.sort();
    let lookup = crate::expand::set_def;
    let solid = order == [0, 1, 2] && space.axes != order && crate::logic::as_set(formula).is_some_and(|s| crate::logic::arity(&s, &lookup) == Ok(3));
    if solid { order.map(coord_name).to_vec() } else { shown }
}

/// 項の数が上限（[`crate::logic::MAX_CLAUSES`]）を超える「または」が、条件か、条件で書いた集合の中にあるか
fn has_wide_or(f: &crate::parser::Formula) -> bool {
    use crate::parser::{Formula, SetE};
    match f {
        Formula::Or(v) => v.len() > crate::logic::MAX_CLAUSES || v.iter().any(has_wide_or),
        Formula::And(v) => v.iter().any(has_wide_or),
        Formula::Not(a) => has_wide_or(a),
        Formula::Set(SetE::Builder { cond, .. }) | Formula::In(_, SetE::Builder { cond, .. }) => has_wide_or(cond),
        _ => false,
    }
}

/// ∃・∀ を値ごとの代入で消して、かたまりが上限（[`crate::logic::MAX_CLAUSES`]）を超えた図形（文書 26 の SN7。∃k ∈ {1, …, 200}, x = k/100）を、
/// 点・領域・曲線に分けて描く。数直線の集合は、区間と点の並びにまとめる。上限までなら None（今までの道）
fn wide_union(formula: &crate::parser::Formula, params: &Params, space: &Space) -> Result<Option<Plot>, String> {
    use crate::logic::{Lit, Op, MAX_CLAUSES};
    use crate::parser::{Formula, SetE};
    let lookup = crate::expand::set_def;
    // ⋃_{n=1}^{100} U_n を開いたものは、{x ∣ x ∈ U_1 ∨ …}・{(x, y) ∣ …} に
    let built;
    let formula = match formula {
        Formula::Or(v) if v.iter().all(|g| matches!(g, Formula::Set(_))) => {
            let sets: Vec<&SetE> = v.iter().filter_map(|g| if let Formula::Set(s) = g { Some(s) } else { None }).collect();
            let coord = |k: usize| space.shown().get(k).map(|n| Expr::Var(n.clone()));
            let point = match sets.first().map(|s| crate::logic::arity(s, &lookup)) {
                Some(Ok(1)) => coord(0),
                Some(Ok(2)) => coord(0).zip(coord(1)).map(|(a, b)| Expr::Tuple(vec![a, b])),
                _ => None,
            };
            let Some(point) = point else { return Ok(None) };
            let cond = Formula::Or(sets.into_iter().map(|s| Formula::In(point.clone(), s.clone())).collect());
            built = Formula::Set(SetE::Builder { point, cond: Box::new(cond) });
            &built
        }
        f => f,
    };
    let (point, cond) = match formula {
        Formula::Set(SetE::Builder { point, cond }) => (Some(point), &**cond),
        Formula::Set(_) | Formula::In(..) => return Ok(None),
        f => (None, f),
    };
    let shown: Vec<String> = space.shown().to_vec();
    // 条件の中の集合（x ∈ {1/n ∣ n ∈ ℕ} の ∃ を消した中身）も開いて数える。開けなければ書いたまま
    let opened = crate::logic::resolve(cond, &shown, &lookup).ok();
    let cond = opened.as_ref().unwrap_or(cond);
    if crate::logic::atoms_at_most(cond, MAX_CLAUSES) {
        return Ok(None);
    }
    // 像 {f(t) ∣ 条件} なら、入力の名前
    let mut image = None;
    let names: Vec<String> = match point {
        Some(p) => match crate::bound::distinct_names(p) {
            Some(v) if v.len() <= 3 && v.iter().all(|n| !params.contains_key(*n)) => v.into_iter().map(String::from).collect(),
            _ => {
                let mut v = Vec::new();
                p.collect_vars(&mut v);
                v.retain(|n| !params.contains_key(n));
                image = Some(match p {
                    Expr::Tuple(items) => items.clone(),
                    e => vec![e.clone()],
                });
                v
            }
        },
        None => shown[..if flat_view() { 2 } else { space.dims.min(3) }].to_vec(),
    };
    let dots = |points: Vec<[f64; 3]>| Plot::Points { points, line: false, sequence: None };
    let set_of = |cond: Formula| Formula::Set(SetE::Builder { point: point.cloned().unwrap_or(Expr::Num(0.0)), cond: Box::new(cond) });
    let gather = |points: Vec<[f64; 3]>, mut plots: Vec<Plot>| {
        if !points.is_empty() {
            if plots.is_empty() {
                crate::expand::set_kind(format!("点 {} 個", points.len()));
            }
            plots.push(dots(points));
        }
        if plots.len() == 1 { plots.pop().unwrap_or(Plot::Multi(Vec::new())) } else { Plot::Multi(plots) }
    };
    if point.is_some() && names.len() == 1 && image.is_none() {
        if let Some(spans) = crate::logic::line_spans(cond, &names[0], params, &lookup) {
            let (points, lines): (Vec<_>, Vec<_>) = spans.into_iter().partition(|s| s.is_point());
            let plots = lines.chunks(MAX_CLAUSES).map(|c| compile_formula(&set_of(crate::logic::spans_formula(c, &names[0])), params, space)).collect::<Result<Vec<_>, _>>()?;
            return Ok(Some(gather(points.iter().map(|s| [s.lo, 0.0, 0.0]).collect(), plots)));
        }
    }
    let Some(clauses) = crate::logic::many_clauses(cond, params, &shown, &lookup)? else { return Ok(None) };
    if clauses.len() <= MAX_CLAUSES {
        return Ok(None);
    }
    // 座標が全部、数に決まるかたまりは点
    let (mut points, mut regions, mut curves) = (Vec::new(), Vec::new(), Vec::new());
    for c in clauses {
        match crate::logic::single_point(&c, &names, params) {
            Some(Some(p)) => {
                let put = |e: &Expr| e.substitute(&|v: &str| names.iter().position(|n| n == v).map(|k| Expr::Num(p[k])));
                let p = match &image {
                    // 値の無い点（1/0）は無い
                    Some(items) => match crate::expand::expand(&Expr::Tuple(items.iter().map(put).collect()), params)? {
                        Expr::Tuple(v) => crate::expand::numbers(&v, params).unwrap_or_default(),
                        _ => Vec::new(),
                    },
                    None => p,
                };
                let at = |k: usize| p.get(k).copied().unwrap_or(0.0);
                if !p.is_empty() && p.iter().all(|v| v.is_finite()) {
                    points.push([at(0), at(1), at(2)]);
                }
            }
            Some(None) => {}
            None if c.iter().all(|l| l.op != Op::Eq) => regions.push(c),
            None => curves.push(c),
        }
    }
    let bits = |p: &[f64; 3]| p.map(f64::to_bits);
    points.sort_by_key(bits);
    points.dedup_by_key(|p| bits(p));
    let mut plots = Vec::new();
    // 領域は 1 つの所属の式で（重なりの中に縁の線を出さない）。3D 表示の平面の集合は像集合の道なので、上限の数ずつ
    let direct = image.is_none() && (point.is_none() || names.len() == 3 || (flat_view() && !space.complex_coords));
    if direct && !regions.is_empty() {
        let put = |e: &Expr| {
            e.substitute(&|v: &str| match names.iter().position(|n| n == v) {
                Some(i) => Some(Expr::Var(shown[i].clone())),
                None if point.is_some() && names.len() == 2 => coord_index(v).filter(|_| v != shown[0] && v != shown[1]).map(|_| Expr::Num(0.0)),
                None => None,
            })
        };
        let regions = regions.iter().map(|c| c.iter().map(|l| Lit { l: put(&l.l), op: l.op, r: put(&l.r) }).collect()).collect();
        plots.push(compile_clauses(regions, params, space)?);
    } else {
        curves.extend(regions);
    }
    if point.is_none() && !curves.is_empty() {
        plots.push(compile_clauses(curves, params, space)?);
    } else {
        for c in curves.chunks(MAX_CLAUSES) {
            plots.push(compile_formula(&set_of(crate::logic::clauses_formula(c)), params, space)?);
        }
    }
    Ok(Some(gather(points, plots)))
}

/// 台が有限集合の集合の定義（[`crate::relation::finite::members`]）なら、関係に入る点（文書 13 の FN0）。
/// 2 つ組は平面の点 (a, b)、3 つ組は空間の点。境目で決まらなかった点は描かず、数を説明に出す
fn finite_members(formula: &crate::parser::Formula, params: &Params) -> Option<Plot> {
    use crate::parser::{Formula, SetE};
    let Formula::Set(SetE::Builder { point, cond }) = formula else { return None };
    let m = crate::relation::finite::members(point, cond, params)?;
    let (inside, edges, n) = (m.inside, m.edges, m.total);
    let points: Vec<[f64; 3]> = inside.iter().map(|p| [p[0], p[1], p.get(2).copied().unwrap_or(0.0)]).collect();
    let mut kind = if m.checked < n {
        // 時間の上限で止めた（止まらない守り。#287 の申し送り）: 調べた所までを描き、そう書く
        let secs = crate::relation::finite::MEMBERS_BUDGET_MS / 1000.0;
        format!("有限集合の点 {} 個（すべての点 {n} 個のうち、{secs} 秒で調べた {} 個まで。残りは描いていない）", points.len(), m.checked)
    } else {
        format!("有限集合の点 {} 個（すべての点 {n} 個を調べた）", points.len())
    };
    if edges > 0 {
        kind.push_str(&format!("。境目で決められない点 {edges} 個は描いていない"));
    }
    crate::expand::set_kind(kind);
    Some(Plot::Points { points, line: false, sequence: None })
}

/// 閉包 `@cl(S)`（`\overline{S}`）の中身 S が像集合（名前でもよい）なら、その閉包の行（文書 11 の PT3）。当てはまらなければ None
fn image_closure(formula: &crate::parser::Formula, params: &Params, space: &Space) -> Result<Option<Plot>, String> {
    use crate::parser::{Formula, SetE};
    let Formula::Set(SetE::Closure(inner)) = formula else { return Ok(None) };
    let mut set = (**inner).clone();
    // 名前は定義を開く（循環しないよう、数回まで）
    for _ in 0..8 {
        match &set {
            SetE::Named(name) => match crate::expand::set_def(name) {
                Some(s) => set = s,
                None => return Ok(None),
            },
            _ => break,
        }
    }
    let f = Formula::Set(set);
    let Some((point, cond)) = image_builder(&f, params) else { return Ok(None) };
    match crate::set_image::compile(point, cond, params, space)? {
        Plot::SetImage(image) => Ok(Some(Plot::SetImage(Box::new((*image).into_closure()?)))),
        _ => Ok(None),
    }
}

/// 2D 表示の、領域と、等式のあるかたまり（曲線・点）の和（文書 26 の SN8）。領域の塗りは領域のかたまりだけで作り（三角形は領域だけの行と同じ）、
/// 線と印は和の全体の所属の式で決める（`lib.rs` の 2D の不等式の腕）: 縁の開いた所に乗る点・曲線は、そこを閉じる。
/// 整数の点の列・面積のある等式は、線の候補（等式の零点の線）では描けないので、像集合の道で描いて重ねる。
/// 和でない・縦の座標を使うなど、当てはまらなければ None
fn region_union(clauses: &[Vec<crate::logic::Lit>], params: &Params, space: &Space) -> Result<Option<Plot>, String> {
    use crate::logic::{Lit, Op};
    use crate::parser::{Chain, Formula};
    let mixed = |cs: &[Vec<Lit>]| {
        let curves = cs.iter().filter(|c| c.iter().any(|l| l.op == Op::Eq)).count();
        curves > 0 && curves < cs.len()
    };
    if !flat_view() || space.complex_coords || clauses.len() < 2 || clauses.iter().flatten().all(|l| l.op != Op::Eq) {
        return Ok(None);
    }
    let shown: Vec<String> = space.shown().to_vec();
    let difference = |l: &Lit| Expr::Bin(BinOp::Sub, Box::new(l.l.clone()), Box::new(l.r.clone()));
    // (線と印で描くかたまり, 像集合の道で描くかたまり)
    let (mut plain, mut others) = (Vec::new(), Vec::new());
    'clause: for c in clauses {
        let (mut out, mut other) = (Vec::with_capacity(c.len()), false);
        for l in c {
            let l = Lit { l: crate::expand::expand(&l.l, params)?, op: l.op, r: crate::expand::expand(&l.r, params)? };
            let Ok(p) = shown_program(&difference(&l), params, space) else { return Ok(None) };
            if p.uses_var_index(2) {
                return Ok(None);
            }
            if l.op == Op::Eq {
                crate::expand::note_params(p.used_params());
                // 座標の無い等式（a = 1）は、成り立てば外し、成り立たなければかたまりごと外す
                if !p.uses_var_index(0) && !p.uses_var_index(1) {
                    if sample_values(&p, 1)[0] == 0.0 {
                        continue;
                    }
                    continue 'clause;
                }
                other |= is_integer_condition(&l) || p.has_complex_const() || sample_values(&p, 40).iter().filter(|v| **v == 0.0).count() > 2;
            }
            out.push(l);
        }
        if other { others.push(out) } else { plain.push(out) }
    }
    if others.is_empty() && !mixed(&plain) {
        // 座標の無い等式を外したら、領域だけになった
        let regions = !plain.is_empty() && plain.iter().flatten().all(|l| l.op != Op::Eq);
        return if regions { compile_clauses(plain, params, space).map(Some) } else { Ok(None) };
    }
    let regions: Vec<Vec<Lit>> = plain.iter().filter(|c| c.iter().all(|l| l.op != Op::Eq)).cloned().collect();
    // 像集合の道は座標を x, y と読むので、ほかの座標を表示しているときは使えない
    if regions.is_empty() || (!others.is_empty() && (shown[0] != coord_name(0) || shown[1] != coord_name(1))) {
        return Ok(None);
    }
    let region = compile_clauses(regions, params, space)?;
    if !matches!(&region, Plot::System { eqs, base: None, .. } if eqs.is_empty()) {
        return Ok(None);
    }
    let region = if mixed(&plain) {
        for p in plain.iter().flatten().filter_map(|l| shown_program(&difference(l), params, space).ok()) {
            crate::expand::note_params(p.used_params());
        }
        // 等式のかたまりを先に: 同じ縁を別の式で書いた線が重なるときは、先の原子の線が残る
        plain.sort_by_key(|c| c.iter().all(|l| l.op != Op::Eq));
        let mut region = with_scene(region, &plain, params, space, 2);
        if let Plot::System { local, .. } = &mut region {
            *local = None;
        }
        crate::expand::add_note("領域と、曲線・点の和");
        region
    } else {
        region
    };
    if others.is_empty() {
        return Ok(Some(region));
    }
    let formula = |l: &Lit| match l.op {
        Op::Ne => Formula::Ne(l.l.clone(), l.r.clone()),
        op => Formula::Chain(Chain {
            exprs: vec![l.l.clone(), l.r.clone()],
            rels: vec![match op {
                Op::Lt => Rel::Lt,
                Op::Le => Rel::Le,
                _ => Rel::Eq,
            }],
            pos: vec![0, 0],
        }),
    };
    let rest = Formula::Or(others.iter().map(|c| Formula::And(c.iter().map(formula).collect())).collect());
    let point = Expr::Tuple((0..2).map(|i| Expr::Var(coord_name(i))).collect());
    Ok(Some(Plot::Multi(vec![region, crate::set_image::compile(&point, &rest, params, space)?])))
}

/// 表示範囲の、格子の線に乗らない n × n 点での値（面積のある等式の見分け。[`region_union`]）
fn sample_values(p: &Program, n: usize) -> Vec<f64> {
    let b = crate::expand::view_box();
    let at = |a: usize, t: f64| {
        let (lo, hi) = (b[2 * a], b[2 * a + 1]);
        if lo.is_finite() && hi.is_finite() && hi > lo { lo + (hi - lo) * t } else { 20.0 * t - 10.0 }
    };
    let (mut xs, mut ys) = (Vec::with_capacity(n * n), Vec::with_capacity(n * n));
    for k in 0..n * n {
        // 直線の上に並ばないように、行・列ごとに少しずつずらす
        let (i, j) = ((k % n) as f64, (k / n) as f64);
        xs.push(at(0, (i + (0.618_033_988_7 * (j + 1.0)).fract()) / n as f64));
        ys.push(at(1, (j + (0.414_213_562_4 * (i + 1.0)).fract()) / n as f64));
    }
    let zs = vec![0.0; n * n];
    let mut out = vec![0.0; n * n];
    p.eval_batch_real(&[&xs, &ys, &zs], &mut out);
    out
}

/// 整数の条件 $u \in \mathbb Z$ を書き直した $\sin(\pi u) = 0$ か
fn is_integer_condition(l: &crate::logic::Lit) -> bool {
    crate::shadow::whole(&l.l, &l.r).is_some()
}

/// 選言標準形の条件（[`crate::logic::clauses`]。左辺・右辺は展開する前でもよい）を描く（[`compile_formula`] の後半）
fn compile_clauses(clauses: Vec<Vec<crate::logic::Lit>>, params: &Params, space: &Space) -> Result<Plot, String> {
    use crate::logic::{Lit, Op};
    use crate::parser::Chain;
    let shown: Vec<String> = space.shown().to_vec();
    // 2D 表示では、所属の式（≠ も原子にしたもの）から境目の線を作る（文書 11 の BD2）
    let flat = flat_view() && !space.complex_coords;
    // 3D 表示の不等式と ≠ だけの 1 つのかたまり（z ≠ 0・x ≠ 0 かつ球）では、≠ も塗りに入れる（0 < |左 − 右|）。抜いた面（z = 0・球の中の
    // x = 0 の円板）を、z² > 0・x² > 0 と同じく V から抜いた面として描く（文書 11 の BD4 にそろえる。#270。2026-12-10・12-11 に利用者が決めた）
    if let Some(plot) = region_union(&clauses, params, space)? {
        return Ok(plot);
    }
    let solid_ne = !flat && !space.complex_coords && clauses.len() == 1 && clauses[0].iter().all(|l| l.op != Op::Eq);
    // 原子の式を展開する（関数・Σ など）
    let mut expanded: Vec<Vec<Lit>> = Vec::with_capacity(clauses.len());
    let mut whole: Vec<Vec<Lit>> = Vec::with_capacity(clauses.len());
    for c in clauses {
        let mut out = Vec::new();
        let mut all = Vec::new();
        for l in c {
            if l.op == Op::Ne {
                if flat {
                    all.push(Lit { l: crate::expand::expand(&l.l, params)?, op: l.op, r: crate::expand::expand(&l.r, params)? });
                }
                if solid_ne {
                    let lit = Lit { l: crate::expand::expand(&l.l, params)?, op: l.op, r: crate::expand::expand(&l.r, params)? };
                    let h = Expr::Bin(BinOp::Sub, Box::new(lit.l.clone()), Box::new(lit.r.clone()));
                    // 座標を使う ≠ だけ（パラメータだけの a ≠ 0 は形を変えない）
                    if shown_program(&h, params, space).is_ok_and(|p| (0..3).any(|k| p.uses_var_index(k))) {
                        all.push(lit);
                        continue;
                    }
                }
                // ≠ は面積・長さの無い所を除くだけなので、形は変えずに、除いた所を白丸・点線で示す（lib.rs の mark_excluded）
                let h = Expr::Bin(BinOp::Sub, Box::new(crate::expand::expand(&l.l, params)?), Box::new(crate::expand::expand(&l.r, params)?));
                // 2D の切り口の位置 c: 除いた所も、式と同じく元の座標をずらす（切り口の点は縦 = 0 の平面で調べる。文書 10 の SL1）
                let h = if space.flat_slice && space.flat_pos != 0.0 {
                    let shift = space.flat_shift();
                    h.substitute(&|v: &str| {
                        let s = coord_index(v).and_then(|k| shift.get(k).copied()).filter(|&s| s != 0.0)?;
                        Some(Expr::Bin(BinOp::Add, Box::new(Expr::Var(v.to_string())), Box::new(Expr::Num(s))))
                    })
                } else {
                    h
                };
                let rotated = match space.rotation_matrix() {
                    Some(m) => rotate_coords(&h, &m, space),
                    None => h.clone(),
                };
                let refs: [&str; 3] = [&shown[0], &shown[1], &shown[2]];
                match Program::compile_with(&rotated, &refs, &space.with_hidden(params)) {
                    Ok(p) if p.vars().len() == 3 => crate::expand::add_excluded(h, p),
                    _ if flat => {}
                    _ => crate::expand::add_note("≠ は描き方が変わらないので無視"),
                }
                continue;
            }
            let lit = Lit { l: crate::expand::expand(&l.l, params)?, op: l.op, r: crate::expand::expand(&l.r, params)? };
            all.push(lit.clone());
            out.push(lit);
        }
        expanded.push(out);
        whole.push(all);
    }
    if expanded.is_empty() {
        crate::expand::add_note("空集合");
        return Ok(Plot::Multi(Vec::new()));
    }
    let chain_of = |l: &Lit| Chain {
        exprs: vec![l.l.clone(), l.r.clone()],
        rels: vec![match l.op {
            Op::Lt => Rel::Lt,
            Op::Le => Rel::Le,
            _ => Rel::Eq,
        }],
        pos: vec![0, 0],
    };
    // 全体（条件の無いかたまり）は、表示範囲の箱全体の領域。座標を使わない条件は連立の道が受け付けないので、
    // 形の上だけ座標を含めた x − x − 1（どこでも −1）にする
    let x = Expr::Var(shown[0].clone());
    let minus_one = Expr::Bin(BinOp::Sub, Box::new(Expr::Bin(BinOp::Sub, Box::new(x.clone()), Box::new(x))), Box::new(Expr::Num(1.0)));
    let everything = || Chain { exprs: vec![minus_one.clone(), Expr::Num(0.0)], rels: vec![Rel::Le], pos: vec![0, 0] };
    if expanded.len() == 1 {
        let c = &expanded[0];
        // 2D 表示では、≠ も塗りに入れる（0 < |左 − 右|。面積のある所を除く ≠ も正しく抜ける）。
        // 塗りの値が飛ぶ所を詰めるのは 1 本目の不等式だけ（mesh::Field::cap_jumps）なので、≠ を先に置く
        // 等式のある条件（曲線の白丸）・縦の座標を使う条件（3D の図形を平らにする道）は今までどおり
        let planar = flat && whole[0].iter().all(|l| l.op != Op::Eq && !uses_vertical(&l.l, params, space) && !uses_vertical(&l.r, params, space));
        let mut chains: Vec<Chain> = whole[0]
            .iter()
            .filter(|l| (planar || solid_ne) && l.op == Op::Ne)
            .map(|l| {
                let h = Expr::Bin(BinOp::Sub, Box::new(l.l.clone()), Box::new(l.r.clone()));
                Chain { exprs: vec![Expr::Num(0.0), Expr::Call(crate::functions::Func::Abs, vec![h])], rels: vec![Rel::Lt], pos: vec![0, 0] }
            })
            .collect();
        chains.extend(c.iter().map(chain_of));
        if chains.is_empty() {
            chains.push(everything());
        }
        let Some(plot) = unless_contradictory(compile_chains(chains, params, space))? else {
            crate::expand::add_note("空集合");
            return Ok(Plot::Multi(Vec::new()));
        };
        // 3D 表示の不等式だけの条件も、所属の式で面の型を決める（文書 11 の BD4。座標を使う ≠ は `solid_ne` で塗りにも `whole` にも入れた）
        let solid = !flat && !space.complex_coords && whole[0].iter().all(|l| l.op != Op::Eq);
        return Ok(if planar {
            with_scene(plot, &whole, params, space, 2)
        } else if solid {
            with_scene(plot, &whole, params, space, 3)
        } else {
            plot
        });
    }
    let (regions, surfaces): (Vec<&Vec<Lit>>, Vec<&Vec<Lit>>) = expanded.iter().partition(|c| c.iter().all(|l| l.op != Op::Eq));
    let mut plots = Vec::new();
    if !regions.is_empty() {
        // 値の無い所（√x の x < 0 など）は外（min・max でまとめる前に。文書 22 の D11）
        let sub = |l: &Lit| crate::diff::nan_outside(Expr::Bin(BinOp::Sub, Box::new(l.l.clone()), Box::new(l.r.clone())), true);
        let fold = |es: Vec<Expr>, f: crate::functions::Func| es.into_iter().reduce(|a, b| Expr::Call(f, vec![a, b]));
        let parts: Vec<Expr> = regions
            .iter()
            .map(|c| fold(c.iter().map(sub).collect(), crate::functions::Func::Max).unwrap_or(minus_one.clone()))
            .collect();
        let strict = regions.iter().all(|c| !c.is_empty() && c.iter().all(|l| l.op == Op::Lt));
        let g = fold(parts, crate::functions::Func::Min).unwrap_or(minus_one.clone());
        let chain = Chain { exprs: vec![g, Expr::Num(0.0)], rels: vec![if strict { Rel::Lt } else { Rel::Le }], pos: vec![0, 0] };
        let plot = compile_chains(vec![chain], params, space)?;
        // 線は、まとめた 1 本の不等式でなく所属の式から作る（かたまりの継ぎ目の偽の線・混ざった不等号。文書 11 の BD2）
        // 3D 表示でも、かたまりの継ぎ目の面を型で捨てる（BD4）
        plots.push(if surfaces.is_empty() && !space.complex_coords {
            with_scene(plot, &whole, params, space, if flat { 2 } else { 3 })
        } else {
            plot
        });
    }
    for c in surfaces {
        // 矛盾する枝 {(0, 0)} ∩ {(0, 1)} には、点が無い
        if let Some(plot) = unless_contradictory(compile_chains(c.iter().map(chain_of).collect(), params, space))? {
            plots.push(plot);
        }
    }
    if plots.is_empty() {
        crate::expand::add_note("空集合");
    }
    Ok(if plots.len() == 1 { plots.pop().unwrap_or(Plot::Multi(Vec::new())) } else { Plot::Multi(plots) })
}

/// 論理・集合の記号の無い、閉包・内部・外部の行（`@cl(A)`・`@interior(A)`・`@ext(A)`、底が集合の `conj(A)`・`A^(°)`。
/// 左辺が名前の定義の行 `B = conj(A)` も）。当てはまらなければ None（`conj(z)`・`30^(°)` は今までどおり共役・度）
fn topology_line(source: &str, params: &Params, space: &Space) -> Result<Option<Plot>, String> {
    if !["@cl", "@interior", "@ext", "@rel", "conj", "°"].iter().any(|k| source.contains(k)) {
        return Ok(None);
    }
    let names = crate::expand::names();
    let lookup = crate::expand::set_def;
    let read = |src: &str| crate::parser::parse_formula(src, &names).ok().filter(|f| crate::logic::topology_on_sets(f, &lookup));
    let explicit = ["@cl", "@interior", "@ext", "@rel"].iter().any(|k| source.contains(k));
    if let Some((lhs, rhs)) = source.split_once('=') {
        let name = lhs.trim().trim_start_matches('{').trim_end_matches('}');
        if crate::expand::definable(name) && !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_') {
            if let Some(f) = read(rhs) {
                if !params.contains_key(name) {
                    crate::expand::mark_def_line(name, None);
                }
                return compile_formula(&f, params, space).map(Some);
            }
        }
        return Ok(None);
    }
    match read(source) {
        Some(f) => compile_formula(&f, params, space).map(Some),
        // @cl(x) のように中身が集合でない: 誤りを出す
        None if explicit => match crate::parser::parse_formula(source, &names) {
            Ok(f) => compile_formula(&f, params, space).map(Some),
            Err(_) => Ok(None),
        },
        None => Ok(None),
    }
}

type TopoTree = crate::logic::Topo<Vec<Vec<crate::logic::Lit>>>;

/// どの「かつ」にも、座標の入った面積の無い等式があって、内部が空と言えるか（文書 26 の D6）。閉包・内部を取っても、和・共通部分でも同じ
fn has_no_interior(t: &TopoTree, params: &Params, space: &Space) -> bool {
    use crate::logic::{Op, Topo, TopoOp};
    let thin = |l: &crate::logic::Lit| {
        let g = Expr::Bin(BinOp::Sub, Box::new(l.l.clone()), Box::new(l.r.clone()));
        l.op == Op::Eq
            && shown_program(&g, params, space).is_ok_and(|p| (0..3).any(|k| p.uses_var_index(k)) && sample_values(&p, 40).iter().filter(|v| **v == 0.0).count() <= 2)
    };
    match t {
        Topo::Leaf(cs) => cs.iter().all(|c| c.iter().any(thin)),
        Topo::And(v) => v.iter().any(|a| has_no_interior(a, params, space)),
        Topo::Or(v) => v.iter().all(|a| has_no_interior(a, params, space)),
        Topo::Op(TopoOp::Closure | TopoOp::Interior, a) => has_no_interior(a, params, space),
        Topo::Op(..) | Topo::Not(_) => false,
    }
}

/// 木の中の、面積の無い集合の内部を空集合にする（曲線の中だけで考えた内部 = 端を除いた曲線にしない）
fn drop_thin_interiors(t: TopoTree, params: &Params, space: &Space) -> TopoTree {
    use crate::logic::{Topo, TopoOp};
    let go = |a: TopoTree| drop_thin_interiors(a, params, space);
    match t {
        Topo::Op(TopoOp::Interior, a) if has_no_interior(&a, params, space) => Topo::Leaf(Vec::new()),
        Topo::Op(op, a) => Topo::Op(op, Box::new(go(*a))),
        Topo::Not(a) => Topo::Not(Box::new(go(*a))),
        Topo::And(v) => Topo::And(v.into_iter().map(go).collect()),
        Topo::Or(v) => Topo::Or(v.into_iter().map(go).collect()),
        t => t,
    }
}

/// ∂・閉包・内部・外部を含む集合を描く（文書 11 の BD3）。塗りは、∂ を空・閉包と内部を中身・外部を補集合にした式
/// （[`crate::boundary::SetScene::fill_clauses`]）を今までの道で描き、線と印は位相の演算の木の所属の式（`scene`）で決める
fn topology_formula(formula: &crate::parser::Formula, params: &Params, space: &Space) -> Result<Plot, String> {
    use crate::logic::{Lit, Op};
    use crate::parser::Chain;
    let lookup = crate::expand::set_def;
    let shown: Vec<String> = space.shown().to_vec();
    // 3D 表示（文書 11 の BD4）: 座標は 3 つ。面は型で決める（lib.rs の `FaceTyping`）
    let flat = flat_view();
    let dims = if flat { 2 } else { 3 };
    if space.complex_coords {
        return Err("∂・閉包・内部・外部は、複素数の座標では描けません".into());
    }
    let tree = crate::logic::topology(formula, &shown[..dims], &lookup)?;
    // 葉ごとに選言標準形にして、原子の式を展開する
    let tree = tree.try_map(&mut |leaf: &crate::parser::Formula| {
        let clauses = crate::logic::clauses(leaf, &shown, &lookup)?;
        clauses
            .into_iter()
            .map(|c| {
                c.into_iter()
                    .map(|l| Ok(Lit { l: crate::expand::expand(&l.l, params)?, op: l.op, r: crate::expand::expand(&l.r, params)? }))
                    .collect::<Result<Vec<_>, String>>()
            })
            .collect::<Result<Vec<_>, String>>()
    })?;
    // 面積の無い集合の内部は空（文書 26 の D6）
    let whole = matches!(&tree, crate::logic::Topo::Op(crate::logic::TopoOp::Interior, a) if has_no_interior(a, params, space));
    let tree = drop_thin_interiors(tree, params, space);
    if whole {
        crate::expand::add_note(if flat { "平面の中で、内部は空" } else { "空間の中で、内部は空" });
    }
    let scene = crate::boundary::SetScene::from_topo(&tree, dims, &|e: &Expr| shown_program(e, params, space))?;
    if !flat && !scene.relative.is_empty() && matches!(scene.root, crate::boundary::Node::Boundary(_)) {
        return Err("曲面の縁 ∂S は、今は 3D 表示で描けません（積分の範囲には使えます）".into());
    }
    // 塗る所の式（原子の式 g に戻す。向きが逆の条件は −g）
    let fill: Vec<Vec<Lit>> = scene
        .fill_clauses()?
        .iter()
        .map(|c| {
            c.iter()
                .map(|l| {
                    let g = scene.atoms[l.atom].expr.clone().unwrap_or(Expr::Num(0.0));
                    let g = if l.flip { Expr::Neg(Box::new(g)) } else { g };
                    Lit { l: g, op: l.rel, r: Expr::Num(0.0) }
                })
                .collect()
        })
        .collect();
    let mut plot = if fill.is_empty() {
        // 塗らない（∂A）: 線と印だけの領域。どこでも成り立たない不等式 0 < x − x − 1
        let x = Expr::Var(shown[0].clone());
        let minus_one = Expr::Bin(BinOp::Sub, Box::new(Expr::Bin(BinOp::Sub, Box::new(x.clone()), Box::new(x))), Box::new(Expr::Num(1.0)));
        compile_chains(vec![Chain { exprs: vec![Expr::Num(0.0), minus_one], rels: vec![Rel::Lt], pos: vec![0, 0] }], params, space)?
    } else {
        compile_clauses(fill.clone(), params, space)?
    };
    // 塗りの領域の行に、木の所属の式を持たせる（等式のある塗り = 曲線の閉包などは、今までどおり曲線として描く）
    let mut placed = false;
    let mut put = |p: &mut Plot| {
        if let Plot::System { eqs, scene: slot, local, .. } = p {
            if eqs.is_empty() && !placed {
                *slot = Some(Box::new(scene.clone()));
                placed = true;
                // 回す前の形（`local`）は不等式の「かつ」だけで作るので、木の面（∂V の薄い部分）が描けない。回転のたびに作り直す
                *local = None;
            }
        }
    };
    match &mut plot {
        Plot::Multi(parts) => parts.iter_mut().for_each(&mut put),
        p => put(p),
    }
    if !placed && fill.iter().all(|c| c.iter().all(|l| l.op != Op::Eq)) {
        crate::expand::add_note("境界の線の種類を決められません");
    }
    Ok(plot)
}

/// 解析・展開した式（[`compile_with`]）をコンパイルする
/// 2D の切り口で、関係だけの行（媒介変数表示などでない）が縦の座標を使うとき、縦の座標に 0 を入れた行。
/// 数だけになった行は、成り立てば除き、成り立たなければ空（x < x）。全部が除かれたら平面全体（x² + 1 > 0）。
/// 数だけになる行が無い・当てはまらなければ None
fn slice_into_plane(chains: &[crate::parser::Chain], params: &Params, space: &Space) -> Option<Vec<crate::parser::Chain>> {
    use crate::parser::Chain;
    if !space.flat_slice || space.dims != 3 || space.rotation_matrix().is_some() || !space.ranged().is_empty() {
        return None;
    }
    let shown = space.shown();
    let vertical = &shown[2];
    let relation_only = chains.iter().all(|c| c.exprs.len() >= 2 && !c.rels.is_empty() && c.exprs.iter().all(|e| !matches!(e, Expr::Tuple(_) | Expr::List(..))));
    if !relation_only || !chains.iter().any(|c| c.exprs.iter().any(|e| e.uses_var(vertical))) {
        return None;
    }
    let consts = space.with_hidden(params);
    let value = |e: &Expr| Program::compile_with(e, &[], &consts).ok().map(|p| {
        let mut out = [C::new(0.0, 0.0)];
        p.eval_batch(&[], &mut out);
        crate::eval::as_real(out[0])
    });
    let x = Expr::Var(shown[0].clone());
    // 空は x < x、平面全体は x² + 1 > 0（x ≤ x は値がどこでも 0 で、領域の境目が無く描かれない）
    let all = |rel: Rel| match rel {
        Rel::Lt => Chain { exprs: vec![x.clone(), x.clone()], rels: vec![Rel::Lt], pos: vec![0; 2] },
        _ => Chain { exprs: vec![Expr::Bin(BinOp::Add, Box::new(Expr::Bin(BinOp::Pow, Box::new(x.clone()), Box::new(Expr::Num(2.0)))), Box::new(Expr::Num(1.0))), Expr::Num(0.0)], rels: vec![Rel::Gt], pos: vec![0; 2] },
    };
    let mut out = Vec::new();
    let mut constant = false;
    for c in chains {
        let exprs: Vec<Expr> = c.exprs.iter().map(|e| e.substitute(&|v: &str| (v == vertical).then_some(Expr::Num(0.0)))).collect();
        let values: Option<Vec<f64>> = exprs.iter().map(value).collect();
        match values {
            Some(vs) => {
                constant = true;
                // 数にしたとき使ったパラメータ（√(4 − a²) など）は、行の式から消えるので使ったものに数える
                // （数えないと、画面は a が動いても、この行の値と図を計算し直さない）
                crate::expand::note_names(&exprs);
                let holds = c.rels.iter().enumerate().all(|(k, r)| {
                    let (a, b) = (vs[k], vs[k + 1]);
                    let close = (a - b).abs() <= 1e-12 * a.abs().max(b.abs()).max(1.0);
                    match r {
                        Rel::Eq => close,
                        Rel::Lt => a < b,
                        Rel::Le => a <= b || close,
                        Rel::Gt => a > b,
                        Rel::Ge => a >= b || close,
                    }
                });
                if !holds {
                    return Some(vec![all(Rel::Lt)]);
                }
            }
            None => out.push(Chain { exprs, rels: c.rels.clone(), pos: c.pos.clone() }),
        }
    }
    // 数だけになる行（切り口の平面と重なる・交わらない行）が無ければ、今までの道（3D の形の切り口。z ≠ 0 の白丸なども、そのまま）
    if !constant {
        return None;
    }
    if out.is_empty() {
        out.push(all(Rel::Le));
    }
    Some(out)
}

pub(crate) fn compile_chains(mut chains: Vec<crate::parser::Chain>, params: &Params, space: &Space) -> Result<Plot, String> {
    // 座標系の座標面で切る（文書 10 の SL12）: 元の座標に座標系の写像を代入した式を、平面の上で描く
    if let Some(map) = space.surface.clone().filter(|m| space.flat_slice || m.volume) {
        return compile_on_surface(chains, params, space, &map);
    }
    for chain in &mut chains {
        for e in &mut chain.exprs {
            *e = rename_coords(e, space);
        }
    }
    if space.complex_coords {
        for chain in &mut chains {
            for e in &mut chain.exprs {
                *e = complexify_coords(e, space)?;
            }
        }
    }
    // 略記 −1 ≤ x, y, z ≤ 1（x・y・z がどれも −1 以上 1 以下）・x, y ≥ 0・0 ≤ x, y, z・|x|, |y| ≤ 1 を、式ごとの行に分ける
    chains = crate::parser::expand_shared_bounds_in_row(chains);
    // ベクトル = ベクトルは、成分ごとの等式の連立（(x, y, z) = (1, 2, 3) は x = 1, y = 2, z = 3）。計画 M6
    let one_vector_equation = crate::claim::vectors::is_equation(&chains, VECTOR_ROW.with(|f| f.get()));
    chains = split_vector_relations(chains)?;
    // どの点でも等しい・どの点でも等しくないベクトルの等式（grad f = (2xy, x², 0)・rot(grad f) = 0）は、図ではなく真偽
    if one_vector_equation {
        match crate::claim::vectors::settle(chains, params, space) {
            Ok(rest) => chains = rest,
            Err(text) => {
                crate::expand::set_kind(text);
                return Ok(Plot::Multi(Vec::new()));
            }
        }
    }
    // (x, y) = (cos t, sin t)・x = cos t, y = sin t は、媒介変数表示の組と同じ図
    if let Some(shape) = parametric_equations(&chains, params, space) {
        chains = vec![shape];
    }
    // 2D の切り口の位置 c（文書 10 の SL1）: 関係の行は、元の座標をずらしてから、今の「縦 = 0」の道を通す
    if space.flat_slice && space.flat_pos != 0.0 {
        if let Some(shifted) = shift_chains(&chains, params, space) {
            return compile_shifted(chains, shifted, params, space);
        }
    }
    compile_prepared(chains, params, space)
}

/// 座標面の断面（文書 10 の SL12）で描いた行の記録（[`take_surface`]）
#[derive(Debug, Default)]
pub struct SurfaceDone {
    /// 座標面の上の式にした回数（0 なら、描かない種類の行だけだった）
    pub count: u32,
    /// 代入する前の式の、画素ごとの描き方の式（1 回だけ代入したとき・GPU に移せる式のときだけ）
    pub gpu: Option<SurfaceGpu>,
    /// 3 変数の関数の、代入する前の式（色の範囲を、直交座標の設定の箱で決める。文書 10 の 6 章 22）
    pub range: Option<Program>,
    /// 描かない理由（ほかの座標系の式など。None なら種類から決める）
    pub skipped: Option<String>,
}

thread_local! {
    static SURFACE_DONE: std::cell::RefCell<SurfaceDone> = std::cell::RefCell::new(SurfaceDone::default());
}

/// 座標面の断面で描いた行の記録を取り出す（`lib.rs` の [`crate::plot`]）。2 回以上代入したとき（± の 2 つの式など）は、
/// 画素ごとの描き方の式を使わない（どれの式か分からない）
pub fn take_surface() -> SurfaceDone {
    SURFACE_DONE.with(|d| {
        let mut d = std::mem::take(&mut *d.borrow_mut());
        if d.count != 1 {
            d.gpu = None;
        }
        d
    })
}

/// 座標系の座標面（[`SurfaceMap`]）を作る。`map` は座標系の写像の組 `(X, Y, Z)`（座標の名前 `names` の式。名前が空なら x, y, z）、
/// `order` は画面の横・奥・縦に置く座標の番号（縦が固定した座標）
pub fn compile_surface_map(map: &str, names: &str, order: &[u32], params: &Params) -> Result<SurfaceMap, String> {
    let order: [usize; 3] = match order {
        [a, b, c] => [*a as usize, *b as usize, *c as usize],
        _ => return Err("内部エラー: 座標面の座標の並びは 3 つにしてください".into()),
    };
    let mut seen = order;
    seen.sort_unstable();
    if seen != [0, 1, 2] {
        return Err("内部エラー: 座標面の座標の並びが 0, 1, 2 の並べ替えになっていません".into());
    }
    let list: Vec<String> = names.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
    let names: [String; 3] = if list.is_empty() {
        ["x".into(), "y".into(), "z".into()]
    } else {
        list.try_into().map_err(|_| "内部エラー: 座標面の座標の名前は 3 つにしてください".to_string())?
    };
    let msg = "座標面で切る座標系の式は、座標の式を 3 つ書いてください";
    let Expr::Tuple(items) = parse_at(map, 0, params)? else { return Err(msg.into()) };
    let [a, b, c]: [Expr; 3] = items.try_into().map_err(|_| msg.to_string())?;
    let xyz = ["x", "y", "z"];
    // 座標 k の名前を、画面の位置（order[j] = k の j）の名前 x, y, z にする（同時に置き換える）
    let slot = |v: &str| names.iter().position(|n| n == v).map(|k| Expr::Var(xyz[order.iter().position(|&o| o == k).unwrap_or(k)].into()));
    let exprs = [a, b, c].map(|e| e.substitute(&slot));
    for e in &exprs {
        if matches!(e, Expr::Tuple(_) | Expr::List(..)) {
            return Err(msg.into());
        }
        let mut vars = Vec::new();
        e.collect_vars(&mut vars);
        if let Some(v) = vars.iter().find(|v| !xyz.contains(&v.as_str()) && !params.contains_key(v.as_str())) {
            return Err(format!("座標系の式の {v} が決まっていません（座標の名前は {}）", names.join(", ")));
        }
    }
    Ok(SurfaceMap { exprs, names, order, volume: false })
}

/// 座標面の断面を描く平面の空間（文書 10 の SL12）: 横・奥・縦 = 画面の位置に置いた座標系の座標の値（縦 = 位置 c）。
/// 回転・表示していない座標は、代入する式の側に入れてあるので、ここでは 3 次元・回転なし
pub fn surface_plane(space: &Space) -> Space {
    let mut flat = Space::basic(3, [0, 1, 2], vec![0.0; 3]);
    flat.flat_slice = true;
    flat.flat_pos = space.flat_pos;
    flat.complex_params = space.complex_params.clone();
    flat.complex_height = space.complex_height;
    flat
}

/// 式の中に組・行列があるか（媒介変数表示・点・ベクトル場・行列の行）
fn has_shape(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        if matches!(x, Expr::Tuple(_) | Expr::Matrix { .. }) {
            found.set(true);
        }
        None
    });
    found.get()
}

/// 座標系の座標面で切る（文書 10 の SL12）。関係の行と 3 変数の関数は、元の座標 p_k を b_k + Σ_a A_ka T_a(q) に同時に置き換えた式
/// （A, b は [`Space::gpu_affine`]。回転・表示していない座標の断面の値を含む。q は画面の横・奥・縦に置いた座標系の座標の値）にして、
/// 平面「縦 = c」の上の 2D の図形として描く。同じ座標系の式（座標の名前を使う式）は、代入せずに名前を画面の位置の名前にするだけ。
/// 描かない種類の行（媒介変数表示・点・ベクトル場・行列・座標を使わない行・複素平面の図形・ほかの座標系の式）は、
/// 回数を数えずに今までの道で読む（`lib.rs` が図形を捨てて、説明に「描きません」を出す）
fn compile_on_surface(chains: Vec<crate::parser::Chain>, params: &Params, space: &Space, map: &SurfaceMap) -> Result<Plot, String> {
    use crate::parser::Chain;
    let mut plain = space.clone();
    plain.surface = None;
    // 断面の積分（SL13）では、縦も変数のまま（横・奥・縦 = 座標系の座標の値）。描くときは平面「縦 = c」
    let flat = if map.volume {
        let mut v = Space::basic(3, [0, 1, 2], vec![0.0; 3]);
        v.complex_params = space.complex_params.clone();
        v.complex_height = space.complex_height;
        v
    } else {
        surface_plane(space)
    };
    let xyz = ["x", "y", "z"];
    let slot = |k: usize| Expr::Var(xyz[map.order.iter().position(|&o| o == k).unwrap_or(k)].to_string());
    let bump = |gpu: Option<SurfaceGpu>, range: Option<Program>| {
        SURFACE_DONE.with(|d| {
            let mut d = d.borrow_mut();
            d.count += 1;
            d.gpu = gpu;
            d.range = range;
        })
    };
    let skip = |why: Option<&str>| {
        if let Some(w) = why {
            SURFACE_DONE.with(|d| d.borrow_mut().skipped = Some(w.to_string()));
        }
    };
    // 座標系の名前を使う式
    if let Some(names) = &space.coord_names {
        if *names != map.names {
            skip(Some("ほかの座標系の式"));
            return Ok(Plot::Multi(Vec::new()));
        }
        // 座標の名前と、表示中の座標の名前（座標系の式では、x, y, z と書いても 1・2・3 番目の座標）を、画面の位置の名前にする
        let shown = space.shown();
        let mut cs = chains;
        for c in &mut cs {
            for e in &mut c.exprs {
                *e = e.substitute(&|v: &str| names.iter().position(|n| n == v).or_else(|| shown.iter().position(|n| n == v)).map(slot));
            }
        }
        if cs.iter().any(|c| c.exprs.iter().any(has_shape)) {
            return compile_prepared(cs, params, &flat).or_else(|_| Ok(Plot::Multi(Vec::new())));
        }
        bump(None, None);
        return compile_chains(cs, params, &flat);
    }
    let coord_used = |e: &Expr| {
        let mut v = Vec::new();
        e.collect_vars(&mut v);
        v.iter().any(|n| coord_index(n).is_some())
    };
    let lone = |c: &Chain| c.rels.is_empty() && c.exprs.len() == 1;
    let chains = split_vector_relations(crate::parser::expand_shared_bounds_in_row(chains))?;
    let drawn_kind = !chains.iter().any(|c| c.exprs.iter().any(has_shape))
        && chains.iter().any(|c| c.exprs.iter().any(coord_used))
        && !chains.iter().any(|c| lone(c) && !matches!(complex_plane(&c.exprs[0], params, &plain), Ok(None)));
    if !drawn_kind {
        return compile_prepared(chains, params, &plain).or_else(|_| Ok(Plot::Multi(Vec::new())));
    }
    if space.complex_coords {
        return Err("座標面の断面では、座標を複素数にする設定は使えません".into());
    }
    for c in &chains {
        for e in &c.exprs {
            check_dims(e, space)?;
        }
    }
    if let Some((n, _, _)) = space.ranged().into_iter().find(|(n, _, _)| chains.iter().any(|c| c.exprs.iter().any(|e| e.uses_var(n)))) {
        return Err(format!("座標面の断面では、範囲で重ねる {n} は使えません（次元の設定で固定にしてください）"));
    }
    // p_k = b_k + Σ_a A_ka T_a（係数 0 の項は入れない）
    let aff = space.gpu_affine();
    let p_of: Vec<Expr> = (0..space.dims)
        .map(|k| {
            let row = &aff[4 * k..4 * k + 4];
            let mut terms: Vec<Expr> = Vec::new();
            for (a, t) in map.exprs.iter().enumerate() {
                let c = row[a];
                if c == 1.0 {
                    terms.push(t.clone());
                } else if c != 0.0 {
                    terms.push(Expr::Bin(BinOp::Mul, Box::new(Expr::Num(c)), Box::new(t.clone())));
                }
            }
            if row[3] != 0.0 || terms.is_empty() {
                terms.push(Expr::Num(row[3]));
            }
            terms.into_iter().reduce(|a, t| Expr::Bin(BinOp::Add, Box::new(a), Box::new(t))).unwrap_or(Expr::Num(0.0))
        })
        .collect();
    let compose = |e: &Expr| e.substitute(&|v: &str| coord_index(v).filter(|&k| k < space.dims).map(|k| p_of[k].clone()));
    // 3 変数の関数: 座標面の上の値を塗る（色の範囲は代入する前の式で決める）
    if let [c] = chains.as_slice() {
        if lone(c) && scalar_row(c, space) {
            let e = c.exprs[0].clone();
            let range = match scalar(e.clone(), params, space)? {
                Plot::Scalar { prog, .. } => Some(prog),
                _ => None,
            };
            let gpu = surface_gpu(&[(true, false, e.clone())], true, map, params, space);
            let plot = scalar(compose(&e), params, &flat)?;
            bump(gpu, range);
            return Ok(plot);
        }
    }
    // = の無い式は「縦の座標 = 式」（今までの読み方。縦の座標は直交座標の縦）
    let shown = space.shown();
    let mut rows = Vec::with_capacity(chains.len());
    for c in chains {
        if lone(&c) {
            let e = &c.exprs[0];
            if e.uses_var(&shown[2]) {
                return Err(format!("{} を含む式は「… = 0」のように = を付けてください（陰関数になります）", shown[2]));
            }
            let at = c.pos.first().copied().unwrap_or(0);
            rows.push(Chain { exprs: vec![Expr::Var(shown[2].clone()), e.clone()], rels: vec![Rel::Eq], pos: vec![at; 2] });
        } else {
            rows.push(c);
        }
    }
    // 画素ごとの描き方の式（代入する前の式。隣どうしの関係ごと。リストを含む行は使わない）
    let gpu = if rows.iter().any(|c| c.exprs.iter().any(|e| first_list(e).is_some())) {
        None
    } else {
        let mut sides = Vec::new();
        for c in &rows {
            for (k, rel) in c.rels.iter().enumerate() {
                let (l, r) = (c.exprs[k].clone(), c.exprs[k + 1].clone());
                sides.push(match rel {
                    // 重根の因数は外す（[`zero_set_reduced`]）
                    Rel::Eq => {
                        let (l, r) = zero_set_reduced_pair(&l, &r, params);
                        (true, false, Expr::Bin(BinOp::Sub, Box::new(l), Box::new(r)))
                    }
                    Rel::Le | Rel::Lt => (false, *rel == Rel::Lt, Expr::Bin(BinOp::Sub, Box::new(l), Box::new(r))),
                    Rel::Ge | Rel::Gt => (false, *rel == Rel::Gt, Expr::Bin(BinOp::Sub, Box::new(r), Box::new(l))),
                });
            }
        }
        surface_gpu(&sides, false, map, params, space)
    };
    let composed: Vec<Chain> =
        rows.iter().map(|c| Chain { exprs: c.exprs.iter().map(&compose).collect(), rels: c.rels.clone(), pos: c.pos.clone() }).collect();
    let plot = compile_chains(composed, params, &flat)?;
    bump(gpu, None);
    Ok(plot)
}

/// 座標面の断面の、画素ごとの描き方の式（[`SurfaceGpu`]）。`sides` は (等式か, 厳密か, 左辺 − 右辺 または 右辺 − 左辺)。
/// 等式が 2 本以上・不等式が多すぎる・GPU に移せない式なら None（代入した式のまま描く）
fn surface_gpu(sides: &[(bool, bool, Expr)], value: bool, map: &SurfaceMap, params: &Params, space: &Space) -> Option<SurfaceGpu> {
    let dims = space.dims;
    if sides.iter().filter(|s| s.0).count() > 1 || sides.iter().filter(|s| !s.0).count() > crate::gpu2d::MAX_CUTS {
        return None;
    }
    let coords: Vec<String> = (0..dims).map(coord_name).collect();
    let uses = |n: &str| sides.iter().any(|(_, _, e)| e.uses_var(n)) || map.exprs.iter().any(|e| e.uses_var(n));
    let names: Vec<String> = params
        .iter()
        .filter(|(n, v)| v.im == 0.0 && !coords.contains(n) && uses(n))
        .map(|(n, _)| n.clone())
        .collect();
    let mut cs = space.with_hidden(params);
    for n in names.iter().chain(&coords) {
        cs.remove(n);
    }
    let mut vars: Vec<&str> = coords.iter().map(String::as_str).collect();
    vars.extend(names.iter().map(String::as_str));
    // 写像の式の変数: 画面の横・奥・縦の x, y, z と、引数の配列の長さを `dims` にそろえる詰め物（使わない名前）
    let pads: Vec<String> = (3..dims).map(|k| format!("#pad{k}")).collect();
    let mut mvars: Vec<&str> = vec!["x", "y", "z"];
    mvars.extend(pads.iter().map(String::as_str));
    mvars.extend(names.iter().map(String::as_str));
    let m: Vec<Program> = map.exprs.iter().map(|e| Program::compile_with(e, &mvars, &cs).ok()).collect::<Option<_>>()?;
    let (mut eqs, mut cuts, mut strict) = (Vec::new(), Vec::new(), Vec::new());
    for (is_eq, s, e) in sides {
        let p = Program::compile_with(e, &vars, &cs).ok()?;
        if *is_eq {
            eqs.push(p);
        } else {
            cuts.push(p);
            strict.push(*s);
        }
    }
    let map: [Program; 3] = m.try_into().ok()?;
    Some(SurfaceGpu { map, eqs, cuts, strict, params: names, dims, value })
}

thread_local! {
    /// 2D の切り口の位置 c でずらした式の、ずらす前の式（GPU の画素ごとの描き方の式を作るため。[`take_flat_gpu`]）と、
    /// ずらした回数（1 回のときだけ使う。リストの部分ごとなど、何回もずらした式は、どれの式か分からない）
    static FLAT_GPU: std::cell::RefCell<(u32, Option<Plot>)> = const { std::cell::RefCell::new((0, None)) };
}

/// 2D の切り口の位置 c でずらした式（[`compile_chains`]）の、ずらす前の式を取り出す（`lib.rs` の [`crate::plot`] が、
/// GPU の式を c によらない形で作るのに使う。c は uniform `uPos` で渡す）。
/// 1 つ目はずらしたか。2 つ目はずらす前の式（ずらしていない・何回もずらした・GPU で描けない式なら None）
pub fn take_flat_gpu() -> (bool, Option<Plot>) {
    FLAT_GPU.with(|g| {
        let (n, p) = std::mem::take(&mut *g.borrow_mut());
        (n > 0, p.filter(|_| n == 1))
    })
}

/// 2D の切り口の位置 c で、関係の行の元の座標をずらした行（[`Space::flat_shift`]）。
/// 媒介変数表示・ベクトル場の組を含む行は、点を作ってから切るので、ずらさない（None）。
/// 「座標 = 式」の形の座標（陽関数の z = f(x, y) など）は、その座標をずらす代わりに反対の側から引く（z = f(x, y) − c。陽関数のまま）。
/// 関係の無い 1 つの式（z = 式 の略記）は、「縦 = 式」の行にしてからずらす
fn shift_chains(chains: &[crate::parser::Chain], params: &Params, space: &Space) -> Option<Vec<crate::parser::Chain>> {
    use crate::parser::Chain;
    let has_tuple = |e: &Expr| {
        let found = std::cell::Cell::new(false);
        e.rewrite(&|x| {
            if matches!(x, Expr::Tuple(_)) {
                found.set(true);
            }
            None
        });
        found.get()
    };
    if chains.iter().any(|c| c.exprs.iter().any(has_tuple)) {
        return None;
    }
    // 3 変数の関数は、描くときに位置 c の平面の上で値を計算する（ずらすと c を 2 回足す。文書 10 の SL3）
    if chains.iter().any(|c| scalar_row(c, space)) {
        return None;
    }
    let shift = space.flat_shift();
    let amount = |name: &str| coord_index(name).and_then(|k| shift.get(k).copied()).filter(|&s| s != 0.0);
    let shown = space.shown();
    let mut out = Vec::with_capacity(chains.len());
    for c in chains {
        // = の無い式は「縦の座標 = 式」（compile_chains と同じ読み方。縦の座標を使う式・複素平面の図形・行列はそのまま）
        let c = if c.rels.is_empty()
            && c.exprs.len() == 1
            && !matches!(c.exprs[0], Expr::Matrix { .. })
            && !c.exprs[0].uses_var(&shown[2])
            && matches!(complex_plane(&c.exprs[0], params, space), Ok(None))
        {
            Chain { exprs: vec![Expr::Var(shown[2].clone()), c.exprs[0].clone()], rels: vec![Rel::Eq], pos: vec![c.pos.first().copied().unwrap_or(0); 2] }
        } else {
            c.clone()
        };
        // 「座標 = 式」の座標（その座標がちょうど 1 つの側だけにあり、その側が座標そのもの）
        let lone = c.exprs.iter().enumerate().find_map(|(i, e)| match e {
            Expr::Var(v) if amount(v).is_some() && c.exprs.iter().enumerate().all(|(j, f)| j == i || !f.uses_var(v)) => Some((i, v.clone())),
            _ => None,
        });
        let moved = |e: &Expr| {
            e.substitute(&|v: &str| {
                if lone.as_ref().is_some_and(|(_, l)| l == v) {
                    return None;
                }
                amount(v).map(|s| Expr::Bin(BinOp::Add, Box::new(Expr::Var(v.to_string())), Box::new(Expr::Num(s))))
            })
        };
        let exprs = c
            .exprs
            .iter()
            .enumerate()
            .map(|(i, e)| match &lone {
                Some((j, _)) if *j == i => e.clone(),
                Some((_, v)) => Expr::Bin(BinOp::Sub, Box::new(moved(e)), Box::new(Expr::Num(amount(v).unwrap_or(0.0)))),
                None => moved(e),
            })
            .collect();
        out.push(Chain { exprs, rels: c.rels.clone(), pos: c.pos.clone() });
    }
    Some(out)
}

/// ずらした行 `shifted` で図形を作り、GPU の式のために、ずらす前の行 `chains` の図形も覚えておく（[`take_flat_gpu`]）。
/// 縦の座標に数を入れて数だけになる行がある（[`slice_into_plane`]）とき・GPU で描かない種類の図形のときは、覚えない
fn compile_shifted(
    chains: Vec<crate::parser::Chain>, shifted: Vec<crate::parser::Chain>, params: &Params, space: &Space,
) -> Result<Plot, String> {
    let mut at0 = space.clone();
    at0.flat_pos = 0.0;
    let sliced = slice_into_plane(&shifted, params, &at0).is_some() || slice_into_plane(&chains, params, &at0).is_some();
    let plot = compile_prepared(shifted, params, &at0)?;
    let source = if !sliced && matches!(plot, Plot::Explicit { .. } | Plot::Implicit { .. } | Plot::System { .. }) {
        // ずらす前の式を作っても、最後に作った陽関数（注目する点に使う）は、ずらした式のままにする
        let last = take_last_explicit();
        let shape = take_last_shape();
        let system = take_last_system();
        let p = compile_prepared(chains, params, &at0).ok();
        LAST_EXPLICIT.with(|l| *l.borrow_mut() = last);
        LAST_SHAPE.with(|l| *l.borrow_mut() = shape);
        LAST_SYSTEM.with(|l| *l.borrow_mut() = system);
        p
    } else {
        None
    };
    FLAT_GPU.with(|g| {
        let mut g = g.borrow_mut();
        g.0 += 1;
        g.1 = source;
    });
    Ok(plot)
}

/// [`compile_chains`] の、座標の名前の置き換え・ベクトルの関係を分けた後
fn compile_prepared(mut chains: Vec<crate::parser::Chain>, params: &Params, space: &Space) -> Result<Plot, String> {
    let shown = space.shown();
    // 2D の切り口（縦の座標 = 0 の平面との交わり）: 回していなければ、縦の座標に 0 を入れて 2D として描くのと同じ。
    // 交わりを 3D の形から求めると、z = 0 と重なる図形（z = 0 の平面・その上の円板・円）が消えた（#162）
    if let Some(sliced) = slice_into_plane(&chains, params, space) {
        let mut flat = space.clone();
        flat.flat_slice = false;
        return compile_chains(sliced, params, &flat);
    }
    // 定数の組だけをカンマで並べた行 (0,0),(1,1),(2,0)（文書 21 の RD5）は、点の並び
    if chains.len() > 1 && chains.iter().all(|c| c.rels.is_empty()) {
        let tuples: Vec<Expr> = chains.iter().map(|c| c.exprs[0].clone()).collect();
        if let Some(p) = point_list(&tuples, params, space)? {
            return Ok(p);
        }
    }
    // 2 次式の図形の射影（軸の多い空間の ⚙。隠れた座標の全部の値）: 式から求めた境目を、回転の無い空間で描く
    if let [crate::parser::Chain { exprs, rels, .. }] = chains.as_slice() {
        if let ([l, r], [rel]) = (exprs.as_slice(), rels.as_slice()) {
            match crate::many_axes::shadow_relation(l, *rel, r, params, space) {
                Some(crate::many_axes::Drawn::Relation(e)) => {
                    let plain = Space { rotation: vec![0.0; space.rotation.len()], ranges: vec![None; space.dims], ..space.clone() };
                    return Ok(crate::shadow::settled(system_of(vec![(e, Rel::Le, Expr::Num(0.0))], params, &plain)?));
                }
                Some(crate::many_axes::Drawn::Surface(e)) => {
                    let names: [&str; 3] = [&shown[0], &shown[1], &shown[2]];
                    let prog = Program::compile_with(&e, &names, params)?;
                    return Ok(Plot::Implicit { prog, from: None, local: None, gpu: None, slice_source: None, sides: None });
                }
                Some(crate::many_axes::Drawn::Text(t)) => {
                    crate::expand::set_kind(t);
                    return Ok(Plot::Multi(Vec::new()));
                }
                None => {}
            }
        }
    }
    // 関係が「= 1 つだけ」か「無し」の 1 行の式は、今までの道（陽関数・陰関数・媒介変数表示・パラメータの定義）。それ以外は連立
    let single = chains.len() == 1 && (chains[0].rels.is_empty() || chains[0].rels == [Rel::Eq]);
    if !single {
        return system(chains, params, space);
    }
    let chain = chains.remove(0);
    let (l, r) = match chain.exprs.len() {
        1 => {
            let e = chain.exprs.into_iter().next().unwrap_or(Expr::Num(0.0));
            // 点の並び [(0,0,0), (1,1,1), …]（文書 21 の RD5）
            if let Expr::List(items, ..) = &e {
                if let Some(p) = point_list(items, params, space)? {
                    return Ok(p);
                }
                if let Some(tuples) = curve_list(items, params, space) {
                    return parametric_variants(tuples[0].clone(), Some(tuples), params, space);
                }
            }
            // E_{12} − E_{21} のような、大きさを周りから決める行列だけの行と、描けない大きさの数の行列・ベクトル（文書 37 の LN1）
            let e = crate::expand::units::alone(e)?;
            if matches!(e, Expr::Tuple(_)) && crate::views::matrix_language::shown(&e, space.dims, params) {
                return Ok(Plot::Multi(Vec::new()));
            }
            check_dims(&e, space)?;
            if let Expr::Tuple(items) = e {
                if is_field(&items, space) || (FIELD_ROW.with(|f| f.get()) && (2..=3).contains(&items.len())) {
                    return field(items, params, space);
                }
                return parametric(items, params, space);
            }
            if let Expr::Matrix { rows, cols, .. } = &e {
                if crate::views::matrix_language::shown(&e, space.dims, params) {
                    return Ok(Plot::Multi(Vec::new()));
                }
                return Err(format!("{rows}×{cols} の行列だけの行は描けません（A = … と名前を付けるか、ベクトルに掛けてください）"));
            }
            if let Some(p) = real_graph(&e, params, space)? {
                return Ok(p);
            }
            if let Some(p) = complex_plane(&e, params, space)? {
                return Ok(p);
            }
            // 表示中の 3 つの座標を全部使う = の無い式は、3 次元の関数（密度など。文書 10 の SL3・D4）
            if uses_all_shown(&e, space) {
                return scalar(e, params, space);
            }
            // = が無い式は「縦の軸の座標 = 式」
            if e.uses_var(&shown[2]) {
                return Err(format!(
                    "{} を含む式は「… = 0」のように = を付けてください（陰関数になります）",
                    shown[2]
                ));
            }
            (Expr::Var(shown[2].clone()), e)
        }
        _ => {
            let mut it = chain.exprs.into_iter();
            let (l, r) = (it.next().unwrap_or(Expr::Num(0.0)), it.next().unwrap_or(Expr::Num(0.0)));
            check_dims(&l, space)?;
            check_dims(&r, space)?;
            if matches!(l, Expr::Tuple(_)) || matches!(r, Expr::Tuple(_)) {
                return Err("媒介変数表示は = を付けずに (x(t), y(t), z(t)) の形で書いてください".into());
            }
            // 左辺が座標以外の名前で、右辺に座標が無ければパラメータの定義
            if let Expr::Var(name) = &l {
                let mut rv = Vec::new();
                r.collect_vars(&mut rv);
                let uses_coord = rv.iter().any(|v| coord_index(v).is_some());
                if coord_index(name).is_none() && !uses_coord {
                    if first_list(&r).is_some() {
                        return Err(format!("{name} の値にリストは使えません"));
                    }
                    if r.uses_var(name) {
                        return Err(format!("{name} の定義の右辺に {name} 自身は使えません"));
                    }
                    return param(name, &r, params);
                }
            }
            (l, r)
        }
    };

    // リストがあれば、要素ごと（組み合わせの数だけ）の式にして、それぞれを描く
    if first_list(&l).is_some() || first_list(&r).is_some() {
        let variants = expand_lists(&[l, r])?;
        let plots = variants
            .into_iter()
            .map(|v| {
                let mut it = v.into_iter();
                let (l, r) = (it.next().unwrap_or(Expr::Num(0.0)), it.next().unwrap_or(Expr::Num(0.0)));
                compile_pair(l, r, params, space)
            })
            .collect::<Result<Vec<_>, _>>()?;
        return Ok(Plot::Multi(plots));
    }
    compile_pair(l, r, params, space)
}

/// 「表示中の座標 = 媒介変数の式」だけが 2 つか 3 つ並んだ行（$(x,y)=(\cos t,\sin t)$・$x=\cos t,\ y=\sin t$）を、媒介変数表示の組
/// $(\cos t,\sin t)$ にする。媒介変数（t・u・v）がスライダーなら、その値の点の連立方程式のまま。書いていない座標は 0。
/// 4 次元以上で全部の座標を書いた行（$(x,y,z,w)=(\cos t,\sin t,0,t)$）も同じ（組と同じく影で描く）
fn parametric_equations(chains: &[crate::parser::Chain], params: &Params, space: &Space) -> Option<crate::parser::Chain> {
    let all = chains.len() > 3 && chains.len() == space.dims;
    if !matches!(chains.len(), 2 | 3) && !all || space.complex_coords {
        return None;
    }
    let shown: Vec<String> = if all { (0..space.dims).map(coord_name).collect() } else { space.shown().to_vec() };
    let mut items = vec![None; shown.len()];
    let mut moving = false;
    for c in chains {
        let ([Expr::Var(name), r], [Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
        let k = shown.iter().position(|s| s == name).filter(|&k| items[k].is_none())?;
        let mut vars = Vec::new();
        r.collect_vars(&mut vars);
        if vars.iter().any(|v| coord_index(v).is_some()) {
            return None;
        }
        moving |= vars.iter().any(|v| is_param_var(v) && !params.contains_key(v));
        items[k] = Some(r.clone());
    }
    if !moving {
        return None;
    }
    if !all && items[2].is_none() {
        items.pop();
    }
    let items = items.into_iter().map(|e| e.unwrap_or(Expr::Num(0.0))).collect();
    Some(crate::parser::Chain { exprs: vec![Expr::Tuple(items)], rels: Vec::new(), pos: chains[0].pos.clone() })
}

/// 関係の両側が全部ベクトル（組）の行を、成分ごとの行に分ける。ベクトルとスカラーが混ざっていればエラー。
/// 関係の無い行（媒介変数表示の組）と、ベクトルの無い行はそのまま
fn split_vector_relations(chains: Vec<crate::parser::Chain>) -> Result<Vec<crate::parser::Chain>, String> {
    let mut out = Vec::with_capacity(chains.len());
    for chain in chains {
        if let Some(Expr::Matrix { rows, cols, .. }) = chain.exprs.iter().find(|e| matches!(e, Expr::Matrix { .. })) {
            if !chain.rels.is_empty() {
                return Err(format!("{rows}×{cols} {MATRIX_EQUATION}（成分ごとに書いてください）"));
            }
        }
        let tuples = chain.exprs.iter().filter(|e| matches!(e, Expr::Tuple(_))).count();
        if chain.rels.is_empty() || tuples == 0 {
            out.push(chain);
            continue;
        }
        let len = |e: &Expr| if let Expr::Tuple(items) = e { items.len() } else { 0 };
        // 2 変数の関数の勾配 ∇E(x, y) は 3 つ目の成分が 0 なので、相手が平面のベクトルなら 2 つの成分で比べる（文書 33 の TI10）
        let short = chain.exprs.iter().map(len).filter(|n| *n > 0).min().unwrap_or(0);
        let flat = |e: &Expr| matches!(e, Expr::Tuple(v) if v[short..].iter().all(|c| matches!(c, Expr::Num(z) if *z == 0.0)));
        let chain = if chain.exprs.iter().all(|e| len(e) == 0 || flat(e)) {
            let cut = |e| if let Expr::Tuple(mut v) = e { v.truncate(short); Expr::Tuple(v) } else { e };
            crate::parser::Chain { exprs: chain.exprs.into_iter().map(cut).collect(), ..chain }
        } else {
            chain
        };
        let n = chain.exprs.iter().map(len).max().unwrap_or(0);
        // 相手がベクトルのときの 0 は、零ベクトル（Ax = 0・x ≥ 0。文書 30 の NX2）
        let zero = Expr::Tuple(vec![Expr::Num(0.0); n]);
        let exprs = chain.exprs.into_iter().map(|e| if matches!(e, Expr::Num(v) if v == 0.0) { zero.clone() } else { e }).collect();
        let chain = crate::parser::Chain { exprs, ..chain };
        let tuples = chain.exprs.iter().filter(|e| matches!(e, Expr::Tuple(_))).count();
        if tuples != chain.exprs.len() || chain.exprs.iter().any(|e| len(e) != n) {
            return Err("ベクトルの等式・不等式は、両側を同じ成分の数のベクトルにしてください".into());
        }
        for k in 0..n {
            let exprs = chain.exprs.iter().map(|e| if let Expr::Tuple(items) = e { items[k].clone() } else { e.clone() }).collect();
            out.push(crate::parser::Chain { exprs, rels: chain.rels.clone(), pos: chain.pos.clone() });
        }
    }
    Ok(out)
}

/// 座標を複素数にする（[`Space::complex_coords`]）: 式の x, y, z を、x + i w, y + i w₂, z + i w₃ に置き換える。
/// 虚部の座標（w, w₂, w₃）を式の中で使っていたらエラー。媒介変数表示の組（成分が座標そのもの）は、そのまま
pub fn complexify_coords(e: &Expr, space: &Space) -> Result<Expr, String> {
    if matches!(e, Expr::Tuple(_)) {
        return Ok(e.clone());
    }
    if space.dims < 6 {
        return Err("座標を複素数にするには、次元を 6 以上にしてください（虚部に w, w₂, w₃ を使います）".into());
    }
    for k in 3..6 {
        if e.uses_var(&coord_name(k)) || (k == 3 && e.uses_var("w1")) {
            return Err("座標を複素数にしている間は、w・w₂・w₃ は使えません（x・y・z の虚部に使います）".into());
        }
    }
    Ok(e.substitute(&|name: &str| {
        let k = coord_index(name).filter(|&k| k < 3)?;
        let imag = Expr::Bin(BinOp::Mul, Box::new(Expr::Const(crate::parser::Constant::I)), Box::new(Expr::Var(coord_name(k + 3))));
        Some(Expr::Bin(BinOp::Add, Box::new(Expr::Var(name.to_string())), Box::new(imag)))
    }))
}

/// 座標系の座標の名前（[`Space::coord_names`]）を、表示中の 3 つの座標に置き換える。名前が無ければそのまま
pub fn rename_coords(e: &Expr, space: &Space) -> Expr {
    let Some(names) = &space.coord_names else { return e.clone() };
    let shown = space.shown();
    e.substitute(&|v: &str| names.iter().position(|n| n == v).map(|k| Expr::Var(shown[k].clone())))
}

/// 式の種類の説明（`x = f(y, z)` など）の、表示中の座標の名前を座標系の名前にする（`r = f(θ, φ)`）。名前が無ければそのまま
pub fn rename_kind(kind: &str, space: &Space) -> String {
    let Some(names) = &space.coord_names else { return kind.to_string() };
    let shown = space.shown();
    let pretty = |n: &str| match n {
        "theta" => "θ".to_string(),
        "phi" => "φ".to_string(),
        "rho" => "ρ".to_string(),
        "sigma" => "σ".to_string(),
        "tau" => "τ".to_string(),
        "mu" => "μ".to_string(),
        "nu" => "ν".to_string(),
        _ => n.to_string(),
    };
    // 英数字の並びごとに、表示中の座標の名前と同じなら置き換える
    let mut out = String::new();
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut String| {
        match shown.iter().position(|s| s == word) {
            Some(k) => out.push_str(&pretty(&names[k])),
            None => out.push_str(word),
        }
        word.clear();
    };
    for c in kind.chars() {
        if c.is_ascii_alphanumeric() {
            word.push(c);
        } else {
            flush(&mut word, &mut out);
            out.push(c);
        }
    }
    flush(&mut word, &mut out);
    out
}

/// `@exists(a, lo, hi) 中身`・`@forall(a, lo, hi) 中身` の行（計画 M12。範囲を集合で書いた `@exists(a∈[lo, hi])` も）。そうでなければ None
/// - ∃ で、中身が等式 1 本（と a を含まない不等式）: a を範囲で重ねる（今の「範囲で重ねる」と同じ）
/// - ∃ で、中身が「座標 = a の式」で表示中の座標がすべて決まる: a を媒介変数にした曲線
/// - 中身が不等式だけ: ∃ は $\min_a G(\mathbf p, a) \le 0$、∀ は $\max_a G(\mathbf p, a) \le 0$（[`quantified_region`]。a について 2 次以下なら正確）
/// - 範囲が 1 点 [c, c] なら a = c を入れた式。範囲が空（lo > hi）なら ∃ は空集合（図形なし）、∀ は全体
///
/// 範囲の無い ∃・∀・端が無限の範囲・区間 1 つでない範囲（`@exists(k∈⦃0,1⦄)` など）・組の範囲・中身に入れ子の ∃・∀ があるもの・かたまりがこの道で描けない形（[`rl0_shape`]）は None を返し、
/// 論理式の道（[`compile_logic`] の [`crate::logic::eliminate`]）で消す（文書 13 の RL3）
fn quantified(source: &str, params: &Params, space: &Space) -> Result<Option<Plot>, String> {
    let src = source.trim_start();
    let (exists, rest) = if let Some(r) = src.strip_prefix("@exists") {
        (true, r)
    } else if let Some(r) = src.strip_prefix("@forall") {
        (false, r)
    } else {
        return Ok(None);
    };
    let sym = if exists { "∃" } else { "∀" };
    let rest = rest.trim_start();
    // 括弧の中 (a, lo, hi)
    let Some(inner) = rest.strip_prefix('(') else { return Err(format!("{sym} の後に (a, 0, 1) の形で、変数と範囲を書いてください")) };
    let mut depth = 1;
    let close = inner.char_indices().find(|&(_, c)| {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            _ => {}
        }
        depth == 0
    });
    let Some((close, _)) = close else { return Err(format!("{sym} の括弧が閉じていません")) };
    // 範囲を集合で書いた頭 (a∈S): 区間なら (a, lo, hi) と端の開閉。ほかは論理式の道で
    let (var, lo, hi, ends) = if let Some((name, set)) = inner[..close].split_once('∈') {
        match crate::parser::parse_set(set, &crate::expand::names()) {
            Ok(crate::parser::SetE::Interval { lo, hi, lo_open, hi_open }) if !name.contains('(') => {
                (parse_at(name, 0, params)?, crate::expand::expand(&lo, params)?, crate::expand::expand(&hi, params)?, (lo_open, hi_open))
            }
            _ => return Ok(None),
        }
    } else {
        let head = parse_at(&format!("({})", &inner[..close]), 0, params)?;
        // 範囲の無い ∃・∀（a ∈ ℝ）は論理式の道で
        if matches!(head, Expr::Var(_)) {
            return Ok(None);
        }
        let Expr::Tuple(h) = head else { return Err(format!("{sym} の範囲を書いてください（{sym}a ∈ [0, 1], …）")) };
        let Ok([var, lo, hi]) = <[Expr; 3]>::try_from(h) else { return Err(format!("{sym} の範囲を書いてください（{sym}a ∈ [0, 1], …）")) };
        (var, lo, hi, (false, false))
    };
    let Expr::Var(var) = &var else { return Err(format!("{sym} の範囲を書いてください（{sym}a ∈ [0, 1], …）")) };
    let value = |e: &Expr| crate::expand::numbers(std::slice::from_ref(e), params).map(|v| v[0]);
    // 端が無限（[0, ∞)）・数で書けていない端は、論理式の道で（無限は表示範囲で探す。書けていなければ、そちらで誤り）
    let (Some(lo), Some(hi)) = (value(&lo), value(&hi)) else { return Ok(None) };
    let body = inner[close + 1..].trim_start().trim_start_matches(',').trim();
    if body.is_empty() {
        return Err(format!("{sym} の後に、条件を書いてください"));
    }
    // 座標と同じ名前は、論理式の道で（今はそちらの誤り。名前の付け替えは文書 26 の SN3）
    if coord_index(var).is_some() {
        return Ok(None);
    }
    let span = crate::line_set::Span::new(lo, hi, ends.0, ends.1);
    // 範囲が 1 点 [c, c] なら、∃・∀ とも中身の a に c を入れたもの（1 つの値の断面）
    if span.is_point() {
        let mut ps = params.clone();
        ps.insert(var.clone(), C::new(lo, 0.0));
        return compile_plain(body, &ps, space).map(Some);
    }
    let mut ps = params.clone();
    ps.remove(var);
    let logic = logic_line(body);
    // 範囲が空（lo > hi・端の開いた 1 点）: ∃ は空集合、∀ はどこでも成り立つ（全体）。中身の書き間違いは知らせる
    if span.is_empty() {
        if logic {
            crate::parser::parse_formula(body, &crate::expand::names()).map_err(|e| e.to_string())?;
        } else {
            parse_expanded(body, &ps)?;
        }
        if exists {
            crate::expand::add_note("空集合");
            return Ok(Some(Plot::Multi(Vec::new())));
        }
        crate::expand::add_note(&format!("{sym}{var} の範囲が空なので全体"));
        return compile_chains(vec![whole_chain(space)], &ps, space).map(Some);
    }
    // 入れ子の ∃・∀ は、論理式の道で内側から消す（文書 13 の RL3）
    if body.contains("@exists") || body.contains("@forall") {
        return Ok(None);
    }
    let q = Quantifier { exists, sym, var: var.as_str(), lo, hi };
    // 開いた端は、端の値が取られるかを見る論理式の道で（文書 26 の 2.2）。そちらで a を消せない曲線・範囲で重ねる図形だけは、
    // 今までの道で描いて、端の点を描き分けていないことを知らせる
    if ends.0 || ends.1 {
        let formula = crate::parser::parse_formula(source, &crate::expand::names()).map_err(|e| e.to_string())?;
        let formula = crate::expand::expand_big(&formula, params)?;
        if !exists || crate::logic::eliminate(&formula, params, &quant_options(space), &crate::expand::set_def).is_ok() {
            return Ok(None);
        }
        let plot = if logic {
            quantified_formula(body, &q, &ps, space)
        } else {
            let chains = parse_expanded(body, &ps)?;
            if !rl0_shape(&chains, exists, var, space) {
                return Ok(None);
            }
            quantified_block(chains, &q, &ps, space).map(|b| if let QuantBlock::Plot(p) = b { Some(p) } else { None })
        };
        return Ok(plot.ok().flatten().inspect(|_| crate::expand::add_note(&format!("{var} の範囲の開いた端の点は描き分けていない"))));
    }
    // 中身に論理の記号（∧・∨・¬・∈ など）があれば論理式として読み、選言標準形のかたまりごとに描く（文書 13 の RL0。#145）。
    // 作用域は行の終わりまで（中身全体）。論理式の道（compile_logic）へ行く前にここで受けるので、∧・∨ は作用域の中で閉じる
    if logic {
        return quantified_formula(body, &q, &ps, space);
    }
    // 関係の連鎖（コンマで並べた連立）だけの中身は、今までの道（かたまり 1 つ）
    let chains = parse_expanded(body, &ps)?;
    if !rl0_shape(&chains, exists, var, space) {
        return Ok(None);
    }
    match quantified_block(chains, &q, &ps, space)? {
        QuantBlock::Plot(p) => Ok(Some(p)),
        QuantBlock::Region { g, strict } => quantified_region(vec![(g, strict)], &q, &ps, space).map(Some),
    }
}

/// ∃・∀ の頭（変数と範囲）
struct Quantifier<'a> {
    exists: bool,
    sym: &'static str,
    var: &'a str,
    lo: f64,
    hi: f64,
}

/// 量化の中身の「かつ」のかたまり 1 つを描いたもの
enum QuantBlock {
    /// 等式のある ∃ のかたまり（曲線・範囲で重ねた立体など）
    Plot(Plot),
    /// 不等式だけのかたまり $g = \max_j g_j \le 0$（g は束縛した変数を含む。等分点はまだ入れていない）
    Region { g: Expr, strict: bool },
}

/// 論理式の中身（∧・∨・¬・∈ を含む）を選言標準形にし、かたまりごとに描く（RL0）。
/// - ∃ は「または」に分配する（$\exists a\,(P \lor Q) = \exists a\,P \lor \exists a\,Q$）: 等式のあるかたまりは今の道で 1 つずつ描いて重ね、
///   不等式だけのかたまりは $\min_c g_c$ にまとめてから等分点の $\min$ にする
/// - ∀ は分配できないので、不等式だけのかたまりを $G(\mathbf p, a) = \min_c g_c$ にまとめてから、等分点の $\max$ を 1 本の $\le 0$ にする
///
/// この道で描けない形のかたまり（≠・[`rl0_shape`] でないもの）が 1 つでもあれば、何も描かずに None（論理式の道で消す。文書 13 の RL3）
fn quantified_formula(body: &str, q: &Quantifier, ps: &Params, space: &Space) -> Result<Option<Plot>, String> {
    let formula = crate::parser::parse_formula(body, &crate::expand::names()).map_err(|e| e.to_string())?;
    quantified_parts(&formula, q, ps, space)
}

/// [`quantified_formula`] の、読んだ後
fn quantified_parts(formula: &crate::parser::Formula, q: &Quantifier, ps: &Params, space: &Space) -> Result<Option<Plot>, String> {
    use crate::logic::Op;
    let var = q.var;
    let formula = crate::expand::expand_big(formula, ps)?;
    // ∃・∀ を含む名前の集合を使う中身も、論理式の道で（文書 13 の RL3）
    if crate::logic::has_quantifier(&formula, &crate::expand::set_def) {
        return Ok(None);
    }
    let shown: Vec<String> = space.shown().to_vec();
    let clauses = crate::logic::clauses(&formula, &shown, &crate::expand::set_def)?;
    if clauses.is_empty() {
        crate::expand::add_note("空集合");
        return Ok(Some(Plot::Multi(Vec::new())));
    }
    // 先に全部のかたまりの形を確かめる（描き始めてから論理式の道へ移ると、範囲で重ねる文字の範囲などが残るため）
    let mut blocks = Vec::with_capacity(clauses.len());
    for clause in clauses {
        let mut chains = Vec::with_capacity(clause.len());
        for l in clause {
            let rel = match l.op {
                Op::Lt => Rel::Lt,
                Op::Le => Rel::Le,
                Op::Eq => Rel::Eq,
                Op::Ne => return Ok(None),
            };
            chains.push(crate::parser::Chain { exprs: vec![crate::expand::expand(&l.l, ps)?, crate::expand::expand(&l.r, ps)?], rels: vec![rel], pos: vec![0, 0] });
        }
        if !rl0_shape(&chains, q.exists, var, space) {
            return Ok(None);
        }
        blocks.push(chains);
    }
    let mut plots = Vec::new();
    let mut regions = Vec::new();
    for chains in blocks {
        if chains.is_empty() {
            // 条件の無いかたまり（真）は全体
            regions.push((whole(space), false));
            continue;
        }
        match quantified_block(chains, q, ps, space)? {
            QuantBlock::Plot(p) => plots.push(p),
            QuantBlock::Region { g, strict } => regions.push((g, strict)),
        }
    }
    if !regions.is_empty() {
        plots.push(quantified_region(regions, q, ps, space)?);
    }
    Ok(Some(if plots.len() == 1 { plots.pop().unwrap_or(Plot::Multi(Vec::new())) } else { Plot::Multi(plots) }))
}

/// 量化の中身のかたまり（式は展開済み）が、行の先頭の道（[`quantified_block`]）で描ける形か。
/// 不等式だけ・∃ で「座標 = a の式」で表示中の座標がすべて決まる連立・∃ で等式 1 本と a を含まない不等式。
/// 描けない形は、論理式の道で代入などで消す（文書 13 の RL3。この道では誤りだったもの）
fn rl0_shape(chains: &[crate::parser::Chain], exists: bool, var: &str, space: &Space) -> bool {
    let rels: Vec<(&Expr, Rel, &Expr)> = chains.iter().flat_map(|c| (0..c.rels.len()).map(move |k| (&c.exprs[k], c.rels[k], &c.exprs[k + 1]))).collect();
    let eqs: Vec<&(&Expr, Rel, &Expr)> = rels.iter().filter(|r| r.1 == Rel::Eq).collect();
    if rels.is_empty() || eqs.is_empty() {
        return true;
    }
    if !exists {
        return false;
    }
    let mut seen = vec![false; space.dims];
    let all_coord = eqs.len() == rels.len()
        && eqs.iter().all(|(l, _, r)| match l {
            Expr::Var(c) => match coord_index(c) {
                Some(k) if k < space.dims && !r.uses_var(c) && !seen[k] => {
                    seen[k] = true;
                    true
                }
                _ => false,
            },
            _ => false,
        });
    if all_coord && space.shown().iter().all(|c| coord_index(c).is_some_and(|k| k < seen.len() && seen[k])) {
        return true;
    }
    eqs.len() == 1 && rels.iter().filter(|r| r.1 != Rel::Eq).all(|(l, _, r)| !l.uses_var(var) && !r.uses_var(var))
}

/// 全体（どこでも成り立つ条件）の左辺: 座標を形の上だけ含めた x − x − 1（どこでも −1。≤ 0 で全体）
fn whole(space: &Space) -> Expr {
    let x = Expr::Var(space.shown()[0].clone());
    Expr::Bin(BinOp::Sub, Box::new(Expr::Bin(BinOp::Sub, Box::new(x.clone()), Box::new(x))), Box::new(Expr::Num(1.0)))
}

/// 全体を描く不等式 x − x − 1 ≤ 0（[`whole`]）
fn whole_chain(space: &Space) -> crate::parser::Chain {
    crate::parser::Chain { exprs: vec![whole(space), Expr::Num(0.0)], rels: vec![Rel::Le], pos: vec![0, 0] }
}

/// 量化の中身の「かつ」のかたまり 1 つ（関係の連鎖の並び。式は展開済み）
/// - ∃ で、等式 1 本（と a を含まない不等式）: a を範囲で重ねる（今の「範囲で重ねる」と同じ）
/// - ∃ で、「座標 = a の式」で表示中の座標がすべて決まる: a を媒介変数にした曲線
/// - 不等式だけ: $g = \max_j g_j$（[`quantified_region`] が等分点を入れる）
fn quantified_block(chains: Vec<crate::parser::Chain>, q: &Quantifier, ps: &Params, space: &Space) -> Result<QuantBlock, String> {
    let (exists, sym, var, lo, hi) = (q.exists, q.sym, q.var, q.lo, q.hi);
    let rels: Vec<(Expr, Rel, Expr)> = chains.iter().flat_map(|c| (0..c.rels.len()).map(move |k| (c.exprs[k].clone(), c.rels[k], c.exprs[k + 1].clone()))).collect();
    if rels.len() != chains.iter().map(|c| c.rels.len()).sum::<usize>() || rels.is_empty() {
        return Err(format!("{sym} の中身には、等式・不等式を書いてください"));
    }
    let eqs: Vec<&(Expr, Rel, Expr)> = rels.iter().filter(|r| r.1 == Rel::Eq).collect();
    let shown = space.shown();
    if exists && !eqs.is_empty() {
        // 座標 = a の式 で、表示中の座標がすべて決まる → 媒介変数の曲線
        let mut items: Vec<Option<Expr>> = vec![None; space.dims];
        let all_coord = eqs.len() == rels.len()
            && eqs.iter().all(|(l, _, r)| match l {
                Expr::Var(c) if coord_index(c).is_some_and(|k| k < space.dims) && !r.uses_var(c) && items[coord_index(c).unwrap_or(0)].is_none() => {
                    items[coord_index(c).unwrap_or(0)] = Some(r.clone());
                    true
                }
                _ => false,
            });
        if all_coord && shown.iter().all(|c| items[coord_index(c).unwrap_or(0)].is_some()) {
            crate::expand::set_param_range("t", lo, hi);
            let items: Vec<Expr> = items
                .into_iter()
                .enumerate()
                .map(|(k, e)| e.unwrap_or(Expr::Num(space.slice.get(k).copied().unwrap_or(0.0))).substitute(&|v| (v == var).then(|| Expr::Var("t".into()))))
                .collect();
            return parametric(items, ps, space).map(QuantBlock::Plot);
        }
        // 等式 1 本: a を範囲で重ねる
        if eqs.len() == 1 && rels.iter().filter(|r| r.1 != Rel::Eq).all(|(l, _, r)| !l.uses_var(var) && !r.uses_var(var)) {
            let mut sp = space.clone();
            sp.param_ranges.push((var.to_string(), lo, hi));
            crate::expand::set_param_range(var, lo, hi);
            let cs: Vec<crate::parser::Chain> = chains.into_iter().map(|c| crate::parser::Chain { exprs: c.exprs.iter().map(|e| rename_coords(e, space)).collect(), ..c }).collect();
            let plot = compile_chains(cs, ps, &sp)?;
            // 中身が x, y の多項式の族の等式 1 本なら、2D の通過領域を正確な判定で描けるようにする（文書 6 の L6）
            let plot = match plot {
                Plot::Solid { prog, ranges, names, bounds, exact: None, pair } if rels.len() == 1 && names.len() == 1 && space.rotation_matrix().is_none() => {
                    let (l, _, r) = eqs[0];
                    let g = crate::diff::sub(l.clone(), r.clone());
                    let shown = space.shown();
                    let exact = (!g.uses_var(&shown[2]))
                        .then(|| crate::eliminate::envelope::Sweep::new(&g, var, [&shown[0], &shown[1]], &space.with_hidden(ps), (lo, hi)).ok())
                        .flatten()
                        .map(Box::new);
                    Plot::Solid { prog, ranges, names, bounds, exact, pair }
                }
                p => p,
            };
            return Ok(QuantBlock::Plot(plot));
        }
        return Err(format!(
            "∃{var} の中身（「または」で分けた各かたまり）は、{var} を含む等式 1 本（と {var} を含まない不等式）・座標 = {var} の式で座標がすべて決まる連立・不等式だけ、のどれかにしてください"
        ));
    }
    if !eqs.is_empty() {
        return Err(format!("∀{var} の作用域の中の等式は、まだ描けません（∀ の中身は、不等式だけにしてください）"));
    }
    // 不等式だけ: G_j = 左 − 右 ≤ 0 の「かつ」
    let gs: Vec<Expr> = rels
        .iter()
        .map(|(l, r, rr)| match r {
            Rel::Lt | Rel::Le => crate::diff::sub(l.clone(), rr.clone()),
            _ => crate::diff::sub(rr.clone(), l.clone()),
        })
        .collect();
    let strict = rels.iter().all(|r| matches!(r.1, Rel::Lt | Rel::Gt));
    let g = gs.into_iter().reduce(|a, b| Expr::Call(crate::functions::Func::Max, vec![a, b])).unwrap_or(Expr::Num(0.0));
    Ok(QuantBlock::Region { g, strict })
}

/// 不等式だけのかたまりの「または」 $G(\mathbf p, a) = \min_c g_c$ を、∃ なら $\min_a G$、∀ なら $\max_a G$ にした 1 本の $\le 0$（[`crate::sweep`]）。
/// a について 2 次以下の不等式（と、∃ の「または」・∀ の「かつ」で分けたもの）は正確。それ以外は範囲を「範囲で重ねる枚数」で等分した点と、
/// その間の放物線での近似。厳密な不等号は、全部のかたまりが厳密なときだけ
fn quantified_region(regions: Vec<(Expr, bool)>, q: &Quantifier, ps: &Params, space: &Space) -> Result<Plot, String> {
    let (sym, var, lo, hi) = (q.sym, q.var, q.lo, q.hi);
    let n = space.samples;
    let strict = regions.iter().all(|r| r.1);
    let g = regions.into_iter().map(|r| r.0).reduce(|a, b| Expr::Call(crate::functions::Func::Min, vec![a, b])).unwrap_or(Expr::Num(0.0));
    let g = if q.exists { crate::sweep::sharp_minimum(&g, var, (lo, hi), n, ps) } else { crate::sweep::sharp_maximum(&g, var, (lo, hi), n, ps) };
    if !g.exact {
        crate::expand::add_note(&format!("{sym} は {var} の範囲を {n} 等分した点と、その間の放物線での近似"));
    }
    let g = g.expr;
    let chain = crate::parser::Chain { exprs: vec![g, Expr::Num(0.0)], rels: vec![if strict { Rel::Lt } else { Rel::Le }], pos: vec![0, 0] };
    compile_chains(vec![chain], ps, space)
}

/// `u ⟂ v`・`u ∥ v` の行を、`u · v = 0`・`u × v = 0`（3 成分なら成分ごとの連立）にして描く。そうでなければ None
fn perp_line(source: &str, params: &Params, space: &Space) -> Result<Option<Plot>, String> {
    let (op, at) = match (source.find('⟂'), source.find('∥')) {
        (Some(k), None) => ('⟂', k),
        (None, Some(k)) => ('∥', k),
        (None, None) => return Ok(None),
        _ => return Err("⟂ と ∥ は、1 行に 1 つだけ書いてください".into()),
    };
    let (l, r) = (&source[..at], &source[at + op.len_utf8()..]);
    let offset = l.chars().count() + 1;
    let (u, v) = (parse_at(l, 0, params)?, parse_at(r, offset, params)?);
    let lhs = if op == '⟂' {
        crate::expand::expand(&Expr::Op { op: "dot".into(), args: vec![u, v] }, params)?
    } else {
        crate::expand::expand(&Expr::Op { op: "cross".into(), args: vec![u, v] }, params)?
    };
    let rhs = match &lhs {
        Expr::Tuple(items) => Expr::Tuple(vec![Expr::Num(0.0); items.len()]),
        _ => Expr::Num(0.0),
    };
    let chain = crate::parser::Chain { exprs: vec![lhs, rhs], rels: vec![Rel::Eq], pos: vec![0, offset] };
    compile_chains(vec![chain], params, space).map(Some)
}

/// 数列の定義の行 `a_(n) = …` を、点 (n, aₙ) にする（n は横の表示範囲の中の整数で、初項の添字以上。2,000 点まで）。
/// 値が実数でない項があれば、複素平面の点 (Re aₙ, Im aₙ) を順に結んだ軌道。項が座標を含めば、図形なし
fn sequence_line(source: &str, params: &Params, space: &Space) -> Result<Option<Plot>, String> {
    if !source.contains("_(") {
        return Ok(None);
    }
    let Ok(chains) = parse_system_with(source, &crate::expand::names()) else { return Ok(None) };
    // `= 0` の形の漸化式・同じ行の初項（文書 21 の RD6。[`crate::expand::sequence_row`]）
    let Some(row) = crate::expand::sequence_row(&chains) else { return Ok(None) };
    let Some(head) = crate::expand::sequence_head(&row.lhs) else { return Ok(None) };
    let name = &head.name;
    if crate::expand::seq_def(name).is_none() || (row.solved && !crate::expand::solved_seq(name)) {
        return Ok(None);
    }
    if head.uses_principal_root() {
        crate::expand::add_note("各項には根の主値を使用");
    }
    let (lo, hi) = crate::expand::view_x();
    let first = crate::expand::sequence_start(&head, params);
    let from = (lo.ceil() as i64).max(first);
    let to = hi.floor() as i64;
    // 項が点の漸化式 p_{n+1} = A p_n は、初めの 100 項を順に結んだ軌道（文書 33 の TI10）
    if let Some(points) = crate::expand::sequence_vectors(&head, first, VECTOR_TERMS, params) {
        let shown = if points[0].len() == 2 { "平面" } else { "空間" };
        crate::expand::mark_def_line(name, Some(format!("数列の軌道（{shown}の点。番号 {first}〜{}）", first + points.len() as i64 - 1)));
        let points = points.iter().map(|p| [p[0], p[1], p.get(2).copied().unwrap_or(0.0)]).collect();
        return Ok(Some(Plot::Points { points, line: true, sequence: None }));
    }
    // 文字の残る式で決めた数列を、もう一度書いた行
    if let Some(said) = crate::discrete::lettered_terms::said(&head, &row.lhs, &row.rhs, params) {
        crate::expand::mark_def_line(name, Some(format!("数列。{said}")));
        return Ok(Some(Plot::Multi(Vec::new())));
    }
    // 座標を使う漸化式だけの行（ほかの行がこの数列を使っていない）は、脱出時間の図 escape(z_0, 100) を描く（文書 21 の D13）。
    // 表示範囲によらないように、初めの 3 項で座標を使うかを見る
    if matches!(crate::expand::sequence_terms(&head, first, first.saturating_add(2), params), Ok(None)) {
        crate::expand::mark_def_line(name, None);
        if let Some(p) = auto_escape(name, first, params, space) {
            return Ok(Some(p));
        }
        return Ok(Some(Plot::Multi(Vec::new())));
    }
    crate::expand::mark_def_line(name, Some("数列の点".into()));
    if to < from {
        return Ok(Some(Plot::Multi(Vec::new())));
    }
    let own = crate::discrete::letters::written_again(&head, &row.rhs, first, from, to, params);
    let Some(terms) = own.map_or_else(|| crate::expand::sequence_terms(&head, from, to, params), |t| Ok(Some(t)))? else {
        // 項が座標を含む（関数の列）: 点は描かない
        crate::expand::mark_def_line(name, None);
        return Ok(Some(Plot::Multi(Vec::new())));
    };
    let complex = terms.iter().any(|(_, v)| v.im.abs() > 1e-12 * v.re.abs().max(1.0) && v.im.is_finite());
    let points = terms
        .iter()
        .filter(|(_, v)| v.re.is_finite() && v.im.is_finite())
        .map(|(k, v)| if complex { [v.re, v.im, 0.0] } else { [*k as f64, v.re, 0.0] })
        .collect();
    if complex {
        crate::expand::mark_def_line(name, Some("数列の軌道（複素平面）".into()));
    } else if let Some(said) = crate::discrete::letters::sequence_again(&head, &row.lhs, &row.rhs, first, params) {
        crate::expand::mark_def_line(name, Some(format!("数列の点。{said}")));
    }
    Ok(Some(Plot::Points { points, line: complex, sequence: Some(SequencePoints { head, terms }) }))
}

/// 座標を使う漸化式だけの行の脱出時間の図（文書 21 の D13）: `@escape(name_(first), 100)` の行と同じ図と、読み方の行。
/// ほかの行がこの数列を使う（画面が `fractal_defs` で知らせる）とき・脱出時間の規則にできない形（項の添字 n を使う・場合分けなど）なら None
fn auto_escape(name: &str, first: i64, params: &Params, space: &Space) -> Option<Plot> {
    if crate::fractal::used_by_other_rows(name) {
        return None;
    }
    let plot = crate::fractal::escape_line(&format!("@escape({name}_({first}),{AUTO_ESCAPE_STEPS})"), params, space).ok()?;
    crate::ellipsis::record(crate::ellipsis::Reading {
        shape: crate::ellipsis::Shape::Convention,
        latex: format!(r"\text{{脱出時間の図（{AUTO_ESCAPE_STEPS} 回）として描きました}}"),
        rewritten: String::new(),
    });
    Some(plot)
}

/// 点の漸化式の行が描く項の数
const VECTOR_TERMS: usize = 101;

/// D13 の自動の脱出時間の図の回数（`escape(z_0, 100)` と同じ）
const AUTO_ESCAPE_STEPS: u32 = 100;

/// 終わりの無いリストだけの行 `[1, 4, 9, …]` を、数列の行と同じ点 (k, a_k) にする（文書 19 の D10。k は横の表示範囲の中の整数で、
/// 始まりの番号 k₀ 以上。2,000 点まで）。要素が数でない（座標・文字を含む）リストは、ほかの道（誤り）に任せる
fn infinite_list_line(source: &str, params: &Params) -> Result<Option<Plot>, String> {
    if !source.contains('…') && !source.contains("...") && !source.contains('⋯') {
        return Ok(None);
    }
    let Ok(Expr::List(items, ..)) = parse_with(source, &crate::expand::names()) else { return Ok(None) };
    let is_dots = |e: &Expr| matches!(e, Expr::Op { op, args } if op == "ellipsis" && args.is_empty());
    let Some((last, before)) = items.split_last() else { return Ok(None) };
    if !is_dots(last) || before.iter().any(is_dots) {
        return Ok(None);
    }
    let mut values = Vec::with_capacity(before.len());
    for it in before {
        let Ok(prog) = Program::compile_with(it, &[], params) else { return Ok(None) };
        let mut out = [C::new(0.0, 0.0)];
        prog.eval_batch(&[], &mut out);
        let v = crate::eval::as_real(out[0]);
        if !v.is_finite() {
            return Ok(None);
        }
        crate::expand::note_params(prog.used_params());
        values.push(v);
    }
    let rule = crate::ellipsis::infinite_list(&values)?;
    let (lo, hi) = crate::expand::view_x();
    let from = (lo.ceil() as i64).max(rule.k0);
    let to = (hi.floor() as i64).min(from.saturating_add(1999));
    let points: Vec<[f64; 3]> = (from..=to).map(|k| [k as f64, rule.value(k), 0.0]).filter(|p| p[1].is_finite()).collect();
    crate::expand::set_kind("数列の点（… のリスト）".into());
    Ok(Some(Plot::Points { points, line: false, sequence: None }))
}

/// 数列の値を描画座標に変換する前の添字と値。
pub struct SequencePoints {
    head: crate::expand::SequenceHead,
    terms: Vec<(i64, C)>,
}

impl SequencePoints {
    pub(crate) fn table(&self, params: &Params) -> Vec<f64> {
        self.terms.iter().flat_map(|(k, v)| {
            let argument = self.head.argument_at(*k, params).map_or(f64::NAN, |n| n as f64);
            [*k as f64, v.re, v.im, argument]
        }).collect()
    }
}

fn cobweb_line(source: &str, params: &Params) -> Result<Plot, String> {
    let expr = parse_with(source, &crate::expand::names()).map_err(|e| e.to_string())?;
    let Expr::Op { op, args } = expr else { return Err("階段図は単独の式の行に書いてください".into()) };
    if op != "cobweb" {
        return Err("階段図は cobweb(a_1, 12) の形で書いてください".into());
    }
    let terms = match args.as_slice() {
        [start, steps] => crate::expand::cobweb_terms(start, steps, params)?,
        [Expr::Var(f), start, steps] => crate::expand::cobweb_of(f, start, steps, params)?,
        _ => return Err("階段図は cobweb(a_1, 12)（数列の開始項と反復回数）か cobweb(f, 0.5, 12)（関数・始まりの値・反復回数）の形で書いてください".into()),
    };
    let mut points = Vec::with_capacity(2 * terms.len() - 1);
    points.push([terms[0], terms[0], 0.0]);
    for pair in terms.windows(2) {
        if pair[0] != pair[1] {
            points.push([pair[0], pair[1], 0.0]);
            points.push([pair[1], pair[1], 0.0]);
        }
    }
    let line = points.len() > 1;
    crate::expand::set_kind(if args.len() == 3 { format!("階段図（{} 回の反復）", terms.len() - 1) } else { format!("数列の階段図（{} 回の反復）", terms.len() - 1) });
    Ok(Plot::Points { points, line, sequence: None })
}

/// 辺の貼り合わせ `@surface(97, 98, -97, -98)`（文書 1 の U1。画面の `\operatorname{surface}\left(aba^{-1}b^{-1}\right)`）。
/// 引数は辺の文字の文字コードで、逆向きの辺は負。$\chi$・向き付け可能か・分類の名前を説明に出す。
/// `draw` があれば、分類した曲面の標準の形（[`surface_model`]）を陰関数で描く（式の ⚙ の「標準の形を描く」。
/// 切ると画面が `@surfacetext(…)` で送り、説明だけにする）
fn surface_line(source: &str, draw: Option<(&Params, &Space)>) -> Result<Plot, String> {
    let usage = "surface の中は aba^{-1}b^{-1} のような、辺の文字（逆向きは ^{-1}）の並びで書いてください";
    let inner = source.trim().strip_prefix("@surface").map(str::trim).and_then(|s| s.strip_prefix('(')).and_then(|s| s.strip_suffix(')')).ok_or(usage)?;
    let word = inner
        .split(',')
        .map(|t| {
            let k: i64 = t.trim().parse().map_err(|_| usage)?;
            let c = char::from_u32(k.unsigned_abs() as u32).filter(|c| c.is_alphabetic()).ok_or(usage)?;
            Ok((c, k < 0))
        })
        .collect::<Result<Vec<_>, &str>>()?;
    let g = crate::topology::classify(&word)?;
    let text: String = word.iter().map(|&(c, inv)| if inv { format!("{c}⁻¹") } else { c.to_string() }).collect();
    let orient = if g.orientable { "向き付け可能" } else { "向き付け不可" };
    let kind = format!(
        "辺の貼り合わせ {text}: {} · χ = {} · {orient}（頂点 V = {}・辺 E = {}・面 F = {}）",
        g.name(),
        g.chi.to_string().replace('-', "−"),
        g.v,
        g.e,
        g.f
    );
    let Some((params, space)) = draw else {
        crate::expand::set_kind(kind);
        return Ok(Plot::Multi(Vec::new()));
    };
    let Some((model, what)) = surface_model(&g, &space.shown()) else {
        crate::expand::set_kind(format!("{kind}（この曲面の標準の形は 3 次元では自分と何度も交わるので、図は描きません）"));
        return Ok(Plot::Multi(Vec::new()));
    };
    let plot = compile_with(&model, params, space)?;
    crate::expand::set_kind(format!("{kind} · 図は{what}"));
    Ok(plot)
}

/// 分類した閉曲面の標準の形の陰関数（文字列）と、その説明。座標の名前は `n`（表示中の横・奥・縦）。
/// - 球: 半径 2
/// - 穴 g 個のトーラス（g ≤ 6）: 大きい半径 1・管の太さ 0.35 のトーラスを x の向きに 2.3 ずつ並べ、
///   なめらかな最小（コーヒーカップのサンプルと同じ多項式の形）でつなぐ。$-k \ln \sum_i e^{-d_i / k}$ は、光線の区間演算で
///   区間が広がりすぎて詰めきれず、画面が止まった
/// - 射影平面: クロスキャップ $4X^2(X^2+Y^2+Z^2+Z) + Y^2(Y^2+Z^2-1) = 0$（2 倍に拡大。自分と交わる線分と、つぶれた 2 点がある）
/// - クラインの壺: 3 次元に入れた形の陰関数（$R = X^2+Y^2+Z^2$ で $(R+2Y-1)\left((R-2Y-1)^2-8Z^2\right)+16XZ(R-2Y-1) = 0$。1.5 倍に拡大）
/// - それ以外（穴 7 個以上・クロスキャップ 3 個以上）: None
fn surface_model(g: &crate::topology::Glued, n: &[String; 3]) -> Option<(String, String)> {
    let [x, y, z] = n;
    let scaled = |a: f64| (format!("({x}/{a})"), format!("({y}/{a})"), format!("({z}/{a})"));
    if g.orientable {
        let genus = (2 - g.chi) / 2;
        if genus == 0 {
            return Some((format!("{x}^2 + {y}^2 + {z}^2 = 4"), "球（半径 2）".into()));
        }
        if genus > 6 {
            return None;
        }
        let torus = |c: f64| format!("(sqrt((sqrt(({x} - ({c}))^2 + {y}^2) - 1)^2 + {z}^2) - 0.35)");
        let centers: Vec<f64> = (0..genus).map(|k| (k as f64 - (genus - 1) as f64 / 2.0) * 2.3).collect();
        // なめらかな最小 min(a, b) − max(0.3 − |a − b|, 0)² / 1.2 を左から重ねる。文字列は倍々に長くなるが、
        // 同じ部分式は命令列で 1 つにまとまるので、計算の量は個数に比例する（g = 6 で 3 万字ほど）
        let smin = |a: String, b: String| format!("(min({a}, {b}) - max(0.3 - abs({a} - {b}), 0)^2/1.2)");
        let src = format!("{} = 0", centers.iter().map(|&c| torus(c)).reduce(smin).unwrap_or_default());
        let what = if genus == 1 { "トーラス".to_string() } else { format!("トーラス {genus} 個を横に並べてつないだ形") };
        return Some((src, what));
    }
    match 2 - g.chi {
        1 => {
            let (a, b, c) = scaled(2.0);
            Some((format!("4{a}^2 ({a}^2 + {b}^2 + {c}^2 + {c}) + {b}^2 ({b}^2 + {c}^2 - 1) = 0"), "クロスキャップ（3 次元では自分と交わる）".into()))
        }
        2 => {
            let (a, b, c) = scaled(0.65);
            let r = format!("({a}^2 + {b}^2 + {c}^2)");
            Some((
                format!("({r} + 2{b} - 1) (({r} - 2{b} - 1)^2 - 8{c}^2) + 16{a}{c} ({r} - 2{b} - 1) = 0"),
                "クラインの壺（3 次元では自分と交わる）".into(),
            ))
        }
        _ => None,
    }
}

/// 管 `@tube(γ, r)`・絡み数 `@lk(γ₁, γ₂)`（文書 1 の U3。画面の `\operatorname{tube}`・`\operatorname{lk}`）。
/// γ は媒介変数 t の 3 次元の組 (x(t), y(t), z(t))。管の γ にはリストを使える（リストの要素ごとに 1 本の管）。
/// 点は作るとき（lib.rs の build）に、行の t の範囲で計算する
fn knot_line(source: &str, params: &Params, space: &Space) -> Result<Plot, String> {
    let expr = parse_with(source, &crate::expand::names()).map_err(|e| e.to_string())?;
    let Expr::Op { op, args } = expr else { return Err("tube(γ, r) か lk(γ₁, γ₂) の形で書いてください".into()) };
    let usage = match op.as_str() {
        "tube" => "管は tube(γ, r)（γ は t の曲線 (x(t), y(t), z(t))、r は管の半径）の形で書いてください",
        _ => "絡み数は lk(γ₁, γ₂)（γ₁・γ₂ は t の閉じた曲線 (x(t), y(t), z(t))）の形で書いてください",
    };
    let [first, second] = args.as_slice() else { return Err(usage.into()) };
    // 曲線: 組を媒介変数表示としてコンパイルし、t の曲線であることを確かめる
    let curve = |e: &Expr| -> Result<Vec<Vec<Program>>, String> {
        let Expr::Tuple(items) = crate::expand::expand(&crate::tube::at_t(e), params)? else { return Err(usage.into()) };
        // 管・絡み数は 3 次元の中の曲線（2 つなら z = 0 の平面の曲線）。4 つ目以降の座標は 0（断面の値ではない）
        if !(2..=3).contains(&items.len()) {
            return Err(format!("{usage}（曲線は 3 次元の組にしてください）"));
        }
        let plot = parametric(items, params, space);
        let _ = take_last_shape();
        match plot? {
            Plot::Curve { sets, vars } if vars == ["t"] => Ok(sets),
            _ => Err(format!("{usage}（曲線は媒介変数 t だけの式にしてください）")),
        }
    };
    if op == "tube" {
        let sets = curve(first)?;
        let p = Program::compile_with(&crate::expand::expand(second, params)?, &[], params).map_err(|err| crate::eval::param_error(err, || "管の半径 r は、数とパラメータだけで書いてください".to_string()))?;
        crate::expand::note_params(p.used_params());
        let mut o = [C::new(0.0, 0.0)];
        p.eval_batch(&[], &mut o);
        let radius = o[0].re;
        if o[0].im.abs() > 1e-12 || !(radius.is_finite() && radius > 0.0) {
            return Err("管の半径 r は正の数にしてください".into());
        }
        return Ok(Plot::Knot(Box::new(crate::tube::Knot { sets, var: "t".into(), kind: crate::tube::KnotKind::Tube { radius } })));
    }
    let (a, b) = (curve(first)?, curve(second)?);
    if a.len() != 1 || b.len() != 1 {
        return Err("絡み数の曲線には、リストを使えません（1 本ずつ書いてください）".into());
    }
    let sets = a.into_iter().chain(b).collect();
    Ok(Plot::Knot(Box::new(crate::tube::Knot { sets, var: "t".into(), kind: crate::tube::KnotKind::Link })))
}

/// アポロニウスのガスケット `@apollonius(n)`（外の円の曲率 −1、中の円 2, 2, 3）・`@apollonius(k₁, k₂, k₃, n)`（文書 3 の Y2）。
/// 円の線を点の列（円ごとに NaN で区切る）で描く。外の円の半径の 10⁻⁴ より小さい円は入れない
fn apollonius_line(source: &str, params: &Params) -> Result<Plot, String> {
    let usage = "アポロニウスのガスケットは apollonius(n) か apollonius(k₁, k₂, k₃, n)（k₁ は外の円の曲率で負、n は深さ）の形で書いてください";
    let expr = parse_with(source, &crate::expand::names()).map_err(|e| e.to_string())?;
    let Expr::Op { op, args } = expr else { return Err(usage.into()) };
    if op != "apollonius" {
        return Err(usage.into());
    }
    let value = |e: &Expr| -> Result<f64, String> {
        let p = Program::compile_with(&crate::expand::expand(e, params)?, &[], params).map_err(|_| usage.to_string())?;
        let mut o = [C::new(0.0, 0.0)];
        p.eval_batch(&[], &mut o);
        if o[0].im != 0.0 || !o[0].re.is_finite() {
            return Err(usage.into());
        }
        Ok(o[0].re)
    };
    let vals = args.iter().map(value).collect::<Result<Vec<_>, _>>()?;
    let (k, n) = match vals.as_slice() {
        [n] => ([-1.0, 2.0, 2.0], *n),
        [k1, k2, k3, n] => ([*k1, *k2, *k3], *n),
        _ => return Err(usage.into()),
    };
    if n < 0.0 || n.fract() != 0.0 || n > 20.0 {
        return Err("apollonius の深さ n は 0〜20 の整数にしてください".into());
    }
    let outer = -1.0 / k[0];
    let (circles, _) = crate::apollonius::gasket(k[0], k[1], k[2], n as usize, 1e-4 * outer)?;
    crate::expand::set_kind(format!("アポロニウスのガスケット（深さ {n}・円 {} 個）", circles.len()));
    Ok(Plot::Points { points: crate::apollonius::outline(&circles), line: true, sequence: None })
}

thread_local! {
    /// 周転円を半径の大きい順に並べるか（[`crate::epicycles_style`]。次の `plot` の 1 回だけ。既定は大きい順）
    static EPICYCLES_BY_SIZE: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

/// 周転円の並べ方（`true`: $c_0$ の後は半径の大きい順、`false`: $k = 1, -1, 2, -2, \dots$ の順。文書 4 の D14）
pub fn set_epicycles_order(by_size: bool) {
    EPICYCLES_BY_SIZE.with(|c| c.set(by_size));
}

/// 周転円 `@epicycles(γ, N, τ)`（文書 4 の E1）。$\gamma$ は $t$ の複素数の式・組 $(x(t), y(t))$・点のリスト（閉じた折れ線）のどれか。
/// 係数は $t_j = 2\pi j/M$（$M = 1024$）の標本の FFT
fn epicycles_line(source: &str, params: &Params) -> Result<Plot, String> {
    let by_size = EPICYCLES_BY_SIZE.with(|c| c.replace(true));
    let usage = "周転円は epicycles(γ, N, τ)（γ は t の閉じた曲線か点のリスト、N は円の数、τ は今の時刻）の形で書いてください";
    let expr = parse_with(source, &crate::expand::names()).map_err(|e| e.to_string())?;
    let Expr::Op { op, args } = expr else { return Err(usage.into()) };
    let [gamma, n, tau] = args.as_slice() else { return Err(usage.into()) };
    if op != "epicycles" {
        return Err(usage.into());
    }
    let number = |e: &Expr, what: &str| -> Result<f64, String> {
        let p = Program::compile_with(&crate::expand::expand(e, params)?, &[], params).map_err(|err| crate::eval::param_error(err, || format!("{what}は、数とパラメータだけで書いてください")))?;
        crate::expand::note_params(p.used_params());
        let mut o = [C::new(0.0, 0.0)];
        p.eval_batch(&[], &mut o);
        if o[0].im.abs() > 1e-12 || !o[0].re.is_finite() {
            return Err(format!("{what}は実数にしてください"));
        }
        Ok(o[0].re)
    };
    let n = number(n, "周転円の数 N")?;
    if (n - n.round()).abs() > 1e-9 || !(1.0..=crate::fourier::MAX_TERMS as f64).contains(&n.round()) {
        return Err(format!("周転円の数 N は 1〜{} の整数にしてください", crate::fourier::MAX_TERMS));
    }
    let tau = number(tau, "周転円の時刻 τ")?;
    let m = crate::fourier::EPICYCLE_SAMPLES;
    let samples = epicycle_samples(&crate::expand::expand(gamma, params)?, params, m)?;
    let e = crate::fourier::epicycles(&samples, n.round() as usize, by_size);
    let error = crate::fourier::max_error(&e, &samples);
    crate::expand::add_note(&crate::fourier::epicycles_note(&e, m, error));
    let full = e.resolution();
    let tau_c = tau.clamp(0.0, 2.0 * std::f64::consts::PI);
    let part = ((full as f64 * tau_c / (2.0 * std::f64::consts::PI)).ceil() as usize).max(1);
    let curve = crate::fourier::trace(&e, 0.0, tau_c, part);
    // 薄い色の全体の曲線は、まだ描いていない t ∈ [τ, 2π] だけ（[0, τ] は本体の線。重ねると本体が薄い色に隠れる）
    let rest = ((full as f64 * (1.0 - tau_c / (2.0 * std::f64::consts::PI))).ceil() as usize).max(1);
    let mut extra = crate::fourier::trace(&e, tau_c, 2.0 * std::f64::consts::PI, rest);
    extra.extend([f32::NAN; 3]);
    let (lines, pen) = crate::fourier::arms(&e, tau);
    extra.extend(lines);
    extra.extend(crate::origin::xy32(pen[0], pen[1]));
    extra.extend([f32::NAN; 3]);
    let order = if by_size { "半径の大きい順" } else { "k の順" };
    Ok(Plot::Epicycles { curve, extra, label: format!("周転円（{} 個・{order}）", e.circles()) })
}

/// 周転円の $\gamma$ を $t_j = 2\pi j/m$ の複素数の標本にする
fn epicycle_samples(gamma: &Expr, params: &Params, m: usize) -> Result<Vec<C>, String> {
    let ts: Vec<f64> = (0..m).map(|j| 2.0 * std::f64::consts::PI * j as f64 / m as f64).collect();
    let run = |e: &Expr| -> Result<Vec<C>, String> {
        let p = Program::compile_with(e, &["t"], params).map_err(|e| format!("周転円の曲線は t の式で書いてください（{e}）"))?;
        crate::expand::note_params(p.used_params());
        let mut o = vec![C::new(0.0, 0.0); m];
        p.eval_batch(&[&ts], &mut o);
        Ok(o)
    };
    let point = |e: &Expr| -> Result<[f64; 2], String> {
        let Expr::Tuple(xy) = e else { return Err("周転円の点のリストは [(x₁, y₁), (x₂, y₂), …] の形で書いてください".into()) };
        let [x, y] = xy.as_slice() else { return Err("周転円の点は 2 次元 (x, y) にしてください".into()) };
        let mut v = [0.0; 2];
        for (k, c) in [x, y].into_iter().enumerate() {
            let p = Program::compile_with(c, &[], params).map_err(|err| crate::eval::param_error(err, || "周転円の点の座標は、数とパラメータだけで書いてください".to_string()))?;
            crate::expand::note_params(p.used_params());
            let mut o = [C::new(0.0, 0.0)];
            p.eval_batch(&[], &mut o);
            if o[0].im.abs() > 1e-12 || !o[0].re.is_finite() {
                return Err("周転円の点の座標は実数にしてください".into());
            }
            v[k] = o[0].re;
        }
        Ok(v)
    };
    let samples = match gamma {
        Expr::List(items, ..) => {
            let pts = items.iter().map(point).collect::<Result<Vec<_>, _>>()?;
            crate::fourier::resample_polygon(&pts, m)?
        }
        Expr::Tuple(xy) => {
            let [x, y] = xy.as_slice() else { return Err("周転円の曲線の組は 2 次元 (x(t), y(t)) にしてください".into()) };
            let (xs, ys) = (run(x)?, run(y)?);
            if xs.iter().chain(&ys).any(|c| c.im.abs() > 1e-9 * c.re.abs().max(1.0)) {
                return Err("周転円の曲線の組 (x(t), y(t)) の成分は実数にしてください".into());
            }
            xs.iter().zip(&ys).map(|(x, y)| C::new(x.re, y.re)).collect()
        }
        e => run(e)?,
    };
    if samples.iter().any(|c| !(c.re.is_finite() && c.im.is_finite())) {
        return Err("周転円の曲線に、値の無い時刻（0 ≤ t < 2π の中）があります".into());
    }
    Ok(samples)
}

thread_local! {
    /// 今の `plot` が 2D 表示か（[`set_flat_view`]。集合の書き方の 2D の領域を、像集合でなく所属の式で描く。文書 11 の BD2）
    static FLAT_VIEW: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// 今の `plot` が 2D 表示か（`lib.rs` の `plot` が、コンパイルの前に入れる）
pub fn set_flat_view(flat: bool) {
    FLAT_VIEW.with(|f| f.set(flat));
}

pub(crate) fn flat_view() -> bool {
    FLAT_VIEW.with(|f| f.get())
}

thread_local! {
    /// 極小曲面の格子を極 $z = u e^{iv}$ にするか（[`crate::weierstrass_style`]。次の `plot` の 1 回だけ）
    static WEIERSTRASS_POLAR: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// 次の `plot` の極小曲面の格子を、極 $z = u e^{iv}$ にする（`lib.rs` の `weierstrass_style`）
pub fn set_weierstrass_polar(polar: bool) {
    WEIERSTRASS_POLAR.with(|p| p.set(polar));
}

/// 極小曲面 `@weierstrass(f, g)`（$f, g$ は $z$ の式。文書 4 の J0・D10）。$z = u + iv$（⚙ で $u e^{iv}$）、範囲は媒介変数 u, v の欄
fn weierstrass_line(source: &str, params: &Params, space: &Space) -> Result<Plot, String> {
    let usage = "極小曲面は weierstrass(f, g)（f, g は z の式。例: weierstrass(1, z) でエンネパー）の形で書いてください";
    let polar = WEIERSTRASS_POLAR.with(|p| p.replace(false));
    if space.dims != 3 {
        return Err("極小曲面（weierstrass）は 3 次元で使えます".into());
    }
    let expr = parse_with(source, &crate::expand::names()).map_err(|e| e.to_string())?;
    let Expr::Op { op, args } = expr else { return Err(usage.into()) };
    let [f, g] = args.as_slice() else { return Err(usage.into()) };
    if op != "weierstrass" {
        return Err(usage.into());
    }
    let (f, g) = (crate::expand::expand(f, params)?, crate::expand::expand(g, params)?);
    for e in [&f, &g] {
        let mut used = Vec::new();
        e.collect_vars(&mut used);
        if let Some(v) = used.iter().find(|v| v.as_str() != "z" && !params.contains_key(v.as_str())) {
            return Err(format!("weierstrass の f, g には z とパラメータだけを使ってください（{v} が決まっていません）"));
        }
    }
    // 説明は書いた文字のまま（f, g を最上位のカンマで分ける）
    let rest = source.trim().trim_start_matches("@weierstrass").trim();
    let inner = rest.strip_prefix('(').and_then(|r| r.strip_suffix(')')).unwrap_or(rest);
    let mut depth = 0i32;
    let cut = inner.char_indices().find(|&(_, ch)| {
        match ch {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ => {}
        }
        ch == ',' && depth == 0
    });
    let label = match cut {
        Some((k, _)) => format!("f = {}, g = {}", inner[..k].trim(), inner[k + 1..].trim()),
        None => String::new(),
    };
    let w = crate::weierstrass::build(&f, &g, params, polar, label)?;
    Ok(Plot::Weierstrass(Box::new(w)))
}

thread_local! {
    /// 写像の行の格子（極か・本数。[`crate::conformal_style`]。次の `plot` の 1 回だけ）
    static CONFORMAL_STYLE: std::cell::Cell<(bool, u32)> = const { std::cell::Cell::new((false, 16)) };
}

/// 次の `plot` の写像の行の格子を決める（`lib.rs` の `conformal_style`）。`lines` は範囲を何等分するか
pub fn set_conformal_style(polar: bool, lines: u32) {
    CONFORMAL_STYLE.with(|p| p.set((polar, lines)));
}

/// 等角写像の行 `@conformal(f)`（`z ↦ f(z)` から。文書 4 の C0・D1）。$f$ は $z$ とパラメータの式
fn conformal_line(source: &str, params: &Params) -> Result<Plot, String> {
    let usage = "写像の行は z ↦ f(z) の形で書いてください";
    let (polar, lines) = CONFORMAL_STYLE.with(|p| p.replace((false, 16)));
    let expr = parse_with(source, &crate::expand::names()).map_err(|e| e.to_string())?;
    let Expr::Op { op, args } = expr else { return Err(usage.into()) };
    let [f] = args.as_slice() else { return Err(usage.into()) };
    if op != "conformal" {
        return Err(usage.into());
    }
    let f = crate::expand::expand(f, params)?;
    let mut used = Vec::new();
    f.collect_vars(&mut used);
    if let Some(v) = used.iter().find(|v| v.as_str() != "z" && !params.contains_key(v.as_str())) {
        return Err(format!("写像の式には z とパラメータだけを使ってください（{v} が決まっていません）"));
    }
    // 説明は書いた文字のまま
    let rest = source.trim().trim_start_matches("@conformal").trim();
    // 全体を囲む括弧を外す（変換で付いた ((1)/(z)) → (1)/(z)）
    let mut label = rest;
    while let Some(inner) = label.strip_prefix('(').and_then(|r| r.strip_suffix(')')) {
        let mut depth = 0i32;
        let closes_early = inner.chars().any(|ch| {
            depth += match ch {
                '(' => 1,
                ')' => -1,
                _ => 0,
            };
            depth < 0
        });
        if closes_early {
            break;
        }
        label = inner.trim();
    }
    // 変換で付いた括弧を少し外す（z^(2) → z^2）
    let mut label = label.to_string();
    for d in 0..10 {
        label = label.replace(&format!("^({d})"), &format!("^{d}"));
    }
    let c = crate::conformal::build(&f, params, polar, lines as usize, label)?;
    Ok(Plot::Conformal(Box::new(c)))
}

thread_local! {
    /// 線形写像の行の格子の間隔と「順に写す」（[`crate::linear_style`]。`plot` のたびに入れ直す）
    static LINEAR_STYLE: std::cell::Cell<(f64, bool)> = const { std::cell::Cell::new((0.0, false)) };
}

/// 次の `plot` の線形写像の行の格子の間隔（0 以下なら 1）と「順に写す」（LX7）を決める（`lib.rs` の `linear_style`）
pub fn set_linear_style(step: f64, staged: bool) {
    LINEAR_STYLE.with(|p| p.set((step, staged)));
}

/// 線形写像の行 `@linear(A)`（`\vec{x}\mapsto A\vec{x}` から。文書 14 の LX1・D1）。$A$ は数とパラメータの $2 \times 2$・$3 \times 3$（LX6）・
/// $3 \times 2$・$2 \times 3$（LX6・D9）の行列の式（3 次元の行列を 2D 表示で描かないのは `lib.rs` の `linear_built`）。
/// $x, y, z$ をそのまま表示しているときだけ描く（ほかは説明だけ。`Plot::Arrows` と同じ条件）
fn linear_line(source: &str, params: &Params, space: &Space) -> Result<Plot, String> {
    let (step, staged) = LINEAR_STYLE.with(|p| p.get());
    let map = linear_map_of(source, params, staged)?;
    if space.axes != [0, 1, 2] || space.rotation_matrix().is_some() || space.complex_coords {
        let kind = Plot::Linear { map: Box::new(map), step }.kind_label();
        crate::expand::set_kind(format!("{kind}（線形写像の図は、x, y, z を表示しているときに描けます）"));
        return Ok(Plot::Multi(Vec::new()));
    }
    Ok(Plot::Linear { map: Box::new(map), step })
}

/// 線形写像の行 `@linear(…)` の行列（段に分けたもの）だけを作る。[`linear_line`] と同じ読み方（括弧でくくった積の因子の数・「順に写す」）で、
/// 表示の条件・部品・文は見ない（文書 18 の PP8: 小窓の点を動かしている間、画面のスレッドで鍵だけを作り直す。`lib.rs` の `linear_keys_now`）
pub fn linear_map_of(source: &str, params: &Params, staged: bool) -> Result<crate::linear_map::LinearMap, String> {
    let usage = "線形写像の行は x ↦ A x の形（右辺は 行列 × 同じベクトル）で書いてください";
    let expr = parse_with(source, &crate::expand::names()).map_err(|e| e.to_string())?;
    let Expr::Op { op, args } = expr else { return Err(usage.into()) };
    let [a] = args.as_slice() else { return Err(usage.into()) };
    if op != "linear" {
        return Err(usage.into());
    }
    crate::linear_map::from_expr_grouped(a, params, staged, linear_lead(source))
}

/// 線形写像の行 `@linear(…)` の行列の式が、括弧でくくった積で始まる `(A B) C`・`(A B)` なら、その括弧の中の因子の数（LX7）。
/// 構文木では括弧が消え、`(A B) C` と `A B C` が同じ形になるので、元の文字から数える（括弧の後が `^` ならべきの底なので 0）
fn linear_lead(source: &str) -> usize {
    let Some(inner) = source.trim().strip_prefix("@linear").map(str::trim_start).and_then(|s| s.strip_prefix('(')) else { return 0 };
    let inner = inner.trim_start();
    if !inner.starts_with('(') {
        return 0;
    }
    let mut depth = 0i32;
    for (i, c) in inner.char_indices() {
        match c {
            '(' | '[' | '⟦' | '{' => depth += 1,
            ')' | ']' | '⟧' | '}' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            let after = inner[i + c.len_utf8()..].trim_start();
            if after.starts_with('^') || after.starts_with('_') || after.starts_with('\'') {
                return 0;
            }
            return parse_with(&inner[1..i], &crate::expand::names()).map_or(0, |g| crate::linear_map::product_len(&g));
        }
    }
    0
}

fn orbit_line(source: &str, params: &Params) -> Result<Plot, String> {
    let usage = "軌道は orbit(a_0, 24) や orbit(a_0, b_0, 24) のように、1〜3 個の開始項と反復回数を書いてください";
    let expr = parse_with(source, &crate::expand::names()).map_err(|e| e.to_string())?;
    let Expr::Op { op, args } = expr else { return Err(usage.into()) };
    let Some((steps, starts)) = args.split_last() else { return Err(usage.into()) };
    let dots = op == "orbitpoints";
    let (mut points, dims, complex) = match starts {
        [matrix, Expr::Tuple(initial)] if (2..=3).contains(&initial.len()) => {
            (crate::expand::matrix_orbit(matrix, initial, steps, dots, params)?, initial.len(), false)
        }
        starts if (1..=3).contains(&starts.len()) => {
            let (points, complex) = crate::expand::orbit_points(starts, steps, dots, params)?;
            (points, starts.len(), complex)
        }
        _ => return Err(usage.into()),
    };
    let steps = points.len() - 1;
    let label = if dots { "数列の軌道の点" } else { "数列の軌道" };
    let plane = if complex { "複素平面".into() } else { format!("{dims} 次元") };
    crate::expand::set_kind(format!("{label}（{plane}・{steps} 回の反復）"));
    if dots {
        return Ok(Plot::Points { line: false, points, sequence: None });
    }
    points.dedup();
    if points.len() == 1 {
        return Ok(Plot::Points { line: false, points, sequence: None });
    }
    let last = *points.last().unwrap();
    if dims == 1 && !complex {
        // 数直線上の移動を、行きは上、戻りは下の弧で表示する。
        points = points.windows(2).flat_map(|pair| {
            let [a, b] = [pair[0][0], pair[1][0]];
            (0..=12).map(move |j| {
                let t = f64::from(j) / 12.0;
                [a + (b - a) * t, (b - a) * t * (1.0 - t), 0.0]
            }).chain(std::iter::once([f64::NAN; 3]))
        }).collect();
    } else {
        points.push([f64::NAN; 3]);
    }
    points.push(last);
    Ok(Plot::Points { line: true, points, sequence: None })
}

fn recurrence_line(source: &str, params: &Params) -> Result<Plot, String> {
    let usage = "リカレンスネットワークは recurrence(a_0, 32, 0.1) のように、開始項・項数・距離を書いてください";
    let expr = parse_with(source, &crate::expand::names()).map_err(|e| e.to_string())?;
    let Expr::Op { args, .. } = expr else { return Err(usage.into()) };
    let [start, count, distance] = args.as_slice() else { return Err(usage.into()) };
    let (nodes, distance) = crate::expand::recurrence_nodes(start, count, distance, params)?;
    let mut points = Vec::new();
    let mut edges = 0;
    for (i, &a) in nodes.iter().enumerate() {
        points.extend([a, [f64::NAN; 3]]);
        for &b in &nodes[i + 1..] {
            if (a[1] - b[1]).hypot(a[2] - b[2]) <= distance {
                // 同じ値に戻る辺も重ならないよう、添字の間隔に応じた弧にする。
                points.extend((0..=8).map(|j| {
                    let t = f64::from(j) / 8.0;
                    let dx = b[0] - a[0];
                    [a[0] + dx * t, a[1] + (b[1] - a[1]) * t + 0.6 * dx * t * (1.0 - t), a[2] + (b[2] - a[2]) * t]
                }));
                points.push([f64::NAN; 3]);
                edges += 1;
            }
        }
    }
    crate::expand::set_kind(format!("リカレンスネットワーク（{} 頂点・{edges} 辺）", nodes.len()));
    Ok(Plot::Points { line: true, points, sequence: None })
}

fn bifurcation_line(source: &str, params: &Params) -> Result<Plot, String> {
    let usage = "分岐図は bifurcation(f, 0.2, 2.5, 4) のように、二変数関数 f(x,r)・初期値・パラメータの下限と上限を書いてください";
    let expr = parse_with(source, &crate::expand::names()).map_err(|e| e.to_string())?;
    let Expr::Op { args, .. } = expr else { return Err(usage.into()) };
    let [Expr::Var(map), start, lo, hi] = args.as_slice() else { return Err(usage.into()) };
    let points = crate::expand::bifurcation_points(map, start, lo, hi, params)?;
    crate::expand::set_kind(format!("分岐図（{} 点）", points.len()));
    Ok(Plot::Points { line: false, points, sequence: None })
}

/// 常微分方程式（[`Plot::Ode`]）
#[derive(Debug, Clone)]
pub struct Ode {
    /// 状態の各成分の右辺（変数は `vars`）
    pub rhs: Vec<Program>,
    /// 状態の名前と、最後に独立変数（`t` か、1 本の形では横の座標）
    pub vars: Vec<String>,
    /// 状態の成分ごとに、点のどの座標に入れるか（導関数の成分は None）
    pub coords: Vec<Option<usize>>,
    /// 初期値の組
    pub inits: Vec<Vec<f64>>,
    /// 1 本の形なら (独立変数の座標, 未知関数の座標)
    pub one: Option<(usize, usize)>,
    /// 初期値で使ったパラメータ
    pub uses: Vec<String>,
    /// 初期時刻（欄の値。#131）。None なら 0（`legacy` なら前の規則: 範囲に 0 があれば 0、無ければ範囲の始まり）
    pub t0: Option<f64>,
    /// 初期時刻の欄が無かった前の保存データ
    pub legacy: bool,
    /// ポアンカレ断面（文書 4 の B6。⚙ の欄）。周期の断面の t0 は解くときに初期時刻を入れる
    pub section: Option<crate::section::Spec>,
    /// 境界値問題（#168）なら、撃ち込み法の答えの説明（説明に足す文）。`inits` は見つかった始点の初期値、`t0` は始点
    pub boundary: Option<String>,
    /// 行に書いた独立変数の範囲（無い側は ±∞）
    pub span: Option<(f64, f64)>,
    /// 右辺の分母（変数は `rhs` と同じ）。解に沿って 0 を通る所で、解の線を終える（[`crate::ode_edges`]）
    pub barriers: Vec<Program>,
}

/// 状態の名前: 0 階は座標の名前そのもの、j 階の導関数は `#x1` のような書けない名前
fn state_name(c: &str, j: u8) -> String {
    if j == 0 {
        c.to_string()
    } else {
        format!("#{c}{j}")
    }
}

/// 常微分方程式の行の条件 `y(0) = 0.5`・`y'(1) = 0`（#168）: 未知関数の名前・階・点・値
struct OdeCondition {
    name: String,
    order: u8,
    at: Expr,
    value: Expr,
}

/// 連鎖が条件 `u(a) = v`・`u'(a) = v` なら、その中身。構文木では暗黙の掛け算 `u · a = v`（`u` は座標）で、
/// `a`・`v` は座標もプライムも含まない（`y(1-y)` は掛け算のまま）
fn ode_condition(c: &crate::parser::Chain, is_coord: &dyn Fn(&str) -> bool) -> Option<OdeCondition> {
    if c.rels != [Rel::Eq] {
        return None;
    }
    let Expr::Bin(BinOp::Mul, head, at) = &c.exprs[0] else { return None };
    let (name, order) = match &**head {
        Expr::Var(n) => (n.clone(), 0),
        Expr::Prime { name, order } => (name.clone(), *order),
        _ => return None,
    };
    let free = |e: &Expr| {
        let mut vs = Vec::new();
        e.collect_vars(&mut vs);
        e.primes().is_empty() && !vs.iter().any(|v| is_coord(v))
    };
    (is_coord(&name) && free(at) && free(&c.exprs[1])).then(|| OdeCondition { name, order, at: (**at).clone(), value: c.exprs[1].clone() })
}

/// 初期値・条件の値（数。リスト `[a, b]`・組 `(a, b)`（`\{a, b\}` の変換）なら全部）。使ったスライダーの文字を `uses` に足す
fn ode_values(e: &Expr, params: &Params, uses: &mut Vec<String>) -> Result<Vec<f64>, String> {
    let items = match e {
        Expr::List(items, ..) | Expr::Tuple(items) => items.clone(),
        e => vec![e.clone()],
    };
    let mut vs = Vec::new();
    for it in &items {
        let it = crate::expand::expand(it, params)?;
        let p = Program::compile_with(&it, &[], params)?;
        uses.extend(p.used_params().iter().filter(|n| !uses.contains(n)).cloned().collect::<Vec<_>>());
        let mut out = [C::new(0.0, 0.0)];
        p.eval_batch(&[], &mut out);
        let v = crate::eval::as_real(out[0]);
        if !v.is_finite() {
            return Err("値が実数になりません".into());
        }
        vs.push(v);
    }
    Ok(vs)
}

/// t の形の常微分方程式の、最も高い階について解いていない 1 本の式（`x'' - μ(1 - x²)x' + x = 0`。文書 21 の RD6・#182）を、
/// (未知関数, 階, 右辺) に解く（右辺の低い階の導関数はプライムのまま。`x'' = 式` と書いた行と同じに扱える）。
/// プライムの付いた座標が 1 つだけで、最も高い階について 1 次のときだけ（1 次でなければ y の形と同じ誤り）。そうでなければ None
fn solve_top_derivative(c: &crate::parser::Chain, is_coord: &dyn Fn(&str) -> bool, params: &Params) -> Result<Option<(String, u8, Expr)>, String> {
    let [lhs, rhs] = c.exprs.as_slice() else { return Ok(None) };
    if c.rels != [Rel::Eq] {
        return Ok(None);
    }
    let f = Expr::Bin(BinOp::Sub, Box::new(lhs.clone()), Box::new(rhs.clone()));
    let primes = f.primes();
    let Some((u, _)) = primes.first() else { return Ok(None) };
    if primes.iter().any(|(n, _)| n != u) || !is_coord(u) {
        return Ok(None);
    }
    let k = primes.iter().map(|p| p.1).max().unwrap_or(0);
    let u = u.clone();
    let f = f.rewrite(&|n| match n {
        Expr::Prime { name, order } if *name == u => Some(Expr::Var(state_name(&u, *order))),
        _ => None,
    });
    let f = crate::expand::expand(&f, params)?;
    let s = state_name(&u, k);
    let ds = crate::diff::diff(&f, &s)?;
    if ds.uses_var(&s) || matches!(ds, Expr::Num(d) if d == 0.0) {
        return Err(format!("最も高い階の導関数 {u}{} について解いた形で書いてください", "'".repeat(k as usize)));
    }
    let f0 = f.substitute(&|v| (v == s).then_some(Expr::Num(0.0)));
    let top = crate::diff::neg(crate::diff::div(f0, ds));
    // 低い階の状態の名前をプライムに戻す（呼び出し元が x' = … の行と同じに状態の名前にする）
    let top = top.rewrite(&|n| match n {
        Expr::Var(v) => (1..k).find(|j| *v == state_name(&u, *j)).map(|j| Expr::Prime { name: u.clone(), order: j }),
        _ => None,
    });
    Ok(Some((u, k, top)))
}

/// 常微分方程式の行（計画 M9）。そうでなければ None
/// - 連立: 全部の行が「座標′ = 式」（独立変数は t）
/// - 1 本: 行が 1 つで、プライムの付いた座標が 1 つ（横の座標でない）。独立変数は横の座標。最も高い階の導関数について 1 次式なら解く
/// 微分方程式の行の、解く形（そうでない行・誤りなら `None`）
pub(crate) fn ode_of(source: &str, params: &Params, space: &Space) -> Option<Ode> {
    match ode_line(source, params, space) {
        Ok(Some(Plot::Ode(o))) => Some(*o),
        _ => None,
    }
}

/// 1 つの微分 $\frac{dy}{dx}$・$\frac{d^2x}{dt^2}$ と数だけの等式か。$\frac{\partial x}{\partial y}=0$ のような座標どうしの微分が 0 の式は、座標についての主張のまま
fn constant_slope(source: &str, params: &Params) -> bool {
    use crate::parser::Tok;
    if !source.contains("@diff(") || source.contains(['<', '>', '≤', '≥', '≠', '∧', '∨', '⇒', '⇔', '∈', ';']) {
        return false;
    }
    let Some(s) = crate::generic::Scan::new(source) else { return false };
    let mut found: Option<(String, String)> = None;
    let mut k = 0;
    let (mut equal, mut zero) = (0, false);
    while k < s.len_tokens() {
        match s.tok(k) {
            Some(Tok::Op(o)) if o == "diff" => {
                let (Some(end), Some(Tok::Var(by))) = (s.close(k + 1), s.tok(k + 2)) else { return false };
                let Some(Tok::Var(of)) = s.tok(end + 1) else { return false };
                let pair = (of.clone(), by.clone());
                if found.as_ref().is_some_and(|f| *f != pair) || s.tok(end + 2) == Some(&Tok::LParen) {
                    return false;
                }
                found = Some(pair);
                k = end + 2;
                continue;
            }
            Some(Tok::Op(_)) => return false,
            Some(Tok::Var(v)) if !params.contains_key(v) => return false,
            Some(Tok::Rel(crate::parser::Rel::Eq)) => {
                equal += 1;
                zero = s.from(k + 1).trim() == "0";
            }
            _ => {}
        }
        k += 1;
    }
    let Some((of, by)) = found else { return false };
    let coordinate = |n: &str| matches!(n, "x" | "y" | "z");
    equal == 1 && coordinate(&of) && of != by && !params.contains_key(&of) && (by == "t" || coordinate(&by) && (!zero || (of == "y" && by == "x")))
}

fn ode_line(source: &str, params: &Params, space: &Space) -> Result<Option<Plot>, String> {
    if !crate::parser::may_have_derivative(source) {
        return Ok(None);
    }
    let Ok(chains) = parse_system_with(source, &crate::expand::names()) else { return Ok(None) };
    let is_coord = |v: &str| coord_index(v).is_some_and(|k| k < space.dims);
    // d/dt x（\frac{dx}{dt}）は x′ と同じ。d/dx y も、y′（1 本の形）
    let to_prime = |e: &Expr| -> Expr {
        e.rewrite(&|n| match n {
            Expr::Binder { op, var, args, body } if op == "diff" => match (&**body, args.as_slice()) {
                (Expr::Var(c), a) if is_coord(c) && var != c && (var == "t" || is_coord(var)) => {
                    let order = match a {
                        [] => 1,
                        [Expr::Num(k)] if *k >= 1.0 && *k <= 8.0 && k.fract() == 0.0 => *k as u8,
                        _ => return None,
                    };
                    Some(Expr::Prime { name: c.clone(), order })
                }
                _ => None,
            },
            _ => None,
        })
    };
    let chains: Vec<crate::parser::Chain> = chains
        .into_iter()
        .map(|c| crate::parser::Chain { exprs: c.exprs.iter().map(&to_prime).collect(), ..c })
        .collect();
    // 同じ行の条件 y(0) = 0.5・y'(0) = 0（#168）を、方程式の連鎖と分ける
    let mut conditions: Vec<OdeCondition> = Vec::new();
    let chains: Vec<crate::parser::Chain> = chains
        .into_iter()
        .filter(|c| match ode_condition(c, &is_coord) {
            Some(k) => {
                conditions.push(k);
                false
            }
            None => true,
        })
        .collect();
    // 独立変数の範囲 0 ≤ x ≤ 3
    let (ranges, chains): (Vec<_>, Vec<_>) = chains.into_iter().partition(|c| crate::ode::range_of(c).is_some());
    if chains.is_empty() {
        return Ok(None);
    }
    let mut primed: Vec<(String, u8)> = Vec::new();
    for c in &chains {
        for e in &c.exprs {
            for (n, k) in e.primes() {
                if !is_coord(&n) {
                    continue;
                }
                match primed.iter_mut().find(|p| p.0 == n) {
                    Some(p) => p.1 = p.1.max(k),
                    None => primed.push((n, k)),
                }
            }
        }
    }
    if primed.is_empty() {
        return Ok(None);
    }
    let shown = space.shown();
    let one_form = chains.len() == 1 && primed.len() == 1 && primed[0].0 != shown[0];
    // 定数: パラメータと、状態でない座標（断面の値）
    let mut consts = space.with_hidden(params);
    let ranged = space.ranged();
    for k in 0..space.dims {
        if space.axes.contains(&k) {
            consts.insert(coord_name(k), C::new(space.slice.get(k).copied().unwrap_or(0.0), 0.0));
        }
    }
    for (n, _, _) in &ranged {
        consts.remove(n);
    }
    // プライムを状態の名前にする（階数が上限を超えるプライムは誤り）
    let replace = |e: &Expr, max: &dyn Fn(&str) -> Option<u8>| -> Result<Expr, String> {
        let bad = std::cell::RefCell::new(None);
        let out = e.rewrite(&|n| match n {
            Expr::Prime { name, order } => match max(name) {
                Some(m) if *order <= m => Some(Expr::Var(state_name(name, *order))),
                _ => {
                    bad.borrow_mut().get_or_insert(format!("{name}{} はここでは使えません", "'".repeat(*order as usize)));
                    Some(Expr::Num(0.0))
                }
            },
            _ => None,
        });
        match bad.into_inner() {
            Some(m) => Err(m),
            None => Ok(out),
        }
    };
    let (states, rhs_exprs, coords, indep, one): (Vec<String>, Vec<Expr>, Vec<Option<usize>>, String, Option<(usize, usize)>) = if one_form {
        let (u, k) = primed[0].clone();
        if k > 4 {
            return Err("1 本の常微分方程式は 4 階までにしてください".into());
        }
        let ui = coord_index(&u).unwrap_or(0);
        if !space.axes.contains(&ui) {
            return Err(format!("{u} を表示してください（未知関数 {u} の解曲線を、横の座標との平面に描きます）"));
        }
        let c = &chains[0];
        if c.rels != [Rel::Eq] {
            return Err("常微分方程式は = で書いてください".into());
        }
        let f = Expr::Bin(BinOp::Sub, Box::new(c.exprs[0].clone()), Box::new(c.exprs[1].clone()));
        let f = replace(&f, &|n| (n == u).then_some(k))?;
        let f = crate::expand::expand(&f, params)?;
        let s = state_name(&u, k);
        let ds = crate::diff::diff(&f, &s)?;
        if ds.uses_var(&s) {
            return Err(format!("最も高い階の導関数 {u}{} について解いた形で書いてください", "'".repeat(k as usize)));
        }
        let f0 = f.substitute(&|v| (v == s).then_some(Expr::Num(0.0)));
        let top = crate::diff::neg(crate::diff::div(f0, ds));
        let mut rhs: Vec<Expr> = (1..k).map(|j| Expr::Var(state_name(&u, j))).collect();
        rhs.push(top);
        let states = (0..k).map(|j| state_name(&u, j)).collect();
        let mut coords = vec![None; k as usize];
        coords[0] = Some(ui);
        let xi = space.axes[0];
        consts.remove(&shown[0]);
        (states, rhs, coords, shown[0].clone(), Some((xi, ui)))
    } else {
        let mut lines: Vec<(String, u8, Expr)> = Vec::new();
        for c in &chains {
            let solved;
            let (name, order, rhs) = match (&c.exprs[0], c.rels.as_slice()) {
                (Expr::Prime { name, order }, [Rel::Eq]) => (name, order, &c.exprs[1]),
                _ => {
                    // MathQuill で x^(2) と打つと x^{(2)}（括弧 2 重の x^((2))）で届き、2 階導関数と読む（#330）。累乗のつもりかもしれないので、そう言う
                    let found = std::cell::RefCell::new(None);
                    for e in &c.exprs {
                        e.rewrite(&|n| {
                            if let Expr::Prime { name, order } = n {
                                if source.contains(&format!("^(({order}))")) {
                                    found.borrow_mut().get_or_insert((name.clone(), *order));
                                }
                            }
                            None
                        });
                    }
                    if let Some((name, order)) = found.into_inner() {
                        return Err(format!("{name}^{{({order})}} は {order} 階導関数の書き方です。累乗なら {name}^{order} と書いてください"));
                    }
                    // 最高階について解いていない形 `\ddot x - \mu(1 - x^2)\dot x + x = 0`（#182・#183）: 未知関数が 1 つで、
                    // 最も高い階の導関数について 1 次なら、y の形と同じく解いて x'' = … にする（文書 21 の RD6）
                    solved = solve_top_derivative(c, &is_coord, params)?.ok_or("連立の常微分方程式は、行ごとに x' = 式 の形で書いてください")?;
                    (&solved.0, &solved.1, &solved.2)
                }
            };
            if !is_coord(name) {
                return Err(format!("{name}' の {name} は座標ではありません（x, y, z, w, … の導関数を書いてください）"));
            }
            if lines.iter().any(|l| l.0 == *name) {
                return Err(format!("{name} の導関数が 2 回書かれています"));
            }
            lines.push((name.clone(), *order, rhs.clone()));
        }
        let total: usize = lines.iter().map(|l| l.1 as usize).sum();
        if total > 12 {
            return Err("常微分方程式の状態の成分は 12 個までにしてください".into());
        }
        let orders: Vec<(String, u8)> = lines.iter().map(|l| (l.0.clone(), l.1)).collect();
        let max = |n: &str| orders.iter().find(|o| o.0 == n).map(|o| o.1 - 1);
        let (mut states, mut rhs, mut coords) = (Vec::new(), Vec::new(), Vec::new());
        for (c, k, e) in &lines {
            for j in 0..*k {
                states.push(state_name(c, j));
                coords.push((j == 0).then(|| coord_index(c).unwrap_or(0)));
                if j + 1 < *k {
                    rhs.push(Expr::Var(state_name(c, j + 1)));
                } else {
                    rhs.push(crate::expand::expand(&replace(e, &max)?, params)?);
                }
            }
        }
        for (c, _, _) in &lines {
            consts.remove(c);
        }
        if rhs.iter().any(|e| first_list(e).is_some()) {
            return Err("常微分方程式の右辺には、リストは使えません（初期値の欄に書いてください）".into());
        }
        (states, rhs, coords, "t".into(), None)
    };
    consts.remove(&indep);
    let mut uses: Vec<String> = Vec::new();
    let mut span: Option<(f64, f64)> = None;
    for (v, lo, hi) in ranges.iter().filter_map(crate::ode::range_of) {
        if v != indep {
            return Err(format!("範囲は、独立変数 {indep} について書いてください（{v} の範囲は使えません）"));
        }
        let mut end = |e: Option<Expr>, none: f64| -> Result<f64, String> {
            let Some(e) = e else { return Ok(none) };
            if let Some(s) = e.infinity_sign() {
                return Ok(f64::from(s) * f64::INFINITY);
            }
            match ode_values(&e, params, &mut uses).map_err(|e| format!("{indep} の範囲の端: {e}"))?[..] {
                [v] => Ok(v),
                _ => Err(format!("{indep} の範囲の端は、数を 1 つ書いてください")),
            }
        };
        let (a, b) = (end(lo, f64::NEG_INFINITY)?, end(hi, f64::INFINITY)?);
        let old = span.unwrap_or((f64::NEG_INFINITY, f64::INFINITY));
        span = Some((old.0.max(a), old.1.min(b)));
    }
    if let Some((a, b)) = span.filter(|(a, b)| a >= b) {
        return Err(format!("{indep} の範囲が空です（{} から {} まで）", crate::critical::num_text(a), crate::critical::num_text(b)));
    }
    let mut vars = states.clone();
    vars.push(indep);
    let refs: Vec<&str> = vars.iter().map(String::as_str).collect();
    let rhs = rhs_exprs.iter().map(|e| Program::compile_with(e, &refs, &consts)).collect::<Result<Vec<_>, _>>()?;
    // 状態の成分の名前（`y`・`y'`。初期値の欄の見出し）
    let labels: Vec<String> = states
        .iter()
        .map(|st| match st.strip_prefix('#') {
            None => st.clone(),
            Some(r) => {
                let i = r.find(|ch: char| ch.is_ascii_digit()).unwrap_or(r.len());
                format!("{}{}", &r[..i], "'".repeat(r[i..].parse().unwrap_or(0)))
            }
        })
        .collect();
    // 同じ行の条件（#168）: (成分の番号, 点, 値)。値はリストでもよい
    let mut given_at: Vec<(usize, f64, Vec<f64>)> = Vec::new();
    for c in &conditions {
        let label = format!("{}{}", c.name, "'".repeat(c.order as usize));
        let Some(k) = states.iter().position(|s| *s == state_name(&c.name, c.order)) else {
            return Err(if states.contains(&state_name(&c.name, 0)) {
                format!("条件 {label}(…) は書けません（条件に書けるのは {} です）", labels.join("・"))
            } else {
                format!("条件 {label}(…) の {} は未知関数ではありません（{}(…) = … のように、未知関数の条件を書いてください）", c.name, labels[0])
            });
        };
        let at = ode_values(&c.at, params, &mut uses).map_err(|e| format!("条件 {label}(…) の点: {e}"))?;
        let [at] = at[..] else {
            return Err(format!("条件 {label}(…) の点は、数を 1 つ書いてください"));
        };
        let vals = ode_values(&c.value, params, &mut uses).map_err(|e| format!("条件 {label}(…) の値: {e}"))?;
        if given_at.iter().any(|g| g.0 == k && g.1 == at) {
            return Err(format!("条件 {label}({}) が 2 回書かれています", crate::critical::num_text(at)));
        }
        given_at.push((k, at, vals));
    }
    let mut points: Vec<f64> = Vec::new();
    for g in &given_at {
        if !points.contains(&g.1) {
            points.push(g.1);
        }
    }
    match points.len() {
        0 | 1 => {}
        // 境界値問題（段階 2）: 撃ち込み法で始点の初期値を決める。初期値・初期時刻の欄は使わない（状態の名前を返さないので、欄も出ない）
        2 => {
            let (inits, t0, note) = boundary_value(&rhs, &rhs_exprs, &states, &labels, &given_at, (points[0], points[1]))?;
            crate::expand::set_ode_states(Vec::new());
            return Ok(Some(Plot::Ode(Box::new(Ode { rhs, vars, coords, inits, one, uses, t0: Some(t0), legacy: false, section: None, boundary: Some(note), span, barriers: Vec::new() }))));
        }
        _ => return Err("条件の点は 1 つ（初期値問題）か 2 つ（境界値問題）にしてください".into()),
    }
    // 初期値（行の条件 → 欄 → 既定（状態は 1、導関数は 0）の順。リストは組み合わせ）
    let given = crate::expand::ode_init();
    let mut choices: Vec<Vec<f64>> = Vec::new();
    for (k, label) in labels.iter().enumerate() {
        if let Some(g) = given_at.iter().find(|g| g.0 == k) {
            choices.push(g.2.clone());
            continue;
        }
        let src = given.get(k).map(|s| s.trim()).filter(|s| !s.is_empty());
        let vals = match src {
            None => vec![if coords[k].is_some() { 1.0 } else { 0.0 }],
            Some(src) => {
                let e = parse_at(src, 0, params).map_err(|e| format!("{label} の初期値: {e}"))?;
                ode_values(&e, params, &mut uses).map_err(|e| format!("{label} の初期値: {e}"))?
            }
        };
        choices.push(vals);
    }
    // 初期時刻: 行の条件の点。無ければ欄（空なら None。スライダーの文字を使ってよい）
    let (start_src, legacy) = crate::expand::ode_start();
    let t0 = match (points.first(), start_src.trim()) {
        (Some(at), _) => Some(*at),
        (None, "") => None,
        (None, src) => {
            let e = parse_at(src, 0, params).map_err(|e| format!("初期時刻: {e}"))?;
            let p = Program::compile_with(&e, &[], params).map_err(|e| format!("初期時刻: {e}"))?;
            uses.extend(p.used_params().iter().filter(|n| !uses.contains(n)).cloned().collect::<Vec<_>>());
            let mut out = [C::new(0.0, 0.0)];
            p.eval_batch(&[], &mut out);
            let v = crate::eval::as_real(out[0]);
            if !v.is_finite() {
                return Err("初期時刻が実数になりません".into());
            }
            Some(v)
        }
    };
    let count: usize = choices.iter().map(|c| c.len()).product();
    if count > 64 {
        return Err(format!("初期値の組み合わせが多すぎます（{count} 通り。64 通りまで）"));
    }
    let mut inits: Vec<Vec<f64>> = vec![Vec::new()];
    for c in &choices {
        inits = inits.into_iter().flat_map(|p| c.iter().map(move |v| [p.clone(), vec![*v]].concat())).collect();
    }
    let section = match crate::expand::ode_section() {
        None => None,
        Some(src) => Some(section_spec(&src, &labels, params, &mut uses)?),
    };
    crate::expand::set_ode_states(labels);
    let barriers = {
        let names: Vec<&str> = vars.iter().map(String::as_str).collect();
        crate::ode_edges::barriers(&rhs_exprs, &names, &consts)
    };
    Ok(Some(Plot::Ode(Box::new(Ode { rhs, vars, coords, inits, one, uses, t0, legacy, section, boundary: None, span, barriers }))))
}

/// 点の書き方: π の簡単な倍（π/2・2π/3 など）なら π で、そうでなければ数
fn point_text(v: f64) -> String {
    let pi = std::f64::consts::PI;
    for q in [1i64, 2, 3, 4, 6] {
        let p = (v / pi * q as f64).round();
        if p != 0.0 && p.abs() <= 24.0 && (v - p * pi / q as f64).abs() <= 1e-12 * v.abs().max(1.0) {
            let p = p as i64;
            let (g, mut p, mut q) = (gcd(p.abs(), q), p, q);
            p /= g;
            q /= g;
            let num = match p {
                1 => "π".to_string(),
                -1 => "−π".to_string(),
                _ => format!("{}π", p.to_string().replace('-', "−")),
            };
            return if q == 1 { num } else { format!("{num}/{q}") };
        }
    }
    crate::critical::num_text(v)
}

/// 境界値問題（条件の点が 2 つ。#168 の段階 2）を撃ち込み法で解く。(描く初期値の組, 始点, 説明に足す文)。
/// 解ける形は、条件の数 = 状態の成分の数で、片方の点で決まらない成分が 1 つ（終点の条件が 1 つ）
fn boundary_value(rhs: &[Program], exprs: &[Expr], states: &[String], labels: &[String], given: &[(usize, f64, Vec<f64>)], (p, q): (f64, f64)) -> Result<(Vec<Vec<f64>>, f64, String), String> {
    use crate::bvp::{Problem, Shot};
    let n = states.len();
    let usage = format!(
        "境界値問題は、条件を {n} つ（未知関数の成分 {} の数）書き、片方の点の条件を 1 つにしてください（y(0) = 1, y(π/2) = 0 など）",
        labels.join("・")
    );
    if given.iter().any(|g| g.2.len() != 1) {
        return Err("境界値問題の条件の値は 1 つずつ書いてください（リストは使えません）".into());
    }
    let count = |x: f64| given.iter().filter(|g| g.1 == x).count();
    // 始点 a は条件の多いほう（同じなら小さいほう）
    let (lo, hi) = (p.min(q), p.max(q));
    let (a, b) = if count(hi) > count(lo) { (hi, lo) } else { (lo, hi) };
    if given.len() != n || count(b) != 1 {
        return Err(usage);
    }
    let mut start = vec![0.0; n];
    let mut known = vec![false; n];
    for g in given.iter().filter(|g| g.1 == a) {
        start[g.0] = g.2[0];
        known[g.0] = true;
    }
    let free = known.iter().position(|k| !k).ok_or_else(|| usage.clone())?;
    let target = given.iter().find(|g| g.1 == b).map(|g| (g.0, g.2[0])).ok_or_else(|| usage.clone())?;
    // 線形: 右辺の、状態の各成分での偏導関数が状態を含まない。段差の関数（sign・heaviside・floor など）の導関数は 0 と
    // 書かれるので、その引数に状態が入っていれば線形でない（#310）
    let jumps = |e: &Expr| {
        let found = std::cell::Cell::new(false);
        e.rewrite(&|x| {
            use crate::functions::Func;
            if let Expr::Call(Func::Floor | Func::Ceil | Func::Round | Func::Sign | Func::Heaviside | Func::Dirac | Func::Mod, args) = x {
                if args.iter().any(|a| states.iter().any(|v| a.uses_var(v))) {
                    found.set(true);
                }
            }
            None
        });
        found.get()
    };
    let linear = exprs.iter().all(|e| !jumps(e) && states.iter().all(|s| crate::diff::diff(e, s).is_ok_and(|d| !states.iter().any(|v| d.uses_var(v)))));
    let problem = Problem { a, start: start.clone(), free, b, target, linear };
    let mut f = crate::ode_rhs(rhs);
    let shot = crate::bvp::shoot(&mut f, &problem);
    let pretty = |k: usize| {
        let name = labels[k].trim_end_matches('\'');
        let marks = match labels[k].len() - name.len() {
            0 => String::new(),
            1 => "′".into(),
            2 => "″".into(),
            3 => "‴".into(),
            j => "′".repeat(j),
        };
        format!("{name}{marks}")
    };
    // 撃ち込み法の値は解法の精度（相対 10⁻⁶ ほど）なので、有効数字 5 桁で書く
    let num = |v: f64| {
        let r = if v != 0.0 && v.is_finite() {
            let digits = 4 - (v.abs().log10().floor() as i32).clamp(-300, 300);
            (v * 10f64.powi(digits)).round() / 10f64.powi(digits)
        } else {
            v
        };
        // 小さい数（y″ = 100y、y(3) = 1 の y′(0) = 1.8715 × 10⁻¹²）は 0 と書かないように、指数で
        if r != 0.0 && r.is_finite() && r.abs() < 1e-4 {
            let e = r.abs().log10().floor() as i32;
            let m = crate::critical::num_text((r / 10f64.powi(e) * 1e4).round() / 1e4);
            let sup: String = e.to_string().chars().map(|c| match c {
                '-' => '⁻',
                d => ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'][d.to_digit(10).unwrap_or(0) as usize],
            }).collect();
            return format!("{m} × 10{sup}");
        }
        crate::critical::num_text(r)
    };
    let fa = format!("{}({})", pretty(free), point_text(a));
    let tb = format!("{}({})", pretty(target.0), point_text(b));
    let goal = format!("{tb} = {}", num(target.1));
    let with = |s: f64| {
        let mut y = start.clone();
        y[free] = s;
        y
    };
    // 線形として決めた値が条件に合わず、非線形と同じく探したとき（`bvp::shoot`）は、線形とも非線形とも書かない
    let searched = matches!(shot, Shot::Found(_)) || matches!(shot, Shot::NotFound { range } if range > 0.0);
    let kind = match (linear, searched) {
        (true, false) => "線形で、",
        (true, true) => "",
        (false, _) => "非線形。",
    };
    Ok(match shot {
        Shot::Unique(s) => (vec![with(s)], a, format!("（{kind}解は 1 つ。撃ち込み法: {fa} = {} にすると {goal} に合う）", num(s))),
        Shot::Infinite => {
            let family: Vec<f64> = (-4..=4).map(|k| k as f64 * 0.5).collect();
            let note = format!("（{kind}{fa} をどう選んでも {goal} を満たすので、解は無数にあります。{fa} = −2, −1.5, …, 2 の {} 本を重ねています）", family.len());
            (family.into_iter().map(with).collect(), a, note)
        }
        Shot::Impossible { value } => (Vec::new(), a, format!("（{kind}{tb} は {fa} によらず {} なので、{goal} にはできません。解はありません）", num(value))),
        Shot::Found(ss) => {
            let list = ss.iter().map(|s| num(*s)).collect::<Vec<_>>().join(", ");
            let more = if ss.len() >= crate::bvp::MAX_FOUND { format!("（{} 本まで）", crate::bvp::MAX_FOUND) } else { String::new() };
            (ss.into_iter().map(with).collect(), a, format!("（{kind}撃ち込み法: {fa} = {list} で {goal} に合う{more}。ほかにも解があるかもしれません）"))
        }
        Shot::NotFound { range } if range > 0.0 => {
            let r = num(range);
            (Vec::new(), a, format!("（{kind}撃ち込み法で {fa} を −{r}〜{r} で探しましたが、{goal} に合う解は見つかりませんでした。解が無いとは言い切れません）"))
        }
        Shot::NotFound { .. } => (Vec::new(), a, format!("（{kind}{} から {} まで解く途中で止まり（発散など）、撃ち込み法が使えませんでした）", point_text(a), point_text(b))),
    })
}

/// ポアンカレ断面の欄（文書 4 の B6）の値を計算する。`labels` は状態の成分の名前（`x`・`y'`）
fn section_spec(src: &crate::section::SectionSrc, labels: &[String], params: &Params, uses: &mut Vec<String>) -> Result<crate::section::Spec, String> {
    use crate::section::{SectionKind, Spec};
    let mut scalar = |text: &str, what: &str| -> Result<Option<f64>, String> {
        let text = text.trim();
        if text.is_empty() {
            return Ok(None);
        }
        let e = parse_at(text, 0, params).map_err(|e| format!("{what}: {e}"))?;
        let p = Program::compile_with(&e, &[], params).map_err(|e| format!("{what}: {e}"))?;
        uses.extend(p.used_params().iter().filter(|n| !uses.contains(n)).cloned().collect::<Vec<_>>());
        let mut out = [C::new(0.0, 0.0)];
        p.eval_batch(&[], &mut out);
        let v = crate::eval::as_real(out[0]);
        if !v.is_finite() {
            return Err(format!("{what}が実数になりません"));
        }
        Ok(Some(v))
    };
    let skip = scalar(&src.skip, "描かない過渡時間")?.unwrap_or(0.0);
    if skip < 0.0 {
        return Err("描かない過渡時間は 0 以上にしてください".into());
    }
    let (kind, label) = if src.kind == 2 {
        let period = scalar(&src.period, "断面の周期")?.unwrap_or(2.0 * std::f64::consts::PI);
        if period <= 0.0 {
            return Err("断面の周期は正の数にしてください".into());
        }
        (SectionKind::Period { t0: f64::NAN, period }, format!("周期 {} ごと", crate::critical::num_text(period)))
    } else {
        let name = src.coord.trim();
        let coord = if name.is_empty() {
            labels.len().saturating_sub(1)
        } else {
            labels.iter().position(|l| l == name).ok_or_else(|| format!("断面の座標 {name} は、この常微分方程式の状態にありません（{}）", labels.join(", ")))?
        };
        let value = scalar(&src.value, "断面の値")?.unwrap_or(0.0);
        let way = if src.both { "両方の向き" } else { "上向き" };
        let shown = labels.get(coord).cloned().unwrap_or_default();
        (SectionKind::Plane { coord, value, both: src.both }, format!("{shown} = {} を{way}", crate::critical::num_text(value)))
    };
    Ok(Spec { kind, skip, curves: src.curves, label })
}

/// 座標系の式（計画 9 章の S36）。組 `(X, Y, Z)` の 3 つの成分を、表示中の 3 つの座標の式としてコンパイルする。
/// 定数はパラメータ（表示していない座標は使えない）。成分が 3 つでない・ほかの変数を使うときはエラー
pub fn compile_coord_map(source: &str, params: &Params, space: &Space) -> Result<crate::coords::CoordMap, String> {
    const MSG: &str = "座標系の式は、x, y, z の式を 3 つ書いてください";
    let shown = space.shown();
    let shown_refs: Vec<&str> = shown.iter().map(String::as_str).collect();
    let msg = || {
        if shown == ["x", "y", "z"] {
            MSG.to_string()
        } else {
            format!("座標系の式は、{} の式を 3 つ書いてください", shown.join(", "))
        }
    };
    // 写像の行を座標系として使う（文書 4 の C2・D4）: @conformal(F) なら、F の z に x + iy を入れた (Re F, Im F, z)
    if source.trim_start().starts_with("@conformal") {
        return conformal_coord_map(source, params, space);
    }
    let e = rename_coords(&parse_at(source, 0, params)?, space);
    let Expr::Tuple(items) = e else { return Err(msg()) };
    if items.len() != 3 {
        return Err(msg());
    }
    let mut progs = Vec::with_capacity(3);
    for item in &items {
        let mut vars = Vec::new();
        item.collect_vars(&mut vars);
        if vars.iter().any(|v| !shown.contains(v) && !params.contains_key(v)) || matches!(item, Expr::Tuple(_) | Expr::List(..)) {
            return Err(msg());
        }
        progs.push(Program::compile_with(item, &shown_refs, params)?);
    }
    let [a, b, c]: [Program; 3] = progs.try_into().map_err(|_| msg())?;
    Ok(crate::coords::CoordMap::new([a, b, c]))
}

/// 写像の行 `@conformal(F)` の座標系 $(\operatorname{Re} F(x + iy), \operatorname{Im} F(x + iy), z)$（文書 4 の C2）。
/// 変数は表示中の 3 つの座標（名前は x, y, z のまま）
fn conformal_coord_map(source: &str, params: &Params, space: &Space) -> Result<crate::coords::CoordMap, String> {
    let usage = "写像の行の座標系は、z ↦ f(z) の行から作ります";
    let expr = parse_with(source, &crate::expand::names()).map_err(|e| e.to_string())?;
    let Expr::Op { op, args } = expr else { return Err(usage.into()) };
    let [f] = args.as_slice() else { return Err(usage.into()) };
    if op != "conformal" {
        return Err(usage.into());
    }
    let f = crate::expand::expand(f, params)?;
    let mut used = Vec::new();
    f.collect_vars(&mut used);
    if let Some(v) = used.iter().find(|v| v.as_str() != "z" && !params.contains_key(v.as_str())) {
        return Err(format!("写像の式には z とパラメータだけを使ってください（{v} が決まっていません）"));
    }
    let shown = space.shown();
    let shown_refs: Vec<&str> = shown.iter().map(String::as_str).collect();
    let (x, y) = (Expr::Var(shown[0].clone()), Expr::Var(shown[1].clone()));
    let z = Expr::Bin(BinOp::Add, Box::new(x), Box::new(Expr::Bin(BinOp::Mul, Box::new(Expr::Const(crate::parser::Constant::I)), Box::new(y))));
    let fz = f.substitute(&|name: &str| (name == "z").then(|| z.clone()));
    let part = |func| Program::compile_with(&Expr::Call(func, vec![fz.clone()]), &shown_refs, params);
    let third = Program::compile_with(&Expr::Var(shown[2].clone()), &shown_refs, params)?;
    Ok(crate::coords::CoordMap::new([part(crate::functions::Func::Re)?, part(crate::functions::Func::Im)?, third]))
}

/// 「表示していない座標 h = h を使わない式 f」の形の式なら、(f, h の座標の番号)。f の変数は表示中の 3 つの座標
/// （ほかの表示していない座標は断面の値、回転は代入済み）。断面の塗り分け・伝達関数（[`crate::plot`] の `hidden`）に使う。
/// この形でない式・h が絡む回転をしている式はエラー
pub fn hidden_field(source: &str, params: &Params, space: &Space) -> Result<(Program, usize), String> {
    let shape_err = || "断面の塗り分け・伝達関数は、w = f(x, y, z) の形（表示していない座標 = 式）で使えます".to_string();
    let mut chains = parse_expanded(source, params)?;
    for chain in &mut chains {
        for e in &mut chain.exprs {
            *e = rename_coords(e, space);
        }
    }
    let [chain] = chains.as_slice() else { return Err(shape_err()) };
    if chain.rels != [Rel::Eq] {
        return Err(shape_err());
    }
    let hidden_of = |e: &Expr| match e {
        Expr::Var(name) => coord_index(name).filter(|&k| k < space.dims && !space.axes.contains(&k)).map(|k| (k, name.clone())),
        _ => None,
    };
    let (l, r) = (&chain.exprs[0], &chain.exprs[1]);
    let ((k, name), f) = match (hidden_of(l), hidden_of(r)) {
        (Some(h), _) if !r.uses_var(&h.1) => (h, r),
        (_, Some(h)) if !l.uses_var(&h.1) => (h, l),
        _ => return Err(shape_err()),
    };
    check_dims(f, space)?;
    if first_list(f).is_some() {
        return Err("断面の塗り分け・伝達関数では、リストは使えません".into());
    }
    let mut used = vec![name];
    f.collect_vars(&mut used);
    let f = match space.rotation_matrix() {
        Some(_) if !space.rotation_keeps_shown(&used) => {
            return Err("断面の塗り分け・伝達関数は、表示していない座標が絡む回転をしていないときだけ使えます".into())
        }
        Some(m) => rotate_coords(f, &m, space),
        None => f.clone(),
    };
    let shown = space.shown();
    let shown_refs: [&str; 3] = [&shown[0], &shown[1], &shown[2]];
    Ok((Program::compile_with(&f, &shown_refs, &space.with_hidden(params))?, k))
}

/// 等式の上限。表示中の座標は 3 つなので 4 本以上は一般に空だが、全部を満たす点が決まる連立（4 つの球面の交点・高次元の断面）はある
const MAX_EQUATIONS: usize = 12;
/// 不等式の上限
const MAX_INEQUALITIES: usize = 8;

/// 連立方程式・不等式（[`Plot::System`]）。行ごとの関係の連鎖を、隣どうしの関係 (左, 関係, 右) に分けてコンパイルする
fn system(chains: Vec<crate::parser::Chain>, params: &Params, space: &Space) -> Result<Plot, String> {
    let shown = space.shown();
    let mut rels: Vec<(Expr, Rel, Expr)> = Vec::new();
    // 形の行（媒介変数表示の組）。不等式で切り取る
    let mut shape: Option<Vec<Expr>> = None;
    for chain in chains {
        if chain.rels.is_empty() {
            match &chain.exprs[0] {
                Expr::Tuple(items) if shape.is_none() => {
                    check_dims(&chain.exprs[0], space)?;
                    shape = Some(items.clone());
                    continue;
                }
                Expr::Tuple(_) => return Err("媒介変数表示は 1 行だけにしてください".into()),
                _ => return Err("連立の式は、行ごとに = か不等号を付けてください".into()),
            }
        }
        for e in &chain.exprs {
            check_dims(e, space)?;
            if matches!(e, Expr::Tuple(_)) {
                return Err("媒介変数表示は = を付けずに (x(t), y(t), z(t)) の形で書いてください".into());
            }
        }
        for (k, rel) in chain.rels.iter().enumerate() {
            rels.push((chain.exprs[k].clone(), *rel, chain.exprs[k + 1].clone()));
        }
    }
    rels = crate::step_equations::open(rels, params)?;
    // 連立一次方程式（等式が 2 本以上で、全部が座標の 1 次式）は、先に掃き出して独立な等式だけにする（計画 M7）
    // 回転していれば、掃き出した式は回した後の座標の式なので、ここから先は回転の無い空間で組み立てる
    let unturned;
    let mut space = space;
    if shape.is_none() {
        if let Some(reduced) = reduce_linear(&rels, params, space)? {
            if space.rotation_matrix().is_some() {
                unturned = Space { rotation: vec![0.0; space.rotation.len()], ..space.clone() };
                space = &unturned;
            }
            let only_eq = reduced.len() == 1 && reduced[0].1 == Rel::Eq;
            if reduced.is_empty() {
                crate::expand::add_note("どの点も解（0 = 0）");
                return Ok(Plot::Multi(Vec::new()));
            }
            if only_eq {
                let (l, _, r) = reduced.into_iter().next().unwrap_or((Expr::Num(0.0), Rel::Eq, Expr::Num(0.0)));
                return compile_pair(l, r, params, space);
            }
            rels = reduced;
        }
    }
    let m = rels.iter().filter(|(_, r, _)| *r == Rel::Eq).count();
    if shape.is_some() && m > 0 {
        return Err("媒介変数表示と等式は、一緒に使えません（不等式で切り取ることはできます）".into());
    }
    if m > 3 {
        // 決めていない名前があれば、先にその名前の誤り（画面が「n, r のスライダーを追加」を出す。スライダーにすれば、
        // 定数の等式の並び {}_nP_r = A_n^r = (n)_r, … は主張の行として確かめられる。文書 21 の RD4）
        let all = Expr::list(rels.iter().flat_map(|(l, _, r)| [l.clone(), r.clone()]).collect());
        let vars: Vec<&str> = shown.iter().map(String::as_str).collect();
        if let Some(e) = crate::eval::param_error_in(&all, &vars, params) {
            return Err(e);
        }
        if m > MAX_EQUATIONS {
            return Err(format!("等式が多すぎます（{MAX_EQUATIONS} 本まで）"));
        }
    }
    // 多すぎる不等式は、端を含むもの・含まないものごとに、差の最大 ≤ 0（< 0）の 1 本にまとめる（文書 33 の TI10）
    if rels.len() - m > MAX_INEQUALITIES {
        let (equal, rest): (Vec<_>, Vec<_>) = rels.into_iter().partition(|r| r.1 == Rel::Eq);
        rels = equal;
        for strict in [false, true] {
            let mut sides: Vec<Expr> = Vec::new();
            for (l, r, rr) in rest.iter().filter(|r| matches!(r.1, Rel::Lt | Rel::Gt) == strict) {
                let g = if matches!(r, Rel::Lt | Rel::Le) { crate::diff::sub(l.clone(), rr.clone()) } else { crate::diff::sub(rr.clone(), l.clone()) };
                // 数だけで成り立つ条件は要らない
                match crate::expand::numbers(std::slice::from_ref(&g), &Params::new()) {
                    Some(v) if v[0] < 0.0 || !strict && v[0] == 0.0 => {}
                    _ => sides.push(g),
                }
            }
            let max = |a, b| Expr::Call(crate::functions::Func::Max, vec![a, b]);
            while sides.len() > 1 {
                sides = sides.chunks(2).map(|p| if let [a, b] = p { max(a.clone(), b.clone()) } else { p[0].clone() }).collect();
            }
            rels.extend(sides.pop().map(|g| (g, if strict { Rel::Lt } else { Rel::Le }, Expr::Num(0.0))));
        }
    }
    // 不等式を範囲で重ねる: 重ねる文字を min・max で消した影の式を、範囲も回転も無い空間で描く
    if shape.is_none() && !space.complex_coords {
        let sides: Vec<Expr> = rels.iter().flat_map(|(l, _, r)| [l.clone(), r.clone()]).collect();
        let listed = sides.iter().any(|e| first_list(e).is_some());
        let rows = if listed { expand_lists(&sides)? } else { vec![sides] };
        let shadows = rows
            .into_iter()
            .map(|v| stacked(&rels.iter().zip(v.chunks(2)).map(|((_, rel, _), lr)| (lr[0].clone(), *rel, lr[1].clone())).collect::<Vec<_>>(), params, space))
            .collect::<Result<Option<Vec<Plot>>, String>>()?;
        if let Some(mut plots) = shadows {
            return Ok(if listed { Plot::Multi(plots) } else { plots.remove(0) });
        }
    }
    let ranged = space.ranged();
    for (l, _, r) in &rels {
        if ranged.iter().any(|(n, _, _)| l.uses_var(n) || r.uses_var(n)) {
            return Err("媒介変数表示を切り取る不等式・複素数の座標では、範囲で重ねられません（断面にしてください）".into());
        }
    }
    // 表示していない座標だけの関係（4D の $w \ge 0$）は、断面の値で真偽が決まる（文書 23 の ST3。不等式 1 本と同じ断面の見せ方）
    let mut vars = Vec::new();
    rels.iter().for_each(|(l, _, r)| [l, r].iter().for_each(|e| e.collect_vars(&mut vars)));
    let rels = hidden_only_relations(rels, params, space, shape.is_none())?;
    // どれも断面の値だけで決まった（4D の $w^2<1$）: この断面は、全部か空
    if shape.is_none() && rels.iter().all(|(l, _, r)| matches!((l, r), (Expr::Num(_), Expr::Num(_)))) {
        let empty = rels.iter().any(|r| matches!(r.0, Expr::Num(v) if v > 0.0));
        note_hidden(&vars, params);
        crate::expand::set_kind(format!("不等式の領域（{}）", if empty { "この断面は空です" } else { crate::section_point::WHOLE }));
        return Ok(Plot::Multi(Vec::new()));
    }
    let sides: Vec<Expr> = rels.iter().flat_map(|(l, _, r)| [l.clone(), r.clone()]).collect();
    // 媒介変数表示を不等式で切り取る: 不等式は、射影した後の表示中の座標の式
    if let Some(items) = shape {
        if sides.iter().any(|e| first_list(e).is_some()) {
            return Err("媒介変数表示を切り取る不等式には、リストは使えません".into());
        }
        let mut sys = system_of(rels, params, space)?;
        if let Plot::System { base, .. } = &mut sys {
            *base = Some(Box::new(parametric(items, params, space)?));
        }
        return Ok(sys);
    }
    // リストがあれば、組み合わせごとの連立にする
    if sides.iter().any(|e| first_list(e).is_some()) {
        let plots = expand_lists(&sides)?
            .into_iter()
            .map(|v| {
                let rs = rels.iter().zip(v.chunks(2)).map(|((_, rel, _), lr)| (lr[0].clone(), *rel, lr[1].clone())).collect();
                system_of(rs, params, space)
            })
            .collect::<Result<Vec<_>, _>>()?;
        return Ok(Plot::Multi(plots));
    }
    system_of(rels, params, space)
}

/// 実の等式ちょうど 2 本 $u=v=0$ の連立を、座標 1 つで動かした跡。4 次元の中の 2 次元の図形なので、立体でなく面（[`crate::complex_sheet`]）。
/// 不等式（$\lvert z\rvert\le1$・消した座標の範囲）は、面を切り取る
fn pair_sheet(rels: &[crate::shadow::Relation], params: &Params, space: &Space) -> Result<Option<Plot>, String> {
    let (equal, cuts): (Vec<_>, Vec<_>) = rels.iter().partition(|r| r.1 == Rel::Eq);
    let [(a, _, b), (c, _, d)] = equal[..] else { return Ok(None) };
    let rot = space.rotation_matrix();
    let turned = |l: &Expr, r: &Expr| {
        let e = crate::diff::sub(l.clone(), r.clone());
        rot.as_ref().map_or_else(|| e.clone(), |m| rotate_coords(&e, m, space))
    };
    let (u, v) = (turned(a, b), turned(c, d));
    let ranged: Vec<(String, f64, f64)> = space.ranged().into_iter().filter(|(n, _, _)| u.uses_var(n) || v.uses_var(n)).collect();
    let [(name, lo, hi)] = &ranged[..] else { return Ok(None) };
    // 片方だけが使う文字は、消した式の方が正確（面・立体に分かれる）。整数の条件も
    let whole = [(a, b), (c, d)].iter().any(|(l, r)| crate::shadow::whole(l, r).is_some());
    if !(u.uses_var(name) && v.uses_var(name)) || whole {
        return Ok(None);
    }
    let shown = space.shown();
    if !shown.iter().any(|s| u.uses_var(s) || v.uses_var(s)) {
        return Ok(None);
    }
    let mut consts = space.with_hidden(params);
    consts.remove(name);
    let mut vars: Vec<&str> = shown.iter().map(|s| s.as_ref()).collect();
    vars.push(name);
    let both = Expr::Bin(BinOp::Add, Box::new(u.clone()), Box::new(Expr::Bin(BinOp::Mul, Box::new(Expr::Const(crate::parser::Constant::I)), Box::new(v.clone()))));
    let prog = Program::compile_with(&both, &vars, &consts)?;
    let cuts: Vec<Expr> = cuts.iter().map(|r| crate::shadow::side(r)).map(|e| rot.as_ref().map_or_else(|| e.clone(), |m| rotate_coords(&e, m, space))).collect();
    let mut used = Vec::new();
    [&u, &v].into_iter().chain(&cuts).for_each(|e| e.collect_vars(&mut used));
    used.retain(|n| n != name);
    note_hidden(&used, params);
    let cuts = cuts.iter().map(|e| Program::compile_with(e, &vars, &consts)).collect::<Result<Vec<_>, _>>()?;
    Ok(Some(Plot::Solid { bounds: None, prog, ranges: vec![(*lo, *hi)], names: vec![name.clone()], exact: None, pair: Some(cuts) }))
}

/// 重ねる文字を消した影（[`crate::shadow`]）。重ねる文字を使わない関係だけなら None
fn stacked(rels: &[crate::shadow::Relation], params: &Params, space: &Space) -> Result<Option<Plot>, String> {
    let s = match crate::shadow::of(rels, params, space) {
        Ok(None) => return Ok(None),
        Ok(Some(s)) => s,
        // 正確に消せないときだけ、動かした跡の面・多項式の条件の式に（範囲が無限でもよい）
        Err(why) => {
            if let Some(sheet) = pair_sheet(rels, params, space)? {
                return Ok(Some(sheet));
            }
            // 1 次の等式で消せる文字を先に消す（$x+y+z=0$ の $z=-x-y$）。残りが 1 つ以下なら、式か面になる
            match crate::shadow::straight(rels, params, space) {
                Some((less, left)) if left.ranged().iter().all(|(n, _, _)| less.iter().all(|r| !crate::shadow::uses(r, n))) => crate::shadow::Shadow { parts: vec![less], space: left },
                Some((less, left)) => match pair_sheet(&less, params, &left)? {
                    Some(sheet) => return Ok(Some(sheet)),
                    None => crate::shadow::exact(rels, params, space).ok_or(why)?,
                },
                None => crate::shadow::exact(rels, params, space).ok_or(why)?,
            }
        }
    };
    // 重ねない座標・スライダーは、数だけの関係に決まって図の式に残らないことがある
    let mut used = Vec::new();
    rels.iter().for_each(|(l, _, r)| [l, r].iter().for_each(|e| e.collect_vars(&mut used)));
    let swept = space.ranged();
    used.retain(|v| swept.iter().all(|(n, _, _)| n != v));
    note_hidden(&used, params);
    let mut plots = s
        .parts
        .into_iter()
        .map(|part| match part.as_slice() {
            // 重ねる範囲のどこかで、どの点でも成り立つ・どの点でも成り立たない
            [] => Ok(Err(true)),
            [(Expr::Num(_), _, Expr::Num(_))] => Ok(Err(false)),
            _ => {
                let one = hidden_only_relations(part, params, &s.space, false)?;
                Ok(Ok(crate::shadow::settled(system_of(one, params, &s.space)?)))
            }
        })
        .collect::<Result<Vec<Result<Plot, bool>>, String>>()?;
    let whole = plots.iter().any(|p| matches!(p, Err(true)));
    plots.retain(Result::is_ok);
    if whole || plots.is_empty() {
        crate::expand::set_kind(format!("範囲で重ねた図形（{}）", if whole { "表示範囲のすべての点が入ります。塗っていません" } else { "集合が空です。どの点でも成り立ちません" }));
        return Ok(Some(Plot::Multi(Vec::new())));
    }
    let mut plots: Vec<Plot> = plots.into_iter().flatten().collect();
    Ok(Some(if plots.len() == 1 { plots.remove(0) } else { Plot::Multi(plots) }))
}

/// 図形を作らずに断面の値だけで答えた式の、使った座標とスライダー（断面を動かしたら、画面が計算し直すように）
fn note_hidden(vars: &[String], params: &Params) {
    let used: Vec<String> = vars.iter().filter(|v| coord_index(v).is_some() || params.contains_key(*v)).cloned().collect();
    crate::expand::note_params(&used);
}

/// 連立の関係のうち、表示中の座標を使わず表示していない座標（4D の $w$）を使うものを、断面の値で決めた定数の関係に置き換える（文書 23 の ST3）。
/// 回転していれば、回した後に表示中の座標を使うかで決める（$x$–$w$ の回転なら $w \ge 0$ は表示中の座標の式なので、そのまま）。
/// 成り立つ不等式は $-1 \le 0$（いつも中。不等式の本数は書いたまま）、成り立つ等式は外す、成り立たない関係は $1 \le 0$（どこも外。その断面は空）。
/// 座標を 1 つも使わない関係（$a > 0, b > 0$）は、今までどおりの誤り。全部の関係が表示中の座標を使わない式も、`alone` でなければ誤り
fn hidden_only_relations(rels: Vec<(Expr, Rel, Expr)>, params: &Params, space: &Space, alone: bool) -> Result<Vec<(Expr, Rel, Expr)>, String> {
    let shown = space.shown();
    let shown_err = || format!("表示中の座標（{}）のどれかを使った式にしてください", shown.join(", "));
    let uses_shown = |l: &Expr, r: &Expr| shown.iter().any(|v| l.uses_var(v) || r.uses_var(v));
    let uses_coord = |e: &Expr| {
        let mut vars = Vec::new();
        e.collect_vars(&mut vars);
        vars.iter().any(|v| coord_index(v).is_some())
    };
    let rot = space.rotation_matrix();
    let consts = space.with_hidden(params);
    let mut out = Vec::with_capacity(rels.len());
    let mut any_shown = false;
    let beside = rels.iter().any(|(l, _, r)| uses_coord(l) || uses_coord(r));
    for (l, rel, r) in rels {
        if uses_shown(&l, &r) {
            any_shown = true;
            out.push((l, rel, r));
            continue;
        }
        if !uses_coord(&l) && !uses_coord(&r) {
            let refused = match &l {
                Expr::Var(name) if coord_index(name).is_none() => "パラメータの定義は、1 行に 1 つだけ書いてください".into(),
                _ => shown_err(),
            };
            // 座標の関係と並ぶ、スライダーと数だけの不等式（漸化式の初めの項の |z_0| ≤ 2）は、全体で成り立つかどうかの条件
            let known = |e: &Expr| {
                let mut vars = Vec::new();
                e.collect_vars(&mut vars);
                vars.iter().all(|v| params.contains_key(v))
            };
            if rel == Rel::Eq || !beside || !known(&l) || !known(&r) {
                return Err(refused);
            }
        }
        let (a, b) = match &rot {
            Some(m) => (rotate_coords(&l, m, space), rotate_coords(&r, m, space)),
            None => (l.clone(), r.clone()),
        };
        if uses_shown(&a, &b) {
            any_shown = true;
            out.push((l, rel, r));
            continue;
        }
        let value = |e: &Expr| -> Result<f64, String> {
            let prog = Program::compile_with(e, &[], &consts)?;
            let mut v = [C::new(0.0, 0.0)];
            prog.eval_batch(&[], &mut v);
            Ok(crate::eval::as_real(v[0]))
        };
        // 断面を動かしたら、この関係の真偽が変わるかもしれない（図の式には残らない）
        let mut hidden = Vec::new();
        [&l, &r, &a, &b].iter().for_each(|e| e.collect_vars(&mut hidden));
        note_hidden(&hidden, params);
        let (va, vb) = (value(&a)?, value(&b)?);
        // 断面の値の丸め（スライダーの 0.1 など）で等号の側を落とさないように、少しだけ許す
        let tol = 1e-12 * (1.0 + va.abs() + vb.abs());
        let holds = match rel {
            Rel::Eq => (va - vb).abs() <= tol,
            Rel::Le => va <= vb + tol,
            Rel::Ge => va + tol >= vb,
            Rel::Lt => va < vb,
            Rel::Gt => va > vb,
        };
        match (holds, rel) {
            (true, Rel::Eq) => {}
            (true, _) => out.push((Expr::Num(-1.0), Rel::Le, Expr::Num(0.0))),
            (false, _) => out.push((Expr::Num(1.0), Rel::Le, Expr::Num(0.0))),
        }
    }
    if !any_shown && !alone {
        return Err(shown_err());
    }
    Ok(out)
}

/// 座標の無い式を図にできない誤りの、決まった部分
pub(crate) const NO_COORDINATE: &str = "のどれかを使った式にしてください";

const CONTRADICTION: &str = "解がありません（連立一次方程式が矛盾しています）";

/// 集合の条件のかたまりの図。1 次の等式が矛盾していれば、点が無いので None
pub(crate) fn unless_contradictory(plot: Result<Plot, String>) -> Result<Option<Plot>, String> {
    match plot {
        Ok(p) => Ok(Some(p)),
        Err(e) if e == CONTRADICTION => Ok(None),
        Err(e) => Err(e),
    }
}

/// 連立一次方程式の掃き出し。等式が 2 本以上あり、全部が全座標の 1 次式（係数は数とパラメータ）で、階数が等式の数より小さいとき、
/// 行の簡約形の独立な等式に置き換えた関係の列を返す（不等式はそのまま後ろに付ける）。矛盾していればエラー。
/// 1 次式でない・もう独立・リストや範囲で重ねる座標を使う、なら None（今までの道のまま）。
/// 回転していれば、返す関係は全部、回した後の表示中の座標の式（5 次元の点 (x, y, z, w, w₂) = (1, 0, 0, 0, 0) は、回すと 5 本とも
/// 表示中の座標を使う式になり、前は「等式が多すぎます」で消えていた）
fn reduce_linear(rels: &[(Expr, Rel, Expr)], params: &Params, space: &Space) -> Result<Option<Vec<(Expr, Rel, Expr)>>, String> {
    let eqs: Vec<&(Expr, Rel, Expr)> = rels.iter().filter(|r| r.1 == Rel::Eq).collect();
    let turned = space.rotation_matrix();
    if eqs.len() < 2 || space.complex_coords || turned.is_some() && !space.ranged().is_empty() {
        return Ok(None);
    }
    let n = space.dims;
    // 元の座標 P_k = A_k · q + b_k（q は表示中の座標。表示していない座標は断面の値）
    let affine = space.gpu_affine();
    let coords: Vec<String> = (0..n).map(coord_name).collect();
    let ranged = space.ranged();
    let value = |e: &Expr| -> Option<f64> {
        let mut vars = Vec::new();
        e.collect_vars(&mut vars);
        if vars.iter().any(|v| coord_index(v).is_some()) {
            return None;
        }
        crate::expand::numbers(std::slice::from_ref(e), params).and_then(|v| v.first().copied())
    };
    // 行ごとに [表示中の 3 つの座標の係数, 右辺]
    let mut a = Vec::with_capacity(eqs.len() * 4);
    // 断面にする前の、全部の座標の係数と右辺（断面だけが空なのか、どこにも解が無いのか）
    let mut whole = Vec::with_capacity(eqs.len() * (n + 1));
    for (l, _, r) in &eqs {
        if first_list(l).is_some() || first_list(r).is_some() || ranged.iter().any(|(name, _, _)| l.uses_var(name) || r.uses_var(name)) {
            return Ok(None);
        }
        let e = Expr::Bin(BinOp::Sub, Box::new(l.clone()), Box::new(r.clone()));
        // ⌊x⌋・場合分けは、微分が定数でも 1 次式ではない
        if crate::step_equations::calls_with_coordinates(&e) {
            return Ok(None);
        }
        let mut coef = vec![0.0; n];
        for (k, name) in coords.iter().enumerate() {
            if !e.uses_var(name) {
                continue;
            }
            let Ok(d) = crate::diff::diff(&e, name) else { return Ok(None) };
            let Some(c) = value(&d) else { return Ok(None) };
            coef[k] = c;
        }
        let Some(c0) = value(&e.substitute(&|v: &str| coord_index(v).filter(|&k| k < n).map(|_| Expr::Num(0.0)))) else { return Ok(None) };
        // 表示していない座標は、断面の値を入れて定数の側へ移す
        a.extend((0..3).map(|j| (0..n).map(|k| coef[k] * affine[4 * k + j]).sum::<f64>()));
        a.push(-(c0 + (0..n).map(|k| coef[k] * affine[4 * k + 3]).sum::<f64>()));
        whole.extend(coef);
        whole.push(-c0);
    }
    let red = crate::linalg::Matrix::new(eqs.len(), 4, a).reduce(3);
    let rank = red.pivots.len();
    if (rank..eqs.len()).any(|i| red.rref.at(i, 3) != 0.0) {
        let all = crate::linalg::Matrix::new(eqs.len(), n + 1, whole).reduce(n);
        let nowhere = (all.pivots.len()..eqs.len()).any(|i| all.rref.at(i, n) != 0.0);
        return Err(if nowhere { CONTRADICTION } else { "この断面には解がありません" }.into());
    }
    if rank == eqs.len() {
        return Ok(None);
    }
    let shown = space.shown();
    let mut out: Vec<(Expr, Rel, Expr)> = (0..rank)
        .map(|i| {
            let terms = (0..3).filter(|&j| red.rref.at(i, j) != 0.0).map(|j| (red.rref.at(i, j), Expr::Var(shown[j].clone()))).collect();
            (linear(0.0, terms), Rel::Eq, Expr::Num(red.rref.at(i, 3)))
        })
        .collect();
    // 残りの不等式も、回した後の表示中の座標の式に
    let turn = |e: &Expr| match &turned {
        Some(m) => rotate_coords(e, m, space).substitute(&|v: &str| {
            coord_index(v).filter(|k| !space.axes.contains(k)).map(|k| Expr::Num(if k < n { space.slice.get(k).copied().unwrap_or(0.0) } else { 0.0 }))
        }),
        None => e.clone(),
    };
    out.extend(rels.iter().filter(|r| r.1 != Rel::Eq).map(|(l, rel, r)| (turn(l), *rel, turn(r))));
    Ok(Some(out))
}

/// 式が根号（√・整数でない指数の累乗）を含むか
fn has_radical(e: &Expr) -> bool {
    match e {
        Expr::Call(crate::functions::Func::Sqrt | crate::functions::Func::Surd, _) => true,
        Expr::Bin(BinOp::Pow, a, b) => !matches!(**b, Expr::Num(k) if k.fract() == 0.0) || has_radical(a) || has_radical(b),
        Expr::Neg(a) => has_radical(a),
        Expr::Bin(_, a, b) => has_radical(a) || has_radical(b),
        Expr::Call(_, args) => args.iter().any(has_radical),
        _ => false,
    }
}

/// 関係の列（リストを含まない）を [`Plot::System`] にする
fn system_of(rels: Vec<(Expr, Rel, Expr)>, params: &Params, space: &Space) -> Result<Plot, String> {
    let shown = space.shown();
    let shown_refs: [&str; 3] = [&shown[0], &shown[1], &shown[2]];
    let consts = space.with_hidden(params);
    let rot = space.rotation_matrix();
    // 不等式の両辺に掛かった単調な関数も外す（飽和した所が「等しい」になって、入らない所まで塗らないように）
    let rels: Vec<(Expr, Rel, Expr)> = rels
        .into_iter()
        .map(|(l, rel, r)| match rel {
            Rel::Eq => (l, rel, r),
            Rel::Le | Rel::Lt => {
                let (l, r) = crate::injective::at_most(l, r, params);
                (l, rel, r)
            }
            Rel::Ge | Rel::Gt => {
                let (r, l) = crate::injective::at_most(r, l, params);
                (l, rel, r)
            }
        })
        .collect();
    // 左辺 − 右辺（回転していれば、座標を回した後の座標の式に置き換えてから引く。`rot` が None なら回す前の式）
    let diff_with = |a: &Expr, b: &Expr, rot: &Option<Vec<Vec<f64>>>| -> Result<Program, String> {
        let (a, b) = match rot {
            Some(m) => (rotate_coords(a, m, space), rotate_coords(b, m, space)),
            None => (a.clone(), b.clone()),
        };
        Program::compile_with(&Expr::Bin(BinOp::Sub, Box::new(a), Box::new(b)), &shown_refs, &consts)
    };
    let diff = |a: &Expr, b: &Expr| diff_with(a, b, &rot);
    // 左辺 − 右辺の式（`diff` と同じ。注目する点で記号微分するため。[`take_last_system`]）
    let diff_expr = |a: &Expr, b: &Expr| -> Expr {
        let (a, b) = match &rot {
            Some(m) => (rotate_coords(a, m, space), rotate_coords(b, m, space)),
            None => (a.clone(), b.clone()),
        };
        Expr::Bin(BinOp::Sub, Box::new(a), Box::new(b))
    };
    let mut last = SystemExpr { eqs: Vec::new(), cuts: Vec::new(), shown: shown.clone() };
    let (mut eqs, mut cuts, mut strict) = (Vec::new(), Vec::new(), Vec::new());
    let mut faces = Vec::new();
    let mut eq_rows = Vec::new();
    // 等式の両辺（重根を外し、回した後の表示中の座標の式。代入の道 [`substituted_system`] に使う）
    let mut eq_sides = Vec::new();
    // 境目の面 G = 0 を、表示中の座標の 1 つについて解く（解が 1 つになる座標を先に。同じなら z を先に）
    let solve_face_with = |a: &Expr, b: &Expr, rot: &Option<Vec<Vec<f64>>>| -> Vec<(usize, Program)> {
        let (a, b) = match rot {
            Some(m) => (rotate_coords(a, m, space), rotate_coords(b, m, space)),
            None => (a.clone(), b.clone()),
        };
        let g = Expr::Bin(BinOp::Sub, Box::new(a), Box::new(b));
        let mut best: Vec<(usize, Program)> = Vec::new();
        let mut best_score = (usize::MAX, usize::MAX);
        for axis in [2, 0, 1] {
            let Some(rs) = crate::solve::roots(&g, &shown[axis], &shown_refs, &consts) else { continue };
            let (u, v) = others(axis);
            let Some(progs) = rs.iter().map(|r| Program::compile_with(r, &[shown_refs[u], shown_refs[v]], &consts).ok()).collect::<Option<Vec<_>>>() else {
                continue;
            };
            // 解の数が少ない座標を選ぶ。同じなら、根号（√・奇数乗根）を含まない解（その座標の 1 次式）を選ぶ。
            // 根号の解は、中身が 0 になる所で面が垂直になり、陽関数の格子では細長い三角形と縞になる
            // （0 ≤ −y ≤ x³ + z³ の z = ∛(−y − x³) より、y = −x³ − z³）
            let score = (progs.len(), rs.iter().any(has_radical) as usize);
            if best.is_empty() || score < best_score {
                best = progs.into_iter().map(|p| (axis, p)).collect();
                best_score = score;
            }
        }
        best
    };
    let solve_face = |a: &Expr, b: &Expr| solve_face_with(a, b, &rot);
    for (l, rel, r) in &rels {
        match rel {
            Rel::Eq => {
                // 重根の因数は外す（z² = 0 → z = 0。集合は同じ。[`zero_set_reduced`]）
                let (fl, fr) = zero_set_reduced_pair(l, r, &consts);
                eqs.push(diff(&fl, &fr)?);
                eq_sides.push(match &rot {
                    Some(m) => (rotate_coords(&fl, m, space), rotate_coords(&fr, m, space)),
                    None => (fl.clone(), fr.clone()),
                });
                eq_rows.push((l.clone(), r.clone()));
                last.eqs.push(diff_expr(&fl, &fr));
            }
            Rel::Le | Rel::Lt => {
                cuts.push(diff(l, r)?);
                faces.push(solve_face(l, r));
                last.cuts.push(diff_expr(l, r));
            }
            Rel::Ge | Rel::Gt => {
                cuts.push(diff(r, l)?);
                faces.push(solve_face(r, l));
                last.cuts.push(diff_expr(r, l));
            }
        }
        if *rel != Rel::Eq {
            strict.push(matches!(rel, Rel::Lt | Rel::Gt));
        }
    }
    let mut surface = None;
    let base = match eq_rows.as_slice() {
        // 回す前の形（Plot::Implicit の local）は、不等式の回す前の形と一緒に [`LocalRegion`] が持つ
        [(l, r)] => Some(Box::new(match compile_pair(l.clone(), r.clone(), params, space)? {
            Plot::Implicit { prog, from, sides, local, .. } => {
                surface = local.filter(|_| from.is_none() && !cuts.is_empty());
                Plot::Implicit { prog, from, local: None, gpu: None, slice_source: None, sides }
            }
            p => p,
        })),
        _ => None,
    };
    let gpu = gpu_system(&rels, params, space);
    // 等式（左 − 右。回転した後の、表示中の座標の式）をグレブナー基底で解く
    let eq_exprs: Vec<Expr> = eq_rows
        .iter()
        .map(|(l, r)| {
            let (l, r) = match &rot {
                Some(m) => (rotate_coords(l, m, space), rotate_coords(r, m, space)),
                None => (l.clone(), r.clone()),
            };
            Expr::Bin(BinOp::Sub, Box::new(l), Box::new(r))
        })
        .collect();
    let exact3 = if eq_exprs.len() == 3 { crate::groebner::solve(&eq_exprs, &shown_refs, &consts) } else { None };
    let exact2 = if eq_exprs.len() == 2 {
        let flat: Vec<Expr> = eq_exprs.iter().map(|e| e.substitute(&|v: &str| (v == shown[2]).then_some(Expr::Num(0.0)))).collect();
        crate::groebner::solve(&flat, &shown_refs[..2], &consts)
    } else {
        None
    };
    // 回す前の形: 不等式だけで、回転が表示中の座標どうしだけ（使う座標が全部表示中）で、範囲で重ねる名前を使わないとき。
    // 回転していないときも作る（初めて回すときから、回すだけで描けるように）
    // 陰関数の面と不等式（半球 x² + y² + z² = 9, x > 0）も
    let local = if (eqs.is_empty() || surface.is_some()) && !space.flat_slice {
        let mut used = Vec::new();
        for (l, _, r) in &rels {
            l.collect_vars(&mut used);
            r.collect_vars(&mut used);
        }
        let ranged = space.ranged().iter().any(|(n, _, _)| used.contains(n));
        if !ranged && space.rotation_keeps_shown(&used) {
            let none = None;
            let mut lc = Vec::new();
            let mut lf = Vec::new();
            let mut sides = Vec::new();
            for (l, rel, r) in rels.iter().filter(|r| r.1 != Rel::Eq) {
                let (a, b) = if matches!(rel, Rel::Ge | Rel::Gt) { (r, l) } else { (l, r) };
                lc.push(diff_with(a, b, &none)?);
                lf.push(solve_face_with(a, b, &none));
                sides.push(Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone())));
            }
            let max = sides.into_iter().reduce(|a, b| Expr::Call(crate::functions::Func::Max, vec![a, b]));
            match max.map(|m| Program::compile_with(&m, &shown_refs, &consts)) {
                Some(Ok(max)) => Some(Box::new(LocalRegion { cuts: lc, faces: lf, max, surface })),
                _ => None,
            }
        } else {
            None
        }
    } else {
        None
    };
    let subst = if eq_sides.len() == 2 { substituted_system(&eq_sides, &shown_refs, &consts) } else { None };
    LAST_SYSTEM.with(|s| *s.borrow_mut() = Some(last));
    crate::section_exact::record(rels.clone(), params, space);
    Ok(Plot::System { base, eqs, cuts, strict, faces, exact: [exact3, exact2], gpu, local, scene: None, subst })
}

/// 3D の連立の 2 本の等式（両辺。表示中の座標の式）の片方が「座標 = その座標を使わない式」なら、もう片方へ代入した
/// 平面の陰関数 G(u, v) = 0 と座標の式（文書 22 の RC5。[`crate::system::Substituted`]）。代入した式も重根を外す（x⁴ = 0 → x = 0）。
/// 縦の座標を先に調べ、どちらの式も当たれば書いた順で先の式を代入する
fn substituted_system(sides: &[(Expr, Expr)], shown: &[&str; 3], consts: &Params) -> Option<Box<crate::system::Substituted>> {
    for (k, (l, r)) in sides.iter().enumerate() {
        for axis in [2, 0, 1] {
            let c = shown[axis];
            let h = match (l, r) {
                (Expr::Var(name), e) | (e, Expr::Var(name)) if name == c && !e.uses_var(c) => e,
                _ => continue,
            };
            let (ol, or) = &sides[1 - k];
            let put = |e: &Expr| e.substitute(&|n: &str| (n == c).then(|| h.clone()));
            let (gl, gr) = zero_set_reduced_pair(&put(ol), &put(or), consts);
            let g = Expr::Bin(BinOp::Sub, Box::new(gl), Box::new(gr));
            let (u, v) = others(axis);
            let vars = [shown[u], shown[v]];
            let (Ok(g), Ok(h)) = (Program::compile_with(&g, &vars, consts), Program::compile_with(h, &vars, consts)) else { continue };
            return Some(Box::new(crate::system::Substituted { axis, g, h }));
        }
    }
    None
}

thread_local! {
    static LOOSE_NUMBERS: std::cell::Cell<Loose> = const { std::cell::Cell::new(Loose::No) };
}

/// ∃・∀ を消した式と、集合の計算（$K+D$）の式を組み立てている間の印。∃t ∈ [0, k] を消すと、k の今の値が数として式に入る。そのまま GLSL にすると、k を動かすたびに
/// シェーダーを組み立て直す（▶ が 0.1〜1 秒ずつ止まった）ので、[`gpu_system`] が式の中の数も uniform にする
struct LooseNumbers(Loose);

/// どの数を uniform にするか
#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Loose {
    No,
    /// 式の形を決める小さな数（0・1/2・1・2）は残す
    Most,
    /// 全部（集合の計算では、頂点の座標や半径がちょうど 0・1 になる刻みがある）
    All,
}

impl LooseNumbers {
    fn enter(on: Loose) -> LooseNumbers {
        LooseNumbers(LOOSE_NUMBERS.with(|c| c.replace(if on > c.get() { on } else { c.get() })))
    }
}

impl Drop for LooseNumbers {
    fn drop(&mut self) {
        LOOSE_NUMBERS.with(|c| c.set(self.0));
    }
}

/// uniform にする数の個数の上限（超えたら、今までどおり式に入れたまま）
const MAX_LOOSE: usize = 64;
/// 同じく、集合の計算で。uniform の配列は 1 個で 1 行を使い、どの端末でも使えるのは 224 行まで
const MAX_LOOSE_ALL: usize = 160;

/// 数だけの式の値（文字や知らない形があれば None）
fn number(e: &Expr) -> Option<f64> {
    let v = match e {
        Expr::Num(v) => *v,
        Expr::Neg(a) => -number(a)?,
        Expr::Bin(op, a, b) => {
            let (a, b) = (number(a)?, number(b)?);
            match op {
                BinOp::Add => a + b,
                BinOp::Sub => a - b,
                BinOp::Mul => a * b,
                BinOp::Div => a / b,
                BinOp::Pow => a.powf(b),
            }
        }
        Expr::Call(crate::functions::Func::Sqrt, args) if args.len() == 1 => number(&args[0])?.sqrt(),
        _ => return None,
    };
    v.is_finite().then_some(v)
}

/// 式の中の数を、uniform の名前 `#値`・`#番号:値`（値は [`loose_value`] で読む）に替える。冪の指数と、[`Loose::Most`] なら小さな数は残す。
/// 数だけの部分（$\frac{617}{180}$）は 1 つの数にまとめる（分子と分母を別々に逃がすと、たまたま同じ整数が出るかどうかで式の形が変わる）
/// `apart` なら、同じ値でも出てくる所ごとに別の名前にする（まとめると、スライダーの刻みでたまたま同じ値になったときに式の形が変わる）
fn loosen(e: &Expr, all: bool, apart: bool, names: &mut Vec<String>) -> Expr {
    if let Some(v) = number(e).filter(|_| !matches!(e, Expr::Num(_))) {
        return loosen(&Expr::Num(v), all, apart, names);
    }
    let mut go = |e: &Expr| Box::new(loosen(e, all, apart, names));
    match e {
        Expr::Num(v) if v.is_finite() && (all || ![0.0, 0.5, 1.0, 2.0].contains(&v.abs())) => {
            let name = if apart { format!("#{}:{v:?}", names.len()) } else { format!("#{v:?}") };
            if !names.contains(&name) {
                names.push(name.clone());
            }
            Expr::Var(name)
        }
        Expr::Neg(a) => Expr::Neg(go(a)),
        Expr::Bin(BinOp::Pow, a, b) => Expr::Bin(BinOp::Pow, go(a), b.clone()),
        Expr::Bin(op, a, b) => Expr::Bin(*op, go(a), go(b)),
        Expr::Call(f, args) => Expr::Call(*f, args.iter().map(|a| loosen(a, all, apart, names)).collect()),
        _ => e.clone(),
    }
}

/// [`loosen`] が作った名前の値
pub fn loose_value(name: &str) -> Option<f64> {
    name.strip_prefix('#')?.rsplit(':').next()?.parse().ok()
}

/// 連立方程式・不等式の、GPU の描き方の式（[`GpuSystem`]）。どれかの式がコンパイルできなければ None（今までどおり、式に畳み込んだ形で描く）
fn gpu_system(rels: &[(Expr, Rel, Expr)], params: &Params, space: &Space) -> Option<Box<GpuSystem>> {
    let sides: Vec<(bool, Expr)> = rels
        .iter()
        .map(|(l, rel, r)| match rel {
            Rel::Eq => {
                let (l, r) = zero_set_reduced_pair(l, r, params);
                (true, Expr::Bin(BinOp::Sub, Box::new(l), Box::new(r)))
            }
            Rel::Le | Rel::Lt => (false, Expr::Bin(BinOp::Sub, Box::new(l.clone()), Box::new(r.clone()))),
            Rel::Ge | Rel::Gt => (false, Expr::Bin(BinOp::Sub, Box::new(r.clone()), Box::new(l.clone()))),
        })
        .collect();
    let coords: Vec<String> = (0..space.dims).map(coord_name).collect();
    let names: Vec<String> = params
        .iter()
        .filter(|(n, v)| v.im == 0.0 && !coords.contains(n) && sides.iter().any(|(_, e)| e.uses_var(n)))
        .map(|(n, _)| n.clone())
        .collect();
    let mut cs = params.clone();
    for n in names.iter().chain(&coords) {
        cs.remove(n);
    }
    let build = |sides: &[(bool, Expr)], names: Vec<String>| {
        let mut vars: Vec<&str> = coords.iter().map(String::as_str).collect();
        vars.extend(names.iter().map(String::as_str));
        let (mut eqs, mut cuts) = (Vec::new(), Vec::new());
        for (is_eq, e) in sides {
            let p = Program::compile_with(e, &vars, &cs).ok()?;
            if *is_eq { eqs.push(p) } else { cuts.push(p) }
        }
        Some(Box::new(GpuSystem { eqs, cuts, params: names, dims: space.dims }))
    };
    let which = LOOSE_NUMBERS.with(std::cell::Cell::get);
    let tries: &[(bool, usize)] = match which {
        Loose::No => &[],
        Loose::Most => &[(false, MAX_LOOSE)],
        Loose::All => &[(true, MAX_LOOSE_ALL), (false, MAX_LOOSE_ALL)],
    };
    for &(apart, most) in tries {
        let mut loose = names.clone();
        let open: Vec<(bool, Expr)> = sides.iter().map(|(is_eq, e)| (*is_eq, loosen(e, which == Loose::All, apart, &mut loose))).collect();
        if loose.len() <= names.len() + most {
            if let Some(g) = build(&open, loose) {
                return Some(g);
            }
        }
    }
    build(&sides, names)
}

/// 1 つの文字 `var` を [lo, hi] で動かした F = 0 の通過領域の、min F と −max F の陰関数（両方が非正の所が通過領域）。
/// 片方が 0 ならもう片方は必ず非正なので、境界面同士の切り取りは要らない。
/// F が `var` について 2 次以下の多項式と、それを絶対値・max・min でつないだ式なら正確（係数が座標によってもよい）、それ以外は `n` 等分した点と放物線の補間での近似（[`crate::sweep`]）
///
/// 動かす文字が 2 つ以上なら、1 つずつ順に消去する（最小の最小は、まとめた最小。2 次式で端の無い範囲なら、消去した後も 2 次式）。
/// 端は ±∞ でもよい
fn sweep_bounds(f: &Expr, ranged: &[(String, f64, f64)], n: usize, axes: &[&str], params: &Params) -> Option<Box<SweepBounds>> {
    let (low, high, exact) = sweep_ends(f, ranged, n, params)?;
    swept(low, high, exact, ranged, n, axes, params)
}

/// 段（⌊a⌋ など）が一定の区間ごとの [`sweep_bounds`] の和: どれかの区間で、両方が 0 以下
fn stepped_bounds(pieces: &[(Expr, (f64, f64))], name: &str, n: usize, axes: &[&str], params: &Params) -> Option<Box<SweepBounds>> {
    use crate::functions::Func::{Max, Min};
    let (mut whole, mut all) = (None, true);
    for (f, (lo, hi)) in pieces {
        let range = [(name.to_string(), *lo, *hi)];
        let f = crate::sweep_poles::cleared(f, &range, axes, params).unwrap_or_else(|| f.clone());
        let (low, high, exact) = sweep_ends(&f, &range, n, params)?;
        all &= exact;
        let g = Expr::Call(Max, vec![low, high]);
        whole = Some(match whole {
            None => g,
            Some(w) => Expr::Call(Min, vec![w, g]),
        });
    }
    let range = [(name.to_string(), pieces.first()?.1 .0, pieces.last()?.1 .1)];
    swept(whole?, Expr::Num(-1.0), all, &range, n, axes, params)
}

fn swept(low: Expr, high: Expr, exact: bool, ranged: &[(String, f64, f64)], n: usize, axes: &[&str], params: &Params) -> Option<Box<SweepBounds>> {
    let var = ranged.iter().map(|(n, _, _)| n.as_str()).collect::<Vec<_>>().join("・");
    let compile = |e: &Expr| Program::compile_with(e, axes, params).ok();
    let note = (!exact).then(|| format!("{var} の範囲を {n} 等分した点と、その間の放物線での近似"));
    Some(Box::new(SweepBounds { progs: [compile(&low)?, compile(&high)?], note }))
}

/// 動かした F の最小と、−F の最小の式と、正確か
fn sweep_ends(f: &Expr, ranged: &[(String, f64, f64)], n: usize, params: &Params) -> Option<(Expr, Expr, bool)> {
    if ranged.is_empty() || ranged.iter().any(|(_, lo, hi)| !(lo < hi)) {
        return None;
    }
    // 絶対値・max の折れ目（超立方体の面）も正確に
    let least = |f: Expr| {
        ranged.iter().fold(crate::sweep::Extremum { expr: f, exact: true }, |m, (var, lo, hi)| {
            let next = crate::sweep::sharp_minimum(&m.expr, var, (*lo, *hi), n, params);
            crate::sweep::Extremum { exact: m.exact && next.exact, ..next }
        })
    };
    let (low, high) = (least(f.clone()), least(crate::diff::neg(f.clone())));
    Some((low.expr, high.expr, low.exact && high.exact))
}

/// 左辺 = 右辺（リストを含まない）の式をコンパイルする（陽関数・陰関数・範囲で重ねた立体）
fn compile_pair(l: Expr, r: Expr, params: &Params, space: &Space) -> Result<Plot, String> {
    compile_pair_with(l, r, params, space, true)
}

/// [`compile_pair`]。`combine` が真なら、f64 で桁落ちする陰関数を厳密の道でまとめた式で作り直す（文書 22 の RC4。[`combine_cancelled`]）
fn compile_pair_with(l: Expr, r: Expr, params: &Params, space: &Space, combine: bool) -> Result<Plot, String> {
    let shown = space.shown();
    let shown_refs: [&str; 3] = [&shown[0], &shown[1], &shown[2]];
    let consts = space.with_hidden(params);
    let rot = space.rotation_matrix();
    let written = (!space.flat_slice).then(|| vec![(l.clone(), Rel::Eq, r.clone())]);
    let mut slice_source = None;

    // 陽関数の右辺が f64 で桁落ちする式（y = 10²⁰ + x² − 10²⁰ が 0 の線になる。文書 22 の RC16・issue #367）は、
    // 右辺を厳密の道でまとめた式 y = x² として作り直す（回す・切り口にするなど、この後の陽関数の道は全部まとめた式で動く）
    if combine {
        if let Some((axis, left)) = explicit_split(&l, &r, &shown) {
            if let Some((c, note)) = combine_explicit(axis, if left { &r } else { &l }, params, &shown, &shown_refs, &consts)? {
                crate::ellipsis::record_note(note);
                let v = Expr::Var(shown[axis].clone());
                let (l, r) = if left { (v, c) } else { (c, v) };
                return compile_pair_with(l, r, params, space, false);
            }
        }
    }

    // 陽関数で、回転が表示中の座標どうしだけなら、曲面をそのまま回せばよい（媒介変数表示と同じ扱い）
    if let Some(rot) = rot.as_ref().filter(|_| !space.ranged().iter().any(|(n, _, _)| l.uses_var(n) || r.uses_var(n))) {
        let mut used = Vec::new();
        l.collect_vars(&mut used);
        r.collect_vars(&mut used);
        if space.rotation_keeps_shown(&used) {
            if let Some(p) = find_explicit(&l, &r, &shown, &consts)? {
                // 2D の切り口で縦の座標を使う陽関数は、陰関数として計算し直す（Space::flat_slice を参照）
                let vertical = matches!(&p, Plot::Explicit { axis, prog, .. } if *axis == 2 || prog.uses_var_index(1));
                let tilted = space.axes[..2].iter().any(|&a| rot[space.axes[2]][a].abs() > 1e-12);
                if !(space.flat_slice && (vertical || tilted)) {
                    return Ok(match p {
                        Plot::Explicit { axis, names, prog, expr, .. } => Plot::Explicit { axis, names, prog, expr, rotated: true },
                        other => other,
                    });
                }
                slice_source = Some(Box::new(p));
            }
        }
    }

    // 表示していない座標が絡む回転でも、傾いた座標系の陽関数になるなら、陽関数のまま描く（段差・壁・色分けが残る）。
    // 2D の切り口（Space::flat_slice）と、範囲で重ねる名前を使う式は、今までどおり陰関数・立体にする
    if let Some(m) = &rot {
        if !space.flat_slice && space.shade.is_none() {
            let ranged = space.ranged();
            let (rl, rr) = (rotate_coords(&l, m, space), rotate_coords(&r, m, space));
            if !ranged.iter().any(|(n, _, _)| rl.uses_var(n) || rr.uses_var(n)) {
                if let Some(p) = tilted(&l, &r, m, &consts, space)? {
                    return Ok(p);
                }
            }
        }
    }

    // 陰関数で、回転が表示中の座標どうしだけなら、回す前の F も作っておく（形を回すだけで描ける）。
    // 回転が無いときも作る（式を入れて初めて回すときから、回す前の形を回すだけで描けるように。Worker が面を返した後に作る）。
    // 陽関数は上の道で描く。2D の切り口・範囲で重ねる名前を使う式は、今までどおり回した F だけ
    // 範囲で重ねる名前は、陽関数かどうかを調べる前に除く（重ねるパラメータは、陽関数の判定では使えない変数としてエラーになる）
    let ranged = space.ranged().iter().any(|(n, _, _)| l.uses_var(n) || r.uses_var(n));
    let local = if !space.flat_slice && !ranged && find_explicit(&l, &r, &shown, &consts)?.is_none() {
        let mut used = Vec::new();
        l.collect_vars(&mut used);
        r.collect_vars(&mut used);
        if space.rotation_keeps_shown(&used) && shown.iter().any(|v| l.uses_var(v) || r.uses_var(v)) {
            // 重根の書き換え（[`zero_set_reduced`]。下の `prog`・`gpu` と同じ）
            let (fl, fr) = zero_set_reduced_pair(&l, &r, params);
            let f = Expr::Bin(BinOp::Sub, Box::new(fl), Box::new(fr));
            Some((Program::compile_with(&f, &shown_refs, &consts)?, f))
        } else {
            None
        }
    } else {
        None
    };
    let local = local.map(|(p, _)| p);

    // 陽関数（z = f(x, y) など）を回して陰関数として計算し直すときは、その形を覚えておく。
    // 複素数の色分けをしているなら、f の代わりに高さ（|f|・Re f・Im f）を使う（f のままだと実数にならない）
    let mut from = None;
    let (l, r) = if rot.is_some() {
        match find_explicit(&l, &r, &shown, &consts)? {
            Some(p @ Plot::Explicit { .. }) => {
                from = Some(p.kind_label());
                match space.complex_height {
                    Some(h) => wrap_explicit_side(l, r, &shown, h),
                    None => (l, r),
                }
            }
            _ => (l, r),
        }
    } else {
        (l, r)
    };

    // GPU の光線の描き方の F: 回転・断面を入れる前の元の座標の式（[`GpuImplicit`]）。光線の描き方が苦手な形は、同じ解の得意な形に言い換える
    // 重根（偶数乗の因数）は外した形で（[`zero_set_reduced`]。集合は同じ）
    let unrotated = {
        let (fl, fr) = zero_set_reduced_pair(&l, &r, params);
        gpu_friendly(&fl, &fr)
    };
    // 回す前の両辺（桁落ちをまとめる式の元。文書 22 の RC4）。回した陽関数は陽関数の形なので、まとめない
    let unrotated_sides = (combine && from.is_none()).then(|| (l.clone(), r.clone()));
    // 回転していれば、元の座標 p を回転後の座標 q の式に置き換える
    let (l, r) = match &rot {
        Some(m) => (rotate_coords(&l, m, space), rotate_coords(&r, m, space)),
        None => (l, r),
    };

    // 範囲で重ねる名前を使っていれば、立体
    let ranged: Vec<(String, f64, f64)> =
        space.ranged().into_iter().filter(|(n, _, _)| l.uses_var(n) || r.uses_var(n)).collect();
    if !ranged.is_empty() {
        let mut vars: Vec<&str> = shown_refs.to_vec();
        vars.extend(ranged.iter().map(|(n, _, _)| n.as_str()));
        // w ∈ ℤ だけの行: 等分した点では、整数を通らない
        if crate::shadow::whole(&l, &r).is_some() {
            let mut still = space.clone();
            still.rotation.iter_mut().for_each(|a| *a = 0.0);
            if let Ok(Some(plot)) = stacked(&[(l.clone(), Rel::Eq, r.clone())], params, &still) {
                return Ok(plot);
            }
        }
        let f = Expr::Bin(BinOp::Sub, Box::new(l), Box::new(r));
        let prog = Program::compile_with(&f, &vars, &consts)?;
        // 範囲の中に極があると中間値の定理が使えないので、分母を払う（x/a = a + y）
        let whole = crate::sweep_poles::cleared(&f, &ranged, &shown_refs, &consts);
        let inside = crate::sweep_poles::defined(&f, &ranged, &consts);
        // 段の中身が座標にもよる（y = ⌊a/(1 + x²)⌋）なら、段の値で分ける
        let by_value = match inside.as_slice() {
            [one] if !prog.has_complex_const() => crate::sweep_steps::moving(&f, one, space.samples, &shown_refs, &consts, crate::expand::view_box()),
            _ => None,
        };
        let by_value = match by_value {
            Some(crate::sweep_steps::Steps::Lines(parts)) => {
                let mut still = space.clone();
                still.rotation.iter_mut().for_each(|a| *a = 0.0);
                return parts.into_iter().map(|p| system_of(p, params, &still).map(crate::shadow::settled)).collect::<Result<Vec<_>, _>>().map(Plot::Multi);
            }
            Some(crate::sweep_steps::Steps::Fill(e, exact)) => swept(e, Expr::Num(-1.0), exact, &inside, space.samples, &shown_refs, &consts),
            None => None,
        };
        let steps = if let [one] = inside.as_slice() { crate::sweep_poles::pieces(&f, one, &consts) } else { None };
        // 段を数に直すと動かす文字が残らない（y = ⌊a⌋）なら、塗りでなく、段ごとの線・面
        if let Some(steps) = steps.as_ref().filter(|s| !prog.has_complex_const() && s.iter().all(|p| !p.0.uses_var(&inside[0].0))) {
            let mut still = space.clone();
            still.rotation.iter_mut().for_each(|a| *a = 0.0);
            return steps.iter().map(|p| compile_pair_with(p.0.clone(), Expr::Num(0.0), params, &still, combine)).collect::<Result<Vec<_>, _>>().map(Plot::Multi);
        }
        let bounds = if prog.has_complex_const() { None } else if by_value.is_some() { by_value } else if let Some(steps) = steps { stepped_bounds(&steps, &inside[0].0, space.samples, &shown_refs, &consts) } else { sweep_bounds(whole.as_ref().unwrap_or(&f), &inside, space.samples, &shown_refs, &consts) };
        // 複素数の等式の跡は面なので、範囲が無限でも描ける（complex_sheet）
        let sheet = prog.has_complex_const() && ranged.len() == 1;
        if bounds.is_none() && !sheet && ranged.iter().any(|(_, a, b)| a.is_infinite() || b.is_infinite()) {
            return Err("この式は、範囲を決めないと重ねられません".into());
        }
        return Ok(Plot::Solid {
            bounds,
            prog,
            ranges: ranged.iter().map(|&(_, a, b)| (a, b)).collect(),
            names: ranged.into_iter().map(|(n, _, _)| n).collect(),
            exact: None,
            pair: None,
        });
    }

    // 片方が表示中の座標1つだけで、もう片方にその座標が無ければ陽関数（回転すると陰関数になる）
    if let Some(p) = find_explicit(&l, &r, &shown, &consts)? {
        return Ok(p);
    }
    if !shown.iter().any(|v| l.uses_var(v) || r.uses_var(v)) {
        // 表示していない座標だけの等式（4D の $w^2=1$）: この断面は、全部か空
        let mut vars = Vec::new();
        l.collect_vars(&mut vars);
        r.collect_vars(&mut vars);
        if vars.iter().any(|v| coord_index(v).is_some()) {
            let value = |e: &Expr| -> Result<C, String> {
                let mut v = [C::new(0.0, 0.0)];
                Program::compile_with(e, &[], &consts)?.eval_batch(&[], &mut v);
                Ok(v[0])
            };
            let (a, b) = (value(&l)?, value(&r)?);
            let holds = (a - b).norm() <= 1e-12 * (1.0 + a.norm() + b.norm());
            note_hidden(&vars, params);
            crate::expand::set_kind(format!("陰関数（{}）", if holds { crate::section_point::WHOLE } else { "この断面は空です" }));
            return Ok(Plot::Multi(Vec::new()));
        }
        return Err(format!("表示中の座標（{}）のどれかを使った式にしてください", shown.join(", ")));
    }
    // `sides` は書いたままの両辺（桁落ちの確かめ。文書 21 の RD9）。描く F は、重根の因数の正の整数乗と絶対値を外した形
    // （(x²+y²−1)⁸ = 0 → x²+y²−1 = 0。集合は同じ。文書 22 の RC2・D1）
    // f64 で桁落ちする式（10²⁰ + y = 10²⁰ + x²）は、両辺の差を厳密の道でまとめた式 y − x² = 0 として作り直す（文書 22 の RC4・D4）
    if let Some(orig) = &unrotated_sides {
        if let Some((c, note)) = combine_cancelled(orig, &l, &r, rot.as_deref(), params, space, &shown_refs, &consts) {
            crate::ellipsis::record_note(note);
            return compile_pair_with(c, Expr::Num(0.0), params, space, false);
        }
    }
    let (l, r) = match crate::claim::out_of_scale(&l, &r, &shown_refs, &consts) {
        // 10⁻²⁰(x² + y² − 1) = 0: 両辺に同じ数を掛けても集合は同じ。値が小さすぎて「どこでも 0」に見えないように
        Some(k) => {
            let times = |e: Expr| Expr::Bin(BinOp::Mul, Box::new(Expr::Num(k)), Box::new(e));
            (times(l), times(r))
        }
        None => (l, r),
    };
    let sides = Some(Box::new([l.clone(), r.clone()]));
    let (l, r) = zero_set_reduced_pair(&l, &r, &consts);
    let f = Expr::Bin(BinOp::Sub, Box::new(l), Box::new(r));
    let prog = Program::compile_with(&f, &shown_refs, &consts)?;
    LAST_SHAPE.with(|s| *s.borrow_mut() = Some(ShapeExpr::Implicit(f.clone(), shown.clone())));
    // 線・点だけの解として描く式・複素数の陰関数（i を含む式）は、回す前の形（面のメッシュを 3D オブジェクトとして回す）を使わない
    let local = local.filter(|_| prog.common_zero_sets().is_none() && prog.lower_dim_parts().is_none() && !prog.has_complex_const());
    // GPU の描き方の F: 回転・断面を入れる前の、元の座標 x, y, z, w, … の式。実数のスライダーのパラメータも変数として残す
    // （複素数のパラメータは定数のまま）。範囲で重ねる名前を使う式は、上で立体になっているので、ここには来ない
    let gpu = {
        let coords: Vec<String> = (0..space.dims).map(coord_name).collect();
        let names: Vec<String> =
            params.iter().filter(|(n, v)| v.im == 0.0 && unrotated.uses_var(n) && !coords.contains(n)).map(|(n, _)| n.clone()).collect();
        let mut cs = params.clone();
        for n in names.iter().chain(&coords) {
            cs.remove(n);
        }
        let mut vars: Vec<&str> = coords.iter().map(String::as_str).collect();
        vars.extend(names.iter().map(String::as_str));
        Program::compile_with(&unrotated, &vars, &cs).ok().map(|p| Box::new(GpuImplicit { prog: p, params: names, dims: space.dims }))
    };
    if let Some(rels) = written {
        crate::section_exact::record(rels, params, space);
    }
    Ok(Plot::Implicit { prog, from, local, gpu, slice_source, sides })
}

/// f64 で桁落ちする等式（文書 22 の RC4・D4）を、両辺の差を厳密の道でまとめた式（回す前の座標の式）にする。読み方の行の文と組で返す。
/// `orig` は回す前の両辺、`l`・`r` は回した後の表示中の座標の式（桁落ちを見る格子の式）。
///
/// - 桁落ちの判定は [`crate::claim::cancels_in_f64`]（10²⁰ + y = 10²⁰ + x² の差がどこでも 0・10¹⁵ の 0.125 の階段）
/// - まとめるのは [`crate::claim::combined_difference`]。差が 0（本当の恒等式）・厳密の道に無い関数・仕事が多すぎるなら None（今の道のまま）
/// - まとめた式にも桁落ちが残る・元の式の値がある所でまとめた式に値が無いなら None
/// - 元の式がどこでも定義されると形から分からなければ、まとめた式に 0·(l − r) を足して、元の式の定義される所で切る
///   （10²⁰ + y + ln x = 10²⁰ + x² + ln x をまとめた y − x² は、ln x の無い所を落とす）
#[allow(clippy::too_many_arguments)]
fn combine_cancelled(
    orig: &(Expr, Expr), l: &Expr, r: &Expr, rot: Option<&[Vec<f64>]>, params: &Params, space: &Space, shown: &[&str; 3], consts: &Params,
) -> Option<(Expr, String)> {
    if !crate::claim::cancels_in_f64(l, r, shown, consts) {
        return None;
    }
    let c = crate::claim::combined_difference(&orig.0, &orig.1, params)?;
    let seen = match rot {
        Some(m) => rotate_coords(&c.expr, m, space),
        None => c.expr.clone(),
    };
    let zero = Expr::Num(0.0);
    if crate::claim::cancels_in_f64(&seen, &zero, shown, consts) || !crate::claim::defined_wherever(&seen, l, r, shown, consts) {
        return None;
    }
    let b = |e: Expr| Box::new(e);
    let expr = if crate::claim::defined_everywhere(&orig.0) && crate::claim::defined_everywhere(&orig.1) {
        c.expr
    } else {
        let mark = Expr::Bin(BinOp::Mul, b(Expr::Num(0.0)), b(Expr::Bin(BinOp::Sub, b(orig.0.clone()), b(orig.1.clone()))));
        Expr::Bin(BinOp::Add, b(c.expr), b(mark))
    };
    Some((expr, cancelled_note(&c.cancelled, &format!("{}=0", c.tex))))
}

/// 桁落ちをまとめて描いたときの読み方の行（文書 22 の D4）: 「打ち消し合う 10²⁰ を先にまとめて、`drawn` として描きました」。
/// `cancelled` は打ち消し合った項の LaTeX（空なら「打ち消し合う大きな項」）
fn cancelled_note(cancelled: &[String], drawn: &str) -> String {
    let what = if cancelled.is_empty() { r"\text{打ち消し合う大きな項}".to_string() } else { format!(r"\text{{打ち消し合う}}\ {}", cancelled.join(r"\text{、}")) };
    format!(r"{what}\ \text{{を先にまとめて、}}\ {drawn}\ \text{{として描きました}}")
}

/// 陽関数の右辺の桁落ちをまとめられないとき（文書 22 の RC16）の誤りの文
pub const EXPLICIT_CANCELLED: &str = "値が桁落ちして形を描けません（打ち消し合う大きな項を、厳密値の道でまとめられません）";

/// まとめられない陽関数の桁落ちを「形を描けません」とする丸めの割合（[`crate::claim::explicit_rounding`]。描く尺度の 10⁻³ ≒ 画面の 1 画素）。
/// これより小さい丸めは画面で見えないので、今の式のまま描く（遠くを見る表示範囲 y ∈ [10¹² − 1, 10¹² + 1] の y = x + 10¹² は 10⁻⁴）
const VISIBLE_ROUNDING: f64 = 1e-3;

/// 陽関数「表示中の座標 `axis` = f」の f が f64 で桁落ちする（[`crate::claim::explicit_rounding`] が [`crate::claim::CANCEL_RATIO`] を超える）なら、
/// f を厳密の道でまとめた式と、読み方の行の文（RC4 と同じ文で、`y=x^{2}` として描きました）。文書 22 の RC16・issue #367。
///
/// - 桁落ちしなければ Ok(None)（今の道。f の足し引きの項が 1 つなら格子も計算しない）
/// - まとめた値が 0（(10²⁰ + x) − 10²⁰ − x。f64 では −x）なら、式 0
/// - f がどこでも定義されると形から分からなければ、まとめた式に 0·f を足して、f の定義される所で切る（RC4 と同じ）
/// - スライダーの今の値で、高い精度（200 ビット）でもどこでも 0 なら、桁落ちではない（[`crate::claim::vanishes_now`]）
/// - まとめられない（厳密の道に無い関数・仕事が多すぎる）・まとめた式にも桁落ちが残る・f の値がある所でまとめた式に値が無いときは、
///   丸めが [`VISIBLE_ROUNDING`] を超えれば Err（形を描けません。黙って違う形を描かない）、超えなければ Ok(None)（今の式のまま）
fn combine_explicit(
    axis: usize, f: &Expr, params: &Params, shown: &[String; 3], shown_refs: &[&str; 3], consts: &Params,
) -> Result<Option<(Expr, String)>, String> {
    use crate::claim::{explicit_rounding, CANCEL_RATIO};
    let ratio = explicit_rounding(axis, f, shown_refs, consts);
    if ratio.is_nan() || ratio <= CANCEL_RATIO {
        return Ok(None);
    }
    let zero = Expr::Num(0.0);
    let combined = crate::claim::combined_value(f, params).filter(|c| {
        explicit_rounding(axis, &c.expr, shown_refs, consts) <= CANCEL_RATIO && crate::claim::defined_wherever(&c.expr, f, &zero, shown_refs, consts)
    });
    let Some(c) = combined else {
        if ratio <= VISIBLE_ROUNDING {
            return Ok(None);
        }
        // スライダーの今の値でどこでも 0 の差（k = 1 の f'(1) − 1・sin k − sin 1）は、桁が足りないのではない
        return match crate::claim::vanishes_now(f, shown_refs, consts) {
            Some(true) => Ok(None),
            Some(false) => Ok(Some((Expr::Bin(BinOp::Mul, Box::new(zero), Box::new(f.clone())), cancelled_note(&[], &format!("{}=0", crate::ellipsis::tex_of(&Expr::Var(shown[axis].clone()))))))),
            None => Err(EXPLICIT_CANCELLED.into()),
        };
    };
    let b = |e: Expr| Box::new(e);
    let expr = if crate::claim::defined_everywhere(f) {
        c.expr
    } else {
        let mark = Expr::Bin(BinOp::Mul, b(Expr::Num(0.0)), b(f.clone()));
        Expr::Bin(BinOp::Add, b(c.expr), b(mark))
    };
    let name = crate::ellipsis::tex_of(&Expr::Var(shown[axis].clone()));
    Ok(Some((expr, cancelled_note(&c.cancelled, &format!("{name}={}", c.tex)))))
}

/// 式が表示中の 3 つの座標を全部使うか（= の無い式なら 3 変数の関数。[`scalar`]）
fn uses_all_shown(e: &Expr, space: &Space) -> bool {
    space.shown().iter().all(|v| e.uses_var(v))
}

/// 3 変数の関数の行（`=` の無い、表示中の 3 つの座標を全部使う 1 つの式）か。2D の切り口の位置でずらさない（[`shift_chains`]）:
/// 値は描くときに「縦の座標 = 位置 c」の平面の上で計算する（lib.rs の 2D の値の塗り）
fn scalar_row(c: &crate::parser::Chain, space: &Space) -> bool {
    c.rels.is_empty() && c.exprs.len() == 1 && !matches!(c.exprs[0], Expr::Tuple(_) | Expr::Matrix { .. }) && uses_all_shown(&c.exprs[0], space)
}

/// 3 変数の関数（[`Plot::Scalar`]。文書 10 の SL3・D4）。変数は表示中の 3 つの座標（回転していれば回した後の座標。
/// 表示していない座標は断面の値）。範囲で重ねる名前・リストは使えない
fn scalar(e: Expr, params: &Params, space: &Space) -> Result<Plot, String> {
    if first_list(&e).is_some() {
        return Err("3 変数の関数では、リストは使えません".into());
    }
    if let Some((n, _, _)) = space.ranged().into_iter().find(|(n, _, _)| e.uses_var(n)) {
        return Err(format!("3 変数の関数では、範囲で重ねる {n} は使えません（次元の設定で固定にしてください）"));
    }
    let shown = space.shown();
    let shown_refs: [&str; 3] = [&shown[0], &shown[1], &shown[2]];
    let rotated = match space.rotation_matrix() {
        Some(m) => rotate_coords(&e, &m, space),
        None => e.clone(),
    };
    let prog = Program::compile_with(&rotated, &shown_refs, &space.with_hidden(params))?;
    let gpu = gpu_value(&e, params, space);
    Ok(Plot::Scalar { prog, expr: Box::new(e), gpu })
}

/// 値を画素ごとに塗るための、元の座標の式（陰関数の gpu と同じ作り方。スライダーの実数のパラメータは変数として残す）
pub fn gpu_value(e: &Expr, params: &Params, space: &Space) -> Option<Box<GpuImplicit>> {
    let coords: Vec<String> = (0..space.dims).map(coord_name).collect();
    let names: Vec<String> =
        params.iter().filter(|(n, v)| v.im == 0.0 && e.uses_var(n) && !coords.contains(n)).map(|(n, _)| n.clone()).collect();
    let mut cs = params.clone();
    for n in names.iter().chain(&coords) {
        cs.remove(n);
    }
    let mut vars: Vec<&str> = coords.iter().map(String::as_str).collect();
    vars.extend(names.iter().map(String::as_str));
    Program::compile_with(e, &vars, &cs).ok().map(|p| Box::new(GpuImplicit { prog: p, params: names, dims: space.dims }))
}

/// 傾いた座標系の陽関数の変数 u, v の名前（利用者が打てない名前にして、パラメータ u・v と衝突しないようにする）
pub const TILT_U: &str = "#u";
pub const TILT_V: &str = "#v";

/// 回転した陽関数 p_a = f(p_k : k ∈ U) を、傾いた直交座標系の陽関数 t = g(u, v) にする（[`Plot::Tilted`]）。
///
/// 元の座標 p_k は表示中の点 q の 1 次式 p_k = β_k + L_k · q。f が使う座標の L_k が張る空間 W に垂直な向き e₃ を「高さ」にとると、
/// q = u e₁ + v e₂ + t e₃（e₁, e₂ は e₃ に垂直）で p_k（k ∈ U）は t によらないので、
/// t = (f(p_k(u, v)) − β_a − (L_a·e₁) u − (L_a·e₂) v) / (L_a·e₃)。
/// 原点は 0 にとる（どこにとっても同じ形になるので、表示範囲を知らなくてよい）。
///
/// 使えない場合は None（今までどおり陰関数にする）: 陽関数でない、W の次元が 3（f が 3 つ以上の独立な向きを使う）、
/// L_a の W に垂直な成分の長さが 0.05 未満（面が「高さ」の向きにほぼ平行で、傾きすぎる）
fn tilted(l: &Expr, r: &Expr, m: &[Vec<f64>], consts: &Params, space: &Space) -> Result<Option<Plot>, String> {
    let shown = space.shown();
    let Some(explicit) = find_explicit(l, r, &shown, consts)? else {
        return Ok(None);
    };
    let label = explicit.kind_label();
    let Plot::Explicit { axis, .. } = explicit else {
        return Ok(None);
    };
    // 左辺の座標 a と、f の式（find_explicit と同じく左辺を優先）
    let name = &shown[axis];
    let f = if matches!(l, Expr::Var(v) if v == name) && !r.uses_var(name) { r } else { l };
    let a = space.axes[axis];

    let n = space.dims;
    let rn = rot_dims(n);
    let c = |j: usize| space.center.get(j).copied().unwrap_or(0.0);
    let s = space.axes;
    // p_k = β_k + L_k · q
    let lk = |k: usize| -> [f64; 3] { [m[s[0]][k], m[s[1]][k], m[s[2]][k]] };
    let beta = |k: usize| -> f64 {
        let mut b = c(k) - (0..3).map(|i| m[s[i]][k] * c(s[i])).sum::<f64>();
        for j in (0..rn).filter(|j| !s.contains(j)) {
            let sigma = if j < n { space.slice.get(j).copied().unwrap_or(0.0) } else { 0.0 };
            b += m[j][k] * (sigma - c(j));
        }
        b
    };

    // f が使う座標
    let mut vars = Vec::new();
    f.collect_vars(&mut vars);
    let mut used: Vec<usize> = vars.iter().filter_map(|v| coord_index(v)).filter(|&k| k < n).collect();
    used.sort_unstable();
    used.dedup();

    let Some(frame) = tilted_frame(&used.iter().map(|&k| lk(k)).collect::<Vec<_>>(), lk(a)) else {
        return Ok(None);
    };
    let dot = |x: [f64; 3], y: [f64; 3]| x[0] * y[0] + x[1] * y[1] + x[2] * y[2];
    // 元の座標 p_k を (u, v) の 1 次式 [定数, u の係数, v の係数] にする
    let coef = |k: usize| [beta(k), dot(lk(k), frame[0]), dot(lk(k), frame[1])];
    let as_expr = |cf: [f64; 3]| linear(cf[0], vec![(cf[1], Expr::Var(TILT_U.into())), (cf[2], Expr::Var(TILT_V.into()))]);
    let in_uv = |e: &Expr| {
        e.substitute(&|v: &str| {
            let k = coord_index(v).filter(|&k| k < n)?;
            Some(as_expr(coef(k)))
        })
    };
    // 複素数の色分けをしているなら、高さは h(f)、色は f
    let fh = match space.complex_height {
        Some(h) => Expr::Call(h, vec![f.clone()]),
        None => f.clone(),
    };
    let ca = coef(a);
    let g = Expr::Bin(
        BinOp::Div,
        Box::new(Expr::Bin(BinOp::Sub, Box::new(in_uv(&fh)), Box::new(as_expr(ca)))),
        Box::new(Expr::Num(dot(lk(a), frame[2]))),
    );
    let uv = [TILT_U, TILT_V];
    let prog = Program::compile_with(&g, &uv, consts)?;
    let color = match space.complex_height {
        Some(_) => Some(Program::compile_with(&in_uv(f), &uv, consts)?),
        None => None,
    };
    let grid = (used.len() == 2).then(|| [coef(used[0]), coef(used[1])]);
    Ok(Some(Plot::Tilted { prog, color, frame, grid, label }))
}

/// 傾いた座標系の向き [e₁, e₂, e₃]（[`tilted`]）。`ls` は f が使う座標の L_k、`la` は左辺の座標の L_a。
/// e₃ は L_a の、ls が張る空間 W に垂直な成分の向き。e₁, e₂ は W の基底を含むようにとり、右手系にする。
/// W の次元が 3、または垂直な成分の長さが 0.05 未満なら None
pub fn tilted_frame(ls: &[[f64; 3]], la: [f64; 3]) -> Option<[[f64; 3]; 3]> {
    let dot = |x: [f64; 3], y: [f64; 3]| x[0] * y[0] + x[1] * y[1] + x[2] * y[2];
    // x から、正規直交な basis の成分を除いたもの
    let reject = |x: [f64; 3], basis: &[[f64; 3]]| {
        let mut r = x;
        for b in basis {
            let d = dot(r, *b);
            r = [r[0] - d * b[0], r[1] - d * b[1], r[2] - d * b[2]];
        }
        r
    };
    let unit = |x: [f64; 3]| {
        let len = dot(x, x).sqrt();
        [x[0] / len, x[1] / len, x[2] / len]
    };
    // グラム・シュミット（長さが 1e-9 未満になったものは捨てる）
    let mut w: Vec<[f64; 3]> = Vec::new();
    for &x in ls {
        let r = reject(x, &w);
        if dot(r, r).sqrt() >= 1e-9 {
            w.push(unit(r));
        }
    }
    if w.len() >= 3 {
        return None;
    }
    let g = reject(la, &w);
    if dot(g, g).sqrt() < 0.05 {
        return None;
    }
    let e3 = unit(g);
    // e₃ に垂直な平面の基底: W の基底から始め、足りない分は座標軸の向きで補う
    let mut plane = w.clone();
    for cand in [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] {
        if plane.len() == 2 {
            break;
        }
        let mut basis = plane.clone();
        basis.push(e3);
        let r = reject(cand, &basis);
        if dot(r, r).sqrt() >= 1e-6 {
            plane.push(unit(r));
        }
    }
    let (e1, mut e2) = (plane[0], plane[1]);
    let cross = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]];
    if dot(cross, e3) < 0.0 {
        e2 = [-e2[0], -e2[1], -e2[2]];
    }
    Some([e1, e2, e3])
}

/// 陽関数 `座標 = f` の f の側を h(f) にする（h は abs・Re・Im）
fn wrap_explicit_side(l: Expr, r: Expr, shown: &[String; 3], h: crate::functions::Func) -> (Expr, Expr) {
    let is_axis = |e: &Expr, other: &Expr| matches!(e, Expr::Var(v) if shown.contains(v) && !other.uses_var(v));
    if is_axis(&l, &r) {
        (l, Expr::Call(h, vec![r]))
    } else if is_axis(&r, &l) {
        (Expr::Call(h, vec![l]), r)
    } else {
        (l, r)
    }
}

/// 1次式 c₀ + Σ cⱼ·eⱼ を作る（係数がほぼ 0 の項は省く）
fn linear(c0: f64, terms: Vec<(f64, Expr)>) -> Expr {
    let mut e = Expr::Num(c0);
    for (c, t) in terms {
        if c.abs() < 1e-14 {
            continue;
        }
        let term = if (c - 1.0).abs() < 1e-14 { t } else { Expr::Bin(BinOp::Mul, Box::new(Expr::Num(c)), Box::new(t)) };
        e = Expr::Bin(BinOp::Add, Box::new(e), Box::new(term));
    }
    e
}

/// 式の中の座標 p_k を、回転後の座標 q で表した p_k = c_k + Σ_j R[j][k] (q_j − c_j) に置き換える。
/// 次元より先の座標（回転のときだけ使う w など）は、式には出てこない（その方向にはまっすぐ伸びた形とみなす）
pub(crate) fn rotate_coords(e: &Expr, m: &[Vec<f64>], space: &Space) -> Expr {
    let n = space.dims;
    let rn = rot_dims(n);
    let c: Vec<f64> = (0..rn).map(|j| space.center.get(j).copied().unwrap_or(0.0)).collect();
    e.substitute(&|name: &str| {
        let k = coord_index(name).filter(|&k| k < n)?;
        let c0 = c[k] - (0..rn).map(|j| m[j][k] * c[j]).sum::<f64>();
        let turned = |j: usize| space.shade.as_ref().and_then(|s| s.get(j).cloned()).unwrap_or_else(|| Expr::Var(coord_name(j)));
        Some(linear(c0, (0..rn).map(|j| (m[j][k], turned(j))).collect()))
    })
}

/// GPU の光線の描き方（区間演算で、連続な関数の符号の変化を手がかりに面を探す）に渡す F = l − r。
/// 苦手な形を、同じ解を持つ得意な形に言い換える（メッシュ・画面に出す式はそのまま）:
///
/// - `mod(A, B) = 0` → `sin(π A / B) = 0`。どちらも「A / B が整数」で、B = 0 ではどちらも定義されない。
///   `mod` の解は値が飛ぶ所にあり、符号が変わらない（B > 0 なら 0 以上）ので、光線は飛ぶ所ごとに 1/16 画素まで詰めて
///   「0 に触れているか」を調べるしかなく、解が密な所（`mod(x y, z) = 0` の z ≈ 0）で回数を使い切っていた。
///   `sin` は解の所で符号が変わるので、1 画素の区間の両端の符号ですぐ分かる。
///   32 ビットの GPU では A / B が大きい所（10⁶ を超える）で sin の角度の誤差が大きくなるが、そこは解の間隔が 1 画素よりずっと細かい所
fn gpu_friendly(l: &Expr, r: &Expr) -> Expr {
    let zero = |e: &Expr| matches!(e, Expr::Num(v) if *v == 0.0);
    let modulo = |e: &Expr| match e {
        Expr::Call(crate::functions::Func::Mod, args) if args.len() == 2 => Some((args[0].clone(), args[1].clone())),
        _ => None,
    };
    let pair = if zero(r) { modulo(l) } else if zero(l) { modulo(r) } else { None };
    if let Some((a, b)) = pair {
        let arg = Expr::Bin(
            BinOp::Div,
            Box::new(Expr::Bin(BinOp::Mul, Box::new(Expr::Const(crate::parser::Constant::Pi)), Box::new(a))),
            Box::new(b),
        );
        return Expr::Call(crate::functions::Func::Sin, vec![arg]);
    }
    Expr::Bin(BinOp::Sub, Box::new(l.clone()), Box::new(r.clone()))
}
/// F = 0 の零点の集合を変えずに、最上位の積・商の分子の因数の正の整数乗と絶対値を外す
/// （(x²+y²−1)⁸ → x²+y²−1、u² v → u v、|u| → u、2 (x − 1)² → x − 1。文書 22 の RC2・D1）。変えたら Some。
///
/// 重根（偶数乗）は符号が変わらないので、符号の変わり目で探す道（曲線・連立・複素数の Re = Im = 0）が取りこぼし、
/// GPU の区間は 0 の近くを幅のある帯で塗っていた。外しても集合も定義域も変わらない形だけを外す:
/// 積の因数（0 でない定数の因数は捨てる）・商の分子（分母はそのまま: 分母が 0 の所は元の式でも定義されない）・
/// 符号を変えるだけの −・正の整数乗・絶対値。不等式・式の内側（和の項・関数の中）・負の指数・整数でない指数
/// （定義域が変わる）・√ は触らない
pub(crate) fn zero_set_reduced(f: &Expr) -> Option<Expr> {
    fn nonzero_const(e: &Expr) -> bool {
        matches!(e, Expr::Num(v) if *v != 0.0 && v.is_finite())
    }
    fn plain(e: &Expr) -> bool {
        !matches!(e, Expr::Tuple(_) | Expr::List(..) | Expr::Matrix { .. })
    }
    fn go(e: &Expr) -> Expr {
        match e {
            Expr::Neg(a) => go(a),
            Expr::Bin(BinOp::Pow, a, k) if plain(a) && matches!(**k, Expr::Num(v) if v >= 1.0 && v.fract() == 0.0 && v.is_finite()) => go(a),
            Expr::Call(crate::functions::Func::Abs, args) if args.len() == 1 && plain(&args[0]) => go(&args[0]),
            Expr::Bin(BinOp::Mul, a, b) if nonzero_const(a) => go(b),
            Expr::Bin(BinOp::Mul, a, b) if nonzero_const(b) => go(a),
            Expr::Bin(BinOp::Mul, a, b) => {
                let (a, b) = (go(a), go(b));
                // u·u = 0 は u = 0
                if a == b { a } else { Expr::Bin(BinOp::Mul, Box::new(a), Box::new(b)) }
            }
            Expr::Bin(BinOp::Div, a, b) if nonzero_const(b) => go(a),
            // 分子が定数だけ（1/u）なら、零点は無いのでそのまま
            Expr::Bin(BinOp::Div, a, b) if !nonzero_const(a) => Expr::Bin(BinOp::Div, Box::new(go(a)), b.clone()),
            _ => e.clone(),
        }
    }
    let g = go(f);
    // 定数だけになった（−3 = 0 など）なら、そのまま（集合は変わらないが、恒等式・矛盾の判定に任せる）
    (g != *f && !nonzero_const(&g)).then_some(g)
}

/// 等式 l = r の、描く形: 重根の因数の累乗と絶対値を外し（[`zero_set_reduced`]）、両辺に同じ単調な関数を外し（[`crate::injective`]）、展開した完全平方は 2 乗を外す（[`crate::perfect_square`]）
fn zero_set_reduced_pair(l: &Expr, r: &Expr, params: &Params) -> (Expr, Expr) {
    let (l, r) = match crate::injective::without_constants(l, r) {
        Some(rest) => zero_side_reduced(&rest, &Expr::Num(0.0)),
        None => zero_side_reduced(l, r),
    };
    // 両辺に掛かった単調な関数（tanh・e^ など。f64 では飽和・あふれで嘘の線が出る）は外す
    let (l, r) = crate::injective::equal(l, r, params);
    // 展開した完全平方（x² − 2xy + y² = 0）は G = 0 に
    match crate::perfect_square::reduced(&l, &r) {
        Some(g) => (g, Expr::Num(0.0)),
        None => (l, r),
    }
}

/// 等式 l = r の片側が 0 なら、もう片側を [`zero_set_reduced`] で書き換えた (l, r)（0 の側はそのまま）。変わらなければ元のまま
fn zero_side_reduced(l: &Expr, r: &Expr) -> (Expr, Expr) {
    let zero = |e: &Expr| matches!(e, Expr::Num(v) if *v == 0.0);
    if zero(r) {
        if let Some(g) = zero_set_reduced(l) {
            return (g, r.clone());
        }
    } else if zero(l) {
        if let Some(g) = zero_set_reduced(r) {
            return (l.clone(), g);
        }
    }
    (l.clone(), r.clone())
}

/// パラメータの定義 name = rhs。右辺の値を計算する
fn param(name: &str, rhs: &Expr, params: &Params) -> Result<Plot, String> {
    // 自分自身は使えないので、ほかのパラメータだけを渡す
    let mut others = params.clone();
    others.remove(name);
    let prog = Program::compile_with(rhs, &[], &others)?;
    let mut out = [C::new(0.0, 0.0)];
    prog.eval_batch(&[], &mut out);
    if !(out[0].re.is_finite() && out[0].im.is_finite()) {
        return Err(format!("{name} の値が計算できません"));
    }
    crate::expand::note_fixed_term(name, rhs, out[0], params);
    Ok(Plot::Param { name: name.to_string(), value: out[0], uses: prog.used_params().to_vec() })
}

/// 組が、ベクトル場か（成分が座標を使い、媒介変数 t, u, v, t₁, … を使わない）。座標と媒介変数が混ざった組は、
/// 今までどおり媒介変数表示の道でエラーにする
fn is_field(items: &[Expr], space: &Space) -> bool {
    let mut vars = Vec::new();
    items.iter().for_each(|e| e.collect_vars(&mut vars));
    let coord = vars.iter().any(|v| coord_index(v).is_some_and(|k| k < space.dims));
    coord && !vars.iter().any(|v| is_param_var(v)) && items.len() <= 3
}

/// ベクトル場（[`Plot::Field`]）。成分は x, y, z の順（2 つなら、縦の成分は 0）。表示していない座標は断面の値。
/// 表示する座標が x, y, z の並べ替え（2D の断面の平面 yz・zx の巡回。文書 10 の 2.4）なら、成分も同じ順に並べ替える（SL8）
fn field(mut items: Vec<Expr>, params: &Params, space: &Space) -> Result<Plot, String> {
    let mut sorted = space.axes;
    sorted.sort_unstable();
    if sorted != [0, 1, 2] {
        return Err("ベクトル場は、x, y, z を表示しているときに描けます（表示する座標を x, y, z にしてください）".into());
    }
    if space.complex_coords {
        return Err("座標を複素数にしている間は、ベクトル場は描けません".into());
    }
    if items.iter().any(|e| first_list(e).is_some()) {
        return Err("ベクトル場の成分には、リストは使えません".into());
    }
    let ranged = space.ranged();
    if ranged.iter().any(|(n, _, _)| items.iter().any(|e| e.uses_var(n))) {
        return Err("ベクトル場では、範囲で重ねられません（断面にしてください）".into());
    }
    let shown = space.shown();
    let vertical = items.len() == 3 || items.iter().any(|e| e.uses_var(&shown[2]));
    while items.len() < 3 {
        items.push(Expr::Num(0.0));
    }
    let shown_refs: [&str; 3] = [&shown[0], &shown[1], &shown[2]];
    let consts = space.with_hidden(params);
    let axes = space.axes;
    // 回転: 表示中の座標どうしだけなら、点と向きを回す
    let mut rot = None;
    if let Some(m) = space.rotation_matrix() {
        let n = rot_dims(space.dims);
        let only_shown = (0..n).all(|i| (0..n).all(|j| i == j || (i < 3 && j < 3) || m[i][j].abs() < 1e-12));
        if !only_shown {
            return Err("この回転ではベクトル場を描けません（表示中の座標どうしの回転だけにしてください）".into());
        }
        items = items.iter().map(|e| rotate_coords(e, &m, space)).collect();
        // 行列も表示中の座標の順に（並べ替えなしなら m の左上 3 × 3 のまま）
        rot = Some([0, 1, 2].map(|i| [0, 1, 2].map(|j| m[axes[i]][axes[j]])));
    }
    // 成分を表示中の座標の順に（横・奥・縦の成分）
    let items: Vec<Expr> = axes.iter().map(|&a| items[a].clone()).collect();
    let progs = items.iter().map(|e| Program::compile_with(e, &shown_refs, &consts)).collect::<Result<Vec<_>, _>>()?;
    let flat = if rot.is_some() {
        Vec::new()
    } else {
        items[..2]
            .iter()
            .map(|e| Program::compile_with(&e.substitute(&|v: &str| (v == shown[2]).then_some(Expr::Num(0.0))), &[&shown[0], &shown[1]], &consts))
            .collect::<Result<Vec<_>, _>>()?
    };
    Ok(Plot::Field { progs, rot, flat, vertical })
}

/// 点の並び（文書 21 の RD5）: 組だけの並び（成分の数がそろい、媒介変数・座標を使わない）なら、点ごとの組を描く「点 × n」。
/// 組でないもの・媒介変数を使う組が混じれば None（今の道へ）。リストを成分ごとに展開する道（成分の間は直積）は通さない
fn point_list(items: &[Expr], params: &Params, space: &Space) -> Result<Option<Plot>, String> {
    let shown = space.shown();
    let mut tuples: Vec<Vec<Expr>> = Vec::new();
    for e in items {
        let Expr::Tuple(t) = e else { return Ok(None) };
        let mut vars = Vec::new();
        e.collect_vars(&mut vars);
        if t.len() < 2 || vars.iter().any(|v| is_param_var(v) || shown.contains(v) || !params.contains_key(v)) {
            return Ok(None);
        }
        if t.iter().any(|c| matches!(c, Expr::List(..) | Expr::Tuple(_))) {
            return Ok(None);
        }
        tuples.push(t.clone());
    }
    let Some(first) = tuples.first() else { return Ok(None) };
    if tuples.iter().any(|t| t.len() != first.len()) {
        return Err("点の並びは、成分の数をそろえてください".into());
    }
    for e in items {
        check_dims(e, space)?;
    }
    parametric_variants(first.clone(), Some(tuples), params, space).map(Some)
}

/// 媒介変数を使う組の並び（リストを渡した関数 `c([2, 5])`、`c(a) = (a cos t, a sin t)`）なら、組ごとの曲線・曲面。
/// 成分の数がそろわない・座標を使う組が混じれば None
fn curve_list(items: &[Expr], params: &Params, space: &Space) -> Option<Vec<Vec<Expr>>> {
    let shown = space.shown();
    let mut tuples: Vec<Vec<Expr>> = Vec::new();
    for e in items {
        let Expr::Tuple(t) = e else { return None };
        let mut vars = Vec::new();
        e.collect_vars(&mut vars);
        let known = |v: &String| is_param_var(v) || (params.contains_key(v) && !shown.contains(v));
        if t.len() < 2 || t.len() > space.dims || !vars.iter().all(known) || t.iter().any(|c| first_list(c).is_some() || matches!(c, Expr::Tuple(_))) {
            return None;
        }
        if tuples.first().is_some_and(|f| f.len() != t.len()) {
            return None;
        }
        tuples.push(t.clone());
    }
    (!tuples.is_empty()).then_some(tuples)
}

/// 組 (a, b, c, …) を媒介変数表示としてコンパイルする。
/// 成分は座標の順（x, y, z, w, …）で、すべての成分を計算する。表示する3つの座標への回転・射影は後で行う。
fn parametric(items: Vec<Expr>, params: &Params, space: &Space) -> Result<Plot, String> {
    match real_parts(&items, params, space) {
        Some(parts) => {
            let n = parts.len();
            let plot = parametric_variants(parts, None, params, space).map_err(|e| {
                if n > space.dims { format!("複素数の成分は実部と虚部の 2 つの座標にするので、実の座標が {n} 個あります。次元を {n} にしてください") } else { e }
            })?;
            crate::expand::add_note(&format!("複素数の成分を、実部と虚部の座標で描きました（実の座標 {n} 個）"));
            Ok(plot)
        }
        None => parametric_variants(items, None, params, space),
    }
}

/// 媒介変数の組 $(e^{2it},e^{3it})$ の、虚数単位を使っていて値が実数でない成分を、実部と虚部の 2 つの座標に分けた組（ℂ² の曲線は ℝ⁴ の曲線）。
/// そうした成分が無ければ None（今までの読みのまま。(t, i² t) のような、値が実数の成分も）。
/// 分けないと、虚部がたまたま 0 の点だけが図になる。媒介変数の無い組（点・ベクトル）・リスト・座標を使う組は、ほかの道が読む
fn real_parts(items: &[Expr], params: &Params, space: &Space) -> Option<Vec<Expr>> {
    use crate::functions::Func;
    if items.len() < 2 || !items.iter().any(uses_i) || items.iter().any(|e| first_list(e).is_some() || matches!(e, Expr::Tuple(_))) {
        return None;
    }
    let mut vars = Vec::new();
    items.iter().for_each(|e| e.collect_vars(&mut vars));
    vars.sort();
    vars.dedup();
    let consts = space.with_hidden(params);
    let free: Vec<&str> = vars.iter().filter(|v| is_param_var(v)).map(String::as_str).collect();
    if free.is_empty() || !vars.iter().all(|v| is_param_var(v) || consts.contains_key(v)) {
        return None;
    }
    // 実数でない値の出る成分か: 媒介変数に、ばらばらの値を入れて見る
    let complex = |e: &Expr| -> bool {
        if !uses_i(e) || real_by_construction(e, params, space) {
            return false;
        }
        let Ok(p) = Program::compile_with(e, &free, &consts) else { return false };
        let cols: Vec<Vec<f64>> = (0..free.len()).map(|j| (0..16).map(|k| -1.0 + 0.37 * (k * (j + 1)) as f64 + 0.113 * j as f64).collect()).collect();
        let mut out = vec![num_complex::Complex64::new(0.0, 0.0); 16];
        p.eval_batch(&cols.iter().map(Vec::as_slice).collect::<Vec<_>>(), &mut out);
        out.iter().any(|v| v.re.is_finite() && v.im.is_finite() && v.im.abs() > 1e-9 * (1.0 + v.re.abs()))
    };
    let split: Vec<bool> = items.iter().map(complex).collect();
    split.contains(&true).then(|| {
        items.iter().zip(&split).flat_map(|(e, &c)| if c { vec![Expr::Call(Func::Re, vec![e.clone()]), Expr::Call(Func::Im, vec![e.clone()])] } else { vec![e.clone()] }).collect()
    })
}

/// 式の形から、いつも 0 と分かるか（`0·cos t+0·sin t`）
fn vanishes(e: &Expr) -> bool {
    match e {
        Expr::Num(v) => *v == 0.0,
        Expr::Neg(a) => vanishes(a),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => vanishes(a) && vanishes(b),
        Expr::Bin(BinOp::Mul, a, b) => vanishes(a) || vanishes(b),
        Expr::Bin(BinOp::Div, a, b) => vanishes(a) && !vanishes(b),
        _ => false,
    }
}

/// [`parametric`] で、リストを展開した組（`variants`）を呼ぶ側が決める（複素平面の点のリスト。#273）。
/// None なら、組の成分ごとにリストを展開する（成分の間は直積）
fn parametric_variants(mut items: Vec<Expr>, variants: Option<Vec<Vec<Expr>>>, params: &Params, space: &Space) -> Result<Plot, String> {
    // 大きさをスライダー n で決めた e_i の和で、画面に無い成分がいつも 0 なら、そのまま描ける
    if items.len() > space.dims && crate::basis::sized_by_letter(items.len()) && items[space.dims..].iter().all(vanishes) {
        crate::expand::add_note(&format!("{} 成分のうち、{} 番目からはいつも 0 なので、{} 次元で描いています", items.len(), space.dims + 1, space.dims));
        items.truncate(space.dims);
    }
    if items.len() > space.dims {
        return Err(format!(
            "成分が {n} 個あります。{n} 次元の図形を描くには、次元を {n} にしてください",
            n = items.len()
        ));
    }
    while items.len() < space.dims {
        items.push(Expr::Num(0.0));
    }

    // 使われている媒介変数を調べる（組の中では t, u, v, t₁, t₂ は変数）
    let mut all = Vec::new();
    for e in &items {
        e.collect_vars(&mut all);
    }
    let mut vars: Vec<String> = all.iter().filter(|v| is_param_var(v) && !set_by_slider(v, params)).cloned().collect();
    vars.sort_by_key(|v| match v.as_str() {
        "t" => 0,
        "u" => 1,
        "v" => 2,
        s => 10 + s[1..].parse::<usize>().unwrap_or(0),
    });
    let named = vars.iter().filter(|v| matches!(v.as_str(), "t" | "u" | "v")).count();
    if named > 0 && named < vars.len() {
        return Err("媒介変数は t / u, v / u, v, t / t₁, t₂, t₃, … のどれか1組だけを使ってください".into());
    }
    if named > 0 {
        // t だけなら曲線、u・v だけなら曲面（u だけ・v だけでも曲面）、t と u・v を両方使えば立体
        let has_t = vars.iter().any(|v| v == "t");
        let has_uv = vars.iter().any(|v| v == "u" || v == "v");
        vars = match (has_t, has_uv) {
            (true, true) => vec!["u".into(), "v".into(), "t".into()],
            (false, true) => vec!["u".into(), "v".into()],
            _ => vec!["t".into()],
        };
    }
    if vars.is_empty() {
        // 極座標から直交座標への写像を組で書いた場合、未定義の r・θ を媒介変数にする。
        let polar = ["r", "theta"];
        if polar.iter().all(|&n| all.iter().any(|v| v == n) && !params.contains_key(n)) {
            vars.extend(polar.map(String::from));
        } else {
            vars.push("t".into()); // 媒介変数を使っていない（点）
        }
    }
    vars.dedup();

    // 範囲で重ねるパラメータを使っていれば、それも媒介変数として動かす（曲線 → 曲面）
    let ranged: Vec<String> = space
        .param_ranges
        .iter()
        .map(|(n, _, _)| n.clone())
        .filter(|n| !vars.contains(n) && items.iter().any(|e| e.uses_var(n)))
        .collect();
    vars.extend(ranged);
    if vars.len() > MAX_PARAM_VARS {
        return Err(format!(
            "媒介変数（と、範囲で重ねるパラメータ）は、合わせて {MAX_PARAM_VARS} 個までにしてください"
        ));
    }
    let mut consts = params.clone();
    for (n, _, _) in &space.param_ranges {
        consts.remove(n);
    }

    let var_refs: Vec<&str> = vars.iter().map(|s| s.as_str()).collect();
    let mut sets = Vec::new();
    let variants = match variants {
        Some(mut vs) => {
            for v in &mut vs {
                while v.len() < space.dims {
                    v.push(Expr::Num(0.0));
                }
            }
            vs
        }
        None => expand_lists(&items)?,
    };
    if vars.len() == 1 && variants.len() == 1 {
        LAST_SHAPE.with(|s| *s.borrow_mut() = Some(ShapeExpr::Curve(variants[0].clone(), vars[0].clone())));
    }
    for variant in variants {
        let mut progs = Vec::with_capacity(variant.len());
        for e in &variant {
            // 組の中の t, u, v は媒介変数なので、同じ名前のパラメータより優先される
            progs.push(Program::compile_with(e, &var_refs, &consts)?);
        }
        sets.push(progs);
    }
    // 回転・射影は点を計算した後で行う（Space::view）
    Ok(match vars.len() {
        1 => Plot::Curve { sets, vars },
        2 => Plot::Surface { sets, vars },
        3 => Plot::Volume { sets, vars },
        _ => Plot::Sheets { sets, vars },
    })
}

/// 媒介変数 1 つの実数の式 $t^2$・$g'(t)$ のグラフ $(t, f(t))$。
///
/// 複素平面の曲線と読むと、値が実数の式は実軸の上の線分につぶれて、値の変わり方が見えない。i も複素数のパラメータも使わず、
/// 調べた $t$ のどこでも値が実数ならグラフにする。$(-1)^t$ のように値が複素数になる式、「縦」を選んだ行は、複素平面のまま
fn real_graph(e: &Expr, params: &Params, space: &Space) -> Result<Option<Plot>, String> {
    let mut used = Vec::new();
    e.collect_vars(&mut used);
    let free: Vec<&String> = used.iter().filter(|v| !params.contains_key(*v)).collect();
    let [t] = free.as_slice() else { return Ok(None) };
    if !is_param_var(t)
        || uses_i(e)
        || space.lift_param
        || space.complex_height.is_some()
        || first_list(e).is_some()
        || used.iter().any(|v| space.complex_params.contains(v) || params.get(v).is_some_and(|c| c.im != 0.0) || space.param_ranges.iter().any(|r| r.0 == *v))
    {
        return Ok(None);
    }
    let Ok(prog) = Program::compile_with(e, &[t.as_str()], params) else { return Ok(None) };
    let (lo, hi) = crate::expand::param_range(t).unwrap_or((0.0, std::f64::consts::TAU));
    // 整数や有理数の t だけで実数になる式 (−1)^t を実数と見ないように、半端な所で見る
    let at = [0.0573, 0.2719, 0.4337, 0.6181, 0.7911, 0.9483].map(|k| lo + (hi - lo) * k);
    let mut values = [C::new(0.0, 0.0); 6];
    prog.eval_batch(&[&at], &mut values);
    let mut real = 0;
    for v in values {
        if !v.re.is_finite() || !v.im.is_finite() {
            continue;
        }
        if v.im.abs() > 1e-12 * v.re.abs().max(1.0) {
            return Ok(None);
        }
        real += 1;
    }
    if real == 0 {
        return Ok(None);
    }
    crate::expand::add_note(&format!("横が {}、縦が値のグラフ", crate::expand::screen_name(t)));
    Ok(Some(parametric(vec![Expr::Var((*t).clone()), e.clone()], params, space)?))
}

/// 複素平面の図形。`=` の無い式 f が、座標（x, y, z, …）を使わず、媒介変数（t / u, v / t₁, t₂, …）だけを
/// 変数として使っていれば（同じ名前のパラメータが定義されていなければ）、f の値を複素平面の点として描く。
/// 複素平面は x 座標が実部・y 座標が虚部の平面で、ほかの図形と同じ空間に置く。縦（z 座標）には
/// 「+α」として、0（平面の上）・媒介変数・|f|・arg f などを選んで描ける（[`Space::complex_height`]・[`Space::lift_param`]）。
/// 例) `e^(i t)` → 単位円（縦を t にすると、らせん）、`(u + i v)^2` → 長方形の像（格子線は等角写像の像）
fn complex_plane(e: &Expr, params: &Params, space: &Space) -> Result<Option<Plot>, String> {
    let mut used = Vec::new();
    e.collect_vars(&mut used);
    if used.iter().any(|v| coord_index(v).is_some()) {
        return Ok(None);
    }
    let vars: Vec<&String> = used.iter().filter(|v| is_param_var(v) && !params.contains_key(*v)).collect();
    // 媒介変数が無ければ、値は1つの複素数。i を書いたか、複素数のパラメータを使ったか、値が実数でなければ点にする
    // （実数の定数 `2` や `a` は、今までどおり平面 z = 2 など）
    let point = vars.is_empty();
    if point {
        // ただし値が作りから実数の式（|c|・Re c・hdist(p, q) など。文書 3 の Y0）は、点にせず値にする
        let complex = (uses_i(e)
            || used.iter().any(|v| space.complex_params.contains(v))
            || used.iter().any(|v| params.get(v).is_some_and(|c| c.im != 0.0)))
            && !real_by_construction(e, params, space);
        if !complex || used.iter().any(|v| !params.contains_key(v)) {
            return Ok(None);
        }
    }
    use crate::functions::Func;
    // 縦の成分: 0（平面の上）・媒介変数・f の関数（|f|・arg f など）
    enum Up {
        Flat,
        Var(String),
        Of(Func),
    }
    let tuple = |f: &Expr, up: &Up| -> Vec<Expr> {
        let call = |g: Func| Expr::Call(g, vec![f.clone()]);
        let z = match up {
            Up::Flat => Expr::Num(0.0),
            Up::Var(v) => Expr::Var(v.clone()),
            Up::Of(h) => call(*h),
        };
        vec![call(Func::Re), call(Func::Im), z]
    };
    let mut up = Up::Flat;
    let mut height = None;
    if space.lift_param && !point {
        // 媒介変数が1つ（曲線）のときだけ。曲面のときは平面のまま
        let p = parametric(tuple(e, &up), params, space)?;
        if let [v] = p.param_vars().as_slice() {
            up = Up::Var(v.clone());
            height = Some(prettify(v));
        }
    } else if let Some(h) = space.complex_height {
        up = Up::Of(h);
        height = Some(match h {
            Func::Abs => "|f|".into(),
            Func::Arg => "arg f".into(),
            Func::Re => "Re f".into(),
            Func::Im => "Im f".into(),
            _ => String::new(),
        });
    }
    // リストは f のまま展開してから実部・虚部に分ける（[1+2i, 3+4i] は 2 点。成分ごとに展開すると実部と虚部の直積になる。#273）
    let variants = expand_lists(std::slice::from_ref(e))?.into_iter().map(|v| tuple(&v[0], &up)).collect();
    let inner = parametric_variants(tuple(e, &up), Some(variants), params, space)?;
    let shape = match &inner {
        Plot::Curve { .. } if point => "点",
        Plot::Curve { .. } => "曲線",
        Plot::Surface { .. } => "曲面",
        Plot::Volume { .. } => "立体",
        _ => "図形",
    };
    let label = match height {
        Some(h) => format!("複素平面の{shape}（横 Re f, 奥 Im f, 縦 {h}）"),
        None => format!("複素平面の{shape}（横 Re f, 奥 Im f）"),
    };
    Ok(Some(Plot::ComplexPlane { inner: Box::new(inner), label }))
}

/// 値が作りから実数の式か: 数・実数のパラメータ・`abs`・`Re`・`Im`・`arg` の値と、その和・差・積・商・整数乗・符号
/// （[`crate::functions::Func::Guard`] は中の値で見る）。`+0i` を足した式（⚙「複素数として評価」）は i が外に残るので当たらない
fn real_by_construction(e: &Expr, params: &Params, space: &Space) -> bool {
    use crate::functions::Func;
    use crate::parser::{BinOp, Constant};
    let r = |x: &Expr| real_by_construction(x, params, space);
    match e {
        Expr::Num(_) => true,
        Expr::Const(c) => *c != Constant::I,
        Expr::Var(v) => !space.complex_params.contains(v) && params.get(v).is_some_and(|c| c.im == 0.0),
        Expr::Neg(a) => r(a),
        Expr::Bin(BinOp::Pow, a, b) => r(a) && matches!(**b, Expr::Num(k) if k.fract() == 0.0),
        Expr::Bin(_, a, b) => r(a) && r(b),
        Expr::Call(Func::Abs | Func::Re | Func::Im | Func::Arg, _) => true,
        Expr::Call(Func::Guard, args) => args.first().is_some_and(r),
        Expr::Call(Func::Piece, args) => piece_values(args).is_some_and(|v| v.into_iter().all(r)),
        _ => false,
    }
}

/// 場合分け [`crate::functions::Func::Piece`] の引数 [条件の数 k, 厳密の印, 余裕 k 個, 値, …] のうち、値だけ
fn piece_values(args: &[Expr]) -> Option<Vec<&Expr>> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let Expr::Num(k) = args[i] else { return None };
        i += k as usize + 2;
        out.push(args.get(i)?);
        i += 1;
    }
    Some(out)
}

/// 式が虚数単位 i を使っているか
fn uses_i(e: &Expr) -> bool {
    use crate::parser::Constant;
    match e {
        Expr::Const(Constant::I) => true,
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => false,
        Expr::Neg(a) => uses_i(a),
        Expr::Bin(_, a, b) => uses_i(a) || uses_i(b),
        Expr::Call(_, args) | Expr::Tuple(args) | Expr::List(args, ..) => args.iter().any(uses_i),
        // 展開の段（expand.rs）で消える節は、ここには来ない
        Expr::Apply { .. } | Expr::Binder { .. } | Expr::Op { .. } | Expr::Matrix { .. } | Expr::Index { .. } | Expr::Prime { .. } | Expr::Cond(_) | Expr::Text(_) => false,
    }
}

/// 媒介変数の名前を画面に出す形にする（t1 → t₁）
fn prettify(v: &str) -> String {
    const SUB: [char; 10] = ['₀', '₁', '₂', '₃', '₄', '₅', '₆', '₇', '₈', '₉'];
    v.chars().map(|c| c.to_digit(10).map_or(c, |d| SUB[d as usize])).collect()
}

/// リストを含む式の中で、最初に出てくるリストの要素を返す（リストが無ければ None）
pub(crate) fn first_list(e: &Expr) -> Option<&Vec<Expr>> {
    first_list_from(e).map(|l| l.0)
}

/// [`first_list`] と、そのリストの出どころ
fn first_list_from(e: &Expr) -> Option<(&Vec<Expr>, &crate::parser::Origin)> {
    match e {
        Expr::List(items, from) => Some((items, from)),
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => None,
        Expr::Neg(a) => first_list_from(a),
        Expr::Bin(_, a, b) => first_list_from(a).or_else(|| first_list_from(b)),
        Expr::Call(_, args) | Expr::Tuple(args) => args.iter().find_map(first_list_from),
        Expr::Apply { .. } | Expr::Binder { .. } | Expr::Op { .. } | Expr::Matrix { .. } | Expr::Index { .. } | Expr::Prime { .. } | Expr::Cond(_) | Expr::Text(_) => None,
    }
}

/// 式の中の、[`first_list`] で見つかる所のリストを、出てくる順に直す
pub(crate) fn map_lists(e: &Expr, f: &mut dyn FnMut(&Vec<Expr>, &crate::parser::Origin) -> Expr) -> Expr {
    match e {
        Expr::List(items, from) => f(items, from),
        Expr::Neg(a) => Expr::Neg(Box::new(map_lists(a, f))),
        Expr::Bin(o, a, b) => {
            let a = map_lists(a, f);
            Expr::Bin(*o, Box::new(a), Box::new(map_lists(b, f)))
        }
        Expr::Call(g, args) => Expr::Call(*g, args.iter().map(|a| map_lists(a, f)).collect()),
        Expr::Tuple(args) => Expr::Tuple(args.iter().map(|a| map_lists(a, f)).collect()),
        _ => e.clone(),
    }
}

/// 最初に出てくるリストを `with` に置き換えた式。置き換えたら `done` を true にする
fn replace_first_list(e: &Expr, with: &Expr, done: &mut bool) -> Expr {
    if *done {
        return e.clone();
    }
    match e {
        Expr::List(..) => {
            *done = true;
            with.clone()
        }
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => e.clone(),
        Expr::Neg(a) => Expr::Neg(Box::new(replace_first_list(a, with, done))),
        Expr::Bin(o, a, b) => {
            let a = replace_first_list(a, with, done);
            let b = replace_first_list(b, with, done);
            Expr::Bin(*o, Box::new(a), Box::new(b))
        }
        Expr::Call(f, args) => Expr::Call(*f, args.iter().map(|a| replace_first_list(a, with, done)).collect()),
        Expr::Tuple(args) => Expr::Tuple(args.iter().map(|a| replace_first_list(a, with, done)).collect()),
        Expr::Apply { .. } | Expr::Binder { .. } | Expr::Op { .. } | Expr::Matrix { .. } | Expr::Index { .. } | Expr::Prime { .. } | Expr::Cond(_) | Expr::Text(_) => e.clone(),
    }
}

/// 組の成分に含まれるリストを展開する。リストが複数あれば、すべての組み合わせ（直積）を作る。
/// 例) (t, [−1, 1], [−1, 1]) → (t, −1, −1), (t, −1, 1), (t, 1, −1), (t, 1, 1)
/// 同じ名前のリスト（L = [1, 2, 3] の L。[`crate::parser::Origin`]）が 2 回以上あれば、番号どうしを対応させる: (L, L²) → (1, 1), (2, 4), (3, 9)
/// 組み合わせの数に上限は無い（文書 19 の D15。1 万個を超えたら知らせる）
pub(crate) fn expand_lists(items: &[Expr]) -> Result<Vec<Vec<Expr>>, String> {
    let mut done: Vec<Vec<Expr>> = Vec::new();
    let mut todo: Vec<Vec<Expr>> = vec![items.to_vec()];
    while let Some(variant) = todo.pop() {
        let Some((list, from)) = variant.iter().find_map(first_list_from).map(|(l, o)| (l.clone(), o.clone())) else {
            done.push(variant);
            continue;
        };
        for (k, elem) in list.iter().enumerate() {
            if first_list(elem).is_some() {
                return Err("リストの中にリストは書けません".into());
            }
            if from.is_some() {
                let mut pick = |items: &Vec<Expr>, o: &crate::parser::Origin| match items.get(k) {
                    Some(e) if *o == from && items.len() == list.len() => e.clone(),
                    _ => Expr::List(items.clone(), o.clone()),
                };
                todo.push(variant.iter().map(|e| map_lists(e, &mut pick)).collect());
                continue;
            }
            let mut replaced = false;
            todo.push(variant.iter().map(|e| replace_first_list(e, elem, &mut replaced)).collect());
        }
    }
    if done.len() > crate::expand::LIST_NOTE {
        crate::expand::add_note(&format!("リストの組み合わせが {} 個あります（多いと時間がかかります）", done.len()));
    }
    done.reverse(); // 書いた順に並べる
    Ok(done)
}

/// 変数を含まない式（範囲の指定など）の値を計算する。例: "2pi" → 6.283...
pub fn eval_constant(source: &str) -> Result<f64, String> {
    eval_constant_with(source, &Params::new()).map(|(v, _)| v)
}

/// パラメータを使ってよい式、またはそのリスト `[a, b, …]`（64 個まで）の値を計算する（測地線の欄。計画 N3）。値と、使ったパラメータの名前を返す
pub fn eval_values_with(source: &str, params: &Params) -> Result<(Vec<f64>, Vec<String>), String> {
    let items = match parse_at(source, 0, params)? {
        Expr::List(items, ..) => items,
        e => vec![e],
    };
    if items.len() > 64 {
        return Err("リストは 64 個までにしてください".into());
    }
    let (mut vals, mut used) = (Vec::new(), Vec::new());
    for it in &items {
        let prog = Program::compile_with(it, &[], params).map_err(|err| items_error(err, &items, params))?;
        let mut out = [C::new(0.0, 0.0)];
        prog.eval_batch(&[], &mut out);
        let v = crate::eval::as_real(out[0]);
        if !v.is_finite() {
            return Err("実数の値になりません".into());
        }
        vals.push(v);
        for n in prog.used_params() {
            if !used.contains(n) {
                used.push(n.clone());
            }
        }
    }
    Ok((vals, used))
}

/// 組・リストの欄の成分 `items` を 1 つずつコンパイルした誤り: 決めていない名前なら、全部の成分の決めていない名前を覚えて
/// その名前の誤り（「a, b のスライダーを追加」。BF23）、ほかの誤りなら「数値と、…だけで書いてください」
fn items_error(err: String, items: &[Expr], params: &Params) -> String {
    let err = crate::eval::param_error(err, || "数値と、pi などの定数・パラメータだけで書いてください".to_string());
    if err.starts_with("変数 '") {
        crate::eval::param_error_in(&Expr::list(items.to_vec()), &[], params).unwrap_or(err)
    } else {
        err
    }
}

/// 点の欄（組 `(a, b)`・定義した点の名前）の成分の実数の値と、使ったパラメータの名前（文書 11 の PT1「点を調べる」）。
/// 組でない式（数 1 つ）は長さ 1
pub fn eval_point_with(source: &str, params: &Params) -> Result<(Vec<f64>, Vec<String>), String> {
    let items = match parse_at(source, 0, params)? {
        Expr::Tuple(items) => items,
        Expr::List(..) => return Err("点は組 (a, b) で書いてください（リストは使えません）".into()),
        e => vec![e],
    };
    let (mut vals, mut used) = (Vec::new(), Vec::new());
    for it in &items {
        let prog = Program::compile_with(it, &[], params).map_err(|err| items_error(err, &items, params))?;
        let mut out = [C::new(0.0, 0.0)];
        prog.eval_batch(&[], &mut out);
        let v = crate::eval::as_real(out[0]);
        if !v.is_finite() {
            return Err("実数の値になりません".into());
        }
        vals.push(v);
        for n in prog.used_params() {
            if !used.contains(n) {
                used.push(n.clone());
            }
        }
    }
    Ok((vals, used))
}

/// 定数の式の値を、組・リストなら成分ごとに（厳密値の道の照らし合わせの相手）。数 1 つなら長さ 1。
/// 厳密値の道は複素数で計算するので、相手も実数の式の約束（文書 22 の D11）を切って、途中の複素数を使う（[`eval_constant_complex`] も）
pub fn eval_constant_items(source: &str, params: &Params) -> Result<Vec<C>, String> {
    crate::eval::with_real_strict(false, || eval_constant_items_inner(source, params))
}

fn eval_constant_items_inner(source: &str, params: &Params) -> Result<Vec<C>, String> {
    let items = match parse_at(source, 0, params)? {
        Expr::Tuple(items) | Expr::List(items, ..) | Expr::Matrix { items, .. } => items,
        e => vec![e],
    };
    // 点の並びは、成分の並びに
    let items: Vec<Expr> = items.into_iter().flat_map(|e| if let Expr::Tuple(v) = e { v } else { vec![e] }).collect();
    let mut out = Vec::with_capacity(items.len());
    for it in &items {
        let prog = Program::compile_with(it, &[], params).map_err(|err| items_error(err, &items, params))?;
        let mut v = [C::new(0.0, 0.0)];
        prog.eval_batch(&[], &mut v);
        if !(v[0].re.is_finite() && v[0].im.is_finite()) {
            return Err("値が有限ではありません".into());
        }
        out.push(v[0]);
    }
    Ok(out)
}

/// x の式の、点 `xs` での実部（テスト用。命令の行の今の道が中身と同じかを比べる）
pub fn eval_batch_check(source: &str, xs: &[f64]) -> Vec<f64> {
    let prog = compile_1var(source, "x", &Params::new()).unwrap_or_else(|e| panic!("{source}: {e}"));
    let mut out = vec![C::new(0.0, 0.0); xs.len()];
    prog.eval_batch(&[xs], &mut out);
    out.iter().map(|c| c.re).collect()
}

/// 1 つの文字 `var` を含む式を、値を計算する命令列にする（厳密値の道の、方程式の解の取りこぼしの確かめ）
pub fn compile_1var(source: &str, var: &str, params: &Params) -> Result<Program, String> {
    let e = parse_at(source, 0, params)?;
    Program::compile_with(&e, &[var], params)
}

/// 文字 `vars` を含む式を、値を計算する命令列にする（ポアンカレ断面のテストで、右辺を作るのに使う）
pub fn compile_vars(source: &str, vars: &[&str], params: &Params) -> Result<Program, String> {
    let e = parse_at(source, 0, params)?;
    Program::compile_with(&e, vars, params)
}

/// 定数の式を、展開した式に
pub(crate) fn constant_expression(source: &str, params: &Params) -> Result<Expr, String> {
    parse_at(source, 0, params)
}

/// 定数の式の複素数の値（厳密値の道の照らし合わせの相手。計画 `docs/plan-exact-core.md` の 2.4）。
/// [`eval_constant_with`] と同じ道で計算し、実数にしないで返す
pub fn eval_constant_complex(source: &str, params: &Params) -> Result<C, String> {
    crate::eval::with_real_strict(false, || eval_constant_complex_inner(source, params))
}

fn eval_constant_complex_inner(source: &str, params: &Params) -> Result<C, String> {
    let e = parse_at(source, 0, params)?;
    let prog = Program::compile_with(&e, &[], params).map_err(|err| crate::eval::param_error(err, || "数値と、pi などの定数・パラメータだけで書いてください".to_string()))?;
    let mut out = [C::new(0.0, 0.0)];
    prog.eval_batch(&[], &mut out);
    if out[0].re.is_finite() && out[0].im.is_finite() {
        Ok(out[0])
    } else {
        Err("値が有限ではありません".into())
    }
}

/// 実数の式（文書 22 の D11）`e`（展開した後の定数の式）の値が、約束を切って途中の複素数を使えば有限になるか
/// （√−1 · √−1 = −1、√−4 = 2i）。値の行（`value.rs`）と厳密値の道が、「途中の値が実数でないので値なし」を、
/// もともと定義されない式（0/0）と分けるのに使う
pub fn not_real_by_d11(e: &Expr, params: &Params) -> bool {
    crate::eval::with_real_strict(false, || {
        let Ok(p) = Program::compile_with(e, &[], params) else { return false };
        let mut out = [C::new(0.0, 0.0)];
        p.eval_batch(&[], &mut out);
        out[0].re.is_finite() && out[0].im.is_finite()
    })
}

/// 定数の式 `source` が実数の式（D11）で、途中の値が実数でないので値が無いか（√−1 · √−1）。厳密値の道は、そのときは答えを出さない
/// （値の行と同じく「実数の値になりません」。i を書いた式・⚙「複素数として評価」の +0i の式は今のまま）
pub fn constant_not_real(source: &str, params: &Params) -> bool {
    let Ok(e) = parse_at(source, 0, params) else { return false };
    let Ok(p) = Program::compile_with(&e, &[], params) else { return false };
    if !p.is_real_expression() {
        return false;
    }
    let mut out = [C::new(0.0, 0.0)];
    p.eval_batch(&[], &mut out);
    out[0].re.is_nan() && not_real_by_d11(&e, params)
}

/// パラメータを使ってよい式の値を計算する（媒介変数の範囲 0 ≤ t ≤ b など）。
/// 値と、使ったパラメータの名前を返す
pub fn eval_constant_with(source: &str, params: &Params) -> Result<(f64, Vec<String>), String> {
    if let Some(why) = crate::antiderivatives::undecided(source) {
        return Err(why);
    }
    let e = parse_at(source, 0, params)?;
    // 未定義の文字なら、その名前を残す（画面側で「a のスライダーを追加」ボタンを出すのに使う）
    let prog = Program::compile_with(&e, &[], params).map_err(|err| crate::eval::param_error(err, || "数値と、pi などの定数・パラメータだけで書いてください".to_string()))?;
    let mut out = [C::new(0.0, 0.0)];
    prog.eval_batch(&[], &mut out);
    let v = crate::eval::as_real(out[0]);
    if let Some(w) = crate::value::sharper(&e, source, params) {
        return Ok((w, prog.used_params().to_vec()));
    }
    if v.is_finite() && !crate::value::poles::inside(&e, params) {
        Ok((v, prog.used_params().to_vec()))
    } else {
        Err("実数の値になりません".into())
    }
}

/// 面の式の欄（文書 10 の SL10・D17）: 1 次式の面 `a·p = d` の係数 [a_1, a_2, a_3, d]。`names` は表示中の 3 つの座標の名前
/// （設定の軸の順）。式を「左辺 − 右辺」にし、原点と 3 つの単位の点の値から係数を出し、別の 8 点で 1 次式との差が
/// 10⁻⁹ (‖a‖‖p‖ + |d| + 1) 以内かを確かめる。使えるのは数と定数（π・√ など）だけ（パラメータは誤り）
pub fn plane_of(source: &str, names: &[String; 3]) -> Result<[f64; 4], String> {
    const NOT_LINEAR: &str = "1 次式で書いてください（例: x+y+z=0）";
    const NO_PARAMS: &str = "面の式には数だけを使ってください。動かすときは、位置の欄に a などのパラメータを書けます";
    let params = Params::new();
    let chains = parse_system_with(source, &crate::expand::names()).map_err(|_| NOT_LINEAR.to_string())?;
    let [chain] = chains.as_slice() else { return Err(NOT_LINEAR.into()) };
    if chain.rels != [Rel::Eq] {
        return Err(NOT_LINEAR.into());
    }
    let l = crate::expand::expand(&chain.exprs[0], &params).map_err(|_| NOT_LINEAR.to_string())?;
    let r = crate::expand::expand(&chain.exprs[1], &params).map_err(|_| NOT_LINEAR.to_string())?;
    let f = Expr::Bin(BinOp::Sub, Box::new(l), Box::new(r));
    let mut used = Vec::new();
    f.collect_vars(&mut used);
    if used.iter().any(|v| !names.contains(v)) {
        return Err(NO_PARAMS.into());
    }
    let refs = [names[0].as_str(), names[1].as_str(), names[2].as_str()];
    let straight = crate::solve::form::degree(&f, &refs, &refs, &params).is_some_and(|d| d <= 1);
    let prog = Program::compile_with(&f, &refs, &params).map_err(|e| if e.starts_with("変数 '") { NO_PARAMS.to_string() } else { NOT_LINEAR.to_string() })?;
    // 原点・単位の点 4 つと、確かめる 8 点
    let pts: [[f64; 3]; 12] = [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.37, -1.3, 2.1],
        [-2.7, 0.55, -0.8],
        [3.1, 2.9, -1.7],
        [-0.45, -2.2, 1.15],
        [7.5, -3.25, 0.6],
        [-1.9, 4.4, -5.3],
        [0.013, 0.021, -0.017],
        [12.0, 9.5, 11.0],
    ];
    let cols: Vec<Vec<f64>> = (0..3).map(|k| pts.iter().map(|p| p[k]).collect()).collect();
    let mut out = vec![C::new(0.0, 0.0); pts.len()];
    prog.eval_batch(&[&cols[0], &cols[1], &cols[2]], &mut out);
    let v: Vec<f64> = out.iter().map(|z| if z.im == 0.0 { z.re } else { f64::NAN }).collect();
    if !straight || v.iter().any(|x| !x.is_finite()) {
        return Err(NOT_LINEAR.into());
    }
    let f0 = v[0];
    let a = [v[1] - f0, v[2] - f0, v[3] - f0];
    let d = -f0;
    let na = a.iter().map(|x| x * x).sum::<f64>().sqrt();
    for (p, fv) in pts.iter().zip(&v).skip(4) {
        let lin = a[0] * p[0] + a[1] * p[1] + a[2] * p[2] - d;
        let np = p.iter().map(|x| x * x).sum::<f64>().sqrt();
        if (fv - lin).abs() > 1e-9 * (na * np + d.abs() + 1.0) {
            return Err(NOT_LINEAR.into());
        }
    }
    if na == 0.0 {
        return Err(format!("{}, {}, {} のどれかを含めてください", names[0], names[1], names[2]));
    }
    Ok([a[0], a[1], a[2], d])
}

thread_local! {
    /// 最後に作った陽関数の (縦の軸, 式, 表示中の座標の名前)。点を押したときの「注目する点」（極値・零点）を求めるため（[`take_last_explicit`]）
    static LAST_EXPLICIT: std::cell::RefCell<Option<(usize, Expr, [String; 3])>> = const { std::cell::RefCell::new(None) };
    /// 最後に作った陰関数・媒介変数表示の曲線の式（2D の注目する点。文書 15 の PI3。[`take_last_shape`]）
    static LAST_SHAPE: std::cell::RefCell<Option<ShapeExpr>> = const { std::cell::RefCell::new(None) };
    /// 最後に作った連立方程式・不等式の行の式（2D の注目する点。文書 15 の PI5。[`take_last_system`]）
    static LAST_SYSTEM: std::cell::RefCell<Option<SystemExpr>> = const { std::cell::RefCell::new(None) };
}

/// 連立方程式・不等式の行（[`Plot::System`]）の式。変数は表示中の 3 つの座標の名前で、回転は代入済み（`eqs`・`cuts` の `Program` と同じ式・同じ並び）。
/// 範囲つきの曲線の端点・不等式の領域の境界の点を、記号微分して求めるため（文書 15 の PI5）
#[derive(Debug, Clone)]
pub struct SystemExpr {
    /// 等式 F_i = 0 の F_i
    pub eqs: Vec<Expr>,
    /// 不等式 G_j ≤ 0（`<`・`>` なら < 0）の G_j
    pub cuts: Vec<Expr>,
    pub shown: [String; 3],
}

/// 最後に作った連立方程式・不等式の行の式を取り出す（[`take_last_shape`] と同じ使い方）
pub fn take_last_system() -> Option<SystemExpr> {
    LAST_SYSTEM.with(|l| l.borrow_mut().take())
}

/// 最後に作った陽関数の式を取り出す（`lib.rs` の [`crate::plot`] が、計算の前に空にしてから使う）
pub fn take_last_explicit() -> Option<(usize, Expr, [String; 3])> {
    LAST_EXPLICIT.with(|l| l.borrow_mut().take())
}

/// 陰関数・媒介変数表示の曲線の式（記号微分して注目する点を求めるため。`crate::poi`）
#[derive(Debug, Clone)]
pub enum ShapeExpr {
    /// 陰関数 F = 0 の F（変数は表示中の 3 つの座標の名前）
    Implicit(Expr, [String; 3]),
    /// 媒介変数表示の曲線の成分（次元の数）と媒介変数の名前（リストを使わない 1 本の曲線だけ）
    Curve(Vec<Expr>, String),
}

/// 最後に作った陰関数・媒介変数表示の曲線の式を取り出す（[`take_last_explicit`] と同じ使い方）
pub fn take_last_shape() -> Option<ShapeExpr> {
    LAST_SHAPE.with(|l| l.borrow_mut().take())
}

/// 座標系の式 `(X, Y, Z)` を、表示中の座標の名前の式 3 つにしたもの（[`compile_coord_map`] と同じ読み方。写像の行は None）。
/// 極座標などの曲線を媒介変数表示に写して注目する点を求めるため（文書 15 の D30）
pub fn coord_map_exprs(source: &str, params: &Params, space: &Space) -> Option<[Expr; 3]> {
    if source.trim_start().starts_with("@conformal") {
        return None;
    }
    let Expr::Tuple(items) = rename_coords(&parse_at(source, 0, params).ok()?, space) else { return None };
    items.try_into().ok()
}

fn explicit(axis: usize, e: &Expr, shown: &[String; 3], consts: &Params) -> Result<Plot, String> {
    let (a, b) = others(axis);
    LAST_EXPLICIT.with(|l| *l.borrow_mut() = Some((axis, e.clone(), shown.clone())));
    let prog = Program::compile_with(e, &[&shown[a], &shown[b]], consts)?;
    Ok(Plot::Explicit { axis, names: shown.clone(), prog, expr: Box::new(e.clone()), rotated: false })
}

/// 片方が表示中の座標1つだけで、もう片方にその座標が無ければ陽関数。左辺を優先して調べる（z = x なら「z = f(x, y)」）
fn find_explicit(l: &Expr, r: &Expr, shown: &[String; 3], consts: &Params) -> Result<Option<Plot>, String> {
    match explicit_split(l, r, shown) {
        Some((axis, left)) => explicit(axis, if left { r } else { l }, shown, consts).map(Some),
        None => Ok(None),
    }
}

/// [`find_explicit`] の見分け: 陽関数なら、値の座標の番号と、座標が左辺か
fn explicit_split(l: &Expr, r: &Expr, shown: &[String; 3]) -> Option<(usize, bool)> {
    for (left, one, other) in [(true, l, r), (false, r, l)] {
        for (axis, name) in shown.iter().enumerate() {
            if matches!(one, Expr::Var(v) if v == name) && !other.uses_var(name) {
                return Some((axis, left));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(s: &str) -> String {
        match compile(s) {
            Ok(p) => p.kind_label(),
            Err(e) => format!("error: {e}"),
        }
    }

    fn space4(axes: [usize; 3], w: f64) -> Space {
        Space::basic(4, axes, vec![0.0, 0.0, 0.0, w])
    }

    /// 関係が「= 1 つだけ」か「無し」の式は、連立の文法を入れる前と同じ種類になる
    #[test]
    fn single_relation_is_unchanged() {
        for (src, want) in [
            ("z = x^2", "z = f(x, y)"),
            ("x^2 + y^2 = z", "z = f(x, y)"),
            ("y = x z", "y = f(x, z)"),
            ("x = cos(y)", "x = f(y, z)"),
            ("x^2 + y^2 + z^2 = 1", "陰関数"),
            ("z = z^2 + x", "陰関数"),
            ("sin(x) y", "z = f(x, y)"),
            ("a = 1", "パラメータ"),
            ("z = [1, 2] x", "z = f(x, y) × 2"),
            ("(cos t, sin t, t)", "媒介変数表示の曲線"),
            ("e^(i t)", "複素平面の曲線（横 Re f, 奥 Im f）"),
            ("mod(x, y) = 1", "陰関数"),
        ] {
            assert_eq!(kind(src), want, "{src}");
        }
    }

    /// 連立方程式・不等式の種類
    #[test]
    fn systems_are_classified() {
        for (src, want) in [
            ("y = x, z = 0", "連立方程式の曲線"),
            ("y = x = z", "連立方程式の曲線"),
            ("x = y = z = 1", "連立方程式の点"),
            ("x ≤ y", "不等式の領域"),
            ("x^2 + y^2 + z^2 < 4", "不等式の領域"),
            ("x ≤ y ≤ z", "不等式の領域（2 本）"),
            ("0 ≤ z ≤ sin(x) cos(y)", "不等式の領域（2 本）"),
            ("x^2 + y^2 + z^2 = 4, z ≥ 0", "陰関数（不等式で切り取り）"),
            ("z = x^2 + y^2, z ≤ 4", "z = f(x, y)（不等式で切り取り）"),
            ("y = [1, 2] x, z = 0", "連立方程式の曲線 × 2"),
        ] {
            assert_eq!(kind(src), want, "{src}");
        }
        let Ok(Plot::System { eqs, cuts, strict, .. }) = compile("y = x, 0 ≤ x ≤ 1") else { panic!() };
        assert_eq!((eqs.len(), cuts.len(), strict), (1, 2, vec![false, false]));
    }

    /// 不等号の書き方は、どれも同じ G ≤ 0 になる（`<` は厳密の印だけが違う）
    #[test]
    fn relations_are_equivalent() {
        let g = |src: &str| match compile(src) {
            Ok(Plot::System { cuts, strict, .. }) => (cuts.into_iter().next().unwrap(), strict[0]),
            _ => panic!("{src}"),
        };
        let pts: Vec<[f64; 3]> =
            (0..100).map(|k| [(k as f64 * 0.37).sin() * 3.0, (k as f64 * 0.71).cos() * 3.0, k as f64 * 0.05]).collect();
        let vals = |p: &Program| {
            let cols: [Vec<f64>; 3] = [0, 1, 2].map(|c| pts.iter().map(|q| q[c]).collect());
            let mut out = vec![C::new(0.0, 0.0); pts.len()];
            p.eval_batch(&[&cols[0], &cols[1], &cols[2]], &mut out);
            out
        };
        let (base, _) = g("x <= y");
        for src in ["x ≤ y", "x ≦ y", "y >= x", "y ≥ x", "x＜=y", "x < y"] {
            let (p, strict) = g(src);
            assert_eq!(vals(&p), vals(&base), "{src}");
            assert_eq!(strict, src == "x < y", "{src}");
        }
    }

    /// ∃・∀ の中身の ∧・∨ は作用域の中で閉じる（文書 13 の RL0。#145）
    #[test]
    fn quantifier_bodies_with_logic() {
        // 不等式の領域の G を、点の並びで求める
        let cut_values = |src: &str, pts: &[[f64; 3]]| -> (Vec<f64>, bool) {
            let Ok(Plot::System { cuts, strict, eqs, .. }) = compile(src) else { panic!("{src} が不等式の領域にならない") };
            assert!(eqs.is_empty() && cuts.len() == 1, "{src}");
            let cols: [Vec<f64>; 3] = [0, 1, 2].map(|c| pts.iter().map(|q| q[c]).collect());
            let mut out = vec![C::new(0.0, 0.0); pts.len()];
            cuts[0].eval_batch(&[&cols[0], &cols[1], &cols[2]], &mut out);
            (out.iter().map(|v| v.re).collect(), strict[0])
        };
        // 表示範囲 [-3, 3]² の 33 × 33 点（z = 0.5）
        let grid: Vec<[f64; 3]> = (0..33 * 33).map(|k| [-3.0 + 6.0 * (k % 33) as f64 / 32.0, -3.0 + 6.0 * (k / 33) as f64 / 32.0, 0.5]).collect();
        // ∃a ∈ [0, 1]: x² + y² ≤ a ∨ y > 2 は、単位円板と y > 2 の和（境目から離れた点で所属が一致）
        let (g, _) = cut_values("@exists(a,0,1) x^2 + y^2 ≤ a ∨ y > 2", &grid);
        let mut checked = 0;
        for (p, v) in grid.iter().zip(&g) {
            let r = p[0] * p[0] + p[1] * p[1];
            if (r - 1.0).abs() < 0.05 || (p[1] - 2.0).abs() < 0.05 {
                continue;
            }
            checked += 1;
            assert_eq!(*v <= 0.0, r <= 1.0 || p[1] > 2.0, "{p:?}: G = {v}");
        }
        assert!(checked > 900);
        // ∀a ∈ [0, 1]: x ≤ a ∨ x > a はすべての点で真（表示範囲の全体）
        let (g, _) = cut_values("@forall(a,0,1) x ≤ a ∨ x > a", &grid);
        assert!(g.iter().all(|v| *v <= 0.0), "{g:?}");
        // ∀ は「または」に分配しない: ∀a ∈ [0, 1]: x < a ∨ x > a + 2 は x < 0 か x > 3（∀a x < a ∨ ∀a x > a + 2）
        let (g, _) = cut_values("@forall(a,0,1) x < a ∨ x > a + 2", &grid);
        for (p, v) in grid.iter().zip(&g) {
            if p[0].abs() > 0.05 && (p[0] - 3.0).abs() > 0.05 {
                assert_eq!(*v < 0.0, p[0] < 0.0 || p[0] > 3.0, "{p:?}: G = {v}");
            }
        }
        // ∃a ∈ [0, 1]: x = a ∧ y = a ∧ z = 0 は (0, 0, 0) から (1, 1, 0) の線分（コンマで区切った連立と同じ曲線）
        for src in ["@exists(a,0,1) x = a ∧ y = a ∧ z = 0", "@exists(a,0,1) x = a, y = a, z = 0"] {
            let Ok(Plot::Curve { sets, .. }) = compile(src) else { panic!("{src} が曲線にならない") };
            let at = |t: f64| -> Vec<f64> {
                sets[0]
                    .iter()
                    .map(|p| {
                        let mut out = [C::new(0.0, 0.0)];
                        p.eval_batch(&[&[t]], &mut out);
                        out[0].re
                    })
                    .collect()
            };
            let (a, b) = (at(0.0), at(1.0));
            assert!(a.iter().zip([0.0, 0.0, 0.0]).all(|(u, v)| (u - v).abs() < 1e-9), "{src}: {a:?}");
            assert!(b.iter().zip([1.0, 1.0, 0.0]).all(|(u, v)| (u - v).abs() < 1e-9), "{src}: {b:?}");
        }
        assert_eq!(crate::expand::param_range("t"), Some((0.0, 1.0)));
        // ∃ は「または」に分配する: 等式のかたまりと不等式のかたまりを重ねる
        let Ok(Plot::Multi(parts)) = compile("@exists(a,0,1) x = a ∧ y = a ∧ z = 0 ∨ x^2 + y^2 + z^2 ≤ a") else { panic!("重ねた図形にならない") };
        assert_eq!(parts.len(), 2);
        // 等式 1 本と a を含まない不等式の「かつ」は、範囲で重ねる（コンマの連立と同じ種類）
        assert_eq!(kind("@exists(a,0,1) x^2 + y^2 + (z - a)^2 = 1 ∧ x ≥ 0"), kind("@exists(a,0,1) x^2 + y^2 + (z - a)^2 = 1, x ≥ 0"));
        // a を含む等式の ∀・≠ の ∃ は、同じ意味の量化の無い条件に直す（文書 31 の LF4）: どちらも y > 0
        for src in ["@forall(a,0,1) x = a ∨ y > 0", "@exists(a,0,1) x ≠ a ∧ y > 0"] {
            let (g, strict) = cut_values(src, &grid);
            assert!(strict && grid.iter().zip(&g).all(|(p, v)| p[1].abs() < 1e-9 || (*v < 0.0) == (p[1] > 0.0)), "{src}");
        }
        // この道で描けない形・入れ子・条件の途中の ∃ は、論理式の道で消す（文書 13 の RL3。前は誤り）
        for src in ["@exists(a,0,1) x = a ∧ y^2 = a", "@exists(a,0,1) x = a ∧ @exists(b,0,1) y = b", "x > 0 ∧ @exists(a,0,1) y = a"] {
            assert!(!kind(src).starts_with("error"), "{src}: {}", kind(src));
        }
    }

    #[test]
    fn system_errors() {
        for src in ["(x = y)", "x <", "x = y,", ", x = y", "sin(x ≤ 1)"] {
            assert!(kind(src).starts_with("error"), "{src}: {}", kind(src));
        }
        // 範囲を共有する略記: x, y = 1 は x = 1 かつ y = 1（parser::expand_shared_bounds）
        assert_eq!(kind("x, y = 1"), "連立方程式の曲線");
        assert_eq!(kind("(x = y)"), "error: =・≤ などは、括弧の外に書いてください（4文字目）");
        assert!(kind("x = y,").contains("`,` の前後に式を書いてください"));
        // 1 行に並べた定義（many_definitions.rs）
        assert!(!kind("a = 1, b = 2").starts_with("error"));
        let four = Space::basic(4, [0, 1, 2], vec![0.0; 4]);
        // 4 本の等式も点を調べる。上限は 12 本
        assert!(compile_with("x^2 = y = z = w = 1", &Params::new(), &four).is_ok());
        let e = compile_with(&vec!["x + y = z"; 13].iter().enumerate().map(|(k, s)| format!("{s}^{}", k + 2)).collect::<Vec<_>>().join(", "), &Params::new(), &four).err().unwrap();
        assert!(e.contains("等式が多すぎます"), "{e}");
        // 全部が 1 次式なら、先に掃き出す（計画 M7）。断面 w = 0 では w = 1 が成り立たないので、解が無い
        let e = compile_with("x = y = z = w = 1", &Params::new(), &four).err().unwrap();
        assert!(e.contains("解がありません"), "{e}");
        // エラーの位置は、式全体での位置
        let e = kind("y = x, z = (");
        assert!(e.ends_with("（13文字目）"), "{e}");
    }

    #[test]
    fn classify() {
        assert_eq!(kind("sin(x) y"), "z = f(x, y)");
        assert_eq!(kind("z = x^2"), "z = f(x, y)");
        assert_eq!(kind("x^2 + y^2 = z"), "z = f(x, y)");
        assert_eq!(kind("y = x z"), "y = f(x, z)");
        assert_eq!(kind("x = cos(y)"), "x = f(y, z)");
        assert_eq!(kind("x^2 + y^2 + z^2 = 1"), "陰関数");
        assert_eq!(kind("z = z^2 + x"), "陰関数");
        assert_eq!(kind("x = y = z"), "連立方程式の曲線");
        assert!(kind("x + z").starts_with("error"));
        assert_eq!(kind("(cos t, sin t, t)"), "媒介変数表示の曲線");
        assert_eq!(kind("(cos t, sin t)"), "媒介変数表示の曲線");
        assert_eq!(kind("(u, v, u v)"), "媒介変数表示の曲面");
        assert_eq!(kind("(1, 2, 3)"), "点");
        assert_eq!(kind("(u, v, t)"), "媒介変数表示の立体");
        assert_eq!(compile("(u, t, 0)").unwrap().param_vars(), vec!["u", "v", "t"]);
        assert!(kind("(u, t_1, 0)").starts_with("error"));
        // 座標と t の組は、時間で変わる流れ（文書 30 の DF7。前は誤り）。ほかの媒介変数との組は誤りのまま
        assert!(!kind("(t, x, 0)").starts_with("error"));
        assert!(kind("(u, x, 0)").starts_with("error"));
        assert!(kind("(1, 2, 3, 4)").starts_with("error"));
        // 括弧の掛け算は組ではない
        assert_eq!(kind("(x+1)(y-1)"), "z = f(x, y)");
    }

    /// 媒介変数を使わない組は「点」（文書 18 の区切りの決めごと 10。前は「媒介変数表示の曲線」で、t の範囲の欄も出ていた）。
    /// 計算エンジンでは今までどおり t の定数の曲線（描く道・取っ手は同じ）
    #[test]
    fn constant_tuple_is_point() {
        let mut ps = Params::new();
        ps.insert("p".into(), C::new(0.0, 0.0));
        ps.insert("q".into(), C::new(1.0, 0.0));
        let sp = Space::standard();
        for src in ["(p, q, 0)", "(1, 2, 0)", "(p + 1, 2 q, 0)"] {
            let p = compile_with(src, &ps, &sp).unwrap();
            assert!(matches!(p, Plot::Curve { .. }), "{src}");
            assert!(p.is_point(), "{src}");
            assert_eq!(p.kind_label(), "点", "{src}");
        }
        assert_eq!(compile_with("([1, 2], q, 0)", &ps, &sp).unwrap().kind_label(), "点 × 2");
        // t を使う組は今までどおり
        for src in ["(cos t, sin t, 0)", "(p cos t, q, 0)"] {
            let p = compile_with(src, &ps, &sp).unwrap();
            assert!(!p.is_point(), "{src}");
            assert_eq!(p.kind_label(), "媒介変数表示の曲線", "{src}");
            assert_eq!(p.param_vars(), vec!["t"], "{src}");
        }
    }

    #[test]
    fn polar_parametric_surface() {
        let source = "(r cos theta ,r sin theta , sqrt(r) cos ((theta)/(2)))";
        let space = Space::standard();
        let mut params = Params::new();
        let plot = compile_with(source, &params, &space).unwrap();
        assert_eq!(plot.param_vars(), ["r", "theta"]);
        let Plot::Surface { sets, .. } = plot else { panic!("媒介変数表示の曲面が必要") };
        let angle = std::f64::consts::FRAC_PI_2;
        let expected = [0.0, 4.0, 2.0_f64.sqrt()];
        for (prog, value) in sets[0].iter().zip(expected) {
            let mut actual = [C::new(0.0, 0.0)];
            prog.eval_batch(&[&[4.0], &[angle]], &mut actual);
            assert!((actual[0] - C::new(value, 0.0)).norm() < 1e-12);
        }

        params.insert("r".into(), C::new(4.0, 0.0));
        params.insert("theta".into(), C::new(angle, 0.0));
        let curve = compile_with("(r cos(t), r sin(t), theta)", &params, &space).unwrap();
        assert_eq!(curve.param_vars(), ["t"]);
        let point = compile_with(source, &params, &space).unwrap();
        assert_eq!(point.param_vars(), ["t"]);
    }

    #[test]
    fn complex_plane() {
        assert_eq!(kind("e^(i t)"), "複素平面の曲線（横 Re f, 奥 Im f）");
        assert_eq!(kind("e^(it)"), "複素平面の曲線（横 Re f, 奥 Im f）");
        assert_eq!(kind("gamma (1+it)"), "複素平面の曲線（横 Re f, 奥 Im f）");
        assert_eq!(kind("(u + i v)^2"), "複素平面の曲面（横 Re f, 奥 Im f）");
        // 座標を使えば今までどおり陽関数
        assert_eq!(kind("e^(i x)"), "z = f(x, y)");
        // t がパラメータとして定義されていれば、t はパラメータ（e^(i t) は1つの複素数なので点、t だけなら平面）
        let mut ps = Params::new();
        ps.insert("t".into(), C::new(2.0, 0.0));
        assert_eq!(compile_with("e^(i t)", &ps, &Space::standard()).unwrap().kind_label(), "複素平面の点（横 Re f, 奥 Im f）");
        assert_eq!(compile_with("2t", &ps, &Space::standard()).unwrap().kind_label(), "z = f(x, y)");
        // 点を計算すると単位円（縦を t にすると、らせん）
        let mut sp = Space::standard();
        sp.lift_param = true;
        let p = compile_with("e^(i t)", &Params::new(), &sp).unwrap();
        assert_eq!(p.kind_label(), "複素平面の曲線（横 Re f, 奥 Im f, 縦 t）");
        let Plot::ComplexPlane { inner, .. } = p else { panic!() };
        let Plot::Curve { sets, .. } = *inner else { panic!() };
        let t = [0.5];
        let at = |k: usize| {
            let mut out = [C::new(0.0, 0.0)];
            sets[0][k].eval_batch(&[&t], &mut out);
            out[0].re
        };
        assert!((at(0) - 0.5f64.cos()).abs() < 1e-12);
        assert!((at(1) - 0.5f64.sin()).abs() < 1e-12);
        assert!((at(2) - 0.5).abs() < 1e-12);
        sp.lift_param = false;
        sp.complex_height = Some(crate::functions::Func::Abs);
        assert_eq!(compile_with("2e^(i t)", &Params::new(), &sp).unwrap().kind_label(), "複素平面の曲線（横 Re f, 奥 Im f, 縦 |f|）");
        // リストも使える
        assert!(kind("[1, 2] e^(i t)").starts_with("複素平面の曲線"));
    }

    #[test]
    fn complex_point() {
        assert_eq!(kind("1 + 2i"), "複素平面の点（横 Re f, 奥 Im f）");
        assert_eq!(kind("[1, 2] + i"), "複素平面の点（横 Re f, 奥 Im f）");
        // 実数の定数は今までどおり平面
        assert_eq!(kind("2"), "z = f(x, y)");
        let mut ps = Params::new();
        ps.insert("a".into(), C::new(2.0, 0.0));
        ps.insert("c".into(), C::new(1.0, 1.0));
        let sp = Space::standard();
        assert_eq!(compile_with("a", &ps, &sp).unwrap().kind_label(), "z = f(x, y)");
        assert_eq!(compile_with("c^2", &ps, &sp).unwrap().kind_label(), "複素平面の点（横 Re f, 奥 Im f）");
        // 複素数のスライダーなら、値がたまたま実数でも点のまま
        let mut sp = Space::standard();
        sp.complex_params = vec!["a".into()];
        assert_eq!(compile_with("a", &ps, &sp).unwrap().kind_label(), "複素平面の点（横 Re f, 奥 Im f）");
        // 点の位置
        let p = compile_with("c^2", &ps, &Space::standard()).unwrap();
        let Plot::ComplexPlane { inner, .. } = p else { panic!() };
        let Plot::Curve { sets, .. } = *inner else { panic!() };
        let at = |k: usize| {
            let mut out = [C::new(0.0, 0.0)];
            sets[0][k].eval_batch(&[&[0.0]], &mut out);
            out[0].re
        };
        assert!(at(0).abs() < 1e-12 && (at(1) - 2.0).abs() < 1e-12);
    }

    #[test]
    fn params() {
        assert_eq!(kind("a = 2"), "パラメータ");
        assert_eq!(kind("k = 2pi + i"), "パラメータ");
        assert_eq!(kind("a = x + 1"), "error: 変数 'a' はここでは使えません（使える変数: x, y, z）");
        // t, u, v も、組の外ではパラメータとして使える
        assert_eq!(kind("t = 1"), "パラメータ");
        let mut ps = Params::new();
        ps.insert("a".into(), C::new(3.0, 0.0));
        ps.insert("t".into(), C::new(2.0, 0.0));
        let sp = Space::standard();
        // a を使う式
        let p = compile_with("z = a x", &ps, &sp).unwrap();
        assert_eq!(p.used_params(), vec!["a".to_string()]);
        // 組の外の t はパラメータ、組の中の t は媒介変数
        assert_eq!(compile_with("z = t x", &ps, &sp).unwrap().used_params(), vec!["t".to_string()]);
        assert!(compile_with("(t, t, t)", &ps, &sp).unwrap().used_params().is_empty());
        // ほかのパラメータを使うパラメータ
        match compile_with("b = 2a + i", &ps, &sp).unwrap() {
            Plot::Param { name, value, uses } => {
                assert_eq!(name, "b");
                assert_eq!(value, C::new(6.0, 1.0));
                assert_eq!(uses, vec!["a".to_string()]);
            }
            _ => panic!(),
        }
        // 自分自身は使えない
        assert!(compile_with("a = a + 1", &ps, &sp).is_err());
    }

    #[test]
    fn names() {
        assert_eq!(coord_name(3), "w");
        assert_eq!(coord_name(4), "w2");
        assert_eq!(coord_index("w1"), Some(3));
        assert_eq!(coord_index("w2"), Some(4));
        assert_eq!(coord_index("a"), None);
        assert_eq!(coord_index("w0"), None);
        assert!(is_param_var("t3") && is_param_var("u") && !is_param_var("w2") && !is_param_var("ta"));
    }

    #[test]
    fn four_dims() {
        let ps = Params::new();
        // 3次元のときに w を使うとエラー
        assert!(kind("x + w = 1").contains("次元を 4 以上"));
        // 4次元の超球 x² + y² + z² + w² = 4 の w = 1 での断面は、陰関数（半径 √3 の球）
        let sp = space4([0, 1, 2], 1.0);
        let p = compile_with("x^2 + y^2 + z^2 + w^2 = 4", &ps, &sp).unwrap();
        assert_eq!(p.kind_label(), "陰関数");
        assert_eq!(p.used_params(), vec!["w".to_string()]); // w の断面の値を使っている
        // 縦の軸に w を表示すると、w = f(x, y) は陽関数
        let sp = space4([0, 1, 3], 0.0);
        assert_eq!(compile_with("w = x y", &ps, &sp).unwrap().kind_label(), "w = f(x, y)");
        // = が無い式は「縦の軸の座標 = 式」
        assert_eq!(compile_with("x + z", &ps, &sp).unwrap().kind_label(), "w = f(x, y)");
        // 表示していない座標だけの式 w = 1 は、断面の値で全部か空か（描くものは無い）
        for (w, say) in [(0.0, "この断面は空です"), (1.0, "すべての点が入ります")] {
            assert!(matches!(compile_with("w = 1", &ps, &space4([0, 1, 2], w)), Ok(Plot::Multi(v)) if v.is_empty()));
            assert!(crate::expand::kind_label().unwrap().contains(say), "w = {w}");
        }
        // 4次元の媒介変数表示
        let sp = space4([0, 1, 2], 0.0);
        assert_eq!(
            compile_with("(cos u, sin u, cos v, sin v)", &ps, &sp).unwrap().kind_label(),
            "媒介変数表示の曲面"
        );
        assert_eq!(compile_with("(t_1, t_2, 0, t_1 t_2)", &ps, &sp).unwrap().param_vars(), vec!["t1", "t2"]);
        assert_eq!(compile_with("(t_1, t_2, t_3, 0)", &ps, &sp).unwrap().kind_label(), "媒介変数表示の立体");
        // 媒介変数が4つ以上でも描ける（面をたくさん描いて表す）
        let p = compile_with("(t_1, t_2, t_3, t_4)", &ps, &sp).unwrap();
        assert_eq!(p.kind_label(), "媒介変数表示の多変数の図形（4 変数）");
        assert_eq!(p.param_vars(), vec!["t1", "t2", "t3", "t4"]);
        // 番号は飛んでいてもよい（小さい順に並べる）。同じ媒介変数を何度使っても1つ
        assert_eq!(compile_with("(t_7 t_2, t_2, t_10 + t_7, t_4)", &ps, &sp).unwrap().param_vars(), vec!["t2", "t4", "t7", "t10"]);
        let many = "(t_1+t_2+t_3+t_4+t_5, t_6+t_7+t_8+t_9, 0, 0)";
        assert!(compile_with(many, &ps, &sp).err().unwrap().contains("8 個まで"));
        assert!(compile_with("(1, 2, 3, 4, 5)", &ps, &sp).err().unwrap().contains("次元を 5"));
        // 5次元目は w₂
        let sp5 = Space::basic(5, [0, 3, 4], vec![0.5; 5]);
        assert_eq!(compile_with("w_2 = x + w", &ps, &sp5).unwrap().kind_label(), "w2 = f(x, w)");
    }

    #[test]
    fn ranges_make_solids() {
        let ps = Params::new();
        // w を範囲で重ねる: 超球の断面（球）を重ねた立体
        let mut sp = space4([0, 1, 2], 0.0);
        sp.ranges[3] = Some((-1.0, 1.0));
        let p = compile_with("x^2 + y^2 + z^2 + w^2 = 4", &ps, &sp).unwrap();
        assert_eq!(p.kind_label(), "範囲で重ねた立体");
        // w を使わない式は、ふつうの曲面のまま
        assert_eq!(compile_with("z = x", &ps, &sp).unwrap().kind_label(), "z = f(x, y)");
        // パラメータを範囲で重ねる: 陽関数 → 立体、曲線 → 曲面
        let mut sp = Space::standard();
        sp.param_ranges.push(("a".into(), 0.0, 2.0));
        assert_eq!(compile_with("z = a x^2", &ps, &sp).unwrap().kind_label(), "範囲で重ねた立体");
        let p = compile_with("(cos t, sin t, a)", &ps, &sp).unwrap();
        assert_eq!(p.kind_label(), "媒介変数表示の曲面");
        assert_eq!(p.param_vars(), vec!["t", "a"]);
        // 曲面を範囲で重ねると立体
        let p = compile_with("(u, v, a)", &ps, &sp).unwrap();
        assert_eq!(p.kind_label(), "媒介変数表示の立体");
        assert_eq!(p.param_vars(), vec!["u", "v", "a"]);
        // 立体をさらに範囲で重ねると、多変数の図形
        sp.param_ranges.push(("b".into(), 0.0, 1.0));
        let p = compile_with("(u, v, a b)", &ps, &sp).unwrap();
        assert_eq!(p.param_vars(), vec!["u", "v", "a", "b"]);
        assert!(matches!(p, Plot::Sheets { .. }));
    }

    #[test]
    fn rotation() {
        use crate::eval::Program;
        let ps = Params::new();
        // xy 平面で 90° 回すと、点 (1, 0, 0) は (0, 1, 0) に移る
        let mut sp = Space::standard();
        sp.rotation[0] = std::f64::consts::FRAC_PI_2;
        let m = sp.rotation_matrix().unwrap();
        assert!((m[0][0]).abs() < 1e-12 && (m[1][0] - 1.0).abs() < 1e-12);
        // 平面 x − 1 = 0 は、回すと平面 y = 1 になる（陽関数の形でないので、陰関数として式に代入して回す）
        let p = compile_with("x - 1 = 0", &ps, &sp).unwrap();
        let prog: &Program = match &p {
            Plot::Implicit { prog, .. } => prog,
            _ => panic!("回転すると陰関数になる"),
        };
        let mut out = [C::new(0.0, 0.0); 2];
        // (5, 1, 0) は y = 1 の上、(1, 5, 0) は上にない
        prog.eval_batch(&[&[5.0, 1.0], &[1.0, 5.0], &[0.0, 0.0]], &mut out);
        assert!(out[0].norm() < 1e-12 && out[1].norm() > 1.0);
        // 中心 (1, 0, 0) の周りで 90° 回すと、平面 x = 1 は中心を通るので y = 0 になる
        sp.center = vec![1.0, 0.0, 0.0, 0.0, 0.0];
        let p = compile_with("x - 1 = 0", &ps, &sp).unwrap();
        if let Plot::Implicit { prog, .. } = &p {
            prog.eval_batch(&[&[7.0, 0.0], &[0.0, 0.0], &[0.0, 0.0]], &mut out);
            assert!(out[0].norm() < 1e-12);
        }
        // 媒介変数表示も回る: 点 (2, 0, 0) を xy で 90° 回すと (0, 2, 0)
        let mut sp = Space::standard();
        sp.rotation[0] = std::f64::consts::FRAC_PI_2;
        let view = |sp: &Space, p: &[f64]| sp.view_rows().map(|(c0, cs)| c0 + cs.iter().zip(p).map(|(c, x)| c * x).sum::<f64>());
        let q = view(&sp, &[2.0, 0.0, 0.0]);
        assert!(q[0].abs() < 1e-12 && (q[1] - 2.0).abs() < 1e-12);
        // 次元が5未満でも、回転は5次元（5C2 = 10 通り）。6次元なら 6C2 = 15 通り
        assert_eq!(Space::basic(4, [0, 1, 2], vec![0.0; 4]).rotation.len(), 10);
        assert_eq!(Space::basic(6, [0, 1, 2], vec![0.0; 6]).rotation.len(), 15);
        // 3次元でも xw 平面で回せる。点 (2, 0, 0) を xw で 60° 回すと、x 成分は 2·cos60° = 1 に縮む
        let mut sp = Space::standard();
        sp.rotation[2] = std::f64::consts::FRAC_PI_3; // 組 (0,3) = xw は3番目
        assert!((view(&sp, &[2.0, 0.0, 0.0])[0] - 1.0).abs() < 1e-12);
        // x = 1 は w 方向に伸びた形なので、xw で 60° 回して w = 0 で見ると x = 1/cos60° = 2。
        // 傾いた座標系の陽関数になる（高さの向き e₃ が x 軸）
        if let Plot::Tilted { prog, frame, .. } = compile_with("x = 1", &ps, &sp).unwrap() {
            let mut o = [C::new(0.0, 0.0)];
            prog.eval_batch(&[&[0.0], &[0.0]], &mut o);
            assert!((frame[2][0].abs() - 1.0).abs() < 1e-12);
            assert!((o[0].re * frame[2][0] - 2.0).abs() < 1e-12);
        } else {
            panic!()
        }
        // 2D の切り口では、陰関数として計算し直す
        sp.flat_slice = true;
        if let Plot::Implicit { prog, .. } = compile_with("x = 1", &ps, &sp).unwrap() {
            let mut o = [C::new(0.0, 0.0)];
            prog.eval_batch(&[&[2.0], &[0.0], &[0.0]], &mut o);
            assert!(o[0].norm() < 1e-12);
        } else {
            panic!()
        }
    }

    #[test]
    fn explicit_rotation_points() {
        use crate::mesh::{explicit_nd, project, Domain};
        // z = 1（高さ 1 の平面）を yz で 90° 回すと、y = −1 の平面になる
        let ps = Params::new();
        let mut sp = Space::standard();
        sp.rotation[4] = std::f64::consts::FRAC_PI_2; // 組 (1,2) = yz
        let Plot::Explicit { axis, prog, rotated: true, .. } = compile_with("z = 1", &ps, &sp).unwrap() else {
            panic!("陽関数のまま回す")
        };
        let dom = Domain { lo: [-3.0; 3], hi: [3.0; 3] };
        let shape = explicit_nd(&prog, axis, sp.axes, &sp.slice, dom, 6, crate::mesh::ComplexMode::Off, false, false, 6.0);
        let m = project(&shape, &sp.view(0.0), Domain { lo: [-3.0; 3], hi: [3.0; 3] });
        assert!(!m.positions.is_empty());
        for q in m.positions.chunks_exact(3) {
            assert!((q[1] + 1.0).abs() < 1e-6, "y = {}", q[1]);
        }
    }

    #[test]
    fn rotated_explicit_keeps_jumps() {
        use crate::mesh::{explicit_nd, project, Domain};
        // 階段 z = floor(x) を xy で回しても（z は変わらない）、段差をまたぐ三角形を作らない
        let ps = Params::new();
        let mut sp = Space::standard();
        sp.rotation[0] = 0.4; // 組 (0,1) = xy
        let Plot::Explicit { axis, prog, rotated: true, .. } = compile_with("z = floor(x)", &ps, &sp).unwrap() else {
            panic!("陽関数のまま回す")
        };
        let dom = Domain { lo: [-6.0; 3], hi: [6.0; 3] };
        let shape = explicit_nd(&prog, axis, sp.axes, &sp.slice, dom, 40, crate::mesh::ComplexMode::Off, false, true, 6.0);
        assert!(shape.keep_full);
        let m = project(&shape, &sp.view(0.0), Domain { lo: [-3.0; 3], hi: [3.0; 3] });
        assert!(m.keep_full);
        assert!(!m.indices.is_empty());
        for t in m.indices.chunks_exact(3) {
            let z = [t[0], t[1], t[2]].map(|k| m.positions[k as usize * 3 + 2]);
            let spread = z.iter().cloned().fold(f32::MIN, f32::max) - z.iter().cloned().fold(f32::MAX, f32::min);
            assert!(spread < 0.5, "段差をまたぐ三角形: {z:?}");
        }
    }

    #[test]
    fn rotated_explicit_flat_slice_is_implicit() {
        // 2D の切り口では、回した z = f(x, y) を陰関数として計算し直す（0 に接するだけの所も見つけられる）
        let ps = Params::new();
        let mut sp = Space::standard();
        sp.rotation[0] = 0.4; // xy
        sp.flat_slice = true;
        let Plot::Implicit { prog, from: Some(_), .. } = compile_with("z = x^2 + y^2", &ps, &sp).unwrap() else {
            panic!("陰関数として計算し直す")
        };
        let d = crate::mesh::Domain { lo: [-10.0, -10.0, -6.0], hi: [10.0, 10.0, 6.0] };
        let m = crate::mesh::implicit_curve_2d(&prog, d, 320);
        // 原点の1点だけ
        assert_eq!(m.positions.len(), 9, "{:?}", m.positions);
        assert!(m.positions[0].abs() < 1e-3 && m.positions[1].abs() < 1e-3);
        // 回した階段: 線は段の縁（回す前の座標 x' か y' が整数）の上にきっちり乗る（格子に対して斜めでも、ぎざぎざにならない）
        let Plot::Implicit { prog, .. } = compile_with("z = floor(x)/2 + floor(y)/4", &ps, &sp).unwrap() else { panic!() };
        let m = crate::mesh::implicit_curve_2d(&prog, d, 320);
        assert!(m.positions.len() > 100);
        let (c, s) = (0.4f64.cos(), 0.4f64.sin());
        for q in m.positions.chunks_exact(3).filter(|q| q[0].is_finite()) {
            let (x, y) = (q[0] as f64, q[1] as f64);
            // 回す前の座標（xy で 0.4 回したものを戻す）
            let (u, v) = (c * x + s * y, -s * x + c * y);
            let off = |a: f64| (a - a.round()).abs();
            assert!(off(u).min(off(v)) < 2e-3, "段の縁から外れた点 ({x}, {y}) → ({u}, {v})");
        }
        // y = f(x)（縦の座標を使わない）は、今までどおり陽関数のまま回す
        assert!(matches!(compile_with("y = x^2", &ps, &sp).unwrap(), Plot::Explicit { rotated: true, .. }));
        // 切り口でなければ、陽関数のまま回す
        sp.flat_slice = false;
        assert!(matches!(compile_with("z = x^2 + y^2", &ps, &sp).unwrap(), Plot::Explicit { rotated: true, .. }));
    }

    #[test]
    fn explicit_rotation_as_surface() {
        let ps = Params::new();
        let mut sp = Space::standard();
        // xz で回すだけなら、陽関数のまま（点を計算してから回す）
        sp.rotation[1] = 0.3;
        assert!(matches!(compile_with("z = x y", &ps, &sp).unwrap(), Plot::Explicit { rotated: true, .. }));
        // xw（表示していない w の方向）が絡むと、傾いた座標系の陽関数になる（2D の切り口では陰関数）
        sp.rotation[2] = 0.3;
        assert!(matches!(compile_with("z = x y", &ps, &sp).unwrap(), Plot::Tilted { .. }));
        sp.flat_slice = true;
        assert!(matches!(compile_with("z = x y", &ps, &sp).unwrap(), Plot::Implicit { .. }));
        // 式が使っていない座標どうし（3次元のときの w と w₂）の回転は、影響しない
        let mut sp = Space::standard();
        sp.rotation[9] = 0.5; // 組 (3,4) = ww₂
        assert!(sp.rotation_keeps_shown(&["x".into(), "y".into(), "z".into()]));
        // 4次元で、断面の値として w を使う式に zw の回転をかけると、陰関数
        let mut sp = space4([0, 1, 2], 1.0);
        sp.rotation[7] = 0.2; // 組 (2,3) = zw
        assert!(!sp.rotation_keeps_shown(&["z".into(), "w".into()]));
    }

    #[test]
    fn rotated_complex_explicit() {
        // xw で回すと、傾いた座標系の陽関数になる。複素数の色分けをしているなら、高さは |f| で、色は f
        let ps = Params::new();
        let mut sp = space4([0, 1, 2], 0.0);
        sp.rotation[2] = 0.3; // xw
        sp.complex_height = Some(crate::functions::Func::Abs);
        let p = compile_with("z = (x + i y)^2", &ps, &sp).unwrap();
        assert_eq!(p.kind_label(), "z = f(x, y)（回したもの）");
        let Plot::Tilted { prog, color: Some(color), .. } = p else { panic!() };
        let mut out = [C::new(0.0, 0.0); 3];
        let (us, vs) = ([0.3, -0.7, 1.1], [0.5, 0.2, -0.4]);
        prog.eval_batch(&[&us, &vs], &mut out);
        assert!(out.iter().all(|z| z.im.abs() < 1e-12));
        color.eval_batch(&[&us, &vs], &mut out);
        assert!(out.iter().any(|z| z.im.abs() > 1e-3));
        // 2D の切り口では陰関数として計算し直す。f の代わりに |f| を使うので、
        // F = z − |(x + iy)²| は実数になる（f のままだと複素数になり、曲面が描けない）
        sp.flat_slice = true;
        let p = compile_with("z = (x + i y)^2", &ps, &sp).unwrap();
        assert_eq!(p.kind_label(), "陰関数（z = f(x, y) を回したもの）");
        let Plot::Implicit { prog, .. } = p else { panic!() };
        let mut out = [C::new(0.0, 0.0); 3];
        prog.eval_batch(&[&[0.3, -0.7, 1.1], &[0.5, 0.2, -0.4], &[0.1, 0.9, 0.0]], &mut out);
        assert!(out.iter().all(|z| z.im.abs() < 1e-12));
    }

    #[test]
    fn lists() {
        let ps = Params::new();
        let sp = space4([0, 1, 2], 0.0);
        // 正八胞体の x 方向の辺 8 本
        match compile_with("(t, [-1, 1], [-1, 1], [-1, 1])", &ps, &sp).unwrap() {
            Plot::Curve { sets, .. } => assert_eq!(sets.len(), 8),
            _ => panic!(),
        }
        // 正八胞体の xy 方向の面 4 枚
        match compile_with("(u, v, [-1, 1], [-1, 1])", &ps, &sp).unwrap() {
            Plot::Surface { sets, .. } => assert_eq!(sets.len(), 4),
            _ => panic!(),
        }
        // 式の中のリストも展開される: (t, 2[1, 3]) → (t, 2), (t, 6)
        let Plot::Curve { sets, .. } = compile_with("(t, 2[1, 3], 0)", &ps, &Space::standard()).unwrap() else {
            panic!()
        };
        let mut o = [C::new(0.0, 0.0)];
        sets[1][1].eval_batch(&[&[0.0]], &mut o);
        assert_eq!(o[0], C::new(6.0, 0.0));
        // 陽関数・陰関数でも使える: 要素の数だけ図形ができる
        match compile("z = [1, 2] x").unwrap() {
            Plot::Multi(ps) => {
                assert_eq!(ps.len(), 2);
                assert!(ps.iter().all(|p| p.kind_label() == "z = f(x, y)"));
            }
            _ => panic!(),
        }
        let p = compile("x^2 + y^2 + z^2 = [1, 4, 9]").unwrap();
        assert_eq!(p.kind_label(), "陰関数 × 3");
        // 2つのリストは組み合わせ（2 × 2 = 4 個）
        assert_eq!(compile("z = [1, 2] x + [0, 1]").unwrap().kind_label(), "z = f(x, y) × 4");
        // パラメータの値には使えない
        assert!(compile("a = [1, 2]").is_err());
        assert!(compile_with("(t, [[1, 2], 3], 0)", &ps, &Space::standard()).is_err());
    }

    #[test]
    fn constants_with_params() {
        let mut ps = Params::new();
        ps.insert("b".into(), C::new(3.0, 0.0));
        assert_eq!(eval_constant_with("2b", &ps).unwrap(), (6.0, vec!["b".to_string()]));
        assert_eq!(
            eval_constant_with("2c", &ps).unwrap_err(),
            "変数 'c' はここでは使えません（パラメータとして定義してください）"
        );
    }

    #[test]
    fn constants() {
        assert!((eval_constant("2pi").unwrap() - std::f64::consts::TAU).abs() < 1e-15);
        assert_eq!(eval_constant("-3").unwrap(), -3.0);
        assert!(eval_constant("x").is_err());
        assert!(eval_constant("sqrt(-1)").is_err());
    }

    #[test]
    fn error_position_on_right_side() {
        // 右辺の誤りの位置が、式全体での位置になっているか
        let e = match compile("z = x +") {
            Err(e) => e,
            Ok(_) => panic!(),
        };
        assert!(e.contains("8文字目"), "{e}");
    }
    #[test]
    fn gpu_implicit_matches_rotated_field() {
        // 4 次元・表示していない w が絡む回転・中心のずれ・w の断面 0.5・パラメータ a で、
        // GPU の F（元の座標の式）を P = A q + b で計算した値が、回転を入れた F（表示中の座標の式）と同じ
        let mut sp = Space::basic(4, [0, 1, 2], vec![0.0, 0.0, 0.0, 0.5]);
        sp.rotation = vec![0.3, 0.2, 0.7, 0.0, -0.4, 0.0, 0.0, 0.5, 0.0, 0.0];
        sp.center = vec![0.2, -0.1, 0.0, 0.3, 0.0];
        let mut ps = Params::new();
        ps.insert("a".into(), C::new(1.3, 0.0));
        let Plot::Implicit { prog, gpu: Some(g), .. } = compile_with("x^2 + a y^2 + z w + w^3 = 4", &ps, &sp).unwrap() else {
            panic!("陰関数で、GPU の F がある")
        };
        assert_eq!((g.dims, g.params.clone()), (4, vec!["a".to_string()]));
        let aff = sp.gpu_affine();
        assert_eq!(aff.len(), 16);
        let val = |p: &crate::eval::Program, xs: &[f64]| {
            let cols: Vec<[f64; 1]> = xs.iter().map(|&v| [v]).collect();
            let refs: Vec<&[f64]> = cols.iter().map(|c| &c[..]).collect();
            let mut out = [C::new(0.0, 0.0)];
            p.eval_batch(&refs, &mut out);
            out[0].re
        };
        for q in [[0.3, -1.2, 0.8], [2.0, 0.5, -1.5], [-0.7, 0.1, 0.0]] {
            let want = val(&prog, &q);
            let mut pp: Vec<f64> = (0..4).map(|k| aff[4 * k] * q[0] + aff[4 * k + 1] * q[1] + aff[4 * k + 2] * q[2] + aff[4 * k + 3]).collect();
            pp.push(1.3);
            let got = val(&g.prog, &pp);
            assert!((got - want).abs() < 1e-9 * (1.0 + want.abs()), "q = {q:?}: {got} と {want}");
        }
    }

    /// 重根の書き換え（文書 22 の RC2・D1）: 最上位の積・商の分子の因数の正の整数乗・絶対値・0 でない定数だけを外す
    #[test]
    fn zero_set_reduced_keeps_the_set() {
        let red = |s: &str| zero_set_reduced(&crate::parser::parse(s).unwrap());
        let same = |a: &str, b: &str| {
            assert_eq!(red(a), Some(crate::parser::parse(b).unwrap()), "{a} → {b}");
        };
        same("(x^2+y^2-1)^8", "x^2+y^2-1");
        same("(x-1)^2 (y-x)", "(x-1)(y-x)");
        same("abs(x-y)", "x-y");
        same("2 (x-1)^2", "x-1");
        same("-(x-1)^4", "x-1");
        same("abs(x-1)^3", "x-1");
        same("(x-1)(x-1)", "x-1");
        // 分子だけ。分母（0 の所は定義されない）は残す
        same("(x-1)^2/(y-2)", "(x-1)/(y-2)");
        same("(x-1)^2/3", "x-1");
        // 触らないもの: 和の項・関数の中・負の指数・整数でない指数・√・分子が定数だけ
        for s in ["(x-1)^2 + y^2", "sin((x-1)^2)", "(x-1)^(-2)", "(x-1)^(1/2)", "(x-1)^0.5", "sqrt(x-1)", "1/(x-1)^2", "x - 1", "(x-1)^2 + 0 y"] {
            assert_eq!(red(s), None, "{s}");
        }
    }
}
