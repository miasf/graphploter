//! 座標を含む積分 $\int_a^b f(t, x)\,dt$ で、中身の折れる・跳ぶ所を式で書けないもの（#378）。
//!
//! 折れ目が積分の変数の 1 次式なら、`expand.rs` の `jump_split_integral` が根を式にして区間を分ける。
//! $\int_0^1 \mathbf 1_{[0,x]}(f(s))\,ds$（$f$ の値の分布）・$\int_0^x \max(\sin s, 0)\,ds$・$\int_0^x \lfloor s\rfloor\,ds$ のように
//! 根が 1 次式の根でない・個数が座標で変わるものは、展開した式の中では節 [`OP`] のままにし、`eval.rs` が点ごとの命令
//! （`Op::Limit`。項の多い Σ の [`super::series`] と同じ器）にする。座標の値ごとに:
//!
//! 1. 折れる・跳ぶ所のもとになる式 $g(t)$（[`crate::breakpoints::collect`]）の値の変わり目を探す（[`PointIntegral::cuts`]）。
//!    標本を倍々に増やし、変わり目の数が続けて同じになるまで調べる。標本の間の山・谷は詰めて、境目に届くかを確かめる
//!    （$4s(1-s) \le x$ の $x \to 1$ では、2 つの根が標本の間に入る）。変わり目は丸めの程度まで詰める
//! 2. 変わり目で分けた小区間を、端の特異点をならす置き換えとガウス・クロンロッドの 15 点で、適応型に積む
//!
//! **値を出すのは、変わり目の数が定まり、誤差の見積もりが目標に届いた点だけ**（ほかは [`super::Point::Unknown`] = 描かない）。
//! 誤差の目標は $\int |f|$ に対する割合なので、答えが 0（打ち消し合い）の点も出る。

use super::Point;
use crate::breakpoints::Kind;
use crate::eval::Program;
use crate::quad::{WG, WGK, XGK};

/// 展開した式の中の節の名前（`Expr::Binder { op: OP, var, args: [下の端, 上の端], body: 展開した中身 }`）。`#` で始まるので、入力からは書けない
pub const OP: &str = "#pointwise_int";

/// 変わり目を探す標本の、最初の区間の数と上限（倍々に増やす）
const FIRST: usize = 128;
const LAST: usize = 1 << 14;
/// 1 つの点の変わり目の数の上限
const MAX_CUTS: usize = 4096;
/// 1 つの点で中身を計算する小区間（15 点ずつ）の数の上限
const MAX_PANELS: usize = 1 << 14;
/// 複素平面の経路の積分での上限。経路から 10⁻⁸ ほど離れた極までは 100 個ほどで届き、それより近い極では丸めの誤差で増え続ける
const PATH_PANELS: usize = 512;
/// 誤差の見積もり（15 点と 7 点の和の差。15 点の和の誤差はこれよりずっと小さい）の目標と、丸めなどで目標に届かないときに許す上限。
/// どちらも $\int |f|$ に対する割合
const TARGET: f64 = 1e-9;
const ACCEPT: f64 = 1e-7;

/// 積分の端
pub(crate) enum End {
    /// 数の +∞・−∞
    Infinite(f64),
    At(Program),
}

/// 点ごとに積む積分。命令列の変数は座標（`body`・`parts` は最後に積分の変数が付く）
pub(crate) struct PointIntegral {
    pub(crate) lo: End,
    pub(crate) hi: End,
    /// 複素数の積分の実部か虚部か。値が $\int\lvert f\rvert$ に比べて丸めの程度なら 0 にする（値が実数の積分に、虚部のごみを残さない）
    pub(crate) part: bool,
    /// 複素平面の経路の積分か。経路の上の極の左右が打ち消し合って値（主値）が出ないよう、区間を半端な所（黄金比）でも分ける
    pub(crate) path: bool,
    pub(crate) body: Program,
    /// 実部・虚部に分ける前の中身の大きさ。0 のはずの実部は丸めだけが残り、自分の大きさに対する誤差では確かめられないので、こちらを物差しにする
    pub(crate) whole: Option<Program>,
    /// 変わり目のもとになる式と種類
    pub(crate) parts: Vec<(Program, Kind)>,
    /// 中身の細い山の中心と幅（[`crate::breakpoints::quadratic_peaks`]）
    pub(crate) peaks: Vec<(Program, Option<f64>)>,
}

