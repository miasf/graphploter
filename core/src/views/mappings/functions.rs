//! 写像の集まり $Y^X$・$\{f\mid f:X\to Y\}$・$\{f\mid f:X\to Y,\ \varphi(f)\}$（文書 42 の ST3）。
//!
//! - 個数を先に言う: 条件が無ければ $\lvert Y\rvert^{\lvert X\rvert}$（$X=\varnothing$ なら空写像の 1 個、$Y=\varnothing\ne X$ なら 0 個）。1 つずつは作らない
//! - 条件 $\varphi$ は、$f(\cdot)$ の入った文（∀・∃・∧∨¬⇒⇔・$=\ne<\le$・$\in$・$\subseteq$ でない範囲の集合）。写像を 1 つずつ、文のまま調べて数える
//!   （全射・単射の数え上げの公式は使わない）。間に合わなければ「計算が大きすぎます」と言って止める
//! - 元は [`Item`] のまま持つので、数でない元の集合でも同じ
//! - $Y^X$ と読むのは、底も肩も**集合とはっきり分かる**ときだけ: 波括弧・∅・集合に決めた名前。数の冪 $a^b$・直積 $X^2$・数列の集まり $\mathbb Q^{\mathbb N}$ は、
//!   今までの読みのまま
//! - 個数は、式の中のどこでも使える（$\lvert Y^X\rvert=\lvert Y\rvert^{\lvert X\rvert}$。`set_of_sets::counted` が命令 `@setcount` に替え、[`count`] が答える）

use std::cell::RefCell;
use std::collections::HashMap;

use super::{shown, Declared};
use crate::expand::pretty_name;
use crate::parser::{Expr, Formula, Rel, SetE};
use crate::scene::{Label, Layer, Role, Scene, BREAK, P3};
use crate::views::set_of_sets::{self, bare, braced, matching, name_of, outside, split, Item, Set};
use crate::views::{Claim, Known, Row};

/// 調べる時間 [ms]（時間を固定したテストでは写像の数）
const TIME: f64 = 1000.0;
const STEPS: usize = 300_000;
/// 図に並べる、いちばん多い写像の数
const PICTURED: usize = 81;
/// 文に並べる写像の数
const LISTED: usize = 9;

/// 写像の集まりの書き方
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Asked {
    /// 写像の名前（$Y^X$ なら無い）
    name: Option<String>,
    from: String,
    to: String,
    /// 条件の文（無ければ空）
    cond: String,
}

/// 集合とはっきり分かる文か
fn sure(text: &str) -> bool {
    let t = bare(text);
    if t == "∅" || braced(t).is_some() {
        return true;
    }
    name_of(t).is_some_and(|n| !crate::expand::sliders().contains_key(&n) && (crate::expand::is_set_name(&n) || crate::expand::brace_list(&n)))
}

/// 文の全部が、写像の集まりか
pub(super) fn read(text: &str) -> Option<Asked> {
    let t = bare(text);
    if let Some(right) = named(t) {
        return read(&right);
    }
    if !t.contains(['^', '→']) {
        return None;
    }
    if let Some(inner) = braced(t) {
        let bar = outside(inner, |c| c == '∣');
        let [(k, _)] = bar[..] else { return None };
        let name = name_of(&inner[..k])?;
        let conds = set_of_sets::conjuncts(&inner[k + '∣'.len_utf8()..]);
        let Declared { name: own, from, to } = super::declaration(bare(conds.first()?))?;
        let rest: Vec<String> = conds[1..].iter().map(|c| format!("({c})")).collect();
        return (own == name).then(|| Asked { name: Some(name), from, to, cond: rest.join("∧") });
    }
    // Y^(X)
    let (k, _) = *outside(t, |c| c == '^').first().filter(|_| outside(t, |c| c == '^').len() == 1)?;
    let up = t[k + 1..].trim();
    if !up.starts_with('(') || matching(up) != Some(up.len() - 1) {
        return None;
    }
    let (to, from) = (t[..k].trim(), up[1..up.len() - 1].trim());
    // 補集合 A^(c)・転置の字は、集合に決めていなければ当たらない
    ((sure(to) || matches!(to, "ℝ" | "ℤ" | "ℕ" | "ℚ")) && sure(from)).then(|| Asked { name: None, from: from.into(), to: to.into(), cond: String::new() })
}

