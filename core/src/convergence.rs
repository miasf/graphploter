//! 級数の収束（計画 `docs/plan-analysis.md` の X2・X3）。
//!
//! X2: $\lim_{n\to\infty}\sum_{k=a}^{n} t(k)$ の部分和 $S_n$ を、項を 1 回ずつだけ計算して累積で求める
//! （今までは $S_n$ を添字ごとに $\Sigma$ を展開し直していたので、添字は 4,096 まで・項が 2,000 を超えると 512 までだった）。
//!
//! X3: 1 行に $\sum_{k=a}^{\infty}$・広義積分だけを書いて値が出なかったとき、級数は部分和 $S_n$ の $n \to \infty$ の極限、
//! 広義積分は $F(R) = \int_a^R f\,dx$ の $R \to \infty$（有限の端 $c$ なら $R \to c$）の極限として、極限と同じパネルに出す
//! （[`series`]・[`improper`]）。判定（収束・発散・振動・判定できない）に、判定の目安（[`Hint`]。比・べき $p$ など）を添える。
//! 目安は証明ではない（$\sum \frac{1}{k \ln k}$ の項は 1 つの範囲では $k^{-1.1}$ に見える。2 つの範囲で $p$ がそろうことを求める）

use crate::eval::Program;
use crate::limit::{Behavior, Graph, Report};

/// 部分和の極限で調べる上の端の添字の上限（$2^{20}$）
pub(crate) const MAX_TERMS: u64 = 1 << 20;

/// 1 つの部分和で足す項の数の上限（始まりの添字が 0 や負でも、上の端 $2^{20}$ まで足せるように、その 2 倍）
const MAX_COUNT: u64 = 2 * MAX_TERMS;

/// 項をまとめて計算する数。途中の和（チェックポイント）もこの間隔で覚える
const BLOCK: usize = 4096;

/// 和に効かない項（和の 10⁻¹⁷ 倍以下）がこれだけ続いた後は、実数にならない項を飛ばす
const SETTLED: u32 = 64;

/// Neumaier の補償つき和（`sum_to_infinity` と同じ）の途中の状態。部分積（EL10）では、和は項の対数の和で、負の項の数と 0 の項も持つ
#[derive(Clone, Copy, Default)]
struct Acc {
    sum: f64,
    comp: f64,
    /// 和に効かない項が続いた数
    small: u32,
    /// 部分積の負の項の数
    negatives: u64,
    /// 部分積に 0 の項があった（その先の部分積は 0）
    zero: bool,
    /// 複素数の項の部分積（EL15）の、対数の虚部（偏角）の和と、その補償
    arg: f64,
    arg_comp: f64,
}

impl Acc {
    /// 複素数の項の部分積の項（値 `v` と対数の主値 `l`。文書 19 の EL15）を掛ける
    fn mul_complex(&mut self, v: num_complex::Complex64, l: num_complex::Complex64) {
        if self.zero {
            return;
        }
        if v.norm() == 0.0 {
            self.zero = true;
            return;
        }
        let ok = v.re.is_finite() && v.im.is_finite();
        self.add(if ok { l.re } else { f64::NAN });
        let t = l.im;
        let n = self.arg + t;
        self.arg_comp += if self.arg.abs() >= t.abs() { (self.arg - n) + t } else { (t - n) + self.arg };
        self.arg = n;
    }

    /// 部分積の項（値 `v` と対数 `l` = ln|v|）を掛ける。0 の項の後は対数を足さない（ln 0 = −∞ で和が NaN にならないように）
    fn mul(&mut self, v: f64, l: f64) {
        if self.zero {
            return;
        }
        if v == 0.0 {
            self.zero = true;
            return;
        }
        if v < 0.0 {
            self.negatives += 1;
        }
        // 実数にならない項（NaN）は、対数も NaN にして和と同じに扱う
        self.add(if v.is_nan() { f64::NAN } else { l });
    }

    fn add(&mut self, t: f64) {
        if !t.is_finite() {
            // 1/2^k・1/k! は k が大きいと途中の 2^k・k! があふれて NaN になる（1/∞ は NaN）。その前に項が和に効かなくなって
            // いれば（f64 の和はもう変わらない）、飛ばす。そうでなければ、その先の和は NaN
            if self.small < SETTLED {
                self.sum = f64::NAN;
            }
            return;
        }
        let n = self.sum + t;
        self.comp += if self.sum.abs() >= t.abs() { (self.sum - n) + t } else { (t - n) + self.sum };
        self.sum = n;
        let total = self.value();
        self.small = if total != 0.0 && t.abs() <= 1e-17 * total.abs() { self.small.saturating_add(1) } else { 0 };
    }

    fn value(self) -> f64 {
        self.sum + self.comp
    }
}

/// 部分和・部分積の項
enum Source<'a> {
    /// 和の項
    Sum(&'a Program),
    /// 積の項（値と対数。文書 19 の EL10: X2 の積の版）
    Product(&'a crate::product::Term<'a>),
    /// 複素数の項の積（文書 19 の EL15）。部分積の値は実部 $\operatorname{Re} P_n$
    ComplexProduct(&'a crate::product::Term<'a>),
}

/// 項 term(k)（k = start, start + 1, …）の部分和（か部分積）。項は 1 回ずつだけ計算し、[`BLOCK`] 項ごとの途中の和を覚えておいて、
/// 後から別の添字を聞かれても、近いチェックポイントから続きを足す。部分積は、項の対数の和と負の項の数を同じように累積する
pub(crate) struct PartialSums<'a> {
    term: Source<'a>,
    start: i64,
    /// `checkpoints[i]`: 初めの `i · BLOCK` 項の和
    checkpoints: Vec<Acc>,
}

impl<'a> PartialSums<'a> {
    pub(crate) fn new(term: &'a Program, start: i64) -> Self {
        Self { term: Source::Sum(term), start, checkpoints: vec![Acc::default()] }
    }

    /// 部分積 $P_n = \prod_{k=\text{start}}^{n} t(k)$（文書 19 の EL10）
    pub(crate) fn product(term: &'a crate::product::Term<'a>, start: i64) -> Self {
        Self { term: Source::Product(term), start, checkpoints: vec![Acc::default()] }
    }

    /// 複素数の項の部分積の実部 $\operatorname{Re} P_n$（文書 19 の EL15。積のパネルの点）
    pub(crate) fn complex_product(term: &'a crate::product::Term<'a>, start: i64) -> Self {
        Self { term: Source::ComplexProduct(term), start, checkpoints: vec![Acc::default()] }
    }

