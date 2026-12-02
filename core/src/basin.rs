//! 吸引域（文書 4 `docs/plan-visual-extras.md` の B5・D5）。
//!
//! 平面の画素ごとに、その中心から動き始めた解が $t_0 + T$ までにどこへ落ち着くかで番号を付ける。解は B1 の [`flow_batch`] でまとめて流す。
//!
//! 行き先の決め方:
//! - **点のリスト**があれば、どれかから $\varepsilon_2$（対角線の $10^{-2}$ 倍）ほど以内に入った所で止めて、その番号。
//!   $T$ までに入らなかった点は、最後の状態から $\varepsilon_2$ 以内の行き先があればその番号、無ければ「その他」。
//!   リストの点は引き寄せる点（安定な平衡点）のつもりで使う（鞍点を書くと、そばを通っただけの解もその番号になる）
//! - **自動**: 最後の状態を、距離 $\varepsilon_2$ 以内どうしでつないでまとめる（[`cluster`]）。つなぐのは、まわりに点が多い点（芯）どうしだけ。
//!   分かれ目の近くから出た点は、$T$ でもまだ鞍点からの線の上に並び、そこをつなぐと 2 つの行き先が 1 つになるため。
//!   周期的な動き（リミットサイクル）は、最後の状態が輪の上に密に並ぶので、つながって 1 つのまとまりになる。
//!   全部の画素を $T$ まで流すと遅いので、粗い格子で行き先（の点の群れ）を先に見つけ、画素はその群れの $\varepsilon_2$ 以内に入った所で止める（[`basin`]）
//!
//! 濃淡（チャンネル 2）は、平衡点の行き先なら、その近く（$\varepsilon_2$ ほど以内）に入るまでの時間を $T$ で割った値。周期的な動きは 0。
//!
//! 番号はまとまりの大きい順に 0〜7、残りは「その他」（$-3$）。無限へ（箱を出た・値が有限でない）は $-1$、打ち切りは $-2$、
//! 初めの点で右辺が定義されない画素は NaN（塗らない）。

use crate::flowmap::{flow_batch, FlowOptions, FlowSystem, Stop};
use crate::raster::{Raster, RasterKind};
use std::collections::HashMap;

/// 画像に番号を付ける行き先の数（8 色）
pub const MAX_CLASSES: usize = 8;
/// 画素の番号: 無限へ・打ち切り・その他
pub const ESCAPED: f32 = -1.0;
pub const TRUNCATED: f32 = -2.0;
pub const OTHER: f32 = -3.0;

/// 吸引域の設定
#[derive(Debug, Clone)]
pub struct BasinOptions {
    pub t0: f64,
    /// 流す時間 $T$（$t_0$ から $t_0 + T$ まで）
    pub time: f64,
    /// 状態の成分の絶対値がこれを超えたら「無限へ」（`ode_built` と同じ、表示範囲の 8 倍の箱）
    pub limit: f64,
    /// 画像の横が状態の 2 つ目の成分（縦が 1 つ目）なら真
    pub swap: bool,
    /// 行き先の点のリスト（状態の座標）。None なら自動
    pub targets: Option<Vec<[f64; 2]>>,
}

/// 1 つの行き先
#[derive(Debug, Clone, PartialEq)]
pub struct Destination {
    /// まとまりの重心（リストなら、その点。状態の座標）
    pub center: [f64; 2],
    /// この行き先の画素の数
    pub pixels: usize,
    /// 平衡点か（まとまりの広がりが $\varepsilon_2$ の 10 倍より小さい）。偽なら周期的な動きなど
    pub equilibrium: bool,
}

/// 吸引域の結果
#[derive(Debug, Clone)]
pub struct BasinResult {
    /// 分類の画像（チャンネル 1 は番号、2 は落ち着くまでの時間 / T）。`labels` は番号ごとの説明
    pub raster: Raster,
    /// 行き先（大きい順。画像の番号 k は `dests[k]`。9 つ目からは画像では「その他」）
    pub dests: Vec<Destination>,
    /// 画素ごとの行き先の番号（`dests` の番号。8 つで切らない。行き先の無い画素は −1）
    pub dest_of: Vec<i32>,
    /// 画素の数: 無限へ・打ち切り・その他（リストのどれにも行かなかった）・初めの点で右辺が定義されない
    pub escaped: usize,
    pub truncated: usize,
    pub other: usize,
    pub undefined: usize,
}

