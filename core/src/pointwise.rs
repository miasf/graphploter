//! 点ごとの極限（文書 2 `docs/plan-analysis.md` の X7。D14・D15）。
//!
//! 極限の中身か近づく先が、束縛していない座標（表示中の x, y など）を使うと、極限は座標ごとに 1 つの数になる:
//! $\lim_{h\to0} \frac{\sin(x+h) - \sin x}{h}$ は $x$ の関数 $\cos x$。これを、式の命令列の 1 つの命令
//! （`eval.rs` の `Op::Limit`）にして、座標の関数として描く。
//!
//! 1 回の計算で $n$ 点を頼まれたら、点ごとに近づく先 $a_i$ を計算し、1 変数の極限（`limit.rs` の `analyze`・数列の極限）が使う
//! 標本の位置 $a_i \pm h_k$（数列なら添字の表）を **すべての点ぶんまとめて 1 回の `eval_batch`** で計算してから、点ごとに判定だけをする。
//! 判定が表に無い位置を頼んだら、その点だけ直接計算する。
//!
//! 極限が有限ならその値、それ以外（$\pm\infty$・振動・左右が違う・判定できない）は NaN（描かない点）。
//! 理由は [`count`] で格子の点ごとに数え、説明に出す（「極限が無い点 40 個・判定できない点 12 個」）。
//!
//! 区間演算・GPU の式には対応しない（この命令を含む式は `supports_interval` が偽。陰関数・GPU の道は今の決まりでメッシュに回る）。
//! 同じ点を何度も頼まれる（実数で計算できなかった塊を複素数で計算し直す・細分で同じ点を見る）ので、結果を点の座標で覚えておく。
//!
//! 座標を使う入れ子の …（$x^{x^{\cdots}}$・$\sqrt{x + \sqrt{x + \cdots}}$。文書 19 の EL4）も同じ命令にする（中身が `#nest`）。
//! 点ごとに座標を入れた入れ子（[`crate::nest::Nest`]）で段の値を前から続けて計算し、数列の極限の判定に渡す。
//! 周期 $p \le 4$ でくり返す点は値を覚えておき（[`Point::Cycle`]）、[`nest_summary`] が点線の枝と、収束する範囲の文を作る（D12）。
//! 段 $m$ を選んだ行（D13）は、極限でなく $m$ 段で打ち切った値を返す。
//!
//! 座標を含む ∞ の積（$x\prod_{k\ge1}(1 - \frac{x^2}{k^2\pi^2})$。文書 19 の EL11・D19・D20）も同じ命令にする（中身が `#prodinf`）。
//! 点ごとに座標を入れた項で定数の行と同じ ∞ の積の道（[`crate::product::PointProduct`]）を通し、値（0 の項のある点は 0）か、
//! 描かない理由（[`Point::NotToOne`]・[`Point::ToInfinity`]・[`Point::ToZero`]・[`Point::TooLarge`]。0 に発散する点も描かない。D20）を返す。
//! 説明は [`product_note`]（理由ごとの範囲と数）。
//!
//! 折れ目・跳びの位置を式で書けない積分（$\int_0^1 \mathbf 1_{[0,x]}(f(s))\,ds$。#378）も同じ命令にする（[`integral`]）。

use crate::adaptive::HashMap;
use crate::eval::Program;
use crate::limit::{self, Outcome};
use num_complex::Complex64 as C;
use std::cell::{Cell, RefCell};
use std::sync::{Mutex, MutexGuard};

pub mod integral;
pub(crate) mod mend;
pub(crate) mod quotient;
pub mod ranged;
pub mod series;

/// 展開した式の中の、点ごとの多変数の極限の節の名前（文書 2 の X0・X7 の 5。`Expr::Binder { op: OP_MULTI, var: 1 つ目の変数,
/// args: 近づく先の成分, body: 2 つ目以降の変数の `parser::MLIM_INNER` の節 }`）
pub const OP_MULTI: &str = "#pointwise_mlim";

/// 点ごとの多変数の極限の曲面の、最初の格子の 1 辺の分け方の上限（1 辺 25 点。計画 X7 の 5 の「1 辺 24 点の格子まで」）。
/// 1 点ごとに経路 16 本の極限を求める（1 変数の極限の 16 倍ほどの計算）
pub const MULTI_SURFACE_N: usize = 24;

/// 展開した式の中の、点ごとの極限の節の名前（`Expr::Binder { op: OP, var: 極限の変数, args: [近づく先, 向き, 数列か (0/1), 初めの添字], body: 中身 }`）。
/// `#` で始まるので、入力からは書けない
pub const OP: &str = "#pointwise_lim";

/// 2 つ以上の座標を使う点ごとの極限の曲面（$z = \lim_{h\to0} \frac{(x+h)^2 y - x^2 y}{h}$）の、最初の格子の 1 辺の分け方の上限
/// （1 辺 41 点。計画の時間の目安と同じ格子）。1 点ごとに極限を求める（画面の WASM で 1 点 0.1 ms ほど）ので、
/// 画面の既定の細かさのままでは 1 万点を超え、2 秒ほどかかった。なめらかでない所は、止まった後の細分で細かくなる
pub const SURFACE_N: usize = 40;

/// 陽関数の曲面の最初の格子の 1 辺の分け方（[`SURFACE_N`]）。点ごとの極限が 1 つの座標しか使わない式・使わない式は `n` のまま
pub fn surface_resolution(prog: &Program, n: usize) -> usize {
    if prog.pointwise_multi() {
        n.min(MULTI_SURFACE_N)
    } else if prog.pointwise_coords() >= 2 {
        n.min(SURFACE_N)
    } else {
        n
    }
}

/// 入れ子の … の曲線の点（格子・細分）で、添字 4,096 までで値が出なかった点を調べ直す添字の上限（境目を詰めるときは $2^{20}$）。
/// 収束の遅い境目のすぐそば（$x^{x^{\cdots}}$ の $x = e^{-e}$ から 10⁻⁴ ほど）では、1 点で数十万段の計算になり、
/// 曲線を細かくする点が境目に寄るたびに 0.1 秒ずつかかった（$2^{16}$ で、止まった後の 1 枚が 186 ms。$2^{14}$ で 67 ms）。
/// 描かない点が境目のそばに少し増えるだけで、範囲の文は詰めた境目で出す
const NEST_CURVE_LAST: usize = 1 << 14;

/// 番号が進む入れ子（C。ラマヌジャンの根号の x の版）の点を調べる添字の上限。段の数 m の値に m 段かかるので、
/// 判定の見る段（倍々の添字と、終わりの続く 24 個など）を全部で数万段にする（C の入れ子は速く収束するものが多い）
const NEST_PROGRESSIVE_LAST: usize = 1 << 10;

/// 覚えておく点の数の上限（超えたら忘れて覚え直す）
const MEMO_LIMIT: usize = 1 << 17;
/// 覚える点の座標の数の上限（点の鍵は座標のビット。これより多い座標を使う極限は覚えない）
const MEMO_ARGS: usize = 4;

/// 1 つの点の結果
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Point {
    /// 有限の極限
    Value(f64),
    /// 入れ子の … の点: 中立の不動点への、とても遅い収束（不動点の道。`error` は段 `step` の値と極限の差。計画 `docs/plan-bugfix.md` の 2.4）
    Slow { value: f64, step: u32, error: f64 },
    /// 有限の極限が無い（±∞・振動・左右の極限が違う）
    NoLimit,
    /// 判定できない
    Unknown,
    /// 近づく先が実数にならない（∞・複素数・定義されない）
    BadTarget,
    /// 入れ子の … の点（文書 19 の EL4）: 周期 p（2〜4）でくり返す値（小さい順。最初の p 個）
    Cycle([f64; 4], u8),
    /// 入れ子の … の点: ±∞ に発散（真なら +∞）
    Infinite(bool),
    /// 入れ子の … の点: 段の値が実数にならない（∞ の積の点（文書 19 の EL11）: 項が実数にならない）
    NotReal,
    /// ∞ の積の点（文書 19 の EL11）: 項が 1 に近づかない
    NotToOne,
    /// ∞ の積の点: ∞ に発散（項の対数の和が +∞ に発散）
    ToInfinity,
    /// ∞ の積の点: 0 に発散（項の対数の和が −∞ に発散。0 を描くと「積が 0」と読めるので描かない。D20）
    ToZero,
    /// ∞ の積の点: 値が f64 で表せないほど大きい
    TooLarge,
}

