//! 形を、重なりのない読みやすい部品の並び（[`Piece`]）に直す道具と、部品どうしの和 $\{x+y\}$（文書 34 の NS3）。
//!
//! 部品に直すと、$\{3k\}\cup\{3k+1\}\cup\{3k+2\}$ は間 1 の等間隔の点 1 つになる。像 $\{a-b\mid a,b\in\mathbb N\}$・$\{6m+10n\}$ は、
//! 変数ごとの範囲を部品にして、1 つずつ足し合わせる。足した集合がこの部品で書けないとき（$\mathbb N+[0,\frac12]$）は None

use super::coset::{self, gcd, Coset};
use super::{rational_text, End, Form, Kind, Map, Node, Pt, Seg};
use crate::eval::Params;
use crate::exact::num::{self, Int, Rat};
use crate::parser::BinOp;
use dashu::base::Abs;
use std::cmp::Ordering;

/// 1 つの集合の部品の数の上限
const MANY: usize = 2000;

#[derive(Debug, Clone)]
pub(super) enum Piece {
    /// 点か区間
    Span(Seg),
    /// 等間隔の点の、初めの点から終わりの点まで（None は終わりが無い）
    Steps { set: Coset, lo: Option<Rat>, hi: Option<Rat> },
    /// 詰まった格子の、区間の中（端は、入る点のときだけ閉じている）
    Dense { set: Coset, on: Seg },
}

impl Piece {
    pub fn point(q: Rat) -> Piece {
        Piece::Span(Seg::point(Pt::rational(q)))
    }

    pub fn form(&self) -> Form {
        match self {
            Piece::Span(s) => Form::Segs(vec![s.clone()]),
            Piece::Steps { set, lo, hi } => {
                let end = |q: &Option<Rat>| q.clone().map(|q| (Pt::rational(q), false));
                Form::Grid(set.clone()).and(Form::Segs(vec![Seg { lo: end(lo), hi: end(hi) }]))
            }
            Piece::Dense { set, on } => Form::Grid(set.clone()).and(Form::Segs(vec![on.clone()])),
        }
    }

    /// 点 1 つなら、その数
    pub fn as_point(&self) -> Option<&Pt> {
        match self {
            Piece::Span(Seg { lo: Some((p, false)), hi: Some((q, false)) }) if p.e == q.e => Some(p),
            _ => None,
        }
    }

    /// $\{ax+b\}$（a ≠ 0）
    pub fn moved(&self, a: &Pt, b: &Pt, params: &Params) -> Option<Piece> {
        Some(match self {
            Piece::Span(s) => Piece::Span(s.moved(a, b, params)?),
            Piece::Steps { set, lo, hi } => {
                let (a, b) = (a.q.as_ref()?, b.q.as_ref()?);
                let put = |q: &Option<Rat>| q.as_ref().map(|q| q * a + b);
                let (lo, hi) = if num::sign(a) > 0 { (put(lo), put(hi)) } else { (put(hi), put(lo)) };
                Piece::Steps { set: set.moved(a, b)?, lo, hi }
            }
            Piece::Dense { set, on } => Piece::Dense { set: set.moved(a.q.as_ref()?, b.q.as_ref()?)?, on: on.moved(a, b, params)? },
        })
    }
}

pub(super) fn union(v: &[Piece]) -> Form {
    Form::Or(v.iter().map(Piece::form).collect())
}

// ---------------------------------------------------------------------------
// 形 → 部品
// ---------------------------------------------------------------------------

/// 間 1 つの様子: 全部の数か、格子の和（空なら何も無い）
#[derive(PartialEq)]
enum Fill {
    Full,
    Grids(Vec<Coset>),
}

