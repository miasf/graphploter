//! 画素ごとの値の画像（文書 4 `docs/plan-visual-extras.md` の B0・2.2・2.4）。
//!
//! 吸引域（B5）・FTLE（B4）・LIC（B3）は、どれも「平面の点ごとに流れを追って、1〜2 つの数を出す」。
//! 計算エンジンは数の画像を返し、色・濃さ・範囲は画面のシェーダー（`web/src/lib/rasterMaterial.ts`）が決める
//! （色の設定を変えても計算し直さない）。

/// 画像の種類（2.2 の 3 種類）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RasterKind {
    /// 分類（吸引域）: チャンネル 1 は行き先の番号（0, 1, 2, …。−1 は無限へ、−2 は打ち切り）、チャンネル 2 は落ち着くまでの時間（0〜1）
    Class,
    /// 値（FTLE）: チャンネル 1 は前向き、チャンネル 2 は後ろ向き（求めなければ NaN）
    Value,
    /// 筋（LIC）: チャンネル 1 は濃さ（0〜1）、チャンネル 2 は ‖F‖
    Streak,
    /// 個数（文書 13 の MP0。重なりの回数）: チャンネル 1 は移ってくる点の個数 N、チャンネル 2 は向きを付けた数（写像度）
    Count,
    /// 類の値（文書 13 の QT0。同値類ごとの塗り分け）: 周期の形はチャンネル 1・2 が (cos 2πu, sin 2πu)、
    /// 値の形はチャンネル 1 が 0〜1 にした u、チャンネル 2 は NaN
    Quotient,
}

impl RasterKind {
    /// 画面に渡す番号（`raster_info` の 1 つ目。`rasterMaterial.ts` の `RasterKind` と同じ）
    pub fn code(self) -> u32 {
        match self {
            RasterKind::Class => 0,
            RasterKind::Value => 1,
            RasterKind::Streak => 2,
            RasterKind::Count => 3,
            RasterKind::Quotient => 4,
        }
    }
}

/// 画素ごとの数の画像
#[derive(Debug, Clone)]
pub struct Raster {
    pub kind: RasterKind,
    pub w: usize,
    pub h: usize,
    /// [x0, x1, y0, y1]。画素 (i, j) の中心は (x0 + (i + ½)(x1 − x0)/w, y0 + (j + ½)(y1 − y0)/h)
    pub rect: [f64; 4],
    /// 1 か 2
    pub channels: usize,
    /// 画素ごとに channels 個（行ごと、下の行（y0 の側）から）
    pub data: Vec<f32>,
    /// 分類なら番号ごとの説明（「(0, 0) へ」「周期的な動き」）
    pub labels: Vec<String>,
    /// 流した点のかたまり（文書 4 の B4。FTLE の見方を伝える絵）: コマ × 点 × 2（表示の座標。[`crate::ftle::BLOB_FRAMES`] コマ）。無ければ空
    pub blobs: Vec<f32>,
    /// 点ごとの市松の組（0・1。B9 の「一面に」）。空なら全部 1 色（かたまり）
    pub blob_class: Vec<u8>,
    /// 3 次元の流れの絵の断面（文書 10 の SL9）なら、断面の縦の座標（画面は位置を動かす間、断面の積み重ねから切って塗る）。2 次元の絵は None
    pub slice: Option<f64>,
}

impl Raster {
    /// 値が全部 NaN の画像
    pub fn new(kind: RasterKind, rect: [f64; 4], w: usize, h: usize, channels: usize) -> Raster {
        assert!((1..=2).contains(&channels));
        Raster { kind, w, h, rect, channels, data: vec![f32::NAN; w * h * channels], labels: Vec::new(), blobs: Vec::new(), blob_class: Vec::new(), slice: None }
    }

    /// 画素 (i, j) の中心の平面の座標
    pub fn center(&self, i: usize, j: usize) -> (f64, f64) {
        pixel_center(self.rect, self.w, self.h, i, j)
    }

    /// 全部の画素の中心を、x の列・y の列にして返す（`eval_batch` にそのまま渡す。並びは `data` と同じ）
    pub fn centers(&self) -> (Vec<f64>, Vec<f64>) {
        let n = self.w * self.h;
        let (mut xs, mut ys) = (Vec::with_capacity(n), Vec::with_capacity(n));
        for j in 0..self.h {
            for i in 0..self.w {
                let (x, y) = self.center(i, j);
                xs.push(x);
                ys.push(y);
            }
        }
        (xs, ys)
    }

    /// 画面に渡す形: [種類, w, h, x0, x1, y0, y1, channels]（3 次元の断面なら、後ろに断面の縦の座標）
    pub fn info(&self) -> Vec<f64> {
        let [x0, x1, y0, y1] = self.rect;
        let mut v = vec![self.kind.code() as f64, self.w as f64, self.h as f64, x0, x1, y0, y1, self.channels as f64];
        v.extend(self.slice);
        v
    }
}

/// 範囲 `rect` を `w` × `h` 画素に分けたときの、画素 (i, j) の中心の平面の座標。
/// 画像を横の帯に分けて計算するとき（B8）も、帯の中の画素はこの式（画像全体の番号）で座標を決める
/// （帯ごとの範囲から計算すると丸めが変わり、分けない答えとずれる）
pub fn pixel_center(rect: [f64; 4], w: usize, h: usize, i: usize, j: usize) -> (f64, f64) {
    let [x0, x1, y0, y1] = rect;
    (x0 + (i as f64 + 0.5) * (x1 - x0) / w as f64, y0 + (j as f64 + 0.5) * (y1 - y0) / h as f64)
}

