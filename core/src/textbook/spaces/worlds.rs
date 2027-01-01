//! 条件の組を満たす例（主張の反例）を、有限個の小片に分けた空間の中から探す。
//!
//! | 世界 | 小片 | 正確に分かること |
//! |---|---|---|
//! | 数直線 | 点 0・1・2 と、その間の有理数・無理数 | 閉包・内部・連結・コンパクト・可算 |
//! | 数直線（写像つき） | 点 −1・0・1 と、その間の区間 | $x^2$ などの像と逆像 |
//! | 平面 | $0,1,2$ の線で切った格子の頂点・辺・面 | 正方形の周・接する 2 つの正方形など |
//! | 正弦曲線 | $(x,\sin\frac1x)$ と線分 $\{0\}\times[-1,1]$ | 連結で、弧状連結でない |
//! | 有限の位相空間 | 点（3 個まで） | ハウスドルフでない空間 |
//!
//! 集合は小片の合併なので、どの判定も有限個の比べで決まる（近似はしない）。読めない性質が 1 つでもあれば、例と言わない。
//! 空集合は使わない（空集合だけが反例の文は、書き手の言いたいことと違う）

use super::{Atom, Case, Page, Place, Room, M, P, S};

/// 1 つの空間
struct World {
    name: &'static str,
    all: u64,
    /// 小片ごとの閉包
    closure: Vec<u64>,
    /// 有界な小片・1 点の小片・非可算の小片
    bounded: u64,
    point: u64,
    thick: u64,
    /// 同じ区間の有理数と無理数（片方だけでは連結でない）
    mate: Vec<Option<usize>>,
    /// 閉包で触れるが、道ではつながらない 2 つの小片
    broken: Option<(usize, usize)>,
    /// 距離のある空間か（有限の位相空間は違う）
    metric: bool,
    sets: Vec<(u64, String)>,
}

/// 小片を小片の合併に写す写像
struct Mapping {
    to: Vec<u64>,
    /// 1 対 1 でない小片
    flat: u64,
    continuous: bool,
    text: String,
}

fn cells(m: u64) -> impl Iterator<Item = usize> {
    (0..64).filter(move |k| m >> k & 1 == 1)
}

impl World {
    fn close(&self, m: u64) -> u64 {
        cells(m).fold(0, |o, k| o | self.closure[k])
    }

    fn linked(&self, m: u64, path: bool) -> bool {
        if m == 0 {
            return true;
        }
        if cells(m).any(|k| self.mate[k].is_some_and(|j| m >> j & 1 == 0)) {
            return false;
        }
        let mut seen = 1u64 << m.trailing_zeros();
        loop {
            let next = cells(m & !seen).filter(|k| {
                cells(seen).any(|j| {
                    let cut = path && self.broken.is_some_and(|b| b == (*k, j) || b == (j, *k));
                    !cut && (self.closure[*k] >> j & 1 == 1 || self.closure[j] >> k & 1 == 1)
                })
            }).fold(seen, |o, k| o | 1 << k);
            if next == seen {
                return seen == m;
            }
            seen = next;
        }
    }

    /// 全体の空間 `whole` の中の集合 `m` の性質
    fn has(&self, p: P, m: u64, whole: u64) -> Option<bool> {
        Some(match p {
            P::Connected => self.linked(m, false),
            P::Path => self.linked(m, true),
            P::Compact => !self.metric || self.close(m) == m && m & !self.bounded == 0,
            P::Hausdorff => self.metric || cells(m).all(|k| self.closure[k] & m == 1 << k),
            P::Open => self.close(whole & !m) & m == 0,
            P::Closed => self.close(m) & whole == m,
            P::Bounded => self.metric.then_some(m & !self.bounded == 0)?,
            P::Countable => m & self.thick == 0,
            P::Finite => m & !self.point == 0,
        })
    }
}