/// 同じ種類の格子（`d` が同じもの）を、いちばん短い周期の剰余類にまとめ直す
fn tidy(sets: Vec<Coset>) -> Option<Vec<Coset>> {
    let mut out: Vec<Coset> = Vec::new();
    let mut rest = sets;
    while let Some(first) = rest.first().cloned() {
        let (same, other): (Vec<Coset>, Vec<Coset>) = rest.into_iter().partition(|c| c.d == first.d);
        rest = other;
        let mut period = first.c.clone();
        for c in &same {
            period = &period * &c.c / gcd(&period, &c.c);
        }
        let mut all: Vec<Coset> = Vec::new();
        for s in &same {
            let turns = num::as_int(&(&period / &s.c)).and_then(|t| usize::try_from(&t).ok())?;
            if all.len() + turns > MANY {
                return None;
            }
            for k in 0..turns {
                let c = Coset::new(s.at(&Int::from(k)), period.clone(), s.d.clone())?;
                if !all.contains(&c) {
                    all.push(c);
                }
            }
        }
        // 周期を p 分の 1 にしても同じ集合なら、短くする
        'shorter: loop {
            let (primes, _) = num::factor_int(&Int::from(all.len()), &crate::exact::Budget::new(200_000)).ok()?;
            for (p, _) in primes {
                let short = &period / Rat::from(p);
                let turned = |c: &Coset| Coset::new(&c.b + &short, period.clone(), c.d.clone());
                if all.iter().all(|c| turned(c).is_some_and(|t| t != *c && all.contains(&t))) {
                    let mut next: Vec<Coset> = Vec::new();
                    for c in &all {
                        let c = Coset::new(c.b.clone(), short.clone(), c.d.clone())?;
                        if !next.contains(&c) {
                            next.push(c);
                        }
                    }
                    (all, period) = (next, short);
                    continue 'shorter;
                }
            }
            break;
        }
        all.sort_by(|a, b| a.b.cmp(&b.b));
        out.extend(all);
    }
    // ほかの格子に入るものは書かない
    let kept = (0..out.len()).filter(|&i| !(0..out.len()).any(|j| j != i && out[i].within(&out[j]) && (j < i || out[i] != out[j]))).collect::<Vec<_>>();
    Some(kept.into_iter().map(|i| out[i].clone()).collect())
}

fn fill(map: &Map, n: &Node, no: &Node, gap: usize) -> Option<Fill> {
    let (yes, no) = (map.live(n, gap)?, map.live(no, gap)?);
    if no.is_empty() {
        return Some(Fill::Full);
    }
    // 無理数の一部だけの集合は、部品に無い
    let sets = |v: &[&Kind]| v.iter().map(|k| k.set.clone()).collect::<Option<Vec<Coset>>>();
    let yes = sets(&yes)?;
    let no: Vec<Coset> = no.iter().filter_map(|k| k.set.clone()).collect();
    let mut out: Vec<Coset> = Vec::new();
    for x in yes {
        map.charge(4 * (out.len() + no.len()))?;
        if out.iter().any(|o| x.within(o)) {
            continue;
        }
        let holes: Vec<&Coset> = no.iter().filter(|h| h.within(&x)).collect();
        if holes.is_empty() {
            out.push(x);
            continue;
        }
        let mut turns = Int::ONE;
        for h in &holes {
            turns = num::lcm(&turns, &x.index_of(h)?);
        }
        let turns = usize::try_from(&turns).ok().filter(|t| *t <= MANY)?;
        for k in 0..turns {
            map.charge(holes.len())?;
            let q = x.at(&Int::from(k));
            if !holes.iter().any(|h| h.contains(&q)) {
                out.push(Coset::new(q, &x.c * Rat::from(turns), x.d.clone())?);
            }
        }
    }
    Some(Fill::Grids(tidy(out)?))
}

/// 等間隔の点の、端 `e` より内側の初めの点（`up` なら e 以上、でなければ e 以下）。端の外の点は入れない
fn first_step(set: &Coset, e: &(Pt, bool), up: bool, params: &Params) -> Option<Rat> {
    let near = e.0.q.clone().or_else(|| (e.0.v.abs() < 1e12).then(|| Rat::try_from(e.0.v).ok()).flatten())?;
    let k = coset::floor(&((near - &set.b) / &set.c));
    let ok = |q: &Rat| -> Option<bool> {
        let o = Pt::rational(q.clone()).cmp(&e.0, params)?;
        Some(o == Ordering::Equal && !e.1 || o == if up { Ordering::Greater } else { Ordering::Less })
    };
    let steps: Vec<Rat> = (-2..=2).map(|j| set.at(&(&k + Int::from(if up { j } else { -j })))).collect();
    for q in steps {
        if ok(&q)? {
            return Some(q);
        }
    }
    None
}

