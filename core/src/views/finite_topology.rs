//! 有限の位相（文書 42 の ST6）: 有限集合 $X$ と開集合の族 $T$ の行から、公理の判定・閉包・内部・境界・連結・連続を、$T$ の中の意味で答える。
//!
//! # 道
//!
//! 1. [`remember`]: 式の一覧から、空間の行 `(X,T)`・`S=(X,T)` と写像の行 `f:(X,S)→(Y,T)` を覚える（`textbook::open` の終わり）
//! 2. [`settle`]: 定義の表ができた後、`@relcl(T) (A)`・`f^(-1)(U)`・`{top}_(X)(B)`・開集合を動く条件の集合 `⦃x∣…∀U∈T…⦄` を、
//!    文字の無い所は**計算した有限集合**に、∀ などの束縛した文字が入る所は**定義の式**（`X∖⋃{U∈T∣U∩A=∅}`）に直す（`finite_topology/settle.rs`）。
//!    だから ∈・∪・個数・名前を付ける行は、有限集合の道がそのまま答える
//! 3. [`shape`]: 空間の行・写像の行・位相の全部 `{Top}(X)` の答えと図
//!
//! - 集合は点の番号のビットで持つ（[`Space`]）。閉包などは、最小の開近傍から計算する。定義の式とは別の道なので、対のテストで照らし合わせる
//! - 族が位相でなければ、閉包などは足りない集合を言って断る
//! - 文字の元 $\{a,b,c\}$（`generic/atoms.rs`）は目印の数で届くので、数の集合と同じに動く
//! - テストは `core/tests/finite_topology.rs`

use std::cell::RefCell;

use super::set_of_sets::{bare, holds_sets, name_of, split, value_of, Item, Set};
use super::{Claim, Known, Row, Shaped};

mod count;
mod draw;
mod groups;
mod maps;
mod settle;
pub(crate) mod words;

pub(crate) use count::{all as tops, alone as tops_of};
pub(crate) use draw::{attach, spaces as figure};
pub(crate) use settle::settle;

/// 点の数の上限（番号のビット）
const POINTS: usize = 60;
/// 開集合の数の上限（公理は 2 つの組すべてで調べる）
const OPENS: usize = 4096;

/// 有限集合と、部分集合の族
#[derive(Debug, Clone)]
pub(crate) struct Space {
    pub points: Vec<Item>,
    pub names: Vec<String>,
    pub sets: Vec<u64>,
}

/// $T$ の中の演算
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Op {
    Closure,
    Interior,
    Boundary,
    Exterior,
    Derived,
}

impl Space {
    /// 台と族の値から
    pub fn new(x: &Set, t: &Set) -> Result<Space, String> {
        let points = points_of(x)?;
        let count = t.count().ok_or("集合の族は、有限個の集合を並べたものにしてください")?;
        if count > OPENS as f64 {
            return Err(format!("計算が大きすぎます（族の集合が {} 個。{OPENS} 個まで調べます）", crate::timing::count_text(count)));
        }
        let mut s = Space { names: points.iter().map(Item::text).collect(), points, sets: Vec::new() };
        for i in t.listed()?.items().unwrap_or_default() {
            let Item::Set(u) = i else { return Err(format!("集合の族に、集合でない {} が入っています", i.text())) };
            let code = s.code(u).map_err(|e| format!("族の集合 {} に、{e}", u.text()))?;
            s.sets.push(code);
        }
        s.sort();
        Ok(s)
    }

    fn sort(&mut self) {
        self.sets.sort_unstable_by_key(|c| (c.count_ones(), *c));
        self.sets.dedup();
    }

    pub fn sorted(mut self) -> Space {
        self.sort();
        self
    }

    pub fn whole(&self) -> u64 {
        (1 << self.names.len()) - 1
    }

    /// 点の番号のビット。台に無い元があれば誤り
    pub fn code(&self, u: &Set) -> Result<u64, String> {
        let items = u.items().ok_or("有限集合でない集合が入っています")?;
        items.iter().try_fold(0, |c, i| self.at(i).map(|k| c | 1 << k).ok_or_else(|| format!("台に無い元 {} が入っています", i.text())))
    }

