//! 連結成分の数と色分け（文書 11 `docs/plan-set-boundary.md` の PT2・D13）。
//!
//! 表示範囲を w × h の升に分け、升の中心の所属（[`SetScene::member`]）で、上下左右につながる升を 1 つの成分にする。
//! 集合から抜いた線（切れ目。`x ≠ 0` の `x = 0`）は升の中心に乗らないので、BD2 の線のうち切れ目の折れ線を横切る升のつながりを切る。
//! 穴の数は、升の中心を頂点・つながりを辺・4 つの升が全部つながった正方形を面にした図形のオイラー標数 χ から
//! 「成分 − χ」で求める（集合に囲まれた、集合でない所の数。切れ目の輪で囲まれた所も穴に数える）。
//! どれも升で数えた近似: 升より細い橋・すき間は数え間違える。

use super::SetScene;

/// これ以下の升でできた成分は「小さすぎて数えていない部分」（PT2 の 4）
pub const TINY: usize = 4;

/// 升で数えた連結成分
#[derive(Debug, Clone, Default)]
pub struct Components {
    /// 升ごとの成分の番号（w · h。行ごと、下の行（y の小さい側）から）。0 から数えた成分（重心が範囲の真ん中に近いものから。
    /// 色は初めの 8 個にだけ付くので、画面の真ん中の成分に色が付くように。距離が同じくらいなら、左下から行ごとに見て最初の升が先のもの）、
    /// −1 は集合の外、−2 は小さすぎて数えていない部分
    pub labels: Vec<i32>,
    pub w: usize,
    pub h: usize,
    /// 成分の数（小さすぎる部分は除く）
    pub count: usize,
    /// 穴の数（集合に囲まれた、集合でない所）
    pub holes: usize,
    /// 表示範囲の端に触れる成分の数（`count` のうち）
    pub cut_by_box: usize,
    /// 小さすぎて数えていない部分（升 [`TINY`] 個以下の成分）の数
    pub tiny: usize,
}

/// 範囲 `rect` = [x0, x1, y0, y1] を w × h の升に分けて、集合 `scene`（2D）の連結成分を数える。
/// `cracks` は切れ目の折れ線（(x, y, z) の並び。NaN の組で区切る。BD2 の `Outline2d::cracks`）
pub fn components_2d(scene: &SetScene, rect: [f64; 4], w: usize, h: usize, cracks: &[f32]) -> Components {
    let [x0, x1, y0, y1] = rect;
    if w == 0 || h == 0 || !(x1 > x0) || !(y1 > y0) {
        return Components { w, h, labels: vec![-1; w * h], ..Default::default() };
    }
    let (hx, hy) = ((x1 - x0) / w as f64, (y1 - y0) / h as f64);
    let cx = |i: usize| x0 + (i as f64 + 0.5) * hx;
    let cy = |j: usize| y0 + (j as f64 + 0.5) * hy;
    let mut cols = [Vec::with_capacity(w * h), Vec::with_capacity(w * h), vec![0.0; w * h]];
    for j in 0..h {
        let y = cy(j);
        for i in 0..w {
            cols[0].push(cx(i));
            cols[1].push(y);
        }
    }
    let inside = scene.member_cols(&cols);
    drop(cols);
    // 切れ目を横切るつながり: right[k] は升 k と右隣、up[k] は升 k と上隣
    let mut right = vec![false; w * h];
    let mut up = vec![false; w * h];
    mark_cracks(cracks, [x0, y0], [hx, hy], w, h, &mut right, &mut up);
    let joined_right = |k: usize| k % w + 1 < w && inside[k] && inside[k + 1] && !right[k];
    let joined_up = |k: usize| k / w + 1 < h && inside[k] && inside[k + w] && !up[k];

    // 塗りつぶしで成分に分ける（上下左右）
    let mut comp = vec![-1i32; w * h];
    let mut sizes: Vec<usize> = Vec::new();
    let mut touches: Vec<bool> = Vec::new();
    let mut sums: Vec<[f64; 2]> = Vec::new();
    let mut stack = Vec::new();
    for start in 0..w * h {
        if !inside[start] || comp[start] >= 0 {
            continue;
        }
        let id = sizes.len() as i32;
        comp[start] = id;
        stack.push(start);
        let (mut size, mut edge, mut sum) = (0usize, false, [0.0f64; 2]);
        while let Some(k) = stack.pop() {
            size += 1;
            let (i, j) = (k % w, k / w);
            sum[0] += i as f64;
            sum[1] += j as f64;
            edge |= i == 0 || j == 0 || i + 1 == w || j + 1 == h;
            let mut visit = |n: usize, stack: &mut Vec<usize>| {
                if comp[n] < 0 {
                    comp[n] = id;
                    stack.push(n);
                }
            };
            if joined_right(k) {
                visit(k + 1, &mut stack);
            }
            if i > 0 && joined_right(k - 1) {
                visit(k - 1, &mut stack);
            }
            if joined_up(k) {
                visit(k + w, &mut stack);
            }
            if j > 0 && joined_up(k - w) {
                visit(k - w, &mut stack);
            }
        }
        sizes.push(size);
        touches.push(edge);
        sums.push(sum);
    }
    // 番号を付け直す: 小さすぎる部分は −2、ほかは重心が真ん中に近い順に 0 から（距離は範囲の 1/32 ごとに丸め、同じなら見つけた順。
    // 左右対称に動く 2 つの円板で、升の誤差で色が入れ替わらないように）
    let mut renum = vec![-2i32; sizes.len()];
    let mut out = Components { w, h, ..Default::default() };
    let bucket = |c: usize| {
        let (gx, gy) = (sums[c][0] / sizes[c] as f64 + 0.5 - w as f64 / 2.0, sums[c][1] / sizes[c] as f64 + 0.5 - h as f64 / 2.0);
        ((gx / w as f64).hypot(gy / h as f64) * 32.0).floor() as i64
    };
    let mut order: Vec<usize> = (0..sizes.len()).filter(|&c| sizes[c] > TINY).collect();
    order.sort_by_key(|&c| (bucket(c), c));
    out.tiny = sizes.len() - order.len();
    for c in order {
        renum[c] = out.count as i32;
        out.count += 1;
        out.cut_by_box += usize::from(touches[c]);
    }
    out.labels = comp.iter().map(|&c| if c < 0 { -1 } else { renum[c as usize] }).collect();

    // オイラー標数 χ = 頂点 − 辺 + 面（升の中心・つながり・4 つがつながった正方形）。穴 = 成分（小さい部分も） − χ
    let mut chi: i64 = 0;
    for k in 0..w * h {
        if !inside[k] {
            continue;
        }
        chi += 1;
        let (r, u) = (joined_right(k), joined_up(k));
        chi -= i64::from(r) + i64::from(u);
        if r && u && joined_up(k + 1) && joined_right(k + w) {
            chi += 1;
        }
    }
    out.holes = (sizes.len() as i64 - chi).max(0) as usize;
    out
}