impl Point {
    /// 描く値。点線の枝を選んでいる間（[`BRANCH`]）は、その枝の値（ほかの点は NaN）
    fn value(self) -> f64 {
        match (self, BRANCH.with(Cell::get)) {
            (Point::Value(v) | Point::Slow { value: v, .. }, None) => v,
            (Point::Cycle(values, p), Some(k)) if k < usize::from(p) => values[k],
            _ => f64::NAN,
        }
    }

    /// 描かない理由の強さ（1 つの点に極限が 2 つ以上あるとき、強いほうで数える）
    fn rank(self) -> u8 {
        match self {
            Point::Value(_) | Point::Slow { .. } => 0,
            Point::Unknown => 1,
            Point::BadTarget | Point::NotReal => 2,
            Point::NoLimit | Point::Cycle(..) | Point::Infinite(_) | Point::NotToOne | Point::ToInfinity | Point::ToZero | Point::TooLarge => 3,
        }
    }
}

/// 点ごとの極限の命令。`body` の入力は [座標…, 極限の変数]、`target` の入力は [座標…]
pub struct PointwiseLimit {
    body: Program,
    target: Program,
    /// 多変数の極限（文書 2 の X0）の近づく先（変数ごと。`body` の入力は [座標…, 極限の変数…]）。1 変数の極限では空
    targets: Vec<Program>,
    /// 向き（0 両側、1 右から、−1 左から）
    side: i8,
    /// 数列の極限か（自然数の添字で n → ∞）
    sequence: bool,
    /// 数列の初めの添字
    start: f64,
    /// 近づく先が座標によらない（式に書いた ±∞ を使ってよい。座標によって ∞ になる所は「近づく先が実数にならない点」）
    fixed_target: bool,
    /// 入れ子の …（文書 19 の EL4）: 座標を入れる前の入れ子と、選んだ段（D13。None なら極限）。ほかの極限では None
    nest: Option<(crate::nest::Nest, Option<f64>)>,
    /// 入れ子の … の式の鍵（展開した文脈・種・前置きとパラメータの値。詰めた境目を覚える。[`nest_summary`]）
    nest_key: String,
    /// 座標を含む ∞ の積（文書 19 の EL11）。ほかの極限では None
    product: Option<crate::product::PointProduct>,
    /// 座標を含む、項の多い有限の Σ・Π（BF17。[`series`]）。ほかの極限では None
    series: Option<series::PointSeries>,
    /// 折れ目・跳びを点ごとに探して積む積分（#378。[`integral`]）。ほかの極限では None
    integral: Option<integral::PointIntegral>,
    /// 範囲に座標の入る Σ・Π（文書 36 の RG3。[`ranged`]）。ほかの極限では None
    ranged: Option<ranged::RangedSum>,
    /// 差分の割り算の極限を、微分した式の比で求める道（[`quotient`]）。作れない式では None
    quotient: Option<quotient::Quotient>,
    /// 求めた点の結果（座標のビット → 結果）。式の命令列（`Program`）は、ほかのスレッドと分け合えるように（`Sync`）しておく
    /// （`core/tests/shape.rs` などがスレッドに分けて計算する）ので、`RefCell` でなく `Mutex`。
    /// 真偽は、入れ子の … の点を境目を詰めている間（[`DEEP`]）に深く調べた結果か
    memo: Mutex<HashMap<[u64; MEMO_ARGS], (Point, bool)>>,
}

impl std::fmt::Debug for PointwiseLimit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PointwiseLimit").field("side", &self.side).field("sequence", &self.sequence).finish_non_exhaustive()
    }
}

thread_local! {
    /// 数えている間（[`count`]）だけ Some: 一番外の点ごとの極限の命令が、呼ばれるたびに（命令, 点ごとの結果）を足す
    static LOG: RefCell<Option<Vec<(usize, Vec<Point>)>>> = const { RefCell::new(None) };
    /// 点線の枝を作っている間（[`nest_summary`]）だけ Some(k): 周期でくり返す点は小さいほうから k 番目の値、ほかの点は NaN を返す
    static BRANCH: Cell<Option<usize>> = const { Cell::new(None) };
    /// 境目を詰めている間（[`nest_summary`]）だけ真: 入れ子の … の点を添字 $2^{20}$ まで調べる（曲線の点は [`NEST_CURVE_LAST`] まで）
    static DEEP: Cell<bool> = const { Cell::new(false) };
    /// 詰めた境目（入れ子の式の鍵 → 境目）。新しい順に 8 個まで
    static CUTS: RefCell<Vec<(String, Vec<Cut>)>> = const { RefCell::new(Vec::new()) };
    /// 点ごとの極限の中で、さらに点ごとの極限を計算している深さ（中の命令の結果は数えない）
    static DEPTH: Cell<usize> = const { Cell::new(0) };
}

/// 途中で止めた頼みの点の値。0 では、陰関数 F = 0 のどの点も解に見えて、面の解を探し始める
const PAUSED_VALUE: f64 = 1234.5;

impl PointwiseLimit {
    /// `body` は [座標…, 極限の変数]、`target` は [座標…] の式。座標の数はどちらも同じ
    pub(crate) fn new(body: Program, target: Program, side: i8, sequence: bool, start: f64) -> PointwiseLimit {
        let fixed_target = (0..target.vars().len()).all(|k| !target.uses_var_index(k));
        PointwiseLimit {
            body,
            target,
            targets: Vec::new(),
            side,
            sequence,
            start,
            fixed_target,
            nest: None,
            nest_key: String::new(),
            product: None,
            series: None,
            integral: None,
            ranged: None,
            quotient: None,
            memo: Mutex::new(HashMap::default()),
        }
    }

    /// 差分の割り算として求める道を付ける（[`quotient`]）
    pub(crate) fn with_quotient(mut self, quotient: Option<quotient::Quotient>) -> PointwiseLimit {
        self.quotient = quotient;
        self
    }

    /// 座標を含む ∞ の積（文書 19 の EL11）。`product` の命令列の最初の変数は座標（`target` と同じ並び）
    pub(crate) fn new_product(product: crate::product::PointProduct, target: Program) -> PointwiseLimit {
        let mut limit = PointwiseLimit::new(target.clone(), target, 0, true, 1.0);
        limit.product = Some(product);
        limit
    }

    /// 座標を含む、項の多い有限の Σ・Π（BF17）。`series` の命令列の最初の変数は座標（`target` と同じ並び）
    pub(crate) fn new_series(series: series::PointSeries, target: Program) -> PointwiseLimit {
        let mut limit = PointwiseLimit::new(target.clone(), target, 0, true, 1.0);
        limit.series = Some(series);
        limit
    }

    /// 折れ目・跳びを点ごとに探して積む積分（#378）。命令列の最初の変数は座標（`target` と同じ並び）
    pub(crate) fn new_integral(integral: integral::PointIntegral, target: Program) -> PointwiseLimit {
        let mut limit = PointwiseLimit::new(target.clone(), target, 0, true, 1.0);
        limit.integral = Some(integral);
        limit
    }

    /// 範囲に座標の入る Σ・Π（文書 36 の RG3）。命令列の最初の変数は座標（`target` と同じ並び）
    pub(crate) fn new_ranged(sum: ranged::RangedSum, target: Program) -> PointwiseLimit {
        let mut limit = PointwiseLimit::new(target.clone(), target, 0, true, 1.0);
        limit.ranged = Some(sum);
        limit
    }

    /// 項の多い有限の Σ・Π か、点ごとに積む積分の命令か（極限でないので、点ごとの極限の説明を出さない）
    pub(crate) fn is_series(&self) -> bool {
        self.series.is_some() || self.integral.is_some() || self.ranged.is_some()
    }

    /// 範囲に座標の入る Σ・Π の命令か（1 点の値が軽い）
    pub(crate) fn is_ranged(&self) -> bool {
        self.ranged.is_some()
    }

    /// 座標を含む ∞ の積の命令か
    pub(crate) fn is_product(&self) -> bool {
        self.product.is_some()
    }

    /// 入れ子の …（文書 19 の EL4）。`nest` の命令列の最初の変数は座標（`target` と同じ並び）。`stage` は選んだ段（D13。None なら極限）
    pub(crate) fn new_nest(nest: crate::nest::Nest, target: Program, stage: Option<f64>, key: String) -> PointwiseLimit {
        let mut limit = PointwiseLimit::new(target.clone(), target, 0, true, 1.0);
        limit.nest = Some((nest, stage));
        limit.nest_key = key;
        limit
    }

    /// 入れ子の … の式の鍵（ほかの極限では空）
    pub(crate) fn nest_key(&self) -> &str {
        &self.nest_key
    }

