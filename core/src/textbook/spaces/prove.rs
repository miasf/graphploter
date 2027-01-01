//! 条件の組が矛盾することを、定理を繰り返し使って示す。
//!
//! 出てくる集合の式の全部について、分かったこと（性質・包含・空でない）を、増えなくなるまで足す。否定の条件と食い違えば矛盾。
//! 使える定理はどれも一般の位相空間で正しいものだけで、ハウスドルフ空間・$\mathbb R^n$ でだけ正しいものは、そう分かっているときだけ使う

use super::{Atom, Case, Page, Place, Room, M, P, S};
use std::collections::HashMap;

/// 書いていないが、足してみる条件
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Extra {
    None,
    Hausdorff,
    Real,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Fact {
    Has(P, usize),
    Within(usize, usize),
    Full(usize),
    Empty(usize),
    Map(M),
}

use Fact::{Empty, Full, Has, Within};

const ALL: [P; 9] = [P::Connected, P::Path, P::Compact, P::Hausdorff, P::Open, P::Closed, P::Bounded, P::Countable, P::Finite];

struct Book {
    terms: Vec<S>,
    /// 分かったことと、その理由（定理の文と、使ったこと）
    known: HashMap<Fact, (&'static str, Vec<Fact>)>,
    within: Vec<Vec<bool>>,
    /// 空間ごと: 始域と終域（1 つしか無ければ始域）
    rooms: [Option<usize>; 2],
    /// 式が、どちらの空間の集合か（積・冪集合は None）
    sides: Vec<Option<usize>>,
    hausdorff: [bool; 2],
    /// 空間ごと: $\mathbb R^n$ の中か・次元 1 か
    real: [bool; 2],
    one: [bool; 2],
    /// 写像が $\mathbb R^n\to\mathbb R^m$ と宣言してあるか
    declared: bool,
}

/// 組の全部が矛盾するなら、使った定理の文
pub(super) fn all(page: &Page, place: &Place, cases: &[Case], extra: Extra) -> Option<Vec<&'static str>> {
    let mut used: Vec<&'static str> = Vec::new();
    for c in cases {
        for t in refuted(page, place, c, extra)? {
            if !used.contains(&t) {
                used.push(t);
            }
        }
    }
    Some(used)
}

impl Book {
    fn term(&mut self, s: &S) -> usize {
        if let Some(k) = self.terms.iter().position(|t| t == s) {
            return k;
        }
        s.parts().iter().for_each(|p| {
            self.term(p);
        });
        self.terms.push(s.clone());
        self.terms.len() - 1
    }

    fn at(&self, s: &S) -> usize {
        self.terms.iter().position(|t| t == s).unwrap_or(usize::MAX)
    }

    fn is(&self, f: Fact) -> bool {
        self.known.contains_key(&f)
    }

    fn sub(&self, a: usize, b: usize) -> bool {
        self.within[a][b]
    }

    /// 前提がそろっていれば `new` を足す。足したら真
    fn rule(&mut self, why: &'static str, from: &[Fact], new: Fact) -> bool {
        if self.is(new) || !from.iter().all(|f| self.is(*f)) {
            return false;
        }
        if let Within(a, b) = new {
            self.within[a][b] = true;
        }
        self.known.insert(new, (why, from.to_vec()));
        true
    }

    /// そのことに使った定理の文
    fn told(&self, f: Fact, seen: &mut Vec<Fact>, out: &mut Vec<&'static str>) {
        if seen.contains(&f) {
            return;
        }
        seen.push(f);
        let Some((why, from)) = self.known.get(&f) else { return };
        from.iter().for_each(|g| self.told(*g, seen, out));
        if !why.is_empty() && !out.contains(why) {
            out.push(why);
        }
    }
}

fn refuted(page: &Page, place: &Place, case: &Case, extra: Extra) -> Option<Vec<&'static str>> {
    let mut b = Book { terms: Vec::new(), known: HashMap::new(), within: Vec::new(), rooms: [None, None], sides: Vec::new(), hausdorff: [false; 2], real: [false; 2], one: [false; 2], declared: place.rooms.iter().all(|r| matches!(r, Room::Real(_))) };
    for (a, _) in case {
        for s in a.sets() {
            b.term(s);
        }
    }
    // 合併の共通部分（連結の条件に使う）
    for s in b.terms.clone() {
        if let S::Join(x, y) = &s {
            b.term(&S::Meet(x.clone(), y.clone()));
        }
    }
    for (k, r) in place.rooms.iter().enumerate() {
        b.rooms[k] = match r {
            Room::Letter(l) => Some(b.term(&S::Letter(*l))),
            Room::Real(n) => Some(b.term(&S::Real(*n))),
            Room::Any => None,
        };
    }
    // 写像 f:X→Y があれば、f(X)
    let mapped = case.iter().any(|(a, _)| a.maps());
    if let (true, Some(x)) = (mapped, b.rooms[0]) {
        let x = b.terms[x].clone();
        b.term(&S::Image(Box::new(x)));
    }
    // 同じ点の入る 2 つの集合の共通部分
    let points: Vec<(&String, &S)> = case.iter().filter_map(|(a, yes)| if let (Atom::Point(x, s), true) = (a, yes) { Some((x, s)) } else { None }).collect();
    if case.iter().any(|(a, yes)| matches!(a, Atom::Point(..)) && !yes) {
        return None;
    }
    let n = b.terms.len();
    if n > 40 {
        return None;
    }
    b.within = vec![vec![false; n]; n];
    let mut sides = place.sides.clone();
    b.sides = b.terms.iter().map(|t| {
        if matches!(t, S::Times(..) | S::Power(_)) {
            return None;
        }
        let high = super::side(t, None, &mut sides).flatten();
        match high {
            Some(h) => Some(usize::from(h)),
            // 写像の無い文は、全部が 1 つの空間の中。ハウスドルフと書いた空間どうしは別の空間かもしれない
            None => (!mapped && (page.map.is_none() || place.rooms[1] == Room::Any)).then_some(0),
        }
    }).collect();
    b.real = place.rooms.map(|r| matches!(r, Room::Real(_)) || extra == Extra::Real);
    b.one = place.rooms.map(|r| r == Room::Real(1));
    b.hausdorff = b.real.map(|r| r || extra == Extra::Hausdorff);
    // 条件
    let mut denied: Vec<Fact> = Vec::new();
    for (a, yes) in case {
        let f = match a {
            Atom::Has(p, s) => Has(*p, b.at(s)),
            Atom::Within(x, y) => Within(b.at(x), b.at(y)),
            Atom::Empty(s) if *yes => Empty(b.at(s)),
            Atom::Empty(s) => {
                b.rule("", &[], Full(b.at(s)));
                continue;
            }
            Atom::Map(m) => Fact::Map(*m),
            Atom::Point(_, s) => Full(b.at(s)),
        };
        if *yes {
            b.rule("", &[], f);
        } else {
            denied.push(f);
        }
    }
    for (k, (x, s)) in points.iter().enumerate() {
        for (_, t) in points[..k].iter().filter(|p| p.0 == *x) {
            for m in [S::Meet(Box::new((*s).clone()), Box::new((*t).clone())), S::Meet(Box::new((*t).clone()), Box::new((*s).clone()))] {
                let m = b.at(&m);
                if m < n {
                    b.rule("", &[], Full(m));
                }
            }
        }
    }
    while step(&mut b, &denied) {
        if let Some(out) = clash(&b, &denied) {
            return Some(out);
        }
    }
    clash(&b, &denied)
}

