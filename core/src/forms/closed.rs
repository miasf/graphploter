//! 閉じた形式と完全な形式（文書 39 の WF8）: $d\omega=0$ か、$\omega=d\eta$ となる $\eta$ があるか。
//!
//! - **閉じている**: $d\omega$ の係数が、式のまま 0 になるときだけ。0 でないことは、範囲の中のきりのよい点の値で示す
//! - **完全**: 座標を 1 つずつ積分して $\eta$ を作り（[`climb`]。0 次から n−1 次まで同じ道）、もう一度微分して $\omega$ に戻り、
//!   しかも**範囲のどの点でも決まる**（[`Place::sign`]）ことを確かめる。$\frac{-y\,dx+x\,dy}{x^2+y^2}$ の $-\arctan\frac xy$ は、
//!   微分すれば戻るが $y=0$ で決まらないので、証拠にしない
//! - 式で書けないときも、穴の無い（1 点 c から見通せる）範囲なら、c から放射状に積分した $\eta$（ポアンカレの補題）を積分の形で見せる。
//!   積分の中身を微分した式が $\frac{\partial}{\partial s}(s^k\omega(c+s(x-c)))$ と等しいことを、式のまま確かめる
//! - **完全でない**: 穴を回る道（包む面）の上の積分が、式のまま 0 でないとき。数値しか出ないときは、角の形式の有理数倍を引いた残りが完全と示せたときだけ
//! - どれも示せなければ「決められません」。数値が 0 に近いことは、理由に使わない
//!
//! 範囲と穴は [`super::holes`]、行の文と図は [`crate::views::closed_forms`]

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use super::algebra::{ordered, Coord, Form};
use super::chains::{number, put, tidy, uses, Arg, Cell};
use super::holes::{needs, rounded, sign, Cycle, Need, Place, Sure};
use super::operate::engine_text;
use super::read::Book;
use crate::exact::assume::Assumptions;
use crate::exact::diff::{diff, subst_checked};
use crate::exact::integrate;
use crate::exact::num;
use crate::exact::simplify::{simplify_full, Prefer};
use crate::exact::term::{self, Atom, Term};
use crate::exact::vanish;
use crate::functions::Func;

/// 座標の番号の組（小さい順）→ 係数
type Table = BTreeMap<Vec<usize>, Term>;

/// 見せる項（座標の組と係数）
pub(crate) type Items = Vec<(Vec<Coord>, Term)>;

/// $\eta$
#[derive(Debug, Clone)]
pub(crate) enum Eta {
    /// 式で書けた
    Found(Items),
    /// 積分の形（$\int_0^1\dots ds$ の中身と、s の文字・微分して戻ることを式のまま確かめたか）
    Integral(Items, String, bool),
    /// 範囲の $H^k$ が 0 なので、あることだけ分かる
    Exists(String),
}

/// 穴を回る道の上の積分
#[derive(Debug, Clone)]
pub(crate) struct Period {
    /// 「円 x² + y² = 1」
    pub path: String,
    /// 「原点」
    pub hole: String,
    /// 式のままの値
    pub value: Option<Term>,
    /// 数値の値（実部・虚部）
    pub near: Option<(f64, f64)>,
    /// 道の中心と半径（平面の図のため）
    pub circle: Option<([f64; 2], f64)>,
}

#[derive(Debug, Clone)]
pub(crate) enum Closed {
    Yes,
    /// $d\omega$ と、0 でない点・座標の組・値
    No { shown: Items, at: String, part: Vec<Coord>, value: f64 },
    Unknown,
}

#[derive(Debug, Clone)]
pub(crate) enum Exact {
    Yes(Eta),
    NotClosed,
    /// 0 でない周期がある
    Periods,
    Unknown(String),
}

/// 調べた答え
#[derive(Debug, Clone)]
pub(crate) struct Study {
    pub degree: usize,
    /// 範囲の文
    pub place: String,
    pub closed: Closed,
    pub exact: Exact,
    pub periods: Vec<Period>,
    /// スライダーの今の値でだけ示したか
    pub now: bool,
    pub names: Vec<String>,
}

// ---------------------------------------------------------------------------
// 係数の表の計算
// ---------------------------------------------------------------------------

fn put_in(out: &mut Table, key: Vec<usize>, t: Term) {
    out.entry(key).or_default_with(t);
}

trait Gather {
    fn or_default_with(self, t: Term);
}

impl Gather for std::collections::btree_map::Entry<'_, Vec<usize>, Term> {
    fn or_default_with(self, t: Term) {
        let old = self.or_insert_with(Term::zero);
        *old = term::add(vec![std::mem::replace(old, Term::zero()), t]);
    }
}

thread_local! {
    /// 簡約に使ってよい残りの仕事の量（[`allowed`]）
    static LEFT: std::cell::Cell<u64> = const { std::cell::Cell::new(u64::MAX) };
}

/// 1 つの探し方に使ってよい仕事の量（η の候補を作って確かめる。超えたら、その探し方をやめる。およそ 0.5 秒）
const EFFORT: u64 = 1_000_000;

/// η を探す間、これより長い式は、0 になるかの確かめ（多項式への展開）をしない
const LONG: u64 = 250;

/// 積分の中身がこれより長ければ、微分して戻ることの式での確かめを省く
const SHORT: usize = 60;