    /// 項 term(start + i)（i = from, from + 1, …, from + count − 1）を `acc` に足す（掛ける）
    fn accumulate(&self, acc: &mut Acc, from: u64, count: usize) {
        let ks: Vec<f64> = (0..count as u64).map(|i| (self.start + (from + i) as i64) as f64).collect();
        match self.term {
            Source::Sum(p) => {
                let mut out = vec![0.0; count];
                p.eval_batch_real(&[&ks], &mut out);
                out.into_iter().for_each(|t| acc.add(t));
            }
            Source::Product(t) => {
                let (vs, ls) = (t.values(&ks), t.logs(&ks));
                vs.into_iter().zip(ls).for_each(|(v, l)| acc.mul(v, l));
            }
            Source::ComplexProduct(t) => {
                let (vs, ls) = (t.complex_values(&ks), t.complex_logs(&ks));
                vs.into_iter().zip(ls).for_each(|(v, l)| acc.mul_complex(v, l));
            }
        }
    }

    /// 累積の状態から部分和（部分積）の値
    fn finish(&self, acc: Acc) -> f64 {
        match self.term {
            Source::Sum(_) => acc.value(),
            Source::Product(_) | Source::ComplexProduct(_) if acc.zero => 0.0,
            Source::ComplexProduct(_) => acc.value().exp() * (acc.arg + acc.arg_comp).cos(),
            Source::Product(_) => {
                let v = acc.value().exp();
                if acc.negatives % 2 == 1 {
                    -v
                } else {
                    v
                }
            }
        }
    }

    /// 初めの `count` 項の和（`count` ≤ [`MAX_COUNT`]）。実数でない項（NaN・∞）があれば、それより先は NaN（[`Acc::add`]）
    fn first(&mut self, count: u64, cursor: &mut Option<(u64, Acc)>) -> f64 {
        let block = (count / BLOCK as u64) as usize;
        while self.checkpoints.len() <= block {
            let last = *self.checkpoints.last().unwrap();
            let next = if last.value().is_finite() {
                let from = (self.checkpoints.len() - 1) as u64 * BLOCK as u64;
                let mut acc = last;
                self.accumulate(&mut acc, from, BLOCK);
                acc
            } else {
                Acc { sum: f64::NAN, ..Acc::default() }
            };
            self.checkpoints.push(next);
        }
        // 前に聞かれた添字が同じブロックの中で手前なら、そこから続ける（連続した添字の区間を 1 回で足す）
        let base = block as u64 * BLOCK as u64;
        let (from, mut acc) = match *cursor {
            Some((done, acc)) if done >= base && done <= count => (done, acc),
            _ => (base, self.checkpoints[block]),
        };
        if count > from && acc.value().is_finite() {
            self.accumulate(&mut acc, from, (count - from) as usize);
        }
        *cursor = Some((count, acc));
        self.finish(acc)
    }

    /// 添字 n（上の端）ごとの部分和 $S_n = \sum_{k=\text{start}}^{n} t(k)$。n < start は 0（空の和。部分積は 1）。
    /// n が整数でない・項が [`MAX_COUNT`] 個を超える・それまでの項に実数でないもの（和に効かなくなった後のものは除く）があれば NaN
    pub(crate) fn values(&mut self, ns: &[f64]) -> Vec<f64> {
        let mut order: Vec<usize> = (0..ns.len()).collect();
        order.sort_by(|&i, &j| ns[i].total_cmp(&ns[j]));
        let mut out = vec![f64::NAN; ns.len()];
        let mut cursor = None;
        for i in order {
            let n = ns[i];
            if !n.is_finite() || n.fract() != 0.0 {
                continue;
            }
            let count = n - self.start as f64 + 1.0;
            out[i] = if count <= 0.0 {
                if matches!(self.term, Source::Product(_) | Source::ComplexProduct(_)) {
                    1.0
                } else {
                    0.0
                }
            } else if count <= MAX_COUNT as f64 {
                self.first(count as u64, &mut cursor)
            } else {
                f64::NAN
            };
        }
        out
    }
}

/// 項 term(k)（k = start, start + 1, …）の部分和 $S_n$ を、n = `at`（上の端の添字）の所だけ返す
pub fn partial_sums(term: &Program, start: i64, at: &[u64]) -> Vec<f64> {
    let ns: Vec<f64> = at.iter().map(|&n| n as f64).collect();
    PartialSums::new(term, start).values(&ns)
}

// ---------------------------------------------------------------- X3: 級数・広義積分の判定と目安

/// 広義積分の $F(R)$ の $R$ の間隔の倍率（割り切れない 2 進の小数。整数の点だけで 0 になる $\sin 2\pi x$ のような見かけの収束を避ける。
/// 厳密値の道の `exact::hiprec::C` と同じ数）
const SPACING: f64 = 0.873_456_789_123_456_7;

/// 広義積分の $F(R)$ を調べる添字の上限（$R = m + h n$ の $n$）の候補。いちばん遠い所まで積分できたものを使う（[`end_limit`]）
const INTEGRAL_TERMS: [usize; 3] = [1 << 20, 1 << 12, 1 << 9];

/// 広義積分の $F(R)$ の 1 つの区間を分ける数の上限
const PIECE_PANELS: usize = 4096;

/// 広義積分の $F(R)$ の計算で、中身を計算してよい回数（1 行の分）
const INTEGRAL_EVALS: u64 = 3_000_000;

/// べき $p$ の 2 つの範囲の差がこれ以下なら「そろう」（計画の X3）
const POWER_AGREE: f64 = 0.02;

/// 「収束の目安」の側（∞ の端で $p > 1$、有限の端で $p < 1$）では、2 つの範囲の差が $|p - 1|$ のこの倍以下であることも求める。
/// $\frac{1}{k (\ln k)^q}$ の両対数の傾きは $1 + q / \ln k$ で、2 つの範囲の $p - 1$ の比はいつも 1.4 ほど（差は遠い範囲の $p - 1$ の 0.4 倍）。
/// $\sum \frac{1}{k \sqrt{\ln k}}$（発散）は差が 0.017 で、差 0.02 だけでは「収束の目安」と出てしまう
const POWER_DRIFT: f64 = 0.25;

/// べきの当てはめの残り（$\ln|a_k|$ の差）の上限。項が $k^{-p}$ の形でない（$\frac{2 + \sin k}{k}$）なら、べきとは言わない
const POWER_RESIDUAL: f64 = 0.05;

