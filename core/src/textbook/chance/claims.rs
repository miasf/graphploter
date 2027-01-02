//! 分布を決めていない確率変数の主張: 標準偏差・相関・条件つき平均・絶対値などのある等式と、マルコフ・チェビシェフ・イェンセン・
//! コーシー・シュワルツの不等式。
//!
//! | 行 | 決め方 |
//! |---|---|
//! | $\rho(X,Y)=\frac{\operatorname{Cov}(X,Y)}{\sigma(X)\sigma(Y)}$・$E[E[X\mid Y]]=E[X]$・$V[X]=E[V[X\mid Y]]+V[E[X\mid Y]]$ | 両辺を文字のままそろえる（[`super::expected`]） |
//! | $P(\lvert X-E[X]\rvert\ge a)\le\frac{V[X]}{a^2}$・$\varphi(E[X])\le E[\varphi(X)]$・$\lvert\rho(X,Y)\rvert\le1$ | [`super::bounds`] |
//! | 正しくない式 | 有限個の場合だけの分布で、両辺の値が違うものを見つける（[`super::finite`]） |
//!
//! 条件（上の行か、⇒ の前）: 独立 $X\perp Y$・符号 $X\ge0$・$a>0$・平均などの値の名前 $E[X]=\mu$・$V[X]=\sigma^2$、そのほかの等式。
//! 読めない行が同じ確率変数を使っていれば、偽とは言わない（どの分布でも成り立つ式の「真」は、行が何でも変わらない）

use fieldnum::trees::CollectTree as _;
use std::collections::{BTreeMap, BTreeSet};

use super::bounds::Prover;
use super::expected::{Page, Sample};
use super::finite::{shown, Found, Range, Setting};
use super::laws::{Law, Role};
use super::poly::{Frac, Poly};
use super::tree::{index, number, random, Head, Link, Tree};
use super::{Told, UNSURE};
use crate::exact::num::{rat_of_literal, Rat};
use crate::parser::{BinOp, Expr, Rel};
use crate::textbook::Sheet;
use crate::views::set_of_sets::{bare, matching, name_of, outside, split};

/// 正の数に使う文字
const POSITIVE: [&str; 6] = ["sigma", "lambda", "varepsilon", "epsilon", "delta", "theta"];

/// 読んだ条件
#[derive(Default, Clone)]
pub(super) struct Conditions {
    pub apart: BTreeSet<(String, String)>,
    /// まとめて独立と決めた名前
    pub joint: BTreeSet<String>,
    /// 符号の決まった文字
    pub signs: BTreeMap<String, Range>,
    /// 平均などで決まる文字: 名前・何乗か・式
    pub bound: Vec<(String, u32, Expr)>,
    pub others: Vec<Link>,
    /// 画面に書く条件
    pub told: Vec<String>,
}

/// 確率変数でない、値を決めていない文字に使える名前か
pub(super) fn letter(n: &str) -> bool {
    let head = n.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('_');
    head.len() == 1 && head.starts_with(|c: char| c.is_ascii_lowercase()) && !matches!(head, "e" | "i") || super::super::given_equations::letter(head) || matches!(head, "varepsilon" | "epsilon")
}

/// 文字だけの式なら、その名前
fn alone(e: &Expr) -> Option<&String> {
    if let Expr::Var(n) = e { Some(n).filter(|n| index(n).is_none()) } else { None }
}

/// 確率変数そのものの平均・分散・相関 1 つだけの式か
fn single(e: &Expr, tree: &Tree) -> bool {
    fn bare(e: &Expr) -> bool {
        match e {
            Expr::Var(n) => index(n).is_none(),
            Expr::Bin(BinOp::Mul, a, b) => bare(a) && bare(b),
            Expr::Bin(BinOp::Pow, a, k) => bare(a) && number(k).is_some(),
            _ => false,
        }
    }
    matches!(e, Expr::Var(n) if index(n).and_then(|k| tree.nodes.get(k)).is_some_and(|n| n.given.by.is_empty() && n.parts.iter().all(bare)))
}

fn turned(rel: Rel) -> Rel {
    match rel {
        Rel::Lt => Rel::Gt,
        Rel::Le => Rel::Ge,
        Rel::Gt => Rel::Lt,
        Rel::Ge => Rel::Le,
        Rel::Eq => Rel::Eq,
    }
}

impl Conditions {
    /// 条件 1 つ。読めなければ None
    pub fn add(&mut self, text: &str, tree: &mut Tree) -> Option<()> {
        let t = bare(text);
        // 「X,Y,Z は独立」（declaration_rows.rs が X⟂Y⟂Z に直す）は、まとめての独立
        if t.matches(['⟂', '⊥']).count() > 1 {
            let list = t.split(['⟂', '⊥']).map(|n| name_of(bare(n)).filter(|n| random(n))).collect::<Option<Vec<_>>>()?;
            self.told.push(format!("{} は独立", list.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("・")));
            for (k, a) in list.iter().enumerate() {
                self.apart.extend(list[k + 1..].iter().map(|b| (a.clone(), b.clone())));
            }
            self.joint.extend(list);
            return Some(());
        }
        if let Some((a, b)) = t.split_once(['⟂', '⊥']) {
            let pair = (name_of(bare(a))?, name_of(bare(b))?);
            (random(&pair.0) && random(&pair.1)).then_some(())?;
            self.told.push(format!("{} と {} は独立", crate::expand::screen_name(&pair.0), crate::expand::screen_name(&pair.1)));
            self.apart.insert(pair);
            return Some(());
        }
        if t.contains(['@', '∈', '⦃', '≠']) && !t.contains("@prob(") {
            return None;
        }
        for (a, rel, b) in tree.links(t)? {
            let (a, rel, b) = if alone(&a).is_none() && (alone(&b).is_some() || matches!(b, Expr::Bin(BinOp::Pow, ..))) { (b, turned(rel), a) } else { (a, rel, b) };
            // 符号 X ≥ 0・a > 0・k ≥ 1
            if let (Some(n), Some(v)) = (alone(&a), number(&b)) {
                let range = match rel {
                    Rel::Gt if v >= 0.0 => Some(Range::Positive),
                    Rel::Ge if v > 0.0 => Some(Range::Positive),
                    Rel::Ge if v == 0.0 => Some(Range::AtLeastZero),
                    Rel::Lt if v <= 0.0 => Some(Range::Negative),
                    _ => None,
                };
                if let Some(r) = range {
                    let old = self.signs.insert(n.clone(), r);
                    if old == Some(Range::Positive) {
                        self.signs.insert(n.clone(), Range::Positive);
                    }
                }
                if !(v == 0.0 && range.is_some()) {
                    self.others.push((a.clone(), rel, b.clone()));
                }
                let sign = match rel {
                    Rel::Gt => ">",
                    Rel::Ge => "≥",
                    Rel::Lt => "<",
                    Rel::Le => "≤",
                    Rel::Eq => "=",
                };
                self.told.push(format!("{} {sign} {}", crate::expand::screen_name(n), shown(v)));
                continue;
            }
            // $\mu=E[X]$・$\sigma^2=V[X]$
            if rel == Rel::Eq && tree.deep(&b) && !tree.deep(&a) {
                let (base, power) = match &a {
                    Expr::Bin(BinOp::Pow, n, k) if number(k) == Some(2.0) => (alone(n), 2),
                    a => (alone(a), 1),
                };
                if let Some(n) = base.filter(|n| !random(n) && !self.bound.iter().any(|b| b.0 == **n)) {
                    if power == 2 {
                        self.signs.insert(n.clone(), Range::Positive);
                    }
                    self.bound.push((n.clone(), power, b.clone()));
                    continue;
                }
            }
            if let (Some(x), Some(y)) = (alone(&a), alone(&b)) {
                let sign = if matches!(rel, Rel::Lt | Rel::Gt) { if rel == Rel::Lt { "<" } else { ">" } } else if rel == Rel::Le { "≤" } else if rel == Rel::Ge { "≥" } else { "=" };
                self.told.push(format!("{} {sign} {}", crate::expand::screen_name(x), crate::expand::screen_name(y)));
            }
            self.others.push((a, rel, b));
        }
        Some(())
    }
}

