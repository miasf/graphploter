//! 集合の集合の値と、その ∈・⊆・=・演算（3 値: 決められない組は None）。

use std::cmp::Ordering;
use std::rc::Rc;

use super::super::setmath::{Num, Seg};
use super::super::table::number_text;
use crate::parser::{Expr, SetE};

/// 集合の要素
#[derive(Debug, Clone)]
pub(crate) enum Item {
    /// 数（成分 1 つ）か点
    Point(Vec<Num>),
    /// 値を決めていない文字 $a$（部分集合の元の名前）。同じ字だけが同じ
    Tag(String),
    /// 置換 $\sigma\in S_n$ の行き先の並び（終わりの動かない番号は書かない。$S_3$ の $(1\ 2)$ と $S_4$ の $(1\ 2)$ は同じ元）
    Perm(Rc<Vec<usize>>),
    /// 集合・置換の混ざった組 $(A,B)$（数・点だけの組は [`Item::Point`]）
    Tuple(Rc<Vec<Item>>),
    Set(Set),
}

#[derive(Debug, Clone)]
pub(crate) enum Set {
    /// 要素を並べたもの（[`Item::cmp`] の順。同じ要素は 1 つ）
    List(Rc<List>),
    /// 区間・条件で書いた、要素を並べられない集合（要素は数か点）
    Region(Rc<Region>),
    /// 冪集合（もとの集合）
    Power(Rc<Set>),
    /// フォン・ノイマンの自然数 0, 1, 2, … の全部（除いた数。小さい順）。`numerals.rs`
    Numerals(Rc<Vec<i64>>),
    /// 無限個の部分集合から、条件で選んだもの。`chosen.rs`
    Chosen(Rc<super::chosen::Chosen>),
}

#[derive(Debug)]
pub(crate) struct List {
    pub items: Vec<Item>,
    /// 要素の中に、並べられない集合があるか（順で等しさが決まらない）
    loose: bool,
}

#[derive(Debug)]
pub(crate) struct Region {
    pub set: SetE,
    /// 区間の並びに読めたときの文
    pub text: Option<String>,
}

/// 要素を並べる冪集合の、もとの集合の要素の数。これより多いと 1 つずつは持てない（2²⁶ 個で 1 GB を超える）
const LISTED: usize = 24;
/// 集合の文の長さの目安（バイト。これを超えたら、残りの要素は個数だけ書く）
const LONG: usize = 400;
/// 文に並べる要素の数
pub(crate) const SHOWN: usize = 8;

/// 数の文（1/3 は分数で）
pub(super) fn num_text(n: &Num) -> String {
    if let Expr::Bin(crate::parser::BinOp::Div, a, b) = n.expr() {
        if let (Expr::Num(a), Expr::Num(b)) = (*a, *b) {
            if b <= 1000.0 && format!("{}", n.v.abs()).len() > 6 {
                return format!("{}/{}", number_text(a), number_text(b));
            }
        }
    }
    number_text(n.v)
}

/// 区間の並びの文
pub(super) fn segments_text(segs: &[Seg]) -> String {
    if segs.is_empty() {
        return "∅".into();
    }
    let one = |s: &Seg| match s.as_point() {
        Some(v) => format!("{{{}}}", num_text(v)),
        None if s.lo.is_none() && s.hi.is_none() => "ℝ".into(),
        None => {
            let open = |e: &Option<(Num, bool)>| e.as_ref().is_none_or(|e| e.1);
            let text = |e: &Option<(Num, bool)>, inf: &str| e.as_ref().map_or(inf.to_string(), |e| num_text(&e.0));
            format!("{}{}, {}{}", if open(&s.lo) { '(' } else { '[' }, text(&s.lo, "−∞"), text(&s.hi, "∞"), if open(&s.hi) { ')' } else { ']' })
        }
    };
    segs.iter().map(one).collect::<Vec<_>>().join(" ∪ ")
}