/// $p$ と 1 をくらべる幅（純粋なべき $k^{-1.001}$ の当てはめの丸めは $10^{-12}$ ほど）
const P_ONE: f64 = 1e-9;

/// 比 $\rho$ と 1 をくらべる幅（外挿の確かさ $10^{-9}$ の 1000 倍）
const RATIO_ONE: f64 = 1e-6;

/// 振動の幅・項の大きさの包絡を見る、続く標本の数
const WINDOW: usize = 256;

/// 遠い所の振動の幅（項の大きさ）が、手前の所のこの倍より小さければ「縮んでいる」
const NOT_SHRINKING: f64 = 0.99;

/// 判定の目安（計画の D11）。`TermNotZero` と `Alternating { zero: true }` は確かな理由、ほかは目安
#[derive(Clone, Debug, PartialEq)]
pub enum Hint {
    /// 項が 0 に近づかない（第 n 項判定法）。値は $|a_k|$ の行き先（$+\infty$、振動なら NaN）
    TermNotZero(f64),
    /// 比 $\rho = \lim |a_{k+1} / a_k|$
    Ratio(f64),
    /// $|a_k| \approx C k^{-p}$。`p` は $k \in [2^{10}, 2^{15}]$、`far` は $[2^{15}, 2^{20}]$ の両対数の傾き（符号を変えたもの）。
    /// `signed`: 調べた項の符号が全部同じ
    Power { p: f64, far: f64, stable: bool, signed: bool },
    /// 符号が交互で $|a_k|$ が単調に減る。`zero`: $|a_k| \to 0$ も数値で確かめた（ライプニッツの判定法で収束）
    Alternating { zero: bool },
    /// 積分の端 `at`（$\pm\infty$ か有限の端 $c$）での $|f| \approx C |x|^{-p}$（有限の端では $C |x - c|^{-p}$）。
    /// 範囲は $|x|$ が $2^{10}$〜$2^{15}$ と $2^{15}$〜$2^{20}$（有限の端は端からの距離が $L\,2^{-10}$〜$L\,2^{-15}$ と $L\,2^{-15}$〜$L\,2^{-20}$）
    EndPower { at: f64, p: f64, far: f64, stable: bool, signed: bool },
    /// 複素数の項の積（文書 19 の EL15）で、部分積の大きさ $\lvert P_n\rvert$ はこの値に近づくが、偏角が回り続ける（振動の確かな理由）
    Modulus(f64),
}

impl Hint {
    /// 目安の向き: `Some(true)` 収束の目安、`Some(false)` 発散の目安、`None` 決まらない（確かな理由の 2 つも None）
    pub fn suggests(&self) -> Option<bool> {
        match *self {
            Hint::Ratio(r) if r < 1.0 - RATIO_ONE => Some(true),
            Hint::Ratio(r) if r > 1.0 + RATIO_ONE => Some(false),
            Hint::Power { far, stable: true, signed, .. } => {
                // 符号が変わる項では、|a_k| の和が収束すれば（絶対収束）級数も収束するが、|a_k| の和の発散からは何も言えない
                let converges = far > 1.0 + P_ONE;
                (converges || signed).then_some(converges)
            }
            Hint::EndPower { at, far, stable: true, signed, .. } => {
                let converges = if at.is_infinite() { far > 1.0 + P_ONE } else { far < 1.0 - P_ONE };
                (converges || signed).then_some(converges)
            }
            _ => None,
        }
    }

    /// `MeshResult::convergence` の 6 個: [種類, 値, 値 2, 安定 (0/1), 向き (1 収束の目安・−1 発散の目安・0 決まらない), 端]。
    /// 種類は 1 項が 0 に近づかない・2 比・3 べき・4 交代・5 積分の端のべき・6 積の大きさ（偏角が回る）。
    /// 積（EL15）では、1 は「項が 1 に近づかない」（値は $a_k$ の行き先）、3 は $\lvert a_k - 1\rvert$ のべき
    fn flatten(&self) -> [f64; 6] {
        let toward = match self.suggests() {
            Some(true) => 1.0,
            Some(false) => -1.0,
            None => 0.0,
        };
        let b = |x: bool| f64::from(u8::from(x));
        match *self {
            Hint::TermNotZero(v) => [1.0, v, f64::NAN, 1.0, 0.0, f64::NAN],
            Hint::Ratio(r) => [2.0, r, f64::NAN, 1.0, toward, f64::NAN],
            Hint::Power { p, far, stable, .. } => [3.0, p, far, b(stable), toward, f64::NAN],
            Hint::Alternating { zero } => [4.0, b(zero), f64::NAN, 1.0, 0.0, f64::NAN],
            Hint::EndPower { at, p, far, stable, .. } => [5.0, p, far, b(stable), toward, at],
            Hint::Modulus(m) => [6.0, m, f64::NAN, 1.0, 0.0, f64::NAN],
        }
    }
}

/// 級数・広義積分の行の、判定に添えるもの（[`Report::convergence`]）
#[derive(Clone, Debug)]
pub struct Convergence {
    /// 級数（部分和 $S_n$）か、広義積分（$F(R)$）か。積（部分積 $P_n$）も級数の側
    pub series: bool,
    /// ∞ までの積（部分積 $P_n$。文書 19 の EL15）
    pub product: bool,
    /// 積分で $R$ にした端（−1 下の端、1 上の端）。級数は 1（上の端 $N$）
    pub moving: i8,
    /// 両方の端が広義の積分を分けた点（$F(R)$ はこの点と $R$ の間の積分）。分けていなければ NaN
    pub split: f64,
    pub hints: Vec<Hint>,
    /// 和の添字・積分の変数の名前（目安の文の $a_k$・$x 	o \infty$ に使う）
    pub index: String,
}

impl Convergence {
    /// `MeshResult::convergence`: `[種類 (1 級数・2 積分・3 積), R にした端, 分けた点, 目安の数, (目安の 6 個) × 目安の数]`
    pub fn flatten(&self) -> Vec<f64> {
        let kind = if self.product { 3.0 } else if self.series { 1.0 } else { 2.0 };
        let mut out = vec![kind, f64::from(self.moving), self.split, self.hints.len() as f64];
        out.extend(self.hints.iter().flat_map(Hint::flatten));
        out
    }
}

/// 項をまとめて計算する（実数にならない所は NaN）
fn eval(f: &Program, xs: &[f64]) -> Vec<f64> {
    let mut out = vec![0.0; xs.len()];
    f.eval_batch_real(&[xs], &mut out);
    out
}