/// 簡約の仕事の量を `limit` までにして動かす（時計は見ないので、機械の速さで答えは変わらない）
fn allowed<T>(limit: u64, f: impl FnOnce() -> T) -> T {
    let before = LEFT.replace(limit);
    let out = f();
    LEFT.set(before);
    out
}

fn worn() -> bool {
    LEFT.get() == 0
}

/// 整理した式。使える仕事が尽きていれば、そのまま
fn simple(t: &Term) -> Term {
    if matches!(t, Term::Num(_) | Term::Sym(_)) || worn() {
        return t.clone();
    }
    let size = t.size() as u64;
    let spend = |n: u64| if LEFT.get() != u64::MAX { LEFT.set(LEFT.get().saturating_sub(n)) };
    // 分母を払って多項式にする確かめは、式の大きさの 2 乗より速く重くなる
    spend(size * size);
    if (size <= LONG || LEFT.get() == u64::MAX) && vanish::vanishes(t) {
        return Term::zero();
    }
    if worn() {
        return t.clone();
    }
    let most = crate::exact::simplify_budget(crate::exact::DEFAULT_WORK).min(LEFT.get());
    let out = simplify_full(t, &Assumptions::new(), Prefer::Any, &crate::exact::Budget::new(most));
    spend(out.work);
    out.term
}

fn cleaned(t: Table) -> Table {
    t.into_iter().map(|(k, c)| (k, simple(&c))).filter(|(_, c)| !c.is_zero()).collect_tree()
}

/// 外微分
fn slope(w: &Table, names: &[String]) -> Option<Table> {
    let mut out = Table::new();
    for (key, c) in w {
        for (i, v) in names.iter().enumerate().filter(|(i, v)| !key.contains(i) && uses(c, v)) {
            let at = key.iter().filter(|k| **k < i).count();
            let mut all = key.clone();
            all.insert(at, i);
            let s = diff(c, v).ok()?;
            put_in(&mut out, all, if at % 2 == 1 { term::neg(s) } else { s });
        }
    }
    Some(cleaned(out))
}

fn less(a: &Table, b: &Table) -> Table {
    let mut out = a.clone();
    b.iter().for_each(|(k, c)| put_in(&mut out, k.clone(), term::neg(c.clone())));
    cleaned(out)
}

fn wedge(a: &Table, b: &Table) -> Table {
    let mut out = Table::new();
    for (k, c) in a {
        for (l, d) in b {
            let Some((key, odd)) = fieldnum::exterior::sorted(&[k.as_slice(), l.as_slice()].concat()) else { continue };
            let t = term::mul(vec![c.clone(), d.clone()]);
            put_in(&mut out, key, if odd { term::neg(t) } else { t });
        }
    }
    out
}

fn anti(t: &Term, v: &str) -> Option<Term> {
    if !uses(t, v) {
        return Some(term::mul(vec![t.clone(), Term::Sym(v.into())]));
    }
    crate::exact::with_work_limit(crate::exact::DEFAULT_WORK, || integrate::antiderivative(t, v).ok().flatten()).0.filter(|t| !t.has_division_by_zero())
}

/// 座標を `order` の順に 1 つずつ積分して $d\eta=w$ の $\eta$ を作る: $w=dx_i\wedge\alpha+\beta$ なら $A=\int\alpha\,dx_i$ を引くと、
/// 閉じた残りは $x_i$ も $dx_i$ も含まない
fn climb(w: &Table, order: &[usize], names: &[String]) -> Option<Table> {
    let mut rest = w.clone();
    let mut eta = Table::new();
    for i in order {
        if rest.is_empty() {
            break;
        }
        if worn() {
            return None;
        }
        let mut part = Table::new();
        for (key, c) in rest.iter().filter(|(k, _)| k.contains(i)) {
            let at = key.iter().position(|k| k == i)?;
            let own: Vec<usize> = key.iter().copied().filter(|k| k != i).collect();
            let a = anti(c, &names[*i])?;
            put_in(&mut part, own, if at % 2 == 1 { term::neg(a) } else { a });
        }
        let part = cleaned(part);
        rest = less(&rest, &slope(&part, names)?);
        if rest.iter().any(|(k, c)| k.contains(i) || uses(c, &names[*i])) {
            return None;
        }
        part.into_iter().for_each(|(k, c)| put_in(&mut eta, k, c));
    }
    rest.is_empty().then(|| cleaned(eta))
}

/// 並べ方（3 次元までは全部。それより上は、順に回したもの）
fn orders(n: usize) -> Vec<Vec<usize>> {
    if n > 3 {
        return (0..n).map(|k| (0..n).map(|i| (i + k) % n).collect()).collect();
    }
    (0..n).fold(vec![Vec::new()], |lists: Vec<Vec<usize>>, _| lists.iter().flat_map(|l| (0..n).filter(|j| !l.contains(j)).map(|j| [l.as_slice(), &[j]].concat()).collect::<Vec<_>>()).collect())
}

/// c から放射状に縮める積分の中身 $s^{k-1}\,\iota_{x-c}\,\omega(c+s(x-c))$
fn radial(w: &Table, center: &[(String, Term)], s: &str, degree: usize) -> Table {
    let from: Vec<Term> = center.iter().map(|(v, c)| tidy(&term::sub(Term::Sym(v.clone()), c.clone()))).collect();
    let with: Vec<(String, Term)> = center.iter().zip(&from).map(|((v, c), d)| (v.clone(), term::add(vec![c.clone(), term::mul(vec![Term::Sym(s.into()), d.clone()])]))).collect();
    let mut out = Table::new();
    for (key, c) in w {
        let c = put(c, &with);
        for (at, i) in key.iter().enumerate() {
            let own: Vec<usize> = key.iter().copied().filter(|k| k != i).collect();
            let t = term::mul(vec![c.clone(), term::pow(Term::Sym(s.into()), Term::int(degree as i64 - 1)), from[*i].clone()]);
            put_in(&mut out, own, if at % 2 == 1 { term::neg(t) } else { t });
        }
    }
    cleaned(out)
}