/// 冪集合の要素の数の文 2ⁿ
pub(super) fn power_text(n: usize) -> String {
    let up: String = n.to_string().chars().map(|c| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(c as usize - '0' as usize).unwrap_or(c)).collect();
    format!("2{up}")
}

fn points_cmp(a: &[Num], b: &[Num]) -> Ordering {
    a.len().cmp(&b.len()).then_with(|| a.iter().zip(b).map(|(x, y)| x.cmp(y)).find(|o| *o != Ordering::Equal).unwrap_or(Ordering::Equal))
}

/// 置換の、番号 `k`（0 から）の行き先
fn image(p: &[usize], k: usize) -> usize {
    p.get(k).copied().unwrap_or(k + 1)
}

impl Item {
    /// 置換（行き先の並び）
    pub fn perm(mut images: Vec<usize>) -> Item {
        while images.last() == Some(&images.len()) {
            images.pop();
        }
        Item::Perm(Rc::new(images))
    }

    /// 組。成分が全部数・点なら、今までどおり 1 つの点
    pub fn tuple(parts: Vec<Item>) -> Item {
        let points: Option<Vec<Vec<Num>>> = parts.iter().map(|i| if let Item::Point(p) = i { Some(p.clone()) } else { None }).collect();
        match points {
            Some(v) => Item::Point(v.concat()),
            None => Item::Tuple(Rc::new(parts)),
        }
    }

    /// 並べる順（数・点 → 集合。集合は要素の少ない順）
    pub fn cmp(&self, o: &Item) -> Ordering {
        match (self, o) {
            (Item::Point(a), Item::Point(b)) => points_cmp(a, b),
            (Item::Tag(a), Item::Tag(b)) => a.cmp(b),
            (Item::Perm(a), Item::Perm(b)) => (0..a.len().max(b.len())).map(|k| image(a, k).cmp(&image(b, k))).find(|o| *o != Ordering::Equal).unwrap_or(Ordering::Equal),
            (Item::Tuple(a), Item::Tuple(b)) => a.len().cmp(&b.len()).then_with(|| a.iter().zip(b.iter()).map(|(x, y)| x.cmp(y)).find(|o| *o != Ordering::Equal).unwrap_or(Ordering::Equal)),
            (Item::Set(a), Item::Set(b)) => a.cmp(b),
            _ => {
                let rank = |i: &Item| match i {
                    Item::Point(_) => 0,
                    Item::Tag(_) => 1,
                    Item::Perm(_) => 2,
                    Item::Tuple(_) => 3,
                    Item::Set(_) => 4,
                };
                rank(self).cmp(&rank(o))
            }
        }
    }

    fn loose(&self) -> bool {
        match self {
            Item::Point(_) | Item::Tag(_) | Item::Perm(_) => false,
            Item::Tuple(v) => v.iter().any(Item::loose),
            Item::Set(Set::List(l)) => l.loose,
            Item::Set(_) => true,
        }
    }

    pub fn text(&self) -> String {
        match self {
            Item::Point(p) if p.len() == 1 => num_text(&p[0]),
            Item::Point(p) => format!("({})", p.iter().map(num_text).collect::<Vec<_>>().join(", ")),
            Item::Tag(n) => crate::expand::screen_name(n),
            Item::Perm(p) => crate::permutation::cycles(p),
            Item::Tuple(v) => format!("({})", v.iter().map(Item::text).collect::<Vec<_>>().join(", ")),
            Item::Set(s) => s.text(),
        }
    }

    /// 同じ要素か
    pub fn same(&self, o: &Item) -> Option<bool> {
        if !self.loose() && !o.loose() {
            return Some(self.cmp(o) == Ordering::Equal);
        }
        match (self, o) {
            (Item::Set(a), Item::Set(b)) => a.same(b),
            (Item::Tuple(a), Item::Tuple(b)) if a.len() == b.len() => all(a.iter().zip(b.iter()).map(|(x, y)| x.same(y))),
            _ => Some(false),
        }
    }

    /// 数・点の式（文字・集合は None）
    pub fn number_expr(&self) -> Option<Expr> {
        self.expr()
    }