/// 式の値
enum V {
    /// 小片の集まりと、終域（1）か
    Set(u64, usize),
    Pair(Box<V>, Box<V>),
    Power(Box<V>),
}

impl V {
    fn empty(&self) -> bool {
        match self {
            V::Set(m, _) => *m == 0,
            V::Pair(a, b) => a.empty() || b.empty(),
            V::Power(_) => false,
        }
    }
}

/// 文字に集合を入れた場面
struct Stage<'a> {
    worlds: [&'a World; 2],
    map: Option<&'a Mapping>,
    sides: &'a [Option<bool>],
    sets: Vec<Option<u64>>,
    rooms: [Option<usize>; 2],
}

impl Stage<'_> {
    fn whole(&self, high: usize) -> Option<u64> {
        match self.rooms[high] {
            Some(k) => self.sets[k],
            None => Some(self.worlds[high].all),
        }
    }

    fn of(&self, s: &S, high: usize) -> Option<V> {
        let set = |s: &S, high: usize| match self.of(s, high)? {
            V::Set(m, h) => Some((m, h)),
            _ => None,
        };
        let two = |a: &S, b: &S, f: &dyn Fn(u64, u64) -> u64| {
            let ((a, h), (b, g)) = (set(a, high)?, set(b, high)?);
            (h == g).then(|| V::Set(f(a, b), h))
        };
        Some(match s {
            S::Letter(k) => V::Set(self.sets[*k]?, self.sides[*k].map_or(high, usize::from)),
            S::Empty => V::Set(0, high),
            S::Real(_) => V::Set(self.worlds[high].all, high),
            S::Interval(ends) => {
                let name = ["(0, 1)", "[0, 1)", "(0, 1]", "[0, 1]"][usize::from(*ends)];
                V::Set(self.worlds[high].sets.iter().find(|s| s.1 == name)?.0, high)
            }
            S::Not(a) => {
                let (a, h) = set(a, high)?;
                V::Set(self.whole(h)? & !a, h)
            }
            S::Meet(a, b) => two(a, b, &|a, b| a & b)?,
            S::Join(a, b) => two(a, b, &|a, b| a | b)?,
            S::Minus(a, b) => two(a, b, &|a, b| a & !b)?,
            S::Closure(a) | S::Inner(a) | S::Edge(a) => {
                let (a, h) = set(a, high)?;
                let (w, whole) = (self.worlds[h], self.whole(h)?);
                let (close, inner) = (w.close(a) & whole, a & !w.close(whole & !a));
                V::Set(match s {
                    S::Closure(_) => close,
                    S::Inner(_) => inner,
                    _ => close & !inner,
                }, h)
            }
            S::Image(a) => {
                let (a, _) = set(a, 0)?;
                let f = self.map?;
                V::Set(cells(a).fold(0, |o, k| o | f.to[k]), 1)
            }
            S::Pre(a) => {
                let (a, _) = set(a, 1)?;
                let (f, mut out) = (self.map?, 0);
                for k in cells(self.whole(0)?) {
                    if f.to[k] & !a == 0 {
                        out |= 1 << k;
                    } else if f.to[k] & a != 0 {
                        return None;
                    }
                }
                V::Set(out, 0)
            }
            S::Times(a, b) => V::Pair(Box::new(self.of(a, high)?), Box::new(self.of(b, high)?)),
            S::Power(a) => V::Power(Box::new(self.of(a, high)?)),
        })
    }

    fn has(&self, p: P, v: &V) -> Option<bool> {
        match v {
            V::Set(m, h) => self.worlds[*h].has(p, *m, self.whole(*h)?),
            V::Pair(..) if v.empty() => Some(true),
            V::Pair(a, b) => Some(self.has(p, a)? && self.has(p, b)?),
            V::Power(a) => matches!(p, P::Countable | P::Finite).then(|| self.has(P::Finite, a))?,
        }
    }

    fn within(&self, a: &V, b: &V) -> Option<bool> {
        match (a, b) {
            (V::Set(a, h), V::Set(b, g)) => (h == g).then_some(a & !b == 0),
            (V::Pair(a, b), V::Pair(c, d)) => {
                (!a.empty() && !b.empty()).then_some(())?;
                Some(self.within(a, c)? && self.within(b, d)?)
            }
            _ => None,
        }
    }

    fn holds(&self, a: &Atom) -> Option<bool> {
        match a {
            Atom::Has(p, s) => self.has(*p, &self.of(s, 0)?),
            Atom::Within(x, y) => self.within(&self.of(x, 0)?, &self.of(y, 0)?),
            Atom::Empty(s) => Some(self.of(s, 0)?.empty()),
            Atom::Map(m) => {
                let (f, x) = (self.map?, self.whole(0)?);
                match m {
                    M::Continuous => (f.continuous || x == self.worlds[0].all).then_some(f.continuous),
                    M::Injective => {
                        let mut seen = 0;
                        Some(x & f.flat == 0 && cells(x).all(|k| {
                            let new = seen & f.to[k] == 0;
                            seen |= f.to[k];
                            new
                        }))
                    }
                    M::Surjective => Some(cells(x).fold(0, |o, k| o | f.to[k]) == self.whole(1)?),
                }
            }
            Atom::Point(..) => None,
        }
    }
}