    pub fn at(&self, i: &Item) -> Option<usize> {
        self.points.iter().position(|p| p.same(i) == Some(true))
    }

    pub fn has(&self, c: u64) -> bool {
        self.sets.binary_search_by_key(&(c.count_ones(), c), |s| (s.count_ones(), *s)).is_ok()
    }

    pub fn members(&self, c: u64) -> impl Iterator<Item = usize> + '_ {
        (0..self.names.len()).filter(move |k| c >> k & 1 == 1)
    }

    /// 見せる文
    pub fn tell(&self, c: u64) -> String {
        if c == 0 { "∅".into() } else { format!("{{{}}}", self.members(c).map(|k| self.names[k].clone()).collect::<Vec<_>>().join(", ")) }
    }

    /// 計算エンジンの文。分数で書けない元があれば誤り
    pub fn text(&self, c: u64) -> Result<String, String> {
        if c == 0 {
            return Ok("∅".into());
        }
        let v: Vec<String> = self.members(c).map(|k| item_text(&self.points[k])).collect::<Result<_, _>>()?;
        Ok(format!("⦃{}⦄", v.join(",")))
    }

    /// LaTeX の文
    pub fn latex(&self, c: u64) -> String {
        if c == 0 { r"\varnothing".into() } else { format!(r"\left\{{{}\right\}}", self.members(c).map(|k| self.names[k].clone()).collect::<Vec<_>>().join(",")) }
    }

    /// 族を含むいちばん小さい位相の集合のうち、族に無いもの（小さい順）。多すぎれば None
    pub fn missing(&self) -> Option<Vec<u64>> {
        Some(generated(&self.sets, self.whole())?.into_iter().filter(|c| !self.has(*c)).collect())
    }

    /// 位相でなければ、断る文
    pub fn checked(self, name: &str) -> Result<Space, String> {
        match self.missing() {
            Some(v) if v.is_empty() => Ok(self),
            Some(v) => {
                let more = if v.len() > 6 { format!(" など {} 個", v.len()) } else { String::new() };
                Err(format!("{name} は位相になっていません（足りない集合: {}{more}）", v.iter().take(6).map(|c| self.tell(*c)).collect::<Vec<_>>().join("、")))
            }
            None => Err(format!("{name} は位相になっていません（足りない集合が多すぎて、並べられません）")),
        }
    }

    /// 点ごとの最小の開近傍（位相のとき）
    pub fn near(&self) -> Vec<u64> {
        (0..self.names.len()).map(|k| self.sets.iter().filter(|u| *u >> k & 1 == 1).fold(self.whole(), |a, u| a & u)).collect()
    }

    fn pick(&self, f: impl Fn(usize) -> bool) -> u64 {
        (0..self.names.len()).filter(|k| f(*k)).fold(0, |c, k| c | 1 << k)
    }

    pub fn apply(&self, op: Op, a: u64) -> u64 {
        let near = self.near();
        let inside = |a: u64| self.pick(|k| near[k] & !a == 0);
        let closure = |a: u64| self.pick(|k| near[k] & a != 0);
        match op {
            Op::Closure => closure(a),
            Op::Interior => inside(a),
            Op::Boundary => closure(a) & !inside(a),
            Op::Exterior => inside(self.whole() & !a),
            Op::Derived => self.pick(|k| near[k] & a & !(1 << k) != 0),
        }
    }

    /// 連結成分（最小の開近傍でつながる点の組。位相のとき）
    pub fn parts(&self) -> Vec<u64> {
        let mut out: Vec<u64> = Vec::new();
        for mut c in self.near() {
            out.retain(|o| {
                let meets = o & c != 0;
                if meets {
                    c |= o;
                }
                !meets
            });
            out.push(c);
        }
        out.sort_unstable_by_key(|c| c.trailing_zeros());
        out
    }
}

