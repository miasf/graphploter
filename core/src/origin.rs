//! 頂点を送る基準点（文書 3 の K0。`plan-math-notation.md` の N9）。
//!
//! 頂点は 32 ビット（f32）で画面へ送る。f32 の数は 24 ビットの精度しかないので、中心が大きく幅が小さい表示範囲
//! （中心 $10^6$・幅 $10^{-3}$ など）では、隣の頂点が同じ数になって図形がつぶれる。そこで、表示範囲の中心
//! $\mathbf c$ と幅 $w$ から基準点 $\mathbf o$ を決め、頂点は f64 のまま $\mathbf o$ を引いてから f32 にする:
//!
//! $$o_k = \begin{cases} c_k \text{ を丸めた値（[`axis`]）} & \lvert c_k\rvert > 10^3\, w_k \\ 0 & \text{それ以外} \end{cases}$$
//!
//! ふつうの表示範囲では $\mathbf o = \mathbf 0$ で、[`pos32`] は `v as f32` と 1 ビットも違わない（引き算をしない）。
//! 基準点は [`crate::plot`] の初めに [`Scope`] で入れ、終わりに戻す。結果の `MeshResult::origin` が、その結果の
//! f32 の座標の配列（頂点・線・点）が引いた基準点。f64 の配列（注目する点・画像の範囲・GPU の 1 次式）は引かない。
//! 式の計算の桁落ちは対象外（$(x - 10^6)^2$ の $x$ は f64 で持つ）。

use std::cell::Cell;

/// 中心が幅の何倍より遠いと、基準点を中心にするか
pub const FAR: f64 = 1e3;

thread_local! {
    /// 今、f32 の座標から引く基準点（媒介変数の空間で作る間は 0。[`Scope::param`]）
    static ORIGIN: Cell<[f64; 3]> = const { Cell::new([0.0; 3]) };
    /// 画面の座標の基準点（結果の `origin`。[`screen32`]）
    static SCREEN: Cell<[f64; 3]> = const { Cell::new([0.0; 3]) };
    /// 確かめる用: 表示範囲によらず、この基準点にする（[`force`]）
    static FORCED: Cell<Option<[f64; 3]>> = const { Cell::new(None) };
}

/// 表示範囲 `domain`（[横の最小, 最大, 奥の最小, 最大, 縦の最小, 最大]）の基準点（画面の横・奥・縦）。
/// 2D 表示（`flat`）では縦の座標は 0 の平面なので、縦は 0
pub fn choose(domain: &[f64], flat: bool) -> [f64; 3] {
    if let Some(o) = FORCED.with(|f| f.get()) {
        return if flat { [o[0], o[1], 0.0] } else { o };
    }
    let mut o = [0.0; 3];
    for (k, ok) in o.iter_mut().enumerate() {
        if flat && k == 2 {
            continue;
        }
        let (lo, hi) = (domain.get(2 * k).copied().unwrap_or(0.0), domain.get(2 * k + 1).copied().unwrap_or(0.0));
        *ok = axis(lo, hi);
    }
    o
}

/// 1 つの座標の基準点（範囲 lo〜hi）。中心 c を $q = 10^{\lceil \log_{10} w \rceil + 1}$ の倍数に丸める:
/// 格子線・色の段（間隔は $\{1, 2, 5\} \times 10^n$ で、幅より細かい）は f32 の相対座標の上で引くので、基準点が間隔の倍数なら
/// 線の位置がずれない。丸めても相対座標は $\pm 5.5\,w$ ほどに収まる
pub fn axis(lo: f64, hi: f64) -> f64 {
    let (c, w) = ((lo + hi) / 2.0, hi - lo);
    if !(c.is_finite() && w.is_finite() && w > 0.0 && c.abs() > FAR * w) {
        return 0.0;
    }
    // 10 の累乗は、整数の指数ならちょうどの数（10⁻ⁿ は割り算で使う）
    let e = (w.log10().ceil() + 1.0).clamp(-300.0, 300.0) as i32;
    if e >= 0 {
        let q = 10f64.powi(e);
        (c / q).round() * q
    } else {
        let inv = 10f64.powi(-e);
        (c * inv).round() / inv
    }
}

/// 今の基準点
pub fn origin() -> [f64; 3] {
    ORIGIN.with(|c| c.get())
}

/// 基準点をずらした表示範囲で、GPU の描き方を使わない理由（⚙ に出す）
pub const GPU_REASON: &str = "表示範囲が細かすぎて GPU の描き方では描けません";

/// 今の基準点が 0 でないか
pub fn active() -> bool {
    origin() != [0.0; 3]
}

/// 座標 k（0: 横, 1: 奥, 2: 縦）の値 v を、基準点を引いて f32 にする。基準点が 0 なら `v as f32` そのもの
#[inline]
pub fn pos32(v: f64, k: usize) -> f32 {
    let o = ORIGIN.with(|c| c.get())[k];
    if o == 0.0 {
        v as f32
    } else {
        (v - o) as f32
    }
}

