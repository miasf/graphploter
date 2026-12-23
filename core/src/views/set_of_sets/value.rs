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
/// 文に並べる要素の数
pub(super) const SHOWN: usize = 8;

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

impl Item {
    /// 並べる順（数・点 → 集合。集合は要素の少ない順）
    pub fn cmp(&self, o: &Item) -> Ordering {
        match (self, o) {
            (Item::Point(a), Item::Point(b)) => points_cmp(a, b),
            (Item::Point(_), Item::Set(_)) => Ordering::Less,
            (Item::Set(_), Item::Point(_)) => Ordering::Greater,
            (Item::Set(a), Item::Set(b)) => a.cmp(b),
        }
    }

    fn loose(&self) -> bool {
        match self {
            Item::Point(_) => false,
            Item::Set(Set::List(l)) => l.loose,
            Item::Set(_) => true,
        }
    }

    pub fn text(&self) -> String {
        match self {
            Item::Point(p) if p.len() == 1 => num_text(&p[0]),
            Item::Point(p) => format!("({})", p.iter().map(num_text).collect::<Vec<_>>().join(", ")),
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
            _ => Some(false),
        }
    }

    fn expr(&self) -> Option<Expr> {
        match self {
            Item::Point(p) if p.len() == 1 => Some(p[0].expr()),
            Item::Point(p) => Some(Expr::Tuple(p.iter().map(Num::expr).collect())),
            Item::Set(_) => None,
        }
    }
}

/// 数・点の集合の包含（はっきり決まるときだけ）
fn includes(a: &SetE, b: &SetE) -> Option<bool> {
    crate::claim::includes(a, b, &crate::expand::sliders())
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
        };
        match (self, o) {
            (Set::List(a), Set::List(b)) => a.items.len().cmp(&b.items.len()).then_with(|| {
                a.items.iter().zip(&b.items).map(|(x, y)| x.cmp(y)).find(|o| *o != Ordering::Equal).unwrap_or(Ordering::Equal)
            }),
            (Set::Power(a), Set::Power(b)) => a.cmp(b),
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
            Set::Region(_) => None,
            Set::Power(b) => b.count().map(f64::exp2),
        }
    }

    pub fn text(&self) -> String {
        match self {
            Set::List(l) if l.items.is_empty() => "∅".into(),
            Set::List(l) => {
                let shown: Vec<String> = l.items.iter().take(SHOWN).map(Item::text).collect();
                let more = if l.items.len() > SHOWN { format!(", …（{} 個）", l.items.len()) } else { String::new() };
                format!("{{{}{more}}}", shown.join(", "))
            }
            Set::Region(r) => r.text.clone().unwrap_or_else(|| match &r.set {
                SetE::Named(n) => n.clone(),
                SetE::Numbers(c) => c.to_string(),
                _ => "条件で書いた集合".into(),
            }),
            Set::Power(b) => format!("𝒫({})", b.text()),
        }
    }

    /// 数・点の集合の式（集合の要素があれば None）
    fn set_expr(&self) -> Option<SetE> {
        match self {
            Set::List(l) if l.items.is_empty() => Some(SetE::Empty),
            Set::List(l) => l.items.iter().map(Item::expr).collect::<Option<_>>().map(SetE::Finite),
            Set::Region(r) => Some(r.set.clone()),
            Set::Power(_) => None,
        }
    }

    /// 冪集合の要素を全部並べる
    pub fn listed(&self) -> Result<Set, String> {
        let Set::Power(base) = self else { return Ok(self.clone()) };
        let base = base.listed()?;
        let Some(items) = base.items() else {
            return Err(format!("{} は無限個の集合なので、要素を 1 つずつ並べられません", self.text()));
        };
        if items.len() > LISTED {
            return Err(format!("{} の要素は {} 個あり、1 つずつは並べられません", self.text(), power_text(items.len())));
        }
        Ok(Set::of((0..1u64 << items.len()).map(|m| Item::Set(chosen(items, m))).collect()))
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
                Some(e) => includes(&SetE::Finite(vec![e]), &r.set),
                None => Some(false),
            },
            Set::Power(b) => match i {
                Item::Point(_) => Some(false),
                Item::Set(s) => s.within(b),
            },
        }
    }

    /// 自分 ⊆ `o` か
    pub fn within(&self, o: &Set) -> Option<bool> {
        match (self, o) {
            (Set::List(l), _) => all(l.items.iter().map(|i| o.has(i))),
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
                    Set::Power(_) => empty(),
                    Set::Region(s) => includes(&r.set, &s.set),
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
            Set::Region(_) => None,
        }
    }

    /// ∪・∩・∖・△
    pub fn combine(&self, sign: char, o: &Set) -> Result<Set, String> {
        if let (Set::Power(a), '∩', Set::Power(b)) = (self, sign, o) {
            return Ok(Set::Power(Rc::new(a.combine('∩', b)?)));
        }
        if sign == '△' {
            return self.combine('∖', o)?.combine('∪', &o.combine('∖', self)?);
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
            let items = s.items().ok_or_else(|| format!("{} は無限個の要素を持つので、集合の集合と一緒には計算できません", s.text()))?;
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