/// `base` を含むいちばん小さい位相: 点ごとに、その点の入る集合を全部重ねたもの（最小の開近傍）を作り、その和集合を全部並べる。
/// 有限個の点なら、開集合はどれも最小の開近傍の和。[`OPENS`] 個を超えれば None
pub(crate) fn generated(base: &[u64], whole: u64) -> Option<Vec<u64>> {
    let mut seen = std::collections::BTreeSet::from([0u64]);
    for k in (0..64).filter(|k| whole >> k & 1 == 1) {
        let near = base.iter().filter(|b| *b >> k & 1 == 1).fold(whole, |a, b| a & b);
        let now: Vec<u64> = seen.iter().map(|a| a | near).collect();
        seen.extend(now);
        if seen.len() > OPENS {
            return None;
        }
    }
    let mut all: Vec<u64> = seen.into_iter().collect();
    all.sort_unstable_by_key(|c| (c.count_ones(), *c));
    Some(all)
}

/// 台の点の並び
fn points_of(x: &Set) -> Result<Vec<Item>, String> {
    let items = x.items().ok_or("位相の台は、元を並べた有限集合にしてください")?;
    if items.iter().any(|i| matches!(i, Item::Set(_))) {
        return Err("位相の台の元は、数・点・文字にしてください".into());
    }
    if items.len() > POINTS {
        return Err(format!("計算が大きすぎます（台の点が {} 個。{POINTS} 個まで調べます）", items.len()));
    }
    Ok(items.to_vec())
}

/// 元の、計算エンジンの文
fn item_text(i: &Item) -> Result<String, String> {
    let p = match i {
        Item::Tag(n) => return Ok(n.clone()),
        Item::Point(p) => p,
        Item::Set(_) | Item::Perm(_) | Item::Tuple(_) => return Err("位相の台の元は、数・点・文字にしてください".into()),
    };
    let one = |n: &super::SetNum| -> Result<String, String> {
        // 2 進で割り切れる数（文字の元の目印も）は、小数で書いても同じ値
        if (n.v * 8192.0).fract() == 0.0 && n.v.abs() < 1e9 {
            return Ok(if n.v < 0.0 { format!("({})", n.v) } else { format!("{}", n.v) });
        }
        let q = n.q.as_ref().ok_or_else(|| format!("元 {} は分数で書けないので、位相の計算には使えません（文字の元 a, b, c にしてください）", i.text()))?;
        Ok(format!("(({})/({}))", q.0.numerator(), q.0.denominator()))
    };
    let v: Vec<String> = p.iter().map(one).collect::<Result<_, _>>()?;
    Ok(if v.len() == 1 { v.concat() } else { format!("({})", v.join(",")) })
}

// ---------------------------------------------------------------------------
// 行の形
// ---------------------------------------------------------------------------

/// 空間の行 `(X,T)`・`S=(X,T)`
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Pair {
    pub name: Option<String>,
    pub first: String,
    pub second: String,
}

/// 集合の文の、見せる形
fn written(t: &str) -> String {
    name_of(t).map_or_else(|| super::set_of_sets::quoted(t), |n| crate::expand::screen_name(&n))
}

/// 名前の LaTeX: `T`・`T_X`・`cal_T`・`tau`・`T1`
fn latex_of(name: &str) -> String {
    if let Some(l) = name.strip_prefix("cal_") {
        return format!(r"\mathcal{{{l}}}");
    }
    if let Some((a, b)) = name.split_once('_') {
        return format!("{a}_{{{b}}}");
    }
    let word = name.trim_end_matches(|c: char| c.is_ascii_digit());
    let head = if word.len() > 1 { format!(r"\{word}") } else { word.to_string() };
    if word.len() < name.len() { format!("{head}_{{{}}}", &name[word.len()..]) } else { head }
}

impl Pair {
    /// ほかの行から見た名前（名前の無い行は、書いた形）
    pub fn key(&self) -> String {
        self.name.clone().unwrap_or_else(|| format!("({},{})", self.first, self.second))
    }

