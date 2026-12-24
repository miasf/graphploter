//! 0・1 の段の関数と、遅れ・一瞬の変わり目（文書 32 の BA9）。式を知らない純粋な関数だけを置く。
//!
//! 波形 [`Wave`] は、変わりうる時刻 `cuts` と、そこでの値・間の値を持つ。端の点の値（●・○）を区別するので、
//! 1 点だけ値の違う所も落とさない

/// 0・1 の段の関数
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wave<T> {
    /// 変わりうる時刻（小さい順）
    pub cuts: Vec<T>,
    /// 時刻 `cuts[k]` での値
    pub at: Vec<bool>,
    /// 間の値（`cuts` より 1 つ多い。初めは一番左）
    pub between: Vec<bool>,
}

/// 値の続く範囲。端が無ければ `None`（見ている範囲の外へ続く）。`bool` は端の点を含むか
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Run {
    pub value: bool,
    pub from: Option<(f64, bool)>,
    pub to: Option<(f64, bool)>,
}

impl Run {
    /// 時刻 t を含むか
    pub fn has(&self, t: f64) -> bool {
        self.from.is_none_or(|(a, closed)| t > a || closed && t == a) && self.to.is_none_or(|(b, closed)| t < b || closed && t == b)
    }
}

impl Wave<f64> {
    /// 値の続く範囲（同じ値の隣どうしはまとめる）
    pub fn runs(&self) -> Vec<Run> {
        let mut out = vec![Run { value: self.between[0], from: None, to: None }];
        let mut put = |value: bool, start: (f64, bool)| {
            let last = out.last_mut().expect("1 つはある");
            if last.value != value {
                last.to = Some((start.0, !start.1));
                out.push(Run { value, from: Some(start), to: None });
            }
        };
        for (k, t) in self.cuts.iter().enumerate() {
            put(self.at[k], (*t, true));
            put(self.between[k + 1], (*t, false));
        }
        out
    }

    /// 値の変わる時刻（1 点だけ違う所は、同じ時刻が 2 回）
    pub fn changes(&self) -> Vec<f64> {
        self.runs().iter().filter_map(|r| r.from.map(|f| f.0)).collect()
    }
}