/// 木の中の文字を式に置き換える
pub(super) fn replace(tree: &mut Tree, links: &mut [Link], name: &str, by: &Expr) {
    let swap = |e: &mut Expr| *e = e.substitute(&|n| (n == name).then(|| by.clone()));
    for node in &mut tree.nodes {
        node.parts.iter_mut().chain(&mut node.given.by).for_each(swap);
        node.event.iter_mut().chain(&mut node.given.event).for_each(|(a, _, b)| {
            swap(a);
            swap(b);
        });
    }
    links.iter_mut().for_each(|(a, _, b)| {
        swap(a);
        swap(b);
    });
}

/// 主張の示し方
enum Proof {
    Same,
    Bound(&'static str),
}

struct Case<'a> {
    page: Page<'a>,
    links: &'a [Link],
    others: &'a [Link],
}

impl Case<'_> {
    /// 条件の等式から出るか（イデアルで）
    fn follows(&self, gap: &Poly) -> Option<bool> {
        let mut ps = Vec::new();
        for (a, rel, b) in self.others.iter().filter(|l| l.1 == Rel::Eq) {
            debug_assert!(*rel == Rel::Eq);
            let d = self.page.value(a)?.sub(&self.page.value(b)?)?;
            let d = self.page.tidy(&d.0)?;
            let letters: BTreeSet<String> = d.letters().iter().flat_map(|n| self.page.uses(n)).collect();
            if letters.is_empty() {
                ps.push(d);
                continue;
            }
            // 確率変数どうしの等式 $E[X\mid Y]=E[X]$ は、両辺に 1・Y・Y² を掛けて平均する
            let none = BTreeSet::new();
            ps.push(self.page.mean(&Frac::of(d.clone()), &none)?.0);
            for n in letters {
                let mut by = d.clone();
                for _ in 0..2 {
                    by = self.page.tidy(&by.mul(&Poly::var(&n))?)?;
                    ps.push(self.page.mean(&Frac::of(by.clone()), &none)?.0);
                }
            }
        }
        ps.retain(|p| !p.is_zero());
        if ps.is_empty() {
            return Some(false);
        }
        let mut names = vec!["#t".to_string()];
        names.extend(ps.iter().chain([gap]).flat_map(Poly::letters));
        names.sort();
        names.dedup();
        ps.push(gap.mul(&Poly::var("#t"))?.sub(&Poly::num(Rat::ONE)));
        (names.len() <= 12).then_some(())?;
        super::super::given_equations::apart::<12>(&ps, &names)
    }

    /// 関係 1 つを示す
    fn link(&self, (a, rel, b): &Link) -> Option<Proof> {
        let mut prover = Prover::new(&self.page);
        for (a, _, b) in self.others.iter().filter(|l| l.1 == Rel::Eq) {
            if let Some(p) = self.page.value(a).zip(self.page.value(b)).and_then(|(a, b)| a.sub(&b)).filter(|d| d.1.letters().is_empty()).and_then(|d| self.page.tidy(&d.0)) {
                prover.given(&p);
            }
        }
        let values = self.page.value(a).zip(self.page.value(b));
        if let Some((l, r)) = &values {
            if *rel != Rel::Lt && *rel != Rel::Gt && self.page.same(l, r) == Some(true) {
                return Some(Proof::Same);
            }
            if *rel == Rel::Eq {
                let gap = self.page.tidy(&l.0.mul(&r.1)?.sub(&r.0.mul(&l.1)?))?;
                return (self.follows(&gap) == Some(true)).then_some(Proof::Same);
            }
        }
        let (small, large) = match rel {
            Rel::Le => (a, b),
            Rel::Ge => (b, a),
            _ => return None,
        };
        // P(u ≥ t) ≤ r、または P(u < t) ≥ 1 − r
        for (own, other, flip) in [(small, large, false), (large, small, true)] {
            let Some(node) = (if let Expr::Var(n) = own { index(n).and_then(|k| self.page.tree.nodes.get(k)) } else { None }) else { continue };
            if node.head != Head::Prob || !node.given.by.is_empty() || !node.given.event.is_empty() {
                continue;
            }
            let Some(r) = self.page.value(other) else { continue };
            let mut event = node.event.clone();
            let r = if flip {
                let [(_, rel, _)] = event.as_mut_slice() else { continue };
                *rel = match rel {
                    Rel::Lt => Rel::Ge,
                    Rel::Le => Rel::Gt,
                    Rel::Gt => Rel::Le,
                    Rel::Ge => Rel::Lt,
                    Rel::Eq => continue,
                };
                Frac::of(Poly::num(Rat::ONE)).sub(&r)?
            } else {
                r
            };
            match prover.tail(&event, &r) {
                Some(2) => return Some(Proof::Bound("2 乗の平均で抑えるチェビシェフの不等式")),
                Some(1) => return Some(Proof::Bound("マルコフの不等式")),
                Some(super::bounds::ROOTED) => return Some(Proof::Bound("確率が 1 以下であることと、2 乗の平均で抑えるチェビシェフの不等式")),
                Some(_) => return Some(Proof::Bound("累乗の平均で抑えるマルコフの不等式")),
                None => {}
            }
        }
        if prover.convex(small, large) {
            return Some(Proof::Bound("イェンセンの不等式"));
        }
        let (l, r) = values?;
        let (l, r) = if *rel == Rel::Le { (l, r) } else { (r, l) };
        if let Some(gap) = r.sub(&l).and_then(|g| Some(Frac(self.page.tidy(&g.0)?, self.page.tidy(&g.1)?))) {
            if prover.pointwise(&gap) {
                return Some(Proof::Bound("マルコフの不等式。平均をとる前の量が、どの場合も 0 以上"));
            }
        }
        (prover.at_most(&l, &r) == Some(true)).then_some(Proof::Bound("分散が 0 以上であることと、コーシー・シュワルツの不等式から"))
    }

    fn all(&self) -> Option<Proof> {
        let mut out = Proof::Same;
        for l in self.links {
            if let Proof::Bound(w) = self.link(l)? {
                out = Proof::Bound(w);
            }
        }
        Some(out)
    }
}

