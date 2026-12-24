//! 矢印の図の上の ◇・□、上に閉じた集合、数直線・有限の位相の開集合、平面の部分空間（文書 32 の BA10）。式を知らない純粋な関数だけを置く。
//!
//! - 点は番号 0〜n−1、点の集まりは `Vec<bool>`。全部の集まりを調べるときだけ、番号 k の点を下から k 番目のビットにした `u64`
//! - 数直線の開集合は、切る点 k 個で「区間・点・区間・…」の 2k+1 個に分けた升の集まりで持つ（[`Fence`]）。
//!   切る点の間の開集合どうしの ∩・∪・内部は、この升の中だけで正確に計算できる

/// 矢印の図（点と、点から出る矢印の行き先）
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub to: Vec<Vec<usize>>,
}

/// 関係の性質と、それと同じことを言う式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Property {
    /// 反射的 ⇔ どの P でも □P ⊆ P
    Reflexive,
    /// 推移的 ⇔ どの P でも □P ⊆ □□P
    Transitive,
    /// 対称的 ⇔ どの P でも P ⊆ □◇P
    Symmetric,
}

pub const PROPERTIES: [Property; 3] = [Property::Reflexive, Property::Transitive, Property::Symmetric];

/// 性質と式の対応を、全部の P で調べた答え
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checked {
    /// 調べた P の数（全部）
    pub sets: u64,
    /// 式が成り立たない P の数
    pub broken: u64,
    /// 壊す P のうち、点のいちばん少ないものと、そこで壊れる点
    pub example: Option<(Vec<bool>, usize)>,
}

impl Frame {
    pub fn new(n: usize, related: &mut dyn FnMut(usize, usize) -> bool) -> Frame {
        Frame { to: (0..n).map(|x| (0..n).filter(|y| related(x, *y)).collect()).collect() }
    }

    pub fn len(&self) -> usize {
        self.to.len()
    }

    pub fn is_empty(&self) -> bool {
        self.to.is_empty()
    }

    pub fn has(&self, x: usize, y: usize) -> bool {
        self.to[x].contains(&y)
    }

    /// ◇P: 行き先のどれかが P に入る点
    pub fn diamond(&self, p: &[bool]) -> Vec<bool> {
        self.to.iter().map(|to| to.iter().any(|y| p[*y])).collect()
    }

    /// □P: 行き先の全部が P に入る点（行き先の無い点も入る）
    pub fn square(&self, p: &[bool]) -> Vec<bool> {
        self.to.iter().map(|to| to.iter().all(|y| p[*y])).collect()
    }

    /// 性質が無ければ、壊している点（反射: x、推移: x→y→z で x→z が無い、対称: x→y で y→x が無い）
    pub fn lacks(&self, q: Property) -> Option<Vec<usize>> {
        let mut all = 0..self.len();
        match q {
            Property::Reflexive => all.find(|x| !self.has(*x, *x)).map(|x| vec![x]),
            Property::Transitive => all.find_map(|x| self.to[x].iter().find_map(|&y| self.to[y].iter().find(|z| !self.has(x, **z)).map(|&z| vec![x, y, z]))),
            Property::Symmetric => all.find_map(|x| self.to[x].iter().find(|y| !self.has(**y, x)).map(|&y| vec![x, y])),
        }
    }

    /// 式の左辺・右辺
    pub fn sides(&self, q: Property, p: &[bool]) -> (Vec<bool>, Vec<bool>) {
        match q {
            Property::Reflexive => (self.square(p), p.to_vec()),
            Property::Transitive => (self.square(p), self.square(&self.square(p))),
            Property::Symmetric => (p.to_vec(), self.square(&self.diamond(p))),
        }
    }