/// 囲む向きの単位球面の、向きのついた面積の形式（円なら角の形式 $\frac{u\,dv-v\,du}{u^2+v^2}$）
fn angle(c: &Cycle, names: &[String]) -> Option<Table> {
    let from: Vec<Term> = c.across.iter().zip(&c.axis).map(|(k, e)| tidy(&term::sub(Term::Sym(names[*k].clone()), e.clone()))).collect();
    let steps: Vec<Table> = from.iter().map(|u| slope(&Table::from([(Vec::new(), u.clone())]), names)).collect::<Option<_>>()?;
    let square = term::add(from.iter().map(|u| term::mul(vec![u.clone(), u.clone()])).collect());
    let size = term::pow(square, Term::rat(-(from.len() as i64), 2));
    let mut out = Table::new();
    for (i, u) in from.iter().enumerate() {
        let k = term::mul(vec![Term::int(if i % 2 == 1 { -1 } else { 1 }), u.clone(), size.clone()]);
        let all = steps.iter().enumerate().filter(|(j, _)| *j != i).fold(Table::from([(Vec::new(), k)]), |t, (_, s)| wedge(&t, s));
        all.into_iter().for_each(|(k, c)| put_in(&mut out, k, c));
    }
    Some(cleaned(out))
}

/// 単位球面 $S^{c-1}$ の面積
fn sphere_size(c: usize) -> Option<Term> {
    let pi = Term::Atom(Atom::Pi);
    Some(match c {
        2 => term::mul(vec![Term::int(2), pi]),
        3 => term::mul(vec![Term::int(4), pi]),
        4 => term::mul(vec![Term::int(2), pi.clone(), pi]),
        _ => return None,
    })
}

/// 分母の小さい分数に寄せる
fn fraction(v: f64) -> Option<Term> {
    (1..=60u64).find_map(|d| {
        let n = (v * d as f64).round();
        ((v - n / d as f64).abs() < 1e-9 * (1.0 + v.abs()) && n.abs() < 1e9).then(|| Term::rat(n as i64, d))
    })
}

/// 範囲の中で、係数がどれも決まって、なめらかか
fn smooth(w: &Table, place: &Place) -> bool {
    let mut need = Vec::new();
    w.values().all(|c| needs(c, &mut need))
        && need.iter().all(|(g, n)| match place.sign(g) {
            Some(Sure::Positive) => true,
            Some(_) => *n == Need::Nonzero,
            None => false,
        })
}

/// 形式の一方（実部か虚部）の答え
struct Half {
    closed: Closed,
    exact: Exact,
    values: Vec<(Option<Term>, Option<f64>)>,
    now: bool,
}

/// 調べる形式の、係数の式（スライダーの文字を残したものと、今の値を入れたもの）
struct Given {
    raw: Table,
    now: Table,
}