/// 読んだ主張
pub(super) struct Question {
    pub tree: Tree,
    pub links: Vec<Link>,
    pub conditions: Conditions,
    pub variables: BTreeSet<String>,
    pub constants: BTreeSet<String>,
    pub values: BTreeMap<String, f64>,
    /// 分布の行の、確率変数と分布の名前・母数の式
    pub laws: BTreeMap<String, (&'static str, Vec<Expr>)>,
    pub sample: Option<Sample>,
    /// 読めない行がある（偽とは言わない）
    pub unread: bool,
    /// 主張の範囲の書き方（「平均・分散のある、どの確率変数 X でも」）
    pub who: String,
    pub scope: String,
    pub notes: String,
    /// 重みがどれも同じ確率空間だけ（データ）。中は、データの個数の文字
    pub data: Option<String>,
}

impl Question {
    fn ranges(&self, assumed: bool) -> (BTreeMap<String, Range>, BTreeMap<String, Range>) {
        let of = |n: &String| {
            if let Some(r) = self.conditions.signs.get(n) {
                return *r;
            }
            if self.data.as_ref() == Some(n) || self.sample.as_ref().is_some_and(|s| s.count == *n) {
                return Range::Natural;
            }
            if POSITIVE.contains(&n.as_str()) || assumed && !self.variables.contains(n) && n != "mu" { Range::Positive } else { Range::Real }
        };
        let random = self.variables.iter().map(|n| (n.clone(), of(n))).collect_tree();
        let fixed = self.constants.iter().filter(|n| !self.conditions.bound.iter().any(|b| b.0 == **n)).map(|n| (n.clone(), of(n))).collect_tree();
        (random, fixed)
    }

    /// 文字のままの計算の用意
    /// 行の確率変数が、全部まとめて独立と決めてあるか
    fn joint(&self) -> bool {
        !self.conditions.joint.is_empty() && self.variables.iter().all(|n| self.conditions.joint.contains(n))
    }

    pub fn page(&self, assumed: bool) -> Option<Page<'_>> {
        let (random, fixed) = self.ranges(assumed);
        let mut page = Page::new(&self.tree);
        page.random = random;
        page.fixed = fixed;
        page.values = self.values.iter().filter_map(|(n, v)| Some((n.clone(), rat_of_literal(*v)?))).collect_tree();
        page.apart = self.conditions.apart.clone();
        page.bound = self.conditions.bound.clone();
        let mut laws = BTreeMap::new();
        for (n, (name, args)) in &self.laws {
            laws.insert(n.clone(), Law::new(name, args.iter().map(|a| page.value(a)).collect::<Option<_>>()?)?);
        }
        // 別々に書いた分布は、まとめて独立
        let drawn: Vec<&String> = laws.keys().collect();
        for (k, x) in drawn.iter().enumerate() {
            for y in &drawn[k + 1..] {
                page.apart.insert(((*x).clone(), (*y).clone()));
            }
        }
        for (name, args) in self.laws.values() {
            // 一様分布の端の向き
            if let ("U", [a, b]) = (*name, args.as_slice()) {
                if let Some(d) = page.value(b).zip(page.value(a)).and_then(|(b, a)| b.sub(&a)).filter(|d| d.1 == Poly::num(Rat::ONE)) {
                    page.positives.push(d.0);
                }
            }
        }
        page.together = !drawn.is_empty() && self.variables.iter().all(|n| laws.contains_key(n)) || self.joint();
        page.laws = laws;
        page.sample = self.sample.clone();
        let more: Vec<Poly> = self.conditions.others.iter().filter_map(|(a, rel, b)| {
            let (low, high) = match rel {
                Rel::Lt => (a, b),
                Rel::Gt => (b, a),
                _ => return None,
            };
            let d = page.value(high)?.sub(&page.value(low)?)?;
            let scale = d.1.letters().is_empty().then(|| d.1.eval(&|_| None)).flatten()?;
            (scale > Rat::ZERO).then_some(d.0)
        }).collect();
        page.positives.extend(more);
        Some(page)
    }

    /// 確率の中に標準偏差があり、標準偏差 0 では意味が変わる主張か
    fn degenerate(&self) -> bool {
        let has = |h: Head| self.tree.nodes.iter().any(|n| n.head == h);
        has(Head::Prob) && has(Head::Dev)
    }

    /// 文字の無い分布だけで、値の道（図・値も出す）が答える主張か。`moving` は ∀ の付いた文字
    pub fn settled(&self, moving: &[String]) -> bool {
        let letterless = |e: &Expr| {
            let mut v = BTreeSet::new();
            self.tree.letters(e, &mut v);
            v.iter().all(|n| self.values.contains_key(n))
        };
        !self.laws.is_empty() && self.sample.is_none() && self.laws.values().all(|l| l.1.iter().all(letterless)) && self.constants.iter().all(|n| moving.contains(n))
    }