    /// 性質に当たる式を、全部の P（2ⁿ 個）で調べる。`more` が偽を返したら None
    pub fn check(&self, q: Property, more: &mut dyn FnMut() -> bool) -> Option<Checked> {
        let n = self.len();
        if n > 40 {
            return None;
        }
        let masks: Vec<u64> = self.to.iter().map(|to| to.iter().fold(0, |m, y| m | 1 << y)).collect();
        let square = |p: u64| masks.iter().enumerate().fold(0u64, |s, (x, m)| s | u64::from(m & !p == 0) << x);
        let diamond = |p: u64| masks.iter().enumerate().fold(0u64, |s, (x, m)| s | u64::from(m & p != 0) << x);
        let (mut broken, mut best) = (0u64, None::<(u64, u64)>);
        for p in 0..1u64 << n {
            if p % 65536 == 65535 && !more() {
                return None;
            }
            let bad = match q {
                Property::Reflexive => square(p) & !p,
                Property::Transitive => square(p) & !square(square(p)),
                Property::Symmetric => p & !square(diamond(p)),
            };
            if bad != 0 {
                broken += 1;
                if best.is_none_or(|b| p.count_ones() < b.0.count_ones()) {
                    best = Some((p, bad));
                }
            }
        }
        let example = best.map(|(p, bad)| ((0..n).map(|k| p >> k & 1 == 1).collect(), bad.trailing_zeros() as usize));
        Some(Checked { sets: 1 << n, broken, example })
    }

    /// 段（矢印の先ほど上）。輪があれば None（自分への矢印は数えない）
    pub fn levels(&self) -> Option<Vec<usize>> {
        let n = self.len();
        let mut at = vec![0usize; n];
        for _ in 0..=n {
            let mut moved = false;
            for x in 0..n {
                for &y in self.to[x].iter().filter(|y| **y != x) {
                    if at[y] <= at[x] {
                        at[y] = at[x] + 1;
                        moved = true;
                    }
                }
            }
            if !moved {
                return Some(at);
            }
        }
        None
    }

    /// 間の点を通ってたどれる矢印と、自分への矢印を省いたもの（前順序の図）。互いに行き来できる点の間の矢印は残す
    pub fn reduced(&self) -> Frame {
        let one_way = |x: usize, y: usize| self.has(x, y) && !self.has(y, x);
        Frame::new(self.len(), &mut |x, y| x != y && self.has(x, y) && !(0..self.len()).any(|z| one_way(x, z) && one_way(z, y)))
    }
}

/// 開集合の集まりの決める前順序: x から y へ矢印 = x の入る集合の全部に y も入る。上に閉じた集合の全部からは、もとの前順序に戻る
pub fn specialization(n: usize, sets: &[Vec<bool>]) -> Frame {
    Frame::new(n, &mut |x, y| sets.iter().all(|u| !u[x] || u[y]))
}

// ---------------------------------------------------------------------------
// 数直線の開集合
// ---------------------------------------------------------------------------

/// 数直線を、点 `cuts` 個で切った升: 番号 0, 2, 4, … が開いた区間、1, 3, … が切る点
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fence {
    pub cuts: usize,
}

impl Fence {
    pub fn cells(self) -> usize {
        2 * self.cuts + 1
    }

    /// 開集合か: 入っている点の両隣の区間も入っている
    pub fn open(self, set: u32) -> bool {
        self.interior(set) == set
    }

    /// 内部: 両隣の区間が入っていない点を除く
    pub fn interior(self, set: u32) -> u32 {
        (0..self.cuts).map(|k| 2 * k + 1).filter(|p| set >> (p - 1) & 0b111 != 0b111).fold(set, |s, p| s & !(1 << p))
    }

    /// 開集合の全部（升の少ない順）
    pub fn opens(self) -> Vec<u32> {
        let mut out: Vec<u32> = (0..1u32 << self.cells()).filter(|s| self.open(*s)).collect();
        out.sort_by_key(|s| (s.count_ones(), *s));
        out
    }

    /// つながった区間の並び: 左右の端の切る点の番号（None なら ∞）
    pub fn spans(self, set: u32) -> Vec<(Option<usize>, Option<usize>)> {
        let mut out: Vec<(Option<usize>, Option<usize>)> = Vec::new();
        let mut from = None;
        for c in 0..=self.cells() {
            let on = c < self.cells() && set >> c & 1 == 1;
            match (on, from) {
                (true, None) => from = Some(c),
                (false, Some(a)) => {
                    out.push(((a > 0).then(|| a / 2 - 1), (c < self.cells()).then_some(c / 2)));
                    from = None;
                }
                _ => {}
            }
        }
        out
    }
}

