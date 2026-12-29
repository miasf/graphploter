//! 入れ子の … の値（計画 `docs/plan-ellipsis.md` = 文書 19 の 2.4・EL3）。
//!
//! 読み取り（`ellipsis::nest`）は、入れ子を `@seqlim(m, ∞) #nest(m, 文脈, 種, 前置き, 確かめ)` に書き直す。
//! 文脈 $C_j(T)$ は穴 `#T` と周期の番号 `#j`（1 から）の式、種は `#j` の式（$m$ 段の打ち切りでは $j = m + 1$ の値）、
//! 前置き $P(T)$ は `#T` の式。$m$ 段の打ち切りの値は $T^{(m)} = P\bigl(C_1(C_2(\cdots C_m(t_0)\cdots))\bigr)$。
//! 展開の段（`expand.rs` の数列の極限）がこれを命令列にして [`Nest`] を作り、数列の極限の判定に渡す。
//!
//! - 自分に似た入れ子（B。文脈が `#j` を使わない）は前から $T_{j+1} = F(T_j)$ と計算し、計算した段を覚えて続きから計算する。
//!   1 段の計算は、漸化式の行（`a_{n+1} = F(a_n)`）の項と同じ道（複素数の命令列を 1 点で計算し、虚部が無視できれば実部）なので、
//!   同じ式を漸化式で書いた行の $\lim a_n$ とビットまで同じ値になる
//! - 番号が進む入れ子（C）は、段の数 $m$ ごとに内側から $j = m, m - 1, \dots, 1$ の順に計算し直す（頼まれた段をまとめて、
//!   同じ $j$ の所を 1 回の命令列の計算で）
//! - 座標を使う入れ子（$x^{x^{\cdots}}$。EL4）は、点ごとの極限（`pointwise.rs`）が点ごとに [`Nest::at`] で座標の値を入れた入れ子を作る。
//!   文脈・種・前置きの命令列の変数は、座標の後ろに穴・番号を並べたもの
//! - B は、ある段の値が $p$（1〜4）段前の値とビットまで同じになったら、そこから先は周期 $p$ でくり返す（$F$ は段によらない）。
//!   そこで計算をやめ、深い段はくり返しから読む（収束した点・あふれた点・値の無い点は数段〜数千段でそうなる。点ごとの極限が添字
//!   $2^{20}$ まで調べ直しても重くならない）
//! - B は、文脈を穴で微分した $F'(T)$ の命令列も持ち（[`Nest::with_slope`]）、くり返しに入らない段から不動点 $T^*$ の道で極限を決める
//!   （計画 `docs/plan-bugfix.md` の 2.4。[`Nest::fixed_point`]）。ニュートン法で $F(T^*) = T^*$ を解き、$\lvert F'\rvert \le q < 1$ で
//!   自分の中へ写る区間（区間演算で確かめる）に段の値が入っていれば収束、$\lvert F'(T^*)\rvert \approx 1$（中立）なら両側から吸い込んで
//!   段の値が単調に近づくときだけ「収束（とても遅い）」。反発する不動点・決まらないときは、今までの道（段を前から計算して判定）のまま

use crate::eval::{as_real, Program};
use crate::interval::{Interval, Range};
use num_complex::Complex64 as C;

/// 書き直した入れ子の記法の名前（`Expr::Op`）
pub const OP: &str = "#nest";
/// 文脈・前置きの穴の名前
pub const HOLE: &str = "#T";
/// 文脈・種の周期の番号の名前（1 から）
pub const INDEX: &str = "#j";

/// 覚えておく段の数の上限（B。これより深い段は覚えずに計算する）
const MAX_TRACE: usize = 1 << 22;

/// 不動点を探すニュートン法の回数の上限（重根（中立の不動点）では 1 回ごとに誤差が 1/2〜2/3 にしか縮まないので多め）
const NEWTON_STEPS: usize = 100;
/// 中立とみなす $\lvert F'(T^*)\rvert$ の 1 からのずれ（これより縮む不動点は、縮む区間を区間演算で確かめられたときだけ収束）
const NEUTRAL: f64 = 1e-3;
/// 縮む区間を確かめるときに区間を分ける数（区間演算は区間が広いと値の範囲を広く見積もる）
const PIECES: [usize; 2] = [16, 128];