    /// 計算エンジンの文（分数の数・点・文字・それを並べた集合だけ）
    pub fn written(&self) -> Option<String> {
        let number = |n: &Num| {
            let q = n.q.as_ref()?;
            Some(if q.0.denominator() == &1u8.into() { format!("({})", q.0.numerator()) } else { format!("(({})/({}))", q.0.numerator(), q.0.denominator()) })
        };
        match self {
            Item::Point(p) if p.len() == 1 => number(&p[0]),
            Item::Point(p) => Some(format!("({})", p.iter().map(number).collect::<Option<Vec<_>>>()?.join(","))),
            Item::Tag(n) => Some(super::super::written(n)),
            Item::Perm(_) => None,
            Item::Tuple(v) => Some(format!("({})", v.iter().map(Item::written).collect::<Option<Vec<_>>>()?.join(","))),
            Item::Set(s) => match s.items()? {
                [] => Some("∅".into()),
                v => Some(format!("⦃{}⦄", v.iter().map(Item::written).collect::<Option<Vec<_>>>()?.join(","))),
            },
        }
    }

    fn expr(&self) -> Option<Expr> {
        match self {
            Item::Point(p) if p.len() == 1 => Some(p[0].expr()),
            Item::Point(p) => Some(Expr::Tuple(p.iter().map(Num::expr).collect())),
            Item::Tag(_) | Item::Perm(_) | Item::Tuple(_) | Item::Set(_) => None,
        }
    }
}

/// 数・点の集合の包含（はっきり決まるときだけ）。数直線の集合は、整数・有理数・無理数ごとの区間でも比べる
fn includes(a: &SetE, b: &SetE) -> Option<bool> {
    crate::claim::includes(a, b, &crate::expand::sliders()).or_else(|| super::order::includes(a, b).map(|r| r.is_ok()))
}

/// 「どれも真なら真、1 つでも偽なら偽」
fn all(it: impl Iterator<Item = Option<bool>>) -> Option<bool> {
    let mut out = Some(true);
    for v in it {
        match v {
            Some(false) => return Some(false),
            None => out = None,
            _ => {}
        }
    }
    out
}

thread_local! {
    /// 並べた冪集合の、もとの集合と、並べたもの（[`Set::listed`]）
    static LAST: std::cell::RefCell<Option<(Rc<List>, Set)>> = const { std::cell::RefCell::new(None) };
}

impl Set {
    pub fn empty() -> Set {
        Set::of(Vec::new())
    }

    /// 要素の並びから（同じ要素は 1 つに）
    pub fn of(items: Vec<Item>) -> Set {
        // 要素の冪集合は、開ける大きさなら並べる（{𝒫(∅)} と {{∅}} が同じ要素になるように）
        let mut items: Vec<Item> = items
            .into_iter()
            .map(|i| match i {
                Item::Set(p @ Set::Power(_)) if p.base_len().is_some_and(|n| n <= 12) => Item::Set(p.listed().unwrap_or(p)),
                i => i,
            })
            .collect();
        items.sort_by(Item::cmp);
        let loose = items.iter().any(Item::loose);
        if loose {
            let mut kept: Vec<Item> = Vec::new();
            for i in items {
                if !kept.iter().any(|k| k.same(&i) == Some(true)) {
                    kept.push(i);
                }
            }
            items = kept;
        } else {
            items.dedup_by(|a, b| a.cmp(b) == Ordering::Equal);
        }
        Set::List(Rc::new(List { items, loose }))
    }

    pub fn items(&self) -> Option<&[Item]> {
        match self {
            Set::List(l) => Some(&l.items),
            _ => None,
        }
    }

