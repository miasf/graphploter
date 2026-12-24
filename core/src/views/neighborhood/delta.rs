//! 使える最大の δ（文書 30 の DF3）: 近づく先からの離れ $t$ を外へたどり、帯から初めて外れる所を探す。
//!
//! 使える最大の δ は $\inf\{t>0\mid f(a\pm t)\text{ が帯に入らない}\}$。探すのは点を並べて、確かめるのは区間演算（[`Range`]）で
//! $(0,\delta)$ を丸ごと覆って行う。覆っている間に外れる点が見つかれば、そこからやり直す（細かい振動の見落としを直す）。

use super::range::{Range, Span};

/// 値の入るべき帯（端は入らない）。値が ∞ の極限では $(K,\infty)$・$(-\infty,-K)$
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Band {
    pub lo: f64,
    pub hi: f64,
    /// 端も帯に入るか（$\lvert f(x)-L\rvert\le\varepsilon$ と書いた文）
    pub closed: bool,
}

/// 点・箱の様子
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum State {
    /// 全部が帯の中
    In,
    /// 全部が帯の外
    Out,
    /// 定義されない（定義域の外）
    Undefined,
    /// 決められない
    Unknown,
}

impl Band {
    #[cfg(test)]
    pub fn around(l: f64, eps: f64) -> Band {
        Band { lo: l - eps, hi: l + eps, closed: false }
    }

    pub fn has(&self, v: f64) -> bool {
        self.lo < v && v < self.hi || self.closed && (v == self.lo || v == self.hi)
    }

    pub fn judge(&self, s: Span) -> State {
        // 端の値を取らないと分かっている区間は、帯の端に触れてもよい
        let above = |open: bool| self.lo < s.lo || self.lo == s.lo && (self.closed || open);
        let under = |open: bool| s.hi < self.hi || s.hi == self.hi && (self.closed || open);
        if s.is_empty() {
            State::Undefined
        } else if above(s.open[0]) && (under(s.open[1]) || self.hi == f64::INFINITY) || self.lo == f64::NEG_INFINITY && under(s.open[1]) {
            State::In
        } else if s.lo > self.hi || s.hi < self.lo || !self.closed && (s.lo >= self.hi || s.hi <= self.lo) {
            State::Out
        } else {
            State::Unknown
        }
    }
}

/// 片側の答え（離れ $t$ の長さで）
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Reach {
    /// 外れる点が無い（どんな δ でもよい）
    All { proven: bool },
    /// $0<t<$ `t` なら帯の中。`proven` は区間演算で確かめたか
    Upto { t: f64, proven: bool },
    /// 近づく先のいくらでも近くに外れる点がある（調べたいちばん近い所 `seen`。`proven` は、すぐ近くが全部外れると区間演算で言えたか）
    Nothing { seen: f64, proven: bool },
}

/// 片側を調べた結果
#[derive(Debug, Clone)]
pub(super) struct Side {
    pub reach: Reach,
    /// 近づく先のすぐ近くに、定義域の点があるか
    pub near: bool,
    /// 帯から外れた点の離れ（近い順。図の印に使う）
    pub bad: Vec<f64>,
}

impl Side {
    /// 使える最大の離れ（無限なら ∞、無ければ 0）
    pub fn length(&self) -> f64 {
        match self.reach {
            Reach::All { .. } => f64::INFINITY,
            Reach::Upto { t, .. } => t,
            Reach::Nothing { .. } => 0.0,
        }
    }

    pub fn proven(&self) -> bool {
        matches!(self.reach, Reach::All { proven: true } | Reach::Upto { proven: true, .. })
    }
}

/// 探し方
#[derive(Debug, Clone, Copy)]
pub(super) struct Search {
    /// 図の大きさ（離れの目安）
    pub scale: f64,
    /// いちばん近い所（これより近いと、倍精度では近づく先と見分けられない）
    pub floor: f64,
    /// いちばん遠い所（定義域を区間に限るとき。無限でもよい）
    pub cap: f64,
    /// 2 倍ごとの点の数と、等間隔の点の数
    pub fine: (usize, usize),
    /// 区間演算で確かめるか
    pub prove: bool,
}

impl Search {
    /// 近づく先 `a`（±∞ なら 0 を渡す）と図の大きさから
    pub fn new(a: f64, scale: f64, coarse: bool) -> Search {
        Search { scale, floor: if a == 0.0 { 1e-60 * scale } else { 1e-13 * a.abs() }, cap: f64::INFINITY, fine: if coarse { (6, 500) } else { (16, 3000) }, prove: true }
    }