    fn prove(&self, assumed: bool) -> Option<Proof> {
        Case { page: self.page(assumed)?, links: &self.links, others: &self.conditions.others }.all()
    }

    /// 分布の決まった確率変数の主張の反例: 母数に値を入れて、両辺の式の値を比べる
    fn differ(&self, assumed: bool) -> Option<Found> {
        let page = self.page(assumed)?;
        let sides: Vec<(Frac, Rel, Frac)> = self.links.iter().map(|(a, r, b)| Some((page.value(a)?, *r, page.value(b)?))).collect::<Option<_>>()?;
        let others: Vec<(Frac, Rel, Frac)> = self.conditions.others.iter().map(|(a, r, b)| Some((page.value(a)?, *r, page.value(b)?))).collect::<Option<_>>()?;
        settings(&page, &|at| {
            let value = |f: &Frac| page.number(f, &|n| at.get(n).copied());
            for (a, r, b) in &others {
                if super::finite::holds(value(a)?, *r, value(b)?) != Some(true) {
                    return None;
                }
            }
            let all: Vec<(f64, Rel, f64)> = sides.iter().map(|(a, r, b)| Some((value(a)?, *r, value(b)?))).collect::<Option<_>>()?;
            let (left, _, right) = all.into_iter().find(|(a, r, b)| super::finite::holds(*a, *r, *b) == Some(false))?;
            Some(Found { told: with(at), left, right, fixed: at.clone() })
        })
    }

    fn search(&self, assumed: bool) -> Option<Found> {
        if !self.laws.is_empty() || self.sample.is_some() {
            return self.differ(assumed);
        }
        let (random, fixed) = self.ranges(assumed);
        Setting { tree: &self.tree, random, fixed, values: self.values.clone(), apart: self.conditions.apart.clone(), bound: self.conditions.bound.clone(), conditions: self.conditions.others.clone(), spread: self.degenerate(), data: self.data.clone(), joint: self.joint() }.search(&self.links)
    }

    /// 答えの種類の文。答えないときは None
    pub fn answer(&self) -> Option<String> {
        let c = &self.conditions;
        // 条件の無い $E[X]=3$・$E[X]=\mu$・$\rho(X,Y)=0$ は、値を与えた行かもしれない
        let fresh = |n: &String| !self.variables.contains(n) && !c.bound.iter().any(|b| b.0 == *n) && !self.laws.values().any(|l| l.1.iter().any(|a| {
            let mut v = Vec::new();
            a.collect_vars(&mut v);
            v.contains(n)
        }));
        let squared = |e: &Expr| if let Expr::Bin(BinOp::Pow, a, k) = e { number(k) == Some(2.0) && alone(a).is_some_and(&fresh) } else { false };
        let given = |e: &Expr| squared(e) || self.laws.is_empty() && self.sample.is_none() && number(e).is_some() || alone(e).is_some_and(&fresh);
        let condition_like = self.data.is_none() && !self.variables.is_empty() && c.told.is_empty() && c.bound.is_empty() && matches!(self.links.as_slice(), [(a, Rel::Eq, b)] if single(a, &self.tree) && given(b) || single(b, &self.tree) && given(a));
        let tied = if c.told.is_empty() { String::new() } else { format!("（条件 {} のもとで）", c.told.join("、")) };
        let truth = |proof: Proof, more: &str| {
            let more = if self.degenerate() { format!("{more}。標準偏差が 0 でないとき") } else { more.to_string() };
            let how = match proof {
                Proof::Same if self.data.is_some() => "Σ を平均で書き直して、両辺を同じ式にそろえました",
                Proof::Same if self.sample.is_some() => "独立で同じ分布の和を、同じ番号になる組に分けて平均しました",
                Proof::Same if !self.laws.is_empty() => "分布の積率の式から",
                Proof::Same => "平均の線形性と条件つき平均の性質で、両辺を同じ式にそろえました",
                Proof::Bound(w) => w,
            };
            Some(format!("成り立つ（真）。{}{tied}（{how}{more}{}）", self.who, self.notes))
        };
        let falsehood = |f: Found| {
            let names = || self.variables.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("、");
            let hint = if self.laws.is_empty() && self.sample.is_none() && self.data.is_none() && self.variables.iter().any(|n| !c.signs.contains_key(n)) && positive_hint(&self.tree, &self.links, c, &self.variables, &self.constants) { format!("。{} が正の値だけを取るなら成り立ちます", names()) } else { String::new() };
            let notes = if self.notes.is_empty() { String::new() } else { format!("（{}）", self.notes.trim_start_matches('。')) };
            Some(format!("成り立たない（偽）。{}{tied}{}反例: {}左辺 {}・右辺 {}{hint}{notes}", self.scope, if self.scope.is_empty() && tied.is_empty() { "" } else { "。" }, if f.fixed.is_empty() && f.told == " の" { String::new() } else { format!("{}とき、", f.told) }, shown(f.left), shown(f.right)))
        };
        let unsure = || Some(UNSURE.to_string());
        if let Some(proof) = self.prove(false) {
            // 念のため、数でも外れないことを見る
            return if self.search(false).is_some() { unsure() } else { truth(proof, "") };
        }
        if self.unread || condition_like {
            return None;
        }
        let order = self.links.iter().any(|l| l.1 != Rel::Eq);
        let free: Vec<String> = self.ranges(false).1.iter().filter(|(_, r)| **r == Range::Real).map(|(n, _)| n.clone()).filter(|n| n != "mu" && !c.signs.contains_key(n)).collect();
        let found = self.search(false);
        // 不等式の a・k は、ふつう正の数
        if order && !free.is_empty() && found.as_ref().is_none_or(|f| free.iter().any(|n| f.fixed.get(n).is_some_and(|v| *v <= 0.0))) {
            let list = free.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("、");
            if let Some(proof) = self.prove(true) {
                return if self.search(true).is_some() { unsure() } else { truth(proof, &format!("。{list} は正の数と読みました")) };
            }
            return self.search(true).map_or_else(unsure, falsehood);
        }
        found.map_or_else(unsure, falsehood)
    }
}