    /// 見せる文 (X, T)
    pub fn shown(&self) -> String {
        self.name.as_ref().map_or_else(|| format!("({}, {})", written(&self.first), written(&self.second)), |n| crate::expand::screen_name(n))
    }

    pub fn space(&self) -> Result<Space, String> {
        Space::new(&value_of(&self.first)?, &value_of(&self.second)?)
    }

    /// 無向グラフ $G=(V,E)$ なら、頂点の名前と辺: 2 つ目が、1 つ目の元を 2 個ずつ組にした $\{a,b\}$ だけの族（∅ が無いので、位相にはならない）。
    /// 頂点は集合でもよい
    fn graph(&self) -> Option<(Vec<String>, Vec<(usize, usize)>)> {
        if !holds_sets(&self.second) {
            return None;
        }
        let (v, e) = (value_of(&self.first).ok()?.listed().ok()?, value_of(&self.second).ok()?.listed().ok()?);
        let (v, e) = (v.items()?, e.items()?);
        // 書いた形で引き、無ければ（1/2 と 0.5）全部と比べる
        let names: Vec<String> = v.iter().map(Item::text).collect();
        let mut by: std::collections::HashMap<&str, Vec<usize>> = Default::default();
        names.iter().enumerate().for_each(|(k, n)| by.entry(n).or_default().push(k));
        let same = |k: &usize, i: &Item| v[*k].same(i) == Some(true);
        let at = |i: &Item| by.get(i.text().as_str()).and_then(|c| c.iter().copied().find(|k| same(k, i))).or_else(|| (0..v.len()).find(|k| same(k, i)));
        let edges: Vec<(usize, usize)> = e
            .iter()
            .map(|i| match i {
                Item::Set(u) => match u.items()? {
                    [a, b] => Some((at(a)?, at(b)?)),
                    _ => None,
                },
                _ => None,
            })
            .collect::<Option<_>>()?;
        (!edges.is_empty()).then_some((names, edges))
    }

    /// 1 つ目が集合・2 つ目が集合の族か
    fn is_space(&self) -> bool {
        holds_sets(&self.second) && !holds_sets(&self.first) && (super::set_of_sets::braced(bare(&self.first)).is_some() || value_of(&self.first).is_ok())
    }
}

/// `(X,T)` の 2 つの成分
fn tuple(text: &str) -> Option<(String, String)> {
    let t = text.trim();
    let inner = t.strip_prefix('(')?.strip_suffix(')')?;
    (super::set_of_sets::matching(t) == Some(t.len() - 1)).then_some(())?;
    let [a, b] = split(inner, |c| c == ',')[..] else { return None };
    let set = |t: &str| t.starts_with(|c: char| c.is_alphabetic() || matches!(c, '⦃' | '{' | '(')) && !t.contains(['↦', '⋆', '+']);
    (set(a) && set(b)).then(|| (a.to_string(), b.to_string()))
}

/// 空間の行の形か（族かどうかは、定義の表ができてから [`Pair::is_space`] で見る）
pub(crate) fn pair(line: &str) -> Option<Pair> {
    let line = line.trim();
    if line.starts_with('(') {
        return tuple(line).map(|(first, second)| Pair { name: None, first, second });
    }
    let (l, r) = line.split_once('=')?;
    let name = name_of(l).filter(|n| crate::expand::definable(n))?;
    tuple(r).map(|(first, second)| Pair { name: Some(name), first, second })
}

/// 空間か、空間の間の写像の行の形か
pub(crate) fn is_row(line: &str) -> bool {
    pair(line).is_some() || arrow(line).is_some()
}

/// 写像の行 `f:(X,S)→(Y,T)`・`f:S→R`: 名前と、両側の文
fn arrow(line: &str) -> Option<(String, String, String)> {
    let (name, rest) = line.trim().split_once(':')?;
    let (a, b) = rest.split_once('→')?;
    let name = name_of(name)?;
    let side = |t: &str| tuple(t).is_some() || name_of(t).is_some();
    (side(a) && side(b)).then(|| (name, a.trim().into(), b.trim().into()))
}