/// 点 (横, 奥, 縦) を、基準点を引いて f32 にする
#[inline]
pub fn p32(p: [f64; 3]) -> [f32; 3] {
    let o = ORIGIN.with(|c| c.get());
    if o == [0.0; 3] {
        p.map(|v| v as f32)
    } else {
        [(p[0] - o[0]) as f32, (p[1] - o[1]) as f32, (p[2] - o[2]) as f32]
    }
}

/// 2D の平面の点 (横, 奥, 0) を、基準点を引いて f32 にする（縦は 0 のまま。2D 表示の基準点の縦は 0）
#[inline]
pub fn xy32(x: f64, y: f64) -> [f32; 3] {
    [pos32(x, 0), pos32(y, 1), 0.0]
}

/// 2D の平面の点 (横, 奥) を、基準点を引いて f32 の 2 つにする
#[inline]
pub fn xy2(p: [f64; 2]) -> [f32; 2] {
    [pos32(p[0], 0), pos32(p[1], 1)]
}

/// 2D の線分 a–b を、基準点を引いて (a, b, NaN) の 9 つの f32 にする
#[inline]
pub fn seg2(a: [f64; 2], b: [f64; 2]) -> [f32; 9] {
    let (p, q) = (xy32(a[0], a[1]), xy32(b[0], b[1]));
    [p[0], p[1], p[2], q[0], q[1], q[2], f32::NAN, f32::NAN, f32::NAN]
}

/// 3 つずつの座標の並び（横, 奥, 縦, 横, …。NaN の切れ目を含んでよい）を、基準点を引いて f32 にする
pub fn seq32(v: impl IntoIterator<Item = f64>) -> impl Iterator<Item = f32> {
    v.into_iter().enumerate().map(|(i, x)| pos32(x, i % 3))
}

/// 基準点を引いた f32 の座標 v（座標 k）を、元の f64 の値に戻す
#[inline]
pub fn abs64(v: f32, k: usize) -> f64 {
    let o = ORIGIN.with(|c| c.get())[k];
    if o == 0.0 {
        f64::from(v)
    } else {
        f64::from(v) + o
    }
}

/// 基準点を引いた f32 の点（3 つ）を、元の f64 の点に戻す
#[inline]
pub fn abs3(p: &[f32]) -> [f64; 3] {
    [abs64(p[0], 0), abs64(p[1], 1), abs64(p[2], 2)]
}

/// 画面の点 (横, 奥, 縦) を、画面の基準点（結果の `origin`）を引いて f32 にする。媒介変数の空間で作っている間
/// （[`Scope::param`]。集合の像の元の集合など）に、画面に描く点を作るとき
#[inline]
pub fn screen32(p: [f64; 3]) -> [f32; 3] {
    let o = SCREEN.with(|c| c.get());
    if o == [0.0; 3] {
        p.map(|v| v as f32)
    } else {
        [(p[0] - o[0]) as f32, (p[1] - o[1]) as f32, (p[2] - o[2]) as f32]
    }
}

/// 基準点を入れている間（落とすと前の基準点に戻す）
pub struct Scope {
    prev: [f64; 3],
    prev_screen: [f64; 3],
}

impl Scope {
    /// 画面の基準点を o にする（f32 の座標から引く基準点も o）
    pub fn enter(o: [f64; 3]) -> Self {
        let prev = ORIGIN.with(|c| c.replace(o));
        let prev_screen = SCREEN.with(|c| c.replace(o));
        Scope { prev, prev_screen }
    }

    /// 画面でない空間（媒介変数の空間など）で形を作る間: f32 の座標から引く基準点を 0 にする（画面の基準点はそのまま。
    /// 画面に描く点は [`screen32`] で作る）
    pub fn param() -> Self {
        let prev = ORIGIN.with(|c| c.replace([0.0; 3]));
        let prev_screen = SCREEN.with(|c| c.get());
        Scope { prev, prev_screen }
    }
}

impl Drop for Scope {
    fn drop(&mut self) {
        ORIGIN.with(|c| c.set(self.prev));
        SCREEN.with(|c| c.set(self.prev_screen));
    }
}

/// 確かめる用: 表示範囲によらず、基準点を `o` にする（None で戻す）。ふつうの表示範囲の図形を、基準点をずらして描き、
/// 引き忘れた所（基準点の分だけずれて描かれる）を探す
pub fn force(o: Option<[f64; 3]>) {
    FORCED.with(|f| f.set(o));
}

/// 基準点を [`force`] でずらしているか（そのときは GPU の描き方を切らない: 頂点の基準点によらないので、ずらさないときと同じ絵）
pub fn forced() -> bool {
    FORCED.with(|f| f.get().is_some())
}