/// 探し方: 文字の順に集合を入れ、文字のそろった条件から確かめる
struct Search<'a> {
    case: &'a [(Atom, bool)],
    /// 条件ごとの、そろう文字の数
    ready: Vec<usize>,
    /// 点の条件（名前ごとの集合）
    points: Vec<Vec<&'a S>>,
    order: Vec<usize>,
    /// 調べる場面の残り
    left: usize,
}

impl Search<'_> {
    fn run(&mut self, stage: &mut Stage, at: usize) -> bool {
        if self.left == 0 {
            return false;
        }
        self.left -= 1;
        if self.case.iter().zip(&self.ready).any(|((a, yes), n)| *n == at && !matches!(a, Atom::Point(..)) && stage.holds(a) != Some(*yes)) {
            return false;
        }
        if at == self.order.len() {
            return self.points.iter().all(|sets| {
                sets.iter().try_fold(u64::MAX, |m, s| if let Some(V::Set(x, _)) = stage.of(s, 0) { Some(m & x) } else { None }).is_some_and(|m| m != 0)
            });
        }
        let k = self.order[at];
        let high = stage.sides[k].map_or(0, usize::from);
        let world = stage.worlds[high];
        let room = stage.rooms[high];
        // 全体の空間そのものの文字は、世界の全部から
        let own = room == Some(k);
        let whole = if own { world.all } else { stage.whole(high).unwrap_or(world.all) };
        let first = own.then_some(world.all);
        for m in first.into_iter().chain(world.sets.iter().map(|s| s.0).filter(|m| Some(*m) != first)) {
            if m & !whole != 0 || own && !world.metric && m != world.all {
                continue;
            }
            // f(X) ⊂ Y
            if let (true, 1, Some(f), Some(x)) = (own, high, stage.map, stage.whole(0)) {
                if cells(x).any(|k| f.to[k] & !m != 0) {
                    continue;
                }
            }
            stage.sets[k] = Some(m);
            if self.run(stage, at + 1) {
                return true;
            }
        }
        stage.sets[k] = None;
        false
    }
}

