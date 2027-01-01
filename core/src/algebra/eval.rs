//! 代数の番号の表を作り、式・文を表で調べる。
//!
//! 数は分数で正確に計算する。演算の値が台に入らなければ、その組を言って止める。表を作り終わらないとき（元が何百個もある）は時間で区切り、
//! 続きは次の頼みで進める（`crate::timing`）

use fieldnum::trees::CollectTree as _;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use fieldnum::finite_algebra::{check, Finite, Found, Goal, Node, Op};

use super::ordered::Poset;
use super::read::{parens, set_text, Form, OpDef, OpTable, Role, Source};
use super::rewrite::{Ast, Reader, Sign};
use super::{hidden, Asked, Flavor, World};
use crate::eval::Params;
use crate::exact::num::Rat;
use crate::parser::{Expr, Formula, Tok};
use crate::value_logic::finite::Truth;
use crate::views::split_args;

/// 代数の元
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Elem {
    Num(Rat),
    /// 札
    Tag(String),
    /// 部分集合（[`Algebra::atoms`] の番号。小さい順）
    Set(Vec<u32>),
    Tuple(Vec<Rat>),
}

/// 計算できる形にした代数
#[derive(Debug, Clone, PartialEq)]
pub struct Algebra {
    pub name: String,
    pub elems: Vec<Elem>,
    /// 部分集合の元の札
    pub atoms: Vec<String>,
    /// 番号の表（台が無限なら None）
    pub finite: Option<Finite>,
    /// 演算 1 つの構造
    pub single: bool,
    /// 構造の演算の記号（演算 1 つのとき）
    pub sign: char,
    /// 表の指紋（続きを覚える鍵）
    pub stamp: String,
    /// 含意を決めているか（決めていなくても、2 つの定義が一致すれば `finite.imp` は入る）
    pub implied: bool,
    /// 順序だけで決めた代数（`K=(D,≼)`）か
    pub ordered: bool,
    /// ほかの代数から作ったなら、元の、もとの代数での意味
    pub(crate) made: Option<crate::views::set_algebra::derived::Made>,
}

/// 調べた答え
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Verdict {
    /// 全部の組（数）で確かめた
    Checked(u64),
    /// 反例（文字と値）
    Counter(Vec<(String, String)>),
    /// 途中まで（調べた組の数）
    Tried(u64),
}

/// 表を作る元の数の上限（表は元の数の 2 乗の大きさ。これより多ければ表を作らず、演算の式だけで計算する）
const LARGE: usize = 2048;
/// 決めていない含意の 2 つの定義を比べる元の数の上限（元の数の 3 乗の時間）
const IMPLIED: usize = 256;
/// 覚えておく代数の数
const KEPT: usize = 12;

type Table = Result<Rc<Algebra>, String>;

thread_local! {
    /// 作った表（鍵は、代数の行と、式の一覧・スライダーの指紋）
    static TABLES: RefCell<Vec<(String, Table)>> = const { RefCell::new(Vec::new()) };
    /// 今の式の一覧で作った代数
    static BUILT: RefCell<BTreeMap<String, Rc<Algebra>>> = const { RefCell::new(BTreeMap::new()) };
}

/// 今の式の一覧の代数を忘れる
pub(super) fn forget() {
    BUILT.with(|b| b.borrow_mut().clear());
}

/// 今の式の一覧で、もう作った代数
pub(super) fn built(k: &str) -> Option<Rc<Algebra>> {
    BUILT.with(|b| b.borrow().get(k).cloned())
}

/// 名前から代数（まだなら表を作る。代数の行が無い・誤り・途中なら None）
#[allow(dead_code)]
pub(crate) fn find(name: &str, params: &Params) -> Option<Rc<Algebra>> {
    if let Some(a) = built(name) {
        return Some(a);
    }
    table(name, params).ok().flatten()
}

/// 代数 `k` の表。途中で時間が来たら Ok(None)
pub(crate) fn table(k: &str, params: &Params) -> Result<Option<Rc<Algebra>>, String> {
    let world = super::world();
    let source = world.source(k)?;
    if source.order.is_some() {
        let Some(p) = poset(k, params)? else { return Ok(None) };
        if let Some(e) = &p.problem {
            return Err(e.clone());
        }
        BUILT.with(|b| b.borrow_mut().insert(k.into(), p.algebra.clone()));
        return Ok(Some(p.algebra.clone()));
    }
    let key = crate::timing::digest(&[&"algebra", &*source, params, &crate::expand::current_defs()]);
    if let Some(t) = TABLES.with(|t| t.borrow().iter().find(|x| x.0 == key).map(|x| x.1.clone())) {
        return t.map(|a| {
            BUILT.with(|b| b.borrow_mut().insert(k.into(), a.clone()));
            Some(a)
        });
    }
    let derived = source.derived.as_ref().map(|d| crate::views::set_algebra::derived::build(k, d, params).map(|mut a| {
        a.stamp = key.clone();
        Some(a)
    }));
    let made = match derived.map_or_else(|| Build::new(&source, world.flavor(&source), params, &key).and_then(|mut b| b.run()), |d| d) {
        Ok(None) => return Ok(None),
        Ok(Some(a)) => Ok(Rc::new(a)),
        Err(e) => Err(e),
    };
    TABLES.with(|t| {
        let mut t = t.borrow_mut();
        if t.len() >= KEPT {
            let _ = t.remove(0);
        }
        t.push((key, made.clone()));
    });
    made.map(|a| {
        BUILT.with(|b| b.borrow_mut().insert(k.into(), a.clone()));
        Some(a)
    })
}

/// 順序だけで決めた代数の、元と順序（束でなくてもよい）。途中で時間が来たら Ok(None)
pub(crate) fn poset(k: &str, params: &Params) -> Result<Option<Rc<Poset>>, String> {
    let world = super::world();
    ordered_source(&*world.source(k)?, params)
}

/// 行に直に書いた台と順序も調べる（`{hasse}(D,≼)`）
pub(crate) fn ordered_source(source: &Source, params: &Params) -> Result<Option<Rc<Poset>>, String> {
    let key = crate::timing::digest(&[&"poset", source, params, &crate::expand::current_defs()]);
    let b = Build::new(source, Flavor::Table, params, &key)?;
    if source.carrier.as_ref().is_none_or(|c| c.form == Form::Infinite) {
        return Err(format!("{} の台の元を並べられません（有限の集合にしてください）", source.name));
    }
    if b.a.elems.len() > LARGE {
        return Err(format!("{} の元が {} 個あるので、順序の表を作れません", source.name, b.a.elems.len()));
    }
    super::ordered::poset(source, b.a, params, &key)
}

/// 式の一覧に無い 1 文字を `n` 個（`plain`: 座標の名前を使わない。関係 p ≼ q の左右）
pub(super) fn fresh(n: usize, plain: bool) -> Option<Vec<String>> {
    let world = super::world();
    let letters = if plain { "pqabcdsuvkmnghfjl" } else { "xyzwabcdpqrsuvkmnghtfjl" };
    let free: Vec<String> = letters.chars().map(String::from).filter(|c| !world.names.contains(c)).take(n).collect();
    (free.len() == n).then_some(free)
}

/// 値の決まらない組の番号（[`Opened`]）
pub(crate) const NO_VALUE: u32 = u32::MAX;

/// 演算が台に閉じていなくても作る表（文書 31 の LF6。`crate::structure` が、閉じていない組・決まらない組を見せるのに使う）
#[derive(Debug, Clone)]
pub(crate) struct Opened {
    /// 台の元 n 個と、その後ろに、演算で出てきた台の外の値
    pub a: Algebra,
    pub n: usize,
    /// ∧ の表と、（あれば）∨ の表。`x * n + y` 番目に値の番号。n 以上なら台の外、[`NO_VALUE`] なら値が決まらない
    pub tables: Vec<Vec<u32>>,
}

/// 組の行 `k` の、閉じているとは限らない演算の表。台が無限なら `n` は 0。途中で時間が来たら Ok(None)
pub(crate) fn open_table(k: &str, params: &Params) -> Result<Option<Opened>, String> {
    let world = super::world();
    let source = world.source(k)?;
    // 直積・商のような、ほかの代数から作った組
    if source.derived.is_some() {
        let Some(a) = table(k, params)? else { return Ok(None) };
        let Some(f) = &a.finite else { return Ok(Some(Opened { a: (*a).clone(), n: 0, tables: Vec::new() })) };
        let tables = if a.single { vec![f.meet.clone()] } else { vec![f.meet.clone(), f.join.clone()] };
        return Ok(Some(Opened { a: (*a).clone(), n: f.n, tables }));
    }
    // 行列・複素数・関数を並べた台（文書 43 の OP3）
    let things = super::things::open(&source, |elems| Algebra { name: source.name.clone(), elems, atoms: Vec::new(), finite: None, single: source.single, sign: single_sign(&source), stamp: crate::timing::digest(&[&"things", &*source, params, &crate::expand::current_defs()]), implied: false, ordered: false, made: None }, params)?;
    if things.is_some() {
        return Ok(things);
    }
    let key = crate::timing::digest(&[&"open", &*source, params, &crate::expand::current_defs()]);
    let mut b = Build::new(&source, world.flavor(&source), params, &key)?;
    let n = b.a.elems.len();
    let mut out = Opened { a: b.a.clone(), n, tables: Vec::new() };
    if n > LARGE {
        return Err(format!("{k} の元が {n} 個あるので、演算の表を作れません（{LARGE} 個までにしてください）"));
    }
    if n == 0 {
        return Ok(Some(out));
    }
    for role in [Role::And, Role::Or] {
        let Some(op) = source.ops.get(&role) else { continue };
        let calc = b.calc(role, op)?;
        let Some(t) = b.fill_open(role, &calc)? else { return Ok(None) };
        out.tables.push(t);
    }
    out.a.elems = std::mem::take(&mut b.a.elems);
    Ok(Some(out))
}

/// 台の元を並べたものと、部分集合の元の札（並べられない台は Err）
pub(crate) fn listed_elements(name: &str, c: &super::Carrier, params: &Params) -> Result<(Vec<Elem>, Vec<String>), String> {
    let s = Source { name: name.to_string(), carrier: Some(c.clone()), ..Source::default() };
    let b = Build::new(&s, Flavor::Table, params, "")?;
    Ok((b.a.elems, b.a.atoms))
}

/// 数の式の値（分数で計算できなければ None）
pub(crate) fn number(text: &str, params: &Params) -> Option<Rat> {
    let e = crate::parser::parse_with(text, &crate::expand::names()).ok()?;
    Truth::new(params).value_at(&[], &e)
}

/// `n` 個の元の部分集合の全部（ビットの組。元の数の少ない順、同じ数なら先の元から）
pub(crate) fn subsets(n: usize) -> Vec<u32> {
    let mut codes: Vec<u32> = (0..1u32 << n).collect();
    codes.sort_by_key(|c| (c.count_ones(), c.reverse_bits() ^ u32::MAX));
    codes
}

fn rat_text(v: &Rat) -> String {
    v.to_string()
}