impl Book<'_> {
    /// 形式 f を、範囲 `set`（無ければ、係数が定義される点すべて）で調べる。`deep` が偽なら、閉じているかだけ
    pub(crate) fn study(&self, f: &Form, set: Option<&str>, deep: bool) -> Result<Study, String> {
        if f.tensor || f.mixed {
            return Err("閉形式・完全形式は、1 つの次数の、∧ で書いた微分形式で調べます".into());
        }
        if let Some(v) = self.unknowns().first() {
            return Err(format!("{v} の式が決まっていないので、調べられません（{v}(x, y) = … の行を足してください）"));
        }
        if let Some(v) = f.terms.values().flat_map(|c| self.constants(c)).next() {
            return Err(format!("変数 '{v}' はここでは使えません（パラメータとして定義してください）"));
        }
        // 座標の並び
        let coords: Vec<Coord> = match set {
            None => {
                let mut v: Vec<Coord> = f.terms.iter().flat_map(|(k, c)| k.iter().cloned().chain(self.letters(c, 0))).collect();
                v.sort();
                v.dedup();
                v
            }
            Some(s) => {
                let n = self.arity(s, 0).ok_or(super::holes::KINDS)?;
                self.ambient(f, n)?
            }
        };
        let names: Vec<String> = coords.iter().map(Coord::name).collect();
        let halves = match self.halves(f)? {
            Some((a, b)) => vec![a, b],
            None => vec![f.clone()],
        };
        let mut given = Vec::new();
        let mut need = Vec::new();
        let mut known = true;
        for h in &halves {
            let g = self.table(h, &coords, &mut need, &mut known)?;
            given.push(g);
        }
        let place = match set {
            None if !known => return Err("係数の関数がどこで決まるかを、式のまま調べられません".into()),
            None => Place::natural(&names, need.clone()),
            Some(s) => {
                let mut p = self.holed(s, &names)?;
                p.text = self.shown_place(s, &p.text);
                p
            }
        };
        if set.is_some() {
            for (g, n) in &need {
                let fine = match place.sign(g) {
                    Some(Sure::Positive) => true,
                    Some(_) => *n == Need::Nonzero,
                    None => false,
                };
                if fine {
                    continue;
                }
                return Err(match place.zero_of(g) {
                    Some(p) => format!("範囲 {} の中の{}で、形式の係数が決まりません。その点を範囲から抜いてください", place.text, spot(&p)),
                    None => format!("範囲 {} のどの点でも形式の係数が決まるかを、確かめられません", place.text),
                });
            }
        }
        let degree = f.degree;
        let cycles = if deep { place.cycles(degree) } else { Vec::new() };
        let done: Vec<Half> = given.iter().map(|g| self.half(g, degree, &coords, &place, &cycles, deep)).collect();
        Ok(self.joined(done, degree, &place, &cycles))
    }

    /// 範囲の名前を、決めた式に
    fn shown_place(&self, set: &str, text: &str) -> String {
        match self.sides(&crate::views::unwritten(set)).filter(|_| crate::views::written(&crate::views::unwritten(set)) == set.trim()) {
            Some((_, right)) => format!("{} = {}", crate::expand::screen_name(&crate::views::unwritten(set)), super::holes::shown_set(right)),
            None => text.to_string(),
        }
    }

    /// 係数の表と、係数が決まるために要ること
    fn table(&self, f: &Form, coords: &[Coord], need: &mut Vec<(Term, Need)>, known: &mut bool) -> Result<Given, String> {
        let (mut raw, mut now) = (Table::new(), Table::new());
        for (key, c) in &f.terms {
            let at: Vec<usize> = key.iter().map(|k| coords.iter().position(|c| c == k).ok_or("形式の座標が、範囲の座標にありません")).collect::<Result<_, _>>()?;
            let Some((at, odd)) = fieldnum::exterior::sorted(&at) else { continue };
            let (t, a) = self.term(c).map_err(|e| format!("係数 {c} を式のまま計算できません（{e}）"))?;
            let t = if odd { term::neg(t) } else { t };
            let value = vanish::at_sliders(&t, self.params).filter(|v| !v.has_division_by_zero()).ok_or("スライダーの今の値では、形式の係数が決まりません")?;
            // 書いたままの係数と、整理した係数の両方
            *known &= needs(&value, need);
            let short = vanish::simple(&value, &a);
            *known &= needs(&short, need);
            raw.insert(at.clone(), vanish::simple(&t, &a));
            now.insert(at, short);
        }
        let plain = |t: Table| t.into_iter().filter(|(_, c)| !c.is_zero()).collect_tree();
        Ok(Given { raw: plain(raw), now: plain(now) })
    }

    fn items(&self, w: &Table, coords: &[Coord]) -> Items {
        let mut out: Items = w.iter().filter_map(|(k, c)| {
            let (key, odd) = ordered(&k.iter().map(|i| coords[*i].clone()).collect::<Vec<_>>(), &[])?;
            Some((key, if odd { simple(&term::neg(c.clone())) } else { c.clone() }))
        }).collect();
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }

    fn half(&self, g: &Given, degree: usize, coords: &[Coord], place: &Place, cycles: &[Cycle], deep: bool) -> Half {
        let names = &place.names;
        let out = |closed: Closed, exact: Exact, now: bool| Half { closed, exact, values: Vec::new(), now };
        let unknown = |s: &str| Exact::Unknown(s.to_string());
        let mut now = false;
        let free = slope(&g.raw, names).is_some_and(|t| t.is_empty());
        if !free {
            let Some(d) = slope(&g.now, names) else { return out(Closed::Unknown, unknown("dω の係数を、式のまま計算できません"), false) };
            now = d.is_empty();
            if !d.is_empty() {
                let shown = self.items(&d, coords);
                let nice = |t: &Term| number(t).filter(|v| v.is_finite());
                let hit = place.inside().find_map(|p| d.iter().find_map(|(k, c)| {
                    let v = put(c, &p);
                    (sign(&v).is_some_and(|s| s != 0)).then(|| Some((p.clone(), k.clone(), nice(&v)?)))?
                }));
                return match hit {
                    Some((p, k, value)) => {
                        let part = k.iter().map(|i| coords[*i].clone()).collect();
                        let at = if d.values().any(|c| !c.is_number()) { crate::exact::vanish::point_text(&p) } else { String::new() };
                        out(Closed::No { shown, at, part, value }, Exact::NotClosed, g.raw != g.now)
                    }
                    None => out(Closed::Unknown, unknown("dω が 0 かを、式のまま決められません"), false),
                };
            }
        }
        if !deep {
            return out(Closed::Yes, unknown(""), now);
        }
        if g.now.is_empty() {
            return out(Closed::Yes, Exact::Yes(Eta::Found(Vec::new())), now);
        }
        // 穴を回る積分が、角の形式の倍だけで決まるなら、η を探すまでもない
        if let Some(values) = self.guessed(&g.now, degree, coords, place, cycles, true).filter(|_| !cycles.is_empty()) {
            return Half { closed: Closed::Yes, exact: Exact::Periods, values, now: g.raw != g.now };
        }
        if let Some((eta, only)) = self.potential(g, degree, place) {
            return out(Closed::Yes, Exact::Yes(Eta::Found(self.items(&eta, coords))), now || only);
        }
        // 穴を回る積分
        let values = self.periods(&g.now, degree, coords, place, cycles);
        // 積分の値は、スライダーの今の値で計算した
        let now = g.raw != g.now;
        let half = |exact: Exact| Half { closed: Closed::Yes, exact, values: values.clone(), now };
        if values.iter().any(|v| v.0.as_ref().and_then(sign).is_some_and(|s| s != 0)) {
            return half(Exact::Periods);
        }
        if let Some(c) = place.center() {
            let (t, s, sure) = allowed(EFFORT, || self.shrunk(&g.now, degree, &c));
            return half(Exact::Yes(Eta::Integral(self.items(&t, coords), s, sure)));
        }
        let betti = place.betti().ok().and_then(|b| b.get(degree).copied());
        let why = "η は、式で書いた形では見つかりませんでした";
        if betti == Some(0) {
            return half(Exact::Yes(Eta::Exists(format!("この範囲には、{degree} 次の積分で見分けられる穴がありません（H^{degree} = 0）。{why}"))));
        }
        let all_zero = values.iter().all(|v| v.0.as_ref().is_some_and(Term::is_zero));
        if all_zero && !values.is_empty() && betti == Some(cycles.len()) {
            return half(Exact::Yes(Eta::Exists(format!("どの穴を回る積分も、ちょうど 0 です。{why}"))));
        }
        half(unknown(if values.is_empty() { "η が見つからず、穴を回る積分でも調べられません" } else if all_zero { "調べた積分は 0 ですが、η が見つかりません" } else { "η が見つからず、穴を回る積分は数値でしか分かりません" }))
    }

    /// 範囲の全部でなめらかで、微分すると戻る $\eta$（スライダーの今の値でだけなら true）
    fn potential(&self, g: &Given, degree: usize, place: &Place) -> Option<(Table, bool)> {
        let names = &place.names;
        let sliders = g.raw != g.now;
        for (w, only) in [(&g.raw, false), (&g.now, true)] {
            if only && !sliders {
                break;
            }
            let fits = |eta: &Table| {
                let value: Option<Table> = eta.iter().map(|(k, c)| Some((k.clone(), simple(&vanish::at_sliders(c, self.params)?)))).collect();
                value.is_some_and(|v| v.values().all(|c| !c.has_division_by_zero()) && smooth(&v, place)) && slope(eta, names).is_some_and(|d| less(&d, w).is_empty())
            };
            let found = allowed(EFFORT, || orders(names.len()).into_iter().filter_map(|o| climb(w, &o, names)).find(|e| fits(e)));
            let found = found.or_else(|| allowed(EFFORT, || self.outward(w, degree, place).into_iter().find(|e| fits(e))));
            if let Some(eta) = found {
                let short = Self::unwrapped(&eta, place);
                return Some((if allowed(EFFORT, || fits(&short)) { short } else { eta }, only && sliders));
            }
        }
        None
    }

    /// 範囲の上で符号の決まる $|u|$・$\sqrt{u^2}$ を外した $\eta$
    fn unwrapped(eta: &Table, place: &Place) -> Table {
        fn on(t: &Term, place: &Place) -> Term {
            let root = |b: &Term, e: &Term| -> Option<Term> {
                let Term::Pow(u, two) = b else { return None };
                let half = e.as_rat()? * num::Rat::from(2u8);
                (**two == Term::int(2)).then_some(())?;
                let size = match place.sign(u)? {
                    Sure::Positive => (**u).clone(),
                    Sure::Negative => term::neg((**u).clone()),
                    Sure::Nonzero => term::call(Func::Abs, vec![(**u).clone()]),
                };
                Some(term::pow(size, Term::Num(half)))
            };
            match t {
                Term::Add(v) => term::add(v.iter().map(|t| on(t, place)).collect()),
                Term::Mul(v) => term::mul(v.iter().map(|t| on(t, place)).collect()),
                Term::Pow(b, e) => root(b, e).unwrap_or_else(|| term::pow(on(b, place), on(e, place))),
                Term::Fn(Func::Abs, v) => match place.sign(&v[0]) {
                    Some(Sure::Positive) => on(&v[0], place),
                    Some(Sure::Negative) => term::neg(on(&v[0], place)),
                    _ => t.clone(),
                },
                Term::Fn(f, v) => term::call(*f, v.iter().map(|t| on(t, place)).collect()),
                t => t.clone(),
            }
        }
        cleaned(eta.iter().map(|(k, c)| (k.clone(), on(c, place))).collect_tree())
    }

    /// 中心から放射状に積分した候補（穴の外で、次数のそろった形式・円の対称な形式に）
    fn outward(&self, w: &Table, degree: usize, place: &Place) -> Vec<Table> {
        let names = &place.names;
        let s = self.fresh(names, &["s", "u", "v", "t"]);
        let mut centers: Vec<Vec<Term>> = place.cycles(names.len() - 1).into_iter().filter(|c| c.across.len() == names.len()).map(|c| {
            let mut v = vec![Term::zero(); names.len()];
            c.across.iter().zip(c.center).for_each(|(k, t)| v[*k] = t);
            v
        }).collect();
        let zero = vec![Term::zero(); names.len()];
        if !centers.contains(&zero) {
            centers.push(zero);
        }
        let mut out = Vec::new();
        for c in centers {
            let at: Vec<(String, Term)> = names.iter().cloned().zip(c.iter().cloned()).collect();
            let inner = radial(w, &at, &s, degree);
            let whole: Option<Table> = inner.iter().map(|(k, t)| Some((k.clone(), subst_checked(&anti(t, &s)?, &s, &Term::one()).ok()?))).collect();
            out.extend(whole.map(cleaned));
            if names.len() == 2 && degree == 2 {
                out.extend(self.polar(w, &c, names));
            }
        }
        out
    }

    /// 平面の $f\,dx\wedge dy$ を極座標で積分した $\left(\int f\rho\,d\rho\right)d\theta$
    fn polar(&self, w: &Table, c: &[Term], names: &[String]) -> Option<Table> {
        let f = w.get(&vec![0, 1])?;
        let (rho, a) = (self.fresh(names, &["r", "s", "u", "v"]), self.fresh(names, &["t", "theta", "phi"]));
        let circle = |g: Func| term::call(g, vec![Term::Sym(a.clone())]);
        let with: Vec<(String, Term)> = names.iter().zip(c).zip([Func::Cos, Func::Sin]).map(|((v, c), g)| (v.clone(), term::add(vec![c.clone(), term::mul(vec![Term::Sym(rho.clone()), circle(g)])]))).collect();
        let g = anti(&tidy(&term::mul(vec![put(f, &with), Term::Sym(rho.clone())])), &rho)?;
        // 角が sin・cos の外に出ていれば、1 周して戻らない
        fn back(t: &Term, a: &str, u: &Term, v: &Term) -> Option<Term> {
            Some(match t {
                Term::Sym(s) if s == a => return None,
                Term::Fn(Func::Cos, x) if x[..] == [Term::Sym(a.into())] => u.clone(),
                Term::Fn(Func::Sin, x) if x[..] == [Term::Sym(a.into())] => v.clone(),
                Term::Add(x) => term::add(x.iter().map(|t| back(t, a, u, v)).collect::<Option<_>>()?),
                Term::Mul(x) => term::mul(x.iter().map(|t| back(t, a, u, v)).collect::<Option<_>>()?),
                Term::Pow(b, e) => term::pow(back(b, a, u, v)?, back(e, a, u, v)?),
                Term::Fn(f, x) => term::call(*f, x.iter().map(|t| back(t, a, u, v)).collect::<Option<_>>()?),
                t => t.clone(),
            })
        }
        let from: Vec<Term> = names.iter().zip(c).map(|(v, c)| tidy(&term::sub(Term::Sym(v.clone()), c.clone()))).collect();
        let square = term::add(from.iter().map(|u| term::mul(vec![u.clone(), u.clone()])).collect());
        let r = term::pow(square.clone(), Term::rat(1, 2));
        let g = back(&g, &a, &term::div(from[0].clone(), r.clone()), &term::div(from[1].clone(), r.clone()))?;
        let g = term::div(subst_checked(&g, &rho, &r).ok()?, square);
        Some(cleaned(Table::from([(vec![0], term::neg(term::mul(vec![g.clone(), from[1].clone()]))), (vec![1], term::mul(vec![g, from[0].clone()]))])))
    }

    /// 穴の無い範囲の、積分の形の $\eta$ の中身。微分すると戻ることを、積分の中身で確かめる
    /// （$dK\omega+K\,d\omega=\omega$ と $d\omega=0$ から、いつも戻る。長い式では確かめを省き、false）
    fn shrunk(&self, w: &Table, degree: usize, center: &[(String, Term)]) -> (Table, String, bool) {
        let names: Vec<String> = center.iter().map(|c| c.0.clone()).collect();
        let s = self.fresh(&names, &["s", "u", "v", "t"]);
        let inner = radial(w, center, &s, degree);
        let with: Vec<(String, Term)> = center.iter().map(|(v, c)| (v.clone(), term::add(vec![c.clone(), term::mul(vec![Term::Sym(s.clone()), term::sub(Term::Sym(v.clone()), c.clone())])]))).collect();
        let long = inner.values().any(|t| t.size() > SHORT);
        let sure = !long && {
            let whole: Option<Table> = w.iter().map(|(k, c)| Some((k.clone(), diff(&term::mul(vec![term::pow(Term::Sym(s.clone()), Term::int(degree as i64)), put(c, &with)]), &s).ok()?))).collect();
            whole.zip(slope(&inner, &names)).is_some_and(|(a, b)| less(&b, &cleaned(a)).is_empty())
        };
        (inner, s, sure)
    }

    /// 座標・スライダー・決めた名前とぶつからない文字
    fn fresh(&self, names: &[String], wish: &[&str]) -> String {
        let taken = |v: &str| names.iter().any(|n| n == v) || self.params.contains_key(v) || self.sides(v).is_some();
        wish.iter().map(|v| v.to_string()).chain((1..).map(|k| format!("t{}", 900 + k))).find(|v| !taken(v)).unwrap_or_default()
    }

    /// 穴ごとの積分: 式のままの値と、数値
    fn periods(&self, w: &Table, degree: usize, coords: &[Coord], place: &Place, cycles: &[Cycle]) -> Vec<(Option<Term>, Option<f64>)> {
        if let Some(v) = self.guessed(w, degree, coords, place, cycles, false) {
            return v;
        }
        let f = self.formed(w, degree, coords);
        cycles.iter().map(|c| {
            let own = f.as_ref().and_then(|f| self.period(f, coords, &self.sphere(c, place.names.len(), &place.names)?));
            own.map_or((None, None), |(t, v)| (t, Some(v)))
        }).collect()
    }

    fn formed(&self, w: &Table, degree: usize, coords: &[Coord]) -> Option<Form> {
        Some(Form { degree, terms: self.items(w, coords).into_iter().map(|(k, t)| Some((k, engine_text(&t)?))).collect::<Option<_>>()?, ..Default::default() })
    }

    /// 0 でない周期を、数値から見当を付けて式のまま確かめる: 角の形式の有理数倍を引いた残りが完全なら、その倍 × 球面の面積がちょうどの値。
    /// `quick` なら、残りがちょうど 0 か、どの点でもなめらかなときだけ
    fn guessed(&self, w: &Table, degree: usize, coords: &[Coord], place: &Place, cycles: &[Cycle], quick: bool) -> Option<Vec<(Option<Term>, Option<f64>)>> {
        let f = self.formed(w, degree, coords)?;
        let guess: Vec<(Term, Term, Table, f64)> = cycles.iter().map(|c| {
            let near = self.near_period(&f, coords, &self.sphere(c, place.names.len(), &place.names)?)?;
            let size = sphere_size(c.across.len())?;
            Some((fraction(near / number(&size)?)?, size, angle(c, &place.names)?, near))
        }).collect::<Option<_>>()?;
        if guess.iter().all(|x| x.0.is_zero()) {
            return None;
        }
        let rest = guess.iter().fold(w.clone(), |w, (k, _, a, _)| less(&w, &a.iter().map(|(key, c)| (key.clone(), term::mul(vec![k.clone(), c.clone()]))).collect_tree()));
        let left = Given { raw: rest.clone(), now: rest };
        // 残りがどの点でも決まってなめらかなら、穴の無い ℝⁿ の上の閉じた形式なので、完全
        let sure = left.now.is_empty() || smooth(&left.now, &Place::everywhere(&place.names)) || !quick && self.potential(&left, degree, place).is_some();
        sure.then(|| guess.into_iter().map(|(k, size, _, near)| (Some(tidy(&term::mul(vec![k, size]))), Some(near))).collect())
    }

    /// 穴を囲む球面の片（向きは、囲む座標の順で外向き。円なら反時計回り）
    fn sphere(&self, c: &Cycle, n: usize, names: &[String]) -> Option<Cell> {
        let k = c.across.len();
        if !(2..=4).contains(&k) {
            return None;
        }
        let mut angles: Vec<String> = Vec::new();
        for _ in 0..k - 1 {
            let mut used = names.to_vec();
            used.extend(angles.iter().cloned());
            angles.push(self.fresh(&used, &["t", "u", "v", "s"]));
        }
        let pi = Term::Atom(Atom::Pi);
        let on = |f: Func, j: usize| term::call(f, vec![Term::Sym(angles[j].clone())]);
        // u_k = cos a₁、u_{k−1} = sin a₁ cos a₂、…、(u₁, u₂) = Π sin · (cos φ, sin φ)
        let mut unit = vec![Term::one(); k];
        let mut lead = Term::one();
        for j in 0..k - 2 {
            unit[k - 1 - j] = term::mul(vec![lead.clone(), on(Func::Cos, j)]);
            lead = term::mul(vec![lead, on(Func::Sin, j)]);
        }
        unit[0] = term::mul(vec![lead.clone(), on(Func::Cos, k - 2)]);
        unit[1] = term::mul(vec![lead, on(Func::Sin, k - 2)]);
        let args = angles.iter().enumerate().map(|(j, a)| Arg { name: a.clone(), lo: Term::zero(), hi: if j == k - 2 { term::mul(vec![Term::int(2), pi.clone()]) } else { pi.clone() } }).collect();
        let mut comps = c.base.clone();
        debug_assert_eq!(comps.len(), n);
        for ((i, m), u) in c.across.iter().zip(&c.center).zip(&unit) {
            comps[*i] = term::add(vec![m.clone(), term::mul(vec![c.radius.clone(), u.clone()])]);
        }
        // (外向き, 媒介変数) の向き。角を 1 つ増やすごとに、外向きの文字の置き換えで決まる: 4 次元では逆
        let weight = if k == 4 { Term::int(-1) } else { Term::one() };
        Some(Cell { args, comps, weight, label: String::new(), face_of: None, rough: false, bent: false, marks: Vec::new() })
    }

    /// 実部と虚部の答えを、1 つに
    fn joined(&self, mut done: Vec<Half>, degree: usize, place: &Place, cycles: &[Cycle]) -> Study {
        let i = || Term::Atom(Atom::I);
        let whole = |a: Items, b: Items| -> Items {
            let mut out: BTreeMap<Vec<Coord>, Term> = a.into_iter().collect_tree();
            for (k, t) in b {
                let t = term::mul(vec![i(), t]);
                let old = out.remove(&k).unwrap_or_else(Term::zero);
                out.insert(k, term::add(vec![old, t]));
            }
            out.into_iter().collect()
        };
        let second = if done.len() > 1 { done.pop() } else { None };
        let first = done.remove(0);
        let Some(second) = second else {
            let periods = self.listed(cycles, &first.values, None);
            return Study { degree, place: place.text.clone(), closed: first.closed, exact: first.exact, periods, now: first.now, names: place.names.clone() };
        };
        let periods = self.listed(cycles, &first.values, Some(&second.values));
        let now = first.now || second.now;
        let closed = match (first.closed, second.closed) {
            (Closed::Yes, Closed::Yes) => Closed::Yes,
            (no @ Closed::No { .. }, _) | (_, no @ Closed::No { .. }) => no,
            _ => Closed::Unknown,
        };
        let exact = match (first.exact, second.exact) {
            (Exact::NotClosed, _) | (_, Exact::NotClosed) => Exact::NotClosed,
            (Exact::Periods, _) | (_, Exact::Periods) => Exact::Periods,
            (Exact::Unknown(w), _) | (_, Exact::Unknown(w)) => Exact::Unknown(w),
            (Exact::Yes(a), Exact::Yes(b)) => Exact::Yes(match (a, b) {
                (Eta::Found(a), Eta::Found(b)) => Eta::Found(whole(a, b)),
                (Eta::Integral(a, s, p), Eta::Integral(b, t, q)) if s == t => Eta::Integral(whole(a, b), s, p && q),
                (Eta::Exists(w), _) | (_, Eta::Exists(w)) => Eta::Exists(w),
                _ => Eta::Exists("実部と虚部のどちらも完全です".into()),
            }),
        };
        Study { degree, place: place.text.clone(), closed, exact, periods, now, names: place.names.clone() }
    }

    fn listed(&self, cycles: &[Cycle], re: &[(Option<Term>, Option<f64>)], im: Option<&Vec<(Option<Term>, Option<f64>)>>) -> Vec<Period> {
        let none = (Some(Term::zero()), Some(0.0));
        if re.is_empty() && im.is_none_or(Vec::is_empty) {
            return Vec::new();
        }
        cycles
            .iter()
            .enumerate()
            .map(|(k, c)| {
                let a = re.get(k).unwrap_or(&none);
                let b = im.and_then(|v| v.get(k)).unwrap_or(&none);
                let value = a.0.clone().zip(b.0.clone()).map(|(a, b)| term::add(vec![a, term::mul(vec![Term::Atom(Atom::I), b])]));
                let flat = c.across.len() == 2 && c.base.len() == 2;
                let circle = flat.then(|| Some(([number(&c.center[c.across.iter().position(|k| *k == 0)?])?, number(&c.center[c.across.iter().position(|k| *k == 1)?])?], number(&c.radius)?))).flatten();
                Period { path: c.text(), hole: c.hole(), value, near: a.1.zip(b.1), circle }
            })
            .collect()
    }
}