    /// 調べる離れ（小さい順）
    fn places(&self, far: bool) -> Vec<f64> {
        let top = self.cap.min(1e9 * self.scale);
        let mut ts = Vec::new();
        // 帯の外れ方が 2 倍ごとに同じ所を見ないように、少しずつずらす
        let step = 2f64.powf(1.0 / self.fine.0 as f64);
        let mut t = self.floor.max(1e-300) * 1.0372;
        while t < top {
            ts.push(t);
            // 倍精度の丸めの近くと、とても近い所は粗く
            t *= if t < 1e-12 * self.scale { step * step } else { step };
        }
        let width = (2.0 * self.scale).min(self.cap);
        for k in 0..self.fine.1 {
            let u = width * (k as f64 + 0.381_966) / self.fine.1 as f64;
            let t = if far { 1.0 / u } else { u };
            if self.floor < t && t < top {
                ts.push(t);
            }
        }
        if self.cap.is_finite() {
            ts.push(self.cap);
        }
        ts.sort_by(f64::total_cmp);
        ts.dedup();
        ts
    }

    /// 1 点の様子。区間演算の使えない式は、丸めの心配の無い離れだけを倍精度で
    fn state(&self, f: &Range, band: &Band, t: f64) -> State {
        if !f.blind {
            let s = band.judge(f.at(t));
            // 値が丸めの幅でちょうど帯の端（段の高さが L − ε）: |f − L| < ε を満たさない。近づく先のすぐ近くは、端へ近づく値かもしれないので数えない
            let edge = s == State::Unknown && !band.closed && t > 1e-9 * self.scale && touches(f, band, t);
            return if edge { State::Out } else { s };
        }
        if t < 1e-7 * self.scale {
            return State::Unknown;
        }
        let v = f.direct(&[t]);
        if v.is_nan() { State::Undefined } else if band.has(v) { State::In } else { State::Out }
    }

    /// 片側を調べる。`far` は $x\to\pm\infty$（$t=\frac1{|x|}$）
    pub fn side(&self, f: &Range, band: &Band, far: bool) -> Side {
        let mut ts = self.places(far);
        // 範囲の含む端（∀x∈[0,1] の 1）は、そこだけ外れることがある
        if let Some(w) = &f.window {
            let ends = [(w.lo, w.open[0]), (w.hi, w.open[1])];
            ts.extend(ends.into_iter().filter(|(t, open)| !open && t.is_finite() && *t > self.floor && *t <= self.cap).map(|(t, _)| t));
            ts.sort_by(f64::total_cmp);
            ts.dedup();
        }
        let states: Vec<State> = ts.iter().map(|&t| self.state(f, band, t)).collect();
        let bad: Vec<f64> = ts.iter().zip(&states).filter(|(_, s)| **s == State::Out).map(|(t, _)| *t).collect();
        // 近づく先の近く（調べた範囲の、桁で数えて近いほう）に、定義された点があるか
        let close = if far { 1e-3 / self.scale.max(1.0) } else { 1e-3 * self.scale };
        let near = ts.iter().zip(&states).any(|(t, s)| *t < close && *s != State::Undefined);
        let settled = |t: f64| ts.iter().zip(&states).filter(|(u, s)| **u < t && matches!(s, State::In | State::Undefined)).count();
        let reach = match bad.first() {
            Some(&t) if t <= if far { 1e-9 } else { 1e-6 * self.scale } && settled(t) < 12 => {
                let proven = !f.blind && (0..60).step_by(6).any(|k| {
                    let s = f.over(&[Span::away(0.0, ts[ts.len() - 1].min(self.scale) * 0.25f64.powi(k))]);
                    s.full && band.judge(s) == State::Out
                });
                Reach::Nothing { seen: t, proven }
            }
            first => {
                let below = |t: f64| ts.iter().zip(&states).rev().find(|(u, s)| **u < t && **s != State::Out).map_or(0.0, |(u, _)| *u);
                match self.settle(f, band, first.map(|&t| (below(t), t))) {
                    // 場合分けの条件 x ≥ 0 は、0 のすぐ隣を丸めの分だけ成り立つと数える。確かめられない、とても小さい幅は「無い」とみる
                    Reach::Upto { t, proven: false } if !far && t <= 1e-9 * self.scale => Reach::Nothing { seen: t, proven: false },
                    reach => reach,
                }
            }
        };
        Side { reach, near, bad }
    }