/// 引き受けた行の種類の文
const LABEL: &str = "写像の集まり";

/// 定義の行 `F=⦃f∣(f:X→Y)⦄`・`F=Y^(X)` なら、名前と右辺
pub(super) fn definition(line: &str) -> Option<(String, Asked)> {
    let marks = outside(line, |c| "=∈⊆∧∨⇒⇔<>≤≥≠".contains(c));
    let [(k, '=')] = marks[..] else { return None };
    let name = name_of(&line[..k]).filter(|n| crate::expand::definable(n))?;
    Some((name, read(&line[k + 1..])?))
}

/// 定義の行を引き受ける（数・集合の定義として読ませない）
pub fn claim(line: &str, known: &Known) -> Option<Claim> {
    let (left, right) = line.split_once('=')?;
    let right = bare(right);
    let set = |t: &str| {
        let t = bare(t);
        t == "∅" || braced(t).is_some() || name_of(t).is_some_and(|n| !known.params.contains_key(&n) && known.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, r)| name_of(h).as_ref() == Some(&n) && (braced(bare(r)).is_some() || r.trim() == "∅"))))
    };
    let maps = right.contains('→') && read(right).is_some() || right.split_once("^(").is_some_and(|(y, x)| x.strip_suffix(')').is_some_and(|x| matching(&right[y.len() + 1..]) == Some(right.len() - y.len() - 2) && set(y) && set(x)));
    let name = name_of(left).filter(|n| maps && crate::expand::definable(n) && !known.params.contains_key(n))?;
    let mut c = Claim::new(LABEL, line, &[&name]);
    c.value = Some(|_, _, u| Err(format!("{0} は写像の集まりなので、式の中では使えません（{0} だけの行・個数 |{0}| で使ってください）", u.name)));
    Some(c)
}

/// 決めた名前なら、その右辺
fn named(t: &str) -> Option<String> {
    let n = name_of(t)?;
    let defs = crate::expand::current_defs();
    let line = defs.views.get(&n).filter(|c| c.label == LABEL)?.line.clone();
    crate::expand::note_used(&n);
    Some(line.split_once('=')?.1.trim().to_string())
}

/// 字の並びだけで、写像の集まりがあるかもしれないか
pub(crate) fn maybe(text: &str) -> bool {
    text.contains('→') && text.contains('⦃') || text.contains("^(") || crate::expand::current_defs().views.iter().any(|c| c.label == LABEL)
}

/// 文の全部が、写像の集まりか（個数の命令に替えてよいか）
pub(crate) fn is(text: &str) -> bool {
    maybe(text) && read(text).is_some()
}

/// 個数（写像の集まりでなければ None）
pub(crate) fn count(text: &str) -> Option<Result<f64, String>> {
    Some(Maps::of(read(text)?).and_then(|m| m.count()))
}

/// 両側の集合を読んだもの
struct Maps {
    asked: Asked,
    from: Set,
    to: Set,
}

/// 冪 nᵐ の文
fn power(n: usize, m: usize) -> String {
    let up: String = m.to_string().chars().map(|c| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(c as usize - '0' as usize).unwrap_or(c)).collect();
    format!("{n}{up}")
}

impl Maps {
    fn of(asked: Asked) -> Result<Maps, String> {
        let (from, to) = (set_of_sets::set_of(&asked.from)?, set_of_sets::set_of(&asked.to)?);
        Ok(Maps { asked, from, to })
    }