/// 遅れのせいで一瞬だけ変わる所（ハザード）: `out` の、両側と値の違う範囲のうち
///
/// - 1 点だけのもの
/// - 遅れを 0 にした波形 `ideal` に、もとになる値の無いもの。時刻 t の値は、入力の t − 遅れ 〜 t + 進み（`late`・`early` は、いちばん大きいもの）で
///   決まる。その間ずっと `ideal` が同じ値で落ち着いている t が範囲の中にあれば、その値は遅れのせいではない。
///   また、遅れて届いただけの短い波（$x(t-2)$ の幅 1 の波）は、効く時間に `ideal` も 2 回変わっているので入れない
pub fn glitches(out: &Wave<f64>, ideal: &Wave<f64>, late: f64, early: f64) -> Vec<Run> {
    let changes = ideal.changes();
    let steady = ideal.runs();
    let slack = 1e-9 * (1.0 + late + early);
    out.runs()
        .into_iter()
        .filter(|r| {
            let (Some((a, _)), Some((b, _))) = (r.from, r.to) else { return false };
            let settled = steady.iter().filter(|s| s.value == r.value).any(|s| {
                let from = s.from.map_or(a, |e| a.max(e.0 + late));
                let to = s.to.map_or(b, |e| b.min(e.0 - early));
                to - from > slack
            });
            a == b || !settled && changes.iter().filter(|t| **t >= a - late - slack && **t <= b + early + slack).count() < 2
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// t < c で 1、t ≥ c で 0（`closed` なら t = c も 1）
    fn falls(c: f64, closed: bool) -> Wave<f64> {
        Wave { cuts: vec![c], at: vec![closed], between: vec![true, false] }
    }

    /// 2 つの波形を合わせる
    fn join(a: &Wave<f64>, b: &Wave<f64>, op: impl Fn(bool, bool) -> bool) -> Wave<f64> {
        let mut cuts: Vec<f64> = a.cuts.iter().chain(&b.cuts).copied().collect();
        cuts.sort_by(f64::total_cmp);
        cuts.dedup();
        let value = |w: &Wave<f64>, t: f64| w.runs().iter().find(|r| r.has(t)).unwrap().value;
        let middle: Vec<f64> = (0..=cuts.len()).map(|k| match (k.checked_sub(1).map(|k| cuts[k]), cuts.get(k)) { (Some(a), Some(b)) => 0.5 * (a + b), (Some(a), None) => a + 1.0, (None, Some(b)) => b - 1.0, _ => 0.0 }).collect();
        Wave { at: cuts.iter().map(|t| op(value(a, *t), value(b, *t))).collect(), between: middle.iter().map(|t| op(value(a, *t), value(b, *t))).collect(), cuts }
    }

    #[test]
    fn runs_and_ends() {
        assert_eq!(falls(0.0, false).runs(), [Run { value: true, from: None, to: Some((0.0, false)) }, Run { value: false, from: Some((0.0, true)), to: None }]);
        assert_eq!(falls(0.0, true).runs()[1], Run { value: false, from: Some((0.0, false)), to: None });
        // 変わらない境目はまとめる
        let flat = Wave { cuts: vec![0.0, 1.0], at: vec![true, true], between: vec![true; 3] };
        assert_eq!(flat.runs().len(), 1);
        assert!(flat.changes().is_empty());
        // 1 点だけ違う
        let dot = Wave { cuts: vec![0.0], at: vec![false], between: vec![true, true] };
        assert_eq!(dot.runs()[1], Run { value: false, from: Some((0.0, true)), to: Some((0.0, true)) });
        assert_eq!(dot.changes(), [0.0, 0.0]);
        assert!(dot.runs()[1].has(0.0) && !dot.runs()[0].has(0.0) && dot.runs()[2].has(0.1));
    }

    /// (x∧1)∨(¬x∧1) の ¬x だけ 2 遅れる: [0, 2) で 0
    #[test]
    fn late_inverter() {
        let (x, late) = (falls(0.0, false), falls(2.0, false));
        let out = join(&x, &late, |a, b| a || !b);
        let ideal = join(&x, &x, |a, b| a || !b);
        let want = Run { value: false, from: Some((0.0, true)), to: Some((2.0, false)) };
        assert_eq!(glitches(&out, &ideal, 2.0, 0.0), [want]);
        // y∧z = 1 を足すと、ずっと 1
        assert!(glitches(&join(&out, &out, |_, _| true), &ideal, 2.0, 0.0).is_empty());
        // 遅れが無ければ、起きない
        assert!(glitches(&ideal, &ideal, 0.0, 0.0).is_empty());
    }

    #[test]
    fn a_late_pulse_is_not_a_glitch() {
        let pulse = |a: f64, b: f64| Wave { cuts: vec![a, b], at: vec![true, false], between: vec![false, true, false] };
        assert!(glitches(&pulse(2.0, 3.0), &pulse(0.0, 1.0), 2.0, 0.0).is_empty());
        // 進める（x(t+2)）ときも同じ
        assert!(glitches(&pulse(-2.0, -1.0), &pulse(0.0, 1.0), 0.0, 2.0).is_empty());
        // 遅れを 0 にすると 0 のままなら、印が付く
        let zero = Wave { cuts: vec![], at: vec![], between: vec![false] };
        assert_eq!(glitches(&pulse(2.0, 3.0), &zero, 2.0, 0.0).len(), 1);
        // 1 回変わるだけの所での 0 → 1 → 0 → 1
        let twice = Wave { cuts: vec![0.0, 1.0, 2.0], at: vec![true, false, true], between: vec![false, true, false, true] };
        let once = Wave { cuts: vec![0.0], at: vec![true], between: vec![false, true] };
        assert_eq!(glitches(&twice, &once, 2.0, 0.0).len(), 2);
    }

    /// 時計 a（幅 1）と、半分の速さの b の ⊕。b が 0.5 遅れると、値の変わる所に幅 0.5 の余りが出る。落ち着いた幅 1.5 の値には付けない
    #[test]
    fn clocks_with_a_small_delay() {
        let clock = |width: f64, late: f64, t: f64| ((t - late) / width).floor().rem_euclid(2.0) == 1.0;
        let wave = |late: f64| {
            let cuts: Vec<f64> = (0..=32).map(|k| 0.25 * f64::from(k)).collect();
            let f = |t: f64| clock(1.0, 0.0, t) ^ clock(2.0, late, t);
            Wave { at: cuts.iter().map(|t| f(*t)).collect(), between: (0..=33).map(|k| f(0.25 * f64::from(k) - 0.125)).collect(), cuts }
        };
        let brief = glitches(&wave(0.5), &wave(0.0), 0.5, 0.0);
        assert!(!brief.is_empty());
        for r in &brief {
            assert!(r.to.unwrap().0 - r.from.unwrap().0 <= 0.5, "{r:?}");
        }
    }

    /// 開いた端どうしの「または」は、境目の 1 点だけ 0
    #[test]
    fn single_points() {
        let (left, right) = (falls(0.0, false), falls(0.0, true));
        let out = join(&left, &right, |a, b| a || !b);
        assert_eq!(glitches(&out, &out, 0.0, 0.0), [Run { value: false, from: Some((0.0, true)), to: Some((0.0, true)) }]);
        // 片方が閉じていれば起きない
        assert!(glitches(&join(&left, &left, |a, b| a || !b), &out, 0.0, 0.0).is_empty());
    }
}