    /// 入れ子の … の命令か
    pub(crate) fn is_nest(&self) -> bool {
        self.nest.is_some()
    }

    /// 多変数の極限（文書 2 の X0）。`body` は [座標…, 極限の変数…]、`targets` は変数ごとの近づく先（[座標…] の式）
    pub(crate) fn new_multi(body: Program, targets: Vec<Program>) -> PointwiseLimit {
        let target = targets[0].clone();
        PointwiseLimit {
            body,
            target,
            targets,
            side: 0,
            sequence: false,
            start: 1.0,
            fixed_target: false,
            nest: None,
            nest_key: String::new(),
            product: None,
            series: None,
            integral: None,
            ranged: None,
            quotient: None,
            memo: Mutex::new(HashMap::default()),
        }
    }

    /// 多変数の極限か
    pub(crate) fn is_multi(&self) -> bool {
        !self.targets.is_empty()
    }

    /// 求めた点の結果の表（ほかのスレッドが計算中にパニックしても、表は使える）
    fn memo(&self) -> MutexGuard<'_, HashMap<[u64; MEMO_ARGS], (Point, bool)>> {
        self.memo.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// `coords[k]` は k 番目の座標の値の列（全部 `out` と同じ長さ）。結果は極限の値（有限でなければ NaN）
    pub(crate) fn eval(&self, coords: &[&[f64]], out: &mut [f64]) {
        // この頼みの図は使われない（[`crate::timing::pause`]）。同じ値だけを返して、図を作る側に早く終えてもらう
        if self.ranged.is_some() && crate::timing::is_paused() {
            out.fill(PAUSED_VALUE);
            return;
        }
        let n = out.len();
        let memo_on = coords.len() <= MEMO_ARGS;
        let key = |i: usize| {
            let mut k = [0u64; MEMO_ARGS];
            for (slot, c) in k.iter_mut().zip(coords) {
                *slot = c[i].to_bits();
            }
            k
        };
        let mut points: Vec<Option<Point>> = vec![None; n];
        if memo_on {
            let memo = self.memo();
            // 境目を詰めている間（DEEP）は、曲線の点として浅く調べて決まらなかった入れ子の点を、深く調べ直す（深く調べた点は
            // 調べ直さない。実数で計算できなかった塊を複素数で計算し直すとき、判定できない点を 2 回深く調べていた）
            let deep = self.nest.is_some() && DEEP.with(Cell::get);
            for (i, p) in points.iter_mut().enumerate() {
                *p = memo
                    .get(&key(i))
                    .copied()
                    .filter(|&(p, was_deep)| !(deep && !was_deep && matches!(p, Point::Unknown | Point::NoLimit)))
                    .map(|(p, _)| p);
            }
        }
        // 覚えていない点。同じ塊の中の同じ点（z = f(x) の曲面の格子は、同じ x を横の点の数だけくり返す）は 1 回だけ計算する
        let mut missing: Vec<usize> = Vec::new();
        let mut same_as: Vec<(usize, usize)> = Vec::new(); // (点, 同じ座標の先の点)
        {
            let mut first: HashMap<[u64; MEMO_ARGS], usize> = HashMap::default();
            for i in (0..n).filter(|&i| points[i].is_none()) {
                match memo_on.then(|| first.get(&key(i)).copied()).flatten() {
                    Some(j) => same_as.push((i, j)),
                    None => {
                        if memo_on {
                            first.insert(key(i), i);
                        }
                        missing.push(i);
                    }
                }
            }
        }
        if !missing.is_empty() {
            let depth = DEPTH.with(|d| d.replace(d.get() + 1));
            let found = self.compute(coords, &missing);
            DEPTH.with(|d| d.set(depth));
            let mut memo = self.memo();
            if memo_on && memo.len() + found.len() > MEMO_LIMIT {
                memo.clear();
            }
            let deep = self.nest.is_some() && DEEP.with(Cell::get);
            for (&i, p) in missing.iter().zip(found) {
                points[i] = Some(p);
                // 途中で止めた頼みの仮の値は覚えない
                if memo_on && !(self.ranged.is_some() && crate::timing::is_paused()) {
                    memo.insert(key(i), (p, deep));
                }
            }
            for &(i, j) in &same_as {
                points[i] = points[j];
            }
        }
        let points: Vec<Point> = points.into_iter().map(|p| p.unwrap_or(Point::Unknown)).collect();
        for (o, p) in out.iter_mut().zip(&points) {
            *o = p.value();
        }
        if DEPTH.with(Cell::get) == 0 {
            LOG.with(|l| {
                if let Some(log) = l.borrow_mut().as_mut() {
                    log.push((self as *const Self as usize, points));
                }
            });
        }
    }

    /// 座標が定数の 1 点（式を組み立てるときの定数の畳み込み）
    pub(crate) fn eval_one(&self, coords: &[f64]) -> f64 {
        let cols: Vec<&[f64]> = coords.chunks(1).collect();
        let mut out = [0.0];
        self.eval(&cols, &mut out);
        out[0]
    }

    /// 覚えていない点（`which`）の極限を求める
    fn compute(&self, coords: &[&[f64]], which: &[usize]) -> Vec<Point> {
        if self.is_multi() {
            return self.compute_multi(coords, which);
        }
        if let Some((nest, stage)) = &self.nest {
            let ats: Vec<Vec<f64>> = which.iter().map(|&i| coords.iter().map(|c| c[i]).collect()).collect();
            return nest_points(nest, *stage, &ats);
        }
        if let Some(series) = &self.series {
            return series.points(coords, which);
        }
        if let Some(integral) = &self.integral {
            return integral.points(coords, which);
        }
        if let Some(sum) = &self.ranged {
            return sum.points(coords, which);
        }
        if let Some(product) = &self.product {
            return which.iter().map(|&i| product_point(product, &coords.iter().map(|c| c[i]).collect::<Vec<_>>())).collect();
        }
        if let Some(quotient) = &self.quotient {
            let picked: Vec<Vec<f64>> = coords.iter().map(|c| which.iter().map(|&i| c[i]).collect()).collect();
            let values = quotient.values(&picked.iter().map(Vec::as_slice).collect::<Vec<_>>(), which.len());
            let rest: Vec<usize> = which.iter().zip(&values).filter(|(_, v)| v.is_none()).map(|(&i, _)| i).collect();
            let mut sampled = if rest.is_empty() { Vec::new() } else { self.sampled(coords, &rest) }.into_iter();
            return values.into_iter().map(|v| v.map_or_else(|| sampled.next().unwrap_or(Point::Unknown), Point::Value)).collect();
        }
        self.sampled(coords, which)
    }

    /// 標本で近づけて調べる
    fn sampled(&self, coords: &[&[f64]], which: &[usize]) -> Vec<Point> {
        let m = which.len();
        let picked: Vec<Vec<f64>> = coords.iter().map(|c| which.iter().map(|&i| c[i]).collect()).collect();
        let picked_refs: Vec<&[f64]> = picked.iter().map(Vec::as_slice).collect();
        // 点ごとの近づく先と、標本の位置（ブロックの並び）。近づく先が実数にならない点は None
        let (aims, plans): (Vec<f64>, Vec<Option<Vec<Vec<f64>>>>) = if self.sequence {
            // 先に調べる添字 4,096 までの列と、調べ直す 2^20 までの列（limit::pointwise_sequence）
            let mut blocks = limit::sequence_inputs(self.start, limit::POINTWISE_FIRST).to_vec();
            blocks.extend(limit::sequence_inputs(self.start, limit::POINTWISE_LAST));
            (vec![f64::INFINITY; m], vec![Some(blocks); m])
        } else {
            let mut targets = vec![C::default(); m];
            self.target.eval_batch(&picked_refs, &mut targets);
            (targets.iter().map(|a| a.re).collect(), targets.iter().map(|a| self.side_plan(*a)).collect())
        };
        // すべての点の標本を 1 回でまとめて計算する（入力は点ごとに座標をくり返し、最後の列が極限の変数）
        let total: usize = plans.iter().flatten().flatten().map(Vec::len).sum();
        let mut inputs: Vec<Vec<f64>> = vec![Vec::with_capacity(total); coords.len() + 1];
        for (j, plan) in plans.iter().enumerate() {
            for block in plan.iter().flatten() {
                for (col, values) in inputs.iter_mut().zip(&picked) {
                    col.extend(std::iter::repeat_n(values[j], block.len()));
                }
                inputs[coords.len()].extend_from_slice(block);
            }
        }
        let values = self.samples(&inputs);
        let mut offset = 0;
        plans
            .iter()
            .enumerate()
            .map(|(j, plan)| {
                let Some(blocks) = plan else { return Point::BadTarget };
                let mut table: Vec<(&[f64], &[f64])> = Vec::with_capacity(blocks.len());
                for block in blocks {
                    table.push((block, &values[offset..offset + block.len()]));
                    offset += block.len();
                }
                let at: Vec<f64> = picked.iter().map(|c| c[j]).collect();
                self.judge(&at, &table, aims[j])
            })
            .collect()
    }

