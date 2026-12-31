//! 数直線の位相（文書 26 の SN22）: 数直線の集合の閉包・内部・境界・外部と、部分空間 $Y$ の中での閉包・内部・境界。
//!
//! - 集合を [`State`] に読む: 端で切った数直線（[`Cells`]。切った点が入るか・間のどの種類の数が入るか）に、
//!   点の列（$\{\frac1n\}$・$2\mathbb Z$。[`Thin`]）を足すか引いたもの。端は丸める前の値（[`Num`]）で比べる
//! - 間は「整数・整数でない有理数・無理数」の 3 つの組で持つ（[`Kind`]）。有理数も無理数もどの区間にも詰まっているので、
//!   閉包はどちらかが入る間を閉じたもの、内部は両方が入る間（整数が抜けていれば整数を除く）になる。$\mathbb Q$ と区間が混ざっても正確
//! - 位相の演算・∪・∩・補集合は、どれも [`State`] の中で閉じている。答えは [`State::set`] で、今までの道が読める集合（区間・点・$\mathbb Z$ との共通部分）に戻す。
//!   だから、名前を付ける・∈・∪・λ・⊆ は今までの道がそのまま使える
//! - 数直線の全体で解けない集合（$\sin x>0$）は、見えている範囲（点の所属なら、その点のまわり）の中だけで決める（[`Scope`]）
//! - 相対位相は書き直し（解析器の `@relcl(Y) A` など。[`relative`]）: $\operatorname{cl}_YA=\overline{A\cap Y}\cap Y$・$\operatorname{int}_YA=Y\setminus\overline{Y\setminus A}$。
//!   平面の集合でも、同じ式を今までの境界の道（`boundary.rs`）が描く
//! - テストは `core/tests/set_line_topology.rs`

use std::cell::RefCell;
use std::cmp::Ordering;
use std::rc::Rc;

use super::setmath::convex::Num;
use super::setmath::shape::{self, Seg};
use crate::belongs::Answer;
use crate::eval::Params;
use crate::expand::Def;
use crate::functions::Func;
use crate::line_set::Span;
use crate::parser::{BinOp, Constant, Expr, Formula, SetE};

/// 定義をたどる深さ
const DEEP: usize = 64;
/// 点の列を、番号の余りで分けて極限を見る数
const PARTS: usize = 8;

const UNKNOWN: &str = "数値では決められません";

fn undecided(why: &str) -> String {
    format!("{UNKNOWN}（{why}）")
}

// ---------------------------------------------------------------------------
// 数の種類と、切った数直線
// ---------------------------------------------------------------------------