    /// 条件の無い個数（無限なら ∞）と、その文
    fn total(&self) -> (f64, String) {
        let size = |s: &Set| s.count().unwrap_or(f64::INFINITY);
        let (m, n) = (size(&self.from), size(&self.to));
        let v = match (m, n) {
            (0.0, _) => 1.0,
            (_, 0.0) => 0.0,
            (_, 1.0) => 1.0,
            _ => n.powf(m),
        };
        let text = if m.is_finite() && n.is_finite() && v.is_finite() {
            // 正確に書ける大きさまで
            let whole = if v < 9e15 { crate::views::table::number_text(v) } else { format!("約 {}", crate::sig3(v)) };
            format!("{} = {whole} 個", power(n as usize, m as usize))
        } else {
            "無限個".into()
        };
        (v, text)
    }

    fn count(&self) -> Result<f64, String> {
        if self.asked.cond.is_empty() {
            return match self.total() {
                (v, _) if v < 9e15 => Ok(v),
                (_, t) => Err(format!("写像の個数は {t} です")),
            };
        }
        self.kept(None).map(|(n, _)| n as f64)
    }

    /// 並べられる両側の元
    fn lists(&self) -> Result<(Vec<Item>, Vec<Item>), String> {
        let list = |s: &Set| s.listed().ok().and_then(|t| t.items().map(<[Item]>::to_vec)).ok_or_else(|| format!("{} は無限個の元を持つので、写像を 1 つずつ調べられません", s.text()));
        Ok((list(&self.from)?, list(&self.to)?))
    }

    /// 条件に合う写像の数と、初めの `most` 個（値の番号）
    fn kept(&self, most: Option<usize>) -> Result<(usize, Vec<Vec<usize>>), String> {
        let (xs, ys) = self.lists()?;
        let name = self.asked.name.clone().unwrap_or_default();
        let mut tester = if self.asked.cond.is_empty() { None } else { Some(Tester::new(&name, &self.asked.cond, &xs, &ys)?) };
        let mut at = vec![0usize; xs.len()];
        let (mut n, mut found, mut seen) = (0usize, Vec::new(), 0usize);
        if ys.is_empty() && !xs.is_empty() {
            return Ok((0, found));
        }
        let start = crate::timing::now_ms();
        loop {
            seen += 1;
            let late = if crate::mesh::fixed_timing() { seen > STEPS } else { seen % 256 == 0 && crate::timing::now_ms() - start > TIME };
            if late {
                return Err(format!("計算が大きすぎます（写像 {} のうち {seen} 個まで調べました）", self.total().1));
            }
            let ok = match &mut tester {
                Some(t) => t.holds(&at)?,
                None => true,
            };
            if ok {
                n += 1;
                if most.is_some_and(|m| found.len() < m) {
                    found.push(at.clone());
                }
            }
            // 次の写像（右の元から順に増やす）
            let Some(k) = (0..xs.len()).rev().find(|&k| at[k] + 1 < ys.len()) else { break };
            at[k] += 1;
            at[k + 1..].fill(0);
        }
        Ok((n, found))
    }
}

// ---------------------------------------------------------------------------
// 条件
// ---------------------------------------------------------------------------

/// 数か元の式。元は、溜めた元の番号で持つ（等しいかは番号で決まる）
enum Side {
    Var(usize),
    Const(usize),
    /// f(式)
    Map(Box<Side>),
    /// ほかの式: 中の f(…) と束縛した文字を、仮の文字に替えたもの
    Calc { e: Expr, holes: Vec<(String, Side)>, known: RefCell<HashMap<Vec<usize>, usize>> },
}

enum Test {
    Known(bool),
    And(Vec<Test>),
    Or(Vec<Test>),
    Not(Box<Test>),
    Iff(Box<Test>, Box<Test>),
    /// すべて（偽なら、ある）・文字の番号・動く元
    Each(bool, usize, Vec<usize>, Box<Test>),
    Same(Side, Side),
    Less { strict: bool, a: Side, b: Side },
    /// 並べた集合の元か
    Among(Side, Set, RefCell<HashMap<usize, bool>>),
}

struct Tester {
    test: Test,
    /// 溜めた元（違うものだけ）
    pool: RefCell<Vec<Item>>,
    /// 溜めた元の番号 → 定義域の番号
    index: RefCell<HashMap<usize, Option<usize>>>,
    xs: Vec<Item>,
    /// 行き先の元の、溜めた番号
    ys: Vec<usize>,
}