/// 組のどれかを満たす例の文
fn find(page: &Page, place: &Place, cases: &[Case], worlds: [&World; 2], map: Option<&Mapping>) -> Option<String> {
    let rooms = place.rooms.map(|r| if let Room::Letter(k) = r { Some(k) } else { None });
    for case in cases {
        if case.iter().any(|(a, yes)| matches!(a, Atom::Point(..)) && !yes) {
            continue;
        }
        let mut order: Vec<usize> = rooms.iter().flatten().copied().collect();
        for k in case.iter().flat_map(|(a, _)| a.letters()) {
            if !order.contains(&k) {
                order.push(k);
            }
        }
        // 写像・全体の空間に触れる文は、空間が決まってから
        let base = rooms.iter().flatten().count();
        let ready = case.iter().map(|(a, _)| a.letters().iter().filter_map(|k| order.iter().position(|o| o == k)).map(|p| p + 1).max().unwrap_or(0).max(base)).collect();
        let mut points: Vec<(&String, Vec<&S>)> = Vec::new();
        for (a, _) in case {
            if let Atom::Point(x, s) = a {
                match points.iter_mut().find(|p| p.0 == x) {
                    Some(p) => p.1.push(s),
                    None => points.push((x, vec![s])),
                }
            }
        }
        let mut stage = Stage { worlds, map, sides: &place.sides, sets: vec![None; page.letters.len()], rooms };
        let mut search = Search { case, ready, points: points.into_iter().map(|p| p.1).collect(), order, left: 60_000 };
        if search.run(&mut stage, 0) {
            let mut out: Vec<String> = Vec::new();
            for k in &search.order {
                let w = worlds[place.sides[*k].map_or(0, usize::from)];
                let m = stage.sets[*k].unwrap_or(0);
                let text = if m == w.all { w.name.to_string() } else { w.sets.iter().find(|s| s.0 == m).map_or(String::new(), |s| s.1.clone()) };
                out.push(format!("{} = {text}", shown(&page.letters[*k])));
            }
            if let (Some(f), Some((n, _))) = (map, &page.map) {
                let text = f.text.replace("f(", &format!("{n}("));
                out.push(if rooms[0].is_none() { format!("{text}（{} から {} へ）", worlds[0].name, worlds[1].name) } else { text });
            } else if rooms[0].is_none() && !worlds[0].metric {
                out.insert(0, format!("空間 {}", worlds[0].name));
            }
            return Some(out.join("、"));
        }
    }
    None
}

/// 名前を、番号つきの字で
pub(super) fn shown(n: &str) -> String {
    let Some((a, k)) = n.split_once('_') else { return n.to_string() };
    format!("{a}{}", k.chars().filter_map(|c| char::from_u32(0x2080 + c.to_digit(10)?)).collect::<String>())
}

// ---------------------------------------------------------------------------
// 数直線と平面
// ---------------------------------------------------------------------------