/// 間に入る数の種類
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Kind {
    whole: bool,
    /// 整数でない有理数
    rational: bool,
    irrational: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Rank {
    Whole,
    Rational,
    Irrational,
}

const ALL: Kind = Kind { whole: true, rational: true, irrational: true };
const NONE: Kind = Kind { whole: false, rational: false, irrational: false };
const WHOLE: Kind = Kind { whole: true, ..NONE };

impl Kind {
    /// 全部の数で同じなら、その真偽
    fn uniform(self) -> Option<bool> {
        if self == ALL { Some(true) } else if self == NONE { Some(false) } else { None }
    }

    /// 間に詰まっているか（閉包が間の全部になる）
    fn dense(self) -> bool {
        self.rational || self.irrational
    }

    /// 整数のほかは全部入るか
    fn full(self) -> bool {
        self.rational && self.irrational
    }

    fn zip(self, o: Kind, f: fn(bool, bool) -> bool) -> Kind {
        Kind { whole: f(self.whole, o.whole), rational: f(self.rational, o.rational), irrational: f(self.irrational, o.irrational) }
    }

    fn has(self, r: Rank) -> bool {
        match r {
            Rank::Whole => self.whole,
            Rank::Rational => self.rational,
            Rank::Irrational => self.irrational,
        }
    }

    /// 数 c が入るか（種類で違うのに、c の種類が決められなければ None）
    fn holds(self, c: &Num) -> Option<bool> {
        self.uniform().or_else(|| rank(c).map(|r| self.has(r)))
    }
}

/// 数の種類（式の形と定理から。決められなければ None）
fn rank(c: &Num) -> Option<Rank> {
    let e = c.expr();
    if let Expr::Num(v) = e {
        return if v.fract() == 0.0 { Some(Rank::Whole) } else { (!crate::belongs::is_rounded(v)).then_some(Rank::Rational) };
    }
    match crate::belongs::rational(&e)?.ok()? {
        false => Some(Rank::Irrational),
        // 整数なら、式は整数にそろえてある（[`Num::new`]）
        true if c.q.is_some() || (c.v - c.v.round()).abs() > 1e-9 => Some(Rank::Rational),
        true => None,
    }
}

const RANK_UNKNOWN: &str = "端の数が有理数かどうかが、式からは分かりません";

/// 端で切った数直線。間 k は点 k − 1 と点 k の間（両端は ±∞）
#[derive(Debug, Clone)]
struct Cells {
    cuts: Vec<Num>,
    at: Vec<bool>,
    gaps: Vec<Kind>,
}

impl Cells {
    fn uniform(k: Kind) -> Cells {
        Cells { cuts: Vec::new(), at: Vec::new(), gaps: vec![k] }
    }

    fn of_segs(segs: Vec<Seg>) -> Cells {
        let mut c = Cells::uniform(NONE);
        for s in shape::merged(segs) {
            let n = c.gaps.len() - 1;
            match &s.lo {
                None => c.gaps[0] = ALL,
                // [0, 1) ∪ (1, 2] の 1
                Some((v, _)) if c.cuts.last().is_some_and(|l| l.cmp(v) == Ordering::Equal) => c.gaps[n] = ALL,
                Some((v, open)) => {
                    c.cuts.push(v.clone());
                    c.at.push(!open);
                    c.gaps.push(if s.as_point().is_some() { NONE } else { ALL });
                }
            }
            if let (Some((v, open)), None) = (&s.hi, s.as_point()) {
                c.cuts.push(v.clone());
                c.at.push(!open);
                c.gaps.push(NONE);
            }
        }
        c
    }

    /// 種類ごとの区間の並びから
    fn of_classes(parts: &[Vec<Seg>; 3]) -> Result<Cells, String> {
        let [w, q, r] = parts.clone().map(Cells::of_segs);
        let only = |k: Kind| Cells::uniform(k);
        let and = |a: &Cells, k: Kind| a.zip(&only(k), |a, b| a && b);
        let or = |a: &Cells, b: &Cells| a.zip(b, |a, b| a || b);
        // 3 つの組で同じ集合（ふつうの集合）は、端の数の種類を見ないで済む
        let same = |a: &Cells, b: &Cells| a.at == b.at && a.gaps == b.gaps && a.cuts.iter().zip(&b.cuts).all(|(x, y)| x.cmp(y) == Ordering::Equal);
        if same(&w, &q) && same(&q, &r) {
            return Ok(w);
        }
        let dense = if same(&q, &r) { and(&q, Kind { whole: false, ..ALL })? } else { or(&and(&q, Kind { rational: true, ..NONE })?, &and(&r, Kind { irrational: true, ..NONE })?)? };
        or(&and(&w, WHOLE)?, &dense)
    }

    fn is_empty(&self) -> bool {
        !self.at.contains(&true) && self.gaps.iter().all(|g| *g == NONE)
    }

    /// 離れた点だけか
    fn scattered(&self) -> bool {
        self.gaps.iter().all(|g| *g == NONE)
    }

    fn zip(&self, o: &Cells, f: fn(bool, bool) -> bool) -> Result<Cells, String> {
        let mut out = Cells { cuts: Vec::new(), at: Vec::new(), gaps: vec![self.gaps[0].zip(o.gaps[0], f)] };
        let (mut i, mut j) = (0, 0);
        while i < self.cuts.len() || j < o.cuts.len() {
            let order = match (self.cuts.get(i), o.cuts.get(j)) {
                (Some(a), Some(b)) => a.cmp(b),
                (Some(_), None) => Ordering::Less,
                _ => Ordering::Greater,
            };
            let c = if order == Ordering::Greater { &o.cuts[j] } else { &self.cuts[i] };
            let a = if order == Ordering::Greater { self.gaps[i].holds(c) } else { Some(self.at[i]) };
            let b = if order == Ordering::Less { o.gaps[j].holds(c) } else { Some(o.at[j]) };
            // 片方が決まらなくても、もう片方だけで決まることがある
            let at = match (a, b) {
                (Some(a), Some(b)) => Some(f(a, b)),
                (Some(a), None) => (f(a, true) == f(a, false)).then(|| f(a, true)),
                (None, Some(b)) => (f(true, b) == f(false, b)).then(|| f(true, b)),
                (None, None) => None,
            };
            out.cuts.push(c.clone());
            out.at.push(at.ok_or_else(|| undecided(RANK_UNKNOWN))?);
            i += usize::from(order != Ordering::Greater);
            j += usize::from(order != Ordering::Less);
            out.gaps.push(self.gaps[i].zip(o.gaps[j], f));
        }
        Ok(out.tidy())
    }

    /// 左右と点で様子の変わらない切り目を外す
    fn tidy(self) -> Cells {
        let mut out = Cells { cuts: Vec::new(), at: Vec::new(), gaps: vec![self.gaps[0]] };
        for (k, (c, at)) in self.cuts.into_iter().zip(self.at).enumerate() {
            let (left, right) = (out.gaps[out.gaps.len() - 1], self.gaps[k + 1]);
            if left == right && left.holds(&c) == Some(at) {
                continue;
            }
            out.cuts.push(c);
            out.at.push(at);
            out.gaps.push(right);
        }
        out
    }

    fn complement(&self) -> Cells {
        Cells {
            cuts: self.cuts.clone(),
            at: self.at.iter().map(|a| !a).collect(),
            gaps: self.gaps.iter().map(|g| Kind { whole: !g.whole, rational: !g.rational, irrational: !g.irrational }).collect(),
        }
    }

    /// 両端が ±∞ へ行かないか
    fn bounded(&self) -> bool {
        self.gaps.first() == Some(&NONE) && self.gaps.last() == Some(&NONE)
    }

    fn closure(&self) -> Cells {
        let gaps: Vec<Kind> = self.gaps.iter().map(|g| if g.dense() { ALL } else { *g }).collect();
        let at = self.at.iter().enumerate().map(|(k, a)| *a || gaps[k].dense() || gaps[k + 1].dense()).collect();
        Cells { cuts: self.cuts.clone(), at, gaps }.tidy()
    }

    fn interior(&self) -> Cells {
        let gaps: Vec<Kind> = self.gaps.iter().map(|g| if g.full() { *g } else { NONE }).collect();
        let at = self.at.iter().enumerate().map(|(k, a)| *a && gaps[k].full() && gaps[k + 1].full()).collect();
        Cells { cuts: self.cuts.clone(), at, gaps }.tidy()
    }

    /// 点 v の切り目を（無ければ作って）、入る・入らないにする
    fn put(&mut self, v: &Num, inside: bool) {
        let k = self.cuts.iter().position(|c| c.cmp(v) != Ordering::Less).unwrap_or(self.cuts.len());
        if self.cuts.get(k).is_some_and(|c| c.cmp(v) == Ordering::Equal) {
            self.at[k] = inside;
            return;
        }
        self.cuts.insert(k, v.clone());
        self.at.insert(k, inside);
        self.gaps.insert(k, self.gaps[k]);
    }

    /// 点 v のすぐ下・すぐ上の間
    fn beside(&self, v: &Num) -> (Kind, Kind) {
        let k = self.cuts.iter().position(|c| c.cmp(v) != Ordering::Less).unwrap_or(self.cuts.len());
        let on = self.cuts.get(k).is_some_and(|c| c.cmp(v) == Ordering::Equal);
        (self.gaps[k], self.gaps[k + usize::from(on)])
    }

    /// 間 k を、端の点（その種類の数として入るもの）も入れた区間に
    fn seg(&self, k: usize, kind: Kind) -> Seg {
        let end = |c: Option<usize>| c.map(|c| (self.cuts[c].clone(), !(self.at[c] && (kind == ALL || kind.holds(&self.cuts[c]) == Some(true)))));
        Seg { lo: end(k.checked_sub(1)), hi: end((k < self.cuts.len()).then_some(k)) }
    }

    fn set(&self) -> SetE {
        let mut plain: Vec<Seg> = (0..self.cuts.len()).filter(|&k| self.at[k]).map(|k| Seg::point(self.cuts[k].clone())).collect();
        let mut parts = Vec::new();
        plain.extend((0..self.gaps.len()).filter(|&k| self.gaps[k] == ALL).map(|k| self.seg(k, ALL)));
        let numbers = |c: char| Box::new(SetE::Numbers(c));
        let mut kinds: Vec<Kind> = self.gaps.iter().copied().filter(|g| g.uniform().is_none()).collect();
        kinds.sort_by_key(|k| (k.whole, k.rational, k.irrational));
        kinds.dedup();
        for kind in kinds {
            let segs: Vec<Seg> = (0..self.gaps.len()).filter(|&k| self.gaps[k] == kind).map(|k| self.seg(k, kind)).collect();
            // その種類の数として書いた点は、書き並べない
            plain.retain(|p| {
                p.as_point().is_none_or(|v| !segs.iter().any(|s| [&s.lo, &s.hi].into_iter().flatten().any(|(e, open)| !open && e.cmp(v) == Ordering::Equal)))
            });
            let everywhere = matches!(segs.as_slice(), [Seg { lo: None, hi: None }]);
            let on = shape::line_set(segs);
            let meet = |s: Box<SetE>| if everywhere { *s } else { SetE::Inter(s, Box::new(on.clone())) };
            let less = |s: Box<SetE>| SetE::Diff(Box::new(on.clone()), s);
            let fractions = || Box::new(SetE::Diff(numbers('ℚ'), numbers('ℤ')));
            parts.push(match (kind.whole, kind.rational, kind.irrational) {
                (true, false, false) => meet(numbers('ℤ')),
                (true, true, false) => meet(numbers('ℚ')),
                (false, true, false) => meet(fractions()),
                (false, true, true) => less(numbers('ℤ')),
                (false, false, true) => less(numbers('ℚ')),
                _ => less(fractions()),
            });
        }
        let plain = shape::line_set(plain);
        if parts.is_empty() || plain != SetE::Empty {
            parts.insert(0, plain);
        }
        shape::union(parts)
    }
}

// ---------------------------------------------------------------------------
// 点の列を足した集合
// ---------------------------------------------------------------------------

/// 点の列の集まる先
#[derive(Debug, Clone)]
struct Limit {
    at: Num,
    /// 下から・上から近づく項があるか
    below: bool,
    above: bool,
}

/// 離れた点の並び（集まる先 `limits` のほかでは、どの点のまわりにも有限個）
#[derive(Debug, Clone)]
struct Thin {
    set: SetE,
    limits: Vec<Limit>,
    /// 有界か（式から分からなければ None）
    bounded: Option<bool>,
}

impl Thin {
    fn has(&self, c: &Num) -> Result<bool, String> {
        match crate::claim::line::belongs(&c.expr(), &self.set, &crate::expand::sliders()) {
            Some((Answer::Yes, _)) => Ok(true),
            Some((Answer::No, _)) => Ok(false),
            // $1\in\{(-1)^n(1+\frac1n)\mid n\in\mathbb N\}$ のように、番号の偶奇で決まるものは、文の全部の道で
            _ => crate::judge::truth(&Formula::In(c.expr(), self.set.clone()), &crate::expand::sliders())
                .ok_or_else(|| undecided("点の列に、切り目の点が入るかが分かりません")),
        }
    }
}

/// 集合 $(C\cup T)\setminus L$。`thin`（$T$）と `less`（$L$）の少なくとも片方は空
#[derive(Debug, Clone)]
struct State {
    cells: Cells,
    thin: Vec<Thin>,
    less: Vec<Thin>,
}

const TANGLED: &str = "点の列の重なり方が、式からは分かりません";

impl State {
    fn of(cells: Cells) -> State {
        State { cells, thin: Vec::new(), less: Vec::new() }
    }

    fn plain(&self) -> bool {
        self.thin.is_empty() && self.less.is_empty()
    }

    /// 切り目の点だけの集合から点の列を引いたものは、点ごとに決める
    fn settled(mut self) -> Result<State, String> {
        if !self.less.is_empty() && self.cells.scattered() {
            for (c, at) in self.cells.cuts.iter().zip(&mut self.cells.at) {
                for l in &self.less {
                    *at = *at && !l.has(c)?;
                }
            }
            self.less.clear();
            self.cells = self.cells.tidy();
        }
        if !self.thin.is_empty() && !self.less.is_empty() {
            return Err(undecided(TANGLED));
        }
        Ok(self)
    }

    fn complement(&self) -> State {
        State { cells: self.cells.complement(), thin: self.less.clone(), less: self.thin.clone() }
    }

    fn inter(&self, o: &State) -> Result<State, String> {
        let mut thin = Vec::new();
        for (a, b) in [(self, o), (o, self)] {
            for t in &a.thin {
                thin.extend(restrict(t, b, std::ptr::eq(a, self))?);
            }
        }
        let less = self.less.iter().chain(&o.less).cloned().collect();
        State { cells: self.cells.zip(&o.cells, |a, b| a && b)?, thin, less }.settled()
    }

    fn union(&self, o: &State) -> Result<State, String> {
        if self.less.is_empty() && o.less.is_empty() {
            let thin = self.thin.iter().chain(&o.thin).cloned().collect();
            return Ok(State { cells: self.cells.zip(&o.cells, |a, b| a || b)?, thin, less: Vec::new() });
        }
        Ok(self.complement().inter(&o.complement())?.complement())
    }

    fn diff(&self, o: &State) -> Result<State, String> {
        self.inter(&o.complement())
    }

    fn closure(&self) -> Result<State, String> {
        let mut c = self.cells.clone();
        if !self.less.is_empty() {
            if c.gaps.contains(&WHOLE) {
                return Err(undecided(TANGLED));
            }
            // 引いた列は、詰まった間を変えない。離れた点だけ、引かれたかを見る
            for k in 0..c.cuts.len() {
                if c.at[k] && !c.gaps[k].dense() && !c.gaps[k + 1].dense() {
                    for l in &self.less {
                        c.at[k] = c.at[k] && !l.has(&c.cuts[k])?;
                    }
                }
            }
        }
        let mut c = c.closure();
        for l in self.thin.iter().flat_map(|t| &t.limits) {
            c.put(&l.at, true);
        }
        Ok(State { cells: c.tidy(), thin: self.thin.clone(), less: Vec::new() })
    }

    fn interior(&self) -> Result<State, String> {
        let mut c = self.cells.clone();
        if !self.thin.is_empty() {
            if c.gaps.iter().any(|g| g.full() && !g.whole) {
                return Err(undecided(TANGLED));
            }
            // 足した列が、抜けた点をうめることがある
            for k in 0..c.cuts.len() {
                if !c.at[k] && c.gaps[k].full() && c.gaps[k + 1].full() {
                    for t in &self.thin {
                        c.at[k] = c.at[k] || t.has(&c.cuts[k])?;
                    }
                }
            }
        }
        let mut c = c.interior();
        for l in self.less.iter().flat_map(|t| &t.limits) {
            let (below, above) = c.beside(&l.at);
            // 集合の中から近づく列の先だけが、内部から外れる
            if l.below && below != NONE || l.above && above != NONE {
                c.put(&l.at, false);
            }
        }
        Ok(State { cells: c, thin: Vec::new(), less: self.less.clone() })
    }

    /// 導集合: どの近くにも、その点と違う元がある点。詰まった間とその端、点の列の集まる先（引いた列は、詰まった間を変えない）
    fn derived(&self) -> State {
        let gaps: Vec<Kind> = self.cells.gaps.iter().map(|g| if g.dense() { ALL } else { NONE }).collect();
        let at = (0..self.cells.cuts.len()).map(|k| gaps[k] == ALL || gaps[k + 1] == ALL).collect();
        let mut c = Cells { cuts: self.cells.cuts.clone(), at, gaps };
        for l in self.thin.iter().flat_map(|t| &t.limits) {
            c.put(&l.at, true);
        }
        State::of(c.tidy())
    }

    fn boundary(&self) -> Result<State, String> {
        self.closure()?.diff(&self.interior()?)
    }

    fn set(&self) -> SetE {
        let cells = self.cells.set();
        let list = |v: &[Thin]| shape::union(v.iter().map(|t| t.set.clone()).collect());
        if !self.less.is_empty() {
            return SetE::Diff(Box::new(cells), Box::new(list(&self.less)));
        }
        if self.thin.is_empty() {
            return cells;
        }
        if cells == SetE::Empty { list(&self.thin) } else { SetE::Union(Box::new(cells), Box::new(list(&self.thin))) }
    }
}

/// 点の列 t と集合 b の共通部分。列どうしの共通部分は、`first` のときだけ数える（両側から 2 度足さない）
fn restrict(t: &Thin, b: &State, first: bool) -> Result<Vec<Thin>, String> {
    let mut out = Vec::new();
    if !b.cells.is_empty() {
        let mut here = t.clone();
        if !b.plain_everywhere() {
            here.limits.clear();
            for l in &t.limits {
                let (below, above) = b.cells.beside(&l.at);
                let side = |near: bool, k: Kind| if near { k.uniform().ok_or_else(|| undecided(TANGLED)) } else { Ok(false) };
                let (below, above) = (side(l.below, below)?, side(l.above, above)?);
                if below || above {
                    here.limits.push(Limit { at: l.at.clone(), below, above });
                }
            }
            here.set = SetE::Inter(Box::new(t.set.clone()), Box::new(b.cells.set()));
            here.bounded = (t.bounded == Some(true) || b.cells.bounded()).then_some(true);
        }
        let mut gone = false;
        for l in &b.less {
            if l.set == t.set {
                gone = true;
            } else if l.limits.is_empty() || t.limits.is_empty() {
                here.set = SetE::Diff(Box::new(here.set), Box::new(l.set.clone()));
            } else {
                return Err(undecided(TANGLED));
            }
        }
        if !gone {
            out.push(here);
        }
    }
    if first {
        for u in &b.thin {
            if u.set == t.set {
                out.push(t.clone());
            } else if u.limits.is_empty() || t.limits.is_empty() {
                out.push(Thin { set: SetE::Inter(Box::new(t.set.clone()), Box::new(u.set.clone())), limits: Vec::new(), bounded: (t.bounded == Some(true) || u.bounded == Some(true)).then_some(true) });
            } else {
                return Err(undecided(TANGLED));
            }
        }
    }
    Ok(out)
}

impl State {
    /// 切り目の無い数直線の全部か
    fn plain_everywhere(&self) -> bool {
        self.cells.cuts.is_empty() && self.cells.gaps == [ALL]
    }
}

// ---------------------------------------------------------------------------
// 集合を読む
// ---------------------------------------------------------------------------

/// 調べる範囲
#[derive(Debug, Clone, Copy, PartialEq)]
enum Scope {
    Everywhere,
    /// 全体で解けない条件は、この範囲の中だけで解く
    Within(f64, f64),
}

struct Reader {
    params: Params,
    scope: Scope,
    /// 範囲の中だけで解いた条件があったか
    seen: std::cell::Cell<bool>,
}

fn var(n: &str) -> Expr {
    Expr::Var(n.into())
}

/// 名前 1 つの内包の条件が「v ∈ 集合」の組み合わせだけなら、その集合
fn as_sets(f: &Formula, v: &str) -> Option<SetE> {
    let join = |g: &[Formula], f: fn(Box<SetE>, Box<SetE>) -> SetE| g.iter().map(|g| as_sets(g, v)).collect::<Option<Vec<_>>>()?.into_iter().reduce(|a, b| f(Box::new(a), Box::new(b)));
    Some(match f {
        Formula::In(Expr::Var(w), s) if w == v => s.clone(),
        Formula::Or(g) => join(g, SetE::Union)?,
        Formula::And(g) => join(g, SetE::Inter)?,
        Formula::Not(a) => SetE::Complement(Box::new(as_sets(a, v)?)),
        Formula::False => SetE::Empty,
        _ => return None,
    })
}

/// ⋃・⋂ を開いて、「x ∈ 集合」だけの内包を集合の演算に（$\bigcup_{k=1}^3\{4k^2\}$ は有限集合の和）
pub(super) fn flattened(s: &SetE, params: &Params) -> Option<SetE> {
    let open = super::measure::opened(s, params);
    // 番号を消した数の集合 ℤ ∩ [1, ∞)（文書 34 の NS2）
    if matches!(&open, SetE::Inter(a, _) if matches!(**a, SetE::Numbers('ℤ' | 'ℕ'))) {
        return Some(open);
    }
    let SetE::Builder { point: Expr::Var(v), cond } = open else { return None };
    as_sets(&cond, v.as_str())
}

impl Reader {
    fn state(&self, s: &SetE, depth: usize) -> Result<State, String> {
        if depth > DEEP {
            return Err("集合の定義の入れ子が深すぎます".into());
        }
        let go = |s: &SetE| self.state(s, depth + 1);
        Ok(match s {
            SetE::Empty => State::of(Cells::uniform(NONE)),
            SetE::Named(n) => go(&crate::expand::set_def(n).ok_or_else(|| crate::logic::undefined_set(n))?)?,
            SetE::Numbers('ℝ') => State::of(Cells::uniform(ALL)),
            SetE::Numbers('ℚ') => State::of(Cells::uniform(Kind { irrational: false, ..ALL })),
            SetE::Numbers('ℤ') => State::of(Cells::uniform(WHOLE)),
            SetE::Numbers('ℕ') => State::of(Cells { cuts: vec![Num::whole(1)], at: vec![true], gaps: vec![NONE, WHOLE] }),
            SetE::Union(a, b) => go(a)?.union(&go(b)?)?,
            SetE::Inter(a, b) => go(a)?.inter(&go(b)?)?,
            SetE::Diff(a, b) => go(a)?.diff(&go(b)?)?,
            SetE::SymDiff(a, b) => {
                let (a, b) = (go(a)?, go(b)?);
                a.diff(&b)?.union(&b.diff(&a)?)?
            }
            SetE::Complement(a) => go(a)?.complement(),
            SetE::Closure(a) => go(a)?.closure()?,
            SetE::Interior(a) => go(a)?.interior()?,
            SetE::Boundary(a) => go(a)?.boundary()?,
            SetE::Exterior(a) => go(a)?.closure()?.complement(),
            SetE::Image(f, a) if f == crate::parser::DERIVED => go(a)?.derived(),
            s => self.leaf(s, depth)?,
        })
    }

    /// 区間・有限集合・条件で書いた集合
    fn leaf(&self, s: &SetE, depth: usize) -> Result<State, String> {
        if let SetE::Builder { point: Expr::Var(v), cond } = s {
            if let Some(t) = as_sets(cond, v).filter(|t| t != s) {
                return self.state(&t, depth + 1);
            }
        }
        if s.has_big() {
            let open = super::measure::opened(s, &self.params);
            if open != *s {
                return self.state(&open, depth + 1);
            }
        }
        if let Some(v) = shape::segments(s) {
            return Ok(State::of(Cells::of_segs(v)));
        }
        if let Some(t) = self.listed(s)? {
            return Ok(State { cells: Cells::uniform(NONE), thin: vec![t], less: Vec::new() });
        }
        note_sliders(s, &self.params);
        let dom = |lo: f64, hi: f64| Span::new(lo, hi, false, false);
        let read = |dom: Span| super::measure::classes(s, dom, &self.params);
        let parts = match (read(dom(f64::NEG_INFINITY, f64::INFINITY)), self.scope) {
            (Ok(p), _) => p,
            (Err(_), Scope::Within(lo, hi)) => {
                self.seen.set(true);
                read(dom(lo, hi))?
            }
            (Err(e), _) => return Err(e),
        };
        let segs = parts.map(|v| v.into_iter().map(|(lo, hi)| Seg { lo, hi }).collect());
        Cells::of_classes(&segs).map(State::of)
    }

    /// 番号 1 つで並べた点の列 {f(n) ∣ n ∈ ℕ}・{f(n) ∣ n ∈ ℤ} と、等間隔の点 {x ∣ (x − b)/a ∈ ℤ}。どちらでもなければ None
    fn listed(&self, s: &SetE) -> Result<Option<Thin>, String> {
        let SetE::Builder { point, cond } = s else { return Ok(None) };
        let whole = |s: &SetE| matches!(s, SetE::Numbers('ℤ' | 'ℕ'));
        if let (Expr::Var(v), Formula::In(p, on)) = (point, &**cond) {
            let slope = crate::diff::diff(p, v).ok().filter(|d| !d.uses_var(v)).and_then(|d| super::setmath::number(&d));
            let spaced = whole(on) || matches!(on, SetE::Inter(a, b) if whole(a) && matches!(**b, SetE::Interval { .. }));
            return Ok((spaced && p.uses_var(v) && slope.is_some_and(|d| !d.is_zero())).then(|| Thin { set: s.clone(), limits: Vec::new(), bounded: whole(on).then_some(false) }));
        }
        if matches!(point, Expr::Tuple(_)) {
            return Ok(None);
        }
        let names = crate::bound::names(point, cond, &crate::expand::is_slider);
        let [n] = names.as_slice() else { return Ok(None) };
        let mut parts = Vec::new();
        crate::relation::conjuncts(cond, &mut parts);
        let declared = |c: char| parts.iter().any(|f| matches!(f, Formula::In(Expr::Var(v), SetE::Numbers(d)) if v == n && *d == c));
        let (natural, integer) = (declared('ℕ'), declared('ℤ'));
        if !natural && !integer || !point.uses_var(n) {
            return Ok(None);
        }
        // 1 つの番号を除いても（n ≠ 0）、集まる先は変わらない
        parts.retain(|f| !matches!(f, Formula::Ne(a, b) if [(a, b), (b, a)].iter().any(|(a, b)| **a == var(n) && !b.uses_var(n))));
        let rest = Formula::And(parts);
        let mut ways: Vec<(Expr, i64, i64)> = Vec::new();
        match super::measure::endless_count(n, &rest, &self.params) {
            Some((from, step)) => ways.push((point.clone(), from, step)),
            None if integer => {
                // 両側へ続く番号と、下へ続く番号
                let back = Expr::Neg(Box::new(var(n)));
                let turned = crate::logic::substitute(&rest, &|v: &str| (v == n).then(|| back.clone()));
                let one = |f: Formula| Formula::And(vec![f, Formula::In(var(n), SetE::Numbers('ℕ'))]);
                let up = super::measure::endless_count(n, &one(rest), &self.params);
                let down = super::measure::endless_count(n, &one(plain_signs(turned)), &self.params);
                if up.is_none() && down.is_none() {
                    return Ok(None);
                }
                ways.extend(up.map(|(from, step)| (point.clone(), from, step)));
                ways.extend(down.map(|(from, step)| (point.substitute(&|v: &str| (v == n).then(|| back.clone())), from, step)));
            }
            None => return Ok(None),
        }
        let (mut limits, mut far) = (Vec::new(), false);
        for (f, from, step) in ways {
            let (at, endless) = self.gathering(&f, n, from, step).ok_or_else(|| undecided("点の列の集まる先を求められません"))?;
            limits.extend(at);
            far |= endless;
        }
        Ok(Some(Thin { set: s.clone(), limits, bounded: Some(!far) }))
    }

    /// 番号 n = from, from + step, … の列 f(n) の集まる先（番号の余りごとの極限）と、±∞ へ行く部分があるか。求められなければ None
    fn gathering(&self, f: &Expr, n: &str, from: i64, step: i64) -> Option<(Vec<Limit>, bool)> {
        'parts: for p in 1..=PARTS {
            let mut out: Vec<Limit> = Vec::new();
            let mut far = false;
            for r in 0..p {
                let k = Expr::Bin(BinOp::Add, Box::new(Expr::Bin(BinOp::Mul, Box::new(Expr::Num((step * p as i64) as f64)), Box::new(var(n)))), Box::new(Expr::Num((from + step * r as i64) as f64)));
                let g = steady(&crate::expand::expand(&f.substitute(&|v: &str| (v == n).then(|| k.clone())), &self.params).ok()?, n);
                let to = match super::measure::limit_at_infinity(&g, n, &self.params) {
                    Some(Ok(e)) => e,
                    Some(Err(_)) => {
                        far = true;
                        continue;
                    }
                    None => continue 'parts,
                };
                let at = super::setmath::number(&to)?;
                // どちら側から近づくか。止まった列（同じ値を繰り返す）は、集まる先ではない
                let off = crate::expand::expand(&crate::diff::sub(g, at.expr()), &self.params).ok()?;
                let ms: Vec<f64> = (0..40).map(|k| f64::from(k) * 3.0 + 50.0).collect();
                let p = crate::eval::Program::compile_with(&off, &[n], &self.params).ok()?;
                let mut d = vec![0.0; ms.len()];
                p.eval_batch_real(&[&ms], &mut d);
                let small = 1e-14 * (1.0 + at.v.abs());
                let (above, below) = (d.iter().any(|d| *d > small), d.iter().any(|d| *d < -small));
                if above || below {
                    out.push(Limit { at, below, above });
                } else if off.uses_var(n) && d.iter().any(|d| *d != 0.0) {
                    // 速く縮む列（2^{-n}）は、近い番号で見る
                    let ms: Vec<f64> = (1..12).map(f64::from).collect();
                    let mut d = vec![0.0; ms.len()];
                    p.eval_batch_real(&[&ms], &mut d);
                    out.push(Limit { at, below: d.iter().any(|d| *d < 0.0), above: d.iter().any(|d| *d > 0.0) });
                }
            }
            return Some((out, far));
        }
        None
    }
}