    /// 外れる点の手前まで縮めて、区間演算で確かめる
    fn settle(&self, f: &Range, band: &Band, mut found: Option<(f64, f64)>) -> Reach {
        // 近づく値がちょうど帯の端のとき（4 < x² の x → 2⁺）、すぐ近くで端に触れて見えても、外れてはいない
        let tiny = 1e-9 * self.scale;
        for _ in 0..60 {
            let Some((good, bad)) = found else {
                if !self.prove || f.blind {
                    return Reach::All { proven: false };
                }
                let top = self.cap.min(1e3 * self.scale);
                return match cover(f, band, top) {
                    Cover::Found(g, b) => {
                        found = Some((g, b));
                        continue;
                    }
                    Cover::Done if self.cap.is_finite() => Reach::All { proven: true },
                    Cover::Done => Reach::All { proven: matches!(band.judge(f.over(&[Span::new(top, f64::INFINITY)])), State::In | State::Undefined) },
                    // 帯の端にちょうど届く点（ε = 1 の sin x の山）: |f − L| < ε を満たさないので、δ はそこまで
                    Cover::Stuck(t) if !band.closed && t > tiny && touches(f, band, t) => Reach::Upto { t, proven: false },
                    Cover::Stuck(_) => Reach::All { proven: false },
                };
            };
            let t = edge(f, band, good, bad);
            if !self.prove || f.blind {
                return Reach::Upto { t, proven: false };
            }
            // 帯の端をちょうどかすめる式（sin x の山が 1）では、近くまで寄るほど確かめられないので、少しずつ手前で
            let mut next = None;
            for back in [1e-9, 1e-7, 1e-5] {
                match cover(f, band, t * (1.0 - back)) {
                    Cover::Done => return Reach::Upto { t, proven: true },
                    Cover::Stuck(s) if s < t * (1.0 - 1e-4) && !band.closed && s > tiny && touches(f, band, s) => return Reach::Upto { t: s, proven: false },
                    Cover::Found(g, b) if b < t * (1.0 - 1e-5) => {
                        next = Some((g, b));
                        break;
                    }
                    _ => {}
                }
            }
            match next {
                Some(n) => found = Some(n),
                None => return Reach::Upto { t, proven: false },
            }
        }
        Reach::Upto { t: found.map_or(0.0, |f| f.0), proven: false }
    }
}

/// 帯の中の `good` と、外の `bad` の間の境目
fn edge(f: &Range, band: &Band, mut good: f64, mut bad: f64) -> f64 {
    for _ in 0..200 {
        // 桁の違う 2 点の間は、比の真ん中で
        let mid = if good > 0.0 && bad > 4.0 * good { (good * bad).sqrt() } else { 0.5 * (good + bad) };
        if mid <= good || mid >= bad {
            break;
        }
        if f.number(mid).is_none_or(|v| band.has(v)) {
            good = mid;
        } else {
            bad = mid;
        }
    }
    if bad.is_finite() { bad } else { good }
}

/// 値が、丸めの程度で帯の端に届いているか
fn touches(f: &Range, band: &Band, t: f64) -> bool {
    f.number(t).is_some_and(|v| (v - band.hi).abs().min((v - band.lo).abs()) <= 1e-12 * (1.0 + v.abs()))
}

enum Cover {
    /// 全部が帯の中と言えた
    Done,
    /// 外れる点があった（その手前で、まだ外れていない離れと、外れる離れ）
    Found(f64, f64),
    /// 決められない所が残った（その離れ）
    Stuck(f64),
}

/// 覆うのに使う箱の数（これで足りなければ「確かめられない」。時計で切ると、機械の速さで答えが変わる）
const BOXES: usize = 20_000;

/// $(0,t]$ の全部が帯の中（か定義域の外）と、区間演算で言えるか
pub(super) fn covered(f: &Range, band: &Band, top: f64) -> bool {
    !f.blind && matches!(cover(f, band, top), Cover::Done)
}

/// $(0,t]$ を、近い所から順に、箱で覆う
fn cover(f: &Range, band: &Band, top: f64) -> Cover {
    if !(top > 0.0) {
        return Cover::Done;
    }
    let mut stack = vec![(0.0, top)];
    let mut left = BOXES;
    while let Some((a, b)) = stack.pop() {
        match band.judge(f.over(&[Span::away(a, b)])) {
            State::In | State::Undefined => continue,
            State::Out => return Cover::Found(a, 0.5 * (a + b)),
            State::Unknown => {}
        }
        let mid = if a == 0.0 { 0.25 * b } else if b > 4.0 * a { (a * b).sqrt() } else { 0.5 * (a + b) };
        if band.judge(f.at(mid)) == State::Out {
            return Cover::Found(a, mid);
        }
        left -= 1;
        if left == 0 || b - a < 1e-14 * b || (a == 0.0 && b < 1e-40 * top) {
            return Cover::Stuck(mid);
        }
        // 近いほうを先に
        stack.push((mid, b));
        stack.push((a, mid));
    }
    Cover::Done
}

