//! 番号ごとの項の足し方と掛け方（かつ・または、積・和、積・最大、和・最小 …）。式も図も知らない計算だけ。
//!
//! - 数は [`Num`]: 分数で書けるものは分数のまま（同点かどうかを言い切るため）、ほかは小数
//! - **項が 1 つも無いとき**: $\sum$ は 0、$\prod$ は 1、$\forall$ は真、$\exists$ は偽。$\max$・$\min$ は値なし（空集合に最大・最小は無い）。
//!   道の図では、通れる道が 1 本も無いときの答え [`Way::none`]（確率なら 0、費用なら $+\infty$）を使う
//! - **辺が無い**ことの書き方は、見方ごとに違う（[`Way::none`]）。見方を替えるときは [`Way::moved`] で置き換える。
//!   0 のままでは、費用の表で「ただで通れる辺」になってしまう

use std::cmp::Ordering;

use crate::equation::format_number;
use crate::groebner::Rat;

/// 数 1 つ
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Num {
    pub v: f64,
    /// 分数で書けるときの、その分数
    pub q: Option<Rat>,
}

/// 小数の値どうしを、同じかどうか言い切れない近さ
const NEAR: f64 = 1e-12;

impl Num {
    pub fn real(v: f64) -> Num {
        Num { v, q: None }
    }
    pub fn rat(q: Rat) -> Num {
        Num { v: q.f(), q: Some(q) }
    }
    pub fn int(k: i64) -> Num {
        Num::rat(Rat::new(k as i128, 1).unwrap_or_else(Rat::zero))
    }
    pub fn is_zero(&self) -> bool {
        self.q.as_ref().map_or(self.v == 0.0, Rat::is_zero)
    }

    fn with(&self, o: &Num, v: f64, q: impl Fn(&Rat, &Rat) -> Option<Rat>) -> Num {
        match self.q.as_ref().zip(o.q.as_ref()).and_then(|(a, b)| q(a, b)) {
            Some(q) => Num::rat(q),
            None => Num::real(v),
        }
    }
    pub fn plus(&self, o: &Num) -> Num {
        self.with(o, self.v + o.v, Rat::add)
    }
    pub fn times(&self, o: &Num) -> Num {
        self.with(o, self.v * o.v, Rat::mul)
    }

    /// 大きさの比べ。小数で、近すぎて言い切れなければ None
    pub fn against(&self, o: &Num) -> Option<Ordering> {
        if let Some((a, b)) = self.q.as_ref().zip(o.q.as_ref()) {
            return Some(a.0.cmp(&b.0));
        }
        if self.v.is_infinite() || o.v.is_infinite() {
            return self.v.partial_cmp(&o.v);
        }
        let near = (self.v - o.v).abs() <= NEAR * self.v.abs().max(o.v.abs());
        (!near).then(|| self.v.partial_cmp(&o.v)).flatten()
    }

    /// 見せる文: 短い分数なら分数、長ければ小数（「約」は付けない。付けるのは [`Num::said`]）
    pub fn text(&self) -> String {
        match &self.q {
            Some(q) => {
                let t = q.0.to_string().replace('-', "−");
                if t.chars().count() <= 9 { t } else { format_number(self.v) }
            }
            None if self.v.is_infinite() => if self.v > 0.0 { "∞".into() } else { "−∞".into() },
            None => format_number(self.v),
        }
    }
    /// 文の中で言う値。分数で言えなければ「約」を付ける
    pub fn said(&self) -> String {
        let t = self.text();
        let whole = self.v.is_infinite() || self.q.as_ref().is_some_and(|q| q.0.to_string().replace('-', "−") == t);
        if whole { t } else { format!("約 {t}") }
    }
}

/// 番号ごとの項の足し方
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Fold {
    Sum,
    Prod,
    Max,
    Min,
    Any,
    All,
}

impl Fold {
    /// 真理値をまとめるか
    pub fn logical(self) -> bool {
        matches!(self, Fold::Any | Fold::All)
    }
    /// 1 つ（か、いくつか）の項で答えが決まるか
    pub fn chooses(self) -> bool {
        matches!(self, Fold::Max | Fold::Min)
    }
    pub fn sign(self) -> &'static str {
        match self {
            Fold::Sum => "Σ",
            Fold::Prod => "Π",
            Fold::Max => "max",
            Fold::Min => "min",
            Fold::Any => "∃",
            Fold::All => "∀",
        }
    }
}