    /// 多変数の極限の点（文書 2 の X0）: 点ごとに経路（[`multilimit::paths`] の少ない組）の標本を、すべての点ぶんまとめて 1 回で計算し、
    /// 点ごとに経路の判定をする。近づいて見える点はその値、存在しない（違う値・振動・発散）点は極限が無い点
    fn compute_multi(&self, coords: &[&[f64]], which: &[usize]) -> Vec<Point> {
        use crate::multilimit::{self, Verdict};
        let m = which.len();
        let n = self.targets.len();
        let picked: Vec<Vec<f64>> = coords.iter().map(|c| which.iter().map(|&i| c[i]).collect()).collect();
        let refs: Vec<&[f64]> = picked.iter().map(Vec::as_slice).collect();
        let mut aims = vec![vec![0.0; n]; m];
        let mut bad = vec![false; m];
        for (k, t) in self.targets.iter().enumerate() {
            let mut out = vec![C::default(); m];
            t.eval_batch(&refs, &mut out);
            for (j, a) in out.iter().enumerate() {
                bad[j] |= a.im != 0.0 || !a.re.is_finite();
                aims[j][k] = a.re;
            }
        }
        let kinds = multilimit::paths(n, true);
        let per = kinds.len() * multilimit::SAMPLES;
        let good: Vec<usize> = (0..m).filter(|&j| !bad[j]).collect();
        let mut inputs: Vec<Vec<f64>> = vec![Vec::with_capacity(good.len() * per); coords.len() + n];
        let mut valid = Vec::with_capacity(good.len() * per);
        for &j in &good {
            for (col, values) in inputs.iter_mut().zip(&picked) {
                col.extend(std::iter::repeat_n(values[j], per));
            }
            multilimit::push_samples(&kinds, &aims[j], &mut inputs[coords.len()..], &mut valid);
        }
        let values = multilimit::evaluate(&self.body, &inputs, &valid);
        let mut out = vec![Point::BadTarget; m];
        for (g, &j) in good.iter().enumerate() {
            let (_, verdict) = multilimit::judge(&values[g * per..(g + 1) * per]);
            out[j] = match verdict {
                Verdict::LooksLike(v) => Point::Value(v),
                Verdict::Unknown => Point::Unknown,
                _ => Point::NoLimit,
            };
        }
        out
    }

    /// 近づく先 `a` での片側の極限の標本の位置（[`limit::side_inputs`]）。実数にならない近づく先は None
    fn side_plan(&self, a: C) -> Option<Vec<Vec<f64>>> {
        let a = (a.im == 0.0).then_some(a.re)?;
        if a.is_nan() || (a.is_infinite() && !(self.fixed_target && self.side == 0)) {
            return None;
        }
        let dirs: &[f64] = if a == f64::INFINITY {
            &[1.0]
        } else if a == f64::NEG_INFINITY {
            &[-1.0]
        } else {
            match self.side {
                1 => &[1.0],
                -1 => &[-1.0],
                _ => &[-1.0, 1.0],
            }
        };
        Some(dirs.iter().flat_map(|&d| limit::side_inputs(a, d)).map(|b| b.to_vec()).collect())
    }

    /// 中身の標本（実数にならない所は NaN。`limit.rs` の `program_samples` と同じ読み方）
    fn samples(&self, inputs: &[Vec<f64>]) -> Vec<f64> {
        let n = inputs.last().map_or(0, Vec::len);
        let refs: Vec<&[f64]> = inputs.iter().map(Vec::as_slice).collect();
        let mut out = vec![C::default(); n];
        self.body.eval_batch(&refs, &mut out);
        out.into_iter().map(limit::real_sample).collect()
    }

    /// 1 点の判定。標本は `table`（位置の列, 値の列）から読み、表に無い位置はその点だけ直接計算する
    fn judge(&self, at: &[f64], table: &[(&[f64], &[f64])], target: f64) -> Point {
        let mut sample = |xs: &[f64]| -> Result<Vec<f64>, String> {
            let same = |block: &[f64]| block.len() == xs.len() && block.iter().zip(xs).all(|(a, b)| a.to_bits() == b.to_bits());
            if let Some((_, values)) = table.iter().find(|(block, _)| same(block)) {
                return Ok(values.to_vec());
            }
            let mut inputs: Vec<Vec<f64>> = at.iter().map(|&v| vec![v; xs.len()]).collect();
            inputs.push(xs.to_vec());
            Ok(self.samples(&inputs))
        };
        let report = if self.sequence {
            limit::pointwise_sequence(&mut sample, self.start)
        } else {
            limit::pointwise_analyze(&mut sample, target, self.side)
        };
        match report.map(|r| r.outcome()) {
            Ok(Outcome::Finite(v)) => Point::Value(v),
            Ok(Outcome::NoLimit) => Point::NoLimit,
            Ok(Outcome::Unknown) | Err(_) => Point::Unknown,
        }
    }
}

/// 格子の点の数と、描かない点の理由ごとの数（[`count`]）
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Counts {
    /// 調べた格子の点の数
    pub points: usize,
    /// 有限の極限が無い点（±∞・振動・左右の極限が違う）
    pub no_limit: usize,
    /// 判定できない点
    pub unknown: usize,
    /// 近づく先が実数にならない点
    pub bad_target: usize,
    /// 座標を使う入れ子の … の行（文書 19 の EL4。⚙ に段 m を出す。[`Counts::flatten`] には入れない）
    pub nest: bool,
}

impl Counts {
    /// [点の数, 極限が無い点, 判定できない点, 近づく先が実数にならない点]
    pub fn flatten(&self) -> Vec<f64> {
        [self.points, self.no_limit, self.unknown, self.bad_target].map(|v| v as f64).to_vec()
    }

    /// 式の説明に足す文（「点ごとの極限。格子の 401 点のうち、極限が無い点 133 個・判定できない点 2 個は描かない」）
    pub fn note(&self) -> String {
        let parts: Vec<String> = [
            (self.no_limit, "極限が無い点"),
            (self.unknown, "判定できない点"),
            (self.bad_target, "近づく先が実数にならない点"),
        ]
        .iter()
        .filter(|(n, _)| *n > 0)
        .map(|(n, what)| format!("{what} {n} 個"))
        .collect();
        if parts.is_empty() {
            return "点ごとの極限".into();
        }
        format!("点ごとの極限。格子の {} 点のうち、{}は描かない", self.points, parts.join("・"))
    }
}

/// 格子の点（`inputs[k]` は k 番目の変数の値の列）で式 `prog` を計算し、点ごとの極限の命令が描かない点を、理由ごとに数える。
/// 1 つの点に点ごとの極限が 2 つ以上あれば、強い理由（極限が無い > 近づく先 > 判定できない）で 1 回だけ数える
pub fn count(prog: &Program, inputs: &[&[f64]]) -> Counts {
    let points = worst_points(prog, inputs);
    let mut counts = Counts { points: points.len(), ..Counts::default() };
    for w in points {
        match w {
            Point::Value(_) | Point::Slow { .. } => {}
            Point::NoLimit | Point::Cycle(..) | Point::Infinite(_) | Point::NotToOne | Point::ToInfinity | Point::ToZero | Point::TooLarge => {
                counts.no_limit += 1
            }
            Point::Unknown => counts.unknown += 1,
            Point::BadTarget | Point::NotReal => counts.bad_target += 1,
        }
    }
    counts
}

