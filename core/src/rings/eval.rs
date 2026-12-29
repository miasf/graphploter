//! 有限の環の文・集合・元の計算。構文木（[`super::syntax`]）を、式の一覧の名前とスライダーの今の値で、定義どおりに全部の組で調べる。
//!
//! - 類になるのは、環を動く文字・角括弧 $[a]$・それで決めた名前だけ（文書 42 の D3）。`… in R` の行では、数も類
//! - 逆元 $a^{-1}$・$\frac ab$ は、単元のときだけ。単元でない元が出たら、その元を示して断る（`b≠0⇒…` の前提が偽の組は、後ろを計算しない）
//! - 丸括弧 $(4)$・$(a,b)$ がイデアルになるのは、相手が環・イデアルのときと、`… in R` の行だけ

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use super::ring::{self, factor, factors_text, is_prime, padd, pmul, pneg, poly_text, Ideal, Kind, Poly, Ring};
use super::syntax::{parse, Node, Sign};
use crate::eval::Params;

/// 元を並べる環・組の数の上限
pub(super) const MOST: u64 = 1 << 21;
/// 1 行で計算する節の数の上限
const STEPS: u64 = 20_000_000;
/// イデアルの全部・表を作る環の大きさの上限
pub(super) const TABLED: u64 = 4096;

pub(super) enum Stop {
    /// ここの行でない（今までの道へ）
    Not,
    Say(String),
}

pub(super) type Res<T> = Result<T, Stop>;

fn say<T>(t: impl Into<String>) -> Res<T> {
    Err(Stop::Say(t.into()))
}

/// 環の元（か、その組）の集合。組は番号を環の大きさの桁に並べた数
#[derive(Debug, Clone)]
pub(super) struct Subset {
    pub ring: Rc<Ring>,
    pub arity: u32,
    pub members: Rc<Vec<u64>>,
}

#[derive(Debug, Clone)]
pub(super) enum Val {
    Int(i128),
    El(Rc<Ring>, u64),
    Tup(Vec<Val>),
    Ring(Rc<Ring>),
    Set(Subset),
    /// まだどの環のものか決まらない、並べた集合
    Loose(Vec<Val>),
    /// 集合の集合
    Family(Rc<Ring>, Vec<Rc<Vec<u64>>>),
    /// 多項式の環 $\mathbb F_p[t]$
    Polys(u64, String),
    Bool(bool),
    Naturals,
}

pub(super) type Env = Vec<(String, Val)>;

/// 式の一覧
pub(super) struct Page<'a> {
    pub params: &'a Params,
    /// 名前と右辺（右辺は `… in R` の付いたまま）
    pub defs: Vec<(String, String)>,
    /// 名前の値と、その計算に使った名前
    memo: RefCell<HashMap<String, (Option<Val>, Vec<String>)>>,
    pub used: RefCell<Vec<String>>,
}

/// 1 行の計算
pub(super) struct Cx<'a> {
    pub page: &'a Page<'a>,
    /// `… in R` の環
    pub ring: Option<Rc<Ring>>,
    /// 丸括弧をイデアルと読むか
    pub ideals: bool,
    /// 数を数のまま読む所（指数・番号・個数）の深さ
    plain: Cell<u32>,
    steps: Cell<u64>,
    /// 環を使ったか（使わない行は、ここの行でない）
    pub touched: Cell<bool>,
    pub witness: RefCell<Vec<(String, String)>>,
    pub reasons: RefCell<Vec<String>>,
}

/// 文の終わりの ` in R` を分ける
pub(super) fn placed(text: &str) -> (&str, Option<&str>) {
    let mut depth = 0i32;
    for (k, c) in text.char_indices() {
        depth += i32::from(matches!(c, '(' | '⦃' | '[')) - i32::from(matches!(c, ')' | '⦄' | ']'));
        if depth == 0 && c == ' ' && text[k + 1..].starts_with("in ") {
            return (text[..k].trim(), Some(text[k + 4..].trim()));
        }
    }
    (text.trim(), None)
}

/// 定義の行 `名前=右辺`。座標の名前は定義にしない
pub(super) fn definition(line: &str) -> Option<(String, &str)> {
    let (a, b) = line.split_once('=')?;
    let a = a.trim();
    let inner = a.strip_prefix('{').and_then(|t| t.split_once('}')).map_or_else(|| (a.get(..1).unwrap_or(""), a.get(1..).unwrap_or("")), |(n, s)| (n, s));
    let inner = if super::syntax::greek(a) == Some(a) { (a, "") } else { inner };
    let head = !inner.0.is_empty() && !inner.0.contains("vec_F") && inner.0.chars().all(|c| c.is_alphanumeric() || c == '_') && inner.0.starts_with(char::is_alphabetic);
    let tail = inner.1.is_empty() || inner.1.strip_prefix('_').is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()));
    let name = crate::views::unwritten(a);
    (head && tail && crate::equation::coord_index(&name).is_none() && !b.trim().is_empty() && !b.contains('⇔')).then(|| (name, b.trim()))
}

impl<'a> Page<'a> {
    pub fn new(lines: &[String], params: &'a Params) -> Page<'a> {
        let mut defs: Vec<(String, String)> = Vec::new();
        for l in lines {
            if let Some((n, r)) = definition(l) {
                if !params.contains_key(&n) && !defs.iter().any(|d| d.0 == n) {
                    defs.push((n, r.to_string()));
                }
            }
        }
        Page { params, defs, memo: RefCell::default(), used: RefCell::default() }
    }

    pub fn text(&self, name: &str) -> Option<&str> {
        self.defs.iter().find(|d| d.0 == name).map(|d| d.1.as_str())
    }

    pub fn note(&self, name: &str) {
        let mut u = self.used.borrow_mut();
        if !u.iter().any(|x| x == name) {
            u.push(name.into());
        }
    }

    /// 名前の値（環の言葉で読めなければ None）
    pub fn value(&self, name: &str) -> Res<Option<Val>> {
        let Some(text) = self.text(name) else { return Ok(None) };
        self.note(name);
        if let Some((v, uses)) = self.memo.borrow().get(name) {
            uses.iter().for_each(|n| self.note(n));
            return Ok(v.clone());
        }
        // 自分を使う定義で回らないように
        self.memo.borrow_mut().insert(name.into(), (None, Vec::new()));
        let before = self.used.take();
        let calculated = self.calculate(text);
        let uses = self.used.replace(before);
        uses.iter().for_each(|n| self.note(n));
        let got = match calculated {
            Ok((v, _)) => Some(v),
            Err(Stop::Not) => None,
            Err(e) => {
                self.memo.borrow_mut().remove(name);
                return Err(e);
            }
        };
        self.memo.borrow_mut().insert(name.into(), (got.clone(), uses));
        Ok(got)
    }

    /// `… in R` の環
    pub fn place(&self, text: &str) -> Res<Rc<Ring>> {
        let cx = Cx::new(self, None, false);
        match cx.eval(&parse(text).ok_or(Stop::Not)?, &mut Vec::new())? {
            Val::Ring(r) => Ok(r),
            _ => Err(Stop::Not),
        }
    }

    /// 文の値と、その計算。`… in R` なら、丸括弧をイデアルと読んで通るかを先に見る
    pub fn calculate(&self, text: &str) -> Res<(Val, Cx<'_>)> {
        let (body, place) = placed(text);
        let node = parse(body).ok_or(Stop::Not)?;
        let Some(place) = place else {
            let cx = Cx::new(self, None, false);
            let v = cx.eval(&node, &mut Vec::new())?;
            return Ok((v, cx));
        };
        let ring = self.place(place)?;
        let cx = Cx::new(self, Some(ring.clone()), true);
        cx.touched.set(false);
        if let Ok(v) = cx.eval(&node, &mut Vec::new()) {
            // イデアルが 1 つも出ない 3·4 = 0 in R は、類の等式
            if cx.touched.get() && !matches!(v, Val::Int(_) | Val::Tup(_)) {
                return Ok((v, cx));
            }
        }
        let cx = Cx::new(self, Some(ring), false);
        let v = cx.eval(&node, &mut Vec::new())?;
        Ok((v, cx))
    }

    /// 一覧の中の、名前の付いた環の全部
    pub fn rings(&self) -> Vec<Rc<Ring>> {
        let mut out: Vec<Rc<Ring>> = Vec::new();
        for (n, text) in &self.defs {
            let divided = text.starts_with(char::is_uppercase) && text.contains('/');
            if !(text.contains("ℤ/") || text.contains("{vec_F}_") || divided) || text.contains(['⦃', '∣']) {
                continue;
            }
            if let Ok(Some(Val::Ring(r))) = self.value(n) {
                if !out.iter().any(|x| **x == *r) {
                    out.push(r);
                }
            }
        }
        out
    }
}

fn two(a: &Ring, b: &Ring) -> Stop {
    Stop::Say(format!("{} の元と {} の元は、1 つの式の中で計算できません", a.name(), b.name()))
}

/// 大きすぎると断る文
fn big(what: &str, n: u64) -> Stop {
    Stop::Say(format!("計算が大きすぎます（{what}が {n} 個あります。全部を調べられるのは {MOST} 個まで）"))
}

impl Subset {
    pub fn new(ring: &Rc<Ring>, arity: u32, mut members: Vec<u64>) -> Subset {
        members.sort_unstable();
        members.dedup();
        Subset { ring: ring.clone(), arity, members: Rc::new(members) }
    }