/// 分布の母数 1 文字の動く範囲
fn roles(name: &'static str, args: &[Expr]) -> Vec<(String, Range)> {
    let Some(law) = Law::new(name, args.iter().map(|_| Frac::of(Poly::num(Rat::ONE))).collect()) else { return Vec::new() };
    args.iter()
        .zip(law.roles())
        .filter_map(|(a, role)| {
            let (n, squared) = match a {
                Expr::Bin(BinOp::Pow, n, k) if number(k) == Some(2.0) => (alone(n), true),
                a => (alone(a), false),
            };
            let range = match role {
                Role::Real if !squared => return None,
                Role::Count => Range::Natural,
                _ => Range::Positive,
            };
            Some((n?.clone(), range))
        })
        .collect()
}

/// 反例の文字の値の書き方
pub(super) fn with(at: &BTreeMap<String, f64>) -> String {
    format!("{} の", at.iter().map(|(n, v)| format!("{} = {}", crate::expand::screen_name(n), shown(*v))).collect::<Vec<_>>().join("、"))
}

/// 母数と文字の値を、範囲と分布の決まりに合うように動かす
pub(super) fn settings<T>(page: &Page, test: &dyn Fn(&BTreeMap<String, f64>) -> Option<T>) -> Option<T> {
    let pool = |r: Range| match r {
        Range::Real => [1.0, 2.0, -1.0, 3.0, 0.5],
        Range::AtLeastZero => [1.0, 2.0, 0.0, 3.0, 0.5],
        Range::Positive => [0.5, 2.0, 1.0, 3.0, 0.25],
        Range::Negative => [-1.0, -2.0, -0.5, -3.0, -1.5],
        Range::Natural => [2.0, 3.0, 4.0, 5.0, 1.0],
    };
    let names: Vec<(&String, Range)> = page.fixed.iter().map(|(n, r)| (n, *r)).filter(|n| !page.values.contains_key(n.0)).collect();
    for t in 0..800usize {
        let mut seed = t;
        let mut at = BTreeMap::new();
        for (k, (n, r)) in names.iter().enumerate() {
            at.insert((*n).clone(), pool(*r)[(seed + 2 * k) % 5]);
            seed = seed / 5 + t / 625;
        }
        let fits = page.laws.values().all(|law| {
            let v: Option<Vec<f64>> = law.args.iter().map(|a| page.number(a, &|n| at.get(n).copied())).collect();
            v.is_some_and(|v| law.fits(&v))
        });
        if let Some(found) = fits.then(|| test(&at)).flatten() {
            return Some(found);
        }
        if t + 1 >= 5usize.saturating_pow(names.len() as u32) {
            break;
        }
    }
    None
}

/// 行の文字を、条件・分布・決めた式の行と合わせて読む
pub(super) struct Reading<'a> {
    pub sheet: &'a Sheet<'a>,
    /// 主張の行（一覧から除く）
    pub own: [&'a str; 2],
    pub tree: Tree,
    pub links: Vec<Link>,
    pub conditions: Conditions,
}