/// −n ∈ ℤ を n ∈ ℤ に（番号の向きを変えた条件）
fn plain_signs(f: Formula) -> Formula {
    match f {
        Formula::And(v) => Formula::And(v.into_iter().map(plain_signs).collect()),
        Formula::In(Expr::Neg(e), SetE::Numbers('ℤ')) => Formula::In(*e, SetE::Numbers('ℤ')),
        f => f,
    }
}

/// 番号 m によらない値になる $(-1)^{2m+r}$・$\sin$・$\cos$ の周期の倍数の所を、数に
fn steady(e: &Expr, m: &str) -> Expr {
    let linear = |e: &Expr| crate::diff::diff(e, m).is_ok_and(|d| !d.uses_var(m));
    e.rewrite(&|x: &Expr| {
        let turns = match x {
            Expr::Bin(BinOp::Pow, b, k) => (**b == Expr::Num(-1.0) || matches!(&**b, Expr::Neg(o) if **o == Expr::Num(1.0))) && k.uses_var(m) && linear(k),
            Expr::Call(Func::Sin | Func::Cos, a) => matches!(a.as_slice(), [a] if a.uses_var(m) && linear(a)) && has_pi(x),
            _ => false,
        };
        if !turns {
            return None;
        }
        let at = |k: f64| x.substitute(&|v: &str| (v == m).then_some(Expr::Num(k)));
        let value = |k: f64| super::setmath::number(&at(k)).map(|n| n.v);
        let first = value(0.0)?;
        (1..8).all(|k| value(f64::from(k)).is_some_and(|v| (v - first).abs() < 1e-12)).then(|| {
            let snapped = [0.0, 1.0, -1.0, 0.5, -0.5].into_iter().find(|s| (first - s).abs() < 1e-12);
            snapped.map_or_else(|| at(0.0), Expr::Num)
        })
    })
}

