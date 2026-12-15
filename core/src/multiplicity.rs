//! 個数の画像（文書 13 `docs/plan-relations.md` の MP0・2.5）。
//!
//! 平面の写像 $(u, v) \mapsto (x, y)$ で、平面の点ごとに「移ってくる点の個数」$N(x, y)$ を数える。
//! 写した三角形ごとに、画素の中心が中にあれば 1 を足す。面積の公式
//! $\iint \lvert J\rvert\,du\,dv = \iint N\,dA$ から、像の面積 $\iint [N \ge 1]\,dA$ と重なりを数えた面積 $\iint N\,dA$ の両方が
//! この 1 枚から出る（#129）。向き（写した三角形と元の三角形の符号つきの面積の符号の積）も足して、写像度 $\deg$ にする。
//! エンジンは数だけ返し、色は画面のシェーダー（`web/src/lib/rasterMaterial.ts` の種類 3）が決める。

use crate::raster::{Raster, RasterKind};

/// 数えた結果
#[derive(Debug, Clone)]
pub struct Counts {
    /// チャンネル 1 は N（0 も入れる）、チャンネル 2 は写像度（向きを付けた数）
    pub raster: Raster,
    /// N の最大
    pub max: u32,
    /// 像の面積 h² #{N ≥ 1}
    pub area_image: f64,
    /// 重なりを数えた面積 h² Σ N
    pub area_counted: f64,
    /// 向きを付けた面積 h² Σ deg
    pub area_signed: f64,
    /// N = 1, 2, 3, 4 以上の面積
    pub area_by_count: [f64; 4],
}

impl Counts {
    /// 重なり（N ≥ 2）の面積が像の面積の [`OVERLAP_SHARE`] を超えるか。つなぎ目（θ = 0 と 2π）で 1 画素ずつ二重になるのは重なりと言わない（6 章）
    pub fn overlapping(&self) -> bool {
        overlapping(self.area_image, self.area_by_count[0])
    }

    /// 画面に渡す並び（2.7）: [最大, 像の面積, 重なりを数えた面積, 向きを付けた面積, 1 重, 2 重, 3 重, 4 重以上, 重なりか（0・1）]
    pub fn flatten(&self) -> Vec<f64> {
        let mut v = vec![self.max as f64, self.area_image, self.area_counted, self.area_signed];
        v.extend(self.area_by_count);
        v.push(if self.overlapping() { 1.0 } else { 0.0 });
        v
    }
}

/// 重なりと言う、N ≥ 2 の面積の割合のしきい値（像の面積の 0.5 %）
pub const OVERLAP_SHARE: f64 = 0.005;

/// 像の面積 `image` と 1 重の面積 `single` から、重なりと言うか
pub fn overlapping(image: f64, single: f64) -> bool {
    image > 0.0 && (image - single) > OVERLAP_SHARE * image
}

/// 次の `plot` の個数の画像の頼み方（`lib.rs` の `multiplicity_style`）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Style {
    /// 0 数えない（数えられる行かだけ返す）、1 自動（重なりがあるときだけ画像を返す）、2 いつも
    pub mode: u32,
    /// 画面の大きさ（CSS の画素。[`crate::raster::raster_size`] に渡す）
    pub px: (u32, u32),
}

/// 辺の式。2 つの端を決まった順（x、次に y の小さいほう）に並べて計算するので、となりの三角形と共有する辺では、
/// 向きが逆でもちょうど −1 倍の値になる（丸めで両方が数えたり、両方が抜けたりしない）
#[derive(Clone, Copy)]
struct Edge {
    p: [f64; 2],
    d: [f64; 2],
    /// 三角形の向き（反時計回り）に回したときの辺の向きが、決まった順と逆なら −1
    sign: f64,
    /// 中心がちょうど辺の上のとき数えるか（左上の規則）
    owned: bool,
}

impl Edge {
    fn new(a: [f64; 2], b: [f64; 2]) -> Edge {
        // 三角形の向きの辺 a → b。「上の水平の辺か左の辺」: 反時計回り・y が上向きでは、b − a が下向き（dy < 0）か、
        // 水平で左向き（dy = 0, dx < 0）の辺。逆向きの辺はちょうど反対の判定になるので、共有する辺は片方だけが数える
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let owned = dy < 0.0 || (dy == 0.0 && dx < 0.0);
        let forward = (a[0], a[1]) < (b[0], b[1]);
        let (p, q) = if forward { (a, b) } else { (b, a) };
        Edge { p, d: [q[0] - p[0], q[1] - p[1]], sign: if forward { 1.0 } else { -1.0 }, owned }
    }

    /// 正なら中（反時計回りの三角形の左側）
    #[cfg(test)]
    fn eval(&self, x: f64, y: f64) -> f64 {
        self.sign * (self.d[0] * (y - self.p[1]) - self.d[1] * (x - self.p[0]))
    }

    /// 行（中心の y）ごとに決まる部分 d₀ (y − p₁)。[`Edge::inside_row`] はこれと x で、`eval` と同じ値を作る
    #[inline]
    fn row(&self, y: f64) -> f64 {
        self.d[0] * (y - self.p[1])
    }