impl Algebra {
    /// 元の見せ方
    pub fn text(&self, a: u32) -> String {
        match &self.elems[a as usize] {
            Elem::Num(v) => rat_text(v),
            Elem::Tag(t) if self.made.is_some() && t.chars().count() > 1 => t.clone(),
            // 行列・式の値（`things`）は、書いたまま
            Elem::Tag(t) if !t.chars().all(|c| c.is_alphanumeric() || c == '_') || t.starts_with(|c: char| c.is_ascii_digit()) => t.clone(),
            Elem::Tag(t) => crate::expand::screen_name(t),
            Elem::Tuple(v) => format!("({})", v.iter().map(rat_text).collect::<Vec<_>>().join(", ")),
            Elem::Set(v) if v.is_empty() => "∅".into(),
            Elem::Set(v) => format!("{{{}}}", v.iter().map(|k| self.atoms[*k as usize].clone()).collect::<Vec<_>>().join(", ")),
        }
    }

    /// 部分集合の元の札を付ける
    pub(crate) fn with_atoms(mut self, atoms: Vec<String>) -> Algebra {
        self.atoms = atoms;
        self
    }

    /// もとの集合の `k` 番目の元が数か数の組なら、その成分
    pub(crate) fn atom(&self, k: u32) -> Option<Vec<Rat>> {
        let t = self.atoms.get(k as usize)?;
        let one = |t: &str| number(t, &Params::new()).filter(|v| rat_text(v) == t.trim());
        match parens(t).and_then(split_args) {
            Some(v) => v.iter().map(|a| one(&a.text)).collect(),
            None => one(t).map(|v| vec![v]),
        }
    }

    #[allow(dead_code)]
    pub fn latex(&self, a: u32) -> String {
        match &self.elems[a as usize] {
            Elem::Num(v) => {
                let t = rat_text(v);
                match t.split_once('/') {
                    Some((p, q)) => match p.strip_prefix('-') {
                        Some(p) => format!("-\\frac{{{p}}}{{{q}}}"),
                        None => format!("\\frac{{{p}}}{{{q}}}"),
                    },
                    None => t,
                }
            }
            Elem::Set(v) if v.is_empty() => "\\varnothing".into(),
            Elem::Set(_) => self.text(a).replace('{', "\\{").replace('}', "\\}"),
            _ => self.text(a),
        }
    }

    pub fn index(&self, e: &Elem) -> Option<u32> {
        self.elems.iter().position(|x| x == e).map(|k| k as u32)
    }

    /// 式に書いた元（数・札・組・集合）の番号
    pub(crate) fn element(&self, text: &str, params: &Params) -> Option<u32> {
        if let Some(k) = self.made.as_ref().and_then(|m| crate::views::set_algebra::derived::element(m, text, params)) {
            return Some(k);
        }
        if let Some(k) = read_element(text, &self.elems, &self.atoms, params).and_then(|e| self.index(&e)) {
            return Some(k);
        }
        // 名前を付けた集合 A
        let named = self.elems.iter().any(|e| matches!(e, Elem::Set(_))) && text.trim().starts_with(|c: char| c.is_alphabetic() || c == '{');
        // 元が札の集合
        if let Some(letters) = named.then(|| crate::views::set_of_sets::letters_of(text.trim())).flatten() {
            let mut v = letters.iter().map(|l| self.atoms.iter().position(|a| a == l).map(|k| k as u32)).collect::<Option<Vec<_>>>()?;
            v.sort_unstable();
            return self.index(&Elem::Set(v));
        }
        let points = named.then(|| crate::value_logic::finite::points(text.trim(), params)).flatten()?;
        let mut v = points.iter().map(|p| self.atoms.iter().position(|a| p.len() == 1 && *a == rat_text(&p[0])).map(|k| k as u32)).collect::<Option<Vec<_>>>()?;
        v.sort_unstable();
        self.index(&Elem::Set(v))
    }

    /// 指定値の並び
    pub fn designated_text(&self) -> String {
        let Some(f) = &self.finite else { return String::new() };
        format!("{{{}}}", (0..f.n).filter(|k| f.designated[*k]).map(|k| self.text(k as u32)).collect::<Vec<_>>().join(", "))
    }
}

/// 式に書いた元を読む（`elems` は台。札は台にあるものだけ）
fn read_element(text: &str, elems: &[Elem], atoms: &[String], params: &Params) -> Option<Elem> {
    let mut t = text.trim();
    let word = crate::views::unwritten(t);
    let tag = Elem::Tag(word);
    if elems.contains(&tag) {
        return Some(tag);
    }
    if elems.iter().any(|e| matches!(e, Elem::Set(_))) {
        let s = set_text(t);
        if s == "∅" {
            return Some(Elem::Set(Vec::new()));
        }
        // {0,1}^2
        let s = super::read::powered(&s).map_or(s, |v| format!("⦃{}⦄", v.join(",")));
        let inner = s.strip_prefix('⦃')?.strip_suffix('⦄')?;
        let mut v = split_args(inner)?.iter().map(|a| atoms.iter().position(|x| *x == atom_text(&a.text, params)).map(|k| k as u32)).collect::<Option<Vec<u32>>>()?;
        v.sort_unstable();
        v.dedup();
        return Some(Elem::Set(v));
    }
    while let Some(inner) = parens(t) {
        match split_args(inner) {
            Some(v) if v.len() > 1 => return v.iter().map(|a| number(&a.text, params)).collect::<Option<Vec<_>>>().map(Elem::Tuple),
            _ => t = inner,
        }
        if elems.contains(&Elem::Tag(crate::views::unwritten(t))) {
            return Some(Elem::Tag(crate::views::unwritten(t)));
        }
    }
    number(t, params).map(Elem::Num)
}

/// 部分集合の元の札（数は値にそろえる）
fn atom_text(t: &str, params: &Params) -> String {
    // 数の組 (0,1)
    if let Some(v) = parens(t).and_then(split_args).filter(|v| v.len() > 1) {
        return format!("({})", v.iter().map(|a| atom_text(&a.text, params)).collect::<Vec<_>>().join(", "));
    }
    number(t, params).map_or_else(|| crate::views::unwritten(t.trim()), |v| rat_text(&v))
}

/// 演算 1 つの計算のしかた
enum Calc {
    /// 引数の文字と、成分ごとの式
    Exprs(Vec<String>, Vec<Expr>),
    /// 部分集合の式（引数の文字・右辺）
    Sets(Vec<String>, String),
    /// 集合の記号
    Sign(char),
    Complement,
    Listed(Vec<u32>),
    /// 代数の順序で最大（最小）の元: 引数の文字・最大か・動く文字・条件
    Best(Vec<String>, bool, String, Box<Ast>, String),
}

/// 表を作る
struct Build<'a> {
    s: &'a Source,
    flavor: Flavor,
    params: &'a Params,
    key: &'a str,
    a: Algebra,
    at: BTreeMap<Elem, u32>,
    /// 台の元の数（[`Build::fill_open`] が、台の外の値を後ろに足す前の数）
    base: Option<usize>,
}