    pub fn has(&self, a: u64) -> bool {
        self.members.binary_search(&a).is_ok()
    }

    /// 番号の元（組なら、組）
    pub fn value(&self, code: u64) -> Val {
        if self.arity == 1 {
            return Val::El(self.ring.clone(), code);
        }
        Val::Tup(self.parts(code).into_iter().map(|a| Val::El(self.ring.clone(), a)).collect())
    }

    pub fn parts(&self, code: u64) -> Vec<u64> {
        let n = self.ring.order;
        (0..self.arity).rev().map(|k| code / n.pow(k) % n).collect()
    }

    pub fn shown(&self, code: u64) -> String {
        let v: Vec<String> = self.parts(code).into_iter().map(|a| self.ring.shown(a)).collect();
        if v.len() == 1 { v[0].clone() } else { format!("({})", v.join(", ")) }
    }

    fn same_place(&self, o: &Subset) -> Res<()> {
        if *self.ring != *o.ring {
            return Err(two(&self.ring, &o.ring));
        }
        if self.arity != o.arity { say("元と、元の組は比べられません") } else { Ok(()) }
    }
}

pub(super) fn whole(r: &Rc<Ring>, arity: u32) -> Res<Subset> {
    let n = r.order.checked_pow(arity).unwrap_or(u64::MAX);
    if n > MOST {
        return Err(big(if arity == 1 { "元" } else { "元の組" }, n));
    }
    Ok(Subset { ring: r.clone(), arity, members: Rc::new((0..n).collect()) })
}

/// 元の文（組も）
pub(super) fn shown(v: &Val) -> String {
    match v {
        Val::Int(k) => k.to_string().replace('-', "−"),
        Val::El(r, a) => if matches!(r.kind, Kind::Mod(_)) { r.shown(*a) } else { format!("[{}]", r.shown(*a)) },
        Val::Tup(v) => format!("({})", v.iter().map(shown).collect::<Vec<_>>().join(", ")),
        Val::Ring(r) => r.name(),
        Val::Set(s) => listed(s, 12),
        Val::Loose(v) => format!("{{{}}}", v.iter().map(shown).collect::<Vec<_>>().join(", ")),
        Val::Family(_, v) => format!("集合 {} 個", v.len()),
        Val::Polys(p, l) => format!("{}[{l}]", ring::field_name(*p)),
        Val::Bool(b) => if *b { "真" } else { "偽" }.into(),
        Val::Naturals => "ℕ".into(),
    }
}

/// 集合の文 $\{0,4,8\}$（多ければ初めの `most` 個）
pub(super) fn listed(s: &Subset, most: usize) -> String {
    if s.members.is_empty() {
        return "∅".into();
    }
    let v: Vec<String> = s.members.iter().take(most).map(|c| s.shown(*c)).collect();
    format!("{{{}{}}}", v.join(", "), if s.members.len() > most { ", …" } else { "" })
}

/// 単項イデアルの文 $(4)$。イデアルでなければ、元を並べた文
pub(super) fn ideal_text(s: &Subset) -> String {
    match s.ring.generator(&s.members).filter(|g| s.ring.generated(&[*g]) == *s.members) {
        Some(g) => format!("({})", s.ring.shown(g)),
        None => listed(s, 8),
    }
}

/// 文字 `v` が、べきの指数の中だけに出るか
fn exponent_only(n: &Node, v: &str) -> bool {
    match n {
        Node::Name(m) => m != v,
        Node::Num(_) | Node::Board(_) => true,
        Node::Pow(a, _) => exponent_only(a, v),
        Node::Paren(l) | Node::List(l) | Node::Rel(l, _) => l.iter().all(|n| exponent_only(n, v)),
        Node::Build(h, c) => exponent_only(h, v) && c.iter().all(|n| exponent_only(n, v)),
        Node::Class(a) | Node::Neg(a) | Node::Units(a) | Node::Call(_, a) | Node::Mod(a) | Node::Field(a) | Node::Not(a) => exponent_only(a, v),
        Node::Op { a, b, .. } | Node::Index(a, b) | Node::Logic(_, a, b) => exponent_only(a, v) && exponent_only(b, v),
        Node::Quant { over, body, vars, .. } => exponent_only(over, v) && (vars.iter().any(|x| x == v) || exponent_only(body, v)),
        Node::Fold { conds, body, vars, .. } => vars.iter().any(|x| x == v) || conds.iter().all(|n| exponent_only(n, v)) && exponent_only(body, v),
        Node::Said(a, b, _) => exponent_only(a, v) && b.as_ref().is_none_or(|b| exponent_only(b, v)),
    }
}

/// 条件の「かつ」の 1 つ 1 つ
fn conjuncts<'n>(n: &'n Node, out: &mut Vec<&'n Node>) {
    match n {
        Node::Logic('∧', a, b) => {
            conjuncts(a, out);
            conjuncts(b, out);
        }
        Node::Paren(v) if v.len() == 1 => conjuncts(&v[0], out),
        // (a≠0, ∃b …) の「,」は「かつ」
        Node::Paren(v) if v.iter().all(|n| matches!(n, Node::Rel(..) | Node::Quant { .. } | Node::Not(_) | Node::Logic(..) | Node::Said(..))) => v.iter().for_each(|n| conjuncts(n, out)),
        n => out.push(n),
    }
}