fn has_pi(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        found.set(found.get() || *x == Expr::Const(Constant::Pi));
        None
    });
    found.get()
}

/// 集合に出るスライダーを「使った」に数える
fn note_sliders(s: &SetE, params: &Params) {
    let mut vars = Vec::new();
    Formula::Set(s.clone()).collect_vars(&mut vars);
    vars.retain(|v| params.contains_key(v));
    crate::expand::note_params(&vars);
}

// ---------------------------------------------------------------------------
// ほかの道から
// ---------------------------------------------------------------------------

/// 位相の演算を（定義の中も）含むか
fn mentions(s: &SetE, depth: usize) -> bool {
    let go = |s: &SetE| mentions(s, depth + 1);
    depth <= DEEP
        && match s {
            SetE::Boundary(_) | SetE::Closure(_) | SetE::Interior(_) | SetE::Exterior(_) => true,
            SetE::Image(f, _) => f == crate::parser::DERIVED,
            SetE::Named(n) => matches!(crate::expand::current_defs().get(n), Some(Def::Set(d)) if go(d)),
            SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => go(a) || go(b),
            SetE::Complement(a) => go(a),
            SetE::Builder { point: Expr::Var(v), cond } => as_sets(cond, v).is_some_and(|s| go(&s)),
            _ => false,
        }
}