// ---------------------------------------------------------------------------
// 式の一覧
// ---------------------------------------------------------------------------

/// 式の一覧の、空間の行と写像の行
#[derive(Debug, Clone, Default)]
struct Sheet {
    pairs: Vec<Pair>,
    /// 写像の名前と、両側の文
    arrows: Vec<(String, String, String)>,
}

thread_local! {
    static SHEET: RefCell<Sheet> = RefCell::new(Sheet::default());
    /// これから読む行の、直した文と、もとの文
    static WRITTEN: RefCell<Vec<(String, String)>> = const { RefCell::new(Vec::new()) };
}

/// 行 `old` を `new` に直した
fn settled(old: &str, new: &str) {
    WRITTEN.with(|w| w.borrow_mut().push((new.trim().into(), old.trim().into())));
}

/// 行の、直す前の文
fn before(text: &str) -> String {
    WRITTEN.with(|w| w.borrow().iter().find(|x| x.0 == text.trim()).map_or_else(|| text.into(), |x| x.1.clone()))
}

/// 位相の中で計算した行か（数直線の集合としての開閉・長さの注は、答えと食い違うので出さない）
pub(crate) fn answered() -> bool {
    WRITTEN.with(|w| !w.borrow().is_empty())
}

/// 式の一覧に、有限の位相の空間があるか
pub(crate) fn spoken(lines: &[String]) -> bool {
    lines.iter().any(|l| pair(l).is_some()) || !implied(lines).is_empty()
}

/// 点の閉包で決める順序 `x≼y⇔x∈cl{y}` の行か（ほかの段が閉包を直した後の文は、`mentions_families` で分かる）
fn compares_closures(line: &str) -> bool {
    line.contains('⇔') && line.contains('∈') && line.contains("@cl(⦃")
}

/// 空間の行 `(X,T)` が無くても、$T=\{\varnothing,\{0\},X\}$ のように ∅ と台の名前を並べた族は、$X$ の位相。
/// 文字の元 $X=\{a,b,c\}$ だけ（数の台では、書いていない $\overline A$ は数直線の閉包とも読めるので、空間の行を待つ）
fn implied(lines: &[String]) -> Vec<Pair> {
    // 文字か、文字に付けた目印の数
    let lettered = |t: &str| t.chars().count() == 1 && t.chars().all(|c| c.is_ascii_alphabetic()) || t.parse::<f64>().is_ok_and(crate::generic::atoms::is);
    let list = |l: &String| -> Option<(String, Vec<String>)> {
        let (h, r) = l.split_once('=')?;
        let inner = super::set_of_sets::braced(bare(r))?;
        (!inner.contains('∣')).then_some(())?;
        Some((name_of(h)?, split(inner, |c| c == ',').iter().map(|i| i.trim().to_string()).collect()))
    };
    let named: Vec<(String, Vec<String>)> = lines.iter().filter_map(list).collect();
    let mut out: Vec<Pair> = Vec::new();
    for (t, items) in named.iter().filter(|n| n.1.iter().any(|i| i == "∅")) {
        let ground = items.iter().find(|i| named.iter().any(|(n, own)| name_of(i).as_ref() == Some(n) && n != t && (own.iter().all(|o| lettered(o)) || lines.iter().any(|l| compares_closures(l)))));
        if let Some(x) = ground {
            let pair = Pair { name: None, first: x.clone(), second: super::written(t) };
            if !out.contains(&pair) {
                out.push(pair);
            }
        }
    }
    out
}

/// 空間の行・写像の行を覚える（代数の段が、構造の行を定義の一覧から外す前に）
pub(crate) fn remember(lines: &[String]) {
    WRITTEN.with(|w| w.borrow_mut().clear());
    let mut s = Sheet::default();
    for l in lines {
        if let Some(p) = pair(l).filter(|p| !s.pairs.contains(p)) {
            s.pairs.push(p);
        }
        if let Some(a) = arrow(l).filter(|a| !s.arrows.contains(a)) {
            s.arrows.push(a);
        }
    }
    if s.pairs.is_empty() {
        s.pairs = implied(lines);
    }
    SHEET.with(|x| *x.borrow_mut() = s);
}