/// 値の範囲（最大 − 最小）。有限でない値があれば NaN
fn width(values: &[f64]) -> f64 {
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for &v in values {
        if !v.is_finite() {
            return f64::NAN;
        }
        (lo, hi) = (lo.min(v), hi.max(v));
    }
    hi - lo
}

/// 部分和・$F(R)$ の列の「振動」は、振動の幅が縮んでいないときだけにする。幅がゆっくり縮む振動（$\sum \frac{(-1)^k}{k^{0.01}}$・
/// $\int_1^\infty \frac{\sin t}{t^{0.1}}\,dt$。どちらも収束する）は、数値では振動し続けるものと区別できないので「判定できない」。
/// `far`・`near`: 遠い所と手前の所の、続く標本（遠い所の幅が手前の [`NOT_SHRINKING`] 倍より小さければ、縮んでいる）
fn settle(report: &mut Report, far: &[f64], near: &[f64]) {
    if matches!(report.right, Behavior::Oscillates) && !(width(far) >= NOT_SHRINKING * width(near)) {
        report.right = Behavior::Unknown;
    }
}

/// 数列の極限 $\lim_{n\to\infty} \sum_{k=a}^{n}$（X2 の道）の「振動」を、[`settle`] で確かめる。`first`: 数列の最初の添字
pub(crate) fn settle_partial_sums(report: &mut Report, sums: &mut PartialSums, first: f64) {
    if matches!(report.right, Behavior::Oscillates) {
        let at = |from: f64| (0..WINDOW).map(|i| first - 1.0 + from + i as f64).collect::<Vec<_>>();
        let far = sums.values(&at((MAX_TERMS as usize - WINDOW + 1) as f64));
        let near = sums.values(&at(1024.0));
        settle(report, &far, &near);
    }
}

/// $\sum_{k=\text{start}}^{\infty} \text{term}(k)$ の部分和 $S_n$ の極限（X2 の道。添字 $2^{20}$ まで）と、判定の目安。
/// グラフは部分和の点、変数の名前は `variable`（$n$。部分和 $S_n$）。$2^{20}$ 項までに実数でない項がある（部分和が NaN）なら None
pub(crate) fn series(term: &Program, start: i64, variable: &str, index: &str) -> Option<Result<(Graph, Report), String>> {
    let mut sums = PartialSums::new(term, start);
    let first = start as f64;
    if sums.values(&[first - 1.0 + MAX_TERMS as f64])[0].is_nan() {
        return None;
    }
    let (graph, mut report) = {
        let mut sample = |ns: &[f64]| Ok(sums.values(ns));
        match crate::limit::partial_sums(&mut sample, variable, true, first) {
            Ok(r) => r,
            Err(e) => return Some(Err(e)),
        }
    };
    settle_partial_sums(&mut report, &mut sums, first);
    let hints = match series_hints(term, start) {
        Ok(h) => h,
        Err(e) => return Some(Err(e)),
    };
    report.convergence = Some(Box::new(Convergence { series: true, product: false, moving: 1, split: f64::NAN, hints, index: index.to_string() }));
    Some(graph.ok_or_else(|| "部分和のグラフが作れません".to_string()).map(|g| (g, report)))
}

/// 1 行に $\prod_{k=a}^{\infty}$ だけを書いて値が出なかった行（文書 19 の EL15・D21）: 部分積 $P_n$（EL10 の累積）の極限として、
/// 級数と同じパネルに出す。$P_n \to +\infty$ は「+∞ に発散」、$P_n \to 0$ は「0 に発散」（積の「収束」は 0 でない値に近づくことなので、
/// 画面が積の言い方にする）。`outcome` は値を出そうとした道（[`crate::product::product_to_infinity`]）の結果。
/// 複素数の項（D26）は $\operatorname{Re} P_n$ の点を描き、偏角が回り続ける（[`crate::product::ProdOutcome::Oscillates`]）なら判定を振動にして、
/// 大きさを理由に添える。$2^{20}$ 項までに値にならない項があれば None
pub(crate) fn product(
    term: &crate::product::Term,
    start: i64,
    variable: &str,
    index: &str,
    outcome: &crate::product::ProdOutcome,
    complex: bool,
) -> Option<Result<(Graph, Report), String>> {
    use crate::product::ProdOutcome;
    let mut sums = if complex { PartialSums::complex_product(term, start) } else { PartialSums::product(term, start) };
    let first = start as f64;
    if sums.values(&[first - 1.0 + MAX_TERMS as f64])[0].is_nan() {
        return None;
    }
    let (graph, mut report) = {
        let mut sample = |ns: &[f64]| Ok(sums.values(ns));
        match crate::limit::partial_sums(&mut sample, variable, true, first) {
            Ok(r) => r,
            Err(e) => return Some(Err(e)),
        }
    };
    settle_partial_sums(&mut report, &mut sums, first);
    let base = (start - 1).max(0) as f64;
    let at = |ks: &[f64]| -> Vec<f64> { ks.iter().map(|k| base + k).collect() };
    let mut hints = Vec::new();
    match *outcome {
        ProdOutcome::Oscillates { modulus } => {
            report.right = Behavior::Oscillates;
            hints.push(Hint::Modulus(modulus));
        }
        ProdOutcome::NotToOne if !complex => {
            // 項の行き先（添字 4,096 まで）
            let mut values = |ns: &[f64]| Ok(term.values(&at(ns)));
            let (_, limit) = match crate::limit::sequence(&mut values, "k", false, 1.0) {
                Ok(r) => r,
                Err(e) => return Some(Err(e)),
            };
            match limit.right {
                Behavior::Value(v) => hints.push(Hint::TermNotZero(v)),
                Behavior::Oscillates => hints.push(Hint::TermNotZero(f64::NAN)),
                Behavior::Unknown => {}
            }
        }
        _ => {}
    }
    if !complex && hints.is_empty() {
        // |a_k − 1| ≈ C k^{−p}: Σ|a_k − 1| が収束すれば積は絶対収束（0 の項が無ければ）、項 − 1 の符号が一定で p ≤ 1 なら発散
        let range = |from, to| {
            let ks = at(&power_points(from, to));
            let hs = term.minus_one(&ks);
            (power(&ks.iter().copied().zip(hs.iter().copied()).collect::<Vec<_>>()), hs)
        };
        let ((p, near), (far, distant)) = (range(10, 15), range(15, 20));
        if let (Some(p), Some(far)) = (p, far) {
            let window = term.minus_one(&(0..64).map(|i| base + 32768.0 + f64::from(i)).collect::<Vec<_>>());
            let sign = near[0].signum();
            let signed = near.iter().chain(&distant).chain(&window).all(|h| h.signum() == sign);
            hints.push(Hint::Power { p, far, stable: power_stable(p, far, far > 1.0 + P_ONE), signed });
        }
    }
    report.convergence = Some(Box::new(Convergence { series: true, product: true, moving: 1, split: f64::NAN, hints, index: index.to_string() }));
    Some(graph.ok_or_else(|| "部分積のグラフが作れません".to_string()).map(|g| (g, report)))
}