    #[inline]
    fn inside_row(&self, row: f64, x: f64) -> bool {
        let e = self.sign * (row - self.d[1] * (x - self.p[0]));
        e > 0.0 || (e == 0.0 && self.owned)
    }
}

fn signed_area(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    0.5 * ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]))
}

/// 写した三角形から個数の画像を作る（2.5・2.7）。`points` は写した先の平面の点（2 個ずつ）、`src` は元の点（2 個ずつ。向きのため）、
/// `tris` は三角形の頂点の番号。範囲 `rect` = [x0, x1, y0, y1] を `w` × `h` 画素に分け、画素の中心で数える。
/// 写した先か元のどちらかの面積が 0 の三角形（潰れた三角形）は飛ばす（面積 0 なので、積分は数えても数えなくても同じ）。
/// 位置が有限でない頂点を持つ三角形も飛ばす
pub fn count_triangles(points: &[f64], src: &[f64], tris: &[u32], rect: [f64; 4], w: usize, h: usize) -> Counts {
    let (w, h) = (w.max(1), h.max(1));
    let (count, degree) = count_grid(points, src, tris, rect, w, h);
    let pix = (rect[1] - rect[0]) / w as f64 * ((rect[3] - rect[2]) / h as f64);
    let mut data = Vec::with_capacity(2 * w * h);
    let (mut max, mut n_image, mut sum, mut signed) = (0u32, 0usize, 0u64, 0i64);
    let mut by = [0usize; 4];
    for (&n, &d) in count.iter().zip(&degree) {
        data.extend([n as f32, d as f32]);
        max = max.max(n as u32);
        sum += n as u64;
        signed += d as i64;
        if n >= 1 {
            n_image += 1;
            by[(n as usize - 1).min(3)] += 1;
        }
    }
    // 画素の値は上で作ったので、NaN で埋めた画像は作らない（大きさ 0 で作って入れ替える）
    let raster = Raster { w, h, data, ..Raster::new(RasterKind::Count, rect, 0, 0, 2) };
    Counts {
        raster,
        max,
        area_image: n_image as f64 * pix,
        area_counted: sum as f64 * pix,
        area_signed: signed as f64 * pix,
        area_by_count: by.map(|c| c as f64 * pix),
    }
}

/// [`count_triangles`] の数えるところだけ: 画素ごとの N と写像度（行ごと、下の行から）。画像は作らない（積分の注記。`expand.rs`）
pub fn count_grid(points: &[f64], src: &[f64], tris: &[u32], rect: [f64; 4], w: usize, h: usize) -> (Vec<u16>, Vec<i16>) {
    let (w, h) = (w.max(1), h.max(1));
    let [x0, x1, y0, y1] = rect;
    let (dx, dy) = ((x1 - x0) / w as f64, (y1 - y0) / h as f64);
    let mut count = vec![0u16; w * h];
    let mut degree = vec![0i16; w * h];
    if !(dx > 0.0 && dy > 0.0 && dx.is_finite() && dy.is_finite()) {
        return (count, degree);
    }
    // 画素の中心の座標（どの三角形も同じ値を使う）
    let cx: Vec<f64> = (0..w).map(|i| crate::raster::pixel_center(rect, w, h, i, 0).0).collect();
    let cy: Vec<f64> = (0..h).map(|j| crate::raster::pixel_center(rect, w, h, 0, j).1).collect();
    let pt = |s: &[f64], k: u32| -> Option<[f64; 2]> {
        let k = k as usize;
        let p = [*s.get(2 * k)?, *s.get(2 * k + 1)?];
        (p[0].is_finite() && p[1].is_finite()).then_some(p)
    };
    // 中心が [lo, hi] に入る画素の番号の範囲
    let first = |lo: f64, o: f64, d: f64, n: usize| (((lo - o) / d - 0.5).ceil().max(0.0) as usize).min(n);
    let last = |hi: f64, o: f64, d: f64, n: usize| {
        let v = ((hi - o) / d - 0.5).floor();
        if v < 0.0 { None } else { Some((v as usize).min(n - 1)) }
    };
    // 写した先の頂点を画素の 1/1024 の格子に丸める。パラメータの端の点がわずかにずれた値（極座標の r = 2e−19 など）で、
    // 1 点に潰れるはずの頂点が細い三角形を作り、その点の画素を何重にも数えるのを防ぐ（同じ頂点は同じ値に丸まるので、共有辺はそのまま）
    const SNAP: f64 = 1024.0;
    let snap = |p: [f64; 2]| [(p[0] / dx * SNAP).round() * (dx / SNAP), (p[1] / dy * SNAP).round() * (dy / SNAP)];
    for t in tris.chunks_exact(3) {
        let (Some(a), Some(b), Some(c)) = (pt(points, t[0]), pt(points, t[1]), pt(points, t[2])) else { continue };
        let (mut a, mut b, c) = (snap(a), snap(b), snap(c));
        let (Some(sa), Some(sb), Some(sc)) = (pt(src, t[0]), pt(src, t[1]), pt(src, t[2])) else { continue };
        let area = signed_area(a, b, c);
        let area_src = signed_area(sa, sb, sc);
        if area == 0.0 || area_src == 0.0 || !area.is_finite() {
            continue;
        }
        // 裏返ったら −1
        let s: i16 = if (area > 0.0) == (area_src > 0.0) { 1 } else { -1 };
        if area < 0.0 {
            std::mem::swap(&mut a, &mut b);
        }
        let edges = [Edge::new(a, b), Edge::new(b, c), Edge::new(c, a)];
        // 外接の箱の画素（中心が箱の中にあるもの）
        let (lo_x, hi_x) = (a[0].min(b[0]).min(c[0]), a[0].max(b[0]).max(c[0]));
        let (lo_y, hi_y) = (a[1].min(b[1]).min(c[1]), a[1].max(b[1]).max(c[1]));
        let (i0, j0) = (first(lo_x, x0, dx, w), first(lo_y, y0, dy, h));
        let (Some(i1), Some(j1)) = (last(hi_x, x0, dx, w), last(hi_y, y0, dy, h)) else { continue };
        if i0 > i1 || j0 > j1 {
            continue;
        }
        for j in j0..=j1 {
            let rows = edges.map(|e| e.row(cy[j]));
            let base = j * w;
            // 三角形は凸なので、行の中で中に入った後に外へ出たら、その行は終わり
            let mut entered = false;
            for i in i0..=i1 {
                let x = cx[i];
                if (0..3).all(|k| edges[k].inside_row(rows[k], x)) {
                    entered = true;
                    count[base + i] = count[base + i].saturating_add(1);
                    degree[base + i] = degree[base + i].saturating_add(s);
                } else if entered {
                    break;
                }
            }
        }
    }
    (count, degree)
}