/// 自動のとき、行き先を先に見つける粗い格子の点の数の目安（[`basin`] の 1 段目）
pub const SCOUT_POINTS: usize = 4096;

/// 点の群れ（行き先の、最後の状態の点）の近くかを速く調べるための升目（1 辺 r/2）。
/// 流す点ごと・1 歩ごとに調べるので、ハッシュ表ではなく、群れを囲む範囲だけの配列にする（ほとんどの点は範囲の外で、すぐ答えが出る）。
/// 「近い」は、点の升とまわり 8 升のどれかに群れの点があること（距離にして r の 0.5〜1.4 倍。止める目安なので、おおまかでよい）
struct Cloud {
    cell: f64,
    pts: Vec<([f64; 2], usize)>,
    /// [x0, y0]（升の番号 0 の左下）・升の数・升ごとの行き先の番号（−1 は無し）
    origin: [f64; 2],
    nx: usize,
    ny: usize,
    grid: Vec<i32>,
}

impl Cloud {
    fn new(r: f64) -> Cloud {
        Cloud { cell: r / 2.0, pts: Vec::new(), origin: [0.0; 2], nx: 0, ny: 0, grid: Vec::new() }
    }
    fn add(&mut self, p: [f64; 2], id: usize) {
        if p[0].is_finite() && p[1].is_finite() {
            self.pts.push((p, id));
        }
    }
    /// 点を入れ終わったら、升目を作る（升の数が多すぎる散らばり方なら、粗くする）
    fn build(&mut self) {
        if self.pts.is_empty() {
            return;
        }
        let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        for (p, _) in &self.pts {
            for a in 0..2 {
                lo[a] = lo[a].min(p[a]);
                hi[a] = hi[a].max(p[a]);
            }
        }
        while ((hi[0] - lo[0]) / self.cell + 3.0) * ((hi[1] - lo[1]) / self.cell + 3.0) > 4e6 {
            self.cell *= 2.0;
        }
        self.origin = [lo[0] - self.cell, lo[1] - self.cell];
        self.nx = ((hi[0] - self.origin[0]) / self.cell) as usize + 2;
        self.ny = ((hi[1] - self.origin[1]) / self.cell) as usize + 2;
        self.grid = vec![-1; self.nx * self.ny];
        for &(p, id) in &self.pts {
            let (i, j) = (((p[0] - self.origin[0]) / self.cell) as usize, ((p[1] - self.origin[1]) / self.cell) as usize);
            let g = &mut self.grid[j * self.nx + i];
            if *g < 0 {
                *g = id as i32;
            }
        }
    }
    /// 近くの群れの行き先の番号（点の升を先に見て、次にまわり 8 升）
    fn near(&self, p: [f64; 2]) -> Option<usize> {
        if self.grid.is_empty() {
            return None;
        }
        let (fx, fy) = ((p[0] - self.origin[0]) / self.cell, (p[1] - self.origin[1]) / self.cell);
        // 範囲の外（NaN も）
        if !(fx >= 1.0 && fy >= 1.0 && fx < (self.nx - 1) as f64 && fy < (self.ny - 1) as f64) {
            return None;
        }
        let (i, j) = (fx as usize, fy as usize);
        let at = |i: usize, j: usize| self.grid[j * self.nx + i];
        if at(i, j) >= 0 {
            return Some(at(i, j) as usize);
        }
        for (di, dj) in [(0, 1), (2, 1), (1, 0), (1, 2), (0, 0), (2, 0), (0, 2), (2, 2)] {
            let g = at(i + di - 1, j + dj - 1);
            if g >= 0 {
                return Some(g as usize);
            }
        }
        None
    }
}

