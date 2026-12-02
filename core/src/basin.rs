//! 吸引域（文書 4 `docs/plan-visual-extras.md` の B5・D5。速くしたのは B8）。
//!
//! 平面の画素ごとに、その中心から動き始めた解が $t_0 + T$ までにどこへ落ち着くかで番号を付ける。解は B1 の [`flow_batch_with`] でまとめて流す。
//!
//! 行き先の決め方:
//! - **点のリスト**があれば、どれかから $\varepsilon_2$（対角線の $10^{-2}$ 倍）ほど以内に入った所で止めて、その番号。
//!   $T$ までに入らなかった点は、最後の状態から $\varepsilon_2$ 以内の行き先があればその番号、無ければ「その他」。
//!   リストの点は引き寄せる点（安定な平衡点）のつもりで使う（鞍点を書くと、そばを通っただけの解もその番号になる）
//! - **自動**: 最後の状態を、距離 $\varepsilon_2$ 以内どうしでつないでまとめる（[`cluster`]）。つなぐのは、まわりに点が多い点（芯）どうしだけ。
//!   分かれ目の近くから出た点は、$T$ でもまだ鞍点からの線の上に並び、そこをつなぐと 2 つの行き先が 1 つになるため。
//!   周期的な動き（リミットサイクル）は、最後の状態が輪の上に密に並ぶので、つながって 1 つのまとまりになる。
//!   全部の画素を $T$ まで流すと遅いので、粗い格子で行き先（の点の群れ）を先に見つけ、画素はその群れの $\varepsilon_2$ 以内に入った所で止める
//!
//! 計算は 3 つに分かれる（B8。画像を横の帯に切って、いくつかの Worker で並べて計算するため）:
//! 1. [`basin_plan`]: 行き先（の点の群れ）を決める。自動なら粗い格子を $T$ まで流す 1 段目、リストならそのまま。
//!    結果の [`BasinPlan`] は数の配列にして（[`BasinPlan::encode`]）Worker の間で受け渡す。行き先の番号は計画のものなので、帯の間でそろう
//! 2. [`basin_rows`]: 画像の行の範囲だけを求める（画素ごとの [`PixelEnd`]）。粗い間隔の画素を先に流し、まわりの求めた画素の行き先が全部同じなら
//!    間の画素は流さずに写す（[`LEVELS`]）。写すかの判定は上下の行を見るので、帯の上下を [`BasinPlan::halo`] 行だけ重ねて求め、重ねた行は捨てる
//! 3. [`basin_finish`]: 全部の行をつないで、$T$ までに入らなかった画素をまとめ直し、番号を付けて画像にする
//!
//! [`basin`] はこの 3 つを順に呼ぶだけ。画素ごとの答えは、その画素の中心と計画だけで決まるので、帯に分けても分けなくても、全部の画素で同じ答えになる。
//!
//! 1 段目で、安定な平衡点の近くで早く止める（B8 の 4。[`Settle`]）: 右辺の大きさが小さくなった解は、その点からニュートン法
//! （ヤコビ行列は差分）で近くの平衡点 $p^*$ を探す。$p^*$ が $\varepsilon_2$ 以内で、$p^*$ のヤコビ行列の固有値の実部が両方負
//! （トレース < 0・行列式 > 0）なら、そこへ落ち着くとみなして止める。**鞍点（行列式 < 0）では止めない**。
//! 時間に依る式（右辺に $t$ を使う）では平衡点が決まらないので使わない。
//!
//! 濃淡（チャンネル 2）は、平衡点の行き先なら、その近く（$\varepsilon_2$ ほど以内）に入るまでの時間を $T$ で割った値。周期的な動きは 0。
//!
//! 番号はまとまりの大きい順に 0〜7、残りは「その他」（$-3$）。無限へ（箱を出た・値が有限でない）は $-1$、打ち切りは $-2$、
//! 初めの点で右辺が定義されない画素は NaN（塗らない）。

use crate::eval::Program;
use crate::flowmap::{flow_batch_with, FlowEnd, FlowOptions, FlowSystem, Stop};
use crate::raster::{pixel_center, Raster, RasterKind};
use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;

/// 画像に番号を付ける行き先の数（8 色）
pub const MAX_CLASSES: usize = 8;
/// 画素の番号: 無限へ・打ち切り・その他
pub const ESCAPED: f32 = -1.0;
pub const TRUNCATED: f32 = -2.0;
pub const OTHER: f32 = -3.0;

/// 吸引域の設定
#[derive(Debug, Clone, PartialEq)]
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

/// 自動のとき、行き先を先に見つける粗い格子の点の数の目安（[`basin_plan`] の 1 段目）
pub const SCOUT_POINTS: usize = 4096;

/// 画素を求める間隔（粗いほうから。どれも前の半分で、最後は 1）。最初の間隔の画素は全部流し、次の段からは、
/// まわりの求めた画素（前の段の間隔で並ぶ 2〜4 個）の行き先が全部同じなら、流さずに写す。
/// B5 は 2 段（1 つおき → 残り）だった。B8 の 5 で 3 段（4 → 2 → 1）にした: 1 点ずつ流した答えとの一致は振り子 400 × 240 で 99.996 %、
/// ダフィング（[−10, 10] × [−6, 6]・512 × 307）で 99.999 %（2 段とほぼ同じ）、流す画素は 4〜6 割に減る
pub const LEVELS: [usize; 3] = [4, 2, 1];