// ---------------------------------------------------------------------------
// 平面の部分空間
// ---------------------------------------------------------------------------

/// 平面 ℝ² の部分空間
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Subspace {
    /// {0}
    Origin,
    /// 0 を通る直線の向き（長さ 1。向きは上向きか、右向き）
    Line([f64; 2]),
    /// ℝ² の全体
    Plane,
}

/// 同じ直線とみなす、向きの差の角
const SAME: f64 = 1e-12;

impl Subspace {
    /// ベクトルの張る空間
    pub fn span(vectors: &[[f64; 2]]) -> Subspace {
        vectors.iter().fold(Subspace::Origin, |s, v| s.join(Subspace::line(*v)))
    }

    /// ベクトル 1 つの張る空間（0 なら {0}）
    pub fn line(v: [f64; 2]) -> Subspace {
        let l = v[0].hypot(v[1]);
        if l < 1e-300 || !l.is_finite() {
            return Subspace::Origin;
        }
        let s = if v[1] < -SAME * l || v[1].abs() <= SAME * l && v[0] < 0.0 { -l } else { l };
        Subspace::Line([v[0] / s, v[1] / s])
    }

    pub fn same(self, o: Subspace) -> bool {
        match (self, o) {
            (Subspace::Line(a), Subspace::Line(b)) => (a[0] * b[1] - a[1] * b[0]).abs() <= SAME,
            (Subspace::Origin, Subspace::Origin) | (Subspace::Plane, Subspace::Plane) => true,
            _ => false,
        }
    }

    pub fn dim(self) -> usize {
        match self {
            Subspace::Origin => 0,
            Subspace::Line(_) => 1,
            Subspace::Plane => 2,
        }
    }

    /// 交わり
    pub fn meet(self, o: Subspace) -> Subspace {
        match (self, o) {
            (Subspace::Plane, x) | (x, Subspace::Plane) => x,
            (a, b) if a.same(b) => a,
            _ => Subspace::Origin,
        }
    }

    /// 張る空間（和）
    pub fn join(self, o: Subspace) -> Subspace {
        match (self, o) {
            (Subspace::Origin, x) | (x, Subspace::Origin) => x,
            (a, b) if a.same(b) => a,
            _ => Subspace::Plane,
        }
    }

    /// 直交する空間
    pub fn perp(self) -> Subspace {
        match self {
            Subspace::Origin => Subspace::Plane,
            Subspace::Plane => Subspace::Origin,
            Subspace::Line([x, y]) => Subspace::line([-y, x]),
        }
    }