/// 数直線。小片は、区間 j の有理数 3j・無理数 3j+1 と、点 j（3j+2）。点は 0・1・2
fn line() -> World {
    let n = 11;
    let pair = |j: usize| 0b11u64 << (3 * j);
    let closure = (0..n).map(|k| {
        let j = k / 3;
        match k % 3 {
            2 => 1 << k,
            _ => pair(j) | if j > 0 { 1 << (3 * j - 1) } else { 0 } | if j < 3 { 1 << (3 * j + 2) } else { 0 },
        }
    }).collect();
    let p = |j: usize| 1u64 << (3 * j + 2);
    let all = (1 << n) - 1;
    let rational = (0..4).fold(p(0) | p(1) | p(2), |o, j| o | 1 << (3 * j));
    let sets = [
        (pair(1) | p(0) | p(1), "[0, 1]"),
        (pair(1), "(0, 1)"),
        (p(0) | p(1), "{0, 1}"),
        (pair(1) | p(0), "[0, 1)"),
        (pair(1) | p(1), "(0, 1]"),
        (p(0), "{0}"),
        (p(1), "{1}"),
        (pair(2) | p(1) | p(2), "[1, 2]"),
        (pair(2), "(1, 2)"),
        (pair(2) | p(2), "(1, 2]"),
        (pair(1) | pair(2) | p(0) | p(1) | p(2), "[0, 2]"),
        (pair(1) | pair(2) | p(1), "(0, 2)"),
        (pair(1) | pair(2) | p(0) | p(2), "[0, 1) ∪ (1, 2]"),
        (pair(1) | p(0) | p(1) | p(2), "[0, 1] ∪ {2}"),
        (pair(0) | p(0), "(−∞, 0]"),
        (pair(0), "(−∞, 0)"),
        (pair(1) | pair(2) | pair(3) | p(0) | p(1) | p(2), "[0, ∞)"),
        (pair(1) | pair(2) | pair(3) | p(1) | p(2), "(0, ∞)"),
        (pair(0) | p(0) | pair(2) | pair(3) | p(2), "(−∞, 0] ∪ (1, ∞)"),
        (all & !p(0), "ℝ∖{0}"),
        (rational, "ℚ"),
        (all & !rational, "ℝ∖ℚ"),
        (rational & (pair(1) | p(0) | p(1)), "ℚ ∩ [0, 1]"),
        (all, "ℝ"),
    ];
    World {
        name: "ℝ",
        all,
        closure,
        bounded: pair(1) | pair(2) | p(0) | p(1) | p(2),
        point: p(0) | p(1) | p(2),
        thick: all & !rational,
        mate: (0..n).map(|k| [Some(k + 1), k.checked_sub(1), None][k % 3]).collect(),
        broken: None,
        metric: true,
        sets: sets.iter().map(|(m, t)| (*m, t.to_string())).collect(),
    }
}

fn line_maps() -> Vec<Mapping> {
    let n = 11;
    let p = |j: usize| 1u64 << (3 * j + 2);
    let id: Vec<u64> = (0..n).map(|k| 1 << k).collect();
    // x ≤ 0 は x、0 ≤ x ≤ 1 は 0、x ≥ 1 は x − 1
    let slide = (0..n).map(|k| match k {
        0..=2 => 1 << k,
        3..=5 => p(0),
        6..=8 => 1 << (k - 3),
        9 => 1 << 6 | p(2) | 1 << 9,
        _ => 1 << 7 | 1 << 10,
    }).collect();
    vec![
        Mapping { to: vec![p(0); n], flat: !(p(0) | p(1) | p(2)), continuous: true, text: "f(x) = 0".into() },
        Mapping { to: id, flat: 0, continuous: true, text: "f(x) = x".into() },
        Mapping { to: slide, flat: 0b11 << 3, continuous: true, text: "f(x) = x（x ≤ 0）・0（0 ≤ x ≤ 1）・x − 1（x ≥ 1）".into() },
    ]
}

/// 点 −1・0・1 で切った数直線（小片は左から、偶数番が区間）と、その上の写像
fn bent() -> (World, Vec<Mapping>) {
    let n = 7;
    let closure = (0..n).map(|k| if k % 2 == 1 { 1 << k } else { 1 << k | if k > 0 { 1 << (k - 1) } else { 0 } | if k < n - 1 { 1 << (k + 1) } else { 0 } }).collect();
    let bits = |v: &[usize]| v.iter().fold(0u64, |o, k| o | 1 << k);
    let sets = [
        (bits(&[3, 4, 5]), "[0, 1]"),
        (bits(&[4]), "(0, 1)"),
        (bits(&[4, 5]), "(0, 1]"),
        (bits(&[3, 4]), "[0, 1)"),
        (bits(&[5]), "{1}"),
        (bits(&[3]), "{0}"),
        (bits(&[1, 2, 3, 4, 5]), "[−1, 1]"),
        (bits(&[2, 3, 4]), "(−1, 1)"),
        (bits(&[1, 5]), "{−1, 1}"),
        (bits(&[3, 4, 5, 6]), "[0, ∞)"),
        (bits(&[5, 6]), "[1, ∞)"),
        (bits(&[6]), "(1, ∞)"),
        (bits(&[0, 1, 5, 6]), "(−∞, −1] ∪ [1, ∞)"),
        (bits(&[1, 2, 4, 5]), "[−1, 0) ∪ (0, 1]"),
        (bits(&[0, 1, 2, 3, 4, 5, 6]), "ℝ"),
    ];
    let world = World {
        name: "ℝ",
        all: (1 << n) - 1,
        closure,
        bounded: bits(&[1, 2, 3, 4, 5]),
        point: bits(&[1, 3, 5]),
        thick: bits(&[0, 2, 4, 6]),
        mate: vec![None; n],
        broken: None,
        metric: true,
        sets: sets.iter().map(|(m, t)| (*m, t.to_string())).collect(),
    };
    let map = |to: [usize; 7], flat: &[usize], continuous: bool, text: &str| Mapping { to: to.iter().map(|k| 1 << k).collect(), flat: bits(flat), continuous, text: text.into() };
    let maps = vec![
        map([6, 5, 4, 3, 4, 5, 6], &[], true, "f(x) = x²"),
        map([1, 1, 2, 3, 4, 5, 5], &[0, 6], true, "f(x) = max(−1, min(1, x))"),
        map([2, 1, 0, 3, 6, 5, 4], &[], false, "f(x) = 1/x（x ≠ 0）, f(0) = 0"),
    ];
    (world, maps)
}