/// 平面 `rect`（[x0, x1, y0, y1]。画像の横・縦）を `w` × `h` 画素に分けて、吸引域を求める。
///
/// 自動のときは 2 段で求める（全部の画素を T まで流すと、輪に落ち着く式では画面の大きさで数十秒かかるため）:
/// 1. 粗い格子（[`SCOUT_POINTS`] 点ほど）を T まで流して、最後の状態をまとめ、行き先（の点の群れ）を見つける
/// 2. 全部の画素を流し、どれかの行き先の点の群れから $\varepsilon_2$ 以内に入った所で止めて、その番号にする。
///    T までに入らなかった画素は、最後の状態をまとめ直す（粗い格子で見逃した小さな行き先も、ここで見つかる）
pub fn basin(sys: &FlowSystem, rect: [f64; 4], w: usize, h: usize, opt: &BasinOptions) -> BasinResult {
    assert_eq!(sys.dims, 2);
    let mut raster = Raster::new(RasterKind::Class, rect, w, h, 2);
    let diag = (rect[1] - rect[0]).hypot(rect[3] - rect[2]);
    // eps は行き先の名前で 0 とみなす大きさ
    let (eps, eps2) = (1e-3 * diag, 1e-2 * diag);
    let n = w * h;
    let t1 = opt.t0 + opt.time;
    let fopt = FlowOptions::new(opt.t0, t1, opt.limit);
    let starts_of = |r: &Raster| -> Vec<Vec<f64>> {
        let (xs, ys) = r.centers();
        xs.iter().zip(&ys).map(|(&x, &y)| if opt.swap { vec![y, x] } else { vec![x, y] }).collect()
    };
    let starts = starts_of(&raster);

    // 行き先: 中心・平衡点か。自動なら、1 段目で見つけた点の群れ
    let mut dests: Vec<Destination> = Vec::new();
    let mut cloud = Cloud::new(eps2);
    if let Some(list) = &opt.targets {
        for (k, &c) in list.iter().enumerate() {
            dests.push(Destination { center: c, pixels: 0, equilibrium: true });
            cloud.add(c, k);
        }
    } else {
        // 1 段目: 粗い格子
        // 画素が少ない（操作中の粗い版）ときは、画素の 1/4 まで減らす（1 段目は止めずに T まで流すので、画素の数と同じだけ流すと
        // 2 段目より重くなる。操作中の 1 回の大半がこれだった）
        let scout_points = SCOUT_POINTS.min(n / 4).max(64);
        let f = ((n as f64 / scout_points as f64).sqrt().ceil() as usize).max(1);
        let scout = Raster::new(RasterKind::Class, rect, w.div_ceil(f), h.div_ceil(f), 1);
        let ends = flow_batch(sys, &starts_of(&scout), fopt, &mut |_, _, _, _| false);
        let finals: Vec<[f64; 2]> = ends.iter().filter(|e| e.stop == Stop::Reached).map(|e| [e.state[0], e.state[1]]).collect();
        let ids = cluster(&finals, eps2, (finals.len() / 2000).max(5));
        add_clusters(&finals, &ids, eps2, &mut dests, &mut cloud);
    }
    cloud.build();

    // 2 段目（リストなら、これだけ）: 画素を流し、行き先から近い所に入ったら止める。
    // 先に 1 つおきの画素（横・縦とも偶数）を求め、残りの画素は、まわりの求めた画素（2〜4 個）の行き先が全部同じ（無限へを含む）なら、
    // 流さずにその行き先を写す（吸引域の広い所は同じ色が続くので、境目の近くだけ流せばよい）
    let mut hit: Vec<Option<(usize, f64)>> = vec![None; n];
    let mut ends: Vec<Option<crate::flowmap::FlowEnd>> = vec![None; n];
    let run = |list: &[usize], ends: &mut Vec<Option<crate::flowmap::FlowEnd>>, hit: &mut Vec<Option<(usize, f64)>>| {
        let s: Vec<Vec<f64>> = list.iter().map(|&i| starts[i].clone()).collect();
        let got = flow_batch(sys, &s, fopt, &mut |r, y, t, _| match cloud.near([y[0], y[1]]) {
            Some(k) => {
                hit[list[r]] = Some((k, t));
                true
            }
            None => false,
        });
        for (&i, e) in list.iter().zip(got) {
            ends[i] = Some(e);
        }
    };
    let first: Vec<usize> = (0..n).filter(|&i| (i % w) % 2 == 0 && (i / w) % 2 == 0).collect();
    run(&first, &mut ends, &mut hit);
    // 求めた画素の、とりあえずの行き先（行き先の番号か −1（無限へ）。決まらないもの（T までに入らない・打ち切り・定義されない）は None）
    let fate = |i: usize, ends: &[Option<crate::flowmap::FlowEnd>], hit: &[Option<(usize, f64)>]| -> Option<i64> {
        let e = ends[i].as_ref()?;
        match e.stop {
            Stop::Asked => hit[i].map(|(k, _)| k as i64),
            Stop::Escaped => Some(-1),
            Stop::NotFinite if e.steps > 0 => Some(-1),
            _ => None,
        }
    };
    // 写す画素と、その元（まわりの求めた画素）
    let mut copied: Vec<(usize, Vec<usize>)> = Vec::new();
    let mut second: Vec<usize> = Vec::new();
    for i in (0..n).filter(|&i| ends[i].is_none()) {
        let (x, y) = ((i % w) as i64, (i / w) as i64);
        let (dx, dy): (&[i64], &[i64]) = match (x % 2, y % 2) {
            (1, 0) => (&[-1, 1], &[0]),
            (0, 1) => (&[0], &[-1, 1]),
            _ => (&[-1, 1], &[-1, 1]),
        };
        let mut nb = Vec::new();
        for &a in dx {
            for &b in dy {
                let (u, v) = (x + a, y + b);
                if u >= 0 && v >= 0 && (u as usize) < w && (v as usize) < h {
                    nb.push(v as usize * w + u as usize);
                }
            }
        }
        let f: Vec<Option<i64>> = nb.iter().map(|&j| fate(j, &ends, &hit)).collect();
        if nb.len() >= 2 && f[0].is_some() && f.iter().all(|g| *g == f[0]) {
            copied.push((i, nb));
        } else {
            second.push(i);
        }
    }
    run(&second, &mut ends, &mut hit);

    let (mut escaped, mut truncated, mut other, mut undefined) = (0, 0, 0, 0);
    let mut dest_of = vec![-1i32; n];
    // T までに入らなかった画素
    let mut left: Vec<usize> = Vec::new();
    for (i, e) in ends.iter().enumerate() {
        let Some(e) = e else { continue };
        match e.stop {
            Stop::Asked => dest_of[i] = hit[i].map_or(-1, |(k, _)| k as i32),
            Stop::Reached => left.push(i),
            Stop::Escaped => escaped += 1,
            Stop::NotFinite if e.steps == 0 => undefined += 1,
            Stop::NotFinite => escaped += 1,
            Stop::Stalled | Stop::StepLimit => truncated += 1,
        }
    }
    // 写した画素: 元の行き先（無限へなら −1 のまま）
    for (i, nb) in &copied {
        dest_of[*i] = dest_of[nb[0]];
        if dest_of[*i] < 0 {
            escaped += 1;
        }
    }
    let finals: Vec<[f64; 2]> = left.iter().map(|&i| ends[i].as_ref().map_or([f64::NAN; 2], |e| [e.state[0], e.state[1]])).collect();
    if let Some(list) = &opt.targets {
        // 最後の状態から eps2 以内の、いちばん近い行き先（無ければ、その他）
        for (r, &i) in left.iter().enumerate() {
            let p = finals[r];
            dest_of[i] = list
                .iter()
                .enumerate()
                .map(|(k, q)| (k, (q[0] - p[0]).hypot(q[1] - p[1])))
                .filter(|&(_, d)| d <= eps2)
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map_or(-1, |(k, _)| k as i32);
        }
    } else if !left.is_empty() {
        // まとめ直す: 最後の状態どうしで。新しいまとまりは行き先に足す。どこにもつながらない点は、中心のいちばん近い行き先
        let ids = cluster(&finals, eps2, (n / 2000).max(5));
        let before = dests.len();
        add_clusters(&finals, &ids, eps2, &mut dests, &mut Cloud::new(eps2));
        for (r, &i) in left.iter().enumerate() {
            dest_of[i] = if ids[r] >= 0 {
                (before + ids[r] as usize) as i32
            } else if let Some(k) = cloud.near(finals[r]) {
                k as i32
            } else {
                let p = finals[r];
                dests.iter().enumerate().min_by(|a, b| (a.1.center[0] - p[0]).hypot(a.1.center[1] - p[1]).total_cmp(&(b.1.center[0] - p[0]).hypot(b.1.center[1] - p[1]))).map_or(-1, |(k, _)| k as i32)
            };
        }
        // 1 段目と同じ行き先（中心が eps2 以内）なら、1 つにまとめる
        let mut same: Vec<usize> = (0..dests.len()).collect();
        for k in before..dests.len() {
            if let Some(j) = (0..before).find(|&j| (dests[j].center[0] - dests[k].center[0]).hypot(dests[j].center[1] - dests[k].center[1]) <= eps2) {
                same[k] = j;
            }
        }
        for d in dest_of.iter_mut().filter(|d| **d >= 0) {
            *d = same[*d as usize] as i32;
        }
    }
    for d in &mut dests {
        d.pixels = 0;
    }
    for &d in dest_of.iter().filter(|d| **d >= 0) {
        dests[d as usize].pixels += 1;
    }
    // 自動は大きい順に番号を付け直し、画素の無い行き先を落とす（リストは書いた順のまま）
    if opt.targets.is_none() {
        let mut order: Vec<usize> = (0..dests.len()).filter(|&k| dests[k].pixels > 0).collect();
        order.sort_by(|&a, &b| dests[b].pixels.cmp(&dests[a].pixels).then(a.cmp(&b)));
        let mut new_id = vec![-1i32; dests.len()];
        for (k, &o) in order.iter().enumerate() {
            new_id[o] = k as i32;
        }
        for d in dest_of.iter_mut().filter(|d| **d >= 0) {
            *d = new_id[*d as usize];
        }
        dests = order.iter().map(|&o| dests[o].clone()).collect();
    }

    // 画像: 番号と、行き先の近くに入るまでの時間 / T（周期的な動きは 0）
    for (i, e) in ends.iter().enumerate() {
        let Some(e) = e else { continue };
        let k = dest_of[i];
        let (class, time) = match e.stop {
            Stop::Escaped => (ESCAPED, 0.0),
            Stop::NotFinite if e.steps > 0 => (ESCAPED, 0.0),
            Stop::NotFinite => continue,
            Stop::Stalled | Stop::StepLimit => (TRUNCATED, 0.0),
            Stop::Reached | Stop::Asked if k < 0 || k as usize >= MAX_CLASSES => {
                other += 1;
                (OTHER, 0.0)
            }
            Stop::Reached | Stop::Asked if !dests[k as usize].equilibrium => (k as f32, 0.0),
            Stop::Asked => (k as f32, hit[i].map_or(1.0, |(_, t)| ((t - opt.t0) / opt.time).clamp(0.0, 1.0))),
            Stop::Reached => (k as f32, 1.0),
        };
        raster.data[2 * i] = class;
        raster.data[2 * i + 1] = time as f32;
    }
    // 写した画素: 番号は元と同じ、時間はまわりの平均
    for (i, nb) in &copied {
        let class = raster.data[2 * nb[0]];
        if class == OTHER {
            other += 1;
        }
        raster.data[2 * i] = class;
        raster.data[2 * i + 1] = nb.iter().map(|&j| raster.data[2 * j + 1]).sum::<f32>() / nb.len() as f32;
    }
    raster.labels = dests
        .iter()
        .take(MAX_CLASSES)
        .map(|d| if d.equilibrium { format!("{} の近く", point_text(d.center, opt.swap, eps)) } else { "周期的な動き".to_string() })
        .collect();
    BasinResult { raster, dests, dest_of, escaped, truncated, other, undefined }
}