/// 格子の点ごとに、点ごとの極限の命令の結果のうち強い理由のもの（[`Point::rank`]。全部が値なら値）
fn worst_points(prog: &Program, inputs: &[&[f64]]) -> Vec<Point> {
    let n = inputs.first().map_or(0, |c| c.len());
    let mut all = Vec::with_capacity(n);
    // 命令列の 1 回の実行が 1 つの塊になるよう、塊の大きさ（eval.rs の CHUNK）ずつ計算する。
    // 同じ塊を実数で計算できずに複素数で計算し直すと、同じ命令の結果が 2 回来るので、命令ごとに最後のものを使う
    const BLOCK: usize = 256;
    let mut start = 0;
    while start < n {
        let end = (start + BLOCK).min(n);
        let cols: Vec<&[f64]> = inputs.iter().map(|c| &c[start..end]).collect();
        LOG.with(|l| *l.borrow_mut() = Some(Vec::new()));
        let mut out = vec![C::default(); end - start];
        prog.eval_batch(&cols, &mut out);
        let log = LOG.with(|l| l.borrow_mut().take()).unwrap_or_default();
        let mut worst = vec![Point::Value(0.0); end - start];
        let mut seen: Vec<usize> = Vec::new();
        for (op, points) in log.iter().rev() {
            if seen.contains(op) || points.len() != worst.len() {
                continue;
            }
            seen.push(*op);
            for (w, p) in worst.iter_mut().zip(points) {
                if p.rank() > w.rank() || (p.rank() == 0 && matches!(p, Point::Slow { .. })) {
                    *w = *p;
                }
            }
        }
        all.extend(worst);
        start = end;
    }
    all
}

/// 座標を含む ∞ の積の点（文書 19 の EL11）: 値（項が 0 の点は 0。D20）か、描かない理由
fn product_point(product: &crate::product::PointProduct, at: &[f64]) -> Point {
    use crate::product::ProdOutcome as O;
    match product.outcome(at) {
        O::Value { value, .. } if value.im == 0.0 && value.re.is_finite() => Point::Value(value.re),
        O::Value { .. } | O::NotReal => Point::NotReal,
        O::Zero { .. } => Point::Value(0.0),
        O::ToZero => Point::ToZero,
        O::ToInfinity => Point::ToInfinity,
        O::NotToOne => Point::NotToOne,
        O::TooLarge => Point::TooLarge,
        O::Unknown => Point::Unknown,
        O::Oscillates { .. } => Point::NoLimit,
    }
}

/// 段の値の点の結果（有限なら値、NaN なら実数にならない、±∞ なら発散）
fn of_value(v: f64) -> Point {
    if v.is_finite() {
        Point::Value(v)
    } else if v.is_nan() {
        Point::NotReal
    } else {
        Point::Infinite(v > 0.0)
    }
}

/// 数列の極限の判定を点の結果にする。周期 p ≤ 4 の振動は値を小さい順に（[`Point::Cycle`]）
fn of_report(report: &limit::Report) -> Point {
    match report.right {
        limit::Behavior::Value(v) => of_value(v),
        limit::Behavior::Oscillates => match report.cycle.len() {
            2..=4 => cycle_point(&report.cycle),
            _ => Point::NoLimit,
        },
        limit::Behavior::Unknown => Point::Unknown,
    }
}

fn cycle_point(cycle: &[f64]) -> Point {
    let p = cycle.len().min(4);
    let mut values = [f64::NAN; 4];
    values[..p].copy_from_slice(&cycle[..p]);
    values[..p].sort_by(f64::total_cmp);
    Point::Cycle(values, p as u8)
}

/// 入れ子の … の点（文書 19 の EL4）: 座標 `ats[i]` を入れた入れ子の段の値を、数列の極限の判定に渡す。
/// `stage` があれば（D13）、極限でなくその段で打ち切った値。
///
/// 自分に似た入れ子（B）は、すべての点の段をそろえて前から計算する（[`crate::nest::Nest::advance`]）。まず添字 4,096 まで計算して判定し、
/// 有限の値が出なかった点だけ、添字 $2^{20}$ まで（判定が見る段だけを覚えて）計算し直す。
/// 判定が値を出せなくても、段の値がビットまで同じ値のくり返しに入っていれば（f64 の計算は、そこから先も同じくり返し）、
/// その値で決める（$x = e^{-e}$ の近くは収束が遅く、判定の外挿が丸めの揺れで値を出さないことがある）。
///
/// くり返しに入っていない点は、判定の前に不動点の道（[`crate::nest::Lane::fixed_point`]。計画 `docs/plan-bugfix.md` の 2.4）で決める。
/// 収束がとても遅い点（$\sin\sin\cdots x$ は $\sqrt{3/n}$ で 0 へ）は、判定の外挿が、まだ動いている段の値を極限と取り違える
/// （$x = 10^{-4}$ で $10^{-4}$ に収束と言っていた）ので、判定より先に見る。調べ直す点も、段を 4 倍ずつ進めるごとに不動点の道で決める
fn nest_points(nest: &crate::nest::Nest, stage: Option<f64>, ats: &[Vec<f64>]) -> Vec<Point> {
    // 番号が進む入れ子（C）は段の数ごとに内側から計算し直す（段の数 m で m 段）ので、1 点ずつ、添字 [`NEST_PROGRESSIVE_LAST`] までだけ、
    // 判定が見る段を 1 回でまとめて計算してから調べる
    if nest.progressive() {
        let mut wanted: Vec<f64> = limit::sequence_inputs(1.0, NEST_PROGRESSIVE_LAST).concat();
        wanted.sort_by(f64::total_cmp);
        wanted.dedup();
        return ats
            .iter()
            .map(|at| {
                let mut nest = nest.at(at);
                if let Some(m) = stage {
                    return of_value(nest.values(&[m])[0]);
                }
                let known = nest.values(&wanted);
                let mut sample = |ms: &[f64]| -> Result<Vec<f64>, String> {
                    let mut out: Vec<f64> = ms.iter().map(|m| wanted.binary_search_by(|w| w.total_cmp(m)).map_or(f64::NAN, |k| known[k])).collect();
                    let missing: Vec<usize> = (0..ms.len()).filter(|&k| wanted.binary_search_by(|w| w.total_cmp(&ms[k])).is_err()).collect();
                    if !missing.is_empty() {
                        let more = nest.values(&missing.iter().map(|&k| ms[k]).collect::<Vec<_>>());
                        for (&k, v) in missing.iter().zip(more) {
                            out[k] = v;
                        }
                    }
                    Ok(out)
                };
                match limit::pointwise_sequence_upto(&mut sample, 1.0, NEST_PROGRESSIVE_LAST) {
                    Ok(r) if matches!(r.right, limit::Behavior::Unknown) && known.last().is_some_and(|v| v.is_nan()) => Point::NotReal,
                    Ok(r) => of_report(&r),
                    Err(_) => Point::Unknown,
                }
            })
            .collect();
    }
    let mut lanes = nest.lanes(ats);
    let all: Vec<usize> = (0..lanes.len()).collect();
    if let Some(m) = stage {
        let m = m as usize;
        nest.advance(&mut lanes, &all, 0, &[m], m);
        return lanes.iter_mut().map(|l| of_value(l.values(&[m as f64])[0])).collect();
    }
    let first = limit::POINTWISE_FIRST;
    nest.advance(&mut lanes, &all, first + 1, &[], first);
    let mut out = vec![Point::Unknown; lanes.len()];
    let mut again = Vec::new();
    for (i, lane) in lanes.iter_mut().enumerate() {
        if let Some(fixed) = lane.fixed_point() {
            out[i] = fixed_point_of(fixed);
            continue;
        }
        let mut sample = |ms: &[f64]| Ok(lane.values(ms));
        match limit::pointwise_sequence_upto(&mut sample, 1.0, first) {
            Ok(r) if matches!(r.right, limit::Behavior::Value(v) if v.is_finite()) => out[i] = of_report(&r),
            _ => again.push(i),
        }
    }
    let last = if DEEP.with(Cell::get) { limit::POINTWISE_LAST } else { NEST_CURVE_LAST };
    let mut marks: Vec<usize> = limit::sequence_inputs(1.0, last).iter().flatten().map(|&m| m as usize).collect();
    marks.sort_unstable();
    marks.dedup();
    let mut reached = first;
    while reached < last && !again.is_empty() {
        reached = (reached * 4).min(last);
        nest.advance(&mut lanes, &again, 0, &marks, reached);
        again.retain(|&i| match lanes[i].fixed_point() {
            Some(fixed) => {
                out[i] = fixed_point_of(fixed);
                false
            }
            None => true,
        });
    }
    for i in again {
        let lane = &mut lanes[i];
        let report = {
            let mut sample = |ms: &[f64]| Ok(lane.values(ms));
            limit::pointwise_sequence_to(&mut sample, 1.0, last)
        };
        let point = report.as_ref().map_or(Point::Unknown, of_report);
        out[i] = match (point, lane.settled()) {
            (Point::Unknown | Point::NoLimit, Some(c)) => settled_point(&c),
            (Point::Unknown, None) if lane.values(&[first as f64])[0].is_nan() => Point::NotReal,
            (p, _) => p,
        };
    }
    out
}