impl Reading<'_> {
    fn names(&self) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        for (a, _, b) in &self.links {
            self.tree.letters(a, &mut out);
            self.tree.letters(b, &mut out);
        }
        out
    }

    /// 一覧のほかの行を読んで、主張に
    pub fn question(mut self) -> Option<(Question, Vec<String>)> {
        let others: Vec<&String> = self.sheet.others.iter().filter(|l| !self.own.contains(&l.trim())).collect();
        let mut used: Vec<String> = Vec::new();
        // 関数 $E(p)=\dots$・$V(r)=\dots$ を決めていれば、平均・分散ではない
        let taken = |l: &&String| crate::parser::definition_head(l).is_some_and(|(n, args)| ["E", "V", "P", "rho", "sigma", "Var", "Cov", "Corr"].contains(&n.as_str()) && !args.iter().any(|a| random(a)));
        if others.iter().any(taken) {
            return None;
        }
        // 標本の番号 1 つだけの X_1 は、番号を別に数える X
        let heads: Vec<Sample> = others.iter().filter_map(|l| sampled(&split(l.split_once('∼')?.0, |c| c == ','))).collect();
        for s in &heads {
            let own: Vec<String> = self.names().into_iter().filter(|n| n.strip_prefix(s.letter.as_str()).is_some_and(|r| !r.is_empty() && r.trim_start_matches('_').bytes().all(|b| b.is_ascii_digit()))).collect();
            if let [one] = own.as_slice() {
                replace(&mut self.tree, &mut self.links, one, &Expr::Var(s.letter.clone()));
            }
        }
        // 分布の行
        let mut laws: BTreeMap<String, (&'static str, Vec<Expr>)> = BTreeMap::new();
        let (mut sample, mut unread, mut strange) = (None, false, Vec::new());
        for l in &others {
            let Some((heads, right)) = l.split_once('∼') else { continue };
            let law = super::laws::row(right).and_then(|(name, args)| {
                let args: Vec<Expr> = args.iter().map(|a| self.tree.side(a)).collect::<Option<_>>()?;
                Law::new(name, args.iter().map(|_| Frac::of(Poly::num(Rat::ONE))).collect()).map(|_| (name, args))
            });
            let heads: Vec<&str> = split(heads, |c| c == ',');
            if let Some(s) = sampled(&heads) {
                match law {
                    Some(law) => {
                        laws.insert(s.letter.clone(), law);
                    }
                    None => unread = true,
                }
                sample = Some(s);
                continue;
            }
            for h in heads {
                match (&law, name_of(h)) {
                    (Some(law), Some(n)) => {
                        laws.insert(n, law.clone());
                    }
                    // 組 $(X_1,X_2)\sim N(\dots)$ の中の名前も
                    _ => strange.extend(words(h)),
                }
            }
        }
        // 2 乗で決めた行 $U^2=\frac1{n-1}\sum(X_i-\bar X)^2$
        for l in &others {
            let Some((head, body)) = l.split_once('=') else { continue };
            let Some(n) = head.replace(' ', "").strip_suffix("^(2)").and_then(name_of).filter(|n| random(n) && !laws.contains_key(n)) else { continue };
            if !self.names().contains(&n) {
                continue;
            }
            let by = self.tree.side(body)?;
            let mut inside = BTreeSet::new();
            self.tree.letters(&by, &mut inside);
            if inside.contains(&n) {
                return None;
            }
            let swap = |e: &mut Expr| {
                *e = e.rewrite(&|x| matches!(x, Expr::Bin(BinOp::Pow, a, k) if alone(a) == Some(&n) && number(k) == Some(2.0)).then(|| by.clone()));
            };
            for node in &mut self.tree.nodes {
                node.parts.iter_mut().for_each(swap);
            }
            self.links.iter_mut().for_each(|(a, _, b)| {
                swap(a);
                swap(b);
            });
            used.push(n);
        }
        // 確率変数を式で決めた行 $Z=\frac{X-E[X]}{\sigma(X)}$ は開く
        for _ in 0..4 {
            let seen = self.names();
            let tree = &self.tree;
            let made = others.iter().find_map(|l| {
                let (head, body) = l.split_once('=')?;
                let n = name_of(head).filter(|n| !n.starts_with("bar_") && seen.contains(n) && !laws.contains_key(n))?;
                if !random(&n) {
                    // $\hat p=\frac1n\sum X_i$: 平均の外に確率変数があるものだけ（$\mu=E[X]$ は数）
                    let mut copy = tree.clone();
                    let e = copy.side(body)?;
                    let mut outer = Vec::new();
                    super::tree::names(&e, &mut outer);
                    outer.iter().any(|m| random(m)).then_some(())?;
                }
                Some((n, body.to_string()))
            });
            let Some((n, body)) = made else { break };
            // 25 個の平均のように、個数を数で決めた標本は、値の道へ
            if sample.is_some() && numbered_sum(&body) {
                return None;
            }
            let by = self.tree.side(&body)?;
            let mut inside = BTreeSet::new();
            self.tree.letters(&by, &mut inside);
            // 確率変数から作ったものだけ（集合・行列・データの行は別の道）
            if inside.contains(&n) || !inside.iter().any(|m| random(m)) {
                return None;
            }
            replace(&mut self.tree, &mut self.links, &n, &by);
            used.push(n);
        }
        let seen = self.names();
        let about = |n: &String| seen.contains(n) || sample.as_ref().is_some_and(|s: &Sample| n.trim_start_matches("bar_").starts_with(s.letter.as_str()));
        // 番号の和を使う行に、独立で同じ分布の組が要る
        let mut variables: BTreeSet<String> = seen.iter().filter(|n| random(n)).cloned().collect();
        if let Some(s) = &sample {
            // 標本の番号 1 つの X_1
            for n in variables.clone() {
                if n.strip_prefix(s.letter.as_str()).is_some_and(|r| !r.is_empty() && r.trim_start_matches('_').bytes().all(|b| b.is_ascii_digit())) {
                    if let Some(law) = laws.get(&s.letter).cloned() {
                        laws.insert(n, law);
                    }
                }
            }
            if seen.iter().any(|n| n.starts_with("bar_")) {
                variables.insert(s.letter.clone());
            }
        }
        // 母関数の名前を決めた行は、使う側（transforms.rs）が開いている
        let transform = |l: &str| ["M_(", "G_(", "{varphi}_(", "{phi}_(", "{psi}_(", "{phi_", "{varphi_"].iter().any(|h| l.trim_start().starts_with(h));
        for l in others.iter().filter(|l| !l.contains('∼') && !transform(l)) {
            let words = words(l);
            if !words.iter().any(about) && !["E[", "V[", "@mean", "@var"].iter().any(|w| l.contains(w)) {
                continue;
            }
            let head = l.split_once('=').map(|(h, _)| h.replace(' ', ""));
            if head.as_ref().and_then(|h| name_of(h.strip_suffix("^(2)").unwrap_or(h))).is_some_and(|n| used.contains(&n)) {
                continue;
            }
            // 標本平均の定義
            if let (Some(s), Some(h)) = (&sample, &head) {
                let named = [format!("conj({})", s.letter), format!("{{bar_{}}}", s.letter), format!("{{bar_{}_{}}}", s.letter, s.count), format!("conj({}_({}))", s.letter, s.count)].contains(h);
                if named && average_row(l, s) {
                    used.push(s.letter.clone());
                    continue;
                }
                // 25 個の平均のように、個数を数で決めた行は、値の道へ
                if named {
                    return None;
                }
            }
            let keep = self.tree.clone();
            if self.conditions.add(l, &mut self.tree).is_some() {
                used.extend(words.into_iter().filter(|n| seen.contains(n) || random(n)));
            } else {
                self.tree = keep;
                unread = true;
            }
        }
        let mut all = seen.clone();
        for e in self.conditions.bound.iter().map(|b| &b.2).chain(self.conditions.others.iter().flat_map(|(a, _, b)| [a, b])) {
            self.tree.letters(e, &mut all);
        }
        variables.extend(all.iter().filter(|n| random(n)).cloned());
        // 母数 1 文字の範囲（使わない分布の行からも）
        for (name, args) in laws.values() {
            for (n, r) in roles(name, args) {
                self.conditions.signs.entry(n).or_insert(r);
            }
        }
        laws.retain(|n, _| variables.contains(n));
        for a in laws.values().flat_map(|l| &l.1) {
            self.tree.letters(a, &mut all);
        }
        if laws.values().flat_map(|l| &l.1).any(|a| {
            let mut v = BTreeSet::new();
            self.tree.letters(a, &mut v);
            v.iter().any(|n| random(n))
        }) {
            return None;
        }
        used.extend(laws.keys().cloned());
        let made = |l: &&String| {
            let t = l.replace(' ', "");
            let given = !self.conditions.told.is_empty() || !self.conditions.bound.is_empty();
            // 密度・確率の行は、もう `@givenlaw(…,X,x,式)` に直してある（views/random/given）
            (["f_(", "F_(", "p_("].iter().any(|h| t.starts_with(h)) && l.contains('=') || t.starts_with("@givenlaw(") || !given && t.starts_with("@prob(@cases(1,") && l.contains('=')) && t.split(|c: char| !c.is_alphanumeric()).any(|n| variables.contains(n))
        };
        if strange.iter().any(|n| variables.contains(n)) || others.iter().filter(|l| !l.contains('∼')).any(made) {
            return None;
        }
        unread |= strange.iter().any(|n| variables.contains(n)) || !laws.is_empty() && variables.iter().any(|n| !laws.contains_key(n));
        let params = self.sheet.params;
        let values: BTreeMap<String, f64> = all.iter().filter_map(|n| params.get(n).filter(|v| v.im == 0.0).map(|v| (n.clone(), v.re))).collect_tree();
        if variables.len() > 4 || variables.iter().any(|n| params.contains_key(n)) || ["E", "V", "P"].iter().any(|n| params.contains_key(*n) || crate::expand::is_defined(n)) {
            return None;
        }
        // 確率微分方程式 $dX_t=\dots$ の行
        if others.iter().any(|l| l.trim_start().strip_prefix('d').is_some_and(|r| r.starts_with(|c: char| c.is_ascii_uppercase()))) {
            return None;
        }
        // 番号の和の文字
        let sample = sample.filter(|s| variables.contains(&s.letter));
        if let Some(s) = &sample {
            all.insert(s.count.clone());
        }
        let constants: BTreeSet<String> = all.iter().filter(|n| !random(n) && !values.contains_key(*n) && !n.starts_with("bar_")).cloned().collect();
        // 分布の母数に無い μ・σ は、平均・標準偏差の名前（値の道が読む）
        if !laws.is_empty() && sample.is_none() && self.own[0].contains("@prob(") && ["mu", "sigma"].iter().any(|n| constants.contains(*n) && !self.conditions.bound.iter().any(|b| b.0 == *n) && !laws.values().flat_map(|l| &l.1).any(|a| {
            let mut v = BTreeSet::new();
            self.tree.letters(a, &mut v);
            v.contains(*n)
        })) {
            return None;
        }
        let elsewhere = |n: &String| crate::expand::is_defined(n) && !self.conditions.bound.iter().any(|b| b.0 == *n);
        if constants.iter().any(|n| !letter(n) || elsewhere(n)) || constants.len() > 6 {
            return None;
        }
        // 座標の文字は、比べる値のときだけ（$y=E[X]$ は図の式）
        {
            let mut outer = BTreeSet::new();
            let plain = |e: &Expr, out: &mut BTreeSet<String>| {
                let mut v = Vec::new();
                e.collect_vars(&mut v);
                out.extend(v);
            };
            self.links.iter().for_each(|(a, _, b)| {
                plain(a, &mut outer);
                plain(b, &mut outer);
            });
            for node in self.tree.nodes.iter().filter(|n| !matches!(n.head, Head::Prob | Head::Density)) {
                node.parts.iter().for_each(|p| plain(p, &mut outer));
            }
            if outer.iter().any(|n| crate::equation::coord_index(n).is_some()) && !self.tree.nodes.iter().any(|n| matches!(n.head, Head::Prob | Head::Density)) {
                return None;
            }
        }
        // $P(a<X\le b)$ は a < b のとき
        if self.conditions.told.is_empty() {
            let ends = self.tree.nodes.iter().filter(|n| n.head == Head::Prob).find_map(|n| match n.event.as_slice() {
                [(a, Rel::Lt | Rel::Le, x), (y, Rel::Lt | Rel::Le, b)] if x == y && alone(a).is_some_and(|n| !random(n)) && alone(b).is_some_and(|n| !random(n)) => Some((a.clone(), b.clone())),
                _ => None,
            });
            if let Some((a, b)) = ends {
                self.conditions.told.push(format!("{} < {}", alone(&a).map_or(String::new(), |n| crate::expand::screen_name(n)), alone(&b).map_or(String::new(), |n| crate::expand::screen_name(n))));
                self.conditions.others.push((a, Rel::Lt, b));
            }
        }
        // 確率変数が 1 つの確率の文の μ・σ は、その平均と標準偏差
        let mut notes = String::new();
        let chance = self.tree.nodes.iter().any(|n| n.head == Head::Prob);
        if let (true, [x]) = (chance && laws.is_empty() && !unread, variables.iter().collect::<Vec<_>>().as_slice()) {
            for (n, head, what) in [("mu", Head::Mean, "平均"), ("sigma", Head::Dev, "標準偏差")] {
                if constants.contains(n) && !self.conditions.bound.iter().any(|b| b.0 == n) {
                    self.tree.nodes.push(super::tree::Node { head, parts: vec![Expr::Var((*x).clone())], event: Vec::new(), given: Default::default() });
                    self.conditions.bound.push((n.into(), 1, super::tree::point(self.tree.nodes.len() - 1)));
                    notes += &format!("。{} は {x} の{what}と読みました", crate::expand::screen_name(n));
                }
            }
        }
        let names = |v: &mut dyn Iterator<Item = &String>| v.map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("、");
        let free = names(&mut constants.iter().filter(|n| !self.conditions.bound.iter().any(|b| b.0 == **n)));
        let who = if !laws.is_empty() {
            if free.is_empty() { "この分布で".to_string() } else { format!("母数・文字の範囲の、どの {free} でも") }
        } else if variables.is_empty() {
            "どの値でも".to_string()
        } else {
            format!("平均・分散のある、どの確率変数 {} でも", names(&mut variables.iter()))
        };
        let scope = if variables.is_empty() || !laws.is_empty() { "" } else { "どの確率変数でも成り立つわけではありません" };
        Some((Question { tree: self.tree, links: self.links, conditions: self.conditions, variables, constants, values, laws, sample, unread, who, scope: scope.into(), notes, data: None }, used))
    }
}