/// まとめた点（`ids` は [`cluster`] の番号）を行き先にして `dests` の後ろに足し、点を `cloud` に入れる（番号は `dests` の番号）。
/// 平衡点か: まとまりの点の重心からの広がりが `eps2` の 10 倍より小さい
fn add_clusters(pts: &[[f64; 2]], ids: &[i32], eps2: f64, dests: &mut Vec<Destination>, cloud: &mut Cloud) {
    let base = dests.len();
    let count = ids.iter().filter(|&&c| c >= 0).map(|&c| c as usize + 1).max().unwrap_or(0);
    let mut sum = vec![[0.0f64; 2]; count];
    let mut num = vec![0usize; count];
    for (p, &c) in pts.iter().zip(ids) {
        if c >= 0 {
            sum[c as usize][0] += p[0];
            sum[c as usize][1] += p[1];
            num[c as usize] += 1;
        }
    }
    let centers: Vec<[f64; 2]> = sum.iter().zip(&num).map(|(s, &m)| [s[0] / m as f64, s[1] / m as f64]).collect();
    let mut spread = vec![0.0f64; count];
    for (p, &c) in pts.iter().zip(ids) {
        if c >= 0 {
            let q = centers[c as usize];
            spread[c as usize] = spread[c as usize].max((p[0] - q[0]).hypot(p[1] - q[1]));
            cloud.add(*p, base + c as usize);
        }
    }
    dests.extend((0..count).map(|k| Destination { center: centers[k], pixels: num[k], equilibrium: spread[k] < 10.0 * eps2 }));
}