/// まとめた答え
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Folded {
    /// 値。項が無くて値も無ければ None
    pub value: Option<Num>,
    /// 答えを決めた項の番号（0 から。max・min は同点の全部、∃ は真の全部、∀ が偽なら偽の全部、ほかは空）
    pub by: Vec<usize>,
    /// 小数で近すぎて、同点かどうか言い切れない項があるか
    pub unsure: bool,
}

/// 項を 1 つにまとめる
pub(crate) fn fold(f: Fold, terms: &[Num]) -> Folded {
    let plain = |value, by| Folded { value, by, unsure: false };
    match f {
        Fold::Sum => plain(Some(terms.iter().fold(Num::int(0), |s, t| s.plus(t))), Vec::new()),
        Fold::Prod => plain(Some(terms.iter().fold(Num::int(1), |s, t| s.times(t))), Vec::new()),
        Fold::Any => {
            let by: Vec<usize> = (0..terms.len()).filter(|&k| !terms[k].is_zero()).collect();
            plain(Some(Num::int(i64::from(!by.is_empty()))), by)
        }
        Fold::All => {
            let by: Vec<usize> = (0..terms.len()).filter(|&k| terms[k].is_zero()).collect();
            plain(Some(Num::int(i64::from(by.is_empty()))), by)
        }
        Fold::Max | Fold::Min => {
            let Some(first) = terms.first() else { return plain(None, Vec::new()) };
            let better = if f == Fold::Max { Ordering::Greater } else { Ordering::Less };
            let mut best = first;
            for t in terms {
                if t.v.partial_cmp(&best.v) == Some(better) || t.against(best) == Some(better) {
                    best = t;
                }
            }
            let mut unsure = false;
            let by = (0..terms.len())
                .filter(|&k| match terms[k].against(best) {
                    Some(o) => o == Ordering::Equal,
                    None => {
                        unsure |= !std::ptr::eq(&terms[k], best);
                        true
                    }
                })
                .collect();
            Folded { value: Some(best.clone()), by, unsure }
        }
    }
}

/// 中間の点を通る道の見方: 足し方と掛け方の組
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Way {
    /// 届くか（かつ・または）
    Reach,
    /// 何通りか（積・和）
    Count,
    /// 確率（積・和）
    Chance,
    /// 一番起きやすい 1 本の道（積・最大）
    Best,
    /// 一番安い道（和・最小）
    Cheap,
}

impl Way {
    pub const ALL: [Way; 5] = [Way::Reach, Way::Count, Way::Chance, Way::Best, Way::Cheap];

    /// ⚙ の値
    pub fn key(self) -> &'static str {
        match self {
            Way::Reach => "reach",
            Way::Count => "count",
            Way::Chance => "chance",
            Way::Best => "best",
            Way::Cheap => "cheap",
        }
    }
    pub fn read(text: Option<&str>) -> Option<Way> {
        Way::ALL.into_iter().find(|w| Some(w.key()) == text)
    }
    pub fn name(self) -> &'static str {
        match self {
            Way::Reach => "届くか（かつ・または）",
            Way::Count => "何通りか（積・和）",
            Way::Chance => "確率（積・和）",
            Way::Best => "一番起きやすい道（積・最大）",
            Way::Cheap => "一番安い道（和・最小）",
        }
    }
    pub fn fold(self) -> Fold {
        match self {
            Way::Reach => Fold::Any,
            Way::Count | Way::Chance => Fold::Sum,
            Way::Best => Fold::Max,
            Way::Cheap => Fold::Min,
        }
    }
    /// 辺 2 本をつなぐ記号
    pub fn joint(self) -> &'static str {
        match self {
            Way::Reach => "∧",
            Way::Cheap => "+",
            _ => "·",
        }
    }
    /// 辺 2 本をつなぐ。片方の辺が無ければ、道も無い
    pub fn join(self, a: &Num, b: &Num) -> Num {
        if self.absent(a) || self.absent(b) {
            return self.none();
        }
        match self {
            Way::Reach => Num::int(1),
            Way::Cheap => a.plus(b),
            _ => a.times(b),
        }
    }
    /// 辺が無いこと・道が 1 本も無いことの値
    pub fn none(self) -> Num {
        if self == Way::Cheap { Num::real(f64::INFINITY) } else { Num::int(0) }
    }
    pub fn absent(self, a: &Num) -> bool {
        if self == Way::Cheap { a.v == f64::INFINITY } else { a.is_zero() }
    }

    /// 表の数 `a`（見方 `from` で書いた辺）を、この見方の辺に置き換える。辺が無いことは、この見方の「無い」に
    pub fn moved(self, from: Way, a: &Num, whole: bool) -> Num {
        if from.absent(a) {
            return self.none();
        }
        match self {
            Way::Reach => Num::int(1),
            // 本数の表（0 以上の整数）なら本数のまま。確率・費用の表なら、辺 1 本
            Way::Count if !whole || from == Way::Cheap => Num::int(1),
            _ => a.clone(),
        }
    }
}