impl<'a> Build<'a> {
    fn new(s: &'a Source, flavor: Flavor, params: &'a Params, key: &'a str) -> Result<Build<'a>, String> {
        let a = Algebra { name: s.name.clone(), elems: Vec::new(), atoms: Vec::new(), finite: None, single: s.single, sign: single_sign(s), stamp: key.to_string(), implied: s.ops.contains_key(&Role::Imp), ordered: s.order.is_some(), made: None };
        let mut b = Build { s, flavor, params, key, a, at: BTreeMap::new(), base: None };
        b.elements()?;
        // 台が空（$P=(\{\},\mid)$）なら、元を 1 つも取れない
        if b.a.elems.is_empty() && s.carrier.as_ref().is_some_and(|c| matches!(c.form, Form::Listed(_) | Form::Family) || matches!(c.form, Form::Set { .. }) && b.flavor != Flavor::Rule) {
            return Err(format!("{} の台が空なので、演算の表を作れません（元を 1 つ以上書いてください）", b.name()));
        }
        b.at = b.a.elems.iter().enumerate().map(|(k, e)| (e.clone(), k as u32)).collect_tree();
        Ok(b)
    }

    fn name(&self) -> &str {
        &self.s.name
    }

    fn elements(&mut self) -> Result<(), String> {
        let Some(c) = &self.s.carrier else { return Ok(()) };
        let mut out: Vec<Elem> = Vec::new();
        match &c.form {
            Form::Infinite | Form::Opens => {}
            Form::Power(items) => {
                for t in items {
                    let t = atom_text(t, self.params);
                    if !self.a.atoms.contains(&t) {
                        self.a.atoms.push(t);
                    }
                }
                let n = self.a.atoms.len();
                if n > LARGE.ilog2() as usize {
                    return Err(format!("{} の元は 2^{n} 個あるので、演算の表を作れません（もとの集合を {} 個までにしてください）", self.name(), LARGE.ilog2()));
                }
                out = subsets(n).into_iter().map(|c| Elem::Set((0..n as u32).filter(|k| c >> k & 1 == 1).collect())).collect();
            }
            Form::Family => {
                let sets = crate::views::family_texts(&c.text).map_err(|e| format!("{} の台の元を並べられません（{e}）", self.name()))?;
                // 点の番号は、いちばん大きい元に出てくる順（数の順）
                if let Some(t) = sets.iter().max_by_key(|t| t.matches(',').count()) {
                    self.listed_set(t)?;
                }
                for t in sets {
                    let e = self.listed_set(&t)?;
                    if !out.contains(&e) {
                        out.push(e);
                    }
                }
            }
            Form::Set { .. } => {
                let Some(points) = crate::value_logic::finite::points(&c.text, self.params) else {
                    return if self.flavor == Flavor::Rule { Ok(()) } else { Err(format!("{} の台の元を並べられません（元を書き並べてください）", self.name())) };
                };
                out = points.into_iter().map(|mut p| if p.len() == 1 { Elem::Num(p.remove(0)) } else { Elem::Tuple(p) }).collect();
            }
            Form::Listed(items) => {
                let sets = items.iter().any(|t| matches!(set_text(t).chars().next(), Some('⦃' | '∅')) && parens(t).is_none());
                for t in items {
                    let e = if sets {
                        self.listed_set(t)?
                    } else if let Some(e) = read_element(t, &[], &[], self.params) {
                        e
                    } else {
                        let n = crate::views::unwritten(t.trim());
                        if t.contains(|c: char| c.is_ascii_digit()) && crate::parser::parse_with(t, &crate::expand::names()).is_ok() {
                            return Err(format!("{} の台の元 {} は、分数で正確に表せないので使えません", self.name(), t.trim()));
                        }
                        if !n.chars().all(|c| c.is_alphanumeric() || c == '_') || n.starts_with(|c: char| c.is_ascii_digit()) {
                            return Err(format!("{} の台の元 {} を読めません（数・文字 1 つの札・数の組・集合のどれかにしてください）", self.name(), t.trim()));
                        }
                        Elem::Tag(n)
                    };
                    if !out.contains(&e) {
                        out.push(e);
                    }
                }
            }
        }
        self.a.elems = out;
        Ok(())
    }

    /// 集合を並べた台 {∅, {1}, {1,2}} の元
    fn listed_set(&mut self, t: &str) -> Result<Elem, String> {
        let s = set_text(t);
        if s == "∅" {
            return Ok(Elem::Set(Vec::new()));
        }
        let items = s.strip_prefix('⦃').and_then(|t| t.strip_suffix('⦄')).and_then(split_args).ok_or_else(|| format!("{} の台には、集合とほかのものを混ぜられません（{}）", self.name(), t.trim()))?;
        let mut v = Vec::new();
        for i in items {
            let t = atom_text(&i.text, self.params);
            let k = self.a.atoms.iter().position(|a| *a == t).unwrap_or_else(|| {
                self.a.atoms.push(t);
                self.a.atoms.len() - 1
            }) as u32;
            v.push(k);
        }
        v.sort_unstable();
        v.dedup();
        Ok(Elem::Set(v))
    }

    fn run(&mut self) -> Result<Option<Algebra>, String> {
        let n = self.a.elems.len();
        let infinite = self.s.carrier.as_ref().is_none_or(|c| matches!(c.form, Form::Infinite | Form::Opens) || matches!(c.form, Form::Set { .. }) && n == 0 && self.flavor == Flavor::Rule);
        if infinite || n > LARGE && self.flavor == Flavor::Rule {
            return Ok(Some(self.a.clone()));
        }
        if n > LARGE {
            return Err(format!("{} の元が {n} 個あるので、演算の表を作れません", self.name()));
        }
        let mut f = Finite { n, ..Finite::default() };
        for role in [Role::And, Role::Or, Role::Not, Role::Imp] {
            let Some(op) = self.s.ops.get(&role) else {
                match role {
                    Role::Or if self.s.single => f.join = f.meet.clone(),
                    Role::And | Role::Or => return Err(format!("{} の {} が決まっていません", self.name(), role.sign())),
                    _ => {}
                }
                continue;
            };
            let calc = self.calc(role, op)?;
            let made = if let Calc::Best(..) = calc { self.fill_best(role, &calc, &f)? } else { self.fill(role, &calc)? };
            let Some(t) = made else { return Ok(None) };
            match role {
                Role::And => f.meet = t,
                Role::Or => f.join = t,
                Role::Not => f.not = Some(t),
                Role::Imp => f.imp = Some(t),
            }
        }
        let given = |t: &Option<String>, what: &str| match t {
            None => Ok(None),
            Some(t) => match self.a.element(t, self.params) {
                Some(k) => Ok(Some(k)),
                None => Err(format!("{} の {what} に当たる {t} が、台の元ではありません", self.name())),
            },
        };
        let (zero, one) = (given(&self.s.zero, if self.s.single { "単位元" } else { "0" })?, given(&self.s.one, "1")?);
        if self.s.single {
            let all = 0..n as u32;
            f.zero = zero.or_else(|| all.clone().find(|&e| all.clone().all(|a| f.meet(e, a) == a && f.meet(a, e) == a)));
        } else {
            let (low, high) = f.bounds();
            (f.zero, f.one) = (zero.or(low), one.or(high));
        }
        f.designated = vec![false; n];
        match &self.s.designated {
            Some(e) => self.designate(e, &mut f)?,
            None => {
                if let Some(k) = f.one {
                    f.designated[k as usize] = true;
                }
            }
        }
        // 決めていない含意は、a∧z ≤ b となる最大の z（どの組にもあるときだけ。¬a∨b と違えば、使う行が知らせる）
        if f.imp.is_none() && !self.s.single && n <= IMPLIED {
            f.imp = fieldnum::poset::implication(&f).ok();
        }
        self.a.finite = Some(f);
        Ok(Some(self.a.clone()))
    }

    /// 指定値の印
    fn designate(&self, e: &str, f: &mut Finite) -> Result<(), String> {
        let items = e.strip_prefix('⦃').and_then(|t| t.strip_suffix('⦄')).filter(|t| !t.contains('∣')).and_then(split_args);
        if let Some(items) = items {
            for t in items {
                match self.a.element(&t.text, self.params) {
                    Some(k) => f.designated[k as usize] = true,
                    None => return Err(format!("{} の指定値 {} は、台の元ではありません", self.name(), t.text)),
                }
            }
            return Ok(());
        }
        // 区間や条件で書いた指定値 [1/2,1]
        let bad = || format!("{} の指定値 {e} を読めません（{{…}} に元を並べてください）", self.name());
        let test = crate::parser::parse_formula(&format!("q∈({e})"), &crate::expand::names()).map_err(|_| bad())?;
        for (k, v) in self.a.elems.iter().enumerate() {
            let Elem::Num(v) = v else { return Err(bad()) };
            f.designated[k] = Truth::new(self.params).at(vec![("q".into(), v.clone())], &test).map_err(|_| bad())?;
        }
        Ok(())
    }

    fn calc(&self, role: Role, op: &OpDef) -> Result<Calc, String> {
        let unary = role == Role::Not;
        let sets = self.a.elems.iter().any(|e| matches!(e, Elem::Set(_)));
        let unusable = |what: String| format!("{} の {}（{what}）は、この台の元には使えません", self.name(), role.sign());
        if let OpDef::Table(t) = op {
            return self.listed(t, unary).map(Calc::Listed);
        }
        if let OpDef::Best(args, up, z, cond) = op {
            let world = super::world();
            let bad = || format!("{} の {} の条件 {cond} を読めません", self.name(), role.sign());
            let a = Reader::new(cond, &world).ok_or_else(bad)?.whole()?;
            let text = if self.flavor == Flavor::Rule { world.render(&a).unwrap_or_default() } else { String::new() };
            return Ok(Calc::Best(args.clone(), *up, z.clone(), Box::new(a), text));
        }
        if sets {
            return match op {
                OpDef::Sign(c @ ('∩' | '∪' | '△' | '∖')) if !unary => Ok(Calc::Sign(*c)),
                OpDef::Complement if unary => Ok(Calc::Complement),
                OpDef::Rule(ps, body) => Ok(Calc::Sets(ps.iter().flatten().cloned().collect(), body.clone())),
                op => Err(unusable(shown(op))),
            };
        }
        if let Some(Elem::Tag(t)) = self.a.elems.iter().find(|e| matches!(e, Elem::Tag(_))) {
            // 札のままで決まる式: 引数の 1 つ x ↦ x・(x, y) ↦ x と、いつも同じ元 x ↦ a（文書 32 の BA12）
            if let OpDef::Rule(ps, body) = op {
                let n = self.a.elems.len() as u32;
                let plain = ps.iter().all(|p| p.len() == 1) && ps.len() == if unary { 1 } else { 2 };
                let body = parens(body.trim()).unwrap_or(body).trim();
                let own = ps.iter().position(|p| plain && p[0] == crate::views::unwritten(body));
                let fixed = self.a.element(body, self.params).filter(|_| plain && own.is_none());
                let all = 0..if unary { n } else { n * n };
                match (own, fixed) {
                    (Some(j), _) => return Ok(Calc::Listed(all.map(|k| if unary || j == 1 { k % n } else { k / n }).collect())),
                    (_, Some(e)) => return Ok(Calc::Listed(all.map(|_| e).collect())),
                    _ => {}
                }
            }
            return Err(format!("{} の元 {t} は値の無い文字なので、{} は演算表で決めてください（{t} を数にするなら、{t} のスライダーを足してください）", self.name(), role.sign()));
        }
        let size = |e: &Elem| if let Elem::Tuple(v) = e { v.len() } else { 1 };
        let d = self.a.elems.first().map_or(1, size);
        if self.a.elems.iter().any(|e| size(e) != d) {
            return Err(format!("{} の台には、成分の数の違う元を混ぜられません", self.name()));
        }
        let parse = |t: &str| crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| format!("{} の {} の式 {t}: {e}", self.name(), role.sign()));
        // 数の代数は、式の中で使うのと同じ隠れた関数
        if self.flavor == Flavor::Rule {
            let vars = if unary { vec!["x".to_string()] } else { vec!["x".into(), "y".into()] };
            let e = parse(&format!("{}({})", hidden(self.name(), role.tail()), vars.join(",")))?;
            return Ok(Calc::Exprs(vars, vec![e]));
        }
        // 引数の成分の文字は、式の一覧に無い 1 文字に付け替える（同じ名前の定義・添字と取り違えないように）
        let sides = if unary { 1 } else { 2 };
        let fresh = fresh(sides * d, false).ok_or_else(|| unusable(format!("成分が {d} 個の組は大きすぎます")))?;
        let (vars, bodies): (Vec<String>, Vec<String>) = match op {
            OpDef::Rule(ps, body) => {
                if ps.len() != sides || ps.iter().any(|p| p.len() != d && p.len() != 1) {
                    return Err(unusable(format!("引数の形が違います: {body}")));
                }
                // 1 文字 p で受けた組の成分は p_1・p_2
                let old: Vec<String> = ps.iter().flat_map(|p| if p.len() == d { p.clone() } else { (1..=d).map(|j| format!("{}{j}", p[0])).collect() }).collect();
                let body = super::rewrite::substitute(body, &old.iter().collect::<Vec<_>>(), &fresh).ok_or_else(|| unusable(body.clone()))?;
                let bodies: Vec<String> = match parens(body.trim()).and_then(split_args) {
                    Some(v) if d > 1 && v.len() == d => v.into_iter().map(|a| a.text).collect(),
                    _ if d == 1 => vec![body.clone()],
                    _ => return Err(unusable(format!("値を {d} 個の成分の組にしてください: {body}"))),
                };
                (fresh, bodies)
            }
            // 記号・用意された関数は成分ごと
            OpDef::Sign(_) | OpDef::Func(_) => {
                let one = |j: usize| -> Option<String> {
                    let (a, b) = (&fresh[j], if unary { &fresh[j] } else { &fresh[d + j] });
                    Some(match op {
                        OpDef::Func(f) if !unary => format!("{f}({a},{b})"),
                        OpDef::Sign('∧') => format!("@band({a},{b})"),
                        OpDef::Sign('∨') => format!("@bor({a},{b})"),
                        OpDef::Sign('⊕') => format!("@bxor({a},{b})"),
                        OpDef::Sign('⇒') => format!("@bimp({a},{b})"),
                        OpDef::Sign('¬') => format!("@bnot({a})"),
                        OpDef::Sign('×') => format!("{a}*{b}"),
                        OpDef::Sign(c @ ('+' | '-' | '*')) => format!("{a}{c}{b}"),
                        _ => return None,
                    })
                };
                let bodies = (0..d).map(one).collect::<Option<Vec<_>>>().ok_or_else(|| unusable(shown(op)))?;
                (fresh, bodies)
            }
            OpDef::Name(f) if d == 1 => {
                let body = format!("{}({})", crate::views::written(f), fresh.join(","));
                (fresh, vec![body])
            }
            op => return Err(unusable(shown(op))),
        };
        Ok(Calc::Exprs(vars, bodies.iter().map(|b| parse(b)).collect::<Result<_, _>>()?))
    }