/// 動く文字の並びと、動く集合
enum Runs<'n> {
    Over(Vec<String>, &'n Node),
    /// イデアルの全部
    Ideals(String, Option<&'n Node>),
}

impl<'a> Cx<'a> {
    pub fn new(page: &'a Page<'a>, ring: Option<Rc<Ring>>, ideals: bool) -> Cx<'a> {
        let touched = Cell::new(ring.is_some());
        Cx { page, ring, ideals, plain: Cell::new(0), steps: Cell::new(0), touched, witness: RefCell::default(), reasons: RefCell::default() }
    }

    fn because(&self, t: impl Into<String>) {
        *self.reasons.borrow_mut() = vec![t.into()];
    }

    /// 数のまま読む
    fn number(&self, n: &Node, env: &mut Env) -> Res<Val> {
        self.plain.set(self.plain.get() + 1);
        let v = self.eval(n, env);
        self.plain.set(self.plain.get() - 1);
        v
    }

    pub(super) fn integer(&self, n: &Node, env: &mut Env) -> Res<i128> {
        match self.number(n, env)? {
            Val::Int(v) => Ok(v),
            _ => Err(Stop::Not),
        }
    }

    fn element(&self, r: &Rc<Ring>, v: &Val) -> Res<u64> {
        match v {
            Val::Int(k) => Ok(r.int(*k)),
            Val::El(o, a) if **o == **r => Ok(*a),
            Val::El(o, _) => Err(two(r, o)),
            _ => Err(Stop::Not),
        }
    }

    fn name(&self, n: &str, env: &Env) -> Res<Val> {
        if let Some((_, v)) = env.iter().rev().find(|x| x.0 == n) {
            return Ok(v.clone());
        }
        if let Some(r) = &self.ring {
            if self.page.text(n).is_none() {
                if let Some(t) = letter_class(r, n) {
                    return Ok(t);
                }
            }
        }
        if let Some(v) = self.page.value(n)? {
            return Ok(v);
        }
        match self.page.params.get(n) {
            Some(v) if v.im == 0.0 && v.re.fract() == 0.0 && v.re.abs() < 1e15 => {
                self.page.note(n);
                let k = v.re as i128;
                Ok(match &self.ring {
                    Some(r) if self.plain.get() == 0 && !self.ideals => Val::El(r.clone(), r.int(k)),
                    _ => Val::Int(k),
                })
            }
            _ => Err(Stop::Not),
        }
    }

    /// 角括弧 $[t+1]$・$[3]$
    fn class(&self, inner: &Node, env: &mut Env) -> Res<Val> {
        self.touched.set(true);
        let mut names = Vec::new();
        inner.names(&mut names);
        names.retain(|n| !env.iter().any(|x| x.0 == *n) && self.page.text(n).is_none());
        let rings: Vec<Rc<Ring>> = self.ring.iter().cloned().chain(if self.ring.is_none() { self.page.rings() } else { Vec::new() }).collect();
        let mut fits: Vec<&Rc<Ring>> = rings.iter().filter(|r| names.iter().any(|n| letter_class(r, n).is_some())).collect();
        if let ([], false) = (fits.as_slice(), names.iter().any(|n| !self.page.params.contains_key(n))) {
            match self.number(inner, env)? {
                v @ Val::El(..) => return Ok(v),
                Val::Int(_) => fits = rings.iter().collect(),
                _ => return Err(Stop::Not),
            }
        }
        match fits.as_slice() {
            [r] => {
                let cx = Cx { page: self.page, ring: Some((*r).clone()), ideals: false, plain: Cell::new(0), steps: Cell::new(self.steps.get()), touched: Cell::new(true), witness: RefCell::default(), reasons: RefCell::default() };
                let v = cx.eval(inner, env)?;
                self.steps.set(cx.steps.get());
                Ok(Val::El((*r).clone(), self.element(r, &v)?))
            }
            [] => Err(Stop::Not),
            many => say(format!("[ ] の類が、{} のどれのものか決まりません。[t] in K のように、環を書いてください", many.iter().map(|r| r.name()).collect::<Vec<_>>().join("・"))),
        }
    }

    fn is_set(v: &Val) -> bool {
        matches!(v, Val::Set(_) | Val::Ring(_) | Val::Loose(_))
    }

    fn ring_of(v: &Val) -> Option<Rc<Ring>> {
        match v {
            Val::Set(Subset { ring, .. }) | Val::Ring(ring) | Val::El(ring, _) => Some(ring.clone()),
            Val::Tup(v) | Val::Loose(v) => v.iter().find_map(Self::ring_of),
            _ => None,
        }
    }

    /// 環 `r`（`arity` 個の組）の部分集合に
    fn subset(&self, r: &Rc<Ring>, arity: u32, v: Val) -> Res<Subset> {
        match v {
            Val::Set(s) if *s.ring == **r => Ok(s),
            Val::Set(s) => Err(two(r, &s.ring)),
            Val::Ring(o) if *o == **r => whole(&o, 1),
            Val::Ring(o) => Err(two(r, &o)),
            Val::Loose(items) => {
                let codes = items.iter().map(|v| self.code(r, arity, v)).collect::<Res<Vec<u64>>>()?;
                Ok(Subset::new(r, arity, codes))
            }
            _ => Err(Stop::Not),
        }
    }

    fn code(&self, r: &Rc<Ring>, arity: u32, v: &Val) -> Res<u64> {
        match v {
            Val::Tup(t) if t.len() as u32 == arity => t.iter().try_fold(0u64, |s, v| Ok(s * r.order + self.element(r, v)?)),
            v if arity == 1 => self.element(r, v),
            _ => Err(Stop::Not),
        }
    }

    /// 丸括弧 $(4)$・$(a,b)$ の生成するイデアル
    fn generated(&self, r: &Rc<Ring>, n: &Node, env: &mut Env) -> Res<Subset> {
        let Node::Paren(items) = n else { return Err(Stop::Not) };
        let cx = Cx { page: self.page, ring: Some(r.clone()), ideals: false, plain: Cell::new(0), steps: Cell::new(0), touched: Cell::new(true), witness: RefCell::default(), reasons: RefCell::default() };
        let mut gens = Vec::new();
        for i in items {
            // 二重の括弧 ((4))
            if let (Node::Paren(_), 1) = (i, items.len()) {
                return self.generated(r, i, env);
            }
            match cx.eval(i, env)? {
                Val::Set(s) if items.len() == 1 => return Ok(s),
                v => gens.push(self.element(r, &v)?),
            }
        }
        if r.order > MOST {
            return Err(big("元", r.order));
        }
        self.touched.set(true);
        Ok(Subset { ring: r.clone(), arity: 1, members: Rc::new(r.generated(&gens)) })
    }

    /// 2 つの辺。片方が環・イデアルで、もう片方が丸括弧の数なら、丸括弧をイデアルと読む
    fn both(&self, a: &Node, b: &Node, env: &mut Env) -> Res<(Val, Val)> {
        let (va, vb) = (self.eval(a, env), self.eval(b, env));
        // K/(t+1) の t は、環 K の中でだけ読める
        let (va, vb) = match (va, vb) {
            (Ok(v), Err(Stop::Not)) if matches!(b, Node::Paren(_)) => match &v {
                Val::Ring(r) | Val::Set(Subset { ring: r, arity: 1, .. }) => { let s = self.generated(r, b, env)?; (v, Val::Set(s)) }
                _ => return Err(Stop::Not),
            },
            (Err(Stop::Not), Ok(v)) if matches!(a, Node::Paren(_)) => match &v {
                Val::Ring(r) | Val::Set(Subset { ring: r, arity: 1, .. }) => { let s = self.generated(r, a, env)?; (Val::Set(s), v) }
                _ => return Err(Stop::Not),
            },
            (va, vb) => (va?, vb?),
        };
        let bare = |n: &Node, v: &Val| matches!(n, Node::Paren(_)) && matches!(v, Val::Int(_) | Val::El(..) | Val::Tup(_));
        let owner = |v: &Val| matches!(v, Val::Set(s) if s.arity == 1) || matches!(v, Val::Ring(_));
        if owner(&va) && bare(b, &vb) {
            let r = Self::ring_of(&va).ok_or(Stop::Not)?;
            return Ok((va, Val::Set(self.generated(&r, b, env)?)));
        }
        if owner(&vb) && bare(a, &va) {
            let r = Self::ring_of(&vb).ok_or(Stop::Not)?;
            return Ok((Val::Set(self.generated(&r, a, env)?), vb));
        }
        Ok((va, vb))
    }

    /// 多項式の係数（法 p）
    fn polynomial(&self, n: &Node, letter: &str, p: u64, env: &mut Env) -> Res<Poly> {
        Ok(match n {
            Node::Name(v) if v == letter => vec![0, 1],
            Node::Paren(v) if v.len() == 1 => self.polynomial(&v[0], letter, p, env)?,
            Node::Neg(a) => pneg(&self.polynomial(a, letter, p, env)?, p),
            Node::Op { op: op @ ('+' | '-' | '*'), a, b, .. } => {
                let (a, b) = (self.polynomial(a, letter, p, env)?, self.polynomial(b, letter, p, env)?);
                match op {
                    '+' => padd(&a, &b, p),
                    '-' => padd(&a, &pneg(&b, p), p),
                    _ => pmul(&a, &b, p),
                }
            }
            Node::Pow(a, k) => {
                let k = self.integer(k, env)?;
                if !(0..=512).contains(&k) {
                    return say("多項式の指数は、0 から 512 までの整数にしてください");
                }
                let a = self.polynomial(a, letter, p, env)?;
                (0..k).fold(vec![1], |s, _| pmul(&s, &a, p))
            }
            n => {
                let v = self.integer(n, env)?.rem_euclid(i128::from(p)) as u64;
                if v == 0 { Vec::new() } else { vec![v] }
            }
        })
    }

    fn prime(&self, p: i128) -> Res<u64> {
        match u64::try_from(p) {
            Ok(p) if p < 1 << 31 && is_prime(p) => Ok(p),
            _ => say(format!("𝔽ₚ の p = {p} は素数でないので、{p} で割った余りの集合は体になりません（環として計算するなら ℤ/{p}ℤ。元が pᵏ 個の体は 𝔽ₚ[t]/(f) と書いてください）")),
        }
    }

    fn inverse(&self, r: &Ring, a: u64, env: &Env) -> Res<u64> {
        if let Some(b) = r.inverse(a) {
            return Ok(b);
        }
        let now: Vec<String> = env.iter().map(|(n, v)| format!("{} = {}", crate::expand::screen_name(n), shown(v))).collect();
        let at = if now.is_empty() { String::new() } else { format!("（{} のとき）", now.join("、")) };
        say(format!("{} は {} の単元でない（掛けて 1 になる元が無い）ので、逆元も割り算も決まりません{at}", r.shown(a), r.name()))
    }

    pub fn eval(&self, n: &Node, env: &mut Env) -> Res<Val> {
        self.steps.set(self.steps.get() + 1);
        if self.steps.get() > STEPS {
            return say("計算が大きすぎます（調べる組が多すぎて、全部は確かめられません。環を小さくするか、動く文字を減らしてください）");
        }
        match n {
            Node::Num(v) => Ok(match &self.ring {
                Some(r) if self.plain.get() == 0 && !self.ideals => Val::El(r.clone(), r.int(*v)),
                _ => Val::Int(*v),
            }),
            Node::Name(m) => {
                let v = self.name(m, env)?;
                if !matches!(v, Val::Int(_)) {
                    self.touched.set(true);
                }
                Ok(v)
            }
            Node::Board('ℕ') => Ok(Val::Naturals),
            Node::Board(_) => Err(Stop::Not),
            Node::Paren(items) => {
                if let [one] = items.as_slice() {
                    let v = self.eval(one, env)?;
                    return match (&v, &self.ring) {
                        (Val::Int(_) | Val::El(..), Some(r)) if self.ideals && self.plain.get() == 0 => Ok(Val::Set(self.generated(r, n, env)?)),
                        _ => Ok(v),
                    };
                }
                if let (Some(r), true, 0) = (&self.ring, self.ideals, self.plain.get()) {
                    return Ok(Val::Set(self.generated(r, n, env)?));
                }
                Ok(Val::Tup(items.iter().map(|i| self.eval(i, env)).collect::<Res<Vec<_>>>()?))
            }
            Node::List(items) => {
                let v = items.iter().map(|i| self.eval(i, env)).collect::<Res<Vec<_>>>()?;
                if let Some(Val::Set(s)) = v.iter().find(|v| matches!(v, Val::Set(_))) {
                    let r = s.ring.clone();
                    let sets = v.into_iter().map(|v| Ok(self.subset(&r, 1, v)?.members)).collect::<Res<Vec<_>>>()?;
                    return Ok(Val::Family(r, sets));
                }
                let loose = Val::Loose(v);
                match Self::ring_of(&loose).or_else(|| self.ring.clone()) {
                    Some(r) if !items.is_empty() => {
                        let arity = if let Val::Loose(v) = &loose { v.first().map_or(1, |v| if let Val::Tup(t) = v { t.len() as u32 } else { 1 }) } else { 1 };
                        Ok(Val::Set(self.subset(&r, arity, loose)?))
                    }
                    _ => Ok(loose),
                }
            }
            Node::Build(head, cond) => self.built(head, cond, env),
            Node::Class(a) => self.class(a, env),
            Node::Neg(a) => Ok(match self.eval(a, env)? {
                Val::Int(v) => Val::Int(-v),
                Val::El(r, a) => { let b = r.neg(a); Val::El(r, b) }
                _ => return Err(Stop::Not),
            }),
            Node::Op { op, a, b, .. } => self.operation(*op, a, b, env),
            Node::Pow(a, k) => self.power(a, k, env),
            Node::Units(a) => {
                let v = self.eval(a, env)?;
                let Val::Ring(r) = v else { return Err(Stop::Not) };
                let all = whole(&r, 1)?;
                Ok(Val::Set(Subset { members: Rc::new(all.members.iter().copied().filter(|a| r.is_unit(*a)).collect()), ..all }))
            }
            Node::Index(m, k) => {
                let Val::Ring(r) = self.eval(m, env)? else { return Err(Stop::Not) };
                let k = r.int(self.integer(k, env)?);
                let all = whole(&r, 1)?;
                Ok(Val::Set(Subset { members: Rc::new(all.members.iter().copied().filter(|a| r.mul(k, *a) == 0).collect()), ..all }))
            }
            Node::Call(w, a) => self.call(w, a, env),
            Node::Fold { sum, vars, conds, body } => super::folds::fold(self, *sum, vars, conds, body, env),
            Node::Mod(k) => {
                let k = self.integer(k, env)?;
                if !(1..=1 << 40).contains(&k) {
                    return say(format!("ℤ/nℤ の n = {k} は、1 以上の整数にしてください"));
                }
                self.touched.set(true);
                Ok(Val::Ring(Rc::new(Ring::modulo(k as u64))))
            }
            Node::Field(p) => {
                let p = self.prime(self.integer(p, env)?)?;
                self.touched.set(true);
                Ok(Val::Ring(Rc::new(Ring { field: true, ..Ring::modulo(p) })))
            }
            Node::Quant { sign, vars, over, body } => self.quantified(*sign, vars, over, body, env),
            Node::Not(a) => {
                let v = self.truth(a, env)?;
                self.witness.borrow_mut().clear();
                Ok(Val::Bool(!v))
            }
            Node::Logic(c, a, b) => {
                let clear = || self.witness.borrow_mut().clear();
                clear();
                let left = self.truth(a, env)?;
                Ok(Val::Bool(match (c, left) {
                    ('∧', false) | ('∨', true) => left,
                    ('⇒', false) => { clear(); true }
                    ('∧', true) => { clear(); let v = self.truth(b, env)?; if v { clear(); } v }
                    ('∨', false) => { clear(); self.truth(b, env)? }
                    ('⇒', true) => { clear(); let v = self.truth(b, env)?; if v { clear(); } v }
                    _ => { let v = self.truth(b, env)? == left; clear(); v }
                }))
            }
            Node::Rel(sides, signs) => {
                for (k, c) in signs.iter().enumerate() {
                    if !self.related(*c, &sides[k], &sides[k + 1], env)? {
                        return Ok(Val::Bool(false));
                    }
                }
                Ok(Val::Bool(true))
            }
            Node::Said(of, place, word) => self.said(of, place.as_deref(), word, env).map(Val::Bool),
        }
    }

    pub fn truth(&self, n: &Node, env: &mut Env) -> Res<bool> {
        match self.eval(n, env)? {
            Val::Bool(b) => Ok(b),
            _ => Err(Stop::Not),
        }
    }

    fn operation(&self, op: char, a: &Node, b: &Node, env: &mut Env) -> Res<Val> {
        // 微分は、多項式の環の行だけ（`polys.rs`）
        if op == '∂' {
            return Err(Stop::Not);
        }
        // 𝔽_p[t] と 𝔽_p[t]/(f)
        if let ('*', Node::Field(p), Node::Class(x)) = (op, a, b) {
            if let Node::Name(x) = &**x {
                self.touched.set(true);
                return Ok(Val::Polys(self.prime(self.integer(p, env)?)?, x.clone()));
            }
        }
        if op == '/' {
            if let Val::Polys(p, x) = self.eval(a, env)? {
                let f = self.polynomial(b, &x, p, env)?;
                return match f.len() {
                    0 => say(format!("割る多項式が 0 なので、{}[{x}] のままです（元は無限個）", ring::field_name(p))),
                    1 => say("割る多項式が 0 でない定数なので、どの元も 0 と同じになります（0 だけの環）"),
                    _ => Ring::poly(p, &f, &x).map(|r| Val::Ring(Rc::new(r))).ok_or_else(|| Stop::Say(format!("計算が大きすぎます（元が {p}^{} 個あります）", f.len() - 1))),
                };
            }
        }
        let (va, vb) = self.both(a, b, env)?;
        let sets = Self::is_set(&va) || Self::is_set(&vb);
        Ok(match (op, va, vb) {
            ('/', Val::Ring(r), v @ (Val::Set(_) | Val::Loose(_) | Val::Ring(_))) => {
                let s = self.subset(&r, 1, v)?;
                r.check_ideal_fast(&s).map_err(|e| Stop::Say(format!("割る集合が {} のイデアルではないので、商の環を作れません（{e}）", r.name())))?;
                Val::Ring(Rc::new(Ring::quotient(&r, &s.members, ideal_text(&s))))
            }
            ('/', Val::Ring(r), Val::Int(k)) => {
                let how = if let Node::Name(n) = b { format!("{n} は数 {k} なので、環 {0} を割れません。イデアルにするなら {n}=({k}) in {0}", r.name()) } else { format!("環 {} を数 {k} では割れません。イデアル ({k}) で割るなら、括弧を付けて ({k})", r.name()) };
                return say(format!("{how} と書いてください"));
            }
            ('×', Val::Ring(p), Val::Ring(q)) if *p == *q => Val::Set(whole(&p, 2)?),
            ('×', a, b) if sets => {
                let r = Self::ring_of(&a).or_else(|| Self::ring_of(&b)).ok_or(Stop::Not)?;
                // 法の違う直積は、類の図の行（views/quotient）
                if matches!((&a, &b), (Val::Ring(p), Val::Ring(q)) if p != q) {
                    return Err(Stop::Not);
                }
                let (a, b) = (self.subset(&r, 1, a)?, self.subset(&r, 1, b)?);
                let n = a.members.len() as u64 * b.members.len() as u64;
                if n > MOST {
                    return Err(big("元の組", n));
                }
                let size = r.order;
                let codes = a.members.iter().flat_map(|x| b.members.iter().map(move |y| x * size + y)).collect();
                Val::Set(Subset::new(&r, 2, codes))
            }
            ('∪' | '∩' | '∖' | '△', a, b) if sets => {
                let r = Self::ring_of(&a).or_else(|| Self::ring_of(&b)).ok_or(Stop::Not)?;
                let arity = [&a, &b].iter().find_map(|v| if let Val::Set(s) = v { Some(s.arity) } else { None }).unwrap_or(1);
                let (a, b) = (self.subset(&r, arity, a)?, self.subset(&r, arity, b)?);
                a.same_place(&b)?;
                let keep = |x: &u64| match op { '∩' => b.has(*x), '∪' => true, _ => !b.has(*x) };
                let mut codes: Vec<u64> = a.members.iter().copied().filter(keep).collect();
                if matches!(op, '∪' | '△') {
                    codes.extend(b.members.iter().copied().filter(|x| !a.has(*x)));
                }
                Val::Set(Subset::new(&r, arity, codes))
            }
            ('+', a, b) if sets => {
                let r = Self::ring_of(&a).or_else(|| Self::ring_of(&b)).ok_or(Stop::Not)?;
                // 剰余類 a+I
                let set = |v: Val| if Self::is_set(&v) { self.subset(&r, 1, v) } else { Ok(Subset::new(&r, 1, vec![self.element(&r, &v)?])) };
                let (a, b) = (set(a)?, set(b)?);
                let work = a.members.len() as u64 * b.members.len() as u64;
                if work > MOST * 8 {
                    return Err(big("足す組", work));
                }
                let mut inside = vec![false; r.order as usize];
                a.members.iter().for_each(|x| b.members.iter().for_each(|y| inside[r.add(*x, *y) as usize] = true));
                Val::Set(Subset { ring: r.clone(), arity: 1, members: Rc::new((0..r.order).filter(|x| inside[*x as usize]).collect()) })
            }
            ('*', a, b) if sets => self.product(a, b)?,
            (_, a @ (Val::El(..) | Val::Int(_)), b @ (Val::El(..) | Val::Int(_))) => {
                if let (Val::Int(x), Val::Int(y)) = (&a, &b) {
                    let v = match op {
                        '+' => x.checked_add(*y),
                        '-' => x.checked_sub(*y),
                        '*' => x.checked_mul(*y),
                        _ => None,
                    };
                    return v.map(Val::Int).ok_or(Stop::Not);
                }
                let r = Self::ring_of(&a).or_else(|| Self::ring_of(&b)).ok_or(Stop::Not)?;
                let (x, y) = (self.element(&r, &a)?, self.element(&r, &b)?);
                let v = match op {
                    '+' => r.add(x, y),
                    '-' => r.add(x, r.neg(y)),
                    '*' => r.mul(x, y),
                    '/' => r.mul(x, self.inverse(&r, y, env)?),
                    _ => return Err(Stop::Not),
                };
                Val::El(r, v)
            }
            _ => return Err(Stop::Not),
        })
    }

    /// $nM$・$aR$・イデアルの積 $IJ$
    fn product(&self, a: Val, b: Val) -> Res<Val> {
        let r = Self::ring_of(&a).or_else(|| Self::ring_of(&b)).ok_or(Stop::Not)?;
        let (one, many) = match (&a, &b) {
            (Val::Int(_) | Val::El(..), _) => (Some(self.element(&r, &a)?), b.clone()),
            (_, Val::Int(_) | Val::El(..)) => (Some(self.element(&r, &b)?), a.clone()),
            _ => (None, a.clone()),
        };
        let s = self.subset(&r, 1, many)?;
        if s.arity != 1 {
            return Err(Stop::Not);
        }
        if let Some(k) = one {
            return Ok(Val::Set(Subset::new(&r, 1, s.members.iter().map(|x| r.mul(k, *x)).collect())));
        }
        let t = self.subset(&r, 1, b)?;
        let gen = |s: &Subset| r.generator(&s.members).filter(|g| r.generated(&[*g]) == *s.members);
        match (gen(&s), gen(&t)) {
            // どちらも 1 つの元で生成されるので、積は (ab)
            (Some(x), Some(y)) => Ok(Val::Set(Subset { members: Rc::new(r.generated(&[r.mul(x, y)])), ring: r.clone(), arity: 1 })),
            _ => say("集合の積 IJ は、イデアルどうしのときだけ計算します（元の積すべての集合なら {ab ∣ a∈I, b∈J} と書いてください）"),
        }
    }

    fn power(&self, a: &Node, k: &Node, env: &mut Env) -> Res<Val> {
        let k = match self.number(k, env)? {
            Val::Int(k) => k,
            Val::El(r, _) => return say(format!("{} の類は、指数にできません（代表元の選び方で値が変わります）", r.name())),
            _ => return Err(Stop::Not),
        };
        match self.eval(a, env)? {
            Val::El(r, x) => {
                let x = if k < 0 { self.inverse(&r, x, env)? } else { x };
                let v = r.pow(x, k.unsigned_abs());
                Ok(Val::El(r, v))
            }
            Val::Int(x) => u32::try_from(k).ok().and_then(|k| x.checked_pow(k)).map(Val::Int).ok_or(Stop::Not),
            Val::Ring(r) if (1..=i128::from(u32::MAX)).contains(&k) => Ok(Val::Set(whole(&r, k as u32)?)),
            Val::Set(s) if s.arity == 1 && k >= 1 => {
                let g = s.ring.generator(&s.members).filter(|g| s.ring.generated(&[*g]) == *s.members);
                let Some(g) = g else { return say("集合のべきは、イデアルのときだけ計算します") };
                let members = s.ring.generated(&[s.ring.pow(g, k as u128)]);
                Ok(Val::Set(Subset { members: Rc::new(members), ..s }))
            }
            _ => Err(Stop::Not),
        }
    }

    fn call(&self, w: &str, a: &Node, env: &mut Env) -> Res<Val> {
        if matches!(w, "gcd" | "diff") {
            return Err(Stop::Not);
        }
        if w == "abs" {
            // 元が q = pⁿ 個の体 |𝔽_q|・|𝔽_q^×|（体を作らなくても、個数は決まる）
            let mut inner = a;
            while let Node::Paren(v) = inner {
                let [one] = v.as_slice() else { break };
                inner = one;
            }
            let (field, units) = if let Node::Units(f) = inner { (&**f, 1) } else { (inner, 0) };
            if let Node::Field(q) = field {
                let q = self.integer(q, env)?;
                let power = u64::try_from(q).is_ok_and(|n| n > 1 && n < 1 << 40 && { let f = crate::arith::factor(n); f.len() == 1 && f[0].1 > 1 });
                if power {
                    self.touched.set(true);
                    return Ok(Val::Int(q - units));
                }
            }
            return Ok(match self.number(a, env)? {
                Val::Set(s) => Val::Int(s.members.len() as i128),
                Val::Ring(r) => Val::Int(i128::from(r.order)),
                Val::Family(_, v) => Val::Int(v.len() as i128),
                _ => return Err(Stop::Not),
            });
        }
        match (w, self.eval(a, env)?) {
            ("sqrt", Val::Set(s)) if s.arity == 1 => {
                let r = s.ring.clone();
                r.check_ideal_fast(&s).map_err(|e| Stop::Say(format!("根基は、イデアルのときだけ計算します（{e}）")))?;
                // べき零の指数は log₂|R| より大きくならないので、64 乗で足りる
                let members = whole(&r, 1)?.members.iter().copied().filter(|a| s.has(r.pow(*a, 64))).collect();
                Ok(Val::Set(Subset { ring: r, arity: 1, members: Rc::new(members) }))
            }
            ("Spec" | "Max" | "ideals", Val::Ring(r)) => {
                let all = self.all_ideals(&r)?;
                let keep = |i: &&Ideal| match w {
                    "Spec" => ring::prime_failure(&r, &i.members).is_none(),
                    "Max" => ring::maximal_failure(&r, &i.members, &all).is_none(),
                    _ => true,
                };
                let v = all.iter().filter(keep).map(|i| Rc::new(i.members.clone())).collect();
                Ok(Val::Family(r, v))
            }
            ("ord", Val::El(r, a)) => {
                if !r.is_unit(a) {
                    return say(format!("{} は {} の単元でないので、何乗しても 1 になりません", r.shown(a), r.name()));
                }
                Ok(Val::Int(i128::from(r.element_order(a))))
            }
            _ => Err(Stop::Not),
        }
    }

    fn all_ideals(&self, r: &Rc<Ring>) -> Res<Vec<Ideal>> {
        if r.order > TABLED {
            return say(format!("計算が大きすぎます（{} の元は {} 個。イデアルをすべて並べるのは {TABLED} 個まで）", r.name(), r.order));
        }
        Ok(r.ideals())
    }

    /// $\{h\mid c\}$
    fn built(&self, head: &Node, cond: &[Node], env: &mut Env) -> Res<Val> {
        let mut flat = Vec::new();
        cond.iter().for_each(|c| conjuncts(c, &mut flat));
        let mut used = Vec::new();
        head.names(&mut used);
        let bound = |v: &str, env: &Env| env.iter().any(|x| x.0 == v);
        let (mut runs, mut tests) = (Vec::new(), Vec::new());
        // `x,y∈S` は、カンマで分かれた x と y∈S
        let mut waiting: Vec<String> = Vec::new();
        let mut names: Vec<String> = Vec::new();
        for c in flat {
            match c {
                Node::Name(v) => waiting.push(v.clone()),
                Node::Rel(s, signs) if signs.as_slice() == ['∈'] && !matches!(&s[0], Node::Name(v) if names.contains(v) || bound(v, env)) => {
                    let vars = match &s[0] {
                        Node::Name(v) => {
                            let mut all = std::mem::take(&mut waiting);
                            all.push(v.clone());
                            all
                        }
                        Node::Paren(t) if t.len() > 1 && t.iter().all(|n| matches!(n, Node::Name(v) if !names.contains(v) && !bound(v, env))) => vec![format!("({})", t.iter().filter_map(|n| if let Node::Name(v) = n { Some(v.as_str()) } else { None }).collect::<Vec<_>>().join(","))],
                        _ => { tests.push(c); continue; }
                    };
                    names.extend(vars.iter().flat_map(|v| v.trim_matches(['(', ')']).split(',').map(String::from)));
                    runs.push(Runs::Over(vars, &s[1]));
                }
                Node::Rel(s, signs) if signs.as_slice() == ['⊴'] && matches!(&s[0], Node::Name(v) if !names.contains(v) && !bound(v, env) && head == &s[0]) => {
                    let Node::Name(v) = &s[0] else { continue };
                    names.push(v.clone());
                    runs.push(Runs::Ideals(v.clone(), Some(&s[1])));
                }
                Node::Said(of, place, word) if word.ends_with("イデアル") && matches!(&**of, Node::Name(v) if !names.contains(v) && !bound(v, env) && head == &**of) => {
                    let Node::Name(v) = &**of else { continue };
                    names.push(v.clone());
                    runs.push(Runs::Ideals(v.clone(), place.as_deref()));
                    tests.push(c);
                }
                c => tests.push(c),
            }
        }
        if runs.is_empty() || !waiting.is_empty() {
            return Err(Stop::Not);
        }
        let mut found = Vec::new();
        // {aⁿ ∣ n∈ℕ} の n は、指数の中だけなら、繰り返しに入るまでで全部
        let nodes: Vec<&Node> = tests.iter().copied().chain([head]).collect();
        self.run(&runs, &tests, &nodes, env, &mut found)?;
        self.witness.borrow_mut().clear();
        // 元が 1 つも無くても、どの環のものかは動く集合で決まる
        let sets: Vec<Val> = runs.iter().map(|r| match r {
            Runs::Over(_, s) => self.eval(s, env).or(Ok(Val::Bool(true))),
            Runs::Ideals(..) => Ok(Val::Bool(true)),
        }).collect::<Res<_>>()?;
        if matches!(runs[0], Runs::Ideals(..)) {
            let r = match &runs[0] {
                Runs::Ideals(_, Some(p)) => match self.eval(p, env)? { Val::Ring(r) => r, _ => return Err(Stop::Not) },
                _ => self.ring.clone().ok_or(Stop::Not)?,
            };
            let v = found.into_iter().map(|v| Ok(self.subset(&r, 1, v)?.members)).collect::<Res<_>>()?;
            return Ok(Val::Family(r, v));
        }
        let ring = found.first().and_then(Self::ring_of).or_else(|| sets.iter().find_map(Self::ring_of)).ok_or(Stop::Not)?;
        let arity = match found.first() {
            Some(Val::Tup(t)) => t.len() as u32,
            Some(_) => 1,
            None => match (head, &sets[0]) {
                (Node::Paren(t), _) if t.len() > 1 => t.len() as u32,
                (Node::Name(_), Val::Set(s)) => s.arity,
                _ => 1,
            },
        };
        let codes = found.iter().map(|v| self.code(&ring, arity, v)).collect::<Res<Vec<u64>>>()?;
        Ok(Val::Set(Subset::new(&ring, arity, codes)))
    }

    fn run(&self, runs: &[Runs], tests: &[&Node], nodes: &[&Node], env: &mut Env, out: &mut Vec<Val>) -> Res<()> {
        let head = nodes[nodes.len() - 1];
        let Some(first) = runs.first() else {
            for t in tests {
                if !self.truth(t, env)? {
                    return Ok(());
                }
            }
            out.push(self.eval(head, env)?);
            return Ok(());
        };
        match first {
            Runs::Over(vars, over) => {
                let mut set = self.eval(over, env)?;
                if let Val::Naturals = set {
                    set = self.exponents(vars, nodes, env)?;
                }
                self.each(vars, &set, env, &mut |cx, env| { cx.run(&runs[1..], tests, nodes, env, out)?; Ok(true) })?;
            }
            Runs::Ideals(v, place) => {
                let r = match place {
                    Some(p) => match self.eval(p, env)? { Val::Ring(r) => r, _ => return Err(Stop::Not) },
                    None => self.ring.clone().ok_or(Stop::Not)?,
                };
                for i in self.all_ideals(&r)? {
                    env.push((v.clone(), Val::Set(Subset { ring: r.clone(), arity: 1, members: Rc::new(i.members) })));
                    let go = self.run(&runs[1..], tests, nodes, env, out);
                    env.pop();
                    go?;
                }
            }
        }
        Ok(())
    }

    /// 文字の並びを、集合の元の全部で動かす。`f` が false を返したら止める（止めたら false）
    fn each(&self, vars: &[String], set: &Val, env: &mut Env, f: &mut dyn FnMut(&Self, &mut Env) -> Res<bool>) -> Res<bool> {
        let Some(v) = vars.first() else { return f(self, env) };
        let pair = v.strip_prefix('(').and_then(|v| v.strip_suffix(')'));
        let mut step = |value: Val, env: &mut Env| -> Res<bool> {
            let depth = env.len();
            match (pair, value) {
                (Some(names), Val::Tup(t)) => {
                    let names: Vec<&str> = names.split(',').collect();
                    if names.len() != t.len() {
                        return Err(Stop::Not);
                    }
                    env.extend(names.iter().map(|n| n.to_string()).zip(t));
                }
                (Some(_), _) => return Err(Stop::Not),
                (None, value) => env.push((v.clone(), value)),
            }
            let go = self.each(&vars[1..], set, env, f);
            env.truncate(depth);
            go
        };
        match set {
            Val::Ring(r) => {
                if r.order > MOST {
                    return Err(big("元", r.order));
                }
                for a in 0..r.order {
                    if !step(Val::El(r.clone(), a), env)? {
                        return Ok(false);
                    }
                }
            }
            Val::Set(s) => {
                for a in s.members.iter() {
                    if !step(s.value(*a), env)? {
                        return Ok(false);
                    }
                }
            }
            Val::Loose(items) => {
                for a in items {
                    if !step(a.clone(), env)? {
                        return Ok(false);
                    }
                }
            }
            Val::Family(r, sets) => {
                for s in sets {
                    if !step(Val::Set(Subset { ring: r.clone(), arity: 1, members: s.clone() }), env)? {
                        return Ok(false);
                    }
                }
            }
            _ => return Err(Stop::Not),
        }
        Ok(true)
    }

    /// ℕ を動く文字の範囲。有限の環の累乗 aⁿ は、log₂|R| 乗までに繰り返しに入り、周期は単元の群の指数（|R| より小さい）の約数。
    /// 指数の中だけに出る n は、|R| + 64 までで全部
    fn exponents(&self, vars: &[String], nodes: &[&Node], env: &Env) -> Res<Val> {
        if !vars.iter().all(|v| nodes.iter().all(|n| exponent_only(n, v))) {
            return Err(Stop::Not);
        }
        let most = env.iter().filter_map(|x| Self::ring_of(&x.1)).chain(self.ring.clone()).chain(self.page.rings()).map(|r| r.order).max().ok_or(Stop::Not)?;
        if most > TABLED {
            return say(format!("計算が大きすぎます（環の元が {most} 個。指数を動かして調べるのは {TABLED} 個まで）"));
        }
        Ok(Val::Loose((1..=i128::from(most) + 64).map(Val::Int).collect()))
    }

    fn quantified(&self, sign: Sign, vars: &[String], over: &Node, body: &Node, env: &mut Env) -> Res<Val> {
        let mut set = self.eval(over, env)?;
        if let Val::Naturals = set {
            set = self.exponents(vars, &[body], env)?;
        }
        let mut hits = 0;
        let mut seen: Option<Vec<(String, String)>> = None;
        let depth = env.len();
        self.each(vars, &set, env, &mut |cx, env| {
            cx.witness.borrow_mut().clear();
            let v = cx.truth(body, env)?;
            let stop = match sign {
                Sign::All => !v,
                Sign::Some => v,
                Sign::One => { hits += u32::from(v); hits > 1 }
            };
            if stop || v && sign == Sign::One {
                let mut w: Vec<(String, String)> = env[depth..].iter().map(|(n, v)| (n.clone(), shown(v))).collect();
                if sign != Sign::One {
                    w.extend(cx.witness.borrow_mut().drain(..));
                }
                seen = Some(w);
            }
            Ok(!stop)
        })?;
        let truth = match sign {
            Sign::All => seen.is_none(),
            Sign::Some => seen.is_some(),
            Sign::One => hits == 1,
        };
        // ∀ が偽なら反例、∃ が真なら例
        *self.witness.borrow_mut() = if hits > 1 { Vec::new() } else { seen.unwrap_or_default() };
        Ok(Val::Bool(truth))
    }

    fn related(&self, c: char, a: &Node, b: &Node, env: &mut Env) -> Res<bool> {
        if matches!(c, '∈' | '∉') {
            let x = self.eval(a, env)?;
            let mut s = self.eval(b, env)?;
            if let (Val::El(r, _), Node::Paren(_), Val::Int(_) | Val::El(..) | Val::Tup(_)) = (&x, b, &s) {
                s = Val::Set(self.generated(&r.clone(), b, env)?);
            }
            let inside = match (&x, &s) {
                (Val::El(p, _), Val::Ring(q)) if p != q => return Err(two(p, q)),
                (Val::Int(_) | Val::El(..), Val::Ring(_)) => true,
                (Val::Int(_) | Val::El(..) | Val::Tup(_), Val::Set(s)) => s.has(self.code(&s.ring, s.arity, &x)?),
                (Val::El(r, _), Val::Loose(_)) => self.subset(r, 1, s.clone())?.has(self.element(r, &x)?),
                (Val::Tup(t), Val::Loose(_)) => {
                    let r = Self::ring_of(&x).ok_or(Stop::Not)?;
                    let n = t.len() as u32;
                    self.subset(&r, n, s.clone())?.has(self.code(&r, n, &x)?)
                }
                (Val::Set(_) | Val::Ring(_) | Val::Loose(_), Val::Family(r, v)) => { let s = self.subset(r, 1, x.clone())?; v.contains(&s.members) }
                _ => return Err(Stop::Not),
            };
            return Ok(inside == (c == '∈'));
        }
        if c == '⊴' {
            let (x, y) = self.both(a, b, env)?;
            let Val::Ring(r) = y else { return Err(Stop::Not) };
            let s = self.subset(&r, 1, x)?;
            return Ok(self.is_ideal(&s));
        }
        let (x, y) = self.both(a, b, env)?;
        if let (Val::Family(r, p), Val::Family(q, s)) = (&x, &y) {
            if r != q {
                return Err(two(r, q));
            }
            let all = |a: &[Rc<Vec<u64>>], b: &[Rc<Vec<u64>>]| a.iter().all(|x| b.contains(x));
            return Ok(match c {
                '=' => all(p, s) && all(s, p),
                '≠' => !(all(p, s) && all(s, p)),
                '⊆' | '⊂' => all(p, s),
                '⊇' | '⊃' => all(s, p),
                _ => return Err(Stop::Not),
            });
        }
        if Self::is_set(&x) || Self::is_set(&y) {
            // 𝔽₅ = ℤ/5ℤ は同じ環。違う環どうしは、同じ集合ではない
            if let (Val::Ring(p), Val::Ring(q), '=' | '≠') = (&x, &y, c) {
                return Ok((p == q) == (c == '='));
            }
            let r = Self::ring_of(&x).or_else(|| Self::ring_of(&y)).ok_or(Stop::Not)?;
            if !Self::is_set(&x) || !Self::is_set(&y) {
                return Err(Stop::Not);
            }
            let arity = [&x, &y].iter().find_map(|v| if let Val::Set(s) = v { Some(s.arity) } else { None }).unwrap_or(1);
            let (p, q) = (self.subset(&r, arity, x)?, self.subset(&r, arity, y)?);
            p.same_place(&q)?;
            let (up, down) = (p.members.iter().find(|a| !q.has(**a)), q.members.iter().find(|a| !p.has(**a)));
            let v = match c {
                '=' => up.is_none() && down.is_none(),
                '≠' => up.is_some() || down.is_some(),
                '⊆' | '⊂' => up.is_none(),
                '⊇' | '⊃' => down.is_none(),
                '⊊' => up.is_none() && down.is_some(),
                '⊈' | '⊄' => up.is_some(),
                _ => return Err(Stop::Not),
            };
            if !v && matches!(c, '=' | '⊆' | '⊂' | '⊇' | '⊃') {
                match (c, up, down) {
                    ('=' | '⊆' | '⊂', Some(a), _) => self.because(format!("{} は左だけに入ります", p.shown(*a))),
                    (_, _, Some(a)) => self.because(format!("{} は右だけに入ります", q.shown(*a))),
                    _ => {}
                }
            }
            return Ok(v);
        }
        match (&x, &y) {
            (Val::Int(p), Val::Int(q)) => Ok(match c {
                '=' => p == q,
                '≠' => p != q,
                '<' => p < q,
                '>' => p > q,
                '≤' => p <= q,
                '≥' => p >= q,
                _ => return Err(Stop::Not),
            }),
            (Val::El(..), Val::Int(_) | Val::El(..)) | (Val::Int(_), Val::El(..)) => {
                let r = Self::ring_of(&x).or_else(|| Self::ring_of(&y)).ok_or(Stop::Not)?;
                let same = self.element(&r, &x)? == self.element(&r, &y)?;
                match c {
                    '=' => Ok(same),
                    '≠' => Ok(!same),
                    '<' | '>' | '≤' | '≥' => say(format!("{} の元に大小はありません（代表元の選び方で変わります）", r.name())),
                    _ => Err(Stop::Not),
                }
            }
            (Val::Tup(p), Val::Tup(q)) if p.len() == q.len() && matches!(c, '=' | '≠') => {
                let r = Self::ring_of(&x).or_else(|| Self::ring_of(&y)).ok_or(Stop::Not)?;
                let n = p.len() as u32;
                Ok((self.code(&r, n, &x)? == self.code(&r, n, &y)?) == (c == '='))
            }
            _ => Err(Stop::Not),
        }
    }

    fn is_ideal(&self, s: &Subset) -> bool {
        match s.ring.check_ideal_fast(s) {
            Ok(()) => true,
            Err(e) => {
                self.because(e);
                false
            }
        }
    }

    /// 言葉の述語
    fn said(&self, of: &Node, place: Option<&Node>, word: &str, env: &mut Env) -> Res<bool> {
        if word == "自由加群" {
            let Val::Ring(r) = self.eval(of, env)? else { return Err(Stop::Not) };
            let own = match place {
                None | Some(Node::Board('ℤ')) => false,
                Some(p) => matches!(self.eval(p, env)?, Val::Ring(q) if q == r),
            };
            if own || r.order == 1 {
                self.because(if own { "環は、自分の上では 1 を基底にした自由加群です" } else { "0 だけの加群は、空の基底を持つ自由加群です" });
                return Ok(true);
            }
            // 1 を足していって 0 に戻る回数
            let (mut k, mut now) = (1, r.one());
            while now != 0 {
                now = r.add(now, r.one());
                k += 1;
            }
            self.because(format!("ℤ の上で {k}·1 = 0 なのに 1 ≠ 0（ねじれ）。自由加群なら、0 でない元は 0 でない整数を掛けても 0 になりません"));
            return Ok(false);
        }
        let place = place.map(|p| self.eval(p, env)).transpose()?;
        if word == "既約" {
            let Some(Val::Polys(p, x)) = place else { return Err(Stop::Not) };
            let f = self.polynomial(of, &x, p, env)?;
            if f.len() < 2 {
                self.because("定数は、既約とも可約とも言いません");
                return Ok(false);
            }
            let Some(v) = factor(&f, p, MOST) else { return say(format!("計算が大きすぎます（{}[{x}] の {} 次式の因数を、全部は試せません）", ring::field_name(p), f.len() - 1)) };
            let whole = v.len() == 1 && v[0].1 == 1;
            let lead = f[f.len() - 1];
            self.because(if whole { format!("{} 次以下の因数をすべて試しても、割り切るものがありません", (f.len() - 1) / 2) } else { format!("{} = {}{}", poly_text(&f, &x), if lead == 1 { String::new() } else { lead.to_string() }, factors_text(&v, &x)) });
            return Ok(whole);
        }
        let mut v = self.eval(of, env)?;
        let ring = match (&place, &v) {
            (Some(Val::Ring(r)), _) => r.clone(),
            (Some(_), _) => return Err(Stop::Not),
            (None, v) => Self::ring_of(v).or_else(|| self.ring.clone()).ok_or(Stop::Not)?,
        };
        if word.ends_with("イデアル") {
            if matches!(of, Node::Paren(_)) && !Self::is_set(&v) {
                v = Val::Set(self.generated(&ring, of, env)?);
            }
            if !Self::is_set(&v) {
                return Err(Stop::Not);
            }
            let s = self.subset(&ring, 1, v)?;
            if !self.is_ideal(&s) {
                return Ok(false);
            }
            let shown = |a: u64| ring.shown(a);
            return Ok(match word {
                "素イデアル" => match ring::prime_failure(&ring, &s.members) {
                    None => { self.because(format!("{} をこのイデアルで割った環は、零因子の無い整域です", ring.name())); true }
                    Some(None) => { self.because("環の全体は、素イデアルに入れません"); false }
                    Some(Some((a, b))) => { self.because(format!("{}·{} = {} は入っていますが、{}入っていません", shown(a), shown(b), shown(ring.mul(a, b)), either(&shown(a), &shown(b)).trim_end())); false }
                },
                "極大イデアル" => match ring::maximal_failure(&ring, &s.members, &self.all_ideals(&ring)?) {
                    None => { self.because(format!("{} をこのイデアルで割った環は、体です", ring.name())); true }
                    Some(None) => { self.because("環の全体は、極大イデアルに入れません"); false }
                    Some(Some(i)) => { self.because(format!("間に ({}) が入ります", shown(i.gen))); false }
                },
                _ => true,
            });
        }
        if matches!(word, "整域" | "体") {
            let Val::Ring(r) = v else { return Err(Stop::Not) };
            if r.order > MOST {
                // 元を並べずに言える: 法が素数か・割る多項式が既約か
                return Err(big("元", r.order));
            }
            let name = |a: u64| shown(&Val::El(r.clone(), a));
            if r.order == 1 {
                self.because("0 だけの環は、整域にも体にも入れません（1 = 0）");
                return Ok(false);
            }
            if word == "整域" {
                return Ok(match r.zero_divisors() {
                    Some((a, b)) => { self.because(format!("{}·{} = 0 なのに、{}0 ではありません", name(a), name(b), either(&name(a), &name(b)))); false }
                    None => { self.because("0 でない元どうしの積は、どれも 0 でない"); true }
                });
            }
            return Ok(match r.non_unit() {
                Some(a) => { self.because(format!("{} には、掛けて 1 になる元がありません", name(a))); false }
                None => { self.because(format!("0 でない {} 個の元のすべてに、逆元があります", r.order - 1)); true }
            });
        }
        let a = self.element(&ring, &v)?;
        let one = ring.one();
        Ok(match word {
            "単元" => ring.is_unit(a),
            "零因子" => { let b = (1..ring.order.min(MOST)).find(|b| ring.mul(a, *b) == 0); if let (Some(b), true) = (b, a != 0) { self.because(format!("{}·{} = 0", ring.shown(a), ring.shown(b))); } a != 0 && b.is_some() }
            "べき零元" => ring.pow(a, 64) == 0,
            "べき等元" => ring.mul(a, a) == a || one == 0,
            _ => return Err(Stop::Not),
        })
    }
}