/// 切れ目の折れ線が横切る、升の中心どうしのつながりに印を付ける
fn mark_cracks(cracks: &[f32], lo: [f64; 2], step: [f64; 2], w: usize, h: usize, right: &mut [bool], up: &mut [bool]) {
    let pts: Vec<[f64; 2]> = cracks.chunks_exact(3).map(|c| [crate::origin::abs64(c[0], 0), crate::origin::abs64(c[1], 1)]).collect();
    let n = [w, h];
    for s in pts.windows(2) {
        let (a, b) = (s[0], s[1]);
        if !(a[0].is_finite() && a[1].is_finite() && b[0].is_finite() && b[1].is_finite()) {
            continue;
        }
        // axis = 1: 横の線 y = 中心の行 と交わる所で、左右の升のつながりを切る。axis = 0: 縦の線と交わる所で、上下のつながり
        for axis in [1usize, 0] {
            let other = 1 - axis;
            if a[axis] == b[axis] {
                continue;
            }
            let (lo_v, hi_v) = (a[axis].min(b[axis]), a[axis].max(b[axis]));
            // 中心の座標 lo + (m + ½) step が [lo_v, hi_v] に入る m
            let first = ((lo_v - lo[axis]) / step[axis] - 0.5).ceil().max(0.0);
            let last = ((hi_v - lo[axis]) / step[axis] - 0.5).floor().min(n[axis] as f64 - 1.0);
            if first > last {
                continue;
            }
            for m in first as usize..=last as usize {
                let c = lo[axis] + (m as f64 + 0.5) * step[axis];
                let t = (c - a[axis]) / (b[axis] - a[axis]);
                let v = a[other] + t * (b[other] - a[other]);
                // 交わる所の左（下）の升の番号
                let q = ((v - lo[other]) / step[other] - 0.5).floor();
                if q < 0.0 || q >= n[other] as f64 - 1.0 {
                    continue;
                }
                let q = q as usize;
                if axis == 1 {
                    right[m * w + q] = true;
                } else {
                    up[q * w + m] = true;
                }
            }
        }
    }
}