/// 位相の演算を含む、数直線の集合か
pub(crate) fn on_line(s: &SetE) -> bool {
    // 空集合の閉包（0 成分）も
    mentions(s, 0) && matches!(crate::logic::arity(s, &crate::expand::set_def), Ok(0 | 1))
}

/// 答えの覚え（行 1 つを描く間）
struct Known {
    defs: Rc<crate::expand::Defs>,
    list: Vec<(SetE, Scope, Result<(State, bool), String>)>,
}

thread_local! {
    static KNOWN: RefCell<Option<Known>> = const { RefCell::new(None) };
}

/// 覚えを捨てる（行を読む前。使ったスライダーを、行ごとに数え直すため）
pub(super) fn forget() {
    KNOWN.with(|k| *k.borrow_mut() = None);
}

/// 集合を読む。2 つ目は、範囲の中だけで決めたか
fn read(s: &SetE, scope: Scope) -> Result<(State, bool), String> {
    // {i² − i ∣ i ∈ (0, 3)} の i は文字（前は虚数単位と読んで、長さ 0 と言っていた）
    let s = &super::set_size::lettered(s.clone());
    let defs = crate::expand::current_defs();
    let found = KNOWN.with(|k| {
        let mut k = k.borrow_mut();
        if !k.as_ref().is_some_and(|k| Rc::ptr_eq(&k.defs, &defs)) {
            *k = Some(Known { defs: defs.clone(), list: Vec::new() });
        }
        k.as_ref().and_then(|k| k.list.iter().find(|a| a.1 == scope && a.0 == *s).map(|a| a.2.clone()))
    });
    if let Some(a) = found {
        return a;
    }
    let r = Reader { params: crate::expand::sliders(), scope, seen: std::cell::Cell::new(false) };
    let out = r.state(s, 0).map(|s| (s, r.seen.get()));
    KNOWN.with(|k| {
        if let Some(k) = k.borrow_mut().as_mut() {
            k.list.push((s.clone(), scope, out.clone()));
        }
    });
    out
}