/// 平面を、直線 x, y = 0, 1, 2 で切った格子。座標ごとの小片は、左から 0〜6 で、奇数番が点
fn plane() -> World {
    let near = |i: usize| -> Vec<usize> { if i % 2 == 1 { vec![i] } else { (i.saturating_sub(1)..=(i + 1).min(6)).collect() } };
    let at = |f: &dyn Fn(usize, usize) -> bool| (0..49).filter(|k| f(k / 7, k % 7)).fold(0u64, |o, k| o | 1 << k);
    let closure = (0..49).map(|k| near(k / 7).iter().flat_map(|i| near(k % 7).into_iter().map(move |j| 7 * i + j)).fold(0, |o, k| o | 1 << k)).collect();
    let ring = |i: usize, j: usize| (1..6).contains(&i) && (1..6).contains(&j) && (i == 1 || i == 5 || j == 1 || j == 5);
    let sets: Vec<(u64, String)> = [
        (at(&ring), "正方形 [0, 2]² の周"),
        (at(&|i, j| j == 3 && (1..6).contains(&i)), "線分 [0, 2] × {1}"),
        (at(&|_, j| j == 3), "直線 y = 1"),
        (at(&|i, _| i == 3), "直線 x = 1"),
        (at(&|i, j| (1..6).contains(&i) && (1..6).contains(&j)), "[0, 2]²"),
        (at(&|i, j| (2..5).contains(&i) && (2..5).contains(&j)), "(0, 2)²"),
        (at(&|i, j| (1..4).contains(&i) && (1..4).contains(&j) || (3..6).contains(&i) && (3..6).contains(&j)), "[0, 1]² ∪ [1, 2]²（1 つの頂点で接する 2 つの正方形）"),
        (at(&|i, j| ring(i, j) && j >= 3), "正方形 [0, 2]² の周の y ≥ 1 の部分"),
        (at(&|i, j| ring(i, j) && j <= 3), "正方形 [0, 2]² の周の y ≤ 1 の部分"),
        (at(&|i, j| i == 3 && j == 3), "{(1, 1)}"),
        (at(&|i, j| !(i == 3 && j == 3)), "ℝ²∖{(1, 1)}"),
        (at(&|_, j| j != 3), "直線 y = 1 の補集合"),
        (at(&|_, _| true), "ℝ²"),
    ]
    .into_iter()
    .map(|(m, t)| (m, t.to_string()))
    .collect();
    World {
        name: "ℝ²",
        all: (1 << 49) - 1,
        closure,
        bounded: at(&|i, j| (1..6).contains(&i) && (1..6).contains(&j)),
        point: at(&|i, j| i % 2 == 1 && j % 2 == 1),
        thick: at(&|i, j| i % 2 == 0 || j % 2 == 0),
        mate: vec![None; 49],
        broken: None,
        metric: true,
        sets,
    }
}