    fn cmp(&self, o: &Set) -> Ordering {
        let rank = |s: &Set| match s {
            Set::List(_) => 0,
            Set::Power(_) => 1,
            Set::Region(_) => 2,
            Set::Numerals(_) => 3,
            Set::Chosen(_) => 4,
        };
        match (self, o) {
            // 段で作った集合は、同じものを分け合う（入れ子を毎回たどらない）
            (Set::List(a), Set::List(b)) if Rc::ptr_eq(a, b) => Ordering::Equal,
            (Set::Numerals(a), Set::Numerals(b)) => a.cmp(b),
            (Set::List(a), Set::List(b)) => a.items.len().cmp(&b.items.len()).then_with(|| {
                a.items.iter().zip(&b.items).map(|(x, y)| x.cmp(y)).find(|o| *o != Ordering::Equal).unwrap_or(Ordering::Equal)
            }),
            (Set::Power(a), Set::Power(b)) => a.cmp(b),
            (Set::Chosen(a), Set::Chosen(b)) => a.text().cmp(&b.text()),
            (Set::Region(a), Set::Region(b)) => format!("{:?}", a.set).cmp(&format!("{:?}", b.set)),
            _ => rank(self).cmp(&rank(o)),
        }
    }

    /// 冪集合の、もとの集合の要素の数
    pub fn base_len(&self) -> Option<usize> {
        match self {
            Set::Power(b) => b.count().filter(|n| *n < 1e9).map(|n| n as usize),
            _ => None,
        }
    }

    /// 要素の数（無限個なら None）
    pub fn count(&self) -> Option<f64> {
        match self {
            Set::List(l) => Some(l.items.len() as f64),
            Set::Region(_) | Set::Numerals(_) | Set::Chosen(_) => None,
            Set::Power(b) => b.count().map(f64::exp2),
        }
    }

    pub fn text(&self) -> String {
        let mut out = String::new();
        self.write(&mut out);
        out
    }

    /// 文を書き足す。入れ子で長くなりすぎたら（$v_{10}$ は 1,000 字を超える）、残りの要素は個数だけ
    fn write(&self, out: &mut String) {
        match self {
            Set::List(l) if l.items.is_empty() => out.push('∅'),
            Set::List(l) => {
                out.push('{');
                for (k, i) in l.items.iter().enumerate() {
                    if k > 0 {
                        out.push_str(", ");
                    }
                    if k == SHOWN || k > 0 && out.len() > LONG {
                        out.push_str(&format!("…（{} 個）", l.items.len()));
                        break;
                    }
                    match i {
                        Item::Set(s) => s.write(out),
                        i => out.push_str(&i.text()),
                    }
                }
                out.push('}');
            }
            Set::Region(r) => out.push_str(&r.text.clone().unwrap_or_else(|| match &r.set {
                SetE::Named(n) => n.clone(),
                SetE::Numbers(c) => c.to_string(),
                _ => "条件で書いた集合".into(),
            })),
            Set::Chosen(c) => out.push_str(&c.text()),
            Set::Power(b) => {
                out.push_str("𝒫(");
                b.write(out);
                out.push(')');
            }
            Set::Numerals(w) => {
                let first: Vec<String> = super::numerals::first(w.last().map_or(0, |n| *n as usize + 1).max(2) + 1, w).iter().take(3).map(Item::text).collect();
                out.push_str(&format!("{{{}, …}}", first.join(", ")));
            }
        }
    }

    /// フォン・ノイマンの自然数 $n=\{0,1,\dots,n-1\}$ なら、その数
    pub fn numeral(&self) -> Option<usize> {
        let l = self.items()?;
        let sets: Vec<&Rc<List>> = l.iter().map(|i| if let Item::Set(Set::List(l)) = i { Some(l) } else { None }).collect::<Option<_>>()?;
        // 要素の少ない順に並ぶので、k 番目は、それより前の k 個の集合
        (0..sets.len()).all(|k| sets[k].items.len() == k && (0..k).all(|j| sets[k].items[j].cmp(&l[j]) == Ordering::Equal)).then_some(l.len())
    }

    /// 数・点の集合の式（集合の要素があれば None）
    pub(super) fn set_expr(&self) -> Option<SetE> {
        match self {
            Set::List(l) if l.items.is_empty() => Some(SetE::Empty),
            Set::List(l) => l.items.iter().map(Item::expr).collect::<Option<_>>().map(SetE::Finite),
            Set::Region(r) => Some(r.set.clone()),
            Set::Power(_) | Set::Numerals(_) | Set::Chosen(_) => None,
        }
    }