/// 両対数の傾きの当てはめ: $\ln|y|$ を $\ln|x|$ に最小二乗で合わせた傾きの −1 倍（$|y| \approx C|x|^{-p}$ の $p$）。
/// 0・有限でない値がある、当てはめの残りが [`POWER_RESIDUAL`] を超えるなら None（べきの形ではない）
pub(crate) fn power(points: &[(f64, f64)]) -> Option<f64> {
    let logs: Vec<(f64, f64)> = points.iter().map(|&(x, y)| (x.abs().ln(), y.abs().ln())).collect();
    if logs.iter().any(|(x, y)| !x.is_finite() || !y.is_finite()) || logs.len() < 3 {
        return None;
    }
    let n = logs.len() as f64;
    let (mx, my) = logs.iter().fold((0.0, 0.0), |(a, b), (x, y)| (a + x / n, b + y / n));
    let (sxy, sxx) = logs.iter().fold((0.0, 0.0), |(a, b), (x, y)| (a + (x - mx) * (y - my), b + (x - mx) * (x - mx)));
    let slope = sxy / sxx;
    let residual = logs.iter().map(|(x, y)| (y - my - slope * (x - mx)).abs()).fold(0.0, f64::max);
    (slope.is_finite() && residual <= POWER_RESIDUAL).then_some(-slope)
}

/// 2 つの範囲の $p$ がそろうか（[`POWER_AGREE`]・[`POWER_DRIFT`]）。`converging`: 遠い範囲の $p$ が「収束の目安」の側か
fn power_stable(p: f64, far: f64, converging: bool) -> bool {
    let d = (p - far).abs();
    d <= POWER_AGREE && (!converging || d <= POWER_DRIFT * (far - 1.0).abs())
}

/// 2 つの範囲の点（[`power`] の範囲）: 2 のべき $2^j$（$j = $ `from`〜`to`）と、その 3/2 倍
pub(crate) fn power_points(from: i32, to: i32) -> Vec<f64> {
    (from..=to).flat_map(|j| [2f64.powi(j), 1.5 * 2f64.powi(j)]).collect()
}

/// 級数の判定の目安（計画の X3 の 3）
fn series_hints(term: &Program, start: i64) -> Result<Vec<Hint>, String> {
    // 項を調べる添字は、始まりの添字の手前から数える（始まりが 1 なら k = 2^j そのもの）
    let base = (start - 1).max(0) as f64;
    let at = |ks: &[f64]| -> Vec<f64> { ks.iter().map(|k| base + k).collect() };
    let window = |from: f64| -> Vec<f64> { (0..WINDOW).map(|i| base + from + i as f64).collect() };
    let magnitude = |ks: &[f64]| -> Vec<f64> { eval(term, ks).into_iter().map(f64::abs).collect() };
    // 続く 256 項の |a_k| の最大（実数でない項があれば NaN）
    let largest = |ks: &[f64]| {
        let values = magnitude(ks);
        if values.iter().all(|v| v.is_finite()) { values.into_iter().fold(0.0, f64::max) } else { f64::NAN }
    };
    // 項の大きさの包絡が縮んでいないか: 2^20 の所と 2^10 の所
    let far = largest(&window(MAX_TERMS as f64 - WINDOW as f64));
    let envelope = far >= NOT_SHRINKING * largest(&window(1024.0));
    let mut hints = Vec::new();
    // 項の極限（|a_k| の数列の極限。添字 4,096 まで）。0 でない有限の値・振動は、2^20 の所の項もその大きさのまま
    // （包絡が縮んでいない）ときだけ「0 に近づかない」と言う（|sin k| / k^{0.01} は振動に見えるが、ゆっくり 0 に近づく）
    let mut abs = |ns: &[f64]| Ok(magnitude(&at(ns)));
    let (_, limit) = crate::limit::sequence(&mut abs, "k", false, 1.0)?;
    let toward = match limit.right {
        Behavior::Value(v) if v.is_infinite() => Some(v),
        Behavior::Value(v) if v > 0.5 * far && envelope => Some(v),
        Behavior::Oscillates if envelope => Some(f64::NAN),
        _ => None,
    };
    let zero = matches!(limit.right, Behavior::Value(v) if v == 0.0 || v.abs() < 0.5 * far);
    if let Some(v) = toward {
        // 確かな理由があれば、目安は出さない（計画の表の Σ (−1)^k）
        hints.push(Hint::TermNotZero(v));
        return Ok(hints);
    }
    // 比 |a_{k+1} / a_k|
    let mut ratio = |ns: &[f64]| {
        let ks = at(ns);
        let next: Vec<f64> = ks.iter().map(|k| k + 1.0).collect();
        Ok(magnitude(&next).into_iter().zip(magnitude(&ks)).map(|(b, a)| b / a).collect())
    };
    let (_, rho) = crate::limit::sequence(&mut ratio, "k", false, 1.0)?;
    if let Behavior::Value(r) = rho.right {
        if r.is_finite() {
            hints.push(Hint::Ratio(r));
        }
    }
    // 続く 64 項の窓（2^10・2^15・2^20 の所）。符号の確かめに使う（べきの点は 2^j と 3·2^(j−1) で、全部偶数の添字になる。
    // (−1)^k の符号の変わり方は、続く項でないと見えない）
    let windows: Vec<Vec<f64>> = [1024.0, 32768.0, MAX_TERMS as f64 - 64.0]
        .iter()
        .map(|&from| eval(term, &(0..64).map(|i| base + from + i as f64).collect::<Vec<_>>()))
        .collect();
    // べき: 2 つの範囲の両対数の傾き
    let range = |from, to| {
        let ks = at(&power_points(from, to));
        let values = eval(term, &ks);
        (power(&ks.iter().copied().zip(values.iter().copied()).collect::<Vec<_>>()), values)
    };
    let ((p, first), (far, second)) = (range(10, 15), range(15, 20));
    if let (Some(p), Some(far)) = (p, far) {
        let sign = first[0].signum();
        let signed = first.iter().chain(&second).chain(windows.iter().flatten()).all(|v| v.signum() == sign);
        hints.push(Hint::Power { p, far, stable: power_stable(p, far, far > 1.0 + P_ONE), signed });
    }
    // 交代: 窓の中で符号が交互・|a_k| が真に減る。窓どうしでも減っている
    let alternating = windows.iter().all(|w| {
        w.iter().all(|v| v.is_finite() && *v != 0.0) && w.windows(2).all(|p| p[0].signum() != p[1].signum() && p[1].abs() < p[0].abs())
    }) && windows.windows(2).all(|p| p[1][0].abs() < p[0][63].abs());
    if alternating {
        hints.push(Hint::Alternating { zero });
    }
    Ok(hints)
}