/// 辺の集合の名前 `edges` と組になる、頂点の集合の文: 行 $G=(V,E)$ の 1 つ目。行が無ければ、名前 $E$・$E_1$ には $V$・$V_1$
pub(crate) fn vertices_of(edges: &str) -> Option<String> {
    let written = SHEET.with(|s| s.borrow().pairs.iter().find(|p| name_of(&p.second).as_deref() == Some(edges)).map(|p| p.first.clone()));
    written.or_else(|| edges.strip_prefix('E').filter(|rest| rest.is_empty() || rest.starts_with(|c: char| c == '_' || c.is_ascii_digit())).map(|rest| if rest.starts_with(|c: char| c.is_ascii_digit()) { format!("V_{rest}") } else { format!("V{rest}") }))
}

fn sheet() -> Sheet {
    SHEET.with(|s| s.borrow().clone())
}

/// 空間の文 `(X,T)`・`S` の、空間の行
fn side(text: &str) -> Option<Pair> {
    match tuple(text) {
        Some((first, second)) => Some(Pair { name: None, first, second }),
        None => {
            let n = name_of(text)?;
            sheet().pairs.into_iter().find(|p| p.name.as_ref() == Some(&n))
        }
    }
}

// ---------------------------------------------------------------------------
// 行
// ---------------------------------------------------------------------------

/// 行を見る
pub fn shape(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    if text.contains("{Top}") {
        return count::row(row, text).map(|s| s.map_or(Shaped::No, Shaped::Scene));
    }
    if text.starts_with("⦃q∣q∈⦃") && super::set_of_sets::braced(text).is_some() && text != before(text) {
        return letters(text).map(|s| s.map_or(Shaped::No, Shaped::Scene));
    }
    if text.contains('⇔') {
        return order(text).map(|s| s.map_or(Shaped::No, Shaped::Scene));
    }
    if text.contains('→') {
        return maps::row(row, text).map(|s| s.map_or(Shaped::No, Shaped::Scene));
    }
    if !(text.starts_with('(') || text.contains("=(")) || !text.ends_with(')') {
        return Ok(Shaped::No);
    }
    if let Some(s) = groups::row(row, text)? {
        return Ok(Shaped::Scene(s));
    }
    let Some(p) = pair(text) else { return Ok(Shaped::No) };
    if let Some((names, edges)) = p.graph() {
        let scene = crate::structure::spaces::graph(row, &p.shown(), &names, &edges);
        crate::expand::mark_def_line(&pair(&before(text)).unwrap_or(p).key(), Some(scene.kind.clone()));
        return Ok(Shaped::Scene(scene));
    }
    if !p.is_space() {
        return Ok(Shaped::No);
    }
    let space = p.space().map_err(|e| format!("{}: {e}", p.shown()))?;
    if space.points.is_empty() {
        return Err(format!("{} の台に元がありません", p.shown()));
    }
    let scene = figure(row, &p.shown(), Some(&p), &space);
    // ほかの行は、書いたままの形で覚えている
    crate::expand::mark_def_line(&pair(&before(text)).unwrap_or(p).key(), Some(scene.kind.clone()));
    Ok(Shaped::Scene(scene))
}

/// 答えの有限集合が文字の元だけなら、名前の付いた点の図（数直線の集合の図は、点の名前を持たない）
fn letters(text: &str) -> Result<Option<crate::scene::Scene>, String> {
    use crate::scene::{Label, Layer, Role, Scene};
    let set = value_of(text)?;
    let items = set.items().unwrap_or_default();
    let at: Option<Vec<[f64; 3]>> = items.iter().map(|i| if let Item::Point(p) = i { Some([p[0].v, 0.0, 0.0]).filter(|_| p.len() == 1 && i.text().starts_with(char::is_alphabetic)) } else { None }).collect();
    let Some(at) = at.filter(|v| !v.is_empty()) else { return Ok(None) };
    let names: Vec<String> = items.iter().map(Item::text).collect();
    let mut s = Scene::new(format!("有限集合（{} 個: {}）", names.len(), names.join(", ")));
    s.point(Layer::new(Role::Main, &at));
    s.labels = at.into_iter().zip(names).map(|(at, text)| Label { at, text, role: Role::Main }).collect();
    Ok(Some(s))
}