/// 行に出てくる名前（字句に分けられない行 `X⟂Y` は、文字の並びで）
fn words(l: &str) -> BTreeSet<String> {
    let split = || l.split(|c: char| !c.is_alphanumeric() && c != '_').filter(|w| !w.is_empty()).map(crate::views::unwritten).collect();
    crate::generic::Scan::new(l).filter(|_| !l.contains(['⟂', '⊥'])).map_or_else(split, |s| s.names().into_iter().collect())
}

/// 標本の書き方 `X_1,…,X_(n)`・`X_1,X_2,…`・`X_(k)`
pub(super) fn sampled(heads: &[&str]) -> Option<Sample> {
    let numbered = |t: &str| {
        let t = t.replace(' ', "");
        let (x, i) = t.split_once("_(").and_then(|(x, i)| Some((x.to_string(), i.strip_suffix(')')?.to_string())))?;
        (random(&x) && i.len() == 1 && i.starts_with(|c: char| c.is_ascii_lowercase())).then_some((x, i))
    };
    match heads {
        [one] => numbered(one).map(|(letter, _)| Sample { letter, count: "n".into() }),
        [first, .., last] if heads.iter().any(|h| h.trim() == "…") => {
            let x = name_of(first).filter(|n| random(n))?;
            let letter = x.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('_').to_string();
            match numbered(last) {
                Some((x, count)) if x == letter => Some(Sample { letter, count }),
                None if last.trim() == "…" => Some(Sample { letter, count: "n".into() }),
                _ => None,
            }
        }
        _ => None,
    }
}