/// 流れの絵の設定（`lib.rs` の `flow_style`。次の `plot` だけに効く）
#[derive(Debug, Clone, PartialEq)]
pub struct FlowStyle {
    /// 1 LIC、2 FTLE、3 吸引域
    pub kind: u32,
    /// FTLE・吸引域の時間 T
    pub time: f64,
    /// LIC のたどる歩数
    pub length: f64,
    /// 吸引域の行き先の点のリスト（式。空なら自動）
    pub targets: String,
    /// 画面の大きさ（CSS の画素。[`raster_size`] に渡す）
    pub px: (u32, u32),
}

/// 画像の画素の数の上限（長いほう）
pub const MAX_SIDE: usize = 512;

/// 表示範囲 `rect` と画面の大きさ `view_px`（CSS の画素）から、画像の画素の数を決める（2.3）。
/// 画面の画素の 1/2（動かしている間 `coarse` は 1/4）。長いほうを [`MAX_SIDE`] まで。
/// 画素が平面で正方形になるように、短いほうは表示範囲の縦横の比で決める（最低 1）
pub fn raster_size(rect: [f64; 4], view_px: (u32, u32), coarse: bool) -> (usize, usize) {
    let div = if coarse { 4.0 } else { 2.0 };
    let (vw, vh) = (view_px.0.max(1) as f64 / div, view_px.1.max(1) as f64 / div);
    // 縦の倍率（文書 25 の FV23a）を掛けた長さで比べる（画素が、伸ばした後の画面で正方形になるように）
    let (ww, wh) = ((rect[1] - rect[0]).abs(), (rect[3] - rect[2]).abs() * crate::aspect::get());
    // 画面の画素が平面で正方形でなくても（2D 表示は縦横の縮尺が違うことがある）、画像の画素は表示範囲の比で正方形にする。
    // 画面の画素の多いほうの向きに合わせて長さを決める
    let aspect = if ww > 0.0 && wh > 0.0 && ww.is_finite() && wh.is_finite() { ww / wh } else { vw / vh };
    let (mut w, mut h) = if vw / vh >= aspect { (vh * aspect, vh) } else { (vw, vw / aspect) };
    let long = w.max(h);
    if long > MAX_SIDE as f64 {
        w *= MAX_SIDE as f64 / long;
        h *= MAX_SIDE as f64 / long;
    }
    ((w.round() as usize).clamp(1, MAX_SIDE), (h.round() as usize).clamp(1, MAX_SIDE))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn centers() {
        let r = Raster::new(RasterKind::Value, [-2.0, 2.0, -1.0, 1.0], 4, 2, 2);
        let (xs, ys) = r.centers();
        let want = [(-1.5, -0.5), (-0.5, -0.5), (0.5, -0.5), (1.5, -0.5), (-1.5, 0.5), (-0.5, 0.5), (0.5, 0.5), (1.5, 0.5)];
        assert_eq!(xs.len(), 8);
        for (k, &(x, y)) in want.iter().enumerate() {
            assert_eq!((xs[k], ys[k]), (x, y));
        }
        assert_eq!(r.center(3, 1), (1.5, 0.5));
        assert_eq!(r.data.len(), 16);
        assert_eq!(r.info(), vec![1.0, 4.0, 2.0, -2.0, 2.0, -1.0, 1.0, 2.0]);
    }

    #[test]
    fn size() {
        // 画面 1200 × 800・表示範囲が同じ比: 画面の半分（600 × 400）で、長いほうを 512 まで
        let (w, h) = raster_size([-3.0, 3.0, -2.0, 2.0], (1200, 800), false);
        assert_eq!((w, h), (512, 341));
        // 動かしている間は 1/4
        assert_eq!(raster_size([-3.0, 3.0, -2.0, 2.0], (1200, 800), true), (300, 200));
        // 小さい画面
        assert_eq!(raster_size([0.0, 1.0, 0.0, 1.0], (400, 400), false), (200, 200));
        // 画面の比と表示範囲の比が違っても、平面で正方形の画素（表示範囲 2:1 → 画像も 2:1）で、画面の半分に収まる
        let (w, h) = raster_size([0.0, 2.0, 0.0, 1.0], (600, 600), false);
        assert_eq!((w, h), (300, 150));
        // 大きい画面・極端な比でも上限 512 を超えない、0 にならない
        for (rect, view) in [
            ([0.0, 1.0, 0.0, 1.0], (8000, 6000)),
            ([0.0, 1e6, 0.0, 1.0], (4000, 3000)),
            ([0.0, 1.0, 0.0, 1e6], (4000, 3000)),
            ([0.0, 0.0, 0.0, 1.0], (1000, 1000)),
            ([0.0, 1.0, 0.0, 1.0], (0, 0)),
        ] {
            for coarse in [false, true] {
                let (w, h) = raster_size(rect, view, coarse);
                assert!((1..=MAX_SIDE).contains(&w) && (1..=MAX_SIDE).contains(&h), "{rect:?} {view:?}: {w} × {h}");
            }
        }
    }
}