/// 画素の列（x ごと）か行（y ごと）のファイバーの点の数（文書 13 の RL8・2.7）。範囲 `rect` = [x0, x1, y0, y1] の列（`by_y` なら行）を
/// `n` 本に分け、中心の座標で、画面の中だけのファイバー（`wide` は使わない）を数える。画像は `n` × 1（`by_y` なら 1 × `n`）の `Count`:
/// チャンネル 1 は点の数（区間があれば −1 = 無限。数えられなければ NaN）、チャンネル 2 は確かさ（符号の変化で詰めた点・標本の点だけなら 1、
/// 触れる根を含めば 0）。定義域の外を塗らない・画面の外も探すのは、関係の行の入口（[`crate::relation::judge::fibres::count_relation`]）
pub fn count_fibres(ind: &crate::relation::judge::Indicator, rect: [f64; 4], n: usize, by_y: bool) -> Raster {
    use crate::relation::judge::{fibre, fibre_back, fibres::fibre_size};
    let across = if by_y { (rect[0], rect[1]) } else { (rect[2], rect[3]) };
    let sep = 1e-6 * ind.scale();
    fibre_raster(rect, n, by_y, |c| {
        let f = if by_y { fibre_back(ind, c, across, false) } else { fibre(ind, c, across, false) };
        fibre_size(&f, sep).unwrap_or((f64::NAN, false))
    })
}

/// 列（行）ごとの値 `cell(中心の座標)` = (数, 確か) から、[`count_fibres`] の形の画像を作る（列の順に 1 回ずつ呼ぶ）
pub fn fibre_raster(rect: [f64; 4], n: usize, by_y: bool, mut cell: impl FnMut(f64) -> (f64, bool)) -> Raster {
    let n = n.max(1);
    let (w, h) = if by_y { (1, n) } else { (n, 1) };
    let mut data = Vec::with_capacity(2 * n);
    for i in 0..n {
        let c = if by_y { crate::raster::pixel_center(rect, w, h, 0, i).1 } else { crate::raster::pixel_center(rect, w, h, i, 0).0 };
        let (k, sure) = cell(c);
        data.extend([k as f32, if sure { 1.0 } else { 0.0 }]);
    }
    Raster { w, h, data, ..Raster::new(RasterKind::Count, rect, 0, 0, 2) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edge_is_exact_negation() {
        let (a, b) = ([0.1, 0.7], [0.93, 0.2]);
        let (e, f) = (Edge::new(a, b), Edge::new(b, a));
        for (x, y) in [(0.3, 0.4), (0.5, 0.45), (0.0, 0.0)] {
            assert_eq!(e.eval(x, y), -f.eval(x, y));
            assert_eq!(e.inside_row(e.row(y), x), e.eval(x, y) > 0.0 || (e.eval(x, y) == 0.0 && e.owned));
        }
        assert_ne!(e.owned, f.owned);
    }

    #[test]
    fn flatten_layout() {
        let c = count_triangles(&[0.0, 0.0, 1.0, 0.0, 0.0, 1.0], &[0.0, 0.0, 1.0, 0.0, 0.0, 1.0], &[0, 1, 2], [0.0, 1.0, 0.0, 1.0], 4, 4);
        let v = c.flatten();
        assert_eq!(v.len(), 9);
        assert_eq!(v[0], 1.0);
        assert_eq!(v[8], 0.0);
    }
}