/// 終わりの番号が数の和 $\sum_{k=1}^{25}$ があるか
fn numbered_sum(text: &str) -> bool {
    text.match_indices("@sum(").any(|(k, w)| {
        let inside = matching(&text[k + w.len() - 1..]).map(|end| &text[k + w.len()..k + w.len() - 1 + end]);
        inside.and_then(|t| split(t, |c| c == ',').get(2).map(|n| n.trim().parse::<u64>().is_ok())).unwrap_or(false)
    })
}

/// $\bar X=\frac1n\sum_{i=1}^nX_i$ の形の行か
fn average_row(line: &str, s: &Sample) -> bool {
    let Some((_, body)) = line.split_once('=') else { return false };
    let mut tree = Tree::default();
    let Some(e) = tree.side(body) else { return body.replace(' ', "").contains('…') };
    let mut page = Page::new(&tree);
    page.random.insert(s.letter.clone(), Range::Real);
    page.sample = Some(s.clone());
    let bar = Expr::Call(crate::functions::Func::Conj, vec![Expr::Var(s.letter.clone())]);
    page.value(&e).zip(page.value(&bar)).is_some_and(|(a, b)| page.same(&a, &b) == Some(true))
}

pub(super) fn read(line: &str, whole: &str, sheet: &Sheet) -> Told {
    // 確率変数の入った頭があるか、先に文字だけで
    if !["E", "V", "@mean", "@var", "Var", "{var}", "Cov", "{cov}", "sigma", "rho", "Corr", "@prob", "@std", "@cov", "@corr", "{sd}", "{SD}", "{Pr}"].iter().any(|h| [format!("{h}("), format!("{h} ("), format!("{h}["), format!("{h} ["), format!("{h}}}")].iter().any(|w| line.contains(w))) {
        return None;
    }
    // 名前を決める行 $f(a)=E[X\mid X>a]$
    if crate::generic::Scan::new(line).is_some_and(|s| (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(crate::parser::Tok::Var(n)) if ["f", "g", "h", "u", "F", "G", "H"].contains(&n.as_str())) && s.tok(k + 1) == Some(&crate::parser::Tok::LParen))) {
        return None;
    }
    let mut conditions = Conditions::default();
    let mut moving = Vec::new();
    // 前に書いた ∀a>0・∀k∈ℕ
    let mut body = line.trim();
    while let Some(rest) = body.strip_prefix("@forall") {
        let end = matching(rest)?;
        let (names, set) = rest[1..end].split_once('∈').unwrap_or((&rest[1..end], "ℝ"));
        let range = match set.replace(' ', "").as_str() {
            "ℝ" => Range::Real,
            "(0,∞)" => Range::Positive,
            "[0,∞)" => Range::AtLeastZero,
            "ℕ" | "ℤ∩(0,∞)" | "ℤ∩[1,∞)" => Range::Natural,
            _ => return None,
        };
        let n = name_of(names)?;
        (!random(&n)).then_some(())?;
        conditions.signs.insert(n.clone(), range);
        moving.push(n);
        body = rest[end + 1..].trim();
    }
    let body = bare(body);
    let (before, claim) = match split(body, |c| c == '⇒').as_slice() {
        [c] => (Vec::new(), c.trim().to_string()),
        [p, c] => (split(p, |c| c == '∧' || c == ',').into_iter().map(String::from).collect::<Vec<_>>(), c.trim().to_string()),
        _ => return None,
    };
    if !outside(&claim, |c| "∧∨⇔,;∼".contains(c)).is_empty() {
        return None;
    }
    // 最大・最小・順序統計量は、分布の決まった文字に
    let (claim, made) = super::named::ranked(&claim, sheet).unwrap_or((claim, Vec::new()));
    let mut tree = Tree::default();
    let links = tree.links(&claim)?;
    if tree.nodes.is_empty() {
        return None;
    }
    // 片側が座標 1 文字の $y\le P(X\le x)$ は、領域・曲線
    if links.iter().any(|(a, _, b)| [a, b].iter().any(|e| alone(e).is_some_and(|n| crate::equation::coord_index(n).is_some()))) {
        return None;
    }
    for p in &before {
        conditions.add(p, &mut tree)?;
    }
    let mut lines = sheet.lines.clone();
    lines.extend(made);
    let wide = Sheet::new(sheet.params, &lines, &[whole.to_string()]);
    let (question, used) = Reading { sheet: &wide, own: [line, whole], tree, links, conditions }.question()?;
    // 番号の和は、標本の和だけ
    let summed = |e: &Expr| {
        let found = std::cell::Cell::new(false);
        let _ = e.rewrite(&|x| {
            found.set(found.get() || matches!(x, Expr::Binder { .. } | Expr::Op { .. }));
            None
        });
        found.get()
    };
    if question.sample.is_none() && (question.links.iter().any(|(a, _, b)| summed(a) || summed(b)) || question.tree.nodes.iter().any(|n| n.parts.iter().any(summed))) {
        return None;
    }
    // 確率変数の無い $V(r)=\frac43\pi r^3$・$P(2)=5$ は、関数
    if question.variables.is_empty() && !line.contains('[') || question.settled(&moving) {
        return None;
    }
    Some((question.answer()?, used))
}

/// 確率変数が 0 以上なら成り立つか（偽の説明に添える）
fn positive_hint(tree: &Tree, links: &[Link], conditions: &Conditions, variables: &BTreeSet<String>, constants: &BTreeSet<String>) -> bool {
    if links.iter().all(|l| l.1 == Rel::Eq) {
        return false;
    }
    let mut page = Page::new(tree);
    page.random = variables.iter().map(|n| (n.clone(), Range::Positive)).collect_tree();
    page.fixed = constants.iter().filter(|n| !conditions.bound.iter().any(|b| b.0 == **n)).map(|n| (n.clone(), Range::Positive)).collect_tree();
    page.apart = conditions.apart.clone();
    page.bound = conditions.bound.clone();
    Case { page, links, others: &conditions.others }.all().is_some()
}