/// 状態の点を、画面の (横, 縦) の順の文字にする（有効数字 3 桁。π の倍数は π で書く。絶対値が `tiny` より小さい値は 0）
pub fn point_text(p: [f64; 2], swap: bool, tiny: f64) -> String {
    let (a, b) = if swap { (p[1], p[0]) } else { (p[0], p[1]) };
    format!("({}, {})", num(a, tiny), num(b, tiny))
}

fn num(v: f64, tiny: f64) -> String {
    let v = if v.abs() < tiny.max(1e-9) { 0.0 } else { v };
    // π の整数倍（3 桁で合えば）
    let k = v / std::f64::consts::PI;
    if k.abs() >= 0.5 && (k - k.round()).abs() < 2e-3 && k.round() != 0.0 {
        let k = k.round() as i64;
        let s = match k {
            1 => "π".to_string(),
            -1 => "−π".to_string(),
            _ => format!("{k}π"),
        };
        return s.replace('-', "−");
    }
    let s = if v == 0.0 { "0".to_string() } else { crate::sig3(v) };
    s.replace('-', "−")
}

/// 点を、距離 `eps` 以内どうしでつないでまとめる。まわりの `eps` 以内に（自分を含めて）`min_pts` 個以上の点がある点（芯）どうしだけをつなぎ、
/// 芯でない点は `eps` 以内に芯があればそのまとまりに入れる。まとまりの番号は大きい順に 0, 1, …、どこにも入らない点（と有限でない点）は −1
pub fn cluster(pts: &[[f64; 2]], eps: f64, min_pts: usize) -> Vec<i32> {
    let n = pts.len();
    let mut out = vec![-1i32; n];
    if n == 0 || !(eps > 0.0) {
        return out;
    }
    // 升の 1 辺は eps/√2（同じ升の 2 点は eps 以内）。eps 以内の点は、となり 2 升まで（5 × 5）
    let cs = eps / std::f64::consts::SQRT_2;
    let key = |p: &[f64; 2]| ((p[0] / cs).floor() as i64, (p[1] / cs).floor() as i64);
    let mut cells: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    for (i, p) in pts.iter().enumerate() {
        if p[0].is_finite() && p[1].is_finite() {
            cells.entry(key(p)).or_default().push(i);
        }
    }
    let near = |i: usize, j: usize| (pts[i][0] - pts[j][0]).powi(2) + (pts[i][1] - pts[j][1]).powi(2) <= eps * eps;
    // 芯
    let mut core = vec![false; n];
    for (&(cx, cy), members) in &cells {
        if members.len() >= min_pts {
            for &i in members {
                core[i] = true;
            }
            continue;
        }
        for &i in members {
            let mut count = 0;
            'look: for dx in -2..=2 {
                for dy in -2..=2 {
                    if let Some(m) = cells.get(&(cx + dx, cy + dy)) {
                        for &j in m {
                            if near(i, j) {
                                count += 1;
                                if count >= min_pts {
                                    break 'look;
                                }
                            }
                        }
                    }
                }
            }
            core[i] = count >= min_pts;
        }
    }
    // 芯どうしをつなぐ（union-find）。同じ升の芯は全部つながる。となりの升は、eps 以内の組が 1 つあればつなぐ
    let mut parent: Vec<usize> = (0..n).collect();
    fn find(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    let cores: HashMap<(i64, i64), Vec<usize>> =
        cells.iter().map(|(k, m)| (*k, m.iter().copied().filter(|&i| core[i]).collect::<Vec<_>>())).filter(|(_, m): &(_, Vec<usize>)| !m.is_empty()).collect();
    let mut keys: Vec<(i64, i64)> = cores.keys().copied().collect();
    keys.sort();
    for &(cx, cy) in &keys {
        let m = &cores[&(cx, cy)];
        for &i in &m[1..] {
            let (a, b) = (find(&mut parent, m[0]), find(&mut parent, i));
            parent[a] = b;
        }
        for dx in -2..=2i64 {
            for dy in -2..=2i64 {
                // 組を 1 回だけ見る（辞書の順で後ろの升だけ）
                if (dx, dy) <= (0, 0) {
                    continue;
                }
                let Some(o) = cores.get(&(cx + dx, cy + dy)) else { continue };
                if find(&mut parent, m[0]) == find(&mut parent, o[0]) {
                    continue;
                }
                if m.iter().any(|&i| o.iter().any(|&j| near(i, j))) {
                    let (a, b) = (find(&mut parent, m[0]), find(&mut parent, o[0]));
                    parent[a] = b;
                }
            }
        }
    }
    // 番号: 根ごと。芯でない点は eps 以内の芯の根
    let mut root = vec![usize::MAX; n];
    for i in 0..n {
        if core[i] {
            root[i] = find(&mut parent, i);
        }
    }
    for (&(cx, cy), members) in &cells {
        for &i in members.iter().filter(|&&i| !core[i]) {
            'find: for dx in -2..=2 {
                for dy in -2..=2 {
                    if let Some(m) = cores.get(&(cx + dx, cy + dy)) {
                        if let Some(&j) = m.iter().find(|&&j| near(i, j)) {
                            root[i] = root[j];
                            break 'find;
                        }
                    }
                }
            }
        }
    }
    // 大きい順の番号（同じ大きさなら、最初の点の番号の小さい順。いつも同じ答えになるように）
    let mut size: HashMap<usize, (usize, usize)> = HashMap::new();
    for (i, &r) in root.iter().enumerate() {
        if r != usize::MAX {
            let e = size.entry(r).or_insert((0, i));
            e.0 += 1;
        }
    }
    let mut roots: Vec<(usize, usize, usize)> = size.iter().map(|(&r, &(c, first))| (r, c, first)).collect();
    roots.sort_by(|a, b| b.1.cmp(&a.1).then(a.2.cmp(&b.2)));
    let id: HashMap<usize, i32> = roots.iter().enumerate().map(|(k, r)| (r.0, k as i32)).collect();
    for (i, &r) in root.iter().enumerate() {
        if r != usize::MAX {
            out[i] = id[&r];
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cluster_two_blobs_and_a_ring() {
        let mut pts = Vec::new();
        // 原点のまわりの密な塊（30 点）、(5, 0) の塊（20 点）、半径 2 の輪（600 点。となりとの間隔 0.021）、ぽつんと 1 点
        for k in 0..30 {
            pts.push([0.001 * k as f64, 0.0]);
        }
        for k in 0..20 {
            pts.push([5.0, 0.001 * k as f64]);
        }
        for k in 0..600 {
            let a = k as f64 * std::f64::consts::TAU / 600.0;
            pts.push([10.0 + 2.0 * a.cos(), 2.0 * a.sin()]);
        }
        pts.push([-7.0, 3.0]);
        pts.push([f64::NAN, 0.0]);
        let ids = cluster(&pts, 0.1, 5);
        assert!(ids[..650].iter().all(|&c| c >= 0));
        assert!(ids[50..650].iter().all(|&c| c == 0), "輪は 1 つで、いちばん大きい");
        assert!(ids[..30].iter().all(|&c| c == 1));
        assert!(ids[30..50].iter().all(|&c| c == 2));
        assert_eq!(ids[650], -1);
        assert_eq!(ids[651], -1);
    }

    #[test]
    fn sparse_chain_does_not_join() {
        // 2 つの密な塊（各 50 点）を、間隔 0.08 のまばらな点（1 点ずつ。eps 以内のとなりは 2 つだけ）の鎖がつなぐ: 塊は別のまま
        let mut pts = Vec::new();
        for k in 0..50 {
            pts.push([0.0, 0.0005 * k as f64]);
            pts.push([4.0, 0.0005 * k as f64]);
        }
        let chain: Vec<[f64; 2]> = (1..50).map(|k| [0.08 * k as f64, 0.0]).collect();
        pts.extend(&chain);
        let ids = cluster(&pts, 0.1, 5);
        let (a, b) = (ids[0], ids[1]);
        assert!(a >= 0 && b >= 0 && a != b, "{a} {b}");
        assert!(ids[..100].iter().step_by(2).all(|&c| c == a) && ids[1..100].iter().step_by(2).all(|&c| c == b));
    }

    #[test]
    fn numbers() {
        assert_eq!(num(2.0 * std::f64::consts::PI, 0.0), "2π");
        assert_eq!(num(-std::f64::consts::PI, 0.0), "−π");
        assert_eq!(num(1e-10, 0.0), "0");
        assert_eq!(num(3e-4, 0.02), "0");
        assert_eq!(point_text([1.0, -2.5], true, 0.0), "(−2.5, 1)");
    }
}