    /// 含まれるか
    pub fn within(self, o: Subspace) -> bool {
        self.meet(o).same(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(n: usize, pairs: &[(usize, usize)]) -> Frame {
        Frame::new(n, &mut |x, y| pairs.contains(&(x, y)))
    }

    fn set(n: usize, on: &[usize]) -> Vec<bool> {
        (0..n).map(|k| on.contains(&k)).collect()
    }

    /// 指示の表の例: 3 は行き先が無いので □P に入り、◇P に入らない
    #[test]
    fn dead_ends_are_in_every_square() {
        let f = frame(4, &[(0, 1), (1, 2), (2, 0), (2, 3)]);
        let p = set(4, &[2, 3]);
        assert_eq!(f.diamond(&p), set(4, &[1, 2]));
        assert_eq!(f.square(&p), set(4, &[1, 3]));
        assert_eq!(f.diamond(&set(4, &[])), set(4, &[]));
        assert_eq!(f.square(&set(4, &[])), set(4, &[3]));
    }

    /// 3 点の関係 512 個の全部で、性質と「全部の P で式が成り立つ」が同じ。□ は ◇ の否定の言いかえ
    #[test]
    fn properties_match_their_formulas() {
        for code in 0..512u32 {
            let f = Frame::new(3, &mut |x, y| code >> (3 * x + y) & 1 == 1);
            for q in PROPERTIES {
                let r = f.check(q, &mut || true).unwrap();
                assert_eq!(r.sets, 8);
                assert_eq!(f.lacks(q).is_none(), r.broken == 0, "{code} {q:?}");
                if let Some((p, x)) = r.example {
                    let (l, right) = f.sides(q, &p);
                    assert!(l[x] && !right[x]);
                }
            }
            for p in 0..8u32 {
                let p: Vec<bool> = (0..3).map(|k| p >> k & 1 == 1).collect();
                let not = |v: Vec<bool>| v.into_iter().map(|b| !b).collect::<Vec<_>>();
                assert_eq!(f.square(&p), not(f.diamond(&not(p.clone()))));
            }
        }
    }

    #[test]
    fn levels_and_reduction() {
        // 0 ≤ 1 ≤ 2（全部の組）は、矢印 2 本に
        let chain = frame(3, &[(0, 0), (1, 1), (2, 2), (0, 1), (1, 2), (0, 2)]);
        assert_eq!(chain.reduced(), frame(3, &[(0, 1), (1, 2)]));
        assert_eq!(chain.levels(), Some(vec![0, 1, 2]));
        assert_eq!(frame(2, &[(0, 1), (1, 0)]).levels(), None);
        assert_eq!(frame(2, &[(0, 1), (1, 0), (0, 0), (1, 1)]).reduced(), frame(2, &[(0, 1), (1, 0)]));
    }

    #[test]
    fn up_sets_give_back_the_order() {
        // 0 ≤ 1、0 ≤ 2 の上に閉じた集合
        let sets = [vec![], vec![1], vec![2], vec![1, 2], vec![0, 1, 2]].map(|s| set(3, &s));
        assert_eq!(specialization(3, &sets), frame(3, &[(0, 0), (1, 1), (2, 2), (0, 1), (0, 2)]));
    }

    #[test]
    fn open_sets_of_the_line() {
        let f = Fence { cuts: 1 };
        // (−∞,0)・{0}・(0,∞): 開集合は ∅・左・右・左右・全体
        assert_eq!(f.opens(), [0b000, 0b001, 0b100, 0b101, 0b111]);
        assert_eq!(f.interior(0b011), 0b001);
        let f = Fence { cuts: 3 };
        // (0 番, 1 番) ∪ (1 番, 2 番) の外の内部と、もう 1 回
        let u = 0b0010100;
        let not = |s: u32| f.interior(!s & 0b1111111);
        assert_eq!(f.spans(u), [(Some(0), Some(1)), (Some(1), Some(2))]);
        assert_eq!(f.spans(not(u)), [(None, Some(0)), (Some(2), None)]);
        assert_eq!(f.spans(not(not(u))), [(Some(0), Some(2))]);
        assert!(f.opens().iter().all(|s| f.open(*s)));
    }

    #[test]
    fn three_lines_break_distribution() {
        let [a, b, c] = [[1.0, 0.0], [1.0, 1.0], [0.0, 2.0]].map(Subspace::line);
        assert!(a.meet(b.join(c)).same(a));
        assert_eq!(a.meet(b).join(a.meet(c)), Subspace::Origin);
        // 2 本が重なると、成り立つ
        assert!(a.meet(b.join(b)).same(a.meet(b).join(a.meet(b))));
        assert!(a.meet(a.join(c)).same(a.meet(a).join(a.meet(c))));
        // 向きが逆でも同じ直線、直交する空間の直交する空間は元
        assert!(Subspace::line([-2.0, -2.0]).same(b));
        assert!(Subspace::line([-3.0, 0.0]).same(a) && a.perp().same(c) && b.perp().perp().same(b));
        assert_eq!(Subspace::line([0.0, 0.0]), Subspace::Origin);
        assert_eq!(Subspace::span(&[[1.0, 2.0], [2.0, 4.0]]).dim(), 1);
        assert!(a.within(Subspace::Plane) && !a.within(b));
    }
}