    /// 数・点の集合の式（写像の両側の包含を調べる）
    pub fn region(&self) -> Option<SetE> {
        self.set_expr()
    }

    /// 要素を 1 つずつ並べられない理由（「…ので」の前に置く）。無限個だと決まったときだけ、そう言う
    /// （{1, …, 10⁷} のように、有限でも多くて並べない集合がある）
    pub(super) fn unlisted(&self) -> &'static str {
        const ENDLESS: &str = "要素が無限個ある";
        match self {
            Set::Power(b) => b.unlisted(),
            Set::Region(r) => match super::tails::infinite(&r.set) {
                Some(true) => ENDLESS,
                Some(false) => "有限集合だが、要素を全部は並べきれない",
                None if matches!(r.set, SetE::Numbers(_)) || super::super::setmath::segments(&r.set).is_some_and(|v| v.iter().any(|s| s.as_point().is_none())) => ENDLESS,
                None => "要素を全部は並べきれない（無限個か、有限でも多すぎる）",
            },
            _ => ENDLESS,
        }
    }

    /// 冪集合の要素を全部並べる
    pub fn listed(&self) -> Result<Set, String> {
        let Set::Power(base) = self else { return Ok(self.clone()) };
        let base = base.listed()?;
        let Some(items) = base.items() else {
            return Err(format!("{} は、もとの集合の{}ので、部分集合を 1 つずつ並べられません", self.text(), base.unlisted()));
        };
        if items.len() > LISTED {
            return Err(format!("{} の要素は {} 個あり、1 つずつは並べられません", self.text(), power_text(items.len())));
        }
        let make = || Set::of((0..1u64 << items.len()).map(|m| Item::Set(chosen(items, m))).collect());
        // 大きいもの（V_5 は 65536 個）は、文の中の量化ごとに並べ直さないように、いちばん新しい 1 つを覚える
        let Set::List(own) = &base else { return Ok(make()) };
        if items.len() < 8 {
            return Ok(make());
        }
        LAST.with(|l| {
            if let Some((_, made)) = l.borrow().as_ref().filter(|l| Rc::ptr_eq(&l.0, own) || !own.loose && !l.0.loose && Set::List(l.0.clone()).cmp(&base) == Ordering::Equal) {
                return Ok(made.clone());
            }
            let made = make();
            *l.borrow_mut() = Some((own.clone(), made.clone()));
            Ok(made)
        })
    }

    /// `i` が要素か
    pub fn has(&self, i: &Item) -> Option<bool> {
        match self {
            Set::List(l) => {
                if l.items.binary_search_by(|x| x.cmp(i)).is_ok() {
                    return Some(true);
                }
                if !l.loose && !i.loose() {
                    return Some(false);
                }
                all(l.items.iter().map(|x| x.same(i).map(|b| !b))).map(|b| !b)
            }
            Set::Region(r) => match i.expr() {
                Some(e) => includes(&SetE::Finite(vec![e]), &r.set).or_else(|| match i {
                    Item::Point(p) if p.len() == 1 => super::order::member(&p[0], &r.set),
                    _ => None,
                }),
                None => Some(false),
            },
            Set::Chosen(c) => match c.check(i) {
                super::chosen::Verdict::Yes => Some(true),
                super::chosen::Verdict::No(_) => Some(false),
                super::chosen::Verdict::Unsure(_) => None,
            },
            Set::Power(b) => match i {
                Item::Set(s) => s.within(b),
                _ => Some(false),
            },
            Set::Numerals(w) => match i {
                Item::Set(s) => Some(s.numeral().is_some_and(|n| !w.contains(&(n as i64)))),
                _ => Some(false),
            },
        }
    }

    /// 自分 ⊆ `o` か
    pub fn within(&self, o: &Set) -> Option<bool> {
        match (self, o) {
            (Set::List(l), _) => all(l.items.iter().map(|i| o.has(i))),
            (Set::Chosen(a), Set::Chosen(b)) if Rc::ptr_eq(a, b) || a.text() == b.text() && a.env.is_empty() && b.env.is_empty() => Some(true),
            // 部分集合の集まりは、もとの集合の冪集合に入る
            (Set::Chosen(a), Set::Power(b)) if a.base.within(b) == Some(true) => Some(true),
            (Set::Chosen(_), _) | (_, Set::Chosen(_)) => None,
            (Set::Numerals(a), Set::Numerals(b)) => Some(b.iter().all(|n| a.contains(n))),
            // どの n も {0, …, n−1} なので、ω の全部を含む集合の冪集合にだけ入る
            (Set::Numerals(_), Set::Power(b)) => Set::Numerals(Rc::default()).within(b),
            (Set::Numerals(_), _) => Some(false),
            (Set::Power(a), Set::Numerals(_)) => match a.count() {
                Some(_) => self.listed().ok()?.within(o),
                None => Some(false),
            },
            (Set::Power(a), Set::Power(b)) => a.within(b),
            // ∅ が要素なので、数の集合には入らない
            (Set::Power(_), Set::Region(_)) => Some(false),
            (Set::Power(a), Set::List(l)) => match a.count() {
                Some(n) if n.exp2() <= l.items.len() as f64 => self.listed().ok()?.within(o),
                _ => Some(false),
            },
            (Set::Region(r), _) => {
                let empty = || includes(&r.set, &SetE::Empty);
                match o {
                    Set::Power(_) | Set::Numerals(_) => empty(),
                    Set::Region(s) => includes(&r.set, &s.set),
                    Set::Chosen(_) => None,
                    Set::List(l) => {
                        let points: Vec<Expr> = l.items.iter().filter_map(Item::expr).collect();
                        if points.is_empty() { empty() } else { includes(&r.set, &SetE::Finite(points)) }
                    }
                }
            }
        }
    }

    pub fn same(&self, o: &Set) -> Option<bool> {
        match (self, o) {
            (Set::List(a), Set::List(b)) if !a.loose && !b.loose => Some(self.cmp(o) == Ordering::Equal),
            (Set::Power(a), Set::Power(b)) => a.same(b),
            _ => all([self.within(o), o.within(self)].into_iter()),
        }
    }

    /// 自分の要素で `o` に無いもの（⊆ が偽の理由）
    pub fn outsider(&self, o: &Set) -> Option<Item> {
        match self {
            Set::List(l) => l.items.iter().find(|i| o.has(i) == Some(false)).cloned(),
            // 𝒫(A) ⊄ 𝒫(B) なら A 自身が入らない
            Set::Power(a) if matches!(o, Set::Power(_)) => Some(Item::Set((**a).clone())),
            Set::Power(_) => self.base_len().filter(|n| *n <= 12).and_then(|_| self.listed().ok()?.outsider(o)),
            Set::Region(r) => super::order::includes(&r.set, &o.set_expr()?)?.err().map(|n| Item::Point(vec![n])),
            Set::Numerals(_) | Set::Chosen(_) => None,
        }
    }

    /// ∪・∩・∖・△
    pub fn combine(&self, sign: char, o: &Set) -> Result<Set, String> {
        if let (Set::Power(a), '∩', Set::Power(b)) = (self, sign, o) {
            return Ok(Set::Power(Rc::new(a.combine('∩', b)?)));
        }
        if sign == '×' {
            // 前の直積の組 (A, B) には、成分を足す
            let parts = |i: &Item| if let Item::Tuple(v) = i { v.to_vec() } else { vec![i.clone()] };
            let listed = |s: &Set| -> Result<Vec<Item>, String> {
                let s = s.listed()?;
                s.items().map(<[Item]>::to_vec).ok_or_else(|| format!("{} は、要素を並べた有限集合でないので、直積 × を計算できません", s.text()))
            };
            let (a, b) = (listed(self)?, listed(o)?);
            return Ok(Set::of(a.iter().flat_map(|x| b.iter().map(move |y| Item::tuple([parts(x), vec![y.clone()]].concat()))).collect()));
        }
        if sign == '△' {
            return self.combine('∖', o)?.combine('∪', &o.combine('∖', self)?);
        }
        // ω から数を除く・ω に数を戻す
        let numbers = |s: &Set| s.items()?.iter().map(|i| if let Item::Set(s) = i { s.numeral().map(|n| n as i64) } else { None }).collect::<Option<Vec<i64>>>();
        let kept = |mut w: Vec<i64>| {
            w.sort_unstable();
            w.dedup();
            Set::Numerals(Rc::new(w))
        };
        match (self, sign, o) {
            (Set::Numerals(a), '∩', Set::Numerals(b)) => return Ok(kept(a.iter().chain(b.iter()).copied().collect())),
            (Set::Numerals(a), '∪', Set::Numerals(b)) => return Ok(kept(a.iter().filter(|n| b.contains(n)).copied().collect())),
            (Set::Numerals(a), '∖', Set::Numerals(b)) => return Ok(Set::of(super::numerals::first(b.last().map_or(0, |n| *n as usize + 1), &[]).into_iter().enumerate().filter(|(k, _)| b.contains(&(*k as i64)) && !a.contains(&(*k as i64))).map(|p| p.1).collect())),
            (Set::Numerals(a), '∖', Set::List(l)) => {
                let gone = l.items.iter().filter_map(|i| if let Item::Set(s) = i { s.numeral().map(|n| n as i64) } else { None });
                return Ok(kept(a.iter().copied().chain(gone).collect()));
            }
            (Set::Numerals(a), '∪', l) | (l, '∪', Set::Numerals(a)) => {
                if let Some(v) = numbers(l) {
                    return Ok(kept(a.iter().filter(|n| !v.contains(n)).copied().collect()));
                }
            }
            _ => {}
        }
        // 区間などの混ざる、数・点の集合どうし
        if matches!(self, Set::Region(_)) || (matches!(o, Set::Region(_)) && sign == '∪') {
            if let (Some(a), Some(b)) = (self.set_expr(), o.set_expr()) {
                let (a, b) = (Box::new(a), Box::new(b));
                return super::plain(&match sign {
                    '∪' => SetE::Union(a, b),
                    '∩' => SetE::Inter(a, b),
                    _ => SetE::Diff(a, b),
                });
            }
        }
        let undecided = || format!("{} と {} の要素が同じかどうかは、数値では決められません", self.text(), o.text());
        let keep = |s: &Set, by: &Set, want: bool| -> Result<Vec<Item>, String> {
            let s = s.listed()?;
            let items = s.items().ok_or_else(|| format!("{} は、{}ので、集合の集合と一緒には計算できません", s.text(), s.unlisted()))?;
            let mut out = Vec::new();
            for i in items {
                if by.has(i).ok_or_else(undecided)? == want {
                    out.push(i.clone());
                }
            }
            Ok(out)
        };
        Ok(Set::of(match sign {
            // 並べた側から選ぶ
            '∩' if self.items().is_none() => keep(o, self, true)?,
            '∩' => keep(self, o, true)?,
            '∖' => keep(self, o, false)?,
            _ => {
                if self.within(o) == Some(true) {
                    return Ok(o.clone());
                }
                if o.within(self) == Some(true) {
                    return Ok(self.clone());
                }
                let mut v = keep(self, &Set::empty(), false)?;
                v.extend(keep(o, &Set::empty(), false)?);
                v
            }
        }))
    }
}

/// `items` の、`mask` の印の付いた要素の集合
pub(super) fn chosen(items: &[Item], mask: u64) -> Set {
    let items: Vec<Item> = items.iter().enumerate().filter(|(k, _)| mask >> k & 1 == 1).map(|(_, i)| i.clone()).collect();
    let loose = items.iter().any(Item::loose);
    Set::List(Rc::new(List { items, loose }))
}