struct Reader<'a> {
    name: &'a str,
    pool: Vec<Item>,
    /// 束縛した文字
    letters: Vec<String>,
}

/// 元を溜めて、番号を返す
fn intern(pool: &mut Vec<Item>, i: Item) -> usize {
    if let Some(k) = pool.iter().position(|p| p.same(&i) == Some(true)) {
        return k;
    }
    pool.push(i);
    pool.len() - 1
}

impl Reader<'_> {
    fn side(&mut self, e: &Expr) -> Result<Side, String> {
        if let Expr::Var(n) = e {
            if let Some(k) = self.letters.iter().rposition(|l| l == n) {
                return Ok(Side::Var(k));
            }
        }
        if let Expr::Apply { name, primes: 0, args } = e {
            if name == self.name {
                let arg = if let [one] = args.as_slice() { one.clone() } else { Expr::Tuple(args.clone()) };
                return Ok(Side::Map(Box::new(self.side(&arg)?)));
            }
        }
        // 札 a・決まった数
        if !self.depends(e) {
            let i = match e {
                Expr::Var(n) if self.pool.iter().any(|p| matches!(p, Item::Tag(t) if t == n)) => Item::Tag(n.clone()),
                e => set_of_sets::item_at(e).map_err(|_| "条件の中の数の値が決まりません".to_string())?,
            };
            return Ok(Side::Const(intern(&mut self.pool, i)));
        }
        // f(…) と文字を、仮の文字に
        let holes: RefCell<Vec<(String, Expr)>> = RefCell::default();
        let made = e.rewrite(&|e| {
            let own = matches!(e, Expr::Apply { name, primes: 0, .. } if name == self.name) || matches!(e, Expr::Var(n) if self.letters.contains(n));
            own.then(|| {
                let mut h = holes.borrow_mut();
                let name = h.iter().find(|x| x.1 == *e).map(|x| x.0.clone()).unwrap_or_else(|| {
                    let n = format!("#hole{}", h.len());
                    h.push((n.clone(), e.clone()));
                    n
                });
                Expr::Var(name)
            })
        });
        let holes = holes.into_inner().into_iter().map(|(n, e)| Ok((n, self.side(&e)?))).collect::<Result<_, String>>()?;
        Ok(Side::Calc { e: made, holes, known: RefCell::default() })
    }

    /// 写像か束縛した文字を使う式か
    fn depends(&self, e: &Expr) -> bool {
        let hit = std::cell::Cell::new(false);
        e.rewrite(&|e| {
            let own = matches!(e, Expr::Apply { name, .. } if name == self.name) || matches!(e, Expr::Var(n) if self.letters.contains(n));
            hit.set(hit.get() || own);
            None
        });
        hit.get()
    }

    fn test(&mut self, f: &Formula) -> Result<Test, String> {
        let all = |r: &mut Self, v: &[Formula]| v.iter().map(|g| r.test(g)).collect::<Result<Vec<_>, _>>();
        let not = |t: Test| Test::Not(Box::new(t));
        Ok(match f {
            Formula::True => Test::Known(true),
            Formula::False => Test::Known(false),
            Formula::And(v) => Test::And(all(self, v)?),
            Formula::Or(v) => Test::Or(all(self, v)?),
            Formula::Not(a) => not(self.test(a)?),
            Formula::Implies(a, b) => Test::Or(vec![not(self.test(a)?), self.test(b)?]),
            Formula::Iff(a, b) => Test::Iff(Box::new(self.test(a)?), Box::new(self.test(b)?)),
            Formula::Xor(a, b) => not(Test::Iff(Box::new(self.test(a)?), Box::new(self.test(b)?))),
            Formula::Nand(a, b) => not(Test::And(vec![self.test(a)?, self.test(b)?])),
            Formula::Nor(a, b) => not(Test::Or(vec![self.test(a)?, self.test(b)?])),
            Formula::Ne(a, b) => not(Test::Same(self.side(a)?, self.side(b)?)),
            Formula::Chain(c) => {
                let mut out = Vec::new();
                for (k, rel) in c.rels.iter().enumerate() {
                    let (a, b) = (self.side(&c.exprs[k])?, self.side(&c.exprs[k + 1])?);
                    out.push(match rel {
                        Rel::Eq => Test::Same(a, b),
                        Rel::Lt => Test::Less { strict: true, a, b },
                        Rel::Le => Test::Less { strict: false, a, b },
                        Rel::Gt => Test::Less { strict: true, a: b, b: a },
                        Rel::Ge => Test::Less { strict: false, a: b, b: a },
                    });
                }
                Test::And(out)
            }
            Formula::In(p, s) => Test::Among(self.side(p)?, self.set(s)?, RefCell::default()),
            Formula::Quant { exists, var, range, body } => {
                let range = range.as_ref().ok_or_else(|| format!("{var} の動く集合を書いてください（∀{var} ∈ X のように）"))?;
                let set = self.set(range)?;
                let items = set.listed().ok().and_then(|t| t.items().map(<[Item]>::to_vec)).ok_or_else(|| format!("{var} の動く集合 {} は無限個の元を持つので、調べ切れません", set.text()))?;
                let over = items.into_iter().map(|i| intern(&mut self.pool, i)).collect();
                self.letters.push(var.clone());
                let body = self.test(body);
                let slot = self.letters.len() - 1;
                self.letters.pop();
                Test::Each(!*exists, slot, over, Box::new(body?))
            }
            _ => return Err("写像の集まりの条件は、f(x) の入った等式・不等式・∈ と、∧∨¬⇒⇔・∀∃ で書いてください".into()),
        })
    }

    fn set(&self, s: &SetE) -> Result<Set, String> {
        set_of_sets::set_value(s)
    }
}