    /// 見出しつきの表を、台の順の番号の表に
    fn listed(&self, t: &OpTable, unary: bool) -> Result<Vec<u32>, String> {
        let n = self.a.elems.len();
        if unary != t.rows.is_empty() {
            return Err(format!("演算表 {} は{}の表なので、{} の {} には使えません", t.name, if unary { "2 つの元" } else { "1 つの元" }, self.name(), if unary { "¬" } else { "2 つの元の演算" }));
        }
        let heads = |names: &[String], what: &str| -> Result<Vec<u32>, String> {
            let mut out: Vec<u32> = Vec::new();
            for h in names {
                let k = self.a.element(h, self.params).ok_or_else(|| format!("演算表 {} の{what}の見出し {h} は、{} の台の元ではありません", t.name, self.name()))?;
                if out.contains(&k) {
                    return Err(format!("演算表 {} の{what}の見出しに、{h} が 2 つあります", t.name));
                }
                out.push(k);
            }
            match (0..n as u32).find(|k| !out.contains(k)) {
                Some(k) => Err(format!("演算表 {} に、元 {} の{what}がありません", t.name, self.a.text(k))),
                None => Ok(out),
            }
        };
        let cols = heads(&t.cols, "列")?;
        let rows = if unary { vec![0] } else { heads(&t.rows, "行")? };
        let mut out = vec![0; if unary { n } else { n * n }];
        for (r, cells) in rows.iter().zip(&t.cells) {
            for (j, c) in cols.iter().enumerate() {
                let place = || if unary { format!("{} の値", self.a.text(*c)) } else { format!("{} の行・{} の列", self.a.text(*r), self.a.text(*c)) };
                let v = cells.get(j).map(|v| v.trim()).filter(|v| !v.is_empty()).ok_or_else(|| format!("演算表 {} の、{}が空です", t.name, place()))?;
                let k = self.a.element(v, self.params).ok_or_else(|| format!("演算表 {} の、{}の {v} は、{} の台の元ではありません", t.name, place(), self.name()))?;
                out[if unary { *c as usize } else { *r as usize * n + *c as usize }] = k;
            }
        }
        Ok(out)
    }

    /// 演算の表（時間が来たら None。続きは次の頼みで）
    fn fill(&self, role: Role, calc: &Calc) -> Result<Option<Vec<u32>>, String> {
        let n = self.a.elems.len();
        let unary = role == Role::Not;
        if let Calc::Listed(t) = calc {
            return Ok(Some(t.clone()));
        }
        let total = if unary { n } else { n * n };
        let key = format!("{} {}", self.key, role.tail());
        let (mut out, job) = match crate::timing::resume::<Vec<u32>>(&key) {
            crate::timing::Resumed::Done(v) => {
                crate::timing::save(&key, v.clone(), true);
                return Ok(Some(v));
            }
            crate::timing::Resumed::Paused(v) => {
                crate::timing::save(&key, v, false);
                return Ok(None);
            }
            crate::timing::Resumed::Continue(v) => (v.unwrap_or_default(), crate::timing::job()),
        };
        let mut truth = Truth::new(self.params);
        for k in out.len()..total {
            if k % 64 == 63 && job.out_of_time() {
                crate::timing::note_unfinished(&format!("{} の {} の表 {} / {} まで", self.name(), role.sign(), k, total));
                crate::timing::save(&key, out, false);
                return Ok(None);
            }
            let args: Vec<u32> = if unary { vec![k as u32] } else { vec![(k / n) as u32, (k % n) as u32] };
            let value = self.apply(&mut truth, calc, &args);
            let left = || match args[..] {
                [a] => format!("{}{}", if self.s.single { "" } else { "¬" }, self.a.text(a)),
                _ => format!("{} {} {}", self.a.text(args[0]), self.sign(role), self.a.text(args[1])),
            };
            let Some(v) = value else { return Err(format!("{} の演算 {} の値が決まりません", self.name(), left())) };
            let Some(k) = self.at.get(&v) else {
                let shown = Algebra { elems: vec![v], ..self.a.clone() }.text(0);
                return Err(format!("{} = {shown} が、{} の台に入りません（台が演算で閉じていないので、代数になりません）", left(), self.name()));
            };
            out.push(*k);
        }
        crate::expand::note_params(&truth.used);
        if total > 4096 {
            crate::timing::save(&key, out.clone(), true);
        }
        Ok(Some(out))
    }

    /// 代数の順序で最大（最小）の元で決めた演算の表。順序は、先に作った ∧ の表 `f` から
    fn fill_best(&self, role: Role, calc: &Calc, f: &Finite) -> Result<Option<Vec<u32>>, String> {
        let Calc::Best(args, up, z, cond, text) = calc else { return Ok(None) };
        if matches!(role, Role::And | Role::Or) {
            return Err(format!("{0} の {1} を、{0} の順序で決めることはできません（順序は ∧ から決まるため。z ∣ x のように、もとの関係で書いてください）", self.name(), role.sign()));
        }
        let n = self.a.elems.len();
        let mut part = f.clone();
        if part.join.is_empty() {
            return Err(format!("{} の ∨ が決まっていません", self.name()));
        }
        let (low, high) = part.bounds();
        (part.zero, part.one) = (low, high);
        let a = Algebra { finite: Some(part.clone()), ..self.a.clone() };
        let count = if role == Role::Not { n } else { n * n };
        let key = format!("{} {}", self.key, role.tail());
        let (mut out, job) = match crate::timing::resume::<Vec<u32>>(&key) {
            crate::timing::Resumed::Paused(v) => {
                crate::timing::save(&key, v, false);
                return Ok(None);
            }
            crate::timing::Resumed::Done(v) | crate::timing::Resumed::Continue(Some(v)) => (v, crate::timing::job()),
            crate::timing::Resumed::Continue(None) => (Vec::new(), crate::timing::job()),
        };
        let test = Candidates::new(&a, &part, cond, text, self.params)?;
        for k in out.len()..count {
            if k % 16 == 15 && job.out_of_time() {
                crate::timing::note_unfinished(&format!("{} の {} の表 {k} / {count} まで", self.name(), role.sign()));
                crate::timing::save(&key, out, false);
                return Ok(None);
            }
            let at: Vec<u32> = if role == Role::Not { vec![k as u32] } else { vec![(k / n) as u32, (k % n) as u32] };
            let env: Vec<(String, u32)> = args.iter().cloned().zip(at.iter().copied()).collect();
            let set = test.of(&env, z)?;
            out.push(greatest(&a, &part, &set, *up).map_err(|why| {
                let left = if let [x] = at[..] { format!("¬{}", a.text(x)) } else { format!("{} {} {}", a.text(at[0]), role.sign(), a.text(at[1])) };
                format!("{} の {left} が決まりません（{why}）", self.name())
            })?);
        }
        Ok(Some(out))
    }

    /// [`Build::fill`] と同じ表で、台の外の値にも番号を付けて足し、止まらない
    fn fill_open(&mut self, role: Role, calc: &Calc) -> Result<Option<Vec<u32>>, String> {
        if let Calc::Listed(t) = calc {
            return Ok(Some(t.clone()));
        }
        let base = self.base.unwrap_or(self.a.elems.len());
        self.base = Some(base);
        let key = format!("{} {} open", self.key, role.tail());
        type State = (Vec<u32>, Vec<Elem>);
        let (state, job) = match crate::timing::resume::<State>(&key) {
            crate::timing::Resumed::Done(v) => {
                crate::timing::save(&key, v.clone(), true);
                self.a.elems = v.1;
                self.at = self.a.elems.iter().enumerate().map(|(k, e)| (e.clone(), k as u32)).collect_tree();
                return Ok(Some(v.0));
            }
            crate::timing::Resumed::Paused(v) => {
                crate::timing::save(&key, v, false);
                return Ok(None);
            }
            crate::timing::Resumed::Continue(v) => (v, crate::timing::job()),
        };
        let mut out = Vec::new();
        if let Some((table, elems)) = state {
            out = table;
            self.a.elems = elems;
            self.at = self.a.elems.iter().enumerate().map(|(k, e)| (e.clone(), k as u32)).collect_tree();
        }
        let mut truth = Truth::new(self.params);
        for k in out.len()..base * base {
            if k % 64 == 63 && job.out_of_time() {
                crate::timing::note_unfinished(&format!("{} の演算の表 {} / {} まで", self.name(), k, base * base));
                crate::timing::save(&key, (out, self.a.elems.clone()), false);
                return Ok(None);
            }
            let code = match self.apply(&mut truth, calc, &[(k / base) as u32, (k % base) as u32]) {
                None => NO_VALUE,
                Some(v) => match self.at.get(&v) {
                    Some(c) => *c,
                    None => {
                        let c = self.a.elems.len() as u32;
                        self.at.insert(v.clone(), c);
                        self.a.elems.push(v);
                        c
                    }
                },
            };
            out.push(code);
        }
        crate::expand::note_params(&truth.used);
        crate::timing::save(&key, (out.clone(), self.a.elems.clone()), true);
        Ok(Some(out))
    }

    /// 見せる演算の記号
    fn sign(&self, role: Role) -> char {
        if self.s.single { single_sign(self.s) } else { role.sign() }
    }

    fn apply(&self, truth: &mut Truth, calc: &Calc, args: &[u32]) -> Option<Elem> {
        let set = |k: usize| if let Elem::Set(v) = &self.a.elems[args[k] as usize] { v.iter().fold(0u64, |m, b| m | 1 << b) } else { 0 };
        let whole = (1u64 << self.a.atoms.len().min(63)) - 1;
        let back = |m: u64| Some(Elem::Set((0..self.a.atoms.len() as u32).filter(|k| m >> k & 1 == 1).collect()));
        match calc {
            Calc::Exprs(vars, bodies) => {
                let values = args.iter().flat_map(|k| match &self.a.elems[*k as usize] {
                    Elem::Num(v) => vec![v.clone()],
                    Elem::Tuple(v) => v.clone(),
                    _ => Vec::new(),
                });
                let env: Vec<(String, Rat)> = vars.iter().cloned().zip(values).collect();
                let mut out = bodies.iter().map(|b| truth.value_at(&env, b)).collect::<Option<Vec<_>>>()?;
                Some(if out.len() == 1 { Elem::Num(out.remove(0)) } else { Elem::Tuple(out) })
            }
            Calc::Sign(c) => back(match c {
                '∩' => set(0) & set(1),
                '∪' => set(0) | set(1),
                '△' => set(0) ^ set(1),
                _ => set(0) & !set(1),
            }),
            Calc::Complement => back(whole & !set(0)),
            Calc::Sets(vars, body) => {
                let env: Vec<(String, u64)> = vars.iter().cloned().zip((0..args.len()).map(set)).collect();
                back(self.set_value(body, &env, whole)?)
            }
            Calc::Listed(_) | Calc::Best(..) => None,
        }
    }