/// 不動点の道（計画 `docs/plan-bugfix.md` の 2.4。[`Nest::fixed_point`]）の答え
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fixed {
    /// 段の値が、$\lvert F'\rvert \le q < 1$ で自分の中へ写る区間（縮む区間）に入った: 極限は不動点（前置きを付けた値）
    Converges(f64),
    /// 中立の不動点（$\lvert F'(T^*)\rvert \approx 1$）に両側から吸い込まれ、段の値が単調に近づく（収束がとても遅い）。
    /// `error` は段 `step` の値と極限の差（前置きを付けた値で）
    Slow { value: f64, step: usize, error: f64 },
    /// 段の値が、$F \circ F$ の縮む区間に入った周期 2 のくり返し（前置きを付けた値。添字を 2 で割った余り 0, 1 の順）
    Cycle([f64; 2]),
}

/// 入れ子の値（[`Nest::values`]）
#[derive(Clone)]
pub struct Nest {
    /// 文脈 $C_j(T)$（変数は [`HOLE`]・[`INDEX`] の順）
    step: Program,
    /// 種（変数は [`INDEX`]）
    seed: Program,
    /// 前置き $P(T)$（変数は [`HOLE`]）。無ければ $P(T) = T$
    prefix: Option<Program>,
    /// 文脈か種が番号を使う（C）
    progressive: bool,
    /// 種を数に置き換える（D11 の確かめ）
    seed_value: Option<f64>,
    /// B の計算した段 $T_0, T_1, \dots$（前置きの前）
    trace: Vec<f64>,
    /// B の段がくり返しに入ったか（くり返しの長さ $p$。`trace` の最後の $p$ 個がくり返す。EL4）
    period: Option<usize>,
    /// 座標の値（命令列の最初の変数。座標を使わない入れ子では空。EL4）
    at: Vec<f64>,
    /// 文脈の導関数 $F'(T)$（変数は `step` と同じ。B だけ。不動点の道 [`Nest::fixed_point`]）
    slope: Option<Program>,
}