/// 位相幾何学者の正弦曲線: 曲線・線分・平面の残り
fn sine() -> World {
    World {
        name: "ℝ²",
        all: 0b111,
        closure: vec![0b011, 0b010, 0b111],
        bounded: 0b011,
        point: 0,
        thick: 0b111,
        mate: vec![None; 3],
        broken: Some((0, 1)),
        metric: true,
        sets: vec![
            (0b011, "{(x, sin(1/x)) | 0 < x ≤ 1} ∪ {0} × [−1, 1]（位相幾何学者の正弦曲線）".into()),
            (0b001, "{(x, sin(1/x)) | 0 < x ≤ 1}".into()),
            (0b010, "{0} × [−1, 1]".into()),
            (0b111, "ℝ²".into()),
        ],
    }
}

/// 数直線と平面の例
pub(super) fn metric(page: &Page, place: &Place, cases: &[Case]) -> Option<String> {
    let mapped = cases.iter().flatten().any(|(a, _)| a.maps());
    let dimension = if let Room::Real(n) = place.rooms[0] { Some(n) } else { None };
    if dimension.is_none_or(|n| n < 2) && !matches!(place.rooms[1], Room::Real(2..)) {
        let w = line();
        if !mapped {
            if let Some(e) = find(page, place, cases, [&w, &w], None) {
                return Some(e);
            }
        } else {
            let (b, maps) = bent();
            let found = maps.iter().take(1).find_map(|f| find(page, place, cases, [&b, &b], Some(f)));
            let found = found.or_else(|| line_maps().iter().find_map(|f| find(page, place, cases, [&w, &w], Some(f))));
            if let Some(e) = found.or_else(|| maps.iter().skip(1).find_map(|f| find(page, place, cases, [&b, &b], Some(f)))) {
                return Some(e);
            }
        }
    }
    if mapped || dimension.is_some_and(|n| n == 1 || n > 2) || place.rooms[1] != Room::Any {
        return None;
    }
    [plane(), sine()].iter().find_map(|w| find(page, place, cases, [w, w], None))
}

// ---------------------------------------------------------------------------
// 有限の位相空間
// ---------------------------------------------------------------------------

/// n 点の位相の全部（点ごとの閉包。前順序）
fn finite_worlds(n: usize) -> Vec<World> {
    let pairs: Vec<(usize, usize)> = (0..n).flat_map(|a| (0..n).filter(move |b| *b != a).map(move |b| (a, b))).collect();
    let list = |s: u64| if s == 0 { "∅".to_string() } else { format!("{{{}}}", cells(s).map(|k| (k + 1).to_string()).collect::<Vec<_>>().join(", ")) };
    (0..1u32 << pairs.len())
        .map(|m| (0..n).map(|a| pairs.iter().enumerate().filter(|(k, p)| p.0 == a && m >> k & 1 == 1).fold(1u64 << a, |s, (_, p)| s | 1 << p.1)).collect::<Vec<u64>>())
        .filter(|v| (0..n).all(|a| cells(v[a]).all(|b| v[b] & !v[a] == 0)))
        .map(|closure| {
            let all = (1u64 << n) - 1;
            World {
                name: "",
                all,
                bounded: 0,
                point: all,
                thick: 0,
                mate: vec![None; n],
                broken: None,
                metric: false,
                sets: (1..=all).map(|s| (s, list(s))).collect(),
                closure,
            }
        })
        .collect()
}