/// 食い違いがあれば、そこまでに使った定理
fn clash(b: &Book, denied: &[Fact]) -> Option<Vec<&'static str>> {
    let mut found: Vec<Fact> = denied.iter().copied().filter(|f| b.is(*f)).take(1).collect();
    if found.is_empty() {
        let k = (0..b.terms.len()).find(|k| b.is(Full(*k)) && b.is(Empty(*k)))?;
        found = vec![Full(k), Empty(k)];
    }
    let (mut seen, mut out) = (Vec::new(), Vec::new());
    found.iter().for_each(|f| b.told(*f, &mut seen, &mut out));
    Some(out)
}

/// 定理を 1 回ずつ使う。分かったことが増えたら真
fn step(b: &mut Book, denied: &[Fact]) -> bool {
    use P::{Bounded, Closed, Compact, Connected, Countable, Finite, Hausdorff, Open, Path};
    let n = b.terms.len();
    let terms = b.terms.clone();
    let mut more = false;
    let line = |b: &Book, k: usize| b.sides[k].is_some_and(|s| b.one[s]);
    let (cont, inj, onto) = (Fact::Map(M::Continuous), Fact::Map(M::Injective), Fact::Map(M::Surjective));
    macro_rules! add {
        ($why:expr, [$($f:expr),*], $new:expr) => { more |= b.rule($why, &[$($f),*], $new) };
    }
    // 包含
    for a in 0..n {
        add!("", [], Within(a, a));
        if let Some(r) = b.sides[a].and_then(|s| b.rooms[s]) {
            add!("", [], Within(a, r));
            add!("", [], Has(Open, r));
            add!("", [], Has(Closed, r));
        }
        for c in 0..n {
            if !b.sub(a, c) {
                continue;
            }
            for d in 0..n {
                if b.sub(c, d) && !b.sub(a, d) {
                    add!("", [Within(a, c), Within(c, d)], Within(a, d));
                }
            }
        }
    }
    for (k, t) in terms.iter().enumerate() {
        let at = |s: &S| b.terms.iter().position(|t| t == s).unwrap_or(usize::MAX);
        match t {
            S::Letter(_) => {}
            S::Empty => add!("", [], Empty(k)),
            S::Real(_) => {
                add!("", [], Full(k));
                add!("", [], Has(Hausdorff, k));
                add!("", [], Has(Path, k));
            }
            S::Interval(ends) => {
                add!("", [], Full(k));
                add!("", [], Has(Path, k));
                add!("", [], Has(Hausdorff, k));
                add!("", [], Has(Bounded, k));
                if *ends == 3 {
                    add!("有界閉区間 [a, b] はコンパクト", [], Has(Compact, k));
                }
            }
            S::Meet(x, y) => {
                let (x, y) = (at(x), at(y));
                add!("", [], Within(k, x));
                add!("", [], Within(k, y));
                for s in 0..n {
                    add!("", [Within(s, x), Within(s, y)], Within(s, k));
                }
                for p in [Open, Closed] {
                    add!("", [Has(p, x), Has(p, y)], Has(p, k));
                }
                for (x, y) in [(x, y), (y, x)] {
                    add!("コンパクト集合と閉集合の共通部分はコンパクト", [Has(Compact, x), Has(Closed, y)], Has(Compact, k));
                }
                if line(b, k) {
                    add!("ℝ の連結な集合は区間なので、2 つの共通部分も区間（か空集合）", [Has(Connected, x), Has(Connected, y)], Has(Connected, k));
                }
            }
            S::Join(x, y) => {
                let (x, y) = (at(x), at(y));
                add!("", [], Within(x, k));
                add!("", [], Within(y, k));
                for s in 0..n {
                    add!("", [Within(x, s), Within(y, s)], Within(k, s));
                    for (x, y) in [(x, y), (y, x)] {
                        // 空でない s が x の閉包と y に入れば、合併は 2 つに分けられない
                        add!("共通部分が空でない連結な集合の合併は連結", [Has(Connected, x), Has(Connected, y), Full(s), Within(s, x), Within(s, y)], Has(Connected, k));
                        add!("共通部分が空でない弧状連結な集合の合併は弧状連結", [Has(Path, x), Has(Path, y), Full(s), Within(s, x), Within(s, y)], Has(Path, k));
                    }
                }
                for c in 0..n {
                    if let S::Closure(z) = &terms[c] {
                        let z = b.at(z);
                        for (x, y) in [(x, y), (y, x)] {
                            for s in 0..n {
                                if z == x {
                                    add!("連結な集合 A と B は、A の閉包が B と交われば、合併も連結", [Has(Connected, x), Has(Connected, y), Full(s), Within(s, c), Within(s, y)], Has(Connected, k));
                                }
                            }
                        }
                    }
                }
                let meet = [S::Meet(Box::new(terms[x].clone()), Box::new(terms[y].clone())), S::Meet(Box::new(terms[y].clone()), Box::new(terms[x].clone()))].iter().map(|s| b.at(s)).find(|m| *m < n);
                if let Some(m) = meet {
                    for (x, y) in [(x, y), (y, x)] {
                        for p in [Open, Closed] {
                            add!("連結な集合は、交わらない空でない 2 つの開集合（閉集合）の合併にならない", [Has(Connected, k), Has(p, x), Has(p, y), Empty(m), Full(y)], Empty(x));
                        }
                    }
                }
                add!("コンパクト集合の有限個の合併はコンパクト", [Has(Compact, x), Has(Compact, y)], Has(Compact, k));
                add!("可算集合の合併は可算", [Has(Countable, x), Has(Countable, y)], Has(Countable, k));
                for p in [Open, Closed, Bounded, Finite] {
                    add!("", [Has(p, x), Has(p, y)], Has(p, k));
                }
                add!("", [Full(x)], Full(k));
                add!("", [Full(y)], Full(k));
            }
            S::Minus(x, y) => {
                let (x, y) = (at(x), at(y));
                add!("", [], Within(k, x));
                add!("", [Has(Open, x), Has(Closed, y)], Has(Open, k));
                add!("", [Has(Closed, x), Has(Open, y)], Has(Closed, k));
                add!("コンパクト集合から開集合を除いたものは、閉部分集合なのでコンパクト", [Has(Compact, x), Has(Open, y)], Has(Compact, k));
                add!("可算集合を足しても、可算集合は可算のまま", [Has(Countable, k), Has(Countable, y)], Has(Countable, x));
                add!("", [Has(Finite, k), Has(Finite, y)], Has(Finite, x));
                add!("", [Within(x, y)], Empty(k));
                add!("", [Empty(k)], Within(x, y));
            }
            S::Not(x) => {
                let x = at(x);
                add!("", [Has(Open, x)], Has(Closed, k));
                add!("", [Has(Closed, x)], Has(Open, k));
                add!("", [Has(Open, k)], Has(Closed, x));
                add!("", [Has(Closed, k)], Has(Open, x));
                if let Some(r) = b.sides[k].and_then(|s| b.rooms[s]) {
                    add!("", [Within(r, x)], Empty(k));
                    add!("", [Empty(k)], Within(r, x));
                }
            }
            S::Closure(x) => {
                let x = at(x);
                add!("", [], Within(x, k));
                add!("", [], Has(Closed, k));
                add!("", [Empty(x)], Empty(k));
                add!("", [Has(Bounded, x)], Has(Bounded, k));
                for s in 0..n {
                    add!("", [Within(x, s), Has(Closed, s)], Within(k, s));
                    add!("連結な集合とその閉包の間の集合は連結", [Has(Connected, x), Within(x, s), Within(s, k)], Has(Connected, s));
                }
            }
            S::Inner(x) => {
                let x = at(x);
                add!("", [], Within(k, x));
                add!("", [], Has(Open, k));
                for s in 0..n {
                    add!("", [Within(s, x), Has(Open, s)], Within(s, k));
                }
                if line(b, k) {
                    add!("ℝ の連結な集合は区間なので、内部も区間（か空集合）", [Has(Connected, x)], Has(Connected, k));
                }
            }
            S::Edge(x) => {
                let c = at(&S::Closure(x.clone()));
                let x = at(x);
                add!("", [], Has(Closed, k));
                add!("", [Has(Closed, x)], Within(k, x));
                add!("", [Within(k, x)], Has(Closed, x));
                if c < n {
                    add!("", [], Within(k, c));
                }
                if b.sides[k].is_some() {
                    add!("", [Has(Open, x), Has(Closed, x)], Empty(k));
                    add!("", [Empty(k)], Has(Open, x));
                    add!("", [Empty(k)], Has(Closed, x));
                    add!("", [Has(Bounded, x)], Has(Bounded, k));
                }
            }
            S::Image(x) => {
                let x = at(x);
                add!("コンパクト集合の連続像はコンパクト", [cont, Has(Compact, x)], Has(Compact, k));
                if b.declared {
                    add!("ℝⁿ の有界集合の閉包はコンパクトなので、ℝⁿ 全体で連続な写像の像も有界", [cont, Has(Bounded, x)], Has(Bounded, k));
                }
                add!("連結な集合の連続像は連結", [cont, Has(Connected, x)], Has(Connected, k));
                add!("弧状連結な集合の連続像は弧状連結", [cont, Has(Path, x)], Has(Path, k));
                add!("可算集合の像は可算", [Has(Countable, x)], Has(Countable, k));
                add!("", [Has(Finite, x)], Has(Finite, k));
                if let [Some(r), Some(s)] = b.rooms {
                    for p in [Open, Closed] {
                        add!("コンパクト空間からハウスドルフ空間への連続な全単射は同相写像", [cont, inj, onto, Has(Compact, r), Has(Hausdorff, s), Has(p, x)], Has(p, k));
                    }
                }
                add!("単射で写した像と元の集合は、濃度が等しい", [inj, Has(Countable, k)], Has(Countable, x));
                add!("", [inj, Has(Finite, k)], Has(Finite, x));
                add!("ハウスドルフ空間への連続な単射があれば、ハウスドルフ（2 点の像を分ける開集合の逆像で分ける）", [cont, inj, Has(Hausdorff, k)], Has(Hausdorff, x));
                add!("", [Full(x)], Full(k));
                add!("", [Full(k)], Full(x));
                if b.rooms[0] == Some(x) {
                    if let Some(y) = b.rooms[1] {
                        add!("全射なので f(X) = Y", [onto], Within(y, k));
                    }
                }
                for (j, u) in terms.iter().enumerate() {
                    match u {
                        S::Image(z) => {
                            let z = b.at(z);
                            add!("", [Within(x, z)], Within(k, j));
                            add!("", [inj, Within(k, j)], Within(x, z));
                        }
                        S::Pre(z) => {
                            let z = b.at(z);
                            add!("", [Within(x, j)], Within(k, z));
                            add!("", [Within(k, z)], Within(x, j));
                        }
                        _ => {}
                    }
                }
            }
            S::Pre(x) => {
                let x = at(x);
                add!("連続写像による開集合の逆像は開集合", [cont, Has(Open, x)], Has(Open, k));
                add!("連続写像による閉集合の逆像は閉集合", [cont, Has(Closed, x)], Has(Closed, k));
                add!("単射による可算集合の逆像は可算", [inj, Has(Countable, x)], Has(Countable, k));
                add!("", [inj, Has(Finite, x)], Has(Finite, k));
                add!("", [onto, Full(x)], Full(k));
                add!("", [Full(k)], Full(x));
                for (j, u) in terms.iter().enumerate() {
                    if let S::Pre(z) = u {
                        let z = b.at(z);
                        add!("", [Within(x, z)], Within(k, j));
                    }
                }
            }
            S::Times(x, y) => {
                let (x, y) = (at(x), at(y));
                for (p, why) in [
                    (Compact, "コンパクト空間の有限個の積はコンパクト"),
                    (Connected, "連結空間の積は連結"),
                    (Path, "弧状連結空間の積は弧状連結"),
                    (Hausdorff, "ハウスドルフ空間の積はハウスドルフ"),
                    (Countable, "可算集合の有限個の積は可算"),
                    (Finite, ""),
                    (Open, ""),
                    (Closed, ""),
                    (Bounded, ""),
                ] {
                    add!(why, [Has(p, x), Has(p, y)], Has(p, k));
                    // 空でない積から、射影（ハウスドルフ・開・閉は切り口）で戻る
                    add!("空でない積の性質は、射影か切り口で因子に戻る", [Has(p, k), Full(y)], Has(p, x));
                    add!("空でない積の性質は、射影か切り口で因子に戻る", [Has(p, k), Full(x)], Has(p, y));
                }
                add!("", [Full(x), Full(y)], Full(k));
                add!("", [Full(k)], Full(x));
                add!("", [Full(k)], Full(y));
                for (j, u) in terms.iter().enumerate() {
                    if let S::Times(z, w) = u {
                        let (z, w) = (b.at(z), b.at(w));
                        add!("", [Within(x, z), Within(y, w)], Within(k, j));
                    }
                }
            }
            S::Power(x) => {
                let x = at(x);
                add!("", [Has(Finite, x)], Has(Finite, k));
                add!("", [Has(Finite, k)], Has(Finite, x));
                add!("無限集合の冪集合は非可算（カントールの定理）", [Has(Countable, k)], Has(Finite, x));
                add!("", [], Full(k));
            }
        }
    }
    for a in 0..n {
        add!("弧状連結なら連結", [Has(Path, a)], Has(Connected, a));
        add!("", [Has(Finite, a)], Has(Countable, a));
        add!("", [Has(Finite, a)], Has(Compact, a));
        if line(b, a) {
            add!("ℝ の連結な集合は区間なので弧状連結", [Has(Connected, a)], Has(Path, a));
        }
        for p in ALL {
            add!("", [Empty(a)], Has(p, a));
        }
        // 全体の空間の中の集合
        if let Some(s) = b.sides[a] {
            let room = b.rooms[s];
            let separated = if b.hausdorff[s] { Some(None) } else { room.filter(|r| b.is(Has(Hausdorff, *r))).map(Some) };
            if let Some(r) = separated {
                let why = "ハウスドルフ空間のコンパクト集合は閉集合";
                match r {
                    Some(r) => add!(why, [Has(Compact, a), Has(Hausdorff, r)], Has(Closed, a)),
                    None => {
                        add!(why, [Has(Compact, a)], Has(Closed, a));
                        add!("", [], Has(Hausdorff, a));
                    }
                }
            }
            if b.real[s] {
                add!("ℝⁿ の連結な開集合は弧状連結", [Has(Connected, a), Has(Open, a)], Has(Path, a));
                add!("ℝⁿ のコンパクト集合は有界閉集合（ハイネ・ボレルの定理）", [Has(Compact, a)], Has(Bounded, a));
                add!("ℝⁿ の有界閉集合はコンパクト（ハイネ・ボレルの定理）", [Has(Bounded, a), Has(Closed, a)], Has(Compact, a));
            }
            if let Some(r) = room {
                add!("連結な空間の、空でない開かつ閉な集合は全体", [Has(Connected, r), Has(Open, a), Has(Closed, a), Full(a)], Within(r, a));
                if denied.contains(&Within(r, a)) {
                    add!("連結な空間の、全体でない開かつ閉な集合は空集合", [Has(Connected, r), Has(Open, a), Has(Closed, a)], Empty(a));
                }
            }
        }
        for c in 0..n {
            if a == c || !b.sub(a, c) {
                continue;
            }
            add!("", [Within(a, c), Empty(c)], Empty(a));
            add!("", [Within(a, c), Full(a)], Full(c));
            add!("コンパクト集合の閉部分集合はコンパクト", [Within(a, c), Has(Compact, c), Has(Closed, a)], Has(Compact, a));
            add!("ハウスドルフ空間の部分空間はハウスドルフ", [Within(a, c), Has(Hausdorff, c)], Has(Hausdorff, a));
            add!("可算集合の部分集合は可算", [Within(a, c), Has(Countable, c)], Has(Countable, a));
            add!("", [Within(a, c), Has(Finite, c)], Has(Finite, a));
            add!("", [Within(a, c), Has(Bounded, c)], Has(Bounded, a));
            if b.sub(c, a) {
                for p in ALL {
                    add!("", [Within(a, c), Within(c, a), Has(p, a)], Has(p, c));
                }
            }
        }
    }
    more
}
