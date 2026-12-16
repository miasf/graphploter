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
//!
//! **3 つの状態の式の断面**（文書 10 の SL9）: 状態の数 `D` を型の引数にした（既定は 2。2 つの状態の計算は 1 ビットも変えない）。
//! 3 つの状態では、画像は画面の断面（縦の座標 = [`BasinPlan::pos`]）の上で、画素の中心 (横, 奥, pos) から流す。行き先は
//! [`basin_plan_3d`] が**設定の箱の粗い 3 次元の格子**で決め（画面の範囲・断面の位置によらない）、番号も計画のまま使う
//! （[`basin_finish`] が断面ごとに大きい順に並べ直さない）ので、断面どうしで同じ行き先は同じ番号（同じ色）になる。
//! 距離（まとめる・近くに入る）は 3 次元の距離、ε₂ は設定の箱の対角線の $10^{-2}$ 倍。安定かは 3 × 3 のヤコビ行列のラウス・フルビッツの条件
//!
//! **設定の箱で決める**（文書 10 の VW5 の後の直し。表示範囲 = 画面で、拡大・移動しても答えは変わらない）: 2D 表示の画面は設定の箱
//! （`home_box`）を添えて頼むので、2 つの状態も [`basin_plan_home`] で、3 つの状態と同じく行き先を設定の箱の粗い格子で決め、
//! $\varepsilon_2$ を設定の箱の対角線の $10^{-2}$ 倍にし、番号を計画のまま使う（[`BasinPlan::fixed`]）。前は画像の範囲の対角線だったので、
//! 拡大すると同じ輪が何色にも分かれた。また、設定の箱を中心から [`HOME_REACH`] 倍にした所より外の画素は流さずに塗らない
//! （[`PixelEnd::Outside`]）: 遠い所は時間 $T$ の間に着かない点が偽の行き先・灰・黒になり、重い。設定の箱を渡さない [`basin_plan`] は今までどおり
//!
//! **着く式は広く塗る**（文書 10 の (7)。利用者が 2026-12-09 に決めた）: 4 倍で切るのは「$T$ までに着かない点が多い式」（ファン・デル・ポール）
//! のときだけ。画面が 4 倍の箱からはみ出すときだけ、4 倍・16 倍・64 倍（[`WIDE_REACH`]）の箱の標本を順に $T$ まで流し
//! （[`probe_arrives`]。前の箱の外の 240 点）、着かない点が [`PROBE_LATE`]（5 %）以下ならその倍率まで塗る（[`BasinPlan::reach`]。
//! 止める箱もその倍率で）。減衰する振り子は 64 倍まで（BF9 で解法の許しを細かくした後、64 倍の箱の標本 240 点が全部着く）。また、計画に無い行き先・9 つ目からの行き先のうち
//! 平衡点のものは、薄い灰でなく位置で決めた色（8 色のくり返し。[`class_numbers`]）で塗る（画面によらず同じ行き先は同じ色）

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

/// 吸引域の設定（`D` は状態の数: 2 か 3（3 つの状態の式の断面。SL9））
#[derive(Debug, Clone, PartialEq)]
pub struct BasinOptions<const D: usize = 2> {
    pub t0: f64,
    /// 流す時間 $T$（$t_0$ から $t_0 + T$ まで）
    pub time: f64,
    /// 状態の成分の絶対値がこれを超えたら「無限へ」（`ode_built` と同じ、表示範囲の 8 倍の箱）
    pub limit: f64,
    /// 画像の横が状態の 2 つ目の成分（縦が 1 つ目）なら真（2 つの状態だけ。3 つの状態の並びは [`BasinPlan::order`]）
    pub swap: bool,
    /// 行き先の点のリスト（状態の座標）。None なら自動
    pub targets: Option<Vec<[f64; D]>>,
}

/// 1 つの行き先
#[derive(Debug, Clone, PartialEq)]
pub struct Destination<const D: usize = 2> {
    /// まとまりの重心（リストなら、その点。状態の座標）
    pub center: [f64; D],
    /// この行き先の画素の数
    pub pixels: usize,
    /// 平衡点か（まとまりの広がりが $\varepsilon_2$ の 10 倍より小さい）。偽なら周期的な動きなど
    pub equilibrium: bool,
}