/// 不動点の道の答えの点の結果
fn fixed_point_of(fixed: crate::nest::Fixed) -> Point {
    match fixed {
        crate::nest::Fixed::Converges(v) => of_value(v),
        crate::nest::Fixed::Slow { value, step, error } => Point::Slow { value, step: step.min(u32::MAX as usize) as u32, error },
        crate::nest::Fixed::Cycle(values) => cycle_point(&values),
    }
}

/// ビットまで同じ値のくり返しに入った段（`cycle` はくり返す値）の点の結果: 値が丸めの程度（相対 10⁻⁹）でそろえば収束、
/// 違えば周期 p のくり返し
fn settled_point(cycle: &[f64]) -> Point {
    let last = cycle[cycle.len() - 1];
    if cycle.iter().all(|v| v.is_nan()) {
        return Point::NotReal;
    }
    if cycle.iter().any(|v| !v.is_finite()) {
        return if cycle.iter().all(|&v| v == last) { of_value(last) } else { Point::NoLimit };
    }
    let scale = cycle.iter().fold(1.0_f64, |m, v| m.max(v.abs()));
    if cycle.iter().all(|v| (v - last).abs() <= 1e-9 * scale) {
        Point::Value(last)
    } else {
        cycle_point(cycle)
    }
}

/// 入れ子の … の点ごとの極限の行（文書 19 の EL4・D12）の説明と点線の枝（[`nest_summary`]）
#[derive(Clone, Debug, Default)]
pub struct NestSummary {
    /// 説明の文（「0.06599 ≤ x ≤ 1.4447 で収束 · x < 0.06599 は 2 つの値を交互（点線）· x > 1.4447 は +∞ に発散」と、描かない点の数）
    pub note: String,
    /// 点線の枝: 周期でくり返す点の値を小さい順に枝に分けた折れ線（(横の座標, 値) の列。切れる所で別の折れ線）
    pub branches: Vec<Vec<[f64; 2]>>,
}

/// 範囲の文の、点の種類
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Converges,
    Cycle(u8),
    Infinite(bool),
    /// 描かない（値が実数にならない・判定できない・周期 5 以上の振動）
    Other,
}

fn kind_of(p: Point) -> Kind {
    match p {
        Point::Value(_) | Point::Slow { .. } => Kind::Converges,
        Point::Cycle(_, p) => Kind::Cycle(p),
        Point::Infinite(up) => Kind::Infinite(up),
        _ => Kind::Other,
    }
}

/// 収束する範囲の点 `run` の多くが、中立の不動点へのとても遅い収束（[`Point::Slow`]）なら、範囲の文の「収束」の言い方
/// （「0 に収束（とても遅い。4096 段で誤差およそ 0.027）」。値は範囲の点の値が全部同じときだけ。誤差は範囲の中のいちばん大きいもの）
fn slow_text(run: &[Point]) -> Option<String> {
    let slow: Vec<(f64, u32, f64)> = run
        .iter()
        .filter_map(|p| match *p {
            Point::Slow { value, step, error } => Some((value, step, error)),
            _ => None,
        })
        .collect();
    if 2 * slow.len() <= run.len() {
        return None;
    }
    let (_, step, error) = slow.iter().copied().fold((0.0, 0, -1.0), |m, s| if s.2 > m.2 { s } else { m });
    let first = slow[0].0;
    let same = run.iter().all(|p| matches!(*p, Point::Value(v) | Point::Slow { value: v, .. } if v == first));
    let value = if same { format!(" {} に", crate::limit::number_text(first)) } else { String::new() };
    Some(format!("{value}収束（とても遅い。{step} 段で誤差およそ {}）", crate::sig3(error)))
}

/// 境目 `v` を、4 桁を言える幅 `width` まで詰めたか（[`BISECT_REL`]。両側から詰めた分も入れて 2 倍まで）
fn pinned(v: f64, width: f64) -> bool {
    v == 0.0 || width <= 2.5 * BISECT_REL * v.abs()
}

/// 範囲の文の数（4 桁: 1 以上は小数 4 桁、1 未満は有効数字 4 桁。「0.06599」「1.4447」）。`width` は境目の幅。
/// 時間切れで詰め切れなかった・格子の中点のときは、その幅で決まる桁まで（本当の境目は `v` から `width` の半分まで離れうるので、
/// 両端を丸めて同じになる桁。端が丸めの境目をまたぐなら、最後の桁の 1 つ違いまで）
fn bound_text(v: f64, width: f64) -> String {
    let rule = if v.abs() >= 1.0 || v == 0.0 { 4 } else { 3 - v.abs().log10().floor() as i32 };
    let written = |v: f64, digits: i32| {
        let digits = digits.max(0) as usize;
        let text = format!("{v:.digits$}");
        if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.').to_string() } else { text }
    };
    let text = if width <= 0.0 || v == 0.0 {
        written(v, rule)
    } else if pinned(v, width) {
        written(v, rule.min(-width.log10().floor() as i32))
    } else {
        let digits = rule.min(-width.log10().ceil() as i32);
        let steady = |d: &i32| {
            let (a, b) = (written(v - 0.5 * width, *d), written(v + 0.5 * width, *d));
            (a == b && a.trim_start_matches('-') != "0").then_some(a)
        };
        [digits, digits - 1].iter().filter(|d| **d >= 0).find_map(steady).unwrap_or_else(|| written(v, digits))
    };
    text.replace('-', "−")
}

/// 境目を詰める回数の上限と、詰める幅（境目の大きさに対する比。4 桁）
const BISECT_ROUNDS: usize = 12;
const BISECT_REL: f64 = 2e-5;
/// 境目を詰める時間の目安（ミリ秒。過ぎたら次の回をしない。テストの `set_fixed_timing` では止めない）
const NARROW_MS: f64 = 1500.0;
/// 境目を詰める 1 回で調べる点の数（区間を 8 等分。全部の境目の点をまとめて 1 回で計算する）
const BISECT_POINTS: usize = 7;

/// 詰めた境目
#[derive(Clone, Debug)]
struct Cut {
    left: Kind,
    right: Kind,
    at: f64,
    width: f64,
    /// 時間切れで詰め終わっていない探し（次の 1 枚で、ここから続ける）
    open: Vec<Search>,
}

/// 境目を詰める探し（`lo` の側が種類 `kind`、`hi` の側は `kind` でない。`lo > hi` でもよい）
#[derive(Clone, Debug)]
struct Search {
    kind: Kind,
    lo: f64,
    hi: f64,
}

impl Search {
    fn new(kind: Kind, lo: f64, hi: f64) -> Search {
        Search { kind, lo, hi }
    }

    fn done(&self, span: f64) -> bool {
        (self.hi - self.lo).abs() <= BISECT_REL * self.lo.abs().max(self.hi.abs()).max(span * 1e-4)
    }
}

/// 探しを全部まとめて詰める: 1 回ごとに、まだ詰め終わらない探しの区間の 7 点を判定し、`kind` が続く最後の点と次の点にする。
/// 境目のそばは収束が遅く重い（1 点で $2^{20}$ 段）ので、[`NARROW_MS`] を過ぎたら、そこまでの幅で止める（範囲の文はその桁まで）。
/// 時間は 1 回の途中でも、変わり目ごとに見る（全部の探しを 1 回でまとめて判定すると、1 回が 1 秒を超えて、止まった後の最初の 1 枚が
/// 2.5 秒かかった。BF10）。同じ変わり目（`group` が同じ。並びの中で続けて置く）を両側から詰める 2 つの探しの点は 1 回でまとめて判定する
/// （遅い点の段を一緒に進める）。時間切れで止めたら真
fn narrow(searches: &mut [Search], group: &[usize], judge: &dyn Fn(&[f64]) -> Vec<Kind>, span: f64) -> bool {
    let start = crate::timing::now_ms();
    let late = || !crate::mesh::fixed_timing() && crate::timing::now_ms() - start > NARROW_MS;
    // 探しの区間の 7 点（点は小さい端から作る。同じ変わり目を両側から詰める 2 つの探しの区間が同じなら、点もビットまで同じで、
    // 覚えた結果を使う）
    let points = |s: &Search| -> Vec<f64> {
        let (a, b) = (s.lo.min(s.hi), s.lo.max(s.hi));
        let mut xs: Vec<f64> = (1..=BISECT_POINTS).map(|i| a + (b - a) * i as f64 / (BISECT_POINTS + 1) as f64).collect();
        if s.lo > s.hi {
            xs.reverse();
        }
        xs
    };
    for _ in 0..BISECT_ROUNDS {
        let open: Vec<usize> = (0..searches.len()).filter(|&k| !searches[k].done(span)).collect();
        if open.is_empty() {
            break;
        }
        let mut at = 0;
        while at < open.len() {
            if late() {
                return true;
            }
            let members: Vec<usize> = open[at..].iter().copied().take_while(|&k| group[k] == group[open[at]]).collect();
            at += members.len();
            let xs: Vec<Vec<f64>> = members.iter().map(|&k| points(&searches[k])).collect();
            let found = judge(&xs.concat());
            for ((&k, xs), row) in members.iter().zip(&xs).zip(found.chunks(BISECT_POINTS)) {
                let s = &mut searches[k];
                match row.iter().position(|&f| f != s.kind) {
                    None => s.lo = xs[BISECT_POINTS - 1],
                    Some(0) => s.hi = xs[0],
                    Some(i) => (s.lo, s.hi) = (xs[i - 1], xs[i]),
                }
            }
        }
    }
    false
}
/// 範囲の文に出す変わり目の数の上限（これより多い行は、範囲の文を出さずに描かない点の数だけ）
const MAX_CUTS: usize = 8;