    /// 部分集合の式の値（∪・△・∖ は左から、∩ は先に）
    fn set_value(&self, text: &str, env: &[(String, u64)], whole: u64) -> Option<u64> {
        // 集合の集まりの和・条件で選んだ集合 ⋃{V ∈ T | V ∩ U = ∅}（有限の位相の ¬。文書 32 の BA10）: 文字に集合を入れて計算する
        if text.contains("@cupof") || text.contains("@capof") || text.contains('∣') {
            let own = |m: u64| if m == 0 { "∅".to_string() } else { format!("⦃{}⦄", self.a.atoms.iter().enumerate().filter(|a| m >> a.0 & 1 == 1).map(|a| a.1.as_str()).collect::<Vec<_>>().join(",")) };
            let filled = env.iter().fold(text.trim().to_string(), |t, (n, m)| crate::views::modal::put(&t, &crate::views::written(n), &own(*m)));
            let items = crate::views::set_items(&filled, self.params)?;
            return items.iter().map(|t| self.a.atoms.iter().position(|a| a == t).map(|k| 1u64 << k)).try_fold(0, |m, b| Some(m | b?));
        }
        let toks = crate::parser::tokenize(text).ok()?;
        let close = crate::value_logic::rewrite::brackets(&toks)?;
        let cs: Vec<char> = text.chars().collect();
        let slice = |a: usize, b: usize| -> String { cs[toks[a].pos..toks[b].pos].iter().collect() };
        let end = toks.len() - 1;
        let cut = |signs: &str| {
            let (mut k, mut last) = (0, None);
            while k < end {
                if matches!(toks[k].tok, Tok::Sym(c) if signs.contains(c)) {
                    last = Some(k);
                }
                k = if close[k] > k { close[k] + 1 } else { k + 1 };
            }
            last
        };
        for signs in ["∪△∖", "∩"] {
            if let Some(k) = cut(signs) {
                let (a, b) = (self.set_value(&slice(0, k), env, whole)?, self.set_value(&slice(k + 1, end), env, whole)?);
                return Some(match toks[k].tok {
                    Tok::Sym('∪') => a | b,
                    Tok::Sym('△') => a ^ b,
                    Tok::Sym('∖') => a & !b,
                    _ => a & b,
                });
            }
        }
        // 補集合 S^(c)・Sᶜ
        if end > 1 && toks[end - 1].tok == Tok::Sym('ᶜ') {
            return Some(whole & !self.set_value(&slice(0, end - 1), env, whole)?);
        }
        if end > 4 && toks[end - 4].tok == Tok::Caret && matches!(&toks[end - 2].tok, Tok::Var(c) if c == "c") {
            return Some(whole & !self.set_value(&slice(0, end - 4), env, whole)?);
        }
        if toks[0].tok == Tok::LParen && close[0] == end - 1 {
            return self.set_value(&slice(1, end - 1), env, whole);
        }
        if let (Tok::Var(v), 1) = (&toks[0].tok, end) {
            if let Some((_, m)) = env.iter().find(|e| e.0 == *v) {
                return Some(*m);
            }
            // 名前を付けた集合
            let items = crate::value_logic::finite::points(text, self.params)?;
            return items.iter().map(|p| self.a.atoms.iter().position(|a| p.len() == 1 && *a == rat_text(&p[0])).map(|k| 1u64 << k)).try_fold(0, |m, b| Some(m | b?));
        }
        match read_element(text, &[Elem::Set(Vec::new())], &self.a.atoms, self.params)? {
            Elem::Set(v) => Some(v.iter().fold(0, |m, b| m | 1 << b)),
            _ => None,
        }
    }
}

/// 構造の演算の記号
pub(crate) fn single_sign(s: &Source) -> char {
    match (s.sign, s.ops.get(&Role::And)) {
        (Some(c), _) => c,
        (_, Some(OpDef::Sign('*'))) => '·',
        (_, Some(OpDef::Sign('-'))) => '−',
        (_, Some(OpDef::Sign(c))) => *c,
        _ => '∘',
    }
}

fn shown(op: &OpDef) -> String {
    match op {
        OpDef::Sign(c) => c.to_string(),
        OpDef::Func(f) | OpDef::Name(f) => f.clone(),
        OpDef::Rule(_, b) => b.clone(),
        OpDef::Table(t) => t.name.clone(),
        OpDef::Complement => "補集合".into(),
        OpDef::Best(_, _, _, c) => c.clone(),
    }
}

/// 行に書いた数 `text` が、代数 `k` の台の元か
pub(super) fn check_element(k: &str, text: &str, params: &Params) -> Result<(), String> {
    let world = super::world();
    let s = world.source(k)?;
    let Some(c) = s.carrier.as_ref().filter(|c| c.form != Form::Opens) else { return Ok(()) };
    let bad = || Err(format!("{} は、{k} の台の元ではありません", parens(text).unwrap_or(text)));
    match built(k) {
        Some(a) if a.finite.is_some() => {
            if a.element(text, params).is_none() && number(text, params).is_some() { bad() } else { Ok(()) }
        }
        _ => {
            let set = if c.named { c.text.clone() } else { hidden(k, "set") };
            let test = crate::parser::parse_formula(&format!("({text})∈{set}"), &crate::expand::names());
            match test.map(|f| Truth::new(params).at(Vec::new(), &f)) {
                Ok(Ok(false)) => bad(),
                _ => Ok(()),
            }
        }
    }
}

/// 文字が 3 つ以上の場合分けの数の目安（これより多いと、式が大きすぎて描けない）
const MANY_CASES: usize = 4096;

/// 元の集まりを決める条件（`(z∈D)∧(a∧_(K)z<=_(K)b)`）。代数の書き方だけなら番号の表で、約数などの数の条件は分数で調べる
struct Candidates<'a> {
    a: &'a Algebra,
    f: &'a Finite,
    cond: &'a Ast,
    formula: Option<Formula>,
    params: &'a Params,
}

impl<'a> Candidates<'a> {
    fn new(a: &'a Algebra, f: &'a Finite, cond: &'a Ast, text: &str, params: &'a Params) -> Result<Candidates<'a>, String> {
        let formula = crate::parser::parse_formula(text, &crate::expand::names()).ok();
        Ok(Candidates { a, f, cond, formula, params })
    }

    /// 文字の値が `env` のときの、条件に合う元 `z` の全部
    fn of(&self, env: &[(String, u32)], z: &str) -> Result<Vec<usize>, String> {
        let mut w = Walk::new(self.a, self.f, self.params);
        let mut out = Vec::new();
        let mut truth = Truth::new(self.params);
        for k in 0..self.f.n as u32 {
            w.env = env.iter().cloned().chain([(z.to_string(), k)]).collect();
            let inside = match w.truth(self.cond, None) {
                Ok(v) => v,
                Err(Halt::Time) => false,
                Err(Halt::Error(e)) => {
                    let f = self.formula.as_ref().ok_or_else(|| e.clone())?;
                    let values = w.env.iter().map(|(n, k)| match &self.a.elems[*k as usize] {
                        Elem::Num(v) => Some((n.clone(), v.clone())),
                        _ => None,
                    });
                    truth.at(values.collect::<Option<Vec<_>>>().ok_or(e)?, f).map_err(|_| format!("{} の元 {} が条件に合うかを、分数で正確に調べられません", self.a.name, self.a.text(k)))?
                }
            };
            if inside {
                out.push(k as usize);
            }
        }
        crate::expand::note_params(&truth.used);
        Ok(out)
    }
}

/// 元の集まりの、代数の順序で最大（最小）の元。無ければ、その理由
pub(crate) fn greatest(a: &Algebra, f: &Finite, set: &[usize], up: bool) -> Result<u32, String> {
    let order = |x: usize, y: usize| if up { f.le(x as u32, y as u32) } else { f.le(y as u32, x as u32) };
    if let Some(k) = set.iter().copied().find(|&k| set.iter().all(|&j| order(j, k))) {
        return Ok(k as u32);
    }
    let list = |v: &[usize]| v.iter().map(|k| a.text(*k as u32)).collect::<Vec<_>>().join(", ");
    let ends: Vec<usize> = set.iter().copied().filter(|&k| !set.iter().any(|&j| j != k && order(k, j))).collect();
    let (what, end) = if up { ("最大", "極大") } else { ("最小", "極小") };
    Err(if set.is_empty() { "条件に合う元が 1 つもありません".into() } else { format!("{{{}}} に、{} の順序で{what}の元が無い。{end}の元は {}", list(set), a.name, list(&ends)) })
}

/// 条件に合う元の、代数 `k` の順序で最大（最小）の元。途中なら Ok(None)
pub(super) fn best(k: &str, up: bool, z: &str, cond: &Ast, text: &str, params: &Params) -> Result<Option<(Rc<Algebra>, Vec<usize>, u32)>, String> {
    let Some(a) = table(k, params)? else { return Ok(None) };
    let Some(f) = &a.finite else { return Err(format!("{k} の台の元を並べられないので、{k} の順序での最大の元を探せません")) };
    let set = Candidates::new(&a, f, cond, text, params)?.of(&[], z)?;
    let top = greatest(&a, f, &set, up)?;
    Ok(Some((a.clone(), set, top)))
}

/// [`best`] で、条件に決まっていない文字 `open` があるとき: 台の元ごとの場合分け（最大の元が無い所は、値なし）
#[allow(clippy::too_many_arguments)]
pub(super) fn best_cases(a: &Algebra, up: bool, z: &str, cond: &Ast, text: &str, open: &[String], shown: &dyn Fn(u32) -> String, params: &Params) -> Result<Option<String>, String> {
    let Some(f) = &a.finite else { return Err(format!("{} の台の元を並べられません", a.name)) };
    let test = Candidates::new(a, f, cond, text, params)?;
    let n = f.n as u32;
    let count = open.iter().try_fold(1usize, |c, _| c.checked_mul(f.n)).unwrap_or(usize::MAX);
    if open.len() > 2 && count > MANY_CASES {
        let names: Vec<String> = open.iter().map(|n| crate::expand::screen_name(n)).collect();
        return Err(format!("{} の順序での{}の条件に、決まっていない文字が多すぎます（{}。元が {n} 個なので {count} 通りになります）", a.name, if up { "最大" } else { "最小" }, names.join(", ")));
    }
    // 文字ごとの場合分けを、内側から重ねる
    fn split(env: &mut Vec<(String, u32)>, rest: &[String], n: u32, shown: &dyn Fn(u32) -> String, at: &dyn Fn(&[(String, u32)]) -> Result<Option<u32>, String>) -> Result<Option<String>, String> {
        let Some((x, rest)) = rest.split_first() else { return Ok(at(env)?.map(shown)) };
        let mut cases = Vec::new();
        for e in 0..n {
            env.push((x.clone(), e));
            let inner = split(env, rest, n, shown, at);
            env.pop();
            if let Some(v) = inner? {
                cases.push(format!("{v},{}={}", crate::views::written(x), shown(e)));
            }
        }
        Ok((!cases.is_empty()).then(|| format!("@cases({})", cases.join(";"))))
    }
    let out = split(&mut Vec::new(), open, n, shown, &|env| Ok(greatest(a, f, &test.of(env, z)?, up).ok()))?;
    Ok(Some(out.unwrap_or_else(|| "((0)/(0))".into())))
}

/// 代数 `k` の元の集まり（`⦃z∣…⦄`・`⦃1,2⦄`・集合の名前）の番号
pub(crate) fn members(a: &Algebra, text: &str, params: &Params) -> Result<Vec<usize>, String> {
    let Some(f) = &a.finite else { return Err(format!("{} の台は有限ではありません", a.name)) };
    let t = set_text(text);
    let bad = || format!("{} を、{} の元の集まりとして読めません（{{z ∈ … | …}} か {{…}} にしてください）", crate::expand::screen_name(text.trim()), a.name);
    if t == "∅" {
        return Ok(Vec::new());
    }
    let inner = t.strip_prefix('⦃').and_then(|t| t.strip_suffix('⦄'));
    if let Some(items) = inner.filter(|i| !i.contains('∣')).and_then(split_args) {
        return items.iter().map(|i| a.element(&i.text, params).map(|k| k as usize).ok_or_else(|| format!("{} は、{} の台の元ではありません", i.text.trim(), a.name))).collect();
    }
    if let Some((z, cond)) = inner.and_then(|i| i.split_once('∣')) {
        let world = super::world();
        let read = Reader::new(cond, &world).ok_or_else(bad)?.whole()?;
        let text = world.render(&read).unwrap_or_default();
        return Candidates::new(a, f, &read, &text, params)?.of(&[], &crate::views::unwritten(z));
    }
    let points = crate::value_logic::finite::points(&t, params).ok_or_else(bad)?;
    points
        .into_iter()
        .map(|mut p| {
            let e = if p.len() == 1 { Elem::Num(p.remove(0)) } else { Elem::Tuple(p) };
            a.index(&e).map(|k| k as usize).ok_or_else(|| format!("{} は、{} の台の元ではありません", Algebra { elems: vec![e], ..a.clone() }.text(0), a.name))
        })
        .collect()
}