/// 形を部品の並びに。部品で書けない集合（$\mathbb R\setminus\mathbb Q$・$\mathbb Q\setminus\mathbb Z$）は None
pub(super) fn pieces(f: &Form, params: &Params) -> Option<Vec<Piece>> {
    let map = Map::new(&[f], params)?;
    let n = map.node(f)?;
    let no = Node::Not(Box::new(map.node(f)?));
    let at: Vec<bool> = (0..map.cuts.len()).map(|k| map.at_cut(&n, k)).collect::<Option<_>>()?;
    // 様子の変わらない切り目を外して、（左の切り目・右の切り目・様子）に
    let mut runs: Vec<(Option<usize>, Option<usize>, Fill)> = Vec::new();
    for gap in 0..=map.cuts.len() {
        let here = fill(&map, &n, &no, gap)?;
        let right = (gap < map.cuts.len()).then_some(gap);
        if let (Some(last), Some(cut)) = (runs.last_mut(), gap.checked_sub(1)) {
            let even = match &here {
                Fill::Full => at[cut],
                Fill::Grids(v) => at[cut] == map.cuts[cut].q.as_ref().is_some_and(|q| v.iter().any(|c| c.contains(q))),
            };
            if last.2 == here && even {
                last.1 = right;
                continue;
            }
        }
        runs.push((gap.checked_sub(1), right, here));
    }
    let mut out = Vec::new();
    let mut taken = vec![false; at.len()];
    let mut alone = vec![false; at.len()];
    for (lo, hi, _) in &runs {
        for k in [lo, hi].into_iter().flatten() {
            alone[*k] = at[*k];
        }
    }
    for (lo, hi, what) in &runs {
        match what {
            Fill::Full => {
                let end = |k: &Option<usize>| k.map(|k| (map.cuts[k].clone(), !at[k]));
                out.push(Piece::Span(Seg { lo: end(lo), hi: end(hi) }));
                [lo, hi].into_iter().flatten().for_each(|k| taken[*k] = true);
            }
            Fill::Grids(v) => {
                for c in v {
                    let end = |k: &Option<usize>| k.map(|k| (map.cuts[k].clone(), !(at[k] && map.cuts[k].q.as_ref().is_some_and(|q| c.contains(q)))));
                    let on = Seg { lo: end(lo), hi: end(hi) };
                    for (k, e) in [(lo, &on.lo), (hi, &on.hi)] {
                        if let (Some(k), Some((_, false))) = (k, e) {
                            taken[*k] = true;
                        }
                    }
                    if c.dense() {
                        out.push(Piece::Dense { set: c.clone(), on });
                        continue;
                    }
                    let step = |e: &End, up: bool| match e {
                        None => Some(None),
                        Some(e) => first_step(c, e, up, params).map(Some),
                    };
                    let (lo, hi) = (step(&on.lo, true)?, step(&on.hi, false)?);
                    if !matches!((&lo, &hi), (Some(a), Some(b)) if a > b) {
                        out.push(Piece::Steps { set: c.clone(), lo, hi });
                    }
                }
            }
        }
    }
    out.extend((0..at.len()).filter(|&k| alone[k] && !taken[k]).map(|k| Piece::Span(Seg::point(map.cuts[k].clone()))));
    (out.len() <= MANY).then(|| joined(out))
}

/// 続きの点になっている 1 つの点を、等間隔の点につなぐ（$\{0\}\cup\mathbb N$ は 0 から始まる等間隔の点）
fn joined(v: Vec<Piece>) -> Vec<Piece> {
    let (mut steps, mut rest): (Vec<Piece>, Vec<Piece>) = v.into_iter().partition(|p| matches!(p, Piece::Steps { .. }));
    if steps.is_empty() {
        return rest;
    }
    loop {
        let mut changed = false;
        for s in &mut steps {
            let Piece::Steps { set, lo, hi } = s else { continue };
            for (end, step) in [(lo, -set.c.clone()), (hi, set.c.clone())] {
                let Some(e) = end else { continue };
                let next = &*e + &step;
                if let Some(k) = rest.iter().position(|p| p.as_point().is_some_and(|p| p.q.as_ref() == Some(&next))) {
                    rest.remove(k);
                    *e = next;
                    changed = true;
                }
            }
        }
        // 同じ格子の、終わりと初めが続いている 2 つ
        'pair: for i in 0..steps.len() {
            for j in 0..steps.len() {
                let (Piece::Steps { set: a, hi: Some(h), lo }, Piece::Steps { set: b, lo: Some(l), hi }) = (&steps[i], &steps[j]) else { continue };
                if i != j && a == b && h + &a.c == *l {
                    let whole = Piece::Steps { set: a.clone(), lo: lo.clone(), hi: hi.clone() };
                    steps[i] = whole;
                    steps.remove(j);
                    changed = true;
                    break 'pair;
                }
            }
        }
        if !changed {
            break;
        }
    }
    steps.extend(rest);
    steps
}