/// 区間の変数 u から t への写し方
#[derive(Clone, Copy)]
enum Map {
    Same,
    /// $t = c + d\frac{u}{1-u}$（$u \in [0, 1)$、d = ±1）
    Tail(f64, f64),
}

impl Map {
    fn t(self, u: f64) -> f64 {
        match self {
            Map::Same => u,
            Map::Tail(c, d) => c + d * u / (1.0 - u),
        }
    }

    /// $|dt/du|$
    fn stretch(self, u: f64) -> f64 {
        match self {
            Map::Same => 1.0,
            Map::Tail(..) => 1.0 / ((1.0 - u) * (1.0 - u)),
        }
    }
}

/// 1 つの座標の値での計算
struct At<'a> {
    whole: &'a PointIntegral,
    at: &'a [f64],
    peaks: Vec<(f64, Option<f64>)>,
    /// `at` の値を並べた列（[`At::eval`]。1 つの点の積分で何度も使う。長くするだけ）
    cols: std::cell::RefCell<Vec<Vec<f64>>>,
}

/// 積分の値と $\int |f|$
type Sum = (f64, f64);

impl PointIntegral {
    pub(crate) fn points(&self, coords: &[&[f64]], which: &[usize]) -> Vec<Point> {
        // 使わない座標だけが違う点（y = f(x) の面の奥行きの方向）は、同じ値
        let mut known: std::collections::HashMap<Vec<u64>, Point> = std::collections::HashMap::new();
        which
            .iter()
            .map(|&i| {
                let at: Vec<f64> = coords.iter().map(|c| c[i]).collect();
                let key: Vec<u64> = at.iter().map(|v| v.to_bits()).collect();
                *known.entry(key).or_insert_with(|| self.value(&at).filter(|v| v.is_finite()).map_or(Point::Unknown, Point::Value))
            })
            .collect()
    }

    fn value(&self, at: &[f64]) -> Option<f64> {
        let (v, size) = self.sum(at)?;
        Some(if self.part && v.abs() <= 1e-13 * size { 0.0 } else { v })
    }

    fn sum(&self, at: &[f64]) -> Option<Sum> {
        let one = |p: &Program| {
            let cols: Vec<&[f64]> = at.chunks(1).collect();
            let mut out = [0.0];
            p.eval_batch_real(&cols, &mut out);
            out[0]
        };
        let end = |e: &End| match e {
            End::Infinite(v) => Some(*v),
            End::At(p) => Some(one(p)).filter(|v| v.is_finite()),
        };
        let (a, b) = (end(&self.lo)?, end(&self.hi)?);
        if a == b {
            return Some((0.0, 0.0));
        }
        let (lo, hi, sign) = if a < b { (a, b, 1.0) } else { (b, a, -1.0) };
        let peaks = self.peaks.iter().map(|(p, h)| (one(p), *h)).filter(|(c, _)| c.is_finite()).collect();
        let point = At { whole: self, at, peaks, cols: vec![Vec::new(); at.len()].into() };
        let v = match (lo.is_finite(), hi.is_finite()) {
            (true, true) => match point.turn(lo, hi).filter(|_| self.path) {
                Some(v) => v,
                None => point.piece(Map::Same, lo, hi)?,
            },
            (true, false) => point.half_line(lo, 1.0)?,
            (false, true) => point.half_line(hi, -1.0)?,
            (false, false) => {
                let (l, r) = (point.half_line(0.0, -1.0)?, point.half_line(0.0, 1.0)?);
                (l.0 + r.0, l.1 + r.1)
            }
        };
        Some((sign * v.0, v.1))
    }
}