impl Tester {
    fn new(name: &str, cond: &str, xs: &[Item], ys: &[Item]) -> Result<Tester, String> {
        let mut names = crate::expand::names();
        names.push(name.into());
        crate::views::note_sliders(cond, &crate::expand::sliders());
        let f = crate::parser::parse_formula(cond, &names).map_err(|e| format!("条件を読めません: {e}"))?;
        let mut r = Reader { name, pool: Vec::new(), letters: Vec::new() };
        for x in xs {
            intern(&mut r.pool, x.clone());
        }
        let own = ys.iter().map(|y| intern(&mut r.pool, y.clone())).collect();
        let test = r.test(&f)?;
        Ok(Tester { test, pool: RefCell::new(r.pool), index: RefCell::default(), xs: xs.to_vec(), ys: own })
    }

    /// 値の番号の並び `at` の写像で、条件が成り立つか
    fn holds(&mut self, at: &[usize]) -> Result<bool, String> {
        self.eval(&self.test, at, &mut Vec::new())
    }

    fn eval(&self, t: &Test, at: &[usize], env: &mut Vec<usize>) -> Result<bool, String> {
        Ok(match t {
            Test::Known(b) => *b,
            Test::And(v) => {
                for t in v {
                    if !self.eval(t, at, env)? {
                        return Ok(false);
                    }
                }
                true
            }
            Test::Or(v) => {
                for t in v {
                    if self.eval(t, at, env)? {
                        return Ok(true);
                    }
                }
                false
            }
            Test::Not(t) => !self.eval(t, at, env)?,
            Test::Iff(a, b) => self.eval(a, at, env)? == self.eval(b, at, env)?,
            Test::Each(every, slot, over, body) => {
                debug_assert_eq!(*slot, env.len());
                let mut out = *every;
                for i in over {
                    env.push(*i);
                    let v = self.eval(body, at, env);
                    env.pop();
                    if v? != *every {
                        out = !*every;
                        break;
                    }
                }
                out
            }
            Test::Same(a, b) => self.side(a, at, env)? == self.side(b, at, env)?,
            Test::Less { strict, a, b } => {
                let (a, b) = (self.side(a, at, env)?, self.side(b, at, env)?);
                if a == b {
                    return Ok(!*strict);
                }
                let pool = self.pool.borrow();
                match (&pool[a], &pool[b]) {
                    (Item::Point(p), Item::Point(q)) if p.len() == 1 && q.len() == 1 => p[0].cmp(&q[0]).is_lt(),
                    (p, q) => return Err(format!("{} と {} は数でないので、大小は比べられません", p.text(), q.text())),
                }
            }
            Test::Among(p, s, known) => {
                let i = self.side(p, at, env)?;
                if let Some(v) = known.borrow().get(&i) {
                    return Ok(*v);
                }
                let v = s.has(&self.pool.borrow()[i]).ok_or_else(|| format!("{} に入るかどうかを、数値では決められません", s.text()))?;
                known.borrow_mut().insert(i, v);
                v
            }
        })
    }