/// 掛け方が足し方に分配するか: $a\otimes(b\oplus c)=(a\otimes b)\oplus(a\otimes c)$。中間の点が 2 段以上あるとき、
/// 途中でまとめてよいのは、これが成り立つ組だけ。積・最大（最小）は、負の数があると成り立たない（$-1\cdot\max(1,2)\ne\max(-1,-2)$）
pub(crate) fn distributes(way: Way, entries: impl Iterator<Item = f64>) -> bool {
    way != Way::Best || entries.fold(true, |ok, v| ok && v >= 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(a: i128, b: i128) -> Num {
        Num::rat(Rat::new(a, b).unwrap())
    }

    /// 項が 1 つも無いとき
    #[test]
    fn nothing_to_add() {
        let empty = |f| fold(f, &[]).value.map(|n| n.v);
        assert_eq!(empty(Fold::Sum), Some(0.0));
        assert_eq!(empty(Fold::Prod), Some(1.0));
        assert_eq!(empty(Fold::All), Some(1.0));
        assert_eq!(empty(Fold::Any), Some(0.0));
        assert_eq!(empty(Fold::Max), None);
        assert_eq!(empty(Fold::Min), None);
    }

    /// 辺が無いことは、見方ごとに置き換わる（確率の 0 は、費用の 0 ではない）
    #[test]
    fn a_missing_edge_is_not_a_free_edge() {
        let none = Num::int(0);
        assert_eq!(Way::Cheap.moved(Way::Chance, &none, false).v, f64::INFINITY);
        assert_eq!(Way::Chance.moved(Way::Cheap, &Num::real(f64::INFINITY), false).v, 0.0);
        // 費用 0 の辺はある
        assert_eq!(Way::Reach.moved(Way::Cheap, &none, false).v, 1.0);
        assert_eq!(Way::Cheap.join(&Num::int(3), &Num::real(f64::INFINITY)).v, f64::INFINITY);
        assert_eq!(Way::Count.moved(Way::Chance, &q(1, 3), false).v, 1.0);
        assert_eq!(Way::Count.moved(Way::Count, &q(2, 1), true).v, 2.0);
    }

    /// 1/3·1/2 と 2/3·1/4 は同点（どちらも 1/6）
    #[test]
    fn ties_are_exact() {
        let terms = [q(1, 3).times(&q(1, 2)), q(2, 3).times(&q(1, 4))];
        let f = fold(Fold::Max, &terms);
        assert_eq!((f.by.as_slice(), f.unsure), (&[0, 1][..], false));
        assert_eq!(f.value.unwrap().text(), "1/6");
        // 小数で近すぎるものは、言い切らない
        let near = [Num::real(0.1 + 0.2), Num::real(0.3)];
        assert!(fold(Fold::Min, &near).unsure);
    }

    #[test]
    fn negative_numbers_break_the_product_of_a_maximum() {
        assert!(distributes(Way::Best, [0.5, 0.0].into_iter()));
        assert!(!distributes(Way::Best, [0.5, -1.0].into_iter()));
        assert!(distributes(Way::Cheap, [0.5, -1.0].into_iter()));
    }
}