impl At<'_> {
    /// `p`（最後の変数が積分の変数）の、`ts` での値
    fn eval(&self, p: &Program, ts: &[f64]) -> Vec<f64> {
        let mut cols = self.cols.borrow_mut();
        for (col, &v) in cols.iter_mut().zip(self.at) {
            if col.len() < ts.len() {
                col.resize(ts.len(), v);
            }
        }
        let mut inputs: Vec<&[f64]> = Vec::with_capacity(cols.len() + 1);
        inputs.extend(cols.iter().map(|c| &c[..ts.len()]));
        inputs.push(ts);
        let mut out = vec![0.0; ts.len()];
        p.eval_batch_real(&inputs, &mut out);
        out
    }

    /// 滑らかに閉じた経路の 1 周: 周期関数なので、等間隔の点の和が指数的に速く収束する（適応型より点が少なくてすむ）。
    /// 細かさ n・2n と、n と公約数の無い細かさの 3 通りで一致したときだけ。点は始めの点から取るので、経路の上の極の主値とは一致しない
    /// （2 重の経路の `expand/double_contour.rs` と同じ）。閉じていない・一致しないなら None
    fn turn(&self, lo: f64, hi: f64) -> Option<Sum> {
        if !self.whole.path {
            return None;
        }
        let ends = self.eval(&self.whole.body, &[lo, hi]);
        if !((ends[0] - ends[1]).abs() <= 1e-9 * (1.0 + ends[0].abs())) {
            return None;
        }
        let grid = |p: &Program, n: usize| -> Sum {
            let h = (hi - lo) / n as f64;
            let ts: Vec<f64> = (0..n).map(|k| lo + h * k as f64).collect();
            let fs = self.eval(p, &ts);
            (fs.iter().sum::<f64>() * h, fs.iter().map(|f| f.abs()).sum::<f64>() * h)
        };
        let mut whole = 0.0;
        let mut last = grid(&self.whole.body, 32);
        for (n, m) in [(64, 45), (128, 91), (256, 181), (512, 363)] {
            let next = grid(&self.whole.body, n);
            let gap = (next.0 - last.0).abs();
            if !gap.is_finite() {
                return None;
            }
            if gap > 1e-10 * next.1 && whole == 0.0 {
                // 0 のはずの実部は、分ける前の大きさを物差しに
                whole = self.whole.whole.as_ref().map_or(0.0, |p| grid(p, 64).1);
            }
            let size = next.1.max(whole);
            if gap <= 1e-10 * size && (grid(&self.whole.body, m).0 - next.0).abs() <= 1e-10 * size {
                return Some((next.0, size));
            }
            last = next;
        }
        None
    }

    /// 端 c から向き d の半直線の上の積分（向きは小さいほうから大きいほう）。幅を倍々にした区間を順に足し、
    /// 続けて 2 つの区間と、その先の全体の粗い見積もりが、丸めの程度になったら終える。
    /// 終わらなければ（べきで小さくなる中身）、残りを $t = c + d\frac{u}{1-u}$ で 1 つの区間に写す
    fn half_line(&self, c: f64, d: f64) -> Option<Sum> {
        // 中身の山は 0 か 2 次式の中心のそばにあると見て、そこを越えるまでは終えない
        let far = self.peaks.iter().map(|(p, h)| d * (p - c) + 28.0 * h.unwrap_or(1.0)).chain([-d * c]).fold(0.0f64, f64::max);
        let (mut value, mut size) = (0.0, 0.0);
        let mut quiet = 0;
        let (mut r0, mut r1) = (0.0f64, 1.0f64);
        while r1 <= 2048.0f64.max(4.0 * far) {
            let (p, q) = (c + d * r0, c + d * r1);
            let (v, s) = self.piece(Map::Same, p.min(q), p.max(q))?;
            (value, size) = (value + v, size + s);
            quiet = if s <= 1e-14 * size { quiet + 1 } else { 0 };
            (r0, r1) = (r1, 2.0 * r1);
            if quiet >= 2 && size > 0.0 && r0 > far && self.rough_size(Map::Tail(c + d * r0, d)) <= 1e-13 * size {
                return Some((value, size));
            }
        }
        let (v, s) = self.piece(Map::Tail(c + d * r0, d), 0.0, 1.0)?;
        Some((value + v, size + s))
    }

    /// $u \in [0, 1]$ の上の $\int |f|$ の粗い見積もり（値が有限でない所があれば ∞）
    fn rough_size(&self, map: Map) -> f64 {
        const N: usize = 256;
        let us: Vec<f64> = (0..N).map(|k| (k as f64 + 0.5) / N as f64).collect();
        let ts: Vec<f64> = us.iter().map(|&u| map.t(u)).collect();
        let sum: f64 = self.eval(&self.whole.body, &ts).iter().zip(&us).map(|(v, &u)| v.abs() * map.stretch(u) / N as f64).sum();
        if sum.is_finite() { sum } else { f64::INFINITY }
    }

    /// u の区間 [u0, u1] の積分
    fn piece(&self, map: Map, u0: f64, u1: f64) -> Option<Sum> {
        let mut cuts = Vec::new();
        if self.whole.path {
            cuts.push(u0 + 0.381_966_011_250_105 * (u1 - u0));
        }
        // 細い山は、中心と両側（山を含む小区間の外には裾しか無い所）でも分ける
        if matches!(map, Map::Same) {
            for &(c, h) in &self.peaks {
                cuts.push(c);
                cuts.extend(h.iter().flat_map(|h| [c - 6.0 * h, c + 6.0 * h]));
            }
        }
        for (g, kind) in &self.whole.parts {
            cuts.extend(self.resolved_cuts(g, *kind, map, u0, u1)?);
        }
        cuts.retain(|&u| u > u0 && u < u1);
        tidy(&mut cuts, u1 - u0);
        if cuts.len() > MAX_CUTS {
            return None;
        }
        cuts.insert(0, u0);
        cuts.push(u1);
        self.adaptive(map, &cuts)
    }

    /// 式 `g` の変わり目を、標本を倍々に増やして、続けて 2 回同じ数になるまで探す。定まらなければ None
    fn resolved_cuts(&self, g: &Program, kind: Kind, map: Map, u0: f64, u1: f64) -> Option<Vec<f64>> {
        let mut n = FIRST;
        let mut before = self.cuts(g, kind, map, u0, u1, n)?;
        while n < LAST {
            n = 2 * n + 1;
            let now = self.cuts(g, kind, map, u0, u1, n)?;
            if now.len() == before.len() {
                return Some(now);
            }
            before = now;
        }
        None
    }

    /// `n` 等分の標本（と細い山のそばの点）から見つかる、`g` の変わり目
    fn cuts(&self, g: &Program, kind: Kind, map: Map, u0: f64, u1: f64, n: usize) -> Option<Vec<f64>> {
        let value = |us: &[f64]| -> Vec<f64> {
            let ts: Vec<f64> = us.iter().map(|&u| map.t(u)).collect();
            // ∞ は大きな数にそろえる（符号は使える）
            self.eval(g, &ts).into_iter().map(|v| if v.is_nan() { v } else { v.clamp(-1e300, 1e300) }).collect()
        };
        let mut us: Vec<f64> = (0..=n).map(|k| u0 + (u1 - u0) * k as f64 / n as f64).collect();
        if matches!(map, Map::Tail(..)) {
            us.pop(); // u = 1 は t = ∞
        }
        if matches!(map, Map::Same) {
            for &(c, h) in &self.peaks {
                let h = h.unwrap_or(0.0);
                us.extend((-24..=24).map(|k| c + 0.25 * h * f64::from(k)).filter(|&u| u > u0 && u < u1));
            }
            us.sort_by(f64::total_cmp);
            us.dedup();
        }
        let mut ys = value(&us);
        self.add_extrema(&value, kind, &mut us, &mut ys);
        let width = u1 - u0;
        // 変わり目をまたぐ標本の間: (左, 右, 境目の高さ)
        let mut roots: Vec<(f64, f64, f64)> = Vec::new();
        let mut found = Vec::new();
        for k in 1..us.len() {
            let (y0, y1) = (ys[k - 1], ys[k]);
            if y0.is_nan() != y1.is_nan() {
                // 定義される所の端
                found.push(boundary(&|u| value(&[u])[0].is_nan(), us[k - 1], us[k]));
                continue;
            }
            if y0.is_nan() {
                continue;
            }
            let (low, high) = (y0.min(y1), y0.max(y1));
            let (first, last) = if kind == Kind::Integer {
                if high.abs().max(low.abs()) > 1e15 {
                    return None;
                }
                (low.ceil(), high.floor())
            } else {
                (0.0, 0.0)
            };
            if last - first > MAX_CUTS as f64 {
                return None;
            }
            let mut level = first;
            while level <= last {
                if low <= level && level <= high && low < high {
                    roots.push((us[k - 1], us[k], level));
                }
                level += 1.0;
            }
            if roots.len() > MAX_CUTS {
                return None;
            }
        }
        for (l, r, level) in roots {
            found.push(self.root(&|u| value(&[u])[0] - level, l, r, width));
        }
        found.retain(|&u| u > u0 && u < u1);
        tidy(&mut found, width);
        Some(found)
    }

    /// 標本の間にある山・谷で、境目（0・整数）に届きうるものを詰めて、標本に足す
    fn add_extrema(&self, value: &dyn Fn(&[f64]) -> Vec<f64>, kind: Kind, us: &mut Vec<f64>, ys: &mut Vec<f64>) {
        const SPLIT: usize = 16;
        let scale = ys.iter().filter(|y| y.is_finite()).fold(0.0f64, |m, y| m.max(y.abs()));
        let mut more: Vec<(f64, f64)> = Vec::new();
        for k in 1..us.len().saturating_sub(1) {
            let (a, y, b) = (ys[k - 1], ys[k], ys[k + 1]);
            // 向きをそろえて、いつも山にする
            let s = if y >= a && y >= b { 1.0 } else if y <= a && y <= b { -1.0 } else { continue };
            if y == a && y == b {
                continue;
            }
            // なめらかな山なら、頂点は標本から隣との差より高くならない（余裕をみて 2 倍）。境目がそこに無ければ調べない
            let reach = 2.0 * (y - a).abs().max((y - b).abs());
            let level = match kind {
                Kind::Integer => if s > 0.0 { y.floor() + 1.0 } else { y.ceil() - 1.0 },
                _ if s * y < 0.0 => 0.0,
                _ => continue,
            };
            if s * (level - y) > reach {
                continue;
            }
            let (mut l, mut r, mut top) = (us[k - 1], us[k + 1], (us[k], y));
            for _ in 0..10 {
                let inner: Vec<f64> = (1..SPLIT).map(|j| l + (r - l) * j as f64 / SPLIT as f64).collect();
                let vals = value(&inner);
                let Some((j, &v)) = vals.iter().enumerate().filter(|(_, v)| v.is_finite()).max_by(|p, q| (s * p.1).total_cmp(&(s * q.1))) else { break };
                if s * v >= s * top.1 {
                    top = (inner[j], v);
                }
                if s * (top.1 - level) > 0.0 && kind != Kind::Integer {
                    break; // 境目を越えた。両側の変わり目は、ふつうの探し方で見つかる
                }
                let h = (r - l) / SPLIT as f64;
                (l, r) = ((top.0 - h).max(l), (top.0 + h).min(r));
                if !(l < r) {
                    break;
                }
            }
            // 触れるだけの所（(s − 1)² の 0）は、丸めの程度なら境目そのものとみる
            if (top.1 - level).abs() <= 1e-14 * scale {
                top.1 = level;
            }
            more.push(top);
        }
        if more.is_empty() {
            return;
        }
        let mut all: Vec<(f64, f64)> = us.iter().copied().zip(ys.iter().copied()).collect();
        // 山の値を境目にそろえた点は、同じ位置の標本より先に置いて残す
        all.splice(0..0, more);
        all.sort_by(|p, q| p.0.total_cmp(&q.0));
        all.dedup_by(|p, q| p.0 == q.0);
        *us = all.iter().map(|p| p.0).collect();
        *ys = all.iter().map(|p| p.1).collect();
    }

    /// [l, r] の中の h の変わり目（端の値は符号が違うか、片方が 0）。チャンドルパトラの方法（逆 2 次補間と二分法）
    fn root(&self, h: &dyn Fn(f64) -> f64, l: f64, r: f64, width: f64) -> f64 {
        let (hl, hr) = (h(l), h(r));
        if hl == 0.0 || hr == 0.0 {
            // 標本がちょうど境目に乗った。すぐ隣が 0 でなければそこ、0 の続く幅があればその端
            let (zero, other) = if hl == 0.0 { (l, r) } else { (r, l) };
            if hl == hr || h(zero + (other - zero) * 1e-9) != 0.0 {
                return zero;
            }
            return boundary(&|u| h(u) == 0.0, zero, other);
        }
        if hl.signum() == hr.signum() {
            // 山の値を境目にそろえた点（触れるだけの所）の両側
            return if hl.abs() <= hr.abs() { l } else { r };
        }
        let (mut a, mut fa, mut b, mut fb) = (l, hl, r, hr);
        let mut s = 0.5;
        for _ in 0..200 {
            let x = a + s * (b - a);
            let fx = h(x);
            if fx == 0.0 {
                return x;
            }
            if fx.is_nan() {
                return boundary(&|u| !(h(u).signum() == hl.signum()), l, r);
            }
            let (c, fc);
            if fx.signum() == fa.signum() {
                (c, fc) = (a, fa);
            } else {
                (c, fc) = (b, fb);
                (b, fb) = (a, fa);
            }
            (a, fa) = (x, fx);
            let best = if fa.abs() < fb.abs() { a } else { b };
            let tol = 2.0 * f64::EPSILON * best.abs().max(1e-3 * width);
            let limit = tol / (b - a).abs();
            if limit >= 0.5 {
                return best;
            }
            let xi = (a - b) / (c - b);
            let phi = (fa - fb) / (fc - fb);
            s = if phi * phi < xi && (1.0 - phi) * (1.0 - phi) < 1.0 - xi {
                fa / (fb - fa) * fc / (fb - fc) + (c - a) / (b - a) * fa / (fc - fa) * fb / (fc - fb)
            } else {
                0.5
            };
            s = if s.is_finite() { s.clamp(limit, 1.0 - limit) } else { 0.5 };
        }
        0.5 * (a + b)
    }

    /// 分けた点 `cuts`（端を含む）の間ごとに、$u = p + (q-p)(3v^2 - 2v^3)$ と置いて（端の $\frac{1}{\sqrt u}$ がなめらかになる）、適応型に積む
    fn adaptive(&self, map: Map, cuts: &[f64]) -> Option<Sum> {
        struct Panel {
            p: f64,
            q: f64,
            v0: f64,
            v1: f64,
            value: f64,
            size: f64,
            err: f64,
        }
        let total = cuts[cuts.len() - 1] - cuts[0];
        let mut todo: Vec<Panel> = Vec::new();
        for w in cuts.windows(2) {
            let (p, q) = (w[0], w[1]);
            // 全体を 16 等分ほどの細かさから始める（1 つの区間から始めると、細い山を飛ばして差が小さいままになる）
            let m = (16.0 * (q - p) / total).ceil().clamp(1.0, 16.0) as usize;
            for k in 0..m {
                todo.push(Panel { p, q, v0: k as f64 / m as f64, v1: (k + 1) as f64 / m as f64, value: 0.0, size: 0.0, err: 0.0 });
            }
        }
        let mut done: Vec<Panel> = Vec::new();
        let mut whole = 0.0;
        let mut used = 0;
        let mut errors: Vec<f64> = Vec::new();
        let (mut ts, mut ws) = (Vec::new(), Vec::new());
        loop {
            used += todo.len();
            if used > if self.whole.path { PATH_PANELS } else { MAX_PANELS } {
                return None;
            }
            ts.clear();
            ws.clear();
            ts.reserve(15 * todo.len());
            ws.reserve(15 * todo.len());
            for n in &todo {
                let (c, h) = (0.5 * (n.v0 + n.v1), 0.5 * (n.v1 - n.v0));
                for j in 0..15 {
                    let v = c + h * if j < 7 { -XGK[j] } else { XGK[14 - j] };
                    // 近いほうの端から測る（端のすぐそばで桁を失わない）
                    let len = n.q - n.p;
                    let u = if v < 0.5 { n.p + len * v * v * (3.0 - 2.0 * v) } else { n.q - len * (1.0 - v) * (1.0 - v) * (1.0 + 2.0 * v) };
                    // 丸めで端（特異点・跳び）に重なった点は、幅 0 なので数えない
                    let inside = u > n.p && u < n.q;
                    ts.push(map.t(if inside { u } else { 0.5 * (n.p + n.q) }));
                    ws.push(if inside { h * 6.0 * v * (1.0 - v) * len * map.stretch(u) } else { 0.0 });
                }
            }
            let fs = self.eval(&self.whole.body, &ts);
            for (k, n) in todo.iter_mut().enumerate() {
                let (mut kronrod, mut gauss, mut size) = (0.0, 0.0, 0.0);
                for j in 0..15 {
                    let f = fs[15 * k + j] * ws[15 * k + j];
                    if !f.is_finite() {
                        return None;
                    }
                    let i = if j < 7 { j } else { 14 - j };
                    kronrod += WGK[i] * f;
                    size += WGK[i] * f.abs();
                    if i % 2 == 1 {
                        gauss += WG[i / 2] * f;
                    }
                }
                (n.value, n.size, n.err) = (kronrod, size, (kronrod - gauss).abs());
            }
            done.append(&mut todo);
            let size: f64 = done.iter().map(|n| n.size).sum::<f64>().max(whole);
            let err: f64 = done.iter().map(|n| n.err).sum();
            let finish = |done: &[Panel]| {
                let mut sum = crate::accurate::Sum::default();
                done.iter().for_each(|n| sum.add(n.value));
                Some((sum.value(), size))
            };
            if err <= TARGET * size {
                return finish(&done);
            }
            if whole == 0.0 {
                if let Some(p) = &self.whole.whole {
                    whole = self.eval(p, &ts).iter().zip(&ws).enumerate().map(|(k, (f, w))| (f * w).abs() * WGK[if k % 15 < 7 { k % 15 } else { 14 - k % 15 }]).sum();
                    if !whole.is_finite() {
                        return None;
                    }
                    if err <= TARGET * whole {
                        return Some((finish(&done)?.0, whole));
                    }
                }
            }
            // 経路の上の極では、極を含む小区間をいくら半分にしても誤差が減らない（1/t は拡大しても同じ形）。早めにやめる
            errors.push(err);
            if self.whole.path && errors.len() > 14 && err > 0.5 * errors[errors.len() - 5] {
                return None;
            }
            // 誤差の大きい小区間を半分にする。これ以上分けられない（丸めの程度の幅）・差が丸めの程度の小区間はそのまま
            let share = 0.5 * TARGET * size / done.len() as f64;
            done.retain(|n| {
                let split = n.err > share && n.err > 1e-13 * n.size && n.v1 - n.v0 > 1e-10;
                if split {
                    let mid = 0.5 * (n.v0 + n.v1);
                    todo.push(Panel { v1: mid, ..*n });
                    todo.push(Panel { v0: mid, ..*n });
                }
                !split
            });
            if todo.is_empty() {
                return if err <= ACCEPT * size { finish(&done) } else { None };
            }
        }
    }
}

/// `is(a)` と `is(b)` が違うときの、変わり目（二分法）
fn boundary(is: &dyn Fn(f64) -> bool, a: f64, b: f64) -> f64 {
    let (mut l, mut r) = (a, b);
    let side = is(l);
    for _ in 0..80 {
        let m = 0.5 * (l + r);
        if m == l || m == r {
            break;
        }
        if is(m) == side { l = m } else { r = m }
    }
    0.5 * (l + r)
}

/// 小さい順に並べ、丸めの程度に近い点を 1 つにする
fn tidy(v: &mut Vec<f64>, width: f64) {
    v.sort_by(f64::total_cmp);
    v.dedup_by(|a, b| (*a - *b).abs() <= 1e-14 * width.max(b.abs()));
}
