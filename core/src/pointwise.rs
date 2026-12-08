//! 点ごとの極限（文書 2 `docs/plan-analysis.md` の X7。D14・D15）。
//!
//! 極限の中身か近づく先が、束縛していない座標（表示中の x, y など）を使うと、極限は座標ごとに 1 つの数になる:
//! $\lim_{h\to0} \frac{\sin(x+h) - \sin x}{h}$ は $x$ の関数 $\cos x$。これを、式の命令列の 1 つの命令
//! （`eval.rs` の `Op::Limit`）にして、座標の関数として描く。
//!
//! 1 回の計算で $n$ 点を頼まれたら、点ごとに近づく先 $a_i$ を計算し、1 変数の極限（`limit.rs` の `analyze`・数列の極限）が使う
//! 標本の位置 $a_i \pm h_k$（数列なら添字の表）を **全部の点ぶんまとめて 1 回の `eval_batch`** で計算してから、点ごとに判定だけをする。
//! 判定が表に無い位置を頼んだら、その点だけ直接計算する。
//!
//! 極限が有限ならその値、それ以外（$\pm\infty$・振動・左右が違う・判定できない）は NaN（描かない点）。
//! 理由は [`count`] で格子の点ごとに数え、説明に出す（「極限が無い点 40 個・判定できない点 12 個」）。
//!
//! 区間演算・GPU の式には対応しない（この命令を含む式は `supports_interval` が偽。陰関数・GPU の道は今の決まりでメッシュに回る）。
//! 同じ点を何度も頼まれる（実数で計算できなかった塊を複素数で計算し直す・細分で同じ点を見る）ので、結果を点の座標で覚えておく。

use crate::adaptive::HashMap;
use crate::eval::Program;
use crate::limit::{self, Outcome};
use num_complex::Complex64 as C;
use std::cell::{Cell, RefCell};
use std::sync::{Mutex, MutexGuard};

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

/// 覚えておく点の数の上限（超えたら忘れて覚え直す）
const MEMO_LIMIT: usize = 1 << 17;
/// 覚える点の座標の数の上限（点の鍵は座標のビット。これより多い座標を使う極限は覚えない）
const MEMO_ARGS: usize = 4;

/// 1 つの点の結果
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Point {
    /// 有限の極限
    Value(f64),
    /// 有限の極限が無い（±∞・振動・左右の極限が違う）
    NoLimit,
    /// 判定できない
    Unknown,
    /// 近づく先が実数にならない（∞・複素数・定義されない）
    BadTarget,
}

impl Point {
    fn value(self) -> f64 {
        match self {
            Point::Value(v) => v,
            _ => f64::NAN,
        }
    }

    /// 描かない理由の強さ（1 つの点に極限が 2 つ以上あるとき、強いほうで数える）
    fn rank(self) -> u8 {
        match self {
            Point::Value(_) => 0,
            Point::Unknown => 1,
            Point::BadTarget => 2,
            Point::NoLimit => 3,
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
    /// 求めた点の結果（座標のビット → 結果）。式の命令列（`Program`）は、ほかのスレッドと分け合えるように（`Sync`）しておく
    /// （`core/tests/shape.rs` などがスレッドに分けて計算する）ので、`RefCell` でなく `Mutex`
    memo: Mutex<HashMap<[u64; MEMO_ARGS], Point>>,
}

impl std::fmt::Debug for PointwiseLimit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PointwiseLimit").field("side", &self.side).field("sequence", &self.sequence).finish_non_exhaustive()
    }
}

thread_local! {
    /// 数えている間（[`count`]）だけ Some: 一番外の点ごとの極限の命令が、呼ばれるたびに（命令, 点ごとの結果）を足す
    static LOG: RefCell<Option<Vec<(usize, Vec<Point>)>>> = const { RefCell::new(None) };
    /// 点ごとの極限の中で、さらに点ごとの極限を計算している深さ（中の命令の結果は数えない）
    static DEPTH: Cell<usize> = const { Cell::new(0) };
}

impl PointwiseLimit {
    /// `body` は [座標…, 極限の変数]、`target` は [座標…] の式。座標の数はどちらも同じ
    pub(crate) fn new(body: Program, target: Program, side: i8, sequence: bool, start: f64) -> PointwiseLimit {
        let fixed_target = (0..target.vars().len()).all(|k| !target.uses_var_index(k));
        PointwiseLimit { body, target, targets: Vec::new(), side, sequence, start, fixed_target, memo: Mutex::new(HashMap::default()) }
    }

    /// 多変数の極限（文書 2 の X0）。`body` は [座標…, 極限の変数…]、`targets` は変数ごとの近づく先（[座標…] の式）
    pub(crate) fn new_multi(body: Program, targets: Vec<Program>) -> PointwiseLimit {
        let target = targets[0].clone();
        PointwiseLimit { body, target, targets, side: 0, sequence: false, start: 1.0, fixed_target: false, memo: Mutex::new(HashMap::default()) }
    }

    /// 多変数の極限か
    pub(crate) fn is_multi(&self) -> bool {
        !self.targets.is_empty()
    }

    /// 求めた点の結果の表（ほかのスレッドが計算中にパニックしても、表は使える）
    fn memo(&self) -> MutexGuard<'_, HashMap<[u64; MEMO_ARGS], Point>> {
        self.memo.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// `coords[k]` は k 番目の座標の値の列（全部 `out` と同じ長さ）。結果は極限の値（有限でなければ NaN）
    pub(crate) fn eval(&self, coords: &[&[f64]], out: &mut [f64]) {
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
            for (i, p) in points.iter_mut().enumerate() {
                *p = memo.get(&key(i)).copied();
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
            for (&i, p) in missing.iter().zip(found) {
                points[i] = Some(p);
                if memo_on {
                    memo.insert(key(i), p);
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
        // 全部の点の標本を 1 回でまとめて計算する（入力は点ごとに座標をくり返し、最後の列が極限の変数）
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

    /// 多変数の極限の点（文書 2 の X0）: 点ごとに経路（[`multilimit::paths`] の少ない組）の標本を、全部の点ぶんまとめて 1 回で計算し、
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
    let n = inputs.first().map_or(0, |c| c.len());
    let mut counts = Counts { points: n, ..Counts::default() };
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
                if p.rank() > w.rank() {
                    *w = *p;
                }
            }
        }
        for w in worst {
            match w {
                Point::Value(_) => {}
                Point::NoLimit => counts.no_limit += 1,
                Point::Unknown => counts.unknown += 1,
                Point::BadTarget => counts.bad_target += 1,
            }
        }
        start = end;
    }
    counts
}