/// 「a も b も 」（同じなら「a は 」）
fn either(a: &str, b: &str) -> String {
    if a == b { format!("{a} は ") } else { format!("{a} も {b} も ") }
}

/// 剰余環 $\mathbb F_p[t]/(f)$（と、その商）の文字 $t$ の類
fn letter_class(r: &Rc<Ring>, name: &str) -> Option<Val> {
    fn find(r: &Ring, name: &str) -> Option<u64> {
        match &r.kind {
            Kind::Poly { p, f, letter } if letter == name => {
                let rest = ring::pdivrem(&[0, 1], f, *p).1;
                Some(rest.iter().rev().fold(0, |s, c| s * p + c))
            }
            Kind::Quot { base, of, .. } => find(base, name).map(|a| u64::from(of[a as usize])),
            _ => None,
        }
    }
    find(r, name).map(|a| Val::El(r.clone(), a))
}

impl Ring {
    /// [`Ring::check_ideal`] と同じ答え。1 つの元の倍数の全部と同じ集合なら、組を調べるまでもなくイデアル
    pub(super) fn check_ideal_fast(&self, s: &Subset) -> Result<(), String> {
        if self.generator(&s.members).is_some_and(|g| self.generated(&[g]) == *s.members) {
            return Ok(());
        }
        self.check_ideal(&s.members)
    }
}