/// 入れ子の … の点ごとの極限の行（文書 19 の EL4・D12）: 横の座標の格子 `ts` で `y = prog(t)` の点ごとの判定を集め、
/// (1) 周期 p ≤ 4 でくり返す点の値を、小さい順に枝に分けた点線の折れ線と、
/// (2) 収束・くり返し・±∞ の範囲の文（格子の判定の変わり目を、判定だけの二分法で 4 桁に詰める。`fine` でなければ格子の中点）と、
/// 描かない点の数を作る。`name` は横の座標の名前。点の結果は命令が覚えているので、格子の点は計算し直さない
pub fn nest_summary(prog: &Program, ts: &[f64], name: &str, fine: bool) -> NestSummary {
    let zeros = vec![0.0; ts.len()];
    let points = worst_points(prog, &[ts, &zeros]);
    let mut branches = Vec::new();
    for k in 0..4 {
        if !points.iter().any(|p| matches!(p, Point::Cycle(_, q) if usize::from(*q) > k)) {
            break;
        }
        BRANCH.with(|b| b.set(Some(k)));
        let mut out = vec![C::default(); ts.len()];
        prog.eval_batch(&[ts, &zeros], &mut out);
        BRANCH.with(|b| b.set(None));
        let mut line: Vec<[f64; 2]> = Vec::new();
        for (&t, v) in ts.iter().zip(&out) {
            if v.im == 0.0 && v.re.is_finite() {
                line.push([t, v.re]);
            } else if !line.is_empty() {
                branches.push(std::mem::take(&mut line));
            }
        }
        if !line.is_empty() {
            branches.push(line);
        }
    }
    let mut kinds: Vec<Kind> = points.iter().map(|&p| kind_of(p)).collect();
    // 変わり目が多すぎるときは、両隣が同じ種類で自分だけ違う 1 点を範囲の文から外す（$x^{x^{\cdots}}$ の負の整数 $x = -1$ は −1 に収束するが、
    // 間の負の数は値が実数にならない。これで変わり目が増えて、正の側の範囲の文まで出なくなっていた）。
    // 両隣の種類が違う 1 点（0.05 刻みの $x = 0.05$ は、左の 0 が実数にならず右の 0.1 は収束で、自分は周期 2）は範囲の境目なので残す
    if (1..kinds.len()).filter(|&i| kinds[i - 1] != kinds[i]).count() > MAX_CUTS {
        let lone: Vec<usize> = (0..kinds.len())
            .filter(|&i| {
                let left = (i > 0).then(|| kinds[i - 1]);
                let right = kinds.get(i + 1).copied();
                left != Some(kinds[i]) && right != Some(kinds[i]) && (left.is_none() || right.is_none() || left == right)
            })
            .collect();
        for i in lone {
            kinds[i] = Kind::Other;
        }
    }
    let span = ts.last().copied().unwrap_or(0.0) - ts.first().copied().unwrap_or(0.0);
    // 変わり目ごとの境目（左の点の番号, 境目）。`fine` なら判定だけで詰める（[`narrow`]）: 左右どちらも描く種類なら、
    // 左の種類が続く端と右の種類が続く端を同時に詰めて、その中点（間に収束の遅い所の、描かない種類の幅があってもよい）。
    // 一度詰めた境目は、同じ入れ子の式なら覚えておいて使う（画面を動かすたびに詰め直さない）
    let changes: Vec<usize> = (0..kinds.len().saturating_sub(1)).filter(|&i| kinds[i] != kinds[i + 1]).collect();
    // (左の点の番号, 境目, 境目の幅)
    let mut cuts: Vec<(usize, f64, f64)> = Vec::new();
    if changes.len() <= MAX_CUTS {
        let key = prog.pointwise_nest_key();
        let known = CUTS.with(|c| c.borrow().iter().find(|(k, _)| *k == key).map(|(_, v)| v.clone())).unwrap_or_default();
        let remembered = |i: usize| {
            known.iter().find(|c| c.left == kinds[i] && c.right == kinds[i + 1] && ts[i] < c.at && c.at < ts[i + 1])
        };
        // 探し（変わり目の番号, 探し）
        let mut searches: Vec<(usize, Search)> = Vec::new();
        let mut stopped = false;
        if fine {
            for (k, &i) in changes.iter().enumerate() {
                let (a, b) = (kinds[i], kinds[i + 1]);
                if let Some(c) = remembered(i) {
                    searches.extend(c.open.iter().map(|s| (k, s.clone())));
                    continue;
                }
                if a != Kind::Other {
                    searches.push((k, Search::new(a, ts[i], ts[i + 1])));
                }
                if b != Kind::Other {
                    searches.push((k, Search::new(b, ts[i + 1], ts[i])));
                }
            }
            let mut list: Vec<Search> = searches.iter().map(|(_, s)| s.clone()).collect();
            let judge = |xs: &[f64]| -> Vec<Kind> {
                DEEP.with(|d| d.set(true));
                let kinds = worst_points(prog, &[xs, &vec![0.0; xs.len()]]).into_iter().map(kind_of).collect();
                DEEP.with(|d| d.set(false));
                kinds
            };
            let group: Vec<usize> = searches.iter().map(|(c, _)| *c).collect();
            stopped = narrow(&mut list, &group, &judge, span);
            for ((_, s), r) in searches.iter_mut().zip(list) {
                *s = r;
            }
        }
        let mut learned = Vec::new();
        for (k, &i) in changes.iter().enumerate() {
            let found: Vec<&Search> = searches.iter().filter(|(c, _)| *c == k).map(|(_, s)| s).collect();
            let (cut, width) = match (remembered(i), found.as_slice()) {
                (Some(c), []) => (c.at, c.width),
                (_, [a, b]) => (0.5 * (a.lo + b.lo), (a.lo - b.lo).abs().max((a.hi - a.lo).abs()).max((b.hi - b.lo).abs())),
                // 境目は a.lo の片側だけにあるので、両側に取る幅では 2 倍
                (_, [a]) => (a.lo, 2.0 * (a.hi - a.lo).abs()),
                _ => (0.5 * (ts[i] + ts[i + 1]), (ts[i + 1] - ts[i]).abs()),
            };
            let cut = if cut.abs() <= span * 1e-7 { 0.0 } else { cut };
            if fine {
                // 片方だけ詰め終わっていても、境目は両側から決めるので、2 つとも覚える
                let unfinished = stopped && found.iter().any(|s| !s.done(span));
                let open = if unfinished { found.iter().map(|s| (*s).clone()).collect() } else { Vec::new() };
                learned.push(Cut { left: kinds[i], right: kinds[i + 1], at: cut, width, open });
            }
            cuts.push((i, cut, width));
        }
        if !learned.is_empty() {
            CUTS.with(|c| {
                let mut c = c.borrow_mut();
                let mut all = known;
                for l in learned {
                    all.retain(|o| !(o.left == l.left && o.right == l.right && o.at == l.at || o.open.iter().any(|s| s.lo.min(s.hi) <= l.at && l.at <= s.lo.max(s.hi))));
                    all.push(l);
                }
                c.retain(|(k, _)| *k != key);
                c.insert(0, (key, all));
                c.truncate(8);
            });
        }
    }
    // 範囲の文（描く種類の続く所ごと）
    let mut parts: Vec<String> = Vec::new();
    if changes.len() <= MAX_CUTS && kinds.iter().any(|&k| k != Kind::Other) {
        let mut from: Option<(String, bool)> = None;
        let mut start = 0;
        for (c, &(i, cut, width)) in cuts.iter().chain(std::iter::once(&(kinds.len() - 1, f64::NAN, 0.0))).enumerate() {
            let kind = kinds[start];
            let to = (c < cuts.len()).then(|| (bound_text(cut, width), pinned(cut, width)));
            let le = if kind == Kind::Converges { "≤" } else { "<" };
            let range = match (&from, &to) {
                // 詰め切れていない両端が同じ文になっただけなら、= とは言わない
                (Some((a, p)), Some((b, q))) if a == b => format!("{name} {} {a}", if *p && *q { "=" } else { "≈" }),
                (Some((a, _)), Some((b, _))) => format!("{a} {le} {name} {le} {b}"),
                (None, Some((b, _))) => format!("{name} {le} {b}"),
                (Some((a, _)), None) => format!("{name} {} {a}", if le == "≤" { "≥" } else { ">" }),
                (None, None) => String::new(),
            };
            let what = match kind {
                Kind::Converges => Some(slow_text(&points[start..=i]).unwrap_or_else(|| "収束".to_string())),
                Kind::Cycle(2) => Some("2 つの値を交互（点線）".to_string()),
                Kind::Cycle(p) => Some(format!("{p} つの値をくり返す（点線）")),
                Kind::Infinite(true) => Some("+∞ に発散".to_string()),
                Kind::Infinite(false) => Some("−∞ に発散".to_string()),
                Kind::Other => None,
            };
            if let Some(what) = what {
                parts.push(match (range.is_empty(), kind) {
                    (true, Kind::Converges) => format!("表示範囲の全体で{what}"),
                    (true, _) => format!("表示範囲の全体で {what}"),
                    (false, Kind::Converges) => format!("{range} で{what}"),
                    (false, _) => format!("{range} は {what}"),
                });
            }
            from = to;
            start = i + 1;
        }
    }
    let count = |f: fn(&Point) -> bool| points.iter().filter(|p| f(p)).count();
    let hidden: Vec<String> = [
        (count(|p| matches!(p, Point::NotReal | Point::BadTarget)), "値が実数にならない点"),
        (count(|p| matches!(p, Point::NoLimit)), "周期の決まらない振動の点"),
        (count(|p| matches!(p, Point::Unknown)), "判定できない点"),
    ]
    .iter()
    .filter(|(n, _)| *n > 0)
    .map(|(n, what)| format!("{what} {n} 個"))
    .collect();
    let mut note = "入れ子の … の点ごとの極限".to_string();
    if !parts.is_empty() {
        note = format!("{note}。{}", parts.join(" · "));
    }
    if !hidden.is_empty() {
        note = format!("{note}。格子の {} 点のうち、{}は描かない", points.len(), hidden.join("・"));
    }
    NestSummary { note, branches }
}