/// 決めていない含意の読み方
pub(super) enum Reading {
    /// 決めてあるか、2 つの定義が同じ値
    Settled,
    /// $a \land z \le b$ となる最大の $z$ と読む（¬a∨b と違う組か、¬ が無いことの文）
    Largest(String),
    /// 決まらない
    Missing(String),
    /// 表を作っている途中
    Waiting,
}

/// 決めていない含意を、どう読むか
pub(super) fn implication_reading(k: &str, params: &Params) -> Result<Reading, String> {
    // 開集合の代数の決めていない ⇒ は、いつも最大の開集合（`opens::implication`）
    if !super::world().no_implication(k) || super::is_open_sets(k) {
        return Ok(Reading::Settled);
    }
    let Some(a) = table(k, params)? else { return Ok(Reading::Waiting) };
    if let Some((f, imp)) = a.finite.as_ref().and_then(|f| Some((f, f.imp.as_ref()?))) {
        let Some(not) = f.not.as_ref().filter(|_| !a.ordered) else {
            return Ok(Reading::Largest(format!("⇒ は、a∧z ≤ b となる最大の z（{k} の順序での最大）")));
        };
        let n = f.n as u32;
        let differ: Vec<(u32, u32)> = (0..n).flat_map(|x| (0..n).map(move |y| (x, y))).filter(|(x, y)| imp[(x * n + y) as usize] != f.join(not[*x as usize], *y)).collect();
        let Some((x, y)) = differ.first() else { return Ok(Reading::Settled) };
        return Ok(Reading::Largest(format!(
            "⇒ は、a∧z ≤ b となる最大の z と読みました（{k} の順序での最大）。¬a∨b とは {} 組で違います（{1} ⇒ {2} は {3}、¬{1} ∨ {2} は {4}）",
            differ.len(),
            a.text(*x),
            a.text(*y),
            a.text(imp[(x * n + y) as usize]),
            a.text(f.join(not[*x as usize], *y))
        )));
    }
    Ok(implication_problem(k, params)?.map_or(Reading::Settled, Reading::Missing))
}

/// 決めていない含意が決まらない理由（決まれば None）
fn implication_problem(k: &str, params: &Params) -> Result<Option<String>, String> {
    let ask = format!("{k} の ⇒ が決まっていません");
    let Some(a) = table(k, params)? else { return Ok(None) };
    let Some(f) = &a.finite else {
        return Ok(Some(format!("{ask}。¬a∨b と、a∧z ≤ b となる最大の z は、違う値になることがあります")));
    };
    if f.imp.is_some() {
        return Ok(None);
    }
    if f.n > IMPLIED {
        return Ok(Some(format!("{ask}（元が {} 個あるので、2 つの定義が同じかを調べていません）", f.n)));
    }
    let Err((x, y)) = fieldnum::poset::implication(f) else { return Ok(None) };
    let why = greatest(&a, f, &fieldnum::poset::below(f, x, y), true).err().unwrap_or_default();
    Ok(Some(format!("{ask}。{} ⇒ {} の a∧z ≤ b となる z の集まり {why}", a.text(x), a.text(y))))
}

// ---------------------------------------------------------------------------
// 文と式を表で調べる
// ---------------------------------------------------------------------------

/// 調べられない理由
enum Halt {
    Error(String),
    Time,
}

impl From<String> for Halt {
    fn from(e: String) -> Halt {
        Halt::Error(e)
    }
}

type Step<T> = Result<T, Halt>;

/// 表の上の文の計算
struct Walk<'a> {
    a: &'a Algebra,
    f: &'a Finite,
    params: &'a Params,
    env: Vec<(String, u32)>,
    /// 書いた元の番号の控え（文は調べる間、動かない）
    seen: HashMap<*const Ast, u32>,
    leaves: u64,
    skip: u64,
    job: Option<crate::timing::Job>,
    evidence: Vec<(String, u32)>,
}