/// 部品の並びの短い説明。2 つ目は、そのままで文になっているか（偽なら「どちらも」を前に付ける）
pub(super) fn described(v: &[Piece]) -> (String, bool) {
    let range = |lo: &Option<Rat>, hi: &Option<Rat>| match (lo, hi) {
        (None, None) => String::new(),
        (Some(a), None) => format!("、{} 以上", rational_text(a)),
        (None, Some(b)) => format!("、{} 以下", rational_text(b)),
        (Some(a), Some(b)) => format!("、{} から {}", rational_text(a), rational_text(b)),
    };
    let text = match v {
        [] => "空集合".to_string(),
        [Piece::Span(s)] if s.endless() => "実数の全部".into(),
        [Piece::Steps { set, lo, hi }] => format!("等間隔の点（間 {}{}）", rational_text(&set.c), range(lo, hi)),
        v if v.iter().all(|p| matches!(p, Piece::Steps { .. })) => {
            let Piece::Steps { set, .. } = &v[0] else { unreachable!() };
            if v.iter().all(|p| matches!(p, Piece::Steps { set: s, .. } if s.c == set.c)) {
                format!("{} ごとに同じ並びを繰り返す点", rational_text(&set.c))
            } else {
                return ("等間隔の点に分けて比べました".into(), true);
            }
        }
        [Piece::Dense { set, on }] => {
            let part = if on.endless() { "" } else { "の、同じ区間の中" };
            format!("{}{part}", grid_text(set))
        }
        v if v.iter().all(|p| p.as_point().is_some()) => "同じ有限個の点".into(),
        v if v.iter().all(|p| matches!(p, Piece::Span(_))) => "同じ点と区間".into(),
        _ => return ("区間・等間隔の点・分数の格子に分けて比べました".into(), true),
    };
    (text, false)
}

fn grid_text(c: &Coset) -> String {
    use super::Primes;
    let list = |s: &std::collections::BTreeSet<Int>| s.iter().map(Int::to_string).collect::<Vec<_>>().join("・");
    match &c.d {
        Primes::AllBut(s) if s.is_empty() => "有理数の全部".into(),
        Primes::AllBut(s) => format!("分数の格子（分母は {} で割れない数）", list(s)),
        Primes::Only(s) => format!("分数の格子（分母の素因数は {} だけ）", list(s)),
    }
}

// ---------------------------------------------------------------------------
// 部品の和
// ---------------------------------------------------------------------------

fn add_end(a: &End, b: &End, params: &Params) -> Option<End> {
    Some(match (a, b) {
        (Some((p, x)), Some((q, y))) => Some((p.both(q, BinOp::Add, params)?, *x || *y)),
        _ => None,
    })
}

fn add_seg(a: &Seg, b: &Seg, params: &Params) -> Option<Seg> {
    Some(Seg { lo: add_end(&a.lo, &b.lo, params)?, hi: add_end(&a.hi, &b.hi, params)? })
}

/// 有限個の等間隔の点は、1 つずつの点に
fn listed(p: &Piece) -> Option<Option<Vec<Piece>>> {
    let Piece::Steps { set, lo: Some(a), hi: Some(b) } = p else { return Some(None) };
    let n = num::as_int(&((b - a) / &set.c)).and_then(|n| usize::try_from(&n).ok()).filter(|n| *n < MANY)?;
    Some(Some((0..=n).map(|k| Piece::point(a + &set.c * Rat::from(k))).collect()))
}

/// $\{x+y\mid x\in A,\ y\in B\}$
pub(super) fn sum(a: &[Piece], b: &[Piece], params: &Params) -> Option<Vec<Piece>> {
    let open = |v: &[Piece]| -> Option<Vec<Piece>> {
        let mut out = Vec::new();
        for p in v {
            match listed(p)? {
                Some(l) => out.extend(l),
                None => out.push(p.clone()),
            }
        }
        Some(out)
    };
    let (a, b) = (open(a)?, open(b)?);
    if a.len() * b.len() > MANY {
        return None;
    }
    let mut out = Vec::new();
    for p in &a {
        for q in &b {
            out.extend(add(p, q, params)?);
        }
    }
    // 次の和のために、まとめ直しておく
    pieces(&union(&out), params)
}