    fn side(&self, s: &Side, at: &[usize], env: &[usize]) -> Result<usize, String> {
        match s {
            Side::Var(k) => Ok(env[*k]),
            Side::Const(i) => Ok(*i),
            Side::Map(a) => {
                let i = self.side(a, at, env)?;
                let known = self.index.borrow().get(&i).copied();
                let k = known.unwrap_or_else(|| {
                    let k = self.xs.iter().position(|x| x.same(&self.pool.borrow()[i]) == Some(true));
                    self.index.borrow_mut().insert(i, k);
                    k
                });
                let k = k.ok_or_else(|| format!("{} は定義域の元ではないので、そこでの値はありません", self.pool.borrow()[i].text()))?;
                Ok(self.ys[at[k]])
            }
            Side::Calc { e, holes, known } => {
                let key = holes.iter().map(|h| self.side(&h.1, at, env)).collect::<Result<Vec<_>, _>>()?;
                if let Some(v) = known.borrow().get(&key) {
                    return Ok(*v);
                }
                let values: Vec<Expr> = {
                    let pool = self.pool.borrow();
                    key.iter().map(|i| pool[*i].number_expr().ok_or_else(|| format!("{} は数でないので、計算できません", pool[*i].text()))).collect::<Result<_, _>>()?
                };
                let e = e.substitute(&|n: &str| holes.iter().position(|h| h.0 == n).map(|k| values[k].clone()));
                let item = set_of_sets::item_at(&e)?;
                let v = intern(&mut self.pool.borrow_mut(), item);
                known.borrow_mut().insert(key, v);
                Ok(v)
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 行
// ---------------------------------------------------------------------------

/// 写像の集まりだけの行
pub(super) fn row(row: &Row, asked: Asked) -> Result<Scene, String> {
    let m = Maps::of(asked)?;
    let (from, to) = (shown(&m.asked.from), shown(&m.asked.to));
    let head = match &m.asked.name {
        None => format!("写像 {from} → {to} の全部"),
        Some(f) if m.asked.cond.is_empty() => format!("写像 {}: {from} → {to} の全部", pretty_name(f)),
        Some(f) => format!("条件に合う写像 {}: {from} → {to}", pretty_name(f)),
    };
    let (all, text) = m.total();
    let sizes = |s: &mut Scene| {
        if m.from.count() == Some(0.0) {
            s.note("定義域が空集合なので、写像は空写像の 1 個だけ（矢印が 1 本も無い）");
        } else if m.to.count() == Some(0.0) {
            s.note("終域が空集合なので、元を写す相手が無く、写像は 0 個");
        } else if let (Some(a), Some(b)) = (m.from.count(), m.to.count()) {
            s.note(format!("{a} 個の元のそれぞれに、値の選び方が {b} 通り"));
        }
    };
    if m.asked.cond.is_empty() {
        let mut s = Scene::new(format!("{head}（{text}）"));
        sizes(&mut s);
        if row.draw && all <= PICTURED as f64 {
            let found = m.kept(Some(PICTURED))?.1;
            picture(row, &mut s, &m, &found)?;
        } else if all.is_finite() && row.draw {
            s.note(format!("個数が多いので、1 つずつは並べません（{PICTURED} 個まで）"));
        }
        return Ok(s);
    }
    let (n, found) = m.kept(Some(PICTURED))?;
    let mut s = Scene::new(format!("{head}（{n} 個。写像の総数は {text}）"));
    if row.draw {
        picture(row, &mut s, &m, &found)?;
        if n > found.len() {
            s.note(format!("図は初めの {} 個", found.len()));
        }
    }
    Ok(s)
}

/// 写像ごとの小さな矢印の図を、升に並べる
fn picture(row: &Row, s: &mut Scene, m: &Maps, found: &[Vec<usize>]) -> Result<(), String> {
    let (xs, ys) = m.lists()?;
    if found.is_empty() {
        return Ok(());
    }
    let values = |at: &[usize]| format!("({})", at.iter().map(|k| ys[*k].text()).collect::<Vec<_>>().join(", "));
    if !xs.is_empty() {
        let order: Vec<String> = xs.iter().map(Item::text).collect();
        let list: Vec<String> = found.iter().take(LISTED).map(|f| values(f)).collect();
        s.note(format!("{} での値の並び: {}{}", order.join(", "), list.join("、"), if found.len() > LISTED { "、…" } else { "" }));
    }
    let tall = xs.len().max(ys.len()).max(1) as f64;
    let (w, h) = (3.0, tall * 0.5 + 1.1);
    // 画面の縦横の比に近くなる列の数
    let columns = ((found.len() as f64 * h / w * 1.4).sqrt().ceil() as usize).clamp(1, found.len());
    let rows = found.len().div_ceil(columns);
    let place = |p: [f64; 2]| if row.flat { row.place(&[p[0], p[1], 0.0]) } else { row.place(&[p[0], 0.0, p[1]]) };
    let y = |k: usize, n: usize| ((n as f64 - 1.0) / 2.0 - k as f64) * 0.5;
    let (mut lines, mut left, mut hit, mut missed, mut tags, mut pieces, mut frames): (Vec<P3>, Vec<P3>, Vec<P3>, Vec<P3>, Vec<String>, Vec<u32>, Vec<P3>) = Default::default();
    let picked = row.settings.text("mapat").and_then(|t| t.trim().parse::<usize>().ok()).filter(|k| *k < found.len());
    for (j, f) in found.iter().enumerate() {
        let c = [(j % columns) as f64 * w - (columns as f64 - 1.0) * w / 2.0, (rows as f64 - 1.0) * h / 2.0 - (j / columns) as f64 * h];
        let start = |k: usize| place([c[0] - 0.6, c[1] + y(k, xs.len())]);
        let end = |k: usize| place([c[0] + 0.6, c[1] + y(k, ys.len())]);
        pieces.push(lines.len() as u32);
        tags.push(xs.iter().zip(f).map(|(x, k)| format!("{} → {}", x.text(), ys[*k].text())).collect::<Vec<_>>().join("、"));
        for (k, v) in f.iter().enumerate() {
            lines.extend([start(k), end(*v), BREAK]);
        }
        left.extend((0..xs.len()).map(start));
        for k in 0..ys.len() {
            if f.contains(&k) { hit.push(end(k)) } else { missed.push(end(k)) }
        }
        let (a, b) = (h / 2.0 - 0.12, 1.32);
        let corners = [[c[0] - b, c[1] - a], [c[0] + b, c[1] - a], [c[0] + b, c[1] + a], [c[0] - b, c[1] + a], [c[0] - b, c[1] - a]].map(place);
        if picked == Some(j) {
            s.line(Layer::new(Role::Result, &corners));
        } else {
            frames.extend(corners.into_iter().chain([BREAK]));
        }
    }
    // 押す前も後も同じ行数（押したときに、下の行が動かないように）
    s.note(format!("押した写像: {}", picked.map_or("まだありません（矢印を押すと、値を表示します）", |j| if tags[j].is_empty() { "空写像" } else { tags[j].as_str() })));
    s.line(Layer::new(Role::Faint, &frames));
    if !lines.is_empty() {
        let mut l = Layer::new(Role::Main, &lines);
        l.pieces = pieces;
        l.tags = tags;
        l.pick = "mapat".into();
        s.line(l);
    }
    for (points, role, title) in [(&left, Role::Closed, ""), (&hit, Role::Closed, ""), (&missed, Role::Open, "届かない")] {
        if !points.is_empty() {
            s.point(Layer::new(role, points).named(title));
        }
    }
    // 元の名前は、左上の升にだけ
    if xs.len().max(ys.len()) <= 8 {
        let c = [-(columns as f64 - 1.0) * w / 2.0, (rows as f64 - 1.0) * h / 2.0];
        let px = crate::views::numbers::pixel(row);
        for (k, x) in xs.iter().enumerate() {
            let t = x.text();
            s.labels.push(Label { at: place([c[0] - 0.68 - (t.chars().count() as f64 * 8.0 + 10.0) * px, c[1] + y(k, xs.len())]), text: t, role: Role::Aux });
        }
        for (k, v) in ys.iter().enumerate() {
            s.labels.push(Label { at: place([c[0] + 0.7, c[1] + y(k, ys.len())]), text: v.text(), role: Role::Aux });
        }
    }
    Ok(())
}

/// `f∈Y^(X)`・`f∉Y^(X)` の行の、写像の名前と集まり
pub(super) fn membership(source: &str) -> Option<(String, bool, Asked)> {
    let marks = outside(source, |c| "=∈∉⊆∧∨⇒⇔".contains(c));
    let [(k, c @ ('∈' | '∉'))] = marks[..] else { return None };
    let asked = read(&source[k + c.len_utf8()..]).filter(|a| a.cond.is_empty())?;
    Some((name_of(&source[..k])?, c == '∈', asked))
}

impl Asked {
    /// 両側の集合の文
    pub(super) fn sides(&self) -> (&str, &str) {
        (&self.from, &self.to)
    }
}

/// 等式・式の中の写像の集まりが、個数でなく裸で使われていないか（`split` は、辺ごとに見るため）
pub(super) fn compared(source: &str) -> Option<(Asked, Asked, bool)> {
    let marks = outside(source, |c| "=≠∈⊆∧∨⇒⇔<>≤≥".contains(c));
    let [(_, c @ ('=' | '≠'))] = marks[..] else { return None };
    let sides = split(source, |d| d == c);
    Some((read(sides[0])?, read(sides[1])?, c == '='))
}

/// 2 つの写像の集まりが同じか（どちらも条件が無いとき）: 両側の集合が同じ（X が空なら、行き先によらない。どちらも 0 個でも同じ空集合）
pub(super) fn same(a: Asked, b: Asked) -> Result<Option<bool>, String> {
    let (a, b) = (Maps::of(a)?, Maps::of(b)?);
    if !a.asked.cond.is_empty() || !b.asked.cond.is_empty() {
        let (p, q) = (a.graphs()?, b.graphs()?);
        return Ok(p.same(&q));
    }
    let empty = |m: &Maps| m.total().0 == 0.0;
    if empty(&a) || empty(&b) {
        return Ok(Some(empty(&a) == empty(&b)));
    }
    Ok(match a.from.same(&b.from) {
        Some(true) if a.from.count() == Some(0.0) => Some(true),
        Some(true) => a.to.same(&b.to),
        other => other,
    })
}

impl Maps {
    /// 写像を、グラフ（元と値の 2 つ組の集合）の集まりに
    fn graphs(&self) -> Result<Set, String> {
        let (xs, ys) = self.lists()?;
        let found = self.kept(Some(20_000))?.1;
        // 組 (x, y) は、2 つの元の集合の集合 {{0, x}, {1, y}} の形で持つ（元の種類によらない）
        let pair = |x: &Item, y: &Item| {
            let tagged = |k: i32, i: &Item| Item::Set(Set::of(vec![Item::Set(Set::of(vec![set_of_sets::whole_item(k)])), Item::Set(Set::of(vec![Item::Set(Set::of(vec![i.clone()]))]))]));
            Item::Set(Set::of(vec![tagged(0, x), tagged(1, y)]))
        };
        Ok(Set::of(found.iter().map(|f| Item::Set(Set::of(xs.iter().zip(f).map(|(x, k)| pair(x, &ys[*k])).collect()))).collect()))
    }
}