/// 広義積分の、R にする端の動き方: 添字 $n$ から $R$
#[derive(Clone, Copy)]
enum End {
    /// $R = m + h n$（+∞ の端）
    Up { m: f64, h: f64 },
    /// $R = m - h n$（−∞ の端）
    Down { m: f64, h: f64 },
    /// $R = c + (m - c)\,C / n$（有限の端 $c$。$n = C$ で $R = m$）
    Toward { c: f64, m: f64 },
}

impl End {
    fn at(self, n: f64) -> f64 {
        match self {
            End::Up { m, h } => m + h * n,
            End::Down { m, h } => m - h * n,
            End::Toward { c, m } => c + (m - c) * (SPACING / n),
        }
    }

    /// $R = m$ になる添字
    fn origin(self) -> f64 {
        match self {
            End::Up { .. } | End::Down { .. } => 0.0,
            End::Toward { .. } => SPACING,
        }
    }

    /// 近づく先（$\pm\infty$ か $c$）
    fn target(self) -> f64 {
        match self {
            End::Up { .. } => f64::INFINITY,
            End::Down { .. } => f64::NEG_INFINITY,
            End::Toward { c, .. } => c,
        }
    }

    /// $R$ がこの端の側から近づく向き（パネルの向き。有限の端だけ ±1。下の端 c は右から、上の端は左から）
    fn side(self) -> i8 {
        match self {
            End::Toward { c, m } if m > c => 1,
            End::Toward { .. } => -1,
            _ => 0,
        }
    }

    /// 下の端か（$F(R) = \int_R^m f$）
    fn lower(self) -> bool {
        match self {
            End::Up { .. } => false,
            End::Down { .. } => true,
            End::Toward { c, m } => c < m,
        }
    }
}

/// 広義積分の $F(R)$（$R$ にする端に向かう積分）を、$R$ の区間ごとの積分の和で求める。区間の端の値を覚えて、続きから足す
struct Accumulated<'a> {
    f: &'a Program,
    end: End,
    /// (n, F)（n の昇順）。最初は $(R = m$ の添字$, 0)$
    known: Vec<(f64, f64)>,
    /// 中身を計算してよい残りの回数
    left: u64,
}

impl<'a> Accumulated<'a> {
    fn new(f: &'a Program, end: End) -> Self {
        Self { f, end, known: vec![(end.origin(), 0.0)], left: INTEGRAL_EVALS }
    }

    /// 添字 n ごとの $F(R(n))$。n が $R = m$ の添字より手前・計算の回数を使い切った・中身が定義されない所は NaN。
    /// 中身があふれた（同じ符号の ∞）所から先は ±∞
    fn values(&mut self, ns: &[f64]) -> Vec<f64> {
        let mut order: Vec<usize> = (0..ns.len()).collect();
        order.sort_by(|&i, &j| ns[i].total_cmp(&ns[j]));
        let mut out = vec![f64::NAN; ns.len()];
        for i in order {
            let n = ns[i];
            if !(n >= self.end.origin()) || !n.is_finite() {
                continue;
            }
            let k = self.known.partition_point(|p| p.0 <= n) - 1;
            let (from, base) = self.known[k];
            if from == n {
                out[i] = base;
                continue;
            }
            let (r0, r1) = (self.end.at(from), self.end.at(n));
            // あふれた F（±∞）の先も ±∞（逆向きの ∞ を足せば NaN）
            let v = if base.is_nan() { f64::NAN } else { base + self.piece(r0.min(r1), r0.max(r1)) };
            self.known.insert(k + 1, (n, v));
            out[i] = v;
        }
        out
    }