/// 調べて止めなかった点を、次に調べるまでの受け入れた歩の数（[`Settle`]）
const SETTLE_WAIT: u8 = 8;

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
    /// 点（と行き先の番号）の群れから作る。有限でない点は入れない
    fn from_points(r: f64, points: &[([f64; 2], usize)]) -> Cloud {
        let mut c = Cloud { cell: r / 2.0, pts: Vec::new(), origin: [0.0; 2], nx: 0, ny: 0, grid: Vec::new() };
        for &(p, id) in points {
            if p[0].is_finite() && p[1].is_finite() {
                c.pts.push((p, id));
            }
        }
        c.build();
        c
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

/// 吸引域の計画（1 段目の答え）。帯を計算する Worker に、数の配列（[`BasinPlan::encode`]）にして渡す
#[derive(Debug, Clone, PartialEq)]
pub struct BasinPlan {
    /// 画像の範囲 [x0, x1, y0, y1]（横・縦）と画素の数
    pub rect: [f64; 4],
    pub w: usize,
    pub h: usize,
    pub opt: BasinOptions,
    /// 行き先（番号は計画のもの。[`basin_finish`] で大きい順に付け直す）
    pub dests: Vec<Destination>,
    /// 行き先の点の群れ（状態の座標と、行き先の番号）。2 段目は、この近くに入った所で止める
    pub cloud: Vec<([f64; 2], usize)>,
    /// 画素を求める間隔（[`LEVELS`]）
    pub levels: Vec<usize>,
}

impl BasinPlan {
    fn eps2(&self) -> f64 {
        1e-2 * (self.rect[1] - self.rect[0]).hypot(self.rect[3] - self.rect[2])
    }

    /// 帯の上下に重ねて求める行の数（最初の段の画素は、後ろの段の間隔の和だけ外の行まで要る）
    pub fn halo(&self) -> usize {
        self.levels[1..].iter().sum()
    }

    /// 数の配列にする（[`BasinPlan::decode`] で戻る）
    pub fn encode(&self) -> Vec<f64> {
        let o = &self.opt;
        let mut v = vec![self.w as f64, self.h as f64];
        v.extend(self.rect);
        v.extend([o.t0, o.time, o.limit, o.swap as u8 as f64, self.levels.len() as f64]);
        v.extend(self.levels.iter().map(|&s| s as f64));
        match &o.targets {
            None => v.push(-1.0),
            Some(t) => {
                v.push(t.len() as f64);
                for p in t {
                    v.extend(p);
                }
            }
        }
        v.push(self.dests.len() as f64);
        for d in &self.dests {
            v.extend([d.center[0], d.center[1], d.equilibrium as u8 as f64, d.pixels as f64]);
        }
        v.push(self.cloud.len() as f64);
        for (p, k) in &self.cloud {
            v.extend([p[0], p[1], *k as f64]);
        }
        v
    }

    /// [`BasinPlan::encode`] の配列から戻す。形が合わなければ None
    pub fn decode(v: &[f64]) -> Option<BasinPlan> {
        let mut at = 0;
        let mut next = || -> Option<f64> {
            let x = *v.get(at)?;
            at += 1;
            Some(x)
        };
        let count = |x: f64| (x >= 0.0 && x.fract() == 0.0 && x < 1e9).then_some(x as usize);
        let (w, h) = (count(next()?)?, count(next()?)?);
        let rect = [next()?, next()?, next()?, next()?];
        let (t0, time, limit, swap) = (next()?, next()?, next()?, next()? != 0.0);
        let nl = count(next()?)?;
        let levels = (0..nl).map(|_| next().and_then(count)).collect::<Option<Vec<usize>>>()?;
        if !valid_levels(&levels) || w == 0 || h == 0 {
            return None;
        }
        let nt = next()?;
        let targets = if nt < 0.0 {
            None
        } else {
            Some((0..count(nt)?).map(|_| Some([next()?, next()?])).collect::<Option<Vec<[f64; 2]>>>()?)
        };
        let nd = count(next()?)?;
        let dests = (0..nd)
            .map(|_| {
                let (x, y, eq, px) = (next()?, next()?, next()?, next()?);
                Some(Destination { center: [x, y], equilibrium: eq != 0.0, pixels: count(px)? })
            })
            .collect::<Option<Vec<_>>>()?;
        let nc = count(next()?)?;
        let cloud = (0..nc)
            .map(|_| {
                let (x, y, k) = (next()?, next()?, count(next()?)?);
                (k < nd).then_some(([x, y], k))
            })
            .collect::<Option<Vec<_>>>()?;
        if at != v.len() {
            return None;
        }
        Some(BasinPlan { rect, w, h, opt: BasinOptions { t0, time, limit, swap, targets }, dests, cloud, levels })
    }

    /// 画素 (i, j) の中心を初めの状態にしたもの
    fn start(&self, i: usize, j: usize) -> Vec<f64> {
        let (x, y) = pixel_center(self.rect, self.w, self.h, i, j);
        if self.opt.swap {
            vec![y, x]
        } else {
            vec![x, y]
        }
    }
}

/// 間隔の並びが使えるか: 1 つ以上で、どれも前の半分、最後は 1
fn valid_levels(levels: &[usize]) -> bool {
    !levels.is_empty() && levels[levels.len() - 1] == 1 && levels.windows(2).all(|p| p[0] == 2 * p[1])
}

/// 1 つの画素の答え（[`basin_rows`] が返し、[`basin_finish`] がつなぐ）
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PixelEnd {
    /// 流さずに、まわりの画素の行き先を写した（どの画素から写すかは、画素の位置と [`BasinPlan::levels`] で決まる）
    Copied,
    /// 計画の行き先 k の近くに入って止めた（その時刻）
    Hit(usize, f64),
    /// T までにどの行き先の近くにも入らなかった（最後の状態）
    Left([f64; 2]),
    /// 箱を出た・途中で値が有限でなくなった（無限へ）
    Escaped,
    /// 初めの点で右辺が定義されない
    Undefined,
    /// 打ち切り（歩数の上限・刻みが小さくなりすぎた）
    Truncated,
}

impl PixelEnd {
    /// 数の配列にしたときの、1 画素の数の個数
    pub const WIDTH: usize = 4;

    pub fn encode(&self, out: &mut Vec<f64>) {
        out.extend(match *self {
            PixelEnd::Copied => [0.0, 0.0, 0.0, 0.0],
            PixelEnd::Hit(k, t) => [1.0, k as f64, t, 0.0],
            PixelEnd::Left(s) => [2.0, s[0], s[1], 0.0],
            PixelEnd::Escaped => [4.0, 0.0, 0.0, 0.0],
            PixelEnd::Undefined => [5.0, 0.0, 0.0, 0.0],
            PixelEnd::Truncated => [6.0, 0.0, 0.0, 0.0],
        });
    }

    pub fn decode(v: &[f64]) -> Option<PixelEnd> {
        Some(match (v[0], v[1], v[2], v[3]) {
            (c, _, _, _) if c == 0.0 => PixelEnd::Copied,
            (c, k, t, _) if c == 1.0 && k >= 0.0 && k.fract() == 0.0 => PixelEnd::Hit(k as usize, t),
            (c, x, y, _) if c == 2.0 => PixelEnd::Left([x, y]),
            (c, _, _, _) if c == 4.0 => PixelEnd::Escaped,
            (c, _, _, _) if c == 5.0 => PixelEnd::Undefined,
            (c, _, _, _) if c == 6.0 => PixelEnd::Truncated,
            _ => return None,
        })
    }

    /// とりあえずの行き先（写すかの判定に使う）: 計画の行き先の番号か −1（無限へ）。決まらない（T までに入らない・打ち切り・定義されない）なら None
    fn fate(&self) -> Option<i64> {
        match self {
            PixelEnd::Hit(k, _) => Some(*k as i64),
            PixelEnd::Escaped => Some(-1),
            _ => None,
        }
    }
}

/// 時間に依らない（右辺が t を使わない）2 成分の式か。平衡点を探せるのはこのときだけ
/// （変数は状態の 2 つと t。式が使う所までの先頭の変数を持つので、t を持っていても使っていなければよい）
fn autonomous(sys: &FlowSystem) -> bool {
    sys.dims == 2 && sys.rhs.len() == 2 && sys.rhs.iter().all(|p| p.vars().len() <= 3 && (p.vars().len() <= 2 || !p.uses_var_index(2)))
}

/// 右辺を点の列でまとめて計算する（時間に依らない式だけ。t の列は使われないので 0）
fn rhs_batch(rhs: &[Program], xs: &[f64], ys: &[f64]) -> (Vec<f64>, Vec<f64>) {
    let ts = vec![0.0; xs.len()];
    let cols: [&[f64]; 3] = [xs, ys, &ts];
    let (mut a, mut b) = (vec![0.0; xs.len()], vec![0.0; xs.len()]);
    rhs[0].eval_batch_real(&cols[..rhs[0].vars().len()], &mut a);
    rhs[1].eval_batch_real(&cols[..rhs[1].vars().len()], &mut b);
    (a, b)
}

/// 点の列でのヤコビ行列 [∂f₀/∂x, ∂f₀/∂y, ∂f₁/∂x, ∂f₁/∂y]（前進差分。`f0`・`f1` はその点での右辺）
fn jacobians(rhs: &[Program], xs: &[f64], ys: &[f64], f0: &[f64], f1: &[f64], scale: f64) -> Vec<[f64; 4]> {
    let dx: Vec<f64> = xs.iter().map(|v| 1e-7 * v.abs().max(scale)).collect();
    let dy: Vec<f64> = ys.iter().map(|v| 1e-7 * v.abs().max(scale)).collect();
    let xp: Vec<f64> = xs.iter().zip(&dx).map(|(v, d)| v + d).collect();
    let yp: Vec<f64> = ys.iter().zip(&dy).map(|(v, d)| v + d).collect();
    let (a0, a1) = rhs_batch(rhs, &xp, ys);
    let (b0, b1) = rhs_batch(rhs, xs, &yp);
    (0..xs.len()).map(|r| [(a0[r] - f0[r]) / dx[r], (b0[r] - f0[r]) / dy[r], (a1[r] - f1[r]) / dx[r], (b1[r] - f1[r]) / dy[r]]).collect()
}

/// 固有値の実部が両方負（トレース < 0・行列式 > 0）。鞍点（行列式 < 0）・渦の中心（トレース 0）は偽
fn stable(j: &[f64; 4]) -> bool {
    let (tr, det) = (j[0] + j[3], j[0] * j[3] - j[1] * j[2]);
    tr < 0.0 && det > 0.0
}

/// ニュートン法の 1 歩 −J⁻¹f（行列式が 0・有限でなければ None）
fn newton_step(j: &[f64; 4], f: [f64; 2]) -> Option<[f64; 2]> {
    let det = j[0] * j[3] - j[1] * j[2];
    let d = [-(j[3] * f[0] - j[1] * f[1]) / det, -(-j[2] * f[0] + j[0] * f[1]) / det];
    (d[0].is_finite() && d[1].is_finite()).then_some(d)
}

/// 安定な平衡点の近くで早く止める判定（B8 の 4。1 段目で使う）。流す点ごとに、右辺の大きさが ε₂（時間 1 あたり）より小さくなったら
/// 調べる列に入れ、歩の間（[`flow_batch_with`] の `between`）にまとめて調べる（1 点ずつ式を計算すると呼び出しの手間が大きいので、列でまとめて）:
/// その点からニュートン法を回して 6 回までに収まり、収まった点 p* がもとの点から ε₂ 以内・箱の中で、p* のヤコビ行列の固有値の実部が
/// 両方負なら、次に受け入れた歩で止める（p* の近くへ落ち着く）。鞍点の近くでは行列式が負なので止めない。平衡点の無い所
/// （ゆっくり動くだけの所）ではニュートン法が収まらないので止めない。止めなかった点は [`SETTLE_WAIT`] 歩の後にまた調べる。
/// 判定はその点の状態だけで決まるので、ほかの点によらない
struct Settle<'a> {
    rhs: &'a [Program],
    eps2: f64,
    limit: f64,
    /// 点ごとの、次に調べるまでの歩数
    wait: Vec<u8>,
    /// 調べる点（番号・状態・右辺）
    queue: Vec<(usize, [f64; 2], [f64; 2])>,
    /// 点ごとの判定: 落ち着く先の平衡点
    found: Vec<Option<[f64; 2]>>,
}