/// 集合の演算の中の導集合 E′ を、区間と点に直した集合。数直線の集合でない・決まらないものは誤り
pub(crate) fn underived(s: &SetE) -> Result<SetE, String> {
    let go = |s: &SetE| underived(s).map(Box::new);
    Ok(match s {
        SetE::Image(f, _) if f == crate::parser::DERIVED => resolved(s).unwrap_or_else(|| Err("導集合 E′ は、数直線の集合だけ求められます".into()))?,
        SetE::Union(a, b) => SetE::Union(go(a)?, go(b)?),
        SetE::Inter(a, b) => SetE::Inter(go(a)?, go(b)?),
        SetE::Diff(a, b) => SetE::Diff(go(a)?, go(b)?),
        SetE::SymDiff(a, b) => SetE::SymDiff(go(a)?, go(b)?),
        SetE::Complement(a) => SetE::Complement(go(a)?),
        // {x ∣ x ∈ E′}
        SetE::Builder { point: Expr::Var(v), cond } => match as_sets(cond, v) {
            Some(t) if holds_derived(&t) => underived(&t)?,
            _ => s.clone(),
        },
        s => s.clone(),
    })
}

fn holds_derived(s: &SetE) -> bool {
    match s {
        SetE::Image(f, _) => f == crate::parser::DERIVED,
        SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => holds_derived(a) || holds_derived(b),
        SetE::Complement(a) => holds_derived(a),
        _ => false,
    }
}

/// 位相の演算の入った数直線の集合を、区間・点・$\mathbb Z$ の並びに直したもの。数直線の集合でなければ None
pub(crate) fn resolved(s: &SetE) -> Option<Result<SetE, String>> {
    on_line(s).then(|| read(s, Scope::Everywhere).map(|(s, _)| s.set()))
}

/// 点 p の所属を見る集合（[`resolved`]）。数直線の全体で決まらなければ、決まった数 p のまわりだけで
pub(crate) fn resolved_at(p: &Expr, s: &SetE) -> Option<Result<SetE, String>> {
    let whole = resolved(s)?;
    let Err(e) = whole else { return Some(whole) };
    let mut vars = Vec::new();
    p.collect_vars(&mut vars);
    let sliders = crate::expand::sliders();
    let at = if vars.iter().all(|v| sliders.contains_key(v)) { super::setmath::number(p) } else { None };
    Some(match at {
        Some(at) => {
            // 端は、点から離しておく（範囲の端を、集合の端と取り違えない）
            let near = |d: f64| Scope::Within(at.v - d, at.v + d * 1.25);
            read(s, near(1.0)).map(|(s, _)| s.set()).map_err(|_| e)
        }
        None => Err(e),
    })
}

/// 数直線の全体で形の決まった集合の、上の端（`up` でなければ下の端）と、それが集合に入るか。有界でなければ ±∞。
/// 空集合・点の列の混ざる集合・決められない集合は None（上限・下限。文書 33 の TS1）
pub(crate) fn end(s: &SetE, up: bool) -> Option<(f64, bool)> {
    if !matches!(crate::logic::arity(s, &crate::expand::set_def), Ok(1)) {
        return None;
    }
    let (state, seen) = read(s, Scope::Everywhere).ok()?;
    if seen || !state.plain() {
        return None;
    }
    let Cells { cuts, at, gaps } = &state.cells;
    let last = if up { gaps.last() } else { gaps.first() }?;
    if *last != NONE {
        return Some((if up { f64::INFINITY } else { f64::NEG_INFINITY }, false));
    }
    let n = cuts.len();
    (0..n).map(|k| if up { n - 1 - k } else { k }).find_map(|k| {
        let inner = if up { gaps[k] } else { gaps[k + 1] };
        if at[k] {
            Some(Some((cuts[k].v, true)))
        } else if inner.dense() {
            Some(Some((cuts[k].v, false)))
        } else {
            // 整数だけの間の端は、切り目ではない
            (inner != NONE).then_some(None)
        }
    })?
}

/// 行に描くもの
pub(super) struct Shown {
    pub set: SetE,
    /// 見えている範囲の中だけで決めた
    pub seen: bool,
}

/// 行の集合を、`view`（横の範囲）で描く形に
pub(super) fn shown(s: &SetE, view: (f64, f64)) -> Result<Shown, String> {
    read(s, Scope::Everywhere).or_else(|e| {
        let far = 0.125 * (view.1 - view.0) + 1.0;
        read(s, Scope::Within(view.0 - far, view.1 + 1.25 * far)).map_err(|_| e)
    }).map(|(s, seen)| Shown { set: s.set(), seen })
}

// ---------------------------------------------------------------------------
// 説明の文
// ---------------------------------------------------------------------------

/// 開いているか・閉じているか（決められなければ None）
fn openness(s: &State) -> Option<(bool, bool)> {
    if !s.less.is_empty() {
        return None;
    }
    let closed = {
        let rest = s.cells.closure().zip(&s.cells, |a, b| a && !b).ok()?;
        if !rest.scattered() {
            false
        } else {
            let mut missing: Vec<Num> = rest.cuts.iter().zip(&rest.at).filter(|c| *c.1).map(|c| c.0.clone()).collect();
            for l in s.thin.iter().flat_map(|t| &t.limits) {
                let mut one = Cells::uniform(NONE);
                one.put(&l.at, true);
                if !one.zip(&s.cells, |a, b| a && !b).ok()?.is_empty() {
                    missing.push(l.at.clone());
                }
            }
            let mut all = true;
            for c in &missing {
                let mut inside = false;
                for t in &s.thin {
                    inside |= t.has(c).ok()?;
                }
                all &= inside;
            }
            all
        }
    };
    let open = if s.thin.is_empty() {
        s.cells.zip(&s.cells.interior(), |a, b| a && !b).ok()?.is_empty()
    } else if closed || s.cells.scattered() {
        // 番号で並べた列には、点がある。ℝ は開かつ閉な集合に分かれないので、閉じていて ℝ の全部でなければ開いていない
        s.cells.gaps == [ALL]
    } else {
        return None;
    };
    Some((open, closed))
}

/// 数直線の集合の、開・閉・有界・連結（決められないものは None）
#[derive(Debug, Clone, Default)]
pub(crate) struct Traits {
    pub open: Option<bool>,
    pub closed: Option<bool>,
    pub bounded: Option<bool>,
    pub connected: Option<bool>,
    pub empty: bool,
    /// 集合に入らない、閉包の点（閉でない理由）
    pub missing: Option<Num>,
    /// 集合に入るのに、まわりに集合の外の点のある点（開でない理由）
    pub edge: Option<Num>,
    /// 2 つに分ける、集合に入らない点（連結でない理由）
    pub gap: Option<Num>,
}

/// 数直線の全体で決まった集合を、区間・点に直したもの（位相の演算が無くても。決まらなければ None）
pub(crate) fn flat(s: &SetE) -> Option<SetE> {
    match read(s, Scope::Everywhere).ok()? {
        (state, false) if state.plain() => Some(state.set()),
        _ => None,
    }
}