/// 2 つの段の値が同じ（ビットまで。NaN どうしも同じ）
fn same_bits(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

/// 漸化式の項と同じ実数の値（虚部が無視できないほど大きければ NaN）
fn real(v: C) -> f64 {
    if v.im == 0.0 || as_real(v).is_finite() {
        v.re
    } else {
        f64::NAN
    }
}

impl Nest {
    pub fn new(step: Program, seed: Program, prefix: Option<Program>, progressive: bool) -> Nest {
        Nest { step, seed, prefix, progressive, seed_value: None, trace: Vec::new(), period: None, at: Vec::new(), slope: None }
    }

    /// 文脈の導関数 $F'(T)$ の命令列（変数は文脈と同じ）を付けた入れ子（不動点の道。番号が進む入れ子（C）では使わない）
    pub fn with_slope(mut self, slope: Option<Program>) -> Nest {
        self.slope = if self.progressive { None } else { slope };
        self
    }

    /// 種を数 `t0` にした入れ子（D11: 種で値が変わるかの確かめ）
    pub fn with_seed(&self, t0: f64) -> Nest {
        Nest { seed_value: Some(t0), trace: Vec::new(), period: None, ..self.clone() }
    }

    /// 座標の値 `at` を入れた入れ子（EL4。命令列の最初の変数が座標）
    pub fn at(&self, at: &[f64]) -> Nest {
        Nest { at: at.to_vec(), trace: Vec::new(), period: None, ..self.clone() }
    }

    /// 番号が進む入れ子（C）か
    pub fn progressive(&self) -> bool {
        self.progressive
    }

    /// 命令列を `n` 点で計算する。入力は座標の値（`n` 個ずつくり返す）の後ろに `tail`
    fn eval(&self, prog: &Program, tail: &[&[f64]], out: &mut [C]) {
        if self.at.is_empty() {
            prog.eval_batch(tail, out);
            return;
        }
        let n = out.len();
        // 1 点（B の 1 段）は、入力の並びを作らずに座標の値をそのまま渡す（点ごとの極限は 1 点で数千段を計算する）
        if n == 1 && self.at.len() + tail.len() <= 8 {
            let mut inputs: [&[f64]; 8] = [&[]; 8];
            for (slot, v) in inputs.iter_mut().zip(&self.at) {
                *slot = std::slice::from_ref(v);
            }
            inputs[self.at.len()..self.at.len() + tail.len()].copy_from_slice(tail);
            prog.eval_batch(&inputs[..self.at.len() + tail.len()], out);
            return;
        }
        let columns: Vec<Vec<f64>> = self.at.iter().map(|&v| vec![v; n]).collect();
        let mut inputs: Vec<&[f64]> = columns.iter().map(Vec::as_slice).collect();
        inputs.extend_from_slice(tail);
        prog.eval_batch(&inputs, out);
    }

    fn seed_at(&self, j: f64) -> f64 {
        if let Some(t0) = self.seed_value {
            return t0;
        }
        let mut out = [C::default()];
        self.eval(&self.seed, &[&[j]], &mut out);
        real(out[0])
    }

    /// 段の数 `ms`（0 以上の整数。ほかは NaN）ごとの打ち切りの値 $T^{(m)}$
    pub fn values(&mut self, ms: &[f64]) -> Vec<f64> {
        let out = if self.progressive { self.progressive_values(ms) } else { self.self_similar_values(ms) };
        self.with_prefix(out)
    }

    /// 前置きの前の値 $T$ に前置き $P(T)$ を付ける
    fn with_prefix(&self, out: Vec<f64>) -> Vec<f64> {
        let Some(prefix) = &self.prefix else { return out };
        let mut v = vec![C::default(); out.len()];
        self.eval(prefix, &[&out], &mut v);
        v.into_iter().map(real).collect()
    }

    /// B の入れ子に、点ごとの座標 `ats` を入れた列（[`Lane`]。EL4）。段は種 $T_0$ だけ計算してある。
    /// 続きは [`Nest::advance`] ですべての点をそろえて計算する（1 段の命令列の計算 1 回ですべての点。1 点ずつより呼び出しの手間が少ない）
    pub fn lanes(&self, ats: &[Vec<f64>]) -> Vec<Lane> {
        ats.iter()
            .map(|at| {
                let nest = self.at(at);
                let t0 = nest.seed_at(1.0);
                Lane { nest, dense: vec![t0], marks: Vec::new(), cycle: None, tip: 0, recent: vec![t0] }
            })
            .collect()
    }

    /// 列 `lanes` のうち `which` の点を、段 `last` まで（くり返しに入ったらそこまで）そろえて前から計算する（B だけ）。
    /// 段 `dense` より前の値は全部、それより先は `marks`（小さい順）の段の値だけを覚える。`which` の点は同じ段まで計算してあること
    pub fn advance(&self, lanes: &mut [Lane], which: &[usize], dense: usize, marks: &[usize], last: usize) {
        let mut active: Vec<usize> = which.iter().copied().filter(|&i| lanes[i].cycle.is_none() && lanes[i].tip < last).collect();
        let Some(&first) = active.first() else { return };
        let mut j = lanes[first].tip + 1;
        let coords = self.at.len().max(lanes[first].nest.at.len());
        let mut columns: Vec<Vec<f64>> = vec![Vec::new(); coords];
        let (mut t, mut js, mut out): (Vec<f64>, Vec<f64>, Vec<C>) = (Vec::new(), Vec::new(), Vec::new());
        let mut changed = true;
        let mut mark = marks.partition_point(|&m| m < j);
        while !active.is_empty() && j <= last {
            if changed {
                for (k, col) in columns.iter_mut().enumerate() {
                    col.clear();
                    col.extend(active.iter().map(|&i| lanes[i].nest.at[k]));
                }
                js.resize(active.len(), 0.0);
                out.resize(active.len(), C::default());
            }
            t.clear();
            t.extend(active.iter().map(|&i| lanes[i].recent[0]));
            js.fill(j as f64);
            let mut inputs: Vec<&[f64]> = columns.iter().map(Vec::as_slice).collect();
            inputs.push(&t);
            inputs.push(&js);
            self.step.eval_batch(&inputs, &mut out);
            while mark < marks.len() && marks[mark] < j {
                mark += 1;
            }
            let marked = mark < marks.len() && marks[mark] == j;
            for (k, &i) in active.iter().enumerate() {
                let lane = &mut lanes[i];
                let v = real(out[k]);
                if j < dense {
                    lane.dense.push(v);
                }
                if marked {
                    lane.marks.push((j, v));
                }
                lane.recent.insert(0, v);
                lane.recent.truncate(5);
                lane.tip = j;
                // p 段前とビットまで同じなら、ここから先は周期 p でくり返す（[`Nest::values`] と同じ）
                if let Some(p) = (1..=4).find(|&p| lane.recent.len() > p && same_bits(v, lane.recent[p])) {
                    lane.cycle = Some((j + 1 - p, lane.recent[..p].iter().rev().copied().collect()));
                }
            }
            let before = active.len();
            active.retain(|&i| lanes[i].cycle.is_none());
            changed = active.len() != before;
            j += 1;
        }
    }

    /// 1 点の $F(t)$（文脈の命令列。実数でなければ NaN）
    fn map(&self, t: f64) -> f64 {
        let mut out = [C::default()];
        self.eval(&self.step, &[&[t], &[1.0]], &mut out);
        real(out[0])
    }

    /// 1 点の $F'(t)$
    fn map_slope(&self, slope: &Program, t: f64) -> f64 {
        let mut out = [C::default()];
        self.eval(slope, &[&[t], &[1.0]], &mut out);
        real(out[0])
    }

    /// $F$ を `p` 回: $G(t) = F^p(t)$ と $G'(t) = \prod_k F'(F^k(t))$
    fn power(&self, slope: &Program, t: f64, p: usize) -> (f64, f64) {
        let (mut y, mut d) = (t, 1.0);
        for _ in 0..p {
            d *= self.map_slope(slope, y);
            y = self.map(y);
        }
        (y, d)
    }

    /// 不動点の道（計画 `docs/plan-bugfix.md` の 2.4）: くり返しに入っていない段の値 `recent`（新しい順に 5 個。`recent[0]` が段 `step`）から、
    /// 極限を不動点 $T^*$（$F(T^*) = T^*$）で決める。決まらなければ None（今までの道で調べる）。
    ///
    /// 1. 段の値からニュートン法 $T \leftarrow T - \frac{F(T) - T}{F'(T) - 1}$ で $T^*$ を探す（[`Nest::candidate`]）
    /// 2. $\lvert F'(T^*)\rvert < 1$: 段の値と $T^*$ を含む区間で $\lvert F'\rvert \le q < 1$ かつ自分の中へ写る（区間演算。[`Nest::contracts`]）なら
    ///    収束。種によって行き先が変わる（D11）ので、段の値がその区間に入っていることを確かめるまでは答えにしない
    /// 3. 段の値が 1 段ごとに上下するときは、周期 2 の点（$F(F(a)) = a$、$F(a) \ne a$）も同じ形で探し、$F \circ F$ が縮む区間に入っていれば
    ///    周期 2 のくり返し（$x^{x^{\cdots}}$ の $x$ が $e^{-e}$ のすぐ下。周期の決まりがビットのくり返しで分かるまで $2^{20}$ 段を超える）。
    ///    これは区間演算で確かめられたときだけ
    /// 4. $\lvert F'(T^*)\rvert \approx 1$（中立。[`NEUTRAL`]）: $T^*$ の両側で 2 段ごとに $T^*$ へ近づき（[`Nest::attracts`]）、段の値が単調に
    ///    近づいていれば「収束（とても遅い）」
    /// 5. $\lvert F'(T^*)\rvert > 1$（反発）: 列はそこへ行かないので None
    pub fn fixed_point(&self, recent: &[f64], step: usize) -> Option<Fixed> {
        let slope = self.slope.as_ref()?;
        let t = *recent.first()?;
        if recent.len() < 5 || recent.iter().any(|v| !v.is_finite()) {
            return None;
        }
        let one = self.candidate(slope, t, 1);
        if let Some((x, gx, q)) = one {
            if q < 1.0 && self.contracts(slope, x, t, gx, q, 1) {
                return self.finish(vec![x]).map(|v| Fixed::Converges(v[0]));
            }
        }
        // 1 段ごとに上下する段の値は、周期 2 の点も探す
        if (recent[0] - recent[1]) * (recent[1] - recent[2]) < 0.0 && (recent[1] - recent[2]) * (recent[2] - recent[3]) < 0.0 {
            if let Some((a, ga, q)) = self.candidate(slope, t, 2) {
                let b = self.map(a);
                let apart = (a - b).abs() > 1e-9 * (a.abs() + b.abs()) + 1e3 * ga.abs();
                if apart && q < 1.0 && self.contracts(slope, a, t, ga, q, 2) {
                    // 段 step の値が a の側。添字を 2 で割った余り 0, 1 の順に並べる
                    let pair = if step % 2 == 0 { vec![a, b] } else { vec![b, a] };
                    return self.finish(pair).map(|v| Fixed::Cycle([v[0], v[1]]));
                }
            }
        }
        let (x, _, q) = one?;
        if (q - 1.0).abs() <= NEUTRAL && approaches(recent, x) && self.attracts(x, (t - x).abs()) {
            let value = self.finish(vec![x])?[0];
            let error = (self.with_prefix(vec![t])[0] - value).abs();
            return Some(Fixed::Slow { value, step, error });
        }
        None
    }

    /// 前置きを付けた値（どれかが有限でなければ None）
    fn finish(&self, values: Vec<f64>) -> Option<Vec<f64>> {
        let out = self.with_prefix(values);
        out.iter().all(|v| v.is_finite()).then_some(out)
    }

    /// 段の値 `t` から、ニュートン法 $T \leftarrow T - \frac{G(T) - T}{G'(T) - 1}$（$G = F^p$）で探した周期 `p` の点の候補 $x$ と、
    /// $G(x) - x$、$\lvert G'(x)\rvert$。$G(x) = x$ が丸めの程度で成り立たなければ None。
    /// 重根（中立の不動点）では 1 回ごとに誤差が一定の比（1/2〜2/3）でしか縮まないので回数を多めにし、$T$ が 0 へ一定の比で縮み続けて
    /// $G(0) = 0$ なら $x = 0$（$\sin\sin\cdots x$ の 0 を、丸めで止まった $10^{-8}$ にしない）
    fn candidate(&self, slope: &Program, t: f64, p: usize) -> Option<(f64, f64, f64)> {
        let mut x = t;
        // 0 へ一定の比で縮み続けた回数
        let mut toward_zero = 0;
        for _ in 0..NEWTON_STEPS {
            let (y, d) = self.power(slope, x, p);
            let (g, d) = (y - x, d - 1.0);
            if !(g.is_finite() && d.is_finite()) {
                return None;
            }
            if g == 0.0 || d == 0.0 {
                break;
            }
            let s = g / d;
            let next = x - s;
            if !next.is_finite() || (next - t).abs() > 1e3 * (t.abs() + 1.0) {
                return None;
            }
            toward_zero = if x != 0.0 && (0.05..0.95).contains(&(s / x)) { toward_zero + 1 } else { 0 };
            let done = (next - x).abs() <= 2.0 * f64::EPSILON * x.abs();
            x = next;
            if done {
                break;
            }
        }
        if x != 0.0 && toward_zero >= 3 && self.power(slope, 0.0, p).0 == 0.0 {
            x = 0.0;
        }
        let (y, d) = self.power(slope, x, p);
        let g = y - x;
        // 丸めの程度で G(x) = x
        if !(g.abs() <= 64.0 * f64::EPSILON * (x.abs() + y.abs()) * p as f64) || !d.is_finite() {
            return None;
        }
        Some((x, g, d.abs()))
    }

    /// 区間演算の箱: 座標（点）・穴 `t`・番号 1
    fn boxes(&self, t: Interval) -> Vec<Interval> {
        let mut b: Vec<Interval> = self.at.iter().map(|&v| Interval::point(v)).collect();
        b.push(t);
        b.push(Interval::point(1.0));
        b
    }

    /// 区間 [lo, hi] を `pieces` 等分した区間ごとに、$G = F^p$ の $\lvert G'\rvert$ の上限（$\prod_k \sup \lvert F'\rvert$ を $F^k$ の値の範囲の上で）の
    /// 最大と、$G$ の値の範囲（区間演算。分からなければ None）
    fn bounds(&self, slope: &Program, lo: f64, hi: f64, pieces: usize, p: usize) -> Option<(f64, Interval)> {
        let mut q = 0.0_f64;
        let mut image = Interval::new(f64::INFINITY, f64::NEG_INFINITY);
        for k in 0..pieces {
            let a = lo + (hi - lo) * k as f64 / pieces as f64;
            let b = if k + 1 == pieces { hi } else { lo + (hi - lo) * (k + 1) as f64 / pieces as f64 };
            let (mut piece, mut sup) = (Interval::new(a, b), 1.0);
            for _ in 0..p {
                let boxes = self.boxes(piece);
                let (Range::Known(d), Range::Known(f)) = (slope.eval_interval(&boxes), self.step.eval_interval(&boxes)) else { return None };
                sup *= d.lo.abs().max(d.hi.abs());
                piece = f;
            }
            q = q.max(sup);
            image = Interval::new(image.lo.min(piece.lo), image.hi.max(piece.hi));
        }
        Some((q, image))
    }

    /// 段の値 `t` と周期 `p` の点の候補 `x`（$G(x) - x = $ `gx`、$\lvert G'(x)\rvert = $ `q0` < 1。$G = F^p$）を含む区間 $I$ で、
    /// $\lvert G'\rvert \le q < 1$ かつ $G(I) \subset I$ と区間演算で言えるか（縮小写像なので、$I$ の中の段の値から $p$ 段ごとの値は、
    /// $I$ の中のただ 1 つの $G$ の不動点に収束する）。
    /// $I$ は、$x$ を中心に $t$ まで届く対称な区間（$\lvert G(y) - x\rvert \le q\lvert y - x\rvert + \lvert g_x\rvert$ で写る。段の値が
    /// 不動点の両側を行き来する $F' < 0$ でも使える）と、$t$ と $x$ の間（段の値が片側から単調に近づくとき。もう 1 つの不動点が反対側の
    /// すぐ近くにある $x^{x^{\cdots}}$ の $x \approx e^{1/e}$ でも使える）。どちらも両端を少し広げる
    fn contracts(&self, slope: &Program, x: f64, t: f64, gx: f64, q0: f64, p: usize) -> bool {
        if !(self.step.supports_interval() && slope.supports_interval()) {
            return false;
        }
        let r = (t - x).abs();
        let pad = ((1e-9 * (x.abs() + 1.0)).max(4.0 * gx.abs()) / (1.0 - q0)).max(1e-6 * r);
        for pieces in PIECES {
            let big = r + pad;
            if let Some((q, _)) = self.bounds(slope, x - big, x + big, pieces, p) {
                if q < 1.0 && gx.abs() <= (1.0 - q) * big {
                    return true;
                }
            }
            let (lo, hi) = (t.min(x) - pad, t.max(x) + pad);
            if let Some((q, image)) = self.bounds(slope, lo, hi, pieces, p) {
                if q < 1.0 && lo <= image.lo && image.hi <= hi {
                    return true;
                }
            }
        }
        false
    }

    /// 中立の不動点の候補 `x` に、両側から吸い込まれるか: $x \pm d$（$d$ は `r`（と $10^{-4}$ の大きいほう）から半分ずつ）で、2 段後の値 $F(F(y))$ が $y$ より
    /// $x$ に近い（丸めの程度より確かに近い点が両側に 4 つ以上あり、確かに遠ざかる点が 1 つも無い）。2 段で見るのは、
    /// $F'(x) \approx -1$ では 1 段ごとに両側を行き来するため
    fn attracts(&self, x: f64, r: f64) -> bool {
        if !(r > 0.0) {
            return false;
        }
        for side in [-1.0, 1.0] {
            let mut sure = 0;
            // 段の値がすぐそばでも、少し離れた所から見る（$\sin\sin\cdots x$ の $x = 10^{-7}$ は、段の値がずっと $10^{-7}$ のそばで、
            // そこでは 2 段で近づく量 $d^3/3$ が丸めの程度に埋もれる）
            let mut d = r.max(1e-4 * (x.abs() + 1.0));
            for _ in 0..48 {
                let y = x + side * d;
                let z = self.map(self.map(y));
                if !z.is_finite() {
                    return false;
                }
                let (before, after) = ((y - x).abs(), (z - x).abs());
                let noise = 16.0 * f64::EPSILON * (x.abs() + y.abs());
                if after > before + noise {
                    return false;
                }
                if after < before - noise {
                    sure += 1;
                }
                d *= 0.5;
            }
            if sure < 4 {
                return false;
            }
        }
        true
    }

    /// 前から計算した段（[`Nest::values`] の後）の最後の段から、不動点の道で極限を決める（定数の行。[`Nest::fixed_point`]）
    fn settle(&self) -> Option<Fixed> {
        if self.progressive || self.trace.len() < 6 {
            return None;
        }
        let recent: Vec<f64> = self.trace.iter().rev().take(5).copied().collect();
        self.fixed_point(&recent, self.trace.len() - 1)
    }

    /// B: 前から $T_{j+1} = F(T_j)$
    fn self_similar_values(&mut self, ms: &[f64]) -> Vec<f64> {
        let usable = |m: f64| m.is_finite() && m >= 0.0 && m.fract() == 0.0;
        if self.trace.is_empty() {
            let t0 = self.seed_at(1.0);
            self.trace.push(t0);
        }
        let want = ms.iter().copied().filter(|&m| usable(m)).fold(0.0, f64::max) as usize;
        let mut out = [C::default()];
        let keep = want.min(MAX_TRACE);
        while self.period.is_none() && self.trace.len() <= keep {
            let j = self.trace.len() as f64;
            let t = *self.trace.last().unwrap();
            self.eval(&self.step, &[&[t], &[j]], &mut out);
            let v = real(out[0]);
            self.trace.push(v);
            // p 段前とビットまで同じなら、ここから先は周期 p でくり返す
            let len = self.trace.len();
            self.period = (1..=4).find(|&p| len > p && same_bits(v, self.trace[len - 1 - p]));
        }
        ms.iter()
            .map(|&m| {
                if !usable(m) {
                    return f64::NAN;
                }
                let m = m as usize;
                if m < self.trace.len() {
                    return self.trace[m];
                }
                let last = self.trace.len() - 1;
                if let Some(p) = self.period {
                    return self.trace[last - p + 1 + (m - last - 1) % p];
                }
                // 覚えておく上限より深い段は、覚えた最後の段から計算する
                let mut t = self.trace[last];
                for j in self.trace.len()..=m {
                    self.eval(&self.step, &[&[t], &[j as f64]], &mut out);
                    t = real(out[0]);
                }
                t
            })
            .collect()
    }

    /// C: 段の数ごとに、種 $S(m + 1)$ から $j = m, m - 1, \dots, 1$ の順に $T \leftarrow C_j(T)$
    fn progressive_values(&self, ms: &[f64]) -> Vec<f64> {
        let mut out = vec![f64::NAN; ms.len()];
        // 段の数の大きい順に並べ、j が段の数以下の所だけを計算する（並べた列の先頭から）
        let mut lanes: Vec<(usize, u64)> = ms
            .iter()
            .enumerate()
            .filter(|(_, m)| m.is_finite() && **m >= 0.0 && m.fract() == 0.0)
            .map(|(i, m)| (i, *m as u64))
            .collect();
        lanes.sort_by(|a, b| b.1.cmp(&a.1));
        let Some(&(_, top)) = lanes.first() else { return out };
        let mut t: Vec<f64> = lanes.iter().map(|&(_, m)| self.seed_at(m as f64 + 1.0)).collect();
        let mut js = vec![0.0; lanes.len()];
        let mut v = vec![C::default(); lanes.len()];
        let mut active = 0;
        for j in (1..=top).rev() {
            while active < lanes.len() && lanes[active].1 >= j {
                active += 1;
            }
            js[..active].fill(j as f64);
            self.eval(&self.step, &[&t[..active], &js[..active]], &mut v[..active]);
            for (x, y) in t[..active].iter_mut().zip(&v[..active]) {
                *x = real(*y);
            }
        }
        for (&(i, _), value) in lanes.iter().zip(t) {
            out[i] = value;
        }
        out
    }
}

thread_local! {
    /// 選んだ段（D13。座標を使う入れ子の行を、極限でなくこの段で打ち切った値で描く。None なら極限。`lib.rs` の `ellipsis_style`）
    static STAGE: std::cell::Cell<Option<f64>> = const { std::cell::Cell::new(None) };
}

/// 座標を使う入れ子を描く段を決める（D13。None なら極限）。戻り値を捨てると極限に戻る（`plot` の 1 回だけ効かせる）
#[must_use]
pub fn set_stage(m: Option<f64>) -> StageGuard {
    STAGE.with(|s| s.set(m.filter(|m| m.is_finite() && *m >= 0.0).map(f64::floor)));
    StageGuard
}

/// [`set_stage`] の段を、捨てたときに極限に戻す
pub struct StageGuard;

impl Drop for StageGuard {
    fn drop(&mut self) {
        STAGE.with(|s| s.set(None));
    }
}

/// 選んだ段（[`set_stage`]）
pub fn stage() -> Option<f64> {
    STAGE.with(std::cell::Cell::get)
}

/// 文脈 `context`（穴 [`HOLE`] の式）を穴で微分した $F'(T)$ の命令列（変数は `vars`。文脈と同じ並び）。番号が進む入れ子・微分できない式は None
pub fn slope(context: &crate::parser::Expr, vars: &[&str], params: &crate::eval::Params) -> Option<Program> {
    if context.uses_var(INDEX) {
        return None;
    }
    let d = crate::diff::diff(context, HOLE).ok()?;
    Program::compile_with(&d, vars, params).ok()
}

/// 定数の入れ子の数列の極限の判定 `report`（[`crate::limit::sequence`] の後）を、不動点の道（[`Nest::settle`]）で決まれば、その極限にする。
/// 段がくり返しに入った列は、判定が値か周期を出せたらそのまま（同じ式を漸化式の行で書いた lim とビットまで同じ。文書 19 の 2.6）で、
/// 出せなかったときだけ（$1.4446^{1.4446^{\cdots}}$ は 2,000 段ほどでくり返しに入るが、判定は値を出さなかった）。
/// 収束がとても遅いときは、説明に足す文（「収束がとても遅い（4096 段で誤差およそ 0.027）」）を返す
pub(crate) fn settle_report(nest: &Nest, report: &mut crate::limit::Report) -> Option<String> {
    if nest.period.is_some() && (report.finite_value().is_some() || !report.cycle.is_empty()) {
        return None;
    }
    let fixed = nest.settle()?;
    report.cycle.clear();
    match fixed {
        Fixed::Converges(v) => {
            report.right = crate::limit::Behavior::Value(v);
            None
        }
        Fixed::Slow { value, step, error } => {
            report.right = crate::limit::Behavior::Value(value);
            Some(format!("収束がとても遅い（{step} 段で誤差およそ {}）", crate::sig3(error)))
        }
        Fixed::Cycle(values) => {
            report.right = crate::limit::Behavior::Oscillates;
            report.cycle = values.to_vec();
            None
        }
    }
}

/// 段の値 `recent`（新しい順）が `x` へ単調に近づいている（2 段ごとに離れ方が増えず、5 段で確かに縮んだ。$F' < 0$ の行き来も含む）
fn approaches(recent: &[f64], x: f64) -> bool {
    let d: Vec<f64> = recent.iter().take(5).map(|v| (v - x).abs()).collect();
    d.len() == 5 && d[0] <= d[2] && d[2] <= d[4] && d[1] <= d[3] && d[0] < d[4]
}

/// 座標を入れた B の入れ子の、そろえて計算した段（[`Nest::lanes`]・[`Nest::advance`]。点ごとの極限が使う。EL4）
pub struct Lane {
    /// 座標を入れた入れ子（覚えていない段はこれで計算し直す）
    nest: Nest,
    /// 段 $T_0, T_1, \dots$（前置きの前。[`Nest::advance`] の `dense` まで）
    dense: Vec<f64>,
    /// それより先の、覚えた段（段の小さい順）
    marks: Vec<(usize, f64)>,
    /// くり返しに入った段 $s$ と、$T_s, \dots, T_{s+p-1}$
    cycle: Option<(usize, Vec<f64>)>,
    /// 計算した最後の段
    tip: usize,
    /// 最後の段から前へ 5 段まで（新しい順）
    recent: Vec<f64>,
}

impl Lane {
    /// 段の数 `ms` ごとの打ち切りの値（[`Nest::values`] と同じ値。覚えていない段は、この点だけ計算し直す）
    pub fn values(&mut self, ms: &[f64]) -> Vec<f64> {
        let raw: Vec<f64> = ms
            .iter()
            .map(|&m| {
                if !(m.is_finite() && m >= 0.0 && m.fract() == 0.0) {
                    return f64::NAN;
                }
                let m = m as usize;
                if m < self.dense.len() {
                    return self.dense[m];
                }
                if let Some((s, c)) = &self.cycle {
                    if m >= *s {
                        return c[(m - s) % c.len()];
                    }
                }
                if let Ok(k) = self.marks.binary_search_by_key(&m, |e| e.0) {
                    return self.marks[k].1;
                }
                self.nest.self_similar_values(&[m as f64])[0]
            })
            .collect();
        self.nest.with_prefix(raw)
    }

    /// くり返しに入っていれば、くり返す値（前置きを付けた値）
    pub fn settled(&self) -> Option<Vec<f64>> {
        self.cycle.as_ref().map(|(_, c)| self.nest.with_prefix(c.clone()))
    }

    /// くり返しに入っていなければ、最後の段から不動点の道で極限を決める（[`Nest::fixed_point`]）
    pub fn fixed_point(&self) -> Option<Fixed> {
        if self.cycle.is_some() {
            return None;
        }
        self.nest.fixed_point(&self.recent, self.tip)
    }
}