/// 吸引域の結果
#[derive(Debug, Clone)]
pub struct BasinResult<const D: usize = 2> {
    /// 分類の画像（チャンネル 1 は番号、2 は落ち着くまでの時間 / T）。`labels` は番号ごとの説明
    pub raster: Raster,
    /// 行き先（大きい順。画像の番号 k は `dests[k]`。9 つ目からは画像では「その他」）
    pub dests: Vec<Destination<D>>,
    /// 画素ごとの行き先の番号（`dests` の番号。8 つで切らない。行き先の無い画素は −1）
    pub dest_of: Vec<i32>,
    /// 行き先ごとの画像の番号（= 色。`dests` と同じ順）: 8 つ目までは番号のまま、9 つ目からは [`OTHER`]。
    /// 位置で決めた色（文書 10 の (7)。[`class_numbers`]）は [`MAX_CLASSES`] + 色の番号（画面は 8 で割った余りの色で塗る）
    pub class_of: Vec<f32>,
    /// 画素の数: 無限へ・打ち切り・その他（リストのどれにも行かなかった）・初めの点で右辺が定義されない
    pub escaped: usize,
    pub truncated: usize,
    pub other: usize,
    pub undefined: usize,
    /// 設定の箱を [`HOME_REACH`] 倍にした所より外で、塗らなかった画素の数
    pub outside: usize,
    /// T までに着かない（[`basin_finish_checked`] が行き先にしなかった）画素の数。`other` にも入っている
    pub late: usize,
    /// 9 つ目からの行き先のうち、位置で決めた色で塗ったものの数（[`class_numbers`]。残りは薄い灰）
    pub cycled: usize,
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

/// 2 点の距離。2 つの状態は B5 からの式（`hypot` 1 回）のまま、3 つ目の成分は `hypot` を重ねる
fn dist(a: &[f64], b: &[f64]) -> f64 {
    let mut d = (a[0] - b[0]).hypot(a[1] - b[1]);
    for k in 2..a.len().min(b.len()) {
        d = d.hypot(a[k] - b[k]);
    }
    d
}

/// ベクトルの長さ（[`dist`] と同じ重ね方）
fn norm(v: &[f64]) -> f64 {
    let mut d = v[0].hypot(v[1]);
    for x in &v[2..] {
        d = d.hypot(*x);
    }
    d
}

/// 列 `v` の初めの `D` 個
fn head<const D: usize>(v: &[f64]) -> [f64; D] {
    std::array::from_fn(|k| v[k])
}

/// 点の群れ（行き先の、最後の状態の点）の近くかを速く調べるための升目（1 辺 r/2。`D` 次元）。
/// 流す点ごと・1 歩ごとに調べるので、ハッシュ表ではなく、群れを囲む範囲だけの配列にする（ほとんどの点は範囲の外で、すぐ答えが出る）。
/// 「近い」は、点の升とまわりの升（2 次元は 8、3 次元は 26）のどれかに群れの点があること（距離にして r の 0.5〜1.4（3 次元は 1.7）倍。
/// 止める目安なので、おおまかでよい）
struct Cloud<const D: usize> {
    cell: f64,
    pts: Vec<([f64; D], usize)>,
    /// 升の番号 0 の角・軸ごとの升の数・升ごとの行き先の番号（−1 は無し。最初の軸が最も速く変わる）
    origin: [f64; D],
    n: [usize; D],
    grid: Vec<i32>,
    /// まわりの升を調べる順（点の升からのずれ + 1）
    around: Vec<[usize; D]>,
}

/// 点の升のまわりの升を調べる順（ずれ + 1）。2 次元は B5 の順（上下左右、次にななめ）。3 次元は面で接する升、辺で接する升、角で接する升の順
fn around<const D: usize>() -> Vec<[usize; D]> {
    let mut v: Vec<[usize; D]> = Vec::new();
    if D == 2 {
        for (di, dj) in [(0, 1), (2, 1), (1, 0), (1, 2), (0, 0), (2, 0), (0, 2), (2, 2)] {
            let mut o = [1usize; D];
            o[0] = di;
            o[1] = dj;
            v.push(o);
        }
        return v;
    }
    for m in 0..3usize.pow(D as u32) {
        let mut o = [0usize; D];
        let mut r = m;
        for a in (0..D).rev() {
            o[a] = r % 3;
            r /= 3;
        }
        if o != [1; D] {
            v.push(o);
        }
    }
    v.sort_by_key(|o| o.iter().filter(|&&x| x != 1).count());
    v
}

impl<const D: usize> Cloud<D> {
    /// 点（と行き先の番号）の群れから作る。有限でない点は入れない
    fn from_points(r: f64, points: &[([f64; D], usize)]) -> Cloud<D> {
        let mut c = Cloud { cell: r / 2.0, pts: Vec::new(), origin: [0.0; D], n: [0; D], grid: Vec::new(), around: around::<D>() };
        for &(p, id) in points {
            if p.iter().all(|v| v.is_finite()) {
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
        let (mut lo, mut hi) = ([f64::INFINITY; D], [f64::NEG_INFINITY; D]);
        for (p, _) in &self.pts {
            for a in 0..D {
                lo[a] = lo[a].min(p[a]);
                hi[a] = hi[a].max(p[a]);
            }
        }
        let cells = |cell: f64| (0..D).map(|a| (hi[a] - lo[a]) / cell + 3.0).product::<f64>();
        while cells(self.cell) > 4e6 {
            self.cell *= 2.0;
        }
        for a in 0..D {
            self.origin[a] = lo[a] - self.cell;
            self.n[a] = ((hi[a] - self.origin[a]) / self.cell) as usize + 2;
        }
        self.grid = vec![-1; self.n.iter().product()];
        for &(p, id) in &self.pts {
            let mut k = 0;
            for a in (0..D).rev() {
                k = k * self.n[a] + ((p[a] - self.origin[a]) / self.cell) as usize;
            }
            let g = &mut self.grid[k];
            if *g < 0 {
                *g = id as i32;
            }
        }
    }
    /// 近くの群れの行き先の番号（点の升を先に見て、次にまわりの升）。`p` は状態（初めの `D` 個を使う）
    fn near(&self, p: &[f64]) -> Option<usize> {
        if self.grid.is_empty() {
            return None;
        }
        let mut c = [0usize; D];
        for a in 0..D {
            let f = (p[a] - self.origin[a]) / self.cell;
            // 範囲の外（NaN も）
            if !(f >= 1.0 && f < (self.n[a] - 1) as f64) {
                return None;
            }
            c[a] = f as usize;
        }
        let at = |o: &[usize; D]| {
            let mut k = 0;
            for a in (0..D).rev() {
                k = k * self.n[a] + c[a] + o[a] - 1;
            }
            self.grid[k]
        };
        let own = at(&[1; D]);
        if own >= 0 {
            return Some(own as usize);
        }
        for o in &self.around {
            let g = at(o);
            if g >= 0 {
                return Some(g as usize);
            }
        }
        None
    }
}

/// 吸引域の計画（1 段目の答え）。帯を計算する Worker に、数の配列（[`BasinPlan::encode`]）にして渡す
#[derive(Debug, Clone, PartialEq)]
pub struct BasinPlan<const D: usize = 2> {
    /// 画像の範囲 [x0, x1, y0, y1]（横・縦）と画素の数
    pub rect: [f64; 4],
    pub w: usize,
    pub h: usize,
    pub opt: BasinOptions<D>,
    /// 行き先（番号は計画のもの。2 つの状態は [`basin_finish`] で大きい順に付け直す。3 つの状態は計画の番号のまま）
    pub dests: Vec<Destination<D>>,
    /// 行き先の点の群れ（状態の座標と、行き先の番号）。2 段目は、この近くに入った所で止める
    pub cloud: Vec<([f64; D], usize)>,
    /// 画素を求める間隔（[`LEVELS`]）
    pub levels: Vec<usize>,
    /// 状態の成分 k を置く画面の軸（0 横・1 奥・2 縦）。2 つの状態は `opt.swap` と同じ（[0, 1] か [1, 0]）
    pub order: [usize; D],
    /// 断面の縦の座標（3 つの状態。2 つの状態は 0）
    pub pos: f64,
    /// 距離の目安（ε₂ = 10⁻² · diag）: 設定の箱の対角線（断面の位置・画面によらない。設定の箱を渡さない 2 つの状態の計画
    /// [`basin_plan`] は画像の範囲の対角線）
    pub diag: f64,
    /// 設定の箱の画面の横・縦（3 つの状態は横・奥）の範囲 [x0, x1, y0, y1]。これを中心から [`HOME_REACH`] 倍にした所より外の画素は流さずに
    /// [`PixelEnd::Outside`]（塗らない）にする（文書 10 の VW5 の後の直し）。[`basin_plan`] は画像の範囲
    pub home: [f64; 4],
    /// 番号を計画のまま使うか（[`basin_finish`] が画像ごとに大きい順に並べ直さない）。設定の箱で決めた計画（[`basin_plan_home`]・
    /// 3 つの状態）は真: 拡大・移動・断面の位置で同じ行き先の色が変わらない
    pub fixed: bool,
    /// 設定の箱を中心から何倍にした所まで塗るか（[`HOME_REACH`] か、着く式なら [`WIDE_REACH`] のどれか。文書 10 の (7)。
    /// 設定の箱を渡さない計画は [`HOME_REACH`]（`home` が画像の範囲なので、外の画素は無い））
    pub reach: f64,
}

/// 設定の箱を中心から何倍にした所まで吸引域を塗るか（文書 10 の VW5 の後の直し。外は時間 T の間に着かない点が偽の行き先・灰・黒になり、重い）。
/// 箱の外の標本がほとんど T までに着く式（振り子など）は、[`WIDE_REACH`] まで広げる（文書 10 の (7)）
pub const HOME_REACH: f64 = 4.0;

/// 着く式で広げる倍率（順に確かめる。文書 10 の (7)）: 画面が今の倍率の箱からはみ出すときだけ、次の倍率の箱の標本
/// （[`PROBE_SIDE`]² の格子のうち、前の倍率の箱の外の点）を T まで流し、着かない点が [`PROBE_LATE`] 以下ならその倍率まで塗る。
/// 最初に 4 倍の箱の標本を確かめ（落ちれば 4 倍のまま）、通れば 16 倍・64 倍の順
pub const WIDE_REACH: [f64; 2] = [16.0, 64.0];

/// 広げるかを決める標本の格子の 1 辺の点の数（倍率の箱を 16 × 16 に分けた升の中心。前の倍率の箱の中の点は除くので 240 点）
pub const PROBE_SIDE: usize = 16;

/// 標本のうち、T までに着かない点（行き先の近くに入らない・打ち切り・無限へ）がこの割合を超えたら広げない
pub const PROBE_LATE: f64 = 0.05;

/// 標本を一度に流す数（散らした順に。着かない点が割合を超えたら、そこで止めて残りは流さない）
const PROBE_CHUNK: usize = 30;

/// 設定の箱 `home`（[x0, x1, y0, y1]）を中心から `reach` 倍にした所まで塗るときの止める箱（塗る所と設定の箱を合わせた箱の 8 倍。
/// `lib.rs` の吸引域の止める箱と同じ決め方。2 つの状態の [`HOME_REACH`] より広い計画で使う）
pub fn reach_limit(home: [f64; 4], reach: f64) -> f64 {
    let far = (0..2)
        .map(|a| {
            let (c, r) = (0.5 * (home[2 * a] + home[2 * a + 1]), 0.5 * reach * (home[2 * a + 1] - home[2 * a]));
            (c - r).abs().max((c + r).abs())
        })
        .fold(0.0f64, f64::max);
    8.0 * home.iter().fold(far, |m, v| m.max(v.abs())).max(1.0)
}

impl BasinPlan<2> {
    /// [`BasinPlan::encode`] の配列から戻す（2 つの状態）。形が合わなければ None
    pub fn decode(v: &[f64]) -> Option<BasinPlan<2>> {
        Self::decode_dims(v)
    }
}

impl<const D: usize> BasinPlan<D> {
    fn eps2(&self) -> f64 {
        1e-2 * self.diag
    }

    /// 同じ行き先で、画像（範囲・画素の数・断面の位置）だけを変えた計画（3 つの状態の行き先は画像によらない。SL9）
    pub fn with_image(&self, rect: [f64; 4], w: usize, h: usize, pos: f64) -> BasinPlan<D> {
        BasinPlan { rect, w, h, pos, ..self.clone() }
    }

    /// 帯の上下に重ねて求める行の数（最初の段の画素は、後ろの段の間隔の和だけ外の行まで要る）
    pub fn halo(&self) -> usize {
        self.levels[1..].iter().sum()
    }

    /// 数の配列にする（[`BasinPlan::decode`] で戻る）。初めは状態の数
    pub fn encode(&self) -> Vec<f64> {
        let o = &self.opt;
        let mut v = vec![D as f64, self.w as f64, self.h as f64];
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
        v.extend(self.order.iter().map(|&a| a as f64));
        v.extend([self.pos, self.diag]);
        v.extend(self.home);
        v.push(self.fixed as u8 as f64);
        v.push(self.reach);
        v.push(self.dests.len() as f64);
        for d in &self.dests {
            v.extend(d.center);
            v.extend([d.equilibrium as u8 as f64, d.pixels as f64]);
        }
        v.push(self.cloud.len() as f64);
        for (p, k) in &self.cloud {
            v.extend(p);
            v.push(*k as f64);
        }
        v
    }

    /// [`BasinPlan::encode`] の配列から戻す（状態の数が `D` の計画）。形が合わなければ None
    pub fn decode_dims(v: &[f64]) -> Option<BasinPlan<D>> {
        let mut at = 0;
        let mut next = || -> Option<f64> {
            let x = *v.get(at)?;
            at += 1;
            Some(x)
        };
        let count = |x: f64| (x >= 0.0 && x.fract() == 0.0 && x < 1e9).then_some(x as usize);
        if count(next()?)? != D {
            return None;
        }
        let (w, h) = (count(next()?)?, count(next()?)?);
        let rect = [next()?, next()?, next()?, next()?];
        let (t0, time, limit, swap) = (next()?, next()?, next()?, next()? != 0.0);
        let nl = count(next()?)?;
        let levels = (0..nl).map(|_| next().and_then(count)).collect::<Option<Vec<usize>>>()?;
        if !valid_levels(&levels) || w == 0 || h == 0 {
            return None;
        }
        let nt = next()?;
        let point = |next: &mut dyn FnMut() -> Option<f64>| -> Option<[f64; D]> {
            let mut p = [0.0; D];
            for x in p.iter_mut() {
                *x = next()?;
            }
            Some(p)
        };
        let targets = if nt < 0.0 { None } else { Some((0..count(nt)?).map(|_| point(&mut next)).collect::<Option<Vec<[f64; D]>>>()?) };
        let mut order = [0usize; D];
        for a in order.iter_mut() {
            *a = count(next()?).filter(|&a| a < 3)?;
        }
        let (pos, diag) = (next()?, next()?);
        let home = [next()?, next()?, next()?, next()?];
        let fixed = next()? != 0.0;
        let reach = next()?;
        if !(reach >= 1.0 && reach.is_finite()) {
            return None;
        }
        let nd = count(next()?)?;
        let dests = (0..nd)
            .map(|_| {
                let center = point(&mut next)?;
                let (eq, px) = (next()?, next()?);
                Some(Destination { center, equilibrium: eq != 0.0, pixels: count(px)? })
            })
            .collect::<Option<Vec<_>>>()?;
        let nc = count(next()?)?;
        let cloud = (0..nc)
            .map(|_| {
                let p = point(&mut next)?;
                let k = count(next()?)?;
                (k < nd).then_some((p, k))
            })
            .collect::<Option<Vec<_>>>()?;
        if at != v.len() {
            return None;
        }
        Some(BasinPlan { rect, w, h, opt: BasinOptions { t0, time, limit, swap, targets }, dests, cloud, levels, order, pos, diag, home, fixed, reach })
    }

    /// 画素 (i, j) の中心を初めの状態にしたもの（画面の点 (横, 縦) か (横, 奥, pos) の成分を、状態の並び `order` に）
    fn start(&self, i: usize, j: usize) -> Vec<f64> {
        let (x, y) = pixel_center(self.rect, self.w, self.h, i, j);
        let s = [x, y, self.pos];
        self.order.iter().map(|&a| s[a]).collect()
    }

    /// 画素 (i, j) の中心が、設定の箱を [`BasinPlan::reach`] 倍にした所より外か（流さずに塗らない）
    fn outside(&self, i: usize, j: usize) -> bool {
        let (x, y) = pixel_center(self.rect, self.w, self.h, i, j);
        let b = &self.home;
        let far = |v: f64, lo: f64, hi: f64| (v - 0.5 * (lo + hi)).abs() > 0.5 * self.reach * (hi - lo);
        far(x, b[0], b[1]) || far(y, b[2], b[3])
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
    /// T までにどの行き先の近くにも入らなかった（最後の状態。2 つの状態は 3 つ目の成分が 0）
    Left([f64; 3]),
    /// 箱を出た・途中で値が有限でなくなった（無限へ）
    Escaped,
    /// 初めの点で右辺が定義されない
    Undefined,
    /// 打ち切り（歩数の上限・刻みが小さくなりすぎた）
    Truncated,
    /// 設定の箱を [`HOME_REACH`] 倍にした所より外（流さない・塗らない）
    Outside,
}

impl PixelEnd {
    /// 数の配列にしたときの、1 画素の数の個数
    pub const WIDTH: usize = 4;

    pub fn encode(&self, out: &mut Vec<f64>) {
        out.extend(match *self {
            PixelEnd::Copied => [0.0, 0.0, 0.0, 0.0],
            PixelEnd::Hit(k, t) => [1.0, k as f64, t, 0.0],
            PixelEnd::Left(s) => [2.0, s[0], s[1], s[2]],
            PixelEnd::Escaped => [4.0, 0.0, 0.0, 0.0],
            PixelEnd::Undefined => [5.0, 0.0, 0.0, 0.0],
            PixelEnd::Truncated => [6.0, 0.0, 0.0, 0.0],
            PixelEnd::Outside => [7.0, 0.0, 0.0, 0.0],
        });
    }

    pub fn decode(v: &[f64]) -> Option<PixelEnd> {
        Some(match (v[0], v[1], v[2], v[3]) {
            (c, _, _, _) if c == 0.0 => PixelEnd::Copied,
            (c, k, t, _) if c == 1.0 && k >= 0.0 && k.fract() == 0.0 => PixelEnd::Hit(k as usize, t),
            (c, x, y, z) if c == 2.0 => PixelEnd::Left([x, y, z]),
            (c, _, _, _) if c == 4.0 => PixelEnd::Escaped,
            (c, _, _, _) if c == 5.0 => PixelEnd::Undefined,
            (c, _, _, _) if c == 6.0 => PixelEnd::Truncated,
            (c, _, _, _) if c == 7.0 => PixelEnd::Outside,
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

/// 時間に依らない（右辺が t を使わない）`d` 成分の式か。平衡点を探せるのはこのときだけ
/// （変数は状態の d 個と t。式が使う所までの先頭の変数を持つので、t を持っていても使っていなければよい）
fn autonomous(sys: &FlowSystem, d: usize) -> bool {
    sys.dims == d && sys.rhs.len() == d && sys.rhs.iter().all(|p| p.vars().len() <= d + 1 && (p.vars().len() <= d || !p.uses_var_index(d)))
}

/// 右辺を点の列（成分ごとの列 `cols`）でまとめて計算する（時間に依らない式だけ。t の列は使われないので 0）。成分ごとの列を返す
fn rhs_batch(rhs: &[Program], cols: &[&[f64]]) -> Vec<Vec<f64>> {
    let n = cols[0].len();
    let ts = vec![0.0; n];
    let mut all: Vec<&[f64]> = cols.to_vec();
    all.push(&ts);
    rhs.iter()
        .map(|p| {
            let mut out = vec![0.0; n];
            p.eval_batch_real(&all[..p.vars().len()], &mut out);
            out
        })
        .collect()
}

/// 点の列でのヤコビ行列（行ごと: [∂f₀/∂x₀, ∂f₀/∂x₁, …, ∂f₁/∂x₀, …]。前進差分。`f` はその点での右辺の列）。
/// 2 つの状態は [∂f₀/∂x, ∂f₀/∂y, ∂f₁/∂x, ∂f₁/∂y]（B8 と同じ並び・同じ計算）
fn jacobians(rhs: &[Program], cols: &[Vec<f64>], f: &[Vec<f64>], scale: f64) -> Vec<[f64; 9]> {
    let d = cols.len();
    let n = cols[0].len();
    let mut jac = vec![[0.0; 9]; n];
    for j in 0..d {
        let step: Vec<f64> = cols[j].iter().map(|v| 1e-7 * v.abs().max(scale)).collect();
        let moved: Vec<f64> = cols[j].iter().zip(&step).map(|(v, e)| v + e).collect();
        let mut c: Vec<&[f64]> = cols.iter().map(|c| &c[..]).collect();
        c[j] = &moved;
        let g = rhs_batch(rhs, &c);
        for r in 0..n {
            for i in 0..d {
                jac[r][i * d + j] = (g[i][r] - f[i][r]) / step[r];
            }
        }
    }
    jac
}

/// 3 × 3 の行列式（行ごとの 9 個）
fn det3(j: &[f64; 9]) -> f64 {
    j[0] * (j[4] * j[8] - j[5] * j[7]) - j[1] * (j[3] * j[8] - j[5] * j[6]) + j[2] * (j[3] * j[7] - j[4] * j[6])
}

/// 固有値の実部がどれも負。2 つの状態はトレース < 0・行列式 > 0（鞍点（行列式 < 0）・渦の中心（トレース 0）は偽）。
/// 3 つの状態は特性多項式 λ³ + a₁λ² + a₂λ + a₃ のラウス・フルビッツの条件 a₁ > 0・a₃ > 0・a₁a₂ > a₃
fn stable(j: &[f64; 9], d: usize) -> bool {
    if d == 2 {
        let (tr, det) = (j[0] + j[3], j[0] * j[3] - j[1] * j[2]);
        return tr < 0.0 && det > 0.0;
    }
    let tr = j[0] + j[4] + j[8];
    let minors = (j[0] * j[4] - j[1] * j[3]) + (j[0] * j[8] - j[2] * j[6]) + (j[4] * j[8] - j[5] * j[7]);
    let (a1, a2, a3) = (-tr, minors, -det3(j));
    a1 > 0.0 && a3 > 0.0 && a1 * a2 > a3
}

/// ニュートン法の 1 歩 −J⁻¹f（行列式が 0・有限でなければ None。2 つの状態は 3 つ目が 0）
fn newton_step(j: &[f64; 9], f: &[f64], d: usize) -> Option<[f64; 3]> {
    if d == 2 {
        let det = j[0] * j[3] - j[1] * j[2];
        let s = [-(j[3] * f[0] - j[1] * f[1]) / det, -(-j[2] * f[0] + j[0] * f[1]) / det];
        return (s[0].is_finite() && s[1].is_finite()).then_some([s[0], s[1], 0.0]);
    }
    let det = det3(j);
    // 余因子の行列（転置したもの）で解く
    let inv = [
        j[4] * j[8] - j[5] * j[7],
        j[2] * j[7] - j[1] * j[8],
        j[1] * j[5] - j[2] * j[4],
        j[5] * j[6] - j[3] * j[8],
        j[0] * j[8] - j[2] * j[6],
        j[2] * j[3] - j[0] * j[5],
        j[3] * j[7] - j[4] * j[6],
        j[1] * j[6] - j[0] * j[7],
        j[0] * j[4] - j[1] * j[3],
    ];
    let s: [f64; 3] = std::array::from_fn(|i| -(inv[3 * i] * f[0] + inv[3 * i + 1] * f[1] + inv[3 * i + 2] * f[2]) / det);
    s.iter().all(|v| v.is_finite()).then_some(s)
}

/// 安定な平衡点の近くで早く止める判定（B8 の 4。1 段目で使う）。流す点ごとに、右辺の大きさが ε₂（時間 1 あたり）より小さくなったら
/// 調べる列に入れ、歩の間（[`flow_batch_with`] の `between`）にまとめて調べる（1 点ずつ式を計算すると呼び出しの手間が大きいので、列でまとめて）:
/// その点からニュートン法を回して 6 回までに収まり、収まった点 p* がもとの点から ε₂ 以内・箱の中で、p* のヤコビ行列の固有値の実部が
/// 両方負なら、次に受け入れた歩で止める（p* の近くへ落ち着く）。鞍点の近くでは行列式が負なので止めない。平衡点の無い所
/// （ゆっくり動くだけの所）ではニュートン法が収まらないので止めない。止めなかった点は [`SETTLE_WAIT`] 歩の後にまた調べる。
/// 判定はその点の状態だけで決まるので、ほかの点によらない
struct Settle<'a, const D: usize> {
    rhs: &'a [Program],
    eps2: f64,
    limit: f64,
    /// 点ごとの、次に調べるまでの歩数
    wait: Vec<u8>,
    /// 調べる点（番号・状態・右辺）
    queue: Vec<(usize, [f64; D], [f64; D])>,
    /// 点ごとの判定: 落ち着く先の平衡点
    found: Vec<Option<[f64; D]>>,
}

impl<'a, const D: usize> Settle<'a, D> {
    /// 時間に依る式なら None（平衡点が決まらない）
    fn new(sys: &FlowSystem<'a>, points: usize, eps2: f64, limit: f64) -> Option<Settle<'a, D>> {
        autonomous(sys, D).then(|| Settle { rhs: sys.rhs, eps2, limit, wait: vec![0; points], queue: Vec::new(), found: vec![None; points] })
    }

    /// 受け入れた歩ごとに呼ぶ。止めるなら、落ち着く先の平衡点
    fn on_step(&mut self, i: usize, y: &[f64], f: &[f64]) -> Option<[f64; D]> {
        if let Some(p) = self.found[i] {
            return Some(p);
        }
        if norm(&f[..D]) < self.eps2 {
            if self.wait[i] == 0 {
                self.queue.push((i, head(y), head(f)));
                self.wait[i] = SETTLE_WAIT;
            } else {
                self.wait[i] -= 1;
            }
        }
        None
    }

    /// 歩の間に、たまった点をまとめて調べる: その点から（まとめて）ニュートン法を回し、6 回までに収まって、
    /// 収まった点 p* が ε₂ 以内・箱の中で、p* のヤコビ行列の固有値の実部がどれも負なら、次に受け入れた歩で止める
    fn check(&mut self) {
        if self.queue.is_empty() {
            return;
        }
        let q = std::mem::take(&mut self.queue);
        // live: まだ回している点（q の番号）と、今の点・その右辺（成分ごとの列）
        let mut live: Vec<usize> = (0..q.len()).collect();
        let mut p: Vec<Vec<f64>> = (0..D).map(|a| q.iter().map(|e| e.1[a]).collect()).collect();
        let mut f: Vec<Vec<f64>> = (0..D).map(|a| q.iter().map(|e| e.2[a]).collect()).collect();
        for _ in 0..6 {
            let jac = jacobians(self.rhs, &p, &f, self.eps2);
            let mut keep: Vec<(usize, [f64; D])> = Vec::with_capacity(live.len());
            for (r, j) in jac.iter().enumerate() {
                let fr: [f64; D] = std::array::from_fn(|a| f[a][r]);
                let Some(d) = newton_step(j, &fr, D) else { continue };
                let x: [f64; D] = std::array::from_fn(|a| p[a][r] + d[a]);
                let start = q[live[r]].1;
                if !(dist(&x, &start) <= self.eps2 && x.iter().all(|v| v.abs() < self.limit)) {
                    continue;
                }
                if norm(&d[..D]) <= 1e-9 * self.eps2 {
                    // 収まった: 鞍点（固有値の実部の符号が違う）・不安定な点では止めない
                    if stable(j, D) {
                        self.found[q[live[r]].0] = Some(x);
                    }
                    continue;
                }
                keep.push((r, x));
            }
            if keep.is_empty() {
                return;
            }
            live = keep.iter().map(|&(r, _)| live[r]).collect();
            p = (0..D).map(|a| keep.iter().map(|(_, x)| x[a]).collect()).collect();
            let cols: Vec<&[f64]> = p.iter().map(|c| &c[..]).collect();
            f = rhs_batch(self.rhs, &cols);
        }
    }
}

/// 画素 `list`（番号は画像全体の i + j·w）を流し、行き先の点の群れの近くに入った所で止める。結果は `list` と同じ順。
/// 安定な平衡点の近くで止める判定（[`Settle`]）は、ここでは使わない: 1 段目で止めた点も群れに入るので、群れの近くに入るほうが先に来る
/// （測ると、使うと判定の分だけ 1 割ほど遅くなり、止まる時刻は変わらなかった）
fn run_pixels<const D: usize>(sys: &FlowSystem, plan: &BasinPlan<D>, cloud: &Cloud<D>, list: &[usize]) -> Vec<PixelEnd> {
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
        &mut |r, y, t, _| match cloud.near(y) {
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
            Stop::Reached => PixelEnd::Left([e.state[0], e.state[1], if D > 2 { e.state[2] } else { 0.0 }]),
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
    plan_2d(sys, None, rect, w, h, opt, levels, settle)
}

/// 設定の箱 `home`（画面の横・縦の範囲 [x0, x1, y0, y1]）で決める計画（文書 10 の VW5 の後の直し。2D 表示の吸引域）: 行き先は設定の箱を
/// 粗い格子（[`SCOUT_POINTS`] 点ほど）にして T まで流してまとめ、ε₂ は設定の箱の対角線の 10⁻² 倍、番号は 1 段目のまとまりの大きい順
/// （大きさが同じくらいなら位置の順）で、画像ごとに並べ直さない。画面（`rect`）の拡大・移動で、行き先・番号（色）・まとめる距離が変わらない
/// （3 つの状態の [`basin_plan_3d`] と同じ）。設定の箱を [`HOME_REACH`] 倍にした所より外の画素は塗らない
pub fn basin_plan_home(sys: &FlowSystem, home: [f64; 4], rect: [f64; 4], w: usize, h: usize, opt: &BasinOptions) -> BasinPlan {
    plan_2d(sys, Some(home), rect, w, h, opt, LEVELS.to_vec(), true)
}

/// [`basin_plan_with`]・[`basin_plan_home`] の中身（`home` が None なら画像の範囲で決める B5 からの計画）
#[allow(clippy::too_many_arguments)]
fn plan_2d(sys: &FlowSystem, home: Option<[f64; 4]>, rect: [f64; 4], w: usize, h: usize, opt: &BasinOptions, levels: Vec<usize>, settle: bool) -> BasinPlan {
    assert_eq!(sys.dims, 2);
    assert!(valid_levels(&levels), "{levels:?}");
    let fixed = home.is_some();
    let home = home.unwrap_or(rect);
    let diag = (home[1] - home[0]).hypot(home[3] - home[2]);
    let eps2 = 1e-2 * diag;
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
        let (sw, sh) = if fixed {
            // 設定の箱の縦横の比で（画像の画素の形によらない）
            let aspect = ((home[1] - home[0]) / (home[3] - home[2])).clamp(1e-3, 1e3);
            let sw = ((scout_points as f64 * aspect).sqrt().round() as usize).max(1);
            (sw, (scout_points / sw).max(1))
        } else {
            let f = ((n as f64 / scout_points as f64).sqrt().ceil() as usize).max(1);
            (w.div_ceil(f), h.div_ceil(f))
        };
        let starts: Vec<Vec<f64>> = (0..sh)
            .flat_map(|j| (0..sw).map(move |i| (i, j)))
            .map(|(i, j)| {
                let (x, y) = pixel_center(home, sw, sh, i, j);
                if opt.swap {
                    vec![y, x]
                } else {
                    vec![x, y]
                }
            })
            .collect();
        let fopt = FlowOptions::new(opt.t0, opt.t0 + opt.time, opt.limit);
        let ends = if settle { settle_flow::<2>(sys, &starts, fopt, eps2) } else { flow_batch_with(sys, &starts, fopt, &mut |_, _, _, _| false, &mut || {}).into_iter().map(|e| (e, None)).collect() };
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
        if fixed {
            renumber(&mut dests, &mut cloud);
        }
    }
    // 塗る倍率（文書 10 の (7)）: 画面が今の倍率の箱からはみ出すときだけ、標本で確かめて広げる。広げたら止める箱もその倍率で
    let mut opt = opt.clone();
    let mut reach = HOME_REACH;
    if fixed && opt.targets.is_none() && autonomous(sys, 2) && !dests.is_empty() {
        let near = Cloud::<2>::from_points(eps2, &cloud);
        let mut inner = 1.0;
        for r in std::iter::once(HOME_REACH).chain(WIDE_REACH) {
            if !beyond(rect, home, reach) {
                break;
            }
            let limit = opt.limit.max(reach_limit(home, r));
            if !probe_arrives(sys, home, inner, r, &opt, limit, eps2, &near) {
                break;
            }
            if r > reach {
                reach = r;
                opt.limit = limit;
            }
            inner = r;
        }
    }
    BasinPlan { rect, w, h, dests, cloud, levels, order: if opt.swap { [1, 0] } else { [0, 1] }, opt, pos: 0.0, diag, home, fixed, reach }
}

/// 画像の範囲 `rect` が、設定の箱 `home` を中心から `reach` 倍にした箱からはみ出すか
fn beyond(rect: [f64; 4], home: [f64; 4], reach: f64) -> bool {
    (0..2).any(|a| {
        let (c, r) = (0.5 * (home[2 * a] + home[2 * a + 1]), 0.5 * reach * (home[2 * a + 1] - home[2 * a]));
        rect[2 * a] < c - r || rect[2 * a + 1] > c + r
    })
}

/// 設定の箱 `home` を `outer` 倍にした箱の標本（[`PROBE_SIDE`]² の升の中心のうち、`inner` 倍の箱の外の点）が、ほとんど T までに着くか
/// （文書 10 の (7)）。着く = 安定な平衡点の近くに落ち着いた（[`Settle`]）か、T で計画の行き先の点の群れ `near` の近く（周期的な動き）。
/// 着かない = それ以外（T でまだ動いている・打ち切り・無限へ）。初めの点で右辺が定義されない点は数えない。
/// 着かない点が [`PROBE_LATE`] を超えた所で止める（着かない式（ファン・デル・ポール）は、最初の [`PROBE_CHUNK`] 点ほどで決まる）
#[allow(clippy::too_many_arguments)]
fn probe_arrives(sys: &FlowSystem, home: [f64; 4], inner: f64, outer: f64, opt: &BasinOptions, limit: f64, eps2: f64, near: &Cloud<2>) -> bool {
    let n = PROBE_SIDE;
    let (cx, cy) = (0.5 * (home[0] + home[1]), 0.5 * (home[2] + home[3]));
    let (hx, hy) = (0.5 * (home[1] - home[0]), 0.5 * (home[3] - home[2]));
    let box_r = [cx - outer * hx, cx + outer * hx, cy - outer * hy, cy + outer * hy];
    let mut pts: Vec<Vec<f64>> = Vec::new();
    for j in 0..n {
        for i in 0..n {
            let (x, y) = pixel_center(box_r, n, n, i, j);
            if (x - cx).abs() > inner * hx || (y - cy).abs() > inner * hy {
                pts.push(if opt.swap { vec![y, x] } else { vec![x, y] });
            }
        }
    }
    // 散らした順（升を数の 0.618 倍ほどおきに。数と互いに素）にして、最初のひとまとまりで箱の全体を見る
    let m = pts.len();
    let step = ((0.618 * m as f64).round() as usize..m.max(2)).find(|&s| gcd(s, m) == 1).unwrap_or(1);
    let order: Vec<usize> = (0..m).map(|k| (k * step) % m).collect();
    let allowed = (PROBE_LATE * m as f64).floor() as usize;
    let fopt = FlowOptions::new(opt.t0, opt.t0 + opt.time, limit);
    let mut late = 0;
    for chunk in order.chunks(PROBE_CHUNK) {
        let starts: Vec<Vec<f64>> = chunk.iter().map(|&k| pts[k].clone()).collect();
        for (e, _) in settle_flow::<2>(sys, &starts, fopt, eps2) {
            let arrived = match e.stop {
                Stop::Asked => true,
                Stop::Reached => near.near(&e.state).is_some(),
                Stop::NotFinite if e.steps == 0 => continue,
                _ => false,
            };
            late += (!arrived) as usize;
        }
        if late > allowed {
            return false;
        }
    }
    true
}

fn gcd(a: usize, b: usize) -> usize {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

/// 1 段目の行き先の番号を、大きい順（同じくらいなら位置の順）に付け直す（番号を計画のまま使う計画。画像ごとには並べ直さないので、ここで決めた番号が色になる）
fn renumber<const D: usize>(dests: &mut Vec<Destination<D>>, cloud: &mut [([f64; D], usize)]) {
    let mut by: Vec<usize> = (0..dests.len()).collect();
    by.sort_by(|&a, &b| dests[b].pixels.cmp(&dests[a].pixels).then(a.cmp(&b)));
    same_size_by_position(&mut by, dests);
    let mut new_id = vec![0usize; dests.len()];
    for (k, &o) in by.iter().enumerate() {
        new_id[o] = k;
    }
    *dests = by.iter().map(|&o| dests[o].clone()).collect();
    for c in cloud.iter_mut() {
        c.1 = new_id[c.1];
    }
}

/// 点 `starts` を流し、安定な平衡点の近くに落ち着いた点は早く止める（1 段目。B8 の 4。[`Settle`]。`eps2` は ε₂）。
/// 点ごとの結果（止めた点は [`Stop::Asked`]）と、止めたなら落ち着く先の平衡点。時間に依る式では止めない
pub fn flow_until_settled(sys: &FlowSystem, starts: &[Vec<f64>], opt: FlowOptions, eps2: f64) -> Vec<(FlowEnd, Option<[f64; 2]>)> {
    settle_flow::<2>(sys, starts, opt, eps2)
}

/// [`flow_until_settled`] の、状態の数 `D` の形
fn settle_flow<const D: usize>(sys: &FlowSystem, starts: &[Vec<f64>], opt: FlowOptions, eps2: f64) -> Vec<(FlowEnd, Option<[f64; D]>)> {
    let st = Settle::<D>::new(sys, starts.len(), eps2, opt.limit).map(RefCell::new);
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
    reuse_2d(sys, prev, None, rect, w, h, opt)
}

/// [`basin_plan_home`] の計画の使い回し（[`basin_plan_reuse`] と同じ。表示範囲の代わりに設定の箱 `home` が同じなら使える。画面の拡大・移動によらない）
pub fn basin_plan_home_reuse(sys: &FlowSystem, prev: &BasinPlan, home: [f64; 4], rect: [f64; 4], w: usize, h: usize, opt: &BasinOptions) -> Option<BasinPlan> {
    reuse_2d(sys, prev, Some(home), rect, w, h, opt)
}

fn reuse_2d(sys: &FlowSystem, prev: &BasinPlan, home: Option<[f64; 4]>, rect: [f64; 4], w: usize, h: usize, opt: &BasinOptions) -> Option<BasinPlan> {
    let same_box = match home {
        Some(b) => prev.fixed && prev.home == b,
        None => !prev.fixed && prev.rect == rect,
    };
    // 広げた計画（文書 10 の (7)）は、止める箱も広げた倍率のもの。塗る倍率は前の計画のまま（止めたら計画を作り直して確かめ直す）
    let limit = if prev.reach > HOME_REACH { opt.limit.max(reach_limit(prev.home, prev.reach)) } else { opt.limit };
    let same = same_box && prev.opt.t0 == opt.t0 && prev.opt.time == opt.time && prev.opt.swap == opt.swap && prev.opt.limit == limit;
    if !same || opt.targets.is_some() || prev.opt.targets.is_some() || prev.dests.is_empty() || !autonomous(sys, 2) {
        return None;
    }
    let (dests, cloud) = moved_dests(sys, prev, prev.eps2(), limit)?;
    Some(BasinPlan { rect, w, h, dests, cloud, opt: BasinOptions { limit, ..opt.clone() }, ..prev.clone() })
}

/// 前の計画の行き先（全部が平衡点）を、今の式の平衡点へニュートン法で直す（[`basin_plan_reuse`]・[`basin_plan_3d_reuse`]）。
/// 点の群れは、行き先が動いた分だけずらす。どれかが直せない・2 つが同じ点になったら None
fn moved_dests<const D: usize>(sys: &FlowSystem, prev: &BasinPlan<D>, eps2: f64, limit: f64) -> Option<(Vec<Destination<D>>, Vec<([f64; D], usize)>)> {
    let mut moved: Vec<[f64; D]> = Vec::with_capacity(prev.dests.len());
    for d in &prev.dests {
        if !d.equilibrium {
            return None;
        }
        let p = equilibrium_near::<D>(sys.rhs, d.center, eps2, limit)?;
        if moved.iter().any(|q| dist(q, &p) <= eps2) {
            return None;
        }
        moved.push(p);
    }
    let dests = prev.dests.iter().zip(&moved).map(|(d, &p)| Destination { center: p, pixels: d.pixels, equilibrium: true }).collect();
    let cloud = prev.cloud.iter().map(|&(q, k)| (std::array::from_fn(|a| q[a] + (moved[k][a] - prev.dests[k].center[a])), k)).collect();
    Some((dests, cloud))
}

/// 点 `p` から始めたニュートン法で、安定な平衡点を探す（20 回まで。箱の外・遠くへ行った・安定でないなら None）
fn equilibrium_near<const D: usize>(rhs: &[Program], p: [f64; D], eps2: f64, limit: f64) -> Option<[f64; D]> {
    let mut q = p;
    let at = |q: &[f64; D]| -> Vec<Vec<f64>> { q.iter().map(|&v| vec![v]).collect() };
    let rhs_at = |c: &Vec<Vec<f64>>| {
        let cols: Vec<&[f64]> = c.iter().map(|v| &v[..]).collect();
        rhs_batch(rhs, &cols)
    };
    for _ in 0..20 {
        let c = at(&q);
        let f = rhs_at(&c);
        let j = jacobians(rhs, &c, &f, eps2)[0];
        let fr: Vec<f64> = f.iter().map(|v| v[0]).collect();
        let d = newton_step(&j, &fr, D)?;
        q = std::array::from_fn(|a| q[a] + d[a]);
        if !q.iter().all(|v| v.abs() < limit) || dist(&q, &p) > 100.0 * eps2 {
            return None;
        }
        if norm(&d[..D]) <= 1e-12 * q.iter().fold(eps2, |m, v| m.max(v.abs())) {
            let c = at(&q);
            let g = rhs_at(&c);
            let j = jacobians(rhs, &c, &g, eps2)[0];
            return stable(&j, D).then_some(q);
        }
    }
    None
}

/// 3 つの状態の式の断面の計画（文書 10 の SL9）: 行き先は、設定の箱 `home`（画面の軸の順 [横の最小, 最大, 奥の…, 縦の…]）を
/// 各軸 16 等分した粗い格子（[`SCOUT_POINTS`] 点）を T まで流してまとめる（安定な平衡点の近くで早く止める）。画面の範囲・断面の位置に
/// よらないので、全部の断面で同じ行き先・同じ番号になる。番号は 1 段目のまとまりの大きい順（大きさが同じくらいなら位置の順）。
/// ε₂ は設定の箱の対角線の 10⁻² 倍。画像は範囲 `rect` を `w` × `h` 画素、断面の縦の座標 `pos`。状態の成分 k は画面の軸 `order[k]`
#[allow(clippy::too_many_arguments)]
pub fn basin_plan_3d(sys: &FlowSystem, home: [f64; 6], order: [usize; 3], rect: [f64; 4], w: usize, h: usize, pos: f64, opt: &BasinOptions<3>) -> BasinPlan<3> {
    assert_eq!(sys.dims, 3);
    let diag = (home[1] - home[0]).hypot(home[3] - home[2]).hypot(home[5] - home[4]);
    let eps2 = 1e-2 * diag;
    let mut dests: Vec<Destination<3>> = Vec::new();
    let mut cloud: Vec<([f64; 3], usize)> = Vec::new();
    if let Some(list) = &opt.targets {
        for (k, &c) in list.iter().enumerate() {
            dests.push(Destination { center: c, pixels: 0, equilibrium: true });
            cloud.push((c, k));
        }
    } else {
        let n = (SCOUT_POINTS as f64).cbrt().round() as usize;
        let side = |a: usize, i: usize| home[2 * a] + (i as f64 + 0.5) * (home[2 * a + 1] - home[2 * a]) / n as f64;
        let mut starts: Vec<Vec<f64>> = Vec::with_capacity(n * n * n);
        for k in 0..n {
            for j in 0..n {
                for i in 0..n {
                    let s = [side(0, i), side(1, j), side(2, k)];
                    starts.push(order.iter().map(|&a| s[a]).collect());
                }
            }
        }
        let fopt = FlowOptions::new(opt.t0, opt.t0 + opt.time, opt.limit);
        let ends = settle_flow::<3>(sys, &starts, fopt, eps2);
        let mut finals: Vec<[f64; 3]> = Vec::new();
        let mut centers: Vec<[f64; 3]> = Vec::new();
        for (e, p_star) in &ends {
            let p = head::<3>(&e.state);
            if matches!(e.stop, Stop::Reached | Stop::Asked) {
                finals.push(p);
                centers.push(p_star.unwrap_or(p));
            }
        }
        let ids = cluster(&finals, eps2, (finals.len() / 2000).max(5));
        add_clusters(&finals, &centers, &ids, eps2, &mut dests, &mut cloud);
        // 番号を大きい順（同じくらいなら位置の順）に付け直す（断面ごとには並べ直さないので、ここで決めた番号が色になる）
        renumber(&mut dests, &mut cloud);
    }
    let home2 = [home[0], home[1], home[2], home[3]];
    BasinPlan { rect, w, h, opt: opt.clone(), dests, cloud, levels: LEVELS.to_vec(), order, pos, diag, home: home2, fixed: true, reach: HOME_REACH }
}

/// 3 つの状態の断面で、前の計画 `prev` の行き先を使い回す（SL9）。`exact` なら式・パラメータが同じ（画像だけが違う）ので行き先をそのまま、
/// でなければ（スライダーを動かしている間）今の式の平衡点へニュートン法で直す（B8 の 3 と同じ）。
/// 設定の箱・T・初期時刻・状態の並び・止める箱・行き先のリストのどれかが違う・直せないなら None（1 段目からやり直す）
#[allow(clippy::too_many_arguments)]
pub fn basin_plan_3d_reuse(
    sys: &FlowSystem, prev: &BasinPlan<3>, home: [f64; 6], order: [usize; 3], rect: [f64; 4], w: usize, h: usize, pos: f64, opt: &BasinOptions<3>, exact: bool,
) -> Option<BasinPlan<3>> {
    let diag = (home[1] - home[0]).hypot(home[3] - home[2]).hypot(home[5] - home[4]);
    let same = prev.diag == diag && prev.home == [home[0], home[1], home[2], home[3]] && prev.order == order && prev.opt == *opt && prev.levels == LEVELS;
    if !same || sys.dims != 3 {
        return None;
    }
    if exact {
        return Some(prev.with_image(rect, w, h, pos));
    }
    if opt.targets.is_some() || prev.dests.is_empty() || !autonomous(sys, 3) {
        return None;
    }
    let (dests, cloud) = moved_dests(sys, prev, 1e-2 * diag, opt.limit)?;
    Some(BasinPlan { rect, w, h, opt: opt.clone(), dests, cloud, levels: prev.levels.clone(), order, pos, diag, home: prev.home, fixed: true, reach: prev.reach })
}

/// 画像の行 `rows` だけを求める（画素ごとの答え。行ごと、下の行から）。帯に分けて計算するとき、Worker ごとに呼ぶ。
/// 写すかの判定に上下の行の画素が要るので、上下 [`BasinPlan::halo`] 行も求め、返すのは `rows` の分だけ
pub fn basin_rows<const D: usize>(sys: &FlowSystem, plan: &BasinPlan<D>, rows: Range<usize>) -> Vec<PixelEnd> {
    assert_eq!(sys.dims, D);
    let (w, h) = (plan.w, plan.h);
    let r0 = rows.start.min(h);
    let r1 = rows.end.min(h).max(r0);
    if r0 == r1 {
        return Vec::new();
    }
    let cloud = Cloud::<D>::from_points(plan.eps2(), &plan.cloud);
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
                if plan.outside(i, j) {
                    ends[at(i, j)] = Some(PixelEnd::Outside);
                    continue;
                }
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
pub fn basin_finish<const D: usize>(plan: &BasinPlan<D>, ends: &[PixelEnd]) -> BasinResult<D> {
    basin_finish_checked(None, plan, ends)
}

/// [`basin_finish`] の、新しく見つかった行き先を式 `sys` で確かめる形（番号を計画のまま使う計画（[`BasinPlan::fixed`]）で、時間に依らない式のとき。
/// VW5 の後の直し）: 計画に無いまとまり（T までに計画の行き先の近くに入らなかった画素の最後の状態）のうち、平衡点に見えるものは
/// そこからニュートン法で安定な平衡点を探し、見つかればその点を行き先の中心にし（計画の行き先の 5 ε₂ 以内ならまとめる）、見つからなければ
/// 「T までに着かない」（その他。[`BasinResult::late`]）にする。周期的な動きに見えるまとまりは、中心が設定の箱の外なら「T までに着かない」。
/// 設定の箱から遠い所（ファン・デル・ポールの $\lvert x\rvert \approx 10$ など）は T の間に着かず、ゆっくり動いている途中の点が
/// 偽の行き先（「(−7.06, 0.144) の近く」など）になっていた
pub fn basin_finish_checked<const D: usize>(sys: Option<&FlowSystem>, plan: &BasinPlan<D>, ends: &[PixelEnd]) -> BasinResult<D> {
    let (w, h, rect) = (plan.w, plan.h, plan.rect);
    let n = w * h;
    assert_eq!(ends.len(), n);
    let opt = &plan.opt;
    let diag = plan.diag;
    // eps は行き先の名前で 0 とみなす大きさ
    let (eps, eps2) = (1e-3 * diag, 1e-2 * diag);
    let mut raster = Raster::new(RasterKind::Class, rect, w, h, 2);
    let mut dests = plan.dests.clone();
    let cloud = Cloud::<D>::from_points(eps2, &plan.cloud);

    let (mut escaped, mut truncated, mut other, mut undefined, mut outside, mut late) = (0, 0, 0, 0, 0, 0);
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
            PixelEnd::Outside => outside += 1,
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
    let finals: Vec<[f64; D]> = left.iter().map(|&i| if let PixelEnd::Left(s) = ends[i] { head(&s) } else { [f64::NAN; D] }).collect();
    if let Some(list) = &opt.targets {
        // 最後の状態から eps2 以内の、いちばん近い行き先（無ければ、その他）
        for (r, &i) in left.iter().enumerate() {
            let p = finals[r];
            dest_of[i] = list
                .iter()
                .enumerate()
                .map(|(k, q)| (k, dist(q, &p)))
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
            } else if let Some(k) = cloud.near(&finals[r]) {
                k as i32
            } else {
                let p = finals[r];
                dests.iter().enumerate().min_by(|a, b| dist(&a.1.center, &p).total_cmp(&dist(&b.1.center, &p))).map_or(-1, |(k, _)| k as i32)
            };
        }
        // 1 段目と同じ行き先（中心が eps2 以内）なら、1 つにまとめる。番号を計画のまま使う計画（3 つの状態の断面（SL9）・設定の箱で決めた
        // 2 つの状態）は、計画の平衡点の 5 ε₂ 以内もまとめる（ゆっくり回りながら近づく点が T までに入らず、少し手前に別のまとまりを作る。
        // 粗い格子の群れは画像の画素より疎らなので、断面・画面ごとに番号の増えた行き先が出ていた）
        let reach = |dests: &[Destination<D>], j: usize| if plan.fixed && dests[j].equilibrium { 5.0 * eps2 } else { eps2 };
        // 新しいまとまりを式で確かめる（basin_finish_checked）。−1 は「T までに着かない」
        let check = sys.filter(|s| plan.fixed && s.dims == D && autonomous(s, D));
        let mut same: Vec<i64> = (0..dests.len() as i64).collect();
        for k in before..dests.len() {
            if let Some(j) = (0..before).find(|&j| dist(&dests[j].center, &dests[k].center) <= reach(&dests, j)) {
                same[k] = j as i64;
                continue;
            }
            let Some(sys) = check else { continue };
            if dests[k].equilibrium {
                match equilibrium_near::<D>(sys.rhs, dests[k].center, eps2, opt.limit) {
                    Some(p) => {
                        dests[k].center = p;
                        if let Some(j) = (0..before).find(|&j| dist(&dests[j].center, &p) <= reach(&dests, j)) {
                            same[k] = j as i64;
                        }
                    }
                    None => same[k] = -1,
                }
            } else {
                let c = dests[k].center;
                let b = &plan.home;
                let inside = |v: f64, lo: f64, hi: f64| lo <= v && v <= hi;
                // 中心は状態の座標。画面の軸の順に直して設定の箱と比べる
                let mut s = [0.0; 3];
                for a in 0..D {
                    s[plan.order[a]] = c[a];
                }
                if !(inside(s[0], b[0], b[1]) && inside(s[1], b[2], b[3])) {
                    same[k] = -1;
                }
            }
        }
        for d in dest_of.iter_mut().filter(|d| **d >= 0) {
            *d = same[*d as usize] as i32;
            if *d < 0 {
                late += 1;
            }
        }
    }
    for d in &mut dests {
        d.pixels = 0;
    }
    for &d in dest_of.iter().filter(|d| **d >= 0) {
        dests[d as usize].pixels += 1;
    }
    // 自動は大きい順に番号を付け直し、画素の無い行き先を落とす（リストは書いた順のまま）。
    // 番号を計画のまま使う計画（3 つの状態の断面（SL9）・設定の箱で決めた 2 つの状態）は、計画の行き先を計画の番号のまま（断面・画面どうしで
    // 同じ番号）にし、この画像で新しく見つかった行き先だけを後ろに大きい順に
    if opt.targets.is_none() {
        let mut order: Vec<usize>;
        if plan.fixed {
            let base = plan.dests.len();
            order = (0..base).collect();
            let mut extra: Vec<usize> = (base..dests.len()).filter(|&k| dests[k].pixels > 0).collect();
            extra.sort_by(|&a, &b| dests[b].pixels.cmp(&dests[a].pixels).then(a.cmp(&b)));
            order.extend(extra);
        } else {
            order = (0..dests.len()).filter(|&k| dests[k].pixels > 0).collect();
            order.sort_by(|&a, &b| dests[b].pixels.cmp(&dests[a].pixels).then(a.cmp(&b)));
            same_size_by_position(&mut order, &dests);
        }
        let mut new_id = vec![-1i32; dests.len()];
        for (k, &o) in order.iter().enumerate() {
            new_id[o] = k as i32;
        }
        for d in dest_of.iter_mut().filter(|d| **d >= 0) {
            *d = new_id[*d as usize];
        }
        dests = order.iter().map(|&o| dests[o].clone()).collect();
    }

    // 行き先ごとの画像の番号（= 色）。設定の箱で決めた 2 つの状態の計画を式で確かめたときは、計画に無い平衡点・9 つ目からの平衡点も
    // 位置で決めた色で塗る（文書 10 の (7)）
    let cycle = D == 2 && opt.targets.is_none() && sys.is_some_and(|s| plan.fixed && s.dims == D && autonomous(s, D));
    let class_of = class_numbers(plan, &dests, cycle);
    let cycled = (MAX_CLASSES..dests.len()).filter(|&k| class_of[k] != OTHER).count();

    // 画像: 番号と、行き先の近くに入るまでの時間 / T（周期的な動きは 0）
    for (i, e) in ends.iter().enumerate() {
        let k = dest_of[i];
        let c = if k < 0 { OTHER } else { class_of[k as usize] };
        let (class, time) = match *e {
            PixelEnd::Copied | PixelEnd::Undefined | PixelEnd::Outside => continue,
            PixelEnd::Escaped => (ESCAPED, 0.0),
            PixelEnd::Truncated => (TRUNCATED, 0.0),
            PixelEnd::Hit(..) | PixelEnd::Left(..) if c == OTHER => {
                other += 1;
                (OTHER, 0.0)
            }
            PixelEnd::Hit(..) | PixelEnd::Left(..) if !dests[k as usize].equilibrium => (c, 0.0),
            PixelEnd::Hit(_, t) => (c, ((t - opt.t0) / opt.time).clamp(0.0, 1.0)),
            PixelEnd::Left(_) => (c, 1.0),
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
        .map(|d| {
            if !d.equilibrium {
                "周期的な動き".to_string()
            } else if D == 2 {
                format!("{} の近く", point_text([d.center[0], d.center[1]], opt.swap, eps))
            } else {
                format!("{} の近く", point_text_in(&d.center, &(0..D).collect::<Vec<_>>(), eps))
            }
        })
        .collect();
    BasinResult { raster, dests, dest_of, class_of, escaped, truncated, other, undefined, outside, late, cycled }
}

/// 行き先ごとの画像の番号（= 色。[`BasinResult::class_of`]）。ふつうは 8 つ目までが番号のまま、9 つ目からは「その他」（[`OTHER`]。薄い灰）。
/// `cycle`（設定の箱で決めた 2 つの状態の計画を式で確かめたとき。文書 10 の (7)）なら、計画の行き先（8 つ目まで）は番号のまま、
/// 計画に無い行き先と 9 つ目からの行き先のうち平衡点のものは、位置で決めた色（[`MAX_CLASSES`] + 色の番号）にする:
/// 計画の平衡点どうしのいちばん近い距離 $s$ の格子で、中心 $c$ の $\operatorname{round}(c_1/s) + 3\operatorname{round}(c_2/s)$ を、計画が使っていない色の数
/// （2 色より少なければ 8）で割った余り。画面によらず同じ行き先は同じ色で、振り子の谷 $x = 2\pi k$ は $k$ の順に色が並ぶ（隣の帯は違う色）。
/// 前は画像ごとの大きい順の番号で、9 つ目からは薄い灰だった（振り子を縮小すると遠い谷の帯が薄い灰）
fn class_numbers<const D: usize>(plan: &BasinPlan<D>, dests: &[Destination<D>], cycle: bool) -> Vec<f32> {
    let base = plan.dests.len();
    let eq: Vec<&[f64; D]> = plan.dests.iter().filter(|d| d.equilibrium).map(|d| &d.center).collect();
    let mut s = f64::INFINITY;
    for a in 0..eq.len() {
        for b in a + 1..eq.len() {
            s = s.min(dist(eq[a], eq[b]));
        }
    }
    if !(s.is_finite() && s > 0.0) {
        s = 10.0 * plan.eps2();
    }
    let free = MAX_CLASSES.saturating_sub(base);
    (0..dests.len())
        .map(|k| {
            if cycle && k >= base.min(MAX_CLASSES) && dests[k].equilibrium {
                let c = &dests[k].center;
                let l = (c[0] / s).round() as i64 + 3 * (c[1] / s).round() as i64;
                // 空いている色が 1 色だけなら、隣の帯が同じ色になるので 8 色全部でくり返す
                let idx = if free >= 2 { base + l.rem_euclid(free as i64) as usize } else { l.rem_euclid(MAX_CLASSES as i64) as usize };
                (MAX_CLASSES + idx) as f32
            } else if k < MAX_CLASSES {
                k as f32
            } else {
                OTHER
            }
        })
        .collect()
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
fn same_size_by_position<const D: usize>(order: &mut [usize], dests: &[Destination<D>]) {
    let mut start = 0;
    while start < order.len() {
        let big = dests[order[start]].pixels as f64;
        let end = start + order[start..].iter().take_while(|&&k| dests[k].pixels as f64 >= (1.0 - SAME_SIZE) * big).count();
        order[start..end].sort_by(|&a, &b| {
            let (p, q) = (&dests[a].center, &dests[b].center);
            let mut o = p[0].total_cmp(&q[0]).then(p[1].total_cmp(&q[1]));
            for k in 2..D {
                o = o.then(p[k].total_cmp(&q[k]));
            }
            o
        });
        start = end;
    }
}

/// 同じくらいの大きさとみなす差（割合）
const SAME_SIZE: f64 = 0.05;

/// まとめた点（`ids` は [`cluster`] の番号）を行き先にして `dests` の後ろに足し、点を `cloud` に入れる（番号は `dests` の番号）。
/// 行き先の中心は `centers`（点ごとの、中心に使う点。ふつうは `pts` と同じ）の重心。
/// 平衡点か: まとまりの点の重心からの広がりが `eps2` の 10 倍より小さい
fn add_clusters<const D: usize>(pts: &[[f64; D]], centers_of: &[[f64; D]], ids: &[i32], eps2: f64, dests: &mut Vec<Destination<D>>, cloud: &mut Vec<([f64; D], usize)>) {
    let base = dests.len();
    let count = ids.iter().filter(|&&c| c >= 0).map(|&c| c as usize + 1).max().unwrap_or(0);
    let mut sum = vec![[0.0f64; D]; count];
    let mut num = vec![0usize; count];
    for (p, &c) in centers_of.iter().zip(ids) {
        if c >= 0 {
            for a in 0..D {
                sum[c as usize][a] += p[a];
            }
            num[c as usize] += 1;
        }
    }
    let centers: Vec<[f64; D]> = sum.iter().zip(&num).map(|(s, &m)| std::array::from_fn(|a| s[a] / m as f64)).collect();
    let mut spread = vec![0.0f64; count];
    for (p, &c) in pts.iter().zip(ids) {
        if c >= 0 {
            let q = centers[c as usize];
            spread[c as usize] = spread[c as usize].max(dist(p, &q));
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

/// 状態の点を、成分 `order[0]`, `order[1]`, … の順の文字にする（[`point_text`] の一般の形。3 つの状態の断面の行き先の名前。SL9）
pub fn point_text_in(p: &[f64], order: &[usize], tiny: f64) -> String {
    format!("({})", order.iter().map(|&k| num(p[k], tiny)).collect::<Vec<_>>().join(", "))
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
/// 芯でない点は `eps` 以内に芯があればそのまとまりに入れる。まとまりの番号は大きい順に 0, 1, …、どこにも入らない点（と有限でない点）は −1。
/// 点は `D` 次元（2 か 3。SL9）
pub fn cluster<const D: usize>(pts: &[[f64; D]], eps: f64, min_pts: usize) -> Vec<i32> {
    let n = pts.len();
    let mut out = vec![-1i32; n];
    if n == 0 || !(eps > 0.0) {
        return out;
    }
    // 升の 1 辺は eps/√D（同じ升の 2 点は eps 以内）。eps 以内の点は、となり 2 升まで（2 次元は 5 × 5、3 次元は 5 × 5 × 5）
    let cs = if D == 2 { eps / std::f64::consts::SQRT_2 } else { eps / (D as f64).sqrt() };
    let key = |p: &[f64; D]| -> [i64; D] { std::array::from_fn(|a| (p[a] / cs).floor() as i64) };
    let mut cells: HashMap<[i64; D], Vec<usize>> = HashMap::new();
    for (i, p) in pts.iter().enumerate() {
        if p.iter().all(|v| v.is_finite()) {
            cells.entry(key(p)).or_default().push(i);
        }
    }
    let near = |i: usize, j: usize| {
        let (a, b) = (&pts[i], &pts[j]);
        let mut d2 = (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2);
        for k in 2..D {
            d2 += (a[k] - b[k]).powi(2);
        }
        d2 <= eps * eps
    };
    // となりの升のずれ（−2〜2。辞書の順: 最初の軸が外側）
    let offsets: Vec<[i64; D]> = (0..5usize.pow(D as u32))
        .map(|m| {
            let mut o = [0i64; D];
            let mut r = m;
            for a in (0..D).rev() {
                o[a] = (r % 5) as i64 - 2;
                r /= 5;
            }
            o
        })
        .collect();
    let shift = |c: &[i64; D], o: &[i64; D]| -> [i64; D] { std::array::from_fn(|a| c[a] + o[a]) };
    // 芯
    let mut core = vec![false; n];
    for (c, members) in &cells {
        if members.len() >= min_pts {
            for &i in members {
                core[i] = true;
            }
            continue;
        }
        for &i in members {
            let mut count = 0;
            'look: for o in &offsets {
                if let Some(m) = cells.get(&shift(c, o)) {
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
    let cores: HashMap<[i64; D], Vec<usize>> =
        cells.iter().map(|(k, m)| (*k, m.iter().copied().filter(|&i| core[i]).collect::<Vec<_>>())).filter(|(_, m): &(_, Vec<usize>)| !m.is_empty()).collect();
    let mut keys: Vec<[i64; D]> = cores.keys().copied().collect();
    keys.sort();
    for c in &keys {
        let m = &cores[c];
        for &i in &m[1..] {
            let (a, b) = (find(&mut parent, m[0]), find(&mut parent, i));
            parent[a] = b;
        }
        for o in &offsets {
            // 組を 1 回だけ見る（辞書の順で後ろの升だけ）
            if *o <= [0; D] {
                continue;
            }
            let Some(other) = cores.get(&shift(c, o)) else { continue };
            if find(&mut parent, m[0]) == find(&mut parent, other[0]) {
                continue;
            }
            if m.iter().any(|&i| other.iter().any(|&j| near(i, j))) {
                let (a, b) = (find(&mut parent, m[0]), find(&mut parent, other[0]));
                parent[a] = b;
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
    for (c, members) in &cells {
        for &i in members.iter().filter(|&&i| !core[i]) {
            for o in &offsets {
                if let Some(m) = cores.get(&shift(c, o)) {
                    if let Some(&j) = m.iter().find(|&&j| near(i, j)) {
                        root[i] = root[j];
                        break;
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