/// 数直線の全体で決まった集合の [`Traits`]。読めなければ理由
pub(crate) fn traits(s: &SetE) -> Result<Traits, String> {
    if !matches!(crate::logic::arity(s, &crate::expand::set_def), Ok(1)) {
        return Err("数直線の集合ではありません".into());
    }
    let (state, _) = read(s, Scope::Everywhere)?;
    let cells = &state.cells;
    let (open, closed) = openness(&state).map_or((None, None), |(a, b)| (Some(a), Some(b)));
    let first = |c: Result<Cells, String>| c.ok().and_then(|c| c.cuts.iter().zip(&c.at).find(|p| *p.1).map(|p| p.0.clone()));
    let plain = state.plain();
    let missing = if plain { first(cells.closure().zip(cells, |a, b| a && !b)) } else {
        // 点の列の集まる先のうち、区間の側にも点の列にも入らないもの
        let mut out = None;
        for l in state.thin.iter().flat_map(|t| &t.limits).filter(|_| closed == Some(false)) {
            let mut one = Cells::uniform(NONE);
            one.put(&l.at, true);
            let beside = one.zip(cells, |a, b| a && !b).is_ok_and(|c| !c.is_empty());
            if beside && state.thin.iter().all(|t| t.has(&l.at) == Ok(false)) {
                out = Some(l.at.clone());
                break;
            }
        }
        out
    };
    let edge = plain.then(|| first(cells.zip(&cells.interior(), |a, b| a && !b))).flatten();
    let bounded = if !state.less.is_empty() {
        cells.bounded().then_some(true)
    } else if !cells.bounded() || state.thin.iter().any(|t| t.bounded == Some(false)) {
        Some(false)
    } else {
        state.thin.iter().all(|t| t.bounded == Some(true)).then_some(true)
    };
    let (mut connected, mut gap) = (None, None);
    if plain {
        // 入る所の、初めから終わりまで切れ目が無いか（間は、全部の数が入るときだけつながる）
        let n = cells.cuts.len();
        let parts: Vec<(bool, bool)> = (0..=2 * n).map(|k| if k % 2 == 0 { (cells.gaps[k / 2] != NONE, cells.gaps[k / 2] == ALL) } else { (cells.at[k / 2], cells.at[k / 2]) }).collect();
        connected = Some(match (parts.iter().position(|p| p.0), parts.iter().rposition(|p| p.0)) {
            (Some(a), Some(b)) if a < b || a % 2 == 0 => {
                gap = (a..=b).find(|k| !parts[*k].0 && k % 2 == 1).map(|k| cells.cuts[k / 2].clone());
                parts[a..=b].iter().all(|p| p.1)
            }
            _ => true,
        });
    } else if state.less.is_empty() && cells.scattered() && state.thin.iter().any(|t| matches!(t.set, SetE::Builder { .. })) {
        // 番号で並べた列の全部は、2 つより多くの離れた点（区間で切ったものは、1 点かもしれないので決めない）
        connected = Some(false);
    }
    Ok(Traits { open, closed, bounded, connected, empty: plain && cells.is_empty(), missing, edge, gap })
}

/// 開閉の言葉
fn worded(open: bool, closed: bool) -> &'static str {
    match (open, closed) {
        (true, true) => "開かつ閉",
        (true, false) => "開",
        (false, true) => "閉",
        _ => "開でも閉でもない",
    }
}

/// 長さ（測度）の文。∞ までの区間があれば ∞
fn length(s: &State) -> Option<String> {
    let mut sum = Num::whole(0);
    for (k, g) in s.cells.gaps.iter().enumerate().filter(|g| g.1.irrational) {
        let (Some(lo), Some(hi)) = (k.checked_sub(1).and_then(|k| s.cells.cuts.get(k)), s.cells.cuts.get(k)) else { return Some("∞".into()) };
        let _ = g;
        sum = sum.add(&hi.sub(lo));
    }
    let short = |e: &Expr| match e {
        Expr::Bin(BinOp::Div, a, b) => match (&**a, &**b) {
            (Expr::Num(a), Expr::Num(b)) if a.abs() < 1e4 && *b < 1e4 => Some(format!("{a}/{b}")),
            _ => None,
        },
        _ => None,
    };
    let decimal = super::table::number_text(sum.v);
    // 1/3 のように小数で終わらないものは、分数で
    let exact = decimal.parse::<f64>().is_ok_and(|d| (d - sum.v).abs() <= 1e-12 * sum.v.abs());
    Some(match short(&sum.expr()) {
        Some(q) if !exact => q,
        _ if exact => decimal,
        _ => format!("≈ {decimal}"),
    })
}

/// $\operatorname{cl}_YA$・$\operatorname{int}_YA$・$\partial_YA$・$\operatorname{ext}_YA$ の書き直し（解析器から）
pub(crate) fn relative(op: &str, y: SetE, a: SetE) -> SetE {
    let b = |s: &SetE| Box::new(s.clone());
    let within = SetE::Inter(Box::new(a.clone()), b(&y));
    let closure = SetE::Inter(Box::new(SetE::Closure(Box::new(within.clone()))), b(&y));
    let outside = || SetE::Closure(Box::new(SetE::Diff(b(&y), b(&a))));
    match op {
        "relcl" => closure,
        "relint" => SetE::Diff(b(&y), Box::new(outside())),
        "relbd" => SetE::Inter(Box::new(closure), Box::new(outside())),
        _ => SetE::Diff(b(&y), Box::new(SetE::Closure(Box::new(within)))),
    }
}

/// [`relative`] が作った形なら、$(A,Y)$
fn relative_parts(s: &SetE) -> Option<(&SetE, &SetE)> {
    match s {
        SetE::Inter(c, y) => match (&**c, &**y) {
            (SetE::Closure(i), y) => match &**i {
                SetE::Inter(a, z) if **z == *y => Some((a, y)),
                _ => None,
            },
            (c @ SetE::Inter(..), SetE::Closure(d)) => {
                let (a, y) = relative_parts(c)?;
                matches!(&**d, SetE::Diff(z, b) if **z == *y && **b == *a).then_some((a, y))
            }
            _ => None,
        },
        SetE::Diff(y, c) => match &**c {
            SetE::Closure(d) => match &**d {
                SetE::Diff(z, a) if z == y => Some((a, y)),
                SetE::Inter(a, z) if z == y => Some((a, y)),
                _ => None,
            },
            _ => None,
        },
        _ => None,
    }
}

/// 文に出す集合（名前か、短い区間。ほかは None）
pub(super) fn name_of(s: &SetE) -> Option<String> {
    match s {
        SetE::Named(n) => Some(super::written(n)),
        SetE::Numbers(c) => Some(c.to_string()),
        SetE::Interval { lo, hi, lo_open, hi_open } => {
            let end = |e: &Expr| super::setmath::number(e).map(|v| if v.v < 0.0 { format!("−{}", super::table::number_text(-v.v)) } else { super::table::number_text(v.v) });
            Some(format!("{}{}, {}{}", if *lo_open { '(' } else { '[' }, end(lo)?, end(hi)?, if *hi_open { ')' } else { ']' }))
        }
        _ => None,
    }
}

/// $A$ は $Y$ の中で開・閉か
fn relative_note(a: &SetE, y: &SetE) -> Option<String> {
    let (sa, sy) = (read(a, Scope::Everywhere).ok()?.0, read(y, Scope::Everywhere).ok()?.0);
    let (nameless_a, nameless_y) = (name_of(a), name_of(y));
    let (an, yn) = (nameless_a.as_deref().unwrap_or("この集合"), nameless_y.as_deref().unwrap_or("この部分空間"));
    let outside = sa.diff(&sy).ok()?;
    if !outside.plain() || !outside.cells.is_empty() {
        return Some(format!("{an} は {yn} に含まれないので、{yn} との共通部分で考えた"));
    }
    let empty = |s: State| (s.plain() && s.cells.is_empty()).then_some(true).or_else(|| s.plain().then_some(false));
    let rest = sy.diff(&sa).ok()?;
    let closed = empty(sa.closure().ok()?.inter(&rest).ok()?)?;
    let open = empty(rest.closure().ok()?.inter(&sa).ok()?)?;
    Some(format!("{an} は {yn} の中で{}", worded(open, closed)))
}