/// 座標を含む ∞ の積の行（文書 19 の EL11・D20）の説明: 格子の点（`inputs[k]` は k 番目の変数の値の列）のうち描かない点を、理由ごとに数える。
/// `name` があれば（横の座標 1 つの曲線。`inputs[0]` がその座標）、収束しない理由（項が 1 に近づかない・∞ に発散・0 に発散）ごとに範囲も出す
/// （「x ≤ −1, 1 ≤ x の 268 点では項が 1 に近づかないので収束しません（描きません）」。境目は、`fine` なら理由の判定だけの二分法で 4 桁まで、
/// そうでなければ格子の中点）。点の結果は命令が覚えているので、格子の点は計算し直さない
pub fn product_note(prog: &Program, inputs: &[&[f64]], name: Option<&str>, fine: bool) -> String {
    let points = worst_points(prog, inputs);
    let count = |f: &dyn Fn(&Point) -> bool| points.iter().filter(|p| f(p)).count();
    type Why = (fn(&Point) -> bool, &'static str, &'static str);
    // (理由, 範囲の文の言い方, 数だけの言い方)
    const DIVERGE: [Why; 3] = [
        (|p| matches!(p, Point::NotToOne), "項が 1 に近づかないので収束しません", "項が 1 に近づかない点"),
        (|p| matches!(p, Point::ToInfinity), " ∞ に発散します", "∞ に発散する点"),
        (|p| matches!(p, Point::ToZero), " 0 に発散します", "0 に発散する点"),
    ];
    const OTHER: [Why; 4] = [
        (|p| matches!(p, Point::NotReal | Point::BadTarget), "", "値が実数にならない点"),
        (|p| matches!(p, Point::TooLarge), "", "値が大きすぎる点"),
        (|p| matches!(p, Point::NoLimit | Point::Cycle(..) | Point::Infinite(_)), "", "極限が無い点"),
        (|p| matches!(p, Point::Unknown), "", "判定できない点"),
    ];
    let mut note = "Π の ∞ は点ごとに項の対数の和で計算".to_string();
    let mut counted: Vec<String> = Vec::new();
    for (is, said, short) in DIVERGE {
        let n = count(&is);
        if n == 0 {
            continue;
        }
        match name {
            Some(name) => {
                let ts = inputs[0];
                let flags: Vec<bool> = points.iter().map(is).collect();
                let probe = |x: f64| {
                    let at = [x];
                    let rest: Vec<[f64; 1]> = inputs[1..].iter().map(|_| [0.0]).collect();
                    let cols: Vec<&[f64]> = std::iter::once(&at[..]).chain(rest.iter().map(|r| &r[..])).collect();
                    worst_points(prog, &cols).first().is_some_and(is)
                };
                let range = reason_ranges(name, ts, &flags, fine.then_some(&probe as &dyn Fn(f64) -> bool));
                note = format!("{note}。{range} の {n} 点では{said}（描きません）");
            }
            None => counted.push(format!("{short} {n} 個")),
        }
    }
    for (is, _, short) in OTHER {
        let n = count(&is);
        if n > 0 {
            counted.push(format!("{short} {n} 個"));
        }
    }
    if !counted.is_empty() {
        note = format!("{note}。格子の {} 点のうち、{}は描きません", points.len(), counted.join("・"));
    }
    // 0 に発散する点があれば、理由の一言を最後に 1 回だけ（範囲ごとには繰り返さない。文書 22 の RC1）
    if count(&|p| matches!(p, Point::ToZero)) > 0 {
        note = format!("{note}（{}）", crate::product::PROD_ZERO_WHY);
    }
    note
}

/// 1 つの座標 `name` の格子 `ts` で、印 `flags` の付いた点の続く所の範囲の文（「x ≤ −1, 1 ≤ x」。4 つを超えたら「ほか」）。
/// 境目は、`probe`（その点に印が付くか）があれば二分法で 4 桁まで、無ければ格子の中点（どちらも、その幅で決まる桁まで出す）
fn reason_ranges(name: &str, ts: &[f64], flags: &[bool], probe: Option<&dyn Fn(f64) -> bool>) -> String {
    let span = ts.last().copied().unwrap_or(0.0) - ts.first().copied().unwrap_or(0.0);
    // 印の付く点 inside と付かない点 outside の間の境目と、その幅
    let edge = |inside: f64, outside: f64| -> (f64, f64) {
        let (mut a, mut b) = (inside, outside);
        if let Some(p) = probe {
            for _ in 0..40 {
                if (a - b).abs() <= BISECT_REL * a.abs().max(b.abs()).max(span * 1e-4) {
                    break;
                }
                let c = 0.5 * (a + b);
                if p(c) {
                    a = c;
                } else {
                    b = c;
                }
            }
        }
        let cut = 0.5 * (a + b);
        (if cut.abs() <= span * 1e-7 { 0.0 } else { cut }, (a - b).abs())
    };
    let text = |(v, w): (f64, f64)| (bound_text(v, w), pinned(v, w));
    let mut parts = Vec::new();
    let mut i = 0;
    while i < ts.len() {
        if !flags[i] {
            i += 1;
            continue;
        }
        let start = i;
        while i < ts.len() && flags[i] {
            i += 1;
        }
        let left = (start > 0).then(|| text(edge(ts[start], ts[start - 1])));
        let right = (i < ts.len()).then(|| text(edge(ts[i - 1], ts[i])));
        parts.push(match (left, right) {
            (Some((l, p)), Some((r, q))) if l == r => format!("{name} {} {l}", if p && q { "=" } else { "≈" }),
            (Some((l, _)), Some((r, _))) => format!("{l} ≤ {name} ≤ {r}"),
            (Some((l, _)), None) => format!("{l} ≤ {name}"),
            (None, Some((r, _))) => format!("{name} ≤ {r}"),
            (None, None) => "表示範囲の全体".to_string(),
        });
    }
    if parts.len() > 4 {
        parts.truncate(4);
        parts.push("ほか".into());
    }
    parts.join(", ")
}