fn add(p: &Piece, q: &Piece, params: &Params) -> Option<Vec<Piece>> {
    let one = Pt::whole(1);
    if let Some(x) = p.as_point() {
        return Some(vec![q.moved(&one, x, params)?]);
    }
    if let Some(x) = q.as_point() {
        return Some(vec![p.moved(&one, x, params)?]);
    }
    let dense = |s: Coset, on: Seg| if on.endless() || s.dense() { Some(vec![Piece::Dense { set: s, on }]) } else { None };
    Some(match (p, q) {
        (Piece::Span(s), Piece::Span(t)) => vec![Piece::Span(add_seg(s, t, params)?)],
        // 長さのある区間と、詰まった格子
        (Piece::Span(s), Piece::Dense { on, .. }) | (Piece::Dense { on, .. }, Piece::Span(s)) => vec![Piece::Span(add_seg(s, on, params)?)],
        (Piece::Span(s), Piece::Steps { set, lo, hi }) | (Piece::Steps { set, lo, hi }, Piece::Span(s)) => {
            // 隣の区間とつながるか（終わりの無い区間は、いつもつながる）
            let joined = match (&s.lo, &s.hi) {
                (Some((l, x)), Some((h, y))) => {
                    let far = l.both(&Pt::rational(set.c.clone()), BinOp::Add, params)?;
                    match h.cmp(&far, params)? {
                        Ordering::Greater => true,
                        Ordering::Equal => !(*x && *y),
                        Ordering::Less => false,
                    }
                }
                _ => true,
            };
            if !joined {
                return None;
            }
            let end = |q: &Option<Rat>| q.clone().map(|q| (Pt::rational(q), false));
            vec![Piece::Span(add_seg(s, &Seg { lo: end(lo), hi: end(hi) }, params)?)]
        }
        (Piece::Steps { set: s, lo: a, hi: b }, Piece::Steps { set: t, lo: c, hi: d }) => {
            let set = s.sum(t)?;
            match ((a, b), (c, d)) {
                ((Some(a), None), (Some(c), None)) => numerical(&s.c, &t.c, &set, &(a + c), 1)?,
                ((None, Some(b)), (None, Some(d))) => numerical(&s.c, &t.c, &set, &(b + d), -1)?,
                // どちらかが両側に続くか、向きが逆なら、間の最大公約数の倍数の全部
                _ => vec![Piece::Steps { set, lo: None, hi: None }],
            }
        }
        (Piece::Dense { set: s, on: x }, Piece::Dense { set: t, on: y }) => {
            let set = s.sum(t)?;
            // 分ける数が共通の格子の中で動けるので、区間の和の全部に届く
            if !s.d.inter(&t.d).is_empty() || x.endless() && y.endless() {
                dense(set, add_seg(x, y, params)?)?
            } else {
                return None;
            }
        }
        (Piece::Dense { set: s, on }, Piece::Steps { set: t, lo, hi }) | (Piece::Steps { set: t, lo, hi }, Piece::Dense { set: s, on }) => {
            // 等間隔の点を 1 周ずつずらしても、続いている側へは届く
            if !on.endless() && !(lo.is_none() && hi.is_none() && (on.lo.is_none() || on.hi.is_none())) {
                return None;
            }
            dense(s.sum(t)?, Seg::all())?
        }
    })
}

/// $\{a+md+ne\mid m,n\ge0\}$（`sign` が −1 なら下へ）。間の最大公約数の倍数のうち、有限個を除いた全部
fn numerical(d: &Rat, e: &Rat, set: &Coset, from: &Rat, sign: i32) -> Option<Vec<Piece>> {
    let g = gcd(d, e);
    let count = |x: &Rat| num::as_int(&(x / &g)).and_then(|n| i64::try_from(&n).ok());
    let (m, n) = (count(d)?, count(e)?);
    // m·n − m − n より先は全部書ける
    let whole = (m - 1).checked_mul(n - 1).filter(|k| *k <= MANY as i64)?;
    let at = |k: i64| from + &g * Rat::from(k * i64::from(sign));
    let mut out: Vec<Piece> = (0..whole).filter(|k| (0..=k / m).any(|i| (k - i * m) % n == 0)).map(|k| Piece::point(at(k))).collect();
    let start = Some(at(whole));
    out.push(if sign > 0 { Piece::Steps { set: set.clone(), lo: start, hi: None } } else { Piece::Steps { set: set.clone(), lo: None, hi: start } });
    Some(out)
}

/// 符号（全部が正なら 1、負なら −1。0 を含むときは `with_zero` の側に数える）。両方あれば None
pub(super) fn side(p: &Piece) -> Option<(i32, bool)> {
    let of = |q: &Rat| num::sign(q);
    match p {
        Piece::Steps { lo: Some(a), .. } if of(a) >= 0 => Some((1, of(a) == 0)),
        Piece::Steps { hi: Some(b), .. } if of(b) <= 0 => Some((-1, of(b) == 0)),
        Piece::Dense { on: Seg { lo: Some((l, open)), .. }, .. } if l.sign()? >= 0 => Some((1, l.sign()? == 0 && !open)),
        Piece::Dense { on: Seg { hi: Some((h, open)), .. }, .. } if h.sign()? <= 0 => Some((-1, h.sign()? == 0 && !open)),
        _ => None,
    }
}

/// 正の分数の絶対値
pub(super) fn size(q: &Rat) -> Rat {
    q.clone().abs()
}