/// 有限の位相空間の例
pub(super) fn finite(page: &Page, place: &Place, cases: &[Case]) -> Option<String> {
    if place.rooms.iter().any(|r| matches!(r, Room::Real(_))) {
        return None;
    }
    let mapped = cases.iter().flatten().any(|(a, _)| a.maps());
    let told = |text: String, w: &World| {
        let opens: Vec<String> = std::iter::once("∅".to_string()).chain(w.sets.iter().filter(|s| w.close(w.all & !s.0) & s.0 == 0).map(|s| s.1.clone())).collect();
        format!("{{{}}}（開集合は {}）{text}", cells(w.all).map(|k| (k + 1).to_string()).collect::<Vec<_>>().join(", "), opens.join(", "))
    };
    // 空間の名前の所に、点と開集合を書く
    let filled = |text: String, low: &World, high: &World| {
        let (a, b) = (told(String::new(), low), told(String::new(), high));
        let room = |k: usize| if let Room::Letter(l) = place.rooms[k] { Some(format!("{} = ", shown(&page.letters[l]))) } else { None };
        let mut out = text;
        for (k, full) in [(0, &a), (1, &b)] {
            if let Some(head) = room(k) {
                out = out.split('、').map(|part| if part == head { format!("{part}{full}") } else { part.to_string() }).collect::<Vec<_>>().join("、");
            }
        }
        if room(0).is_none() {
            out = out.replacen("空間 ", &format!("空間 {a}"), 1).replacen("（ から  へ）", &format!("（{a} から {b} へ）"), 1);
        }
        out
    };
    if !mapped {
        return (1..=3).flat_map(finite_worlds).find_map(|w| find(page, place, cases, [&w, &w], None).map(|t| filled(t, &w, &w)));
    }
    for (n, m) in [(1, 1), (1, 2), (2, 1), (2, 2), (3, 2)] {
        let (lows, highs) = (finite_worlds(n), finite_worlds(m));
        for (low, high) in lows.iter().flat_map(|a| highs.iter().map(move |b| (a, b))) {
            for code in 0..m.pow(n as u32) {
                let to: Vec<usize> = (0..n).map(|k| code / m.pow(k as u32) % m).collect();
                let continuous = (0..n).all(|a| cells(low.closure[a]).all(|b| high.closure[to[a]] >> to[b] & 1 == 1));
                let text = to.iter().enumerate().map(|(a, b)| format!("f({}) = {}", a + 1, b + 1)).collect::<Vec<_>>().join("、");
                let f = Mapping { to: to.iter().map(|b| 1 << b).collect(), flat: 0, continuous, text };
                if let Some(t) = find(page, place, cases, [low, high], Some(&f)) {
                    return Some(filled(t, low, high));
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 小片に分けた世界が、位相の決まりを満たす（写し間違いがあれば、偽の反例が出る）
    #[test]
    fn worlds_obey_the_theorems() {
        let (bent, mut maps) = bent();
        maps.retain(|f| f.continuous);
        for (w, maps) in [(line(), line_maps()), (bent, maps), (plane(), vec![]), (sine(), vec![])] {
            for (m, t) in &w.sets {
                assert_eq!(w.close(w.close(*m)), w.close(*m), "{t}");
                if w.linked(*m, true) {
                    assert!(w.linked(*m, false), "{t}");
                }
                if w.linked(*m, false) {
                    assert!(w.linked(w.close(*m), false), "{t} の閉包");
                }
                for f in &maps {
                    let image = cells(*m).fold(0, |o, k| o | f.to[k]);
                    for p in [P::Connected, P::Path, P::Compact, P::Countable, P::Finite] {
                        assert!(w.has(p, *m, w.all) != Some(true) || w.has(p, image, w.all) == Some(true), "{} の {t} の像: {p:?}", f.text);
                    }
                    // f(Ā) ⊂ 像の閉包
                    let wide = cells(w.close(*m)).fold(0, |o, k| o | f.to[k]);
                    assert_eq!(wide & !w.close(image), 0, "{} の {t}", f.text);
                }
            }
        }
    }
}