    /// $[a, b]$ の積分（ガウス・クロンロッド 15 点の区間を、誤差の大きいものから半分に分けていく。誤差の見積もりは QUADPACK の qk15 と同じ）。
    /// 誤差の合計が $\int |f|$ の $10^{-13}$ 倍以下で止める（打ち消し合って値が 0 に近い区間、$\sin$ の周期の整数倍でも、細かく分け続けない）。
    /// 回数を使い切る・区間が [`PIECE_PANELS`] を超える・中身が有限でなければ NaN
    fn piece(&mut self, a: f64, b: f64) -> f64 {
        use crate::quad::{WG, WGK, XGK};
        use std::collections::BinaryHeap;
        if !(a < b) {
            return if a == b { 0.0 } else { f64::NAN };
        }
        /// 区間 1 つ: (誤差, 値, |f| の積分, a, b)。誤差の大きい順に取り出す
        #[derive(Clone, Copy)]
        struct Panel(f64, f64, f64, f64, f64);
        impl PartialEq for Panel {
            fn eq(&self, other: &Self) -> bool {
                self.0.total_cmp(&other.0).is_eq()
            }
        }
        impl Eq for Panel {}
        impl PartialOrd for Panel {
            fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
                Some(self.cmp(other))
            }
        }
        impl Ord for Panel {
            fn cmp(&self, other: &Self) -> std::cmp::Ordering {
                self.0.total_cmp(&other.0)
            }
        }
        let rule = |f: &Program, left: &mut u64, a: f64, b: f64| -> Option<Panel> {
            *left = left.checked_sub(15)?;
            let (c, h) = (0.5 * (a + b), 0.5 * (b - a));
            let mut xs = [c; 15];
            for j in 0..7 {
                xs[1 + 2 * j] = c - h * XGK[j];
                xs[2 + 2 * j] = c + h * XGK[j];
            }
            let fs = eval(f, &xs);
            if fs.iter().any(|v| v.is_nan()) {
                return None;
            }
            if let Some(&inf) = fs.iter().find(|v| v.is_infinite()) {
                // 中身があふれた（e^x の遠く）: 符号がそろっていれば、積分もあふれる（±∞）。そろわなければ求まらない
                return fs.iter().all(|v| v.signum() == inf.signum() || *v == 0.0).then_some(Panel(0.0, inf, f64::INFINITY, a, b));
            }
            let (mut k, mut g, mut abs) = (WGK[7] * fs[0], WG[3] * fs[0], WGK[7] * fs[0].abs());
            for j in 0..7 {
                let (f1, f2) = (fs[1 + 2 * j], fs[2 + 2 * j]);
                k += WGK[j] * (f1 + f2);
                abs += WGK[j] * (f1.abs() + f2.abs());
                if j % 2 == 1 {
                    g += WG[j / 2] * (f1 + f2);
                }
            }
            let mean = 0.5 * k;
            let mut asc = WGK[7] * (fs[0] - mean).abs();
            for j in 0..7 {
                asc += WGK[j] * ((fs[1 + 2 * j] - mean).abs() + (fs[2 + 2 * j] - mean).abs());
            }
            let (asc, abs) = (asc * h.abs(), abs * h.abs());
            let mut err = ((k - g) * h).abs();
            if asc != 0.0 && err != 0.0 {
                err = asc * (200.0 * err / asc).powf(1.5).min(1.0);
            }
            err = err.max(50.0 * f64::EPSILON * abs);
            Some(Panel(err, k * h, abs, a, b))
        };
        let Some(first) = rule(self.f, &mut self.left, a, b) else { return f64::NAN };
        if first.1.is_infinite() {
            return first.1;
        }
        let mut heap = BinaryHeap::from([first]);
        let (mut err, mut abs) = (first.0, first.2);
        let mut splits = 0usize;
        while err > 1e-13 * abs && err > f64::MIN_POSITIVE {
            let Some(Panel(e, _, s, pa, pb)) = heap.pop() else { break };
            let mid = 0.5 * (pa + pb);
            if !(mid > pa && mid < pb) || heap.len() + 2 > PIECE_PANELS {
                return f64::NAN;
            }
            let (Some(l), Some(r)) = (rule(self.f, &mut self.left, pa, mid), rule(self.f, &mut self.left, mid, pb)) else { return f64::NAN };
            if let Some(inf) = [l.1, r.1].into_iter().find(|v| v.is_infinite()) {
                return inf;
            }
            err += l.0 + r.0 - e;
            abs += l.2 + r.2 - s;
            heap.push(l);
            heap.push(r);
            splits += 1;
            if splits % 64 == 0 {
                // 足し引きの丸めがたまらないように、ときどき足し直す
                (err, abs) = heap.iter().fold((0.0, 0.0), |t, p| (t.0 + p.0, t.1 + p.2));
            }
        }
        heap.iter().map(|p| p.1).sum()
    }
}

/// 広義積分の 1 つの端の $F(R)$ の極限（[`crate::limit::accumulated`]）。グラフの点 $(R, F(R))$ も返す。
/// `view`: 表示範囲の横（$R$ が表示範囲に入る所は、グラフのために細かく計算する）。
/// いちばん遠い $R$ までの積分が求まらない（中身が定義されない所がある・振動が速すぎて計算の回数が足りない）なら None
fn end_limit(f: &Program, end: End, variable: &str, view: (f64, f64)) -> Result<Option<(Vec<[f64; 2]>, Report)>, String> {
    let mut acc = Accumulated::new(f, end);
    // 調べる添字の上限: 2^20 まで積分できればそこまで（対数の速さの発散 ∫ dx/x は、倍にするごとの増分 ln 2 + O(1/R) を外挿するので遠くまで要る）。
    // 振動する中身（∫ sin x dx）は長い区間の積分が重いので 2^12、それでも求まらなければ 2^9。
    // 中身があふれる（∫_{−∞}^0 e^{−x} dx）所から先は F = ±∞ で、数列の判定があふれる前の増え方から発散を見る
    let Some(last) = INTEGRAL_TERMS.into_iter().find(|&n| !acc.values(&[n as f64])[0].is_nan()) else { return Ok(None) };
    let (_, mut report) = {
        let mut sample = |ns: &[f64]| Ok(acc.values(ns));
        crate::limit::accumulated(&mut sample, variable, last)?
    };
    // 振動の幅を、最後の 24 個の添字の区間（と、その 1/32 の所）で細かく見る
    if matches!(report.right, Behavior::Oscillates) {
        let dense = |last: f64| -> Vec<f64> { (0..WINDOW).map(|i| last - 23.0 + 23.0 * i as f64 / (WINDOW - 1) as f64).collect() };
        let far = acc.values(&dense(last as f64));
        let near = acc.values(&dense(last as f64 / 32.0));
        settle(&mut report, &far, &near);
    }
    // グラフ: 判定に使った点（添字 → R）と、表示範囲の中の 129 点
    let m = end.at(end.origin());
    let (lo, hi) = view;
    let range = match end {
        End::Up { .. } => (m, hi),
        End::Down { .. } => (lo, m),
        End::Toward { c, .. } => (c.min(m).max(lo), c.max(m).min(hi)),
    };
    let mut ns: Vec<f64> = std::mem::take(&mut report.lesson).into_iter().map(|p| p[0]).collect();
    if range.0 < range.1 {
        for i in 0..=128 {
            let r = range.0 + (range.1 - range.0) * f64::from(i) / 128.0;
            let n = match end {
                End::Up { m, h } => (r - m) / h,
                End::Down { m, h } => (m - r) / h,
                End::Toward { c, m } => SPACING * (m - c) / (r - c),
            };
            if n.is_finite() && n >= end.origin() {
                ns.push(n);
            }
        }
    }
    let values = acc.values(&ns);
    let mut points: Vec<[f64; 2]> = ns.iter().zip(values).map(|(&n, v)| [end.at(n), v]).collect();
    points.push([m, 0.0]);
    points.sort_by(|a, b| a[0].total_cmp(&b[0]));
    points.dedup_by(|a, b| a[0] == b[0]);
    // 近づく先と向き（+∞ 以外は数列の形の判定を、その端の言葉に直す）
    let behavior = std::mem::replace(&mut report.right, Behavior::Unknown);
    report.target = end.target();
    report.side = end.side();
    report.sequence = false;
    if end.side() < 0 || end.target() == f64::NEG_INFINITY {
        report.left = behavior;
    } else {
        report.right = behavior;
    }
    Ok(Some((points, report)))
}