/// 開集合で決めた順序の行 `x≤y⇔x∈cl{y}`・`x≼y⇔∀U∈T (x∈U⇒y∈U)`: 空間の行が 1 つなら、その台で成り立つ組を並べる
fn order(text: &str) -> Result<Option<crate::scene::Scene>, String> {
    let Some((head, cond)) = text.split_once('⇔') else { return Ok(None) };
    let signs = [("<=", '≤'), (">=", '≥'), ("≼", '≼'), ("≽", '≽')];
    let Some((a, sign, b)) = signs.iter().find_map(|(t, c)| head.split_once(t).map(|(a, b)| (a, *c, b))) else { return Ok(None) };
    let (Some(a), Some(b)) = (name_of(a), name_of(b)) else { return Ok(None) };
    if a == b || !(super::set_of_sets::mentions_families(cond) || compares_closures(text)) {
        return Ok(None);
    }
    let pairs = sheet().pairs;
    let spaces: Vec<&Pair> = pairs.iter().filter(|p| p.is_space()).collect();
    let [p] = spaces[..] else {
        return Err(format!("{a} と {b} の動く台が決まりません（空間の行 (X,T) を 1 つ足してください）"));
    };
    let space = p.space()?;
    let mut held = Vec::new();
    for (j, x) in space.points.iter().enumerate() {
        // y の全部を、1 度に選ぶ
        let set = value_of(&format!("⦃{b}∣({b}∈({}))∧(@forall({a}∈⦃{}⦄) ({cond}))⦄", p.first, item_text(x)?))?;
        held.extend(space.members(space.code(&set)?).filter(|k| *k != j).map(|k| format!("{} {sign} {}", space.names[j], space.names[k])));
    }
    let (a, b) = (crate::expand::screen_name(&a), crate::expand::screen_name(&b));
    let mut s = crate::scene::Scene::new(format!("順序 {a} {sign} {b} の定義（{} の中。違う点の間に {} 組）", p.shown(), held.len()));
    s.note(if held.is_empty() { "違う点の間では、成り立つ組がありません".to_string() } else { format!("成り立つ組: {}", held.join("、")) });
    s.note(format!("向き: 左の {a} と右の {b} を、⇔ の右の条件に入れました"));
    crate::expand::note_used(&p.key());
    Ok(Some(s))
}

/// 名前を付けた空間の行 `S=(X,T)`
pub fn claim(line: &str, known: &Known) -> Option<Claim> {
    if !line.contains("=(") || !line.ends_with(')') {
        return None;
    }
    let p = pair(line)?;
    let name = p.name.clone().filter(|n| !known.params.contains_key(n))?;
    let listed = |t: &str| super::set_of_sets::braced(bare(t)).is_some();
    let family = match name_of(&p.second) {
        Some(n) => known.claims.iter().any(|c| c.label == super::set_of_sets::LABEL && c.name() == n),
        None => holds_sets(&p.second),
    };
    let set = |n: &String| known.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, r)| name_of(h).as_ref() == Some(n) && r.contains(['⦃', '×', '∪', '∩', '∖'])));
    let carrier = listed(&p.first) || name_of(&p.first).is_some_and(|n| set(&n)) || p.first.contains('×');
    (family && carrier).then(|| {
        let mut c = Claim::new("位相空間", line, &[&name]);
        c.value = Some(|_, _, u| Err(format!("{0} は台と集合の族の組なので、式の中では使えません（閉包なら cl の添字に {0} と書いてください）", u.name)));
        c
    })
}