#[cfg(test)]
mod tests {
    use super::super::range::Way;
    use super::*;
    use crate::eval::Params;

    fn side(text: &str, way: Way, band: Band) -> Side {
        let f = Range::toward(&crate::parser::parse(text).unwrap(), "x", way, &Params::new()).unwrap();
        let (a, far) = if let Way::At(a, _) = way { (a, false) } else { (0.0, true) };
        Search::new(a, 10.0, false).side(&f, &band, far)
    }

    #[track_caller]
    fn upto(text: &str, way: Way, l: f64, eps: f64, want: f64, sure: bool) {
        let s = side(text, way, Band::around(l, eps));
        let Reach::Upto { t, proven } = s.reach else { panic!("{text}: {:?}", s.reach) };
        assert!((t - want).abs() <= 1e-7 * want, "{text}: {t}、答えは {want}");
        assert_eq!(proven, sure, "{text}");
    }

    #[test]
    fn largest_delta() {
        use std::f64::consts::PI;
        upto("x^2", Way::At(2.0, 1.0), 4.0, 0.5, 4.5f64.sqrt() - 2.0, true);
        upto("x^2", Way::At(2.0, -1.0), 4.0, 0.5, 2.0 - 3.5f64.sqrt(), true);
        upto("(x^2-4)/(x-2)", Way::At(2.0, 1.0), 4.0, 0.01, 0.01, true);
        upto("sin(1/x)*x", Way::At(0.0, 1.0), 0.0, 2.0 / PI, 2.0 / PI, true);
        upto("floor(x)", Way::At(0.5, 1.0), 0.0, 0.5, 0.5, true);
        // 細かい振動: 並べた点の間で外れる所も、覆っている間に見つける
        let (mut a, mut b) = (0.0f64, 0.001f64);
        for _ in 0..80 {
            let m = 0.5 * (a + b);
            if m + (1000.0 * m).sin() / 100.0 < 0.005 { a = m } else { b = m }
        }
        upto("x+sin(1000x)/100", Way::At(0.0, 1.0), 0.0, 0.005, a, true);
        // x > M: M = 1/t
        upto("1/x", Way::Far(1.0), 0.0, 0.1, 0.1, true);
        upto("exp(-1/x)", Way::Far(1.0), 1.0, 0.5, 2f64.ln(), true);
        // 近づく値 4 が、帯 4 < y < 6 の端: 右へは √6 − 2 まで使え、左はどんな δ でも外れる
        let right = side("x^2", Way::At(2.0, 1.0), Band::around(5.0, 1.0));
        assert!((right.length() - (6f64.sqrt() - 2.0)).abs() < 1e-7, "{:?}", right.reach);
        assert!(matches!(side("x^2", Way::At(2.0, -1.0), Band::around(5.0, 1.0)).reach, Reach::Nothing { .. }));
    }

    #[test]
    fn no_delta_or_every_delta() {
        assert!(matches!(side("sign(x)", Way::At(0.0, 1.0), Band::around(0.0, 0.5)).reach, Reach::Nothing { proven: true, .. }));
        assert!(matches!(side("sin(1/x)", Way::At(0.0, -1.0), Band::around(0.0, 0.5)).reach, Reach::Nothing { seen, proven: false } if seen < 1e-9));
        // 山がちょうど帯の端: δ = π/2
        let s = side("sin(x)", Way::At(0.0, 1.0), Band::around(0.0, 1.0));
        assert!((s.length() - std::f64::consts::FRAC_PI_2).abs() < 1e-6 && !s.proven(), "{:?}", s.reach);
        assert_eq!(side("sin(1/x)", Way::At(0.0, 1.0), Band::around(0.0, 1.5)).reach, Reach::All { proven: true });
        assert_eq!(side("3", Way::At(1.0, 1.0), Band::around(3.0, 0.1)).reach, Reach::All { proven: true });
        // とても小さい δ = e^{-20}
        upto("1/ln(x)", Way::At(0.0, 1.0), 0.0, 0.05, (-20f64).exp(), true);
        // 定義域の外の側
        assert!(!side("sqrt(x)", Way::At(0.0, -1.0), Band::around(0.0, 0.1)).near);
        // ∞ に近づく: 1/x² > 100 ⇔ |x| < 0.1
        let up = Band { lo: 100.0, hi: f64::INFINITY, closed: false };
        let s = side("1/x^2", Way::At(0.0, 1.0), up);
        assert!(matches!(s.reach, Reach::Upto { t, proven: true } if (t - 0.1).abs() < 1e-9), "{:?}", s.reach);
        assert!(matches!(side("1/x", Way::At(0.0, -1.0), up).reach, Reach::Nothing { .. }));
    }
}