/// 端の判定の悪さ（大きいほど先に見せる）: 発散 > 振動 > 判定できない > 収束
fn rank(report: &Report) -> u8 {
    match report.value() {
        Ok(v) if v.is_finite() => 0,
        Ok(_) => 3,
        Err(_) if matches!(report.left, Behavior::Oscillates) || matches!(report.right, Behavior::Oscillates) => 2,
        Err(_) => 1,
    }
}

/// $\int_a^b f\,dx$ の広義の端（$\pm\infty$ か、中身が有限でない有限の端）ごとの $F(R)$ の極限と、端の $|f|$ のべきの目安。
/// 広義の端が無ければ None（区間の中の特異点などは、今までの誤りのまま）。両方の端が広義なら、間の点 $m$ で分けて端ごとに調べ、
/// 悪いほう（発散・振動・判定できない）の端を見せる。両方とも収束すれば、もう一方の値を足して積分全体の値にする
pub(crate) fn improper(f: &Program, a: f64, b: f64, variable: &str, index: &str, view: (f64, f64)) -> Option<Result<(Graph, Report), String>> {
    if !(a < b) {
        return None;
    }
    let singular = |x: f64| x.is_infinite() || !eval(f, &[x])[0].is_finite();
    let (lower, upper) = (singular(a), singular(b));
    if !lower && !upper {
        return None;
    }
    let m = match (lower, upper) {
        (true, true) => match (a.is_finite(), b.is_finite()) {
            (true, true) => 0.5 * (a + b),
            (true, false) => a + a.abs().max(1.0),
            (false, true) => b - b.abs().max(1.0),
            (false, false) => 0.0,
        },
        (true, false) => b,
        _ => a,
    };
    let make = |c: f64| -> End {
        if c == f64::INFINITY {
            End::Up { m, h: SPACING * m.abs().max(1.0) }
        } else if c == f64::NEG_INFINITY {
            End::Down { m, h: SPACING * m.abs().max(1.0) }
        } else {
            End::Toward { c, m }
        }
    };
    let ends: Vec<End> = [(lower, a), (upper, b)].into_iter().filter(|e| e.0).map(|e| make(e.1)).collect();
    let mut results = Vec::with_capacity(ends.len());
    let mut hints = Vec::new();
    for &end in &ends {
        match end_limit(f, end, variable, view) {
            Ok(Some(r)) => results.push(r),
            Ok(None) => return None,
            Err(e) => return Some(Err(e)),
        }
        hints.extend(end_power(f, end));
    }
    // 見せる端: 悪いほう（同じなら上の端）
    let shown = (0..results.len()).max_by_key(|&i| rank(&results[i].1)).unwrap_or(0);
    let (mut points, mut report) = results[shown].clone();
    let mut split = if ends.len() == 2 { m } else { f64::NAN };
    if ends.len() == 2 && results.iter().all(|r| rank(&r.1) == 0) {
        // 両方の端で収束: もう一方の端の極限を足して、F(R) を積分の端から R までにする
        let other = results[1 - shown].1.value().unwrap_or(f64::NAN);
        for p in &mut points {
            p[1] += other;
        }
        for b in [&mut report.left, &mut report.right] {
            if let Behavior::Value(v) = b {
                *v += other;
            }
        }
        split = f64::NAN;
    }
    // 片方の端で −∞、もう片方で +∞ に発散する（∫_{−∞}^∞ x dx）: 積分の値は ∞ − ∞ で、+∞ でも −∞ でもない。片方の端だけを見て
    // 「+∞ に発散」と言わない（両端を同時に動かした値は、動かし方で何にでもなる）
    if let [Ok(low), Ok(high)] = results.iter().map(|r| r.1.value()).collect::<Vec<_>>().as_slice() {
        if low.is_infinite() && high.is_infinite() && low.signum() != high.signum() {
            (report.left, report.right) = (Behavior::Unknown, Behavior::Unknown);
            let text = crate::limit::number_text;
            crate::expand::add_note(&format!("下の端の側は {}、上の端の側は {} に発散するので、積分の値はありません", text(*low), text(*high)));
        }
    }
    let end = ends[shown];
    report.convergence = Some(Box::new(Convergence {
        series: false, product: false, moving: if end.lower() { -1 } else { 1 }, split, hints, index: index.to_string(),
    }));
    Some(Ok((Graph::Sampled(points), report)))
}

/// 積分の端の $|f|$ のべき（計画の X3 の 3）。∞ の端は $|x| = 2^j$、有限の端 $c$ は端からの距離 $L\,2^{-j}$（$L = |m - c|$）。
/// 中身の符号は、べきの点のほかに $2^{10}$・$2^{15}$・$2^{20}$ の所の 64 点ずつでも確かめる（$\frac{\sin x}{x^2}$ のように符号が変わる中身では、
/// $|f|$ の積分の収束（絶対収束）しか言えない）
fn end_power(f: &Program, end: End) -> Option<Hint> {
    let m = end.at(end.origin());
    let at = end.target();
    // 端からの「遠さ」d（∞ の端では |x|、有限の端では 1/距離 の倍率）を x にする
    let x = |d: f64| match end {
        End::Up { .. } => m.max(0.0) + d,
        End::Down { .. } => m.min(0.0) - d,
        End::Toward { c, m } => c + (m - c) / d,
    };
    let fit = |from: i32, to: i32| -> (Option<f64>, Vec<f64>) {
        let xs: Vec<f64> = power_points(from, to).into_iter().map(x).collect();
        let values = eval(f, &xs);
        let points: Vec<(f64, f64)> = xs.iter().zip(&values).map(|(&x, &y)| (if at.is_finite() { x - at } else { x }, y)).collect();
        (power(&points), values)
    };
    let ((p, first), (far, second)) = (fit(10, 15), fit(15, 20));
    let (p, far) = (p?, far?);
    let dense: Vec<f64> = [1024.0, 32768.0, MAX_TERMS as f64]
        .iter()
        .flat_map(|&d| (0..64).map(move |i| d * (1.0 + 0.5 * f64::from(i) / 63.0)))
        .map(x)
        .collect();
    let sign = first[0].signum();
    let signed = first.iter().chain(&second).chain(&eval(f, &dense)).all(|v| v.signum() == sign);
    let converging = if at.is_finite() { far < 1.0 - P_ONE } else { far > 1.0 + P_ONE };
    Some(Hint::EndPower { at, p, far, stable: power_stable(p, far, converging), signed })
}