impl<'a> Settle<'a> {
    /// 時間に依る式なら None（平衡点が決まらない）
    fn new(sys: &FlowSystem<'a>, points: usize, eps2: f64, limit: f64) -> Option<Settle<'a>> {
        autonomous(sys).then(|| Settle { rhs: sys.rhs, eps2, limit, wait: vec![0; points], queue: Vec::new(), found: vec![None; points] })
    }

    /// 受け入れた歩ごとに呼ぶ。止めるなら、落ち着く先の平衡点
    fn on_step(&mut self, i: usize, y: &[f64], f: &[f64]) -> Option<[f64; 2]> {
        if let Some(p) = self.found[i] {
            return Some(p);
        }
        if f[0].hypot(f[1]) < self.eps2 {
            if self.wait[i] == 0 {
                self.queue.push((i, [y[0], y[1]], [f[0], f[1]]));
                self.wait[i] = SETTLE_WAIT;
            } else {
                self.wait[i] -= 1;
            }
        }
        None
    }

    /// 歩の間に、たまった点をまとめて調べる: その点から（まとめて）ニュートン法を回し、6 回までに収まって、
    /// 収まった点 p* が ε₂ 以内・箱の中で、p* のヤコビ行列の固有値の実部が両方負なら、次に受け入れた歩で止める
    fn check(&mut self) {
        if self.queue.is_empty() {
            return;
        }
        let q = std::mem::take(&mut self.queue);
        // live: まだ回している点（q の番号）と、今の点・その右辺
        let mut live: Vec<usize> = (0..q.len()).collect();
        let mut px: Vec<f64> = q.iter().map(|e| e.1[0]).collect();
        let mut py: Vec<f64> = q.iter().map(|e| e.1[1]).collect();
        let mut f0: Vec<f64> = q.iter().map(|e| e.2[0]).collect();
        let mut f1: Vec<f64> = q.iter().map(|e| e.2[1]).collect();
        for _ in 0..6 {
            let jac = jacobians(self.rhs, &px, &py, &f0, &f1, self.eps2);
            let mut keep = Vec::with_capacity(live.len());
            for (r, j) in jac.iter().enumerate() {
                let Some(d) = newton_step(j, [f0[r], f1[r]]) else { continue };
                let (x, y) = (px[r] + d[0], py[r] + d[1]);
                let start = q[live[r]].1;
                if !((x - start[0]).hypot(y - start[1]) <= self.eps2 && x.abs() < self.limit && y.abs() < self.limit) {
                    continue;
                }
                if d[0].hypot(d[1]) <= 1e-9 * self.eps2 {
                    // 収まった: 鞍点（固有値の実部の符号が違う）・不安定な点では止めない
                    if stable(j) {
                        self.found[q[live[r]].0] = Some([x, y]);
                    }
                    continue;
                }
                keep.push((r, x, y));
            }
            if keep.is_empty() {
                return;
            }
            live = keep.iter().map(|&(r, _, _)| live[r]).collect();
            px = keep.iter().map(|&(_, x, _)| x).collect();
            py = keep.iter().map(|&(_, _, y)| y).collect();
            (f0, f1) = rhs_batch(self.rhs, &px, &py);
        }
    }
}

/// 画素 `list`（番号は画像全体の i + j·w）を流し、行き先の点の群れの近くに入った所で止める。結果は `list` と同じ順。
/// 安定な平衡点の近くで止める判定（[`Settle`]）は、ここでは使わない: 1 段目で止めた点も群れに入るので、群れの近くに入るほうが先に来る
/// （測ると、使うと判定の分だけ 1 割ほど遅くなり、止まる時刻は変わらなかった）
fn run_pixels(sys: &FlowSystem, plan: &BasinPlan, cloud: &Cloud, list: &[usize]) -> Vec<PixelEnd> {
    if list.is_empty() {
        return Vec::new();
    }
    let w = plan.w;
    let opt = &plan.opt;
    let starts: Vec<Vec<f64>> = list.iter().map(|&p| plan.start(p % w, p / w)).collect();
    let fopt = FlowOptions::new(opt.t0, opt.t0 + opt.time, opt.limit);
    let mut hit: Vec<Option<(usize, f64)>> = vec![None; list.len()];
    let ends = flow_batch_with(
        sys,
        &starts,
        fopt,
        &mut |r, y, t, _| match cloud.near([y[0], y[1]]) {
            Some(k) => {
                hit[r] = Some((k, t));
                true
            }
            None => false,
        },
        &mut || {},
    );
    ends.iter()
        .enumerate()
        .map(|(r, e)| match e.stop {
            Stop::Asked => hit[r].map_or(PixelEnd::Truncated, |(k, t)| PixelEnd::Hit(k, t)),
            Stop::Reached => PixelEnd::Left([e.state[0], e.state[1]]),
            Stop::Escaped => PixelEnd::Escaped,
            Stop::NotFinite if e.steps > 0 => PixelEnd::Escaped,
            Stop::NotFinite => PixelEnd::Undefined,
            Stop::Stalled | Stop::StepLimit => PixelEnd::Truncated,
        })
        .collect()
}

/// 段 `s`（間隔）の画素 (i, j) の、写す元の画素（前の段の間隔で並ぶ 2〜4 個。画像の外は除く）。B5 と同じ並び
fn sources(i: usize, j: usize, s: usize, w: usize, h: usize) -> Vec<(usize, usize)> {
    let s = s as i64;
    let (x, y) = (i as i64, j as i64);
    let (dx, dy): (&[i64], &[i64]) = match ((x / s) % 2, (y / s) % 2) {
        (1, 0) => (&[-1, 1], &[0]),
        (0, 1) => (&[0], &[-1, 1]),
        _ => (&[-1, 1], &[-1, 1]),
    };
    let mut nb = Vec::with_capacity(4);
    for &a in dx {
        for &b in dy {
            let (u, v) = (x + a * s, y + b * s);
            if u >= 0 && v >= 0 && (u as usize) < w && (v as usize) < h {
                nb.push((u as usize, v as usize));
            }
        }
    }
    nb
}

/// 画素 (i, j) が段 l（`levels[l]` の間隔）の画素か
fn in_level(levels: &[usize], l: usize, i: usize, j: usize) -> bool {
    let s = levels[l];
    i % s == 0 && j % s == 0 && (l == 0 || !(i % levels[l - 1] == 0 && j % levels[l - 1] == 0))
}

/// 行き先の計画を作る（自動なら 1 段目: 粗い格子を T まで流してまとめる。安定な平衡点の近くで早く止める）
pub fn basin_plan(sys: &FlowSystem, rect: [f64; 4], w: usize, h: usize, opt: &BasinOptions) -> BasinPlan {
    basin_plan_with(sys, rect, w, h, opt, LEVELS.to_vec(), true)
}

/// [`basin_plan`] の、画素を求める間隔と、1 段目で安定な平衡点の近くで早く止めるか（[`Settle`]）を選べる形（テストで比べるため）
pub fn basin_plan_with(sys: &FlowSystem, rect: [f64; 4], w: usize, h: usize, opt: &BasinOptions, levels: Vec<usize>, settle: bool) -> BasinPlan {
    assert_eq!(sys.dims, 2);
    assert!(valid_levels(&levels), "{levels:?}");
    let eps2 = 1e-2 * (rect[1] - rect[0]).hypot(rect[3] - rect[2]);
    let n = w * h;
    let mut dests: Vec<Destination> = Vec::new();
    let mut cloud: Vec<([f64; 2], usize)> = Vec::new();
    if let Some(list) = &opt.targets {
        for (k, &c) in list.iter().enumerate() {
            dests.push(Destination { center: c, pixels: 0, equilibrium: true });
            cloud.push((c, k));
        }
    } else {
        // 1 段目: 粗い格子。画素が少ない（操作中の粗い版）ときは、画素の 1/4 まで減らす（1 段目は T まで流すので、
        // 画素の数と同じだけ流すと 2 段目より重くなる）
        let scout_points = SCOUT_POINTS.min(n / 4).max(64);
        let f = ((n as f64 / scout_points as f64).sqrt().ceil() as usize).max(1);
        let (sw, sh) = (w.div_ceil(f), h.div_ceil(f));
        let starts: Vec<Vec<f64>> = (0..sh)
            .flat_map(|j| (0..sw).map(move |i| (i, j)))
            .map(|(i, j)| {
                let (x, y) = pixel_center(rect, sw, sh, i, j);
                if opt.swap {
                    vec![y, x]
                } else {
                    vec![x, y]
                }
            })
            .collect();
        let fopt = FlowOptions::new(opt.t0, opt.t0 + opt.time, opt.limit);
        let ends = if settle { flow_until_settled(sys, &starts, fopt, eps2) } else { flow_batch_with(sys, &starts, fopt, &mut |_, _, _, _| false, &mut || {}).into_iter().map(|e| (e, None)).collect() };
        // T に着いた点と、安定な平衡点の近くで止めた点の、最後の状態。止めた点は、行き先の中心には落ち着く先の平衡点 p* を使う
        // （止めた所は p* から ε₂ ほど離れているので、重心がずれて「(2π, 0)」が「(6.32, 0)」になる）。
        // 群れには止めた所を入れる（2 段目は、その近くに入った所で止まる）
        let mut finals: Vec<[f64; 2]> = Vec::new();
        let mut centers: Vec<[f64; 2]> = Vec::new();
        for (e, p_star) in &ends {
            let p = [e.state[0], e.state[1]];
            match e.stop {
                Stop::Reached | Stop::Asked => {
                    finals.push(p);
                    centers.push(p_star.unwrap_or(p));
                }
                _ => {}
            }
        }
        let ids = cluster(&finals, eps2, (finals.len() / 2000).max(5));
        add_clusters(&finals, &centers, &ids, eps2, &mut dests, &mut cloud);
    }
    BasinPlan { rect, w, h, opt: opt.clone(), dests, cloud, levels }
}

/// 点 `starts` を流し、安定な平衡点の近くに落ち着いた点は早く止める（1 段目。B8 の 4。[`Settle`]。`eps2` は ε₂）。
/// 点ごとの結果（止めた点は [`Stop::Asked`]）と、止めたなら落ち着く先の平衡点。時間に依る式では止めない
pub fn flow_until_settled(sys: &FlowSystem, starts: &[Vec<f64>], opt: FlowOptions, eps2: f64) -> Vec<(FlowEnd, Option<[f64; 2]>)> {
    let st = Settle::new(sys, starts.len(), eps2, opt.limit).map(RefCell::new);
    let ends = flow_batch_with(
        sys,
        starts,
        opt,
        &mut |r, y, _, f| st.as_ref().is_some_and(|s| s.borrow_mut().on_step(r, y, f).is_some()),
        &mut || {
            if let Some(s) = &st {
                s.borrow_mut().check();
            }
        },
    );
    let found = st.map(|s| s.into_inner().found);
    ends.into_iter().enumerate().map(|(r, e)| {
        let p = if e.stop == Stop::Asked { found.as_ref().and_then(|f| f[r]) } else { None };
        (e, p)
    }).collect()
}

/// スライダーを動かしている間（B8 の 3）: 前の計画 `prev` の行き先を、今の式の平衡点へニュートン法で直して使い回す
/// （1 段目を飛ばす）。行き先の点の群れは、行き先が動いた分だけずらす。
/// 使えるのは、表示範囲・T・初期時刻が同じで、行き先が全部平衡点の自動の計画のとき。どれかの行き先が直せない
/// （平衡点が消えた・安定でなくなった・2 つが同じ点になった・時間に依る式）なら None（1 段目からやり直す）
pub fn basin_plan_reuse(sys: &FlowSystem, prev: &BasinPlan, rect: [f64; 4], w: usize, h: usize, opt: &BasinOptions) -> Option<BasinPlan> {
    let same = prev.rect == rect && prev.opt.t0 == opt.t0 && prev.opt.time == opt.time && prev.opt.swap == opt.swap && prev.opt.limit == opt.limit;
    if !same || opt.targets.is_some() || prev.opt.targets.is_some() || prev.dests.is_empty() || !autonomous(sys) {
        return None;
    }
    let eps2 = 1e-2 * (rect[1] - rect[0]).hypot(rect[3] - rect[2]);
    let mut moved: Vec<[f64; 2]> = Vec::with_capacity(prev.dests.len());
    for d in &prev.dests {
        if !d.equilibrium {
            return None;
        }
        let p = equilibrium_near(sys.rhs, d.center, eps2, opt.limit)?;
        if moved.iter().any(|q| (q[0] - p[0]).hypot(q[1] - p[1]) <= eps2) {
            return None;
        }
        moved.push(p);
    }
    let dests = prev.dests.iter().zip(&moved).map(|(d, &p)| Destination { center: p, pixels: d.pixels, equilibrium: true }).collect();
    let cloud = prev
        .cloud
        .iter()
        .map(|&(q, k)| ([q[0] + (moved[k][0] - prev.dests[k].center[0]), q[1] + (moved[k][1] - prev.dests[k].center[1])], k))
        .collect();
    Some(BasinPlan { rect, w, h, opt: opt.clone(), dests, cloud, levels: prev.levels.clone() })
}

/// 点 `p` から始めたニュートン法で、安定な平衡点を探す（20 回まで。箱の外・遠くへ行った・安定でないなら None）
fn equilibrium_near(rhs: &[Program], p: [f64; 2], eps2: f64, limit: f64) -> Option<[f64; 2]> {
    let mut q = p;
    for _ in 0..20 {
        let (f0, f1) = rhs_batch(rhs, &[q[0]], &[q[1]]);
        let j = jacobians(rhs, &[q[0]], &[q[1]], &f0, &f1, eps2)[0];
        let d = newton_step(&j, [f0[0], f1[0]])?;
        q = [q[0] + d[0], q[1] + d[1]];
        if !(q[0].abs() < limit && q[1].abs() < limit) || (q[0] - p[0]).hypot(q[1] - p[1]) > 100.0 * eps2 {
            return None;
        }
        if d[0].hypot(d[1]) <= 1e-12 * eps2.max(q[0].abs()).max(q[1].abs()) {
            let (g0, g1) = rhs_batch(rhs, &[q[0]], &[q[1]]);
            let j = jacobians(rhs, &[q[0]], &[q[1]], &g0, &g1, eps2)[0];
            return stable(&j).then_some(q);
        }
    }
    None
}

/// 画像の行 `rows` だけを求める（画素ごとの答え。行ごと、下の行から）。帯に分けて計算するとき、Worker ごとに呼ぶ。
/// 写すかの判定に上下の行の画素が要るので、上下 [`BasinPlan::halo`] 行も求め、返すのは `rows` の分だけ
pub fn basin_rows(sys: &FlowSystem, plan: &BasinPlan, rows: Range<usize>) -> Vec<PixelEnd> {
    assert_eq!(sys.dims, 2);
    let (w, h) = (plan.w, plan.h);
    let r0 = rows.start.min(h);
    let r1 = rows.end.min(h).max(r0);
    if r0 == r1 {
        return Vec::new();
    }
    let cloud = Cloud::from_points(plan.eps2(), &plan.cloud);
    let levels = &plan.levels;
    let halo = plan.halo();
    let lo = r0.saturating_sub(halo);
    let hi = (r1 + halo).min(h);
    let at = |i: usize, j: usize| (j - lo) * w + i;
    let mut ends: Vec<Option<PixelEnd>> = vec![None; (hi - lo) * w];
    let mut fate: Vec<Option<i64>> = vec![None; (hi - lo) * w];
    for (l, &s) in levels.iter().enumerate() {
        // この段で求める行: 後ろの段の間隔の和だけ、上下に広げる
        let reach: usize = levels[l + 1..].iter().sum();
        let (a, b) = (r0.saturating_sub(reach), (r1 + reach).min(h));
        let mut flow: Vec<usize> = Vec::new();
        for j in (a..b).filter(|j| j % s == 0) {
            for i in (0..w).step_by(s).filter(|&i| in_level(levels, l, i, j)) {
                if l > 0 {
                    // まわりの求めた画素の行き先が全部同じ（無限へを含む）なら、流さずに写す
                    let nb = sources(i, j, s, w, h);
                    let f0 = fate[at(nb[0].0, nb[0].1)];
                    if nb.len() >= 2 && f0.is_some() && nb.iter().all(|&(u, v)| fate[at(u, v)] == f0) {
                        ends[at(i, j)] = Some(PixelEnd::Copied);
                        fate[at(i, j)] = f0;
                        continue;
                    }
                }
                flow.push(j * w + i);
            }
        }
        for (&p, e) in flow.iter().zip(run_pixels(sys, plan, &cloud, &flow)) {
            let k = at(p % w, p / w);
            fate[k] = e.fate();
            ends[k] = Some(e);
        }
    }
    (r0..r1).flat_map(|j| (0..w).map(move |i| (i, j))).map(|(i, j)| ends[at(i, j)].unwrap_or(PixelEnd::Undefined)).collect()
}

/// 全部の行の答え `ends`（[`basin_rows`] をつないだもの。w·h 個）から、行き先の番号を付けて画像にする
pub fn basin_finish(plan: &BasinPlan, ends: &[PixelEnd]) -> BasinResult {
    let (w, h, rect) = (plan.w, plan.h, plan.rect);
    let n = w * h;
    assert_eq!(ends.len(), n);
    let opt = &plan.opt;
    let diag = (rect[1] - rect[0]).hypot(rect[3] - rect[2]);
    // eps は行き先の名前で 0 とみなす大きさ
    let (eps, eps2) = (1e-3 * diag, 1e-2 * diag);
    let mut raster = Raster::new(RasterKind::Class, rect, w, h, 2);
    let mut dests = plan.dests.clone();
    let cloud = Cloud::from_points(eps2, &plan.cloud);

    let (mut escaped, mut truncated, mut other, mut undefined) = (0, 0, 0, 0);
    let mut dest_of = vec![-1i32; n];
    // T までに入らなかった画素
    let mut left: Vec<usize> = Vec::new();
    for (i, e) in ends.iter().enumerate() {
        match e {
            PixelEnd::Hit(k, _) => dest_of[i] = *k as i32,
            PixelEnd::Left(..) => left.push(i),
            PixelEnd::Escaped => escaped += 1,
            PixelEnd::Undefined => undefined += 1,
            PixelEnd::Truncated => truncated += 1,
            PixelEnd::Copied => {}
        }
    }
    // 写した画素と、その元（粗い段から順に。前の段で写した画素から写すこともある）
    let levels = &plan.levels;
    let mut copied: Vec<(usize, Vec<usize>)> = Vec::new();
    for l in 1..levels.len() {
        for (i, _) in ends.iter().enumerate().filter(|(_, e)| **e == PixelEnd::Copied) {
            let (x, y) = (i % w, i / w);
            if in_level(levels, l, x, y) {
                copied.push((i, sources(x, y, levels[l], w, h).iter().map(|&(u, v)| v * w + u).collect()));
            }
        }
    }
    // 写した画素: 元の行き先（無限へなら −1 のまま）
    for (i, nb) in &copied {
        dest_of[*i] = dest_of[nb[0]];
        if dest_of[*i] < 0 {
            escaped += 1;
        }
    }
    let finals: Vec<[f64; 2]> = left.iter().map(|&i| if let PixelEnd::Left(s) = ends[i] { s } else { [f64::NAN; 2] }).collect();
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
        add_clusters(&finals, &finals, &ids, eps2, &mut dests, &mut Vec::new());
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
        same_size_by_position(&mut order, &dests);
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
        let k = dest_of[i];
        let (class, time) = match *e {
            PixelEnd::Copied | PixelEnd::Undefined => continue,
            PixelEnd::Escaped => (ESCAPED, 0.0),
            PixelEnd::Truncated => (TRUNCATED, 0.0),
            PixelEnd::Hit(..) | PixelEnd::Left(..) if k < 0 || k as usize >= MAX_CLASSES => {
                other += 1;
                (OTHER, 0.0)
            }
            PixelEnd::Hit(..) | PixelEnd::Left(..) if !dests[k as usize].equilibrium => (k as f32, 0.0),
            PixelEnd::Hit(_, t) => (k as f32, ((t - opt.t0) / opt.time).clamp(0.0, 1.0)),
            PixelEnd::Left(_) => (k as f32, 1.0),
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

/// 平面 `rect`（[x0, x1, y0, y1]。画像の横・縦）を `w` × `h` 画素に分けて、吸引域を求める（[`basin_plan`] → [`basin_rows`] → [`basin_finish`]）。
///
/// 自動のときは 2 段で求める（全部の画素を T まで流すと、輪に落ち着く式では画面の大きさで数十秒かかるため）:
/// 1. 粗い格子（[`SCOUT_POINTS`] 点ほど）を T まで流して、最後の状態をまとめ、行き先（の点の群れ）を見つける
/// 2. 全部の画素を流し、どれかの行き先の点の群れから $\varepsilon_2$ 以内に入った所で止めて、その番号にする。
///    T までに入らなかった画素は、最後の状態をまとめ直す（粗い格子で見逃した小さな行き先も、ここで見つかる）
pub fn basin(sys: &FlowSystem, rect: [f64; 4], w: usize, h: usize, opt: &BasinOptions) -> BasinResult {
    let plan = basin_plan(sys, rect, w, h, opt);
    let ends = basin_rows(sys, &plan, 0..h);
    basin_finish(&plan, &ends)
}

/// 大きさが同じくらい（いちばん大きいものの [`SAME_SIZE`] 以内）の行き先の並びを、位置の順（状態の 1 つ目の成分、次に 2 つ目）にする。
/// `order` は大きい順に並べた番号。左右対称な系（二重井戸・振り子の左右の谷）では、どちらの画素が多いかが表示範囲・スライダーの値で
/// 揺れるので、大きさだけで番号（= 色）を決めると、スライダーを動かすたびに色が入れ替わる
fn same_size_by_position(order: &mut [usize], dests: &[Destination]) {
    let mut start = 0;
    while start < order.len() {
        let big = dests[order[start]].pixels as f64;
        let end = start + order[start..].iter().take_while(|&&k| dests[k].pixels as f64 >= (1.0 - SAME_SIZE) * big).count();
        order[start..end].sort_by(|&a, &b| dests[a].center[0].total_cmp(&dests[b].center[0]).then(dests[a].center[1].total_cmp(&dests[b].center[1])));
        start = end;
    }
}

/// 同じくらいの大きさとみなす差（割合）
const SAME_SIZE: f64 = 0.05;

/// まとめた点（`ids` は [`cluster`] の番号）を行き先にして `dests` の後ろに足し、点を `cloud` に入れる（番号は `dests` の番号）。
/// 行き先の中心は `centers`（点ごとの、中心に使う点。ふつうは `pts` と同じ）の重心。
/// 平衡点か: まとまりの点の重心からの広がりが `eps2` の 10 倍より小さい
fn add_clusters(pts: &[[f64; 2]], centers_of: &[[f64; 2]], ids: &[i32], eps2: f64, dests: &mut Vec<Destination>, cloud: &mut Vec<([f64; 2], usize)>) {
    let base = dests.len();
    let count = ids.iter().filter(|&&c| c >= 0).map(|&c| c as usize + 1).max().unwrap_or(0);
    let mut sum = vec![[0.0f64; 2]; count];
    let mut num = vec![0usize; count];
    for (p, &c) in centers_of.iter().zip(ids) {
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
            cloud.push((*p, base + c as usize));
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