/// $H^k_{\mathrm{dR}}(M)$
pub(crate) struct Cohomology {
    pub dims: usize,
    degree: usize,
    place: String,
    /// 穴と、その代表の形式（どの穴にも 1 つずつ見つかったときだけ）
    pub basis: Vec<(String, Items)>,
}

impl Cohomology {
    /// 範囲と、数え方
    pub(crate) fn note(&self) -> String {
        let how = match (self.degree, self.dims) {
            (0, 1) => "つながった 1 つの範囲（定数だけが d で 0 になる）".to_string(),
            (0, m) => format!("範囲は {m} 個に分かれている（それぞれの上の定数）"),
            (k, 0) => format!("{k} 次の形式の積分で見分けられる穴は無い"),
            (k, m) => format!("{k} 次の形式の積分で見分けられる穴が {m} 個"),
        };
        format!("範囲: {}。{how}", self.place)
    }
}

/// 行の機能が使う口
impl Book<'_> {
    /// `d` が微分の印か
    pub(crate) fn differentiates(&self) -> bool {
        self.free()
    }

    /// 名前か、スライダーがあるか
    pub(crate) fn has_name(&self, v: &str) -> bool {
        self.params.contains_key(v) || self.sides(v).is_some()
    }

    /// 文に名前 `v` が出るか
    pub(crate) fn mentions(&self, text: &str, v: &str) -> bool {
        let v = crate::views::unwritten(v);
        super::read::Text::read(text).is_some_and(|t| (0..t.toks.len()).any(|k| t.var(k).is_some_and(|w| w == v || w.strip_prefix("d_") == Some(&v))))
    }

    /// 0 以上の整数の値になる文
    pub(crate) fn count_of(&self, text: &str) -> Option<usize> {
        let v = number(&self.constant(text)?)?;
        (v >= 0.0 && v < 1e6 && v.fract() == 0.0).then_some(v as usize)
    }

    pub(crate) fn program(&self, text: &str, names: &[String]) -> Option<crate::eval::Program> {
        super::stokes::program(text, names, self.params)
    }

    pub(crate) fn near(&self, t: &Term) -> Option<f64> {
        number(t)
    }

    /// $H^k_{\mathrm{dR}}$ の次元と、穴ごとの代表
    pub(crate) fn cohomology(&self, set: &str, degree: usize) -> Result<Cohomology, String> {
        let n = self.arity(set, 0).ok_or(super::holes::KINDS)?;
        let coords = self.ambient(&Form::default(), n)?;
        let names: Vec<String> = coords.iter().map(Coord::name).collect();
        let place = self.holed(set, &names)?;
        let dims = place.betti()?.get(degree).copied().unwrap_or(0);
        let cycles = if degree > 0 { place.cycles(degree) } else { Vec::new() };
        let basis = if cycles.len() == dims { cycles.iter().filter_map(|c| Some((c.hole(), self.items(&angle(c, &names)?.into_iter().map(|(k, t)| (k, rounded(&t))).collect_tree(), &coords)))).collect() } else { Vec::new() };
        Ok(Cohomology { dims, degree, place: self.shown_place(set, &place.text), basis })
    }
}

/// 「原点 (0, 0)」「点 (1, 2)」
fn spot(p: &[(String, Term)]) -> String {
    let at = p.iter().map(|(_, t)| crate::views::forms::value_words(t)).collect::<Vec<_>>().join(", ");
    format!("{} ({at}) ", if p.iter().all(|x| x.1.is_zero()) { "原点" } else { "点" })
}