impl<'a> Walk<'a> {
    fn new(a: &'a Algebra, f: &'a Finite, params: &'a Params) -> Walk<'a> {
        Walk { a, f, params, env: Vec::new(), seen: HashMap::new(), leaves: 0, skip: 0, job: None, evidence: Vec::new() }
    }
}

/// 元の文の字
fn raw(a: &Ast) -> String {
    match a {
        Ast::Text(t) | Ast::Name(_, t) => t.clone(),
        Ast::Seq(v) => v.iter().map(raw).collect(),
        Ast::Group(o, v, c) => format!("{o}{}{c}", v.iter().map(|(x, by)| raw(x) + by).collect::<String>()),
        Ast::Const(_, one) => if *one { "1".into() } else { "0".into() },
        Ast::Set(k) => k.clone(),
        _ => "この式".into(),
    }
}

/// 括弧 1 つで囲んだだけの節を外す
pub(super) fn bare(a: &Ast) -> &Ast {
    match a {
        Ast::Group(o, v, _) if o.trim() == "(" && v.len() == 1 => bare(&v[0].0),
        Ast::Seq(v) => {
            let mut parts = v.iter().filter(|x| !matches!(x, Ast::Text(t) if t.trim().is_empty()));
            match (parts.next(), parts.next()) {
                (Some(x), None) => bare(x),
                _ => a,
            }
        }
        a => a,
    }
}

/// 文か（値でなく）
fn is_statement(a: &Ast) -> bool {
    match bare(a) {
        Ast::Rel(..) | Ast::Logic(..) | Ast::Not(_) | Ast::Quant(..) | Ast::Models(..) => true,
        _ => false,
    }
}

/// 空白を除いた文
fn spaceless(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

/// 値の式か（文でなく）
pub(super) fn is_value(a: &Ast) -> bool {
    !is_statement(a)
}

impl Walk<'_> {
    fn constant(&self, one: bool) -> Result<u32, String> {
        (if one { self.f.one } else { self.f.zero }).ok_or_else(|| format!("{} の {} が決まっていません", self.a.name, u8::from(one)))
    }

    /// 書いた元の番号
    fn written(&mut self, a: &Ast) -> Result<u32, String> {
        if let Some(k) = self.seen.get(&(a as *const Ast)) {
            return Ok(*k);
        }
        let text = raw(a);
        let Some(k) = self.a.element(&text, self.params) else {
            return Err(format!("{} は、{} の台の元ではありません", text.trim(), self.a.name));
        };
        self.seen.insert(a, k);
        Ok(k)
    }

    fn value(&mut self, a: &Ast) -> Result<u32, String> {
        match bare(a) {
            Ast::Name(n, _) if self.env.iter().any(|e| e.0 == *n) => Ok(self.env.iter().rev().find(|e| e.0 == *n).map_or(0, |e| e.1)),
            Ast::Const(_, one) => self.constant(*one),
            Ast::Short(_, short, args) => {
                if let (super::Short::Power, [x, n]) = (short, args.as_slice()) {
                    let x = self.value(x)?;
                    let n = number(&raw(n), self.params).as_ref().and_then(crate::structure::powers::whole).ok_or("くり返しの冪の回数は、整数にしてください")?;
                    let f = self.f;
                    return crate::structure::powers::power(f.n, &|x, y| f.meet(x, y), f.zero, x, n).ok_or_else(|| format!("{} の元 {} の {n} 回の冪は、単位元か逆元が無いので決まりません", self.a.name, self.a.text(x)));
                }
                let e = self.f.zero.ok_or_else(|| format!("{} には単位元がありません", self.a.name))?;
                match (short, args.as_slice()) {
                    (super::Short::Unit, _) => Ok(e),
                    (super::Short::Inverse, [x]) => {
                        let x = self.value(x)?;
                        let found = (0..self.f.n as u32).find(|&y| self.f.meet(x, y) == e && self.f.meet(y, x) == e);
                        found.ok_or_else(|| format!("{} の元 {} には逆元がありません", self.a.name, self.a.text(x)))
                    }
                    _ => Err(format!("ord・剰余類などは、元が数の構造の式か、それだけの行で使えます（{} の元は組か札です）", self.a.name)),
                }
            }
            Ast::Op(_, role, args) => {
                let v: Vec<u32> = args.iter().map(|x| self.value(x)).collect::<Result<_, _>>()?;
                let none = || undecided(self.a, *role);
                Ok(match role {
                    Role::And => self.f.meet(v[0], v[1]),
                    Role::Or => self.f.join(v[0], v[1]),
                    Role::Not => self.f.not.as_ref().ok_or_else(none)?[v[0] as usize],
                    Role::Imp => self.f.imp.as_ref().ok_or_else(none)?[v[0] as usize * self.f.n + v[1] as usize],
                })
            }
            Ast::Best(_, up, z, cond) => {
                let mut set = Vec::new();
                for k in 0..self.f.n as u32 {
                    self.env.push((z.clone(), k));
                    let inside = self.truth(cond, None);
                    self.env.pop();
                    match inside {
                        Ok(true) => set.push(k as usize),
                        Ok(false) => {}
                        Err(Halt::Error(e)) => return Err(e),
                        Err(Halt::Time) => return Err("時間が足りません".into()),
                    }
                }
                greatest(self.a, self.f, &set, *up)
            }
            a if is_statement(a) => Err("文と値が混ざっています（= や ≤ のある所を括弧で囲んでください）".into()),
            a => self.written(a),
        }
    }

    /// 範囲の元
    fn range(&mut self, a: &Ast) -> Result<Vec<u32>, String> {
        match bare(a) {
            Ast::Set(k) if *k == self.a.name => Ok((0..self.f.n as u32).collect()),
            Ast::Atoms(_) => Ok(fieldnum::poset::atoms(self.f)),
            // 台をそのまま書いた 𝒫(⦃1,2,3⦄)・⦃0,1⦄^(2)（文書 32 の BA12）
            a if super::world().source(&self.a.name).is_ok_and(|s| s.carrier.as_ref().is_some_and(|c| !c.named && spaceless(&c.text) == spaceless(&raw(a)))) => Ok((0..self.f.n as u32).collect()),
            // 台の集合の名前 D
            Ast::Name(n, _) if super::world().source(&self.a.name).is_ok_and(|s| s.carrier.as_ref().is_some_and(|c| c.named && crate::views::unwritten(&c.text) == *n)) => Ok((0..self.f.n as u32).collect()),
            Ast::Group(o, v, _) if o.trim() == "⦃" && v.iter().all(|x| !x.1.contains('∣')) => v.iter().map(|x| self.value(&x.0)).collect(),
            Ast::Short(_, super::Short::Span, args) => {
                let e = self.f.zero.ok_or_else(|| format!("{} には単位元がありません", self.a.name))?;
                let a = self.value(&args[0])?;
                let mut out = vec![e];
                let mut x = a;
                while !out.contains(&x) {
                    out.push(x);
                    x = self.f.meet(x, a);
                }
                out.sort_unstable();
                Ok(out)
            }
            Ast::Short(_, super::Short::Coset(right), args) => {
                let (a, h) = (self.value(&args[0])?, self.range(&args[1])?);
                let mut out: Vec<u32> = h.into_iter().map(|h| if *right { self.f.meet(h, a) } else { self.f.meet(a, h) }).collect();
                out.sort_unstable();
                out.dedup();
                Ok(out)
            }
            a => Err(format!("範囲 {} は、{} か、その元を並べた {{…}} にしてください", raw(a).trim(), self.a.name)),
        }
    }

    fn truth(&mut self, a: &Ast, lead: Option<bool>) -> Step<bool> {
        Ok(match bare(a) {
            Ast::Not(x) => !self.truth(x, None)?,
            Ast::Logic(c, l, r) => {
                let l = self.truth(l, None)?;
                match (c, l) {
                    ('∧', false) => false,
                    ('∨', true) => true,
                    ('⇒', false) => true,
                    _ => {
                        let r = self.truth(r, None)?;
                        match c {
                            '∧' | '∨' | '⇒' => r,
                            '⇐' => l || !r,
                            '⇔' | '⊙' => l == r,
                            '⊕' => l != r,
                            '⊼' => !(l && r),
                            _ => !(l || r),
                        }
                    }
                }
            }
            Ast::Rel(sides, signs) => {
                for (j, s) in signs.iter().enumerate() {
                    let ok = match s.0 {
                        Sign::In | Sign::NotIn => {
                            let x = self.value(&sides[j])?;
                            self.range(&sides[j + 1])?.contains(&x) == (s.0 == Sign::In)
                        }
                        // 数の代数の、添字の無い ≤ は数の大小（この表では調べない）
                        Sign::Le | Sign::Ge | Sign::Lt | Sign::Gt if s.1.is_none() && matches!(self.a.elems.first(), Some(Elem::Num(_))) => {
                            return Err(Halt::Error(format!("{} は、数の大小です", s.2.trim())));
                        }
                        // 元の集まりどうし atoms(M) = {a, b}
                        Sign::Eq | Sign::Ne if [&sides[j], &sides[j + 1]].iter().any(|s| matches!(bare(s), Ast::Atoms(_) | Ast::Set(_))) => {
                            let mut both = [self.range(&sides[j])?, self.range(&sides[j + 1])?];
                            both.iter_mut().for_each(|v| {
                                v.sort_unstable();
                                v.dedup();
                            });
                            (both[0] == both[1]) == (s.0 == Sign::Eq)
                        }
                        Sign::Other => return Err(Halt::Error(format!("{} は、代数 {} の文では使えません", s.2.trim(), self.a.name))),
                        sign => {
                            let (l, r) = (self.value(&sides[j])?, self.value(&sides[j + 1])?);
                            match sign {
                                Sign::Eq => l == r,
                                Sign::Ne => l != r,
                                Sign::Le => self.f.le(l, r),
                                Sign::Ge => self.f.le(r, l),
                                Sign::Lt => l != r && self.f.le(l, r),
                                _ => l != r && self.f.le(r, l),
                            }
                        }
                    };
                    if !ok {
                        return Ok(false);
                    }
                }
                true
            }
            Ast::Quant(op, head, body) => {
                let bad = || Halt::Error(format!("∀・∃ の範囲は、{} か、その元を並べた {{…}} にしてください", self.a.name));
                let Ast::Rel(sides, signs) = bare(head) else { return Err(bad()) };
                let ([x, range], [(Sign::In, ..)]) = (&sides[..], &signs[..]) else { return Err(bad()) };
                let Ast::Name(x, _) = bare(x) else { return Err(bad()) };
                let items = self.range(range)?;
                self.quantified(op, x, &items, body, lead)?
            }
            Ast::Models(_, given, goal) => {
                // 文の中の K ⊨ φ: 全部の割り当て
                let letters = letters(self.a, given, goal);
                let before = self.env.len();
                let mut at = vec![0u32; letters.len()];
                let ok = loop {
                    self.env.truncate(before);
                    self.env.extend(letters.iter().cloned().zip(at.iter().copied()));
                    let mut premise = true;
                    for g in given {
                        premise = premise && self.holds(g)?;
                    }
                    if premise && !self.holds(goal)? {
                        break false;
                    }
                    let Some(k) = (0..at.len()).rev().find(|k| at[*k] + 1 < self.f.n as u32) else { break true };
                    at[k] += 1;
                    at[k + 1..].fill(0);
                };
                self.env.truncate(before);
                ok
            }
            a => return Err(Halt::Error(format!("{} は値なので、文の中では使えません（= か ≤ を付けてください）", raw(a).trim()))),
        })
    }

    fn quantified(&mut self, op: &str, x: &str, items: &[u32], body: &Ast, lead: Option<bool>) -> Step<bool> {
        let exists = op != "forall";
        let lead = lead.filter(|l| *l == exists && op != "unique");
        let inner = matches!(bare(body), Ast::Quant(o, ..) if o == op);
        let mut count = 0;
        for v in items {
            if lead.is_some() && !inner {
                self.leaves += 1;
                if self.leaves <= self.skip {
                    continue;
                }
                if self.leaves % 256 == 0 && self.job.as_ref().is_some_and(|j| j.out_of_time()) {
                    self.leaves -= 1;
                    return Err(Halt::Time);
                }
            }
            self.env.push((x.into(), *v));
            let got = self.truth(body, lead);
            if matches!(got, Ok(g) if g == exists) && lead.is_some() && self.evidence.is_empty() {
                self.evidence = self.env.clone();
            }
            self.env.pop();
            let got = got?;
            if op == "unique" {
                count += u32::from(got);
            } else if got == exists {
                return Ok(exists);
            }
        }
        Ok(if op == "unique" { count == 1 } else { !exists })
    }

    /// ⊨ の片側: 文ならその真偽、値なら指定値に入るか
    fn holds(&mut self, a: &Ast) -> Step<bool> {
        if is_statement(a) {
            return self.truth(a, None);
        }
        let v = self.value(a)?;
        Ok(self.f.designated[v as usize])
    }
}

/// ⊨ の式の文字（台の札を除く）
fn letters(a: &Algebra, given: &[Ast], goal: &Ast) -> Vec<String> {
    let world = super::world();
    let mut out: Vec<String> = Vec::new();
    for x in given.iter().chain([goal]) {
        for n in x.letters(&world) {
            if !out.contains(&n) && a.index(&Elem::Tag(n.clone())).is_none() {
                out.push(n);
            }
        }
    }
    out
}

/// 番号の式にする（文字・元・演算だけでできた式）
fn node(w: &mut Walk, a: &Ast, letters: &[String]) -> Result<Node, String> {
    Ok(match bare(a) {
        Ast::Name(n, _) if letters.contains(n) => Node::Var(letters.iter().position(|l| l == n).unwrap_or(0)),
        Ast::Const(_, one) => Node::Const(w.constant(*one)?),
        Ast::Op(_, role, args) => {
            let mut v: Vec<Node> = args.iter().map(|x| node(w, x, letters)).collect::<Result<_, _>>()?;
            let missing = match role {
                Role::Not => w.f.not.is_none(),
                Role::Imp => w.f.imp.is_none(),
                _ => false,
            };
            if missing {
                return Err(undecided(w.a, *role));
            }
            let b = v.pop().map(Box::new).ok_or("式がありません")?;
            match (role, v.pop().map(Box::new)) {
                (Role::Not, _) => Node::Not(b),
                (Role::And, Some(a)) => Node::Bin(Op::Meet, a, b),
                (Role::Or, Some(a)) => Node::Bin(Op::Join, a, b),
                (_, Some(a)) => Node::Bin(Op::Imp, a, b),
                _ => return Err("式がありません".into()),
            }
        }
        a if is_statement(a) => return Err("文と値が混ざっています".into()),
        a => Node::Const(w.written(a)?),
    })
}

/// 決まっていない演算の誤りの文
pub(super) fn undecided(a: &Algebra, role: Role) -> String {
    let Some(f) = a.finite.as_ref().filter(|_| a.ordered || role == Role::Imp) else {
        return format!("{} の {} が決まっていません（代数の行か、演算の行で決めてください）", a.name, role.sign());
    };
    let (x, y) = match role {
        Role::Not => (fieldnum::poset::pseudo(f).err().unwrap_or(0), f.zero.unwrap_or(0)),
        _ => fieldnum::poset::implication(f).err().unwrap_or((0, 0)),
    };
    let left = if role == Role::Not { format!("¬{}", a.text(x)) } else { format!("{} ⇒ {}", a.text(x), a.text(y)) };
    let why = greatest(a, f, &fieldnum::poset::below(f, x, y), true).err().unwrap_or_default();
    format!("{} の {} は決まりません。{left} の候補 {why}", a.name, role.sign())
}

/// 妥当・帰結の答えと、前提が一度も満たされないか
pub(crate) struct Reply {
    pub verdict: Verdict,
    pub vacuous: bool,
    /// 反例での値（値の式のとき）
    pub value: Option<String>,
}

/// 有限の代数の妥当・帰結を、番号の表で調べる
pub(super) fn valid(a: &Algebra, given: &[Ast], goal: &Ast, params: &Params, key: &str) -> Result<Reply, String> {
    let Some(f) = &a.finite else { return Err(format!("{} の台は有限ではありません", a.name)) };
    let names = letters(a, given, goal);
    let mut w = Walk::new(a, f, params);
    let plain = given.iter().all(|g| !is_statement(g));
    let target = match bare(goal) {
        Ast::Rel(s, r) if plain && s.len() == 2 && matches!(r[0].0, Sign::Eq | Sign::Le) => {
            let (l, t) = (node(&mut w, &s[0], &names)?, node(&mut w, &s[1], &names)?);
            Some(if r[0].0 == Sign::Eq { Goal::Same(l, t) } else { Goal::Same(Node::Bin(Op::Meet, Box::new(l.clone()), Box::new(t)), l) })
        }
        g if plain && !is_statement(g) => Some(Goal::Designated(node(&mut w, g, &names)?)),
        _ => None,
    };
    let shown = |at: &[u32]| names.iter().zip(at).map(|(n, v)| (crate::expand::screen_name(n), a.text(*v))).collect::<Vec<_>>();
    let Some(target) = target else {
        // ≠・< や、文をつないだもの
        let mut at = vec![0u32; names.len()];
        let mut k = 0;
        let mut met = false;
        loop {
            w.env = names.iter().cloned().zip(at.iter().copied()).collect();
            let step = |r: Step<bool>| r.map_err(|e| if let Halt::Error(e) = e { e } else { String::new() });
            let mut premise = true;
            for g in given {
                premise = premise && step(w.holds(g))?;
            }
            met |= premise;
            k += 1;
            if premise && !step(w.holds(goal))? {
                return Ok(Reply { verdict: Verdict::Counter(shown(&at)), vacuous: false, value: None });
            }
            let Some(j) = (0..at.len()).rev().find(|j| at[*j] + 1 < f.n as u32) else { break };
            at[j] += 1;
            at[j + 1..].fill(0);
        }
        return Ok(Reply { verdict: Verdict::Checked(k), vacuous: !given.is_empty() && !met, value: None });
    };
    let premises = given.iter().map(|g| node(&mut w, g, &names)).collect::<Result<Vec<_>, _>>()?;
    let (from, job) = match crate::timing::resume::<u64>(key) {
        crate::timing::Resumed::Continue(from) => (from.unwrap_or(0), crate::timing::job()),
        crate::timing::Resumed::Paused(k) | crate::timing::Resumed::Done(k) => {
            crate::timing::save(key, k, false);
            return Ok(Reply { verdict: Verdict::Tried(k), vacuous: false, value: None });
        }
    };
    Ok(match check(f, names.len(), &premises, &target, from, &mut || !job.out_of_time()) {
        Found::All(k) => {
            // 前提を満たす割り当てがあるか（少ない組だけ見る）
            let impossible = Goal::Same(Node::Const(0), Node::Const(1));
            let never = !premises.is_empty() && f.n > 1 && k <= 1 << 20 && matches!(check(f, names.len(), &premises, &impossible, 0, &mut || true), Found::All(_));
            Reply { verdict: Verdict::Checked(k), vacuous: never, value: None }
        }
        Found::Counter(at) => {
            let value = match &target {
                Goal::Designated(e) => f.value(e, &at).map(|v| a.text(v)),
                Goal::Same(l, r) => f.value(l, &at).zip(f.value(r, &at)).map(|(l, r)| format!("{} と {}", a.text(l), a.text(r))),
            };
            Reply { verdict: Verdict::Counter(shown(&at)), vacuous: false, value }
        }
        Found::Partial(k) => {
            crate::timing::save(key, k, false);
            Reply { verdict: Verdict::Tried(k), vacuous: false, value: None }
        }
    })
}

/// 前提 `given` と結論 `goal`（計算エンジンの文 `x∧(y∨z)=(x∧y)∨(x∧z)`）が、代数 `a` で成り立つか（法則の検査も、これを通る）
pub(crate) fn models(a: &Algebra, given: &[&str], goal: &str, params: &Params) -> Result<Verdict, String> {
    let world = World::default();
    let read = |t: &str| Reader::new(t, &world).ok_or_else(|| format!("{t} を読めません"))?.inside(&a.name);
    let given = given.iter().map(|g| read(g)).collect::<Result<Vec<_>, _>>()?;
    let goal = read(goal)?;
    let key = crate::timing::digest(&[&"models", &a.stamp, &given, &goal]);
    valid(a, &given, &goal, params, &key).map(|r| r.verdict)
}

/// 番号の表で調べた行の答え
pub(crate) enum Answer {
    Value(String),
    Truth { holds: bool, lead: Option<bool>, evidence: Vec<(String, String)>, count: u64 },
    Unfinished(u64),
}

/// 文字の無い式の値（表が途中なら Ok(None)）
pub(super) fn value(k: &str, x: &Ast, params: &Params) -> Result<Option<(Rc<Algebra>, u32)>, String> {
    let Some(a) = table(k, params)? else { return Ok(None) };
    let Some(f) = &a.finite else { return Err(format!("{k} の台は有限ではありません")) };
    let v = Walk::new(&a, f, params).value(x)?;
    Ok(Some((a.clone(), v)))
}

/// 行の全体が 1 つの代数の式か文のとき
pub(crate) fn statement(k: &str, asked: &Asked, params: &Params) -> Result<Answer, String> {
    let Some(a) = table(k, params)? else { return Ok(Answer::Unfinished(0)) };
    let Some(f) = &a.finite else { return Err(format!("{k} の台は有限ではありません")) };
    let mut w = Walk::new(&a, f, params);
    let row = bare(&asked.0);
    if let Ast::Atoms(_) = row {
        return Ok(Answer::Value(format!("{{{}}}", fieldnum::poset::atoms(f).iter().map(|e| a.text(*e)).collect::<Vec<_>>().join(", "))));
    }
    if let Ast::Set(_) = row {
        return Ok(Answer::Value(format!("{{{}}}", (0..f.n as u32).map(|e| a.text(e)).collect::<Vec<_>>().join(", "))));
    }
    // 位数・部分群・剰余類だけの行（元が組か札の構造）
    let list = |v: Vec<u32>| Answer::Value(format!("{{{}}}（{} 個）", v.iter().map(|e| a.text(*e)).collect::<Vec<_>>().join(", "), v.len()));
    match row {
        Ast::Short(_, super::Short::Order, args) => {
            let e = f.zero.ok_or_else(|| format!("{k} には単位元がありません"))?;
            let x = w.value(&args[0])?;
            let (mut n, mut y) = (1, x);
            while y != e && n <= f.n {
                (n, y) = (n + 1, f.meet(y, x));
            }
            return if y == e { Ok(Answer::Value(n.to_string())) } else { Err(format!("{} は、何回掛けても単位元になりません", a.text(x))) };
        }
        Ast::Short(_, super::Short::Span | super::Short::Coset(_), _) => return w.range(row).map(list),
        _ => {}
    }
    if !is_statement(row) {
        return w.value(row).map(|v| Answer::Value(a.text(v)));
    }
    let key = crate::timing::digest(&[&"algebra statement", row, &a.stamp]);
    match crate::timing::resume::<u64>(&key) {
        crate::timing::Resumed::Continue(from) => {
            w.skip = from.unwrap_or(0);
            w.job = Some(crate::timing::job());
        }
        crate::timing::Resumed::Paused(n) | crate::timing::Resumed::Done(n) => {
            crate::timing::save(&key, n, false);
            return Ok(Answer::Unfinished(n));
        }
    }
    let lead = match row {
        Ast::Quant(op, ..) if op != "unique" => Some(op == "exists"),
        _ => None,
    };
    match w.truth(row, lead) {
        Ok(holds) => {
            let evidence = w.evidence.iter().map(|(n, v)| (crate::expand::screen_name(n), a.text(*v))).collect();
            Ok(Answer::Truth { holds, lead, evidence, count: w.leaves })
        }
        Err(Halt::Error(e)) => Err(e),
        Err(Halt::Time) => {
            crate::timing::save(&key, w.leaves, false);
            Ok(Answer::Unfinished(w.leaves))
        }
    }
}

/// 構造 `k` の部分集合を書いた文（⟨a⟩_G・{…}・集合の名前）の、元の番号
pub(crate) fn subset(k: &str, asked: &Asked, params: &Params) -> Result<Vec<u32>, String> {
    let a = table(k, params)?.ok_or_else(|| format!("{k} の表を作っている途中です"))?;
    let f = a.finite.as_ref().ok_or_else(|| format!("{k} の台は有限ではありません"))?;
    let mut w = Walk { a: &a, f, params, env: Vec::new(), seen: HashMap::new(), leaves: 0, skip: 0, job: None, evidence: Vec::new() };
    let mut out = match w.range(&asked.0) {
        Ok(v) => v,
        Err(e) => {
            // 名前・条件で書いた集合
            let world = super::world();
            let text = world.render(&asked.0)?;
            let points = crate::value_logic::finite::points(text.trim(), params).ok_or(e)?;
            let at = |mut p: Vec<Rat>| if p.len() == 1 { Elem::Num(p.remove(0)) } else { Elem::Tuple(p) };
            points.into_iter().map(at).map(|e| a.index(&e).ok_or_else(|| format!("{text} に、{k} の台に無い元が入っています"))).collect::<Result<_, _>>()?
        }
    };
    out.sort_unstable();
    out.dedup();
    Ok(out)
}

/// 順序だけから束を作る（BA5・BA10 が使う）: $x\land y$ は最大の下界、$x\lor y$ は最小の上界。無い組があれば、その組と「下・上」
#[allow(dead_code)]
pub(crate) fn from_order(name: &str, elems: Vec<Elem>, le: &dyn Fn(usize, usize) -> bool) -> Result<Algebra, (usize, usize, char)> {
    let n = elems.len();
    // 上（下）の界のうち、ほかの全部の界の下（上）にあるもの
    let best = |a: usize, b: usize, up: bool| {
        let bound = |z: usize| if up { le(a, z) && le(b, z) } else { le(z, a) && le(z, b) };
        (0..n).find(|&z| bound(z) && (0..n).filter(|&w| bound(w)).all(|w| if up { le(z, w) } else { le(w, z) }))
    };
    let mut f = Finite { n, ..Finite::default() };
    for a in 0..n {
        for b in 0..n {
            f.meet.push(best(a, b, false).ok_or((a, b, '∧'))? as u32);
            f.join.push(best(a, b, true).ok_or((a, b, '∨'))? as u32);
        }
    }
    (f.zero, f.one) = f.bounds();
    f.designated = (0..n as u32).map(|k| Some(k) == f.one).collect();
    Ok(from_tables(name, elems, f))
}

/// 番号の表から作る（BA6 の商・直積・部分代数が使う）
#[allow(dead_code)]
pub(crate) fn from_tables(name: &str, elems: Vec<Elem>, finite: Finite) -> Algebra {
    let implied = finite.imp.is_some();
    let stamp = crate::timing::digest(&[&name, &elems, &finite]);
    Algebra { name: name.into(), elems, atoms: Vec::new(), finite: Some(finite), single: false, sign: '∧', stamp, implied, ordered: false, made: None }
}

/// 無限の台の文を、今までの判定で調べる
pub(crate) fn judged(text: &str, params: &Params) -> Option<crate::judge::Answer> {
    let f: Formula = crate::parser::parse_formula(text, &crate::expand::names()).ok()?;
    let (answer, used) = crate::judge::decide(&f, params)?;
    crate::expand::note_params(&used);
    Some(answer)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tags(names: &str) -> Vec<Elem> {
        names.chars().map(|c| Elem::Tag(c.into())).collect()
    }

    fn holds(a: &Algebra, given: &[&str], goal: &str) -> Verdict {
        models(a, given, goal, &Params::new()).unwrap()
    }

    /// 後のステップの口: 順序から束を作り、文を調べる
    #[test]
    fn lattices_from_an_order() {
        // 0 < a, b, c < 1（a, b, c は比べられない）
        let le = |x: usize, y: usize| x == y || x == 0 || y == 4;
        let m = from_order("M", tags("oabce"), &le).unwrap();
        assert_eq!(holds(&m, &[], "x∧(y∨z)=(x∧y)∨(x∧z)"), Verdict::Counter(vec![("x".into(), "a".into()), ("y".into(), "b".into()), ("z".into(), "c".into())]));
        assert_eq!(holds(&m, &[], "x∧(x∨y)=x"), Verdict::Checked(25));
        assert_eq!(holds(&m, &["x", "y"], "x∧y"), Verdict::Checked(25));
        // 否定は無い
        assert!(models(&m, &[], "x∨¬x", &Params::new()).is_err());
        // 上に最小の界が無い順序: a, b < c, d
        let le = |x: usize, y: usize| x == y || x < 2 && y >= 2;
        assert_eq!(from_order("N", tags("abcd"), &le), Err((0, 1, '∧')));
        let le = |x: usize, y: usize| x == y || x == 0 || x < 3 && y >= 3;
        assert_eq!(from_order("N", tags("oabcd"), &le), Err((1, 2, '∨')));
    }

    #[test]
    fn elements_are_written() {
        let n = |a: i64, b: i64| Rat::from(crate::exact::num::Int::from(a)) / Rat::from(crate::exact::num::Int::from(b));
        let f = Finite { n: 4, ..Finite::default() };
        let a = from_tables("K", vec![Elem::Num(n(-1, 2)), Elem::Num(n(3, 1)), Elem::Tuple(vec![n(0, 1), n(1, 1)]), Elem::Set(vec![])], f);
        assert_eq!([0, 1, 2, 3].map(|k| a.text(k)), ["-1/2", "3", "(0, 1)", "∅"]);
        assert_eq!([0, 3].map(|k| a.latex(k)), ["-\\frac{1}{2}", "\\varnothing"]);
    }
}