/// 並べる整数の数の上限（これより多い有限集合は、区間と点の文のまま）
const WHOLES: f64 = 100_000.0;

/// 数直線の全体で、有限個の点に正確に決まった集合の要素（小さい順。文書 33 の TI13）。ほかは None
pub(crate) fn elements(s: &SetE) -> Option<Vec<Num>> {
    let (state, false) = read(s, Scope::Everywhere).ok()? else { return None };
    if !state.plain() {
        return None;
    }
    let c = &state.cells;
    let mut out = Vec::new();
    for (k, gap) in c.gaps.iter().enumerate() {
        match *gap {
            NONE => {}
            // 2 つの端の間の整数
            WHOLE => {
                let (lo, hi) = (&c.cuts.get(k.checked_sub(1)?)?, &c.cuts.get(k)?);
                let (from, to) = (above(lo), -above(&hi.neg()));
                if to - from > WHOLES || from.abs().max(to.abs()) > 9e15 {
                    return None;
                }
                let mut n = from;
                while n <= to {
                    out.push(Num::of(n));
                    n += 1.0;
                }
            }
            _ => return None,
        }
        out.extend(c.cuts.get(k).filter(|_| c.at[k]).cloned());
    }
    Some(out)
}

/// 数 v より大きい、最小の整数
fn above(v: &Num) -> f64 {
    let near = v.v.round();
    if v.cmp(&Num::of(near)) == Ordering::Equal { near + 1.0 } else { v.v.ceil() }
}

/// 数直線の全体で決まった集合の、上の端（`up` でなければ下の端）と、それが集合に入るか（文書 33 の TI13）。
/// 有界でない・空・点の列の入る集合は None
pub(crate) fn exact_end(s: &SetE, up: bool) -> Option<(Num, bool)> {
    let (state, false) = read(s, Scope::Everywhere).ok()? else { return None };
    let c = &state.cells;
    let n = c.cuts.len();
    if !state.plain() || n == 0 {
        return None;
    }
    let (outer, k, inner) = if up { (c.gaps[n], n - 1, c.gaps[n - 1]) } else { (c.gaps[0], 0, c.gaps[1]) };
    // 端の内側が整数だけなら、端そのものは上限でない（いちばん外の整数が答え）
    (outer == NONE && (c.at[k] || inner.dense())).then(|| (c.cuts[k].clone(), c.at[k]))
}

const LENGTH: &str = "長さ ";

/// いまの行の説明に [`facts`] の長さがあるか（数直線の全体で、集合が区間と点に正確に決まった）
pub(crate) fn settled() -> bool {
    crate::expand::noted(&|n| n.split('・').any(|p| p.starts_with(LENGTH)))
}

/// 内包の条件に、要素の文字の入った積分があるか（定義した関数の中も）
pub(crate) fn integrated(s: &SetE) -> bool {
    fn has(e: &Expr, names: &[String], depth: usize) -> bool {
        let found = std::cell::Cell::new(false);
        e.rewrite(&|e| {
            let hit = match e {
                // 積分を開いた、値と誤差の見積もりの式（定義した関数 F(x) = ∫ … の中身）
                Expr::Call(Func::Guard, _) => true,
                Expr::Binder { op, args, body, .. } if op == "int" => args.iter().chain([&**body]).any(|a| names.iter().any(|n| a.uses_var(n))),
                Expr::Apply { name, args, .. } if depth < 8 && args.iter().any(|a| names.iter().any(|n| a.uses_var(n))) => crate::expand::function_body(name).is_some_and(|b| {
                    let mut inner = Vec::new();
                    b.collect_vars(&mut inner);
                    has(&b, &inner, depth + 1)
                }),
                _ => false,
            };
            found.set(found.get() || hit);
            None
        });
        found.get()
    }
    let SetE::Builder { point, cond } = s else { return false };
    let names = crate::bound::names(point, cond, &crate::expand::is_slider);
    let found = std::cell::Cell::new(false);
    cond.rewrite_exprs(&|e| {
        found.set(found.get() || has(e, &names, 0));
        None
    });
    found.get()
}

/// 数直線の集合の行に添える文: 開閉と長さ、相対位相なら「A は Y の中で開」
pub(super) fn facts(s: &SetE) -> Vec<String> {
    let mut out = Vec::new();
    if let Some((a, y)) = relative_parts(s) {
        out.extend(relative_note(a, y));
    }
    // 条件に積分のある {x ∣ ∫ e^{−t²} cos(xt) dt > 1} は、端が正確には決まらない。図（近似）は別に描くので、全体を調べる数秒をかけない
    if integrated(s) {
        return out;
    }
    let Ok((state, false)) = read(s, Scope::Everywhere) else { return out };
    let open = openness(&state).map(|(open, closed)| match (open, closed) {
        (true, true) => "ℝ の中で開かつ閉".to_string(),
        (false, false) => "ℝ の中で開でも閉でもない".into(),
        _ => format!("ℝ の{}集合", worded(open, closed)),
    });
    let long = length(&state).map(|l| format!("{LENGTH}{l}"));
    let text: Vec<String> = open.into_iter().chain(long).collect();
    if !text.is_empty() {
        out.push(text.join("・"));
    }
    out
}

// ---------------------------------------------------------------------------
// 文を直す
// ---------------------------------------------------------------------------

/// 今までほかの意味で読んでいた書き方を、`is_set` が集合と言う名前のときだけ位相の演算に:
/// `@diff(Y) A`（$\partial_YA$）は `@relbd(Y) A`、`{mathring_A}` は `A^(°)`。直す所が無ければ None
pub(crate) fn rewritten(text: &str, is_set: &dyn Fn(&str) -> bool) -> Option<String> {
    const PARTIAL: &str = "@diff(";
    const RING: &str = "{mathring_";
    if !text.contains(PARTIAL) && !text.contains(RING) {
        return None;
    }
    let mut out = String::new();
    let mut rest = text;
    let mut changed = false;
    while let Some((at, head, end)) = [(PARTIAL, ')'), (RING, '}')].iter().filter_map(|(h, e)| Some((rest.find(h)?, *h, *e))).min_by_key(|f| f.0) {
        out.push_str(&rest[..at]);
        let inner = &rest[at + head.len()..];
        match inner.find(end) {
            Some(k) if is_set(inner[..k].trim()) => {
                let name = inner[..k].trim();
                out.push_str(&if head == PARTIAL { format!("@relbd({name})") } else { format!("{name}^(°)") });
                rest = &inner[k + end.len_utf8()..];
                changed = true;
            }
            _ => {
                out.push_str(head);
                rest = inner;
            }
        }
    }
    out.push_str(rest);
    changed.then_some(out)
}

/// 定義の行の中の書き方を直す（[`crate::expand::Defs::parse`] から）
pub(crate) fn definitions(lines: Vec<String>, params: &Params) -> Vec<String> {
    if !lines.iter().any(|l| l.contains("@diff(") || l.contains("{mathring_")) {
        return lines;
    }
    let names: Vec<String> = lines
        .iter()
        .filter_map(|l| l.split_once('='))
        .filter(|(_, r)| crate::parser::parse_set(r.trim(), &[]).is_ok_and(|s| !matches!(s, SetE::Named(_))))
        .map(|(l, _)| crate::expand::set_def_name(l))
        .filter(|n| crate::expand::definable(n) && !params.contains_key(n))
        .collect();
    let is_set = |n: &str| names.iter().any(|m| m == n);
    lines.into_iter().map(|l| rewritten(&l, &is_set).unwrap_or(l)).collect()
}
