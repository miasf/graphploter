//! 内積の行 $\langle f,g\rangle=\int_a^bf(x)g(x)w(x)\,dx$ のある一覧の、関数の世界。
//!
//! 関数の名前だけの式（$f-2g$・$e_2$・$\operatorname{proj}_Vf$・$Tf$・$\sum_j\frac{\langle f,e_j\rangle}{\langle e_j,e_j\rangle}e_j$）を、
//! 定義の行を順に入れて、$x$ の式 1 つにする（[`World::function`]）。内積・ノルムは右辺の積分にそのまま入れて正確に積分し、
//! 閉じた形が無いときだけ小数にして、近似と書く。
//!
//! 文の段階: 番号の付いた名前 `e_(j)`・射影 `{proj_V} f`・作用素 `Tf` は、括弧の付いた呼び出しに直してから構文木にする（[`World::parse`]）

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};

use crate::eval::Params;
use crate::exact::latex::to_engine;
use crate::exact::term::{add, div, mul, sub, Term};
use crate::exact::{num, vanish};
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{Expr, Tok};
use crate::views::{split_args, split_outside, unwritten};

/// 番号の付いた名前・射影・作用素の呼び出しの印
const FAMILY: char = 'ǂ';
/// 文の書き直しの回数の限り
const DEEP: usize = 200;
const LOOPED: &str = "定義が自分に戻っていて、関数が決まりません";

/// 1 変数の関数の定義
#[derive(Debug, Clone)]
pub(super) struct Fun {
    pub var: String,
    pub body: String,
    /// `f_1=x` のように、引数を書かずに決めたか
    pub bare: bool,
    pub line: String,
}

/// 内積の決まり
#[derive(Debug, Clone)]
pub(super) struct Inner {
    pub names: [String; 2],
    pub right: String,
    pub line: String,
}

/// 作用素の決まり $(Tf)(x)=\dots$
#[derive(Debug, Clone)]
pub(super) struct Map {
    pub f: String,
    pub var: String,
    pub body: String,
}

/// 動く範囲と重み（積分 1 つの内積から）
#[derive(Debug, Clone)]
pub(super) struct Domain {
    pub lo: String,
    pub hi: String,
    pub weight: Term,
}

impl Domain {
    pub fn plain(&self) -> bool {
        self.weight.is_one()
    }

    /// 集合の文 `([lo,hi])`
    pub fn set(&self) -> String {
        let (a, b) = (if self.lo.contains('∞') { '(' } else { '[' }, if self.hi.contains('∞') { ')' } else { ']' });
        format!("({a}{},{}{b})", self.lo, self.hi)
    }

    /// 画面の字
    pub fn shown(&self) -> String {
        let one = |t: &str| vanish::term(t, &Params::new()).ok().and_then(|(t, _)| crate::exact::plain::text(&t)).unwrap_or_else(|| t.replace('-', "−"));
        let (a, b) = (if self.lo.contains('∞') { '(' } else { '[' }, if self.hi.contains('∞') { ')' } else { ']' });
        let end = |t: &str| if t.contains('∞') { t.replace('-', "−") } else { one(t) };
        format!("{a}{}, {}{b}", end(&self.lo), end(&self.hi))
    }
}

#[derive(Default, Clone)]
pub(super) struct Env {
    /// 文字の値
    pub put: BTreeMap<String, Expr>,
    /// 関数の文字に渡した関数（x の式）
    pub given: BTreeMap<String, Term>,
    /// 引数を書かない関数の、点の文字
    pub var: String,
}

#[derive(Clone)]
pub(super) struct World<'a> {
    pub params: &'a Params,
    pub inner: Option<Inner>,
    pub funs: BTreeMap<String, Fun>,
    /// `e_(n)(x)=…`: 番号の文字・変数・右辺
    families: BTreeMap<String, (String, String, String)>,
    pub spans: BTreeMap<String, Vec<String>>,
    pub maps: BTreeMap<String, Map>,
    /// `T:L^(2)[0,1]→L^(2)[0,1]` の範囲
    pub rooms: BTreeMap<String, (String, String)>,
    numbers: BTreeMap<String, String>,
    /// `{proj}_(…)` の下付き
    shades: RefCell<Vec<String>>,
    pub used: RefCell<BTreeSet<String>>,
    /// 閉じた形が無く、小数にした積分があるか
    pub near: Cell<bool>,
    /// 今たどっている名前（自分に戻る定義を見つける）
    busy: RefCell<Vec<String>>,
    /// 番号の小さい方から計算しているところか
    rising: Cell<bool>,
    known: RefCell<BTreeMap<String, Term>>,
}

/// $x$ の文字
pub(super) fn x() -> Term {
    Term::Sym("x".into())
}

fn one_name(text: &str) -> Option<String> {
    let s = Scan::new(text.trim())?;
    match s.tok(0) {
        Some(Tok::Var(v)) if s.len_tokens() == 1 => Some(v.clone()),
        _ => None,
    }
}

/// 行の全体が `命令(…)` か、その中の引数
pub(super) fn whole_call(text: &str, op: &str) -> Option<Vec<String>> {
    let s = Scan::new(text)?;
    let own = matches!(s.tok(0)?, Tok::Op(o) | Tok::Var(o) if o == op) && s.tok(1) == Some(&Tok::LParen);
    let end = s.close(1).filter(|e| own && e + 1 == s.len_tokens())?;
    Some(s.arguments(1, end))
}

/// 外側の括弧を外した文
pub(super) fn bare(text: &str) -> &str {
    let mut t = text.trim();
    while t.starts_with('(') {
        let cs: Vec<char> = t.chars().collect();
        if crate::views::matching(&cs, 0) != Some(cs.len() - 1) {
            break;
        }
        t = t[1..t.len() - 1].trim();
    }
    t
}

/// `L^(2)[0,1]`・`L^(2)([0,1])` の範囲
pub(super) fn room(text: &str) -> Option<(String, String)> {
    let t: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let rest = t.strip_prefix("L^(2)")?;
    let inner = bare(rest);
    if inner == "ℝ" {
        return Some(("-∞".into(), "∞".into()));
    }
    let inner = inner.strip_prefix(['[', '(']).and_then(|t| t.strip_suffix([']', ')'])).unwrap_or(inner);
    let v = split_args(inner)?;
    let [a, b] = v.as_slice() else { return None };
    Some((a.text.trim().into(), b.text.trim().into()))
}

impl<'a> World<'a> {
    /// 一覧を読む。関数の空間の行が無ければ None
    pub fn read(lines: &[String], params: &'a Params) -> Option<World<'a>> {
        let mut w = World {
            params, inner: None, funs: BTreeMap::new(), families: BTreeMap::new(), spans: BTreeMap::new(), maps: BTreeMap::new(), rooms: BTreeMap::new(), numbers: BTreeMap::new(),
            shades: RefCell::default(), used: RefCell::default(), near: Cell::new(false), busy: RefCell::default(), rising: Cell::new(false), known: RefCell::default(),
        };
        for l in lines {
            w.line(l);
        }
        let squares = || lines.iter().any(|l| l.matches("∈ℝ)").count() > 1 && l.contains("@int("));
        (w.inner.is_some() || !w.maps.is_empty() || squares()).then_some(w)
    }

    fn line(&mut self, l: &str) {
        // T:L^(2)[0,1]→L^(2)[0,1]
        if let Some((name, rest)) = l.split_once(':').filter(|p| p.1.contains('→')) {
            if let (Some(n), Some((a, b))) = (one_name(name), rest.split_once('→')) {
                if let (Some(a), Some(b)) = (room(a), room(b)) {
                    if a == b {
                        self.rooms.insert(n, a);
                    }
                }
            }
            return;
        }
        let Some(v) = split_outside(l, '=').filter(|v| v.len() == 2) else { return };
        let (left, right) = (v[0].text.trim().trim_end_matches(':').trim().to_string(), v[1].text.trim().to_string());
        if let Some(args) = whole_call(&left, "dot") {
            let names: Vec<String> = args.iter().filter_map(|a| one_name(a)).collect();
            if let (Ok(names), true, None) = (<[String; 2]>::try_from(names), right.contains("@int(") || right.contains("@sum("), &self.inner) {
                let functions = |s: Scan| names.iter().all(|n| s.uses(n).any(|k| !matches!(s.tok(k + 1), Some(Tok::Sub))));
                if names[0] != names[1] && Scan::new(&right).is_some_and(functions) {
                    self.inner = Some(Inner { names, right, line: l.into() });
                }
            }
            return;
        }
        // e_(n)(x)=…・e_(n)=…（e_(…) は、e が数なので字のまま読む）
        if let Some((name, index, rest)) = indexed(&left) {
            let var = match bare(&rest) {
                "" => Some(String::new()),
                v => one_name(v),
            };
            if let (Some(n), Some(var)) = (one_name(&index), var) {
                self.families.entry(name).or_insert((n, if var.is_empty() { "x".into() } else { var }, right));
            }
            return;
        }
        let Some(s) = Scan::new(&left) else { return };
        let own = |v: &String| !self.params.contains_key(v);
        match (s.tok(0), s.tok(1), s.tok(2), s.tok(3), s.len_tokens()) {
            (Some(Tok::Var(n)), None, ..) if own(n) => {
                if let Some(items) = whole_call(&right, "span") {
                    self.spans.entry(n.clone()).or_insert(items);
                } else if !matches!(n.as_str(), "x" | "y" | "z" | "t") && !vector(&right) {
                    // 数・関数の区別は、使う所で。x が無く t があれば、t の関数
                    let names = Scan::new(&right).map(|s| s.names()).unwrap_or_default();
                    let has = |v: &str| names.iter().any(|n| n == v);
                    let var = if !has("x") && has("t") && !self.params.contains_key("t") { "t" } else { "x" };
                    self.funs.entry(n.clone()).or_insert(Fun { var: var.into(), body: right.clone(), bare: true, line: l.into() });
                    if Scan::new(&right).is_some_and(|s| !s.names().iter().any(|v| v == "x")) {
                        self.numbers.entry(n.clone()).or_insert(right);
                    }
                }
            }
            (Some(Tok::Var(n)), Some(Tok::LParen), Some(Tok::Var(v)), Some(Tok::RParen), 4) if own(n) && !vector(&right) => {
                self.funs.entry(n.clone()).or_insert(Fun { var: v.clone(), body: right, bare: false, line: l.into() });
            }
            // (Tf)(x)=…
            (Some(Tok::LParen), Some(Tok::Var(t)), Some(Tok::Var(f)), Some(Tok::RParen), 7) if s.tok(4) == Some(&Tok::LParen) && own(t) => {
                if let Some(Tok::Var(v)) = s.tok(5) {
                    self.maps.entry(t.clone()).or_insert(Map { f: f.clone(), var: v.clone(), body: right });
                }
            }
            // T(f)(x)=…
            (Some(Tok::Var(t)), Some(Tok::LParen), Some(Tok::Var(f)), Some(Tok::RParen), 7) if s.tok(4) == Some(&Tok::LParen) && own(t) => {
                if let Some(Tok::Var(v)) = s.tok(5) {
                    self.maps.entry(t.clone()).or_insert(Map { f: f.clone(), var: v.clone(), body: right });
                }
            }
            _ => {}
        }
    }

    /// 内積の右辺が、引数を書かない $\int fg\,dx$ か
    pub fn short_rule(&self) -> bool {
        self.inner.as_ref().is_some_and(|r| Scan::new(&r.right).is_some_and(|s| r.names.iter().any(|n| s.uses(n).any(|k| s.tok(s.after_primes(k)) != Some(&Tok::LParen)))))
    }

    /// 番号の付いた名前 `e_(j)` で引ける名前か（`e_(n)(x)=…` の行か、`e_0`・`e_1` の行がある）
    fn numbered(&self, name: &str) -> bool {
        self.families.contains_key(name) || self.funs.keys().any(|n| n.strip_prefix(name).is_some_and(|r| !r.is_empty() && r.trim_start_matches('_').bytes().all(|b| b.is_ascii_digit())))
    }

    /// 関数の名前か（番号だけの `f_1` は、数でも関数）
    /// `e_(n)(x)=…`・`P=@gramschmidt(…)` の決まりだけがある名前の 1 つ（`e_3`・`P_3`）か
    pub fn from_family(&self, name: &str) -> bool {
        !self.params.contains_key(name) && !self.funs.contains_key(name) && (self.family_member(name).is_some() || self.listed_member(name).is_some())
    }

    /// 決める行の無い 1 文字の関数（$\langle Tf,g\rangle=\langle f,Tg\rangle$ の f・g）が残っているか
    pub fn undecided(&self, line: &str) -> bool {
        Scan::new(line).is_some_and(|s| s.names().iter().any(|n| super::super::operators::is_function_letter(n) && !self.is_function(n) && !self.params.contains_key(n) && !self.maps.contains_key(n)))
    }

    /// 数だけで決めた名前 `c=3`
    pub fn constant_name(&self, name: &str) -> bool {
        self.numbers.get(name).is_some_and(|r| self.function(r).is_ok_and(|t| t.is_number())) && self.funs.get(name).is_some_and(|f| !f.body.contains('@'))
    }

    /// 番号ごとの決まりの行なら、名前と番号の文字・右辺
    pub fn family_line(&self, line: &str) -> Option<(String, String)> {
        let [left, right] = World::sides(line)?;
        let (name, ..) = indexed(&left)?;
        self.families.get(&name).filter(|f| f.2 == right).map(|_| (name, right))
    }

    pub fn is_function(&self, name: &str) -> bool {
        !self.params.contains_key(name) && (self.funs.contains_key(name) || self.family_member(name).is_some() || self.listed_member(name).is_some())
    }

    /// 直交化した並び `P=@gramschmidt(1,x,x^2)` の 1 つ `P_3` の、並びと番号
    fn listed_member(&self, name: &str) -> Option<(Vec<String>, usize)> {
        let cut = name.find(|c: char| c.is_ascii_digit())?;
        let k = name[cut..].parse::<usize>().ok().filter(|k| *k > 0)?;
        let f = self.funs.get(name[..cut].trim_end_matches('_'))?;
        Some((self.items(listed(&f.body)?), k))
    }

    /// 並び 1 つ `[1,x]`・張る空間の名前で渡した引数を、関数の並びに
    pub fn items(&self, args: Vec<String>) -> Vec<String> {
        let [one] = args.as_slice() else { return args };
        let t = one.trim();
        if t.starts_with(['[', '⦃']) {
            let inner: String = t.chars().skip(1).take(t.chars().count().saturating_sub(2)).collect();
            return split_args(&inner).map(|v| v.into_iter().map(|a| a.text).collect()).unwrap_or(args);
        }
        self.spans.get(&unwritten(t)).cloned().unwrap_or(args)
    }

    fn family_member(&self, name: &str) -> Option<(String, i64)> {
        let cut = name.find(|c: char| c.is_ascii_digit())?;
        let k = name[cut..].parse().ok()?;
        let base = name[..cut].trim_end_matches('_');
        self.families.contains_key(base).then(|| (base.to_string(), k))
    }

    /// `e_(j)`・`{proj_V} f`・`Tf` を、括弧の付いた呼び出しに直した文
    pub fn placed(&self, text: &str) -> Result<String, String> {
        // 番号の付いた名前（字の並びで。`e_(` は字句に分けられない）
        let mut cs: Vec<char> = text.chars().collect();
        let mut k = 0;
        while k + 1 < cs.len() {
            let c = cs[k];
            let own = c.is_alphabetic() && cs[k + 1] == '_' && cs.get(k + 2) == Some(&'(') && (k == 0 || !cs[k - 1].is_alphabetic() || !cs[..k].iter().rev().take_while(|c| **c != ' ' && **c != '{').any(|c| *c == '@')) && self.numbered(&c.to_string());
            if let (true, Some(end)) = (own, crate::views::matching(&cs, k + 2)) {
                let index: String = cs[k + 3..end].iter().collect();
                // すぐ後の括弧は点
                let (at, next) = match cs.get(end + 1) {
                    Some('(') => crate::views::matching(&cs, end + 1).map_or((String::new(), end + 1), |e| (format!(",{}", cs[end + 2..e].iter().collect::<String>()), e + 1)),
                    _ => (String::new(), end + 1),
                };
                let new: Vec<char> = format!("{{{c}{FAMILY}}}({}{at})", index).chars().collect();
                let len = format!("{{{c}{FAMILY}}}(").chars().count();
                cs.splice(k..next, new);
                k += len;
                continue;
            }
            k += 1;
        }
        let mut text: String = cs.into_iter().collect();
        for _ in 0..DEEP {
            let Some(s) = Scan::new(&text) else { return Err("式を読めません".into()) };
            let Some(new) = self.place_one(&s)? else { return Ok(text) };
            text = new;
        }
        Err("式が大きすぎます".into())
    }

    /// 射影・作用素の 1 つを直す
    fn place_one(&self, s: &Scan) -> Result<Option<String>, String> {
        // 内側（後ろ）から: Tproj_V f・T T f
        for k in (0..s.len_tokens()).rev() {
            let Some(Tok::Var(v)) = s.tok(k) else { continue };
            let (name, from) = if let Some(low) = v.strip_prefix("proj") {
                match low.strip_prefix('_') {
                    Some(low) if !low.is_empty() => (self.shade(low), k + 1),
                    _ if low.is_empty() && s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen) => {
                        let Some(end) = s.close(k + 2) else { continue };
                        (self.shade(&s.chars(s.end(k + 2), s.start(end))), end + 1)
                    }
                    _ => continue,
                }
            } else if self.maps.contains_key(v) {
                (format!("{v}{FAMILY}map"), k + 1)
            } else {
                continue;
            };
            // T^(2) f
            let mut times = 1usize;
            let mut from = from;
            if self.maps.contains_key(v) && s.tok(from) == Some(&Tok::Caret) && s.tok(from + 1) == Some(&Tok::LParen) {
                if let (Some(Tok::Num(n)), Some(Tok::RParen)) = (s.tok(from + 2), s.tok(from + 3)) {
                    if (1.0..=20.0).contains(n) && n.fract() == 0.0 {
                        times = *n as usize;
                        from += 4;
                    }
                }
            }
            // 渡すもの: 括弧か、名前 1 つ（番号・点の括弧も）
            let end = match s.tok(from) {
                Some(Tok::LParen) => s.close(from),
                Some(Tok::Var(n)) => match s.tok(from + 1) {
                    Some(Tok::LParen) if n.contains(FAMILY) || self.is_function(n) => s.close(from + 1),
                    _ => Some(from),
                },
                Some(Tok::Func(_)) if s.tok(from + 1) == Some(&Tok::LParen) => s.close(from + 1),
                Some(Tok::Num(_)) => Some(from),
                _ => None,
            };
            let Some(end) = end else { continue };
            let inner = s.chars(s.start(from), s.end(end));
            // (Tf)(x)・(proj_V f)(x)・T(f)(x): 点の括弧
            let wrapped = k > 0 && s.tok(k - 1) == Some(&Tok::LParen) && s.tok(end + 1) == Some(&Tok::RParen) && s.tok(end + 2) == Some(&Tok::LParen) && (k < 2 || !matches!(s.tok(k - 2), Some(Tok::Op(_) | Tok::Func(_) | Tok::Var(_))));
            let (start, stop) = if wrapped { (k - 1, end + 1) } else { (k, end) };
            let (at, stop) = match s.tok(stop + 1) {
                Some(Tok::LParen) => s.close(stop + 1).map_or((None, stop), |e| (Some(s.chars(s.end(stop + 1), s.start(e))), e)),
                _ => (None, stop),
            };
            let mut call = bare(&inner).to_string();
            for n in 0..times {
                let at = at.as_ref().filter(|_| n + 1 == times).map(|a| format!(",{a}")).unwrap_or_default();
                call = format!("{{{name}}}({call}{at})");
            }
            return Ok(Some(format!("{} {call} {}", s.chars(0, s.start(start)), s.chars(s.end(stop), s.len()))));
        }
        Ok(None)
    }

    fn shade(&self, low: &str) -> String {
        let mut v = self.shades.borrow_mut();
        let k = v.iter().position(|s| s == low).unwrap_or_else(|| {
            v.push(low.into());
            v.len() - 1
        });
        format!("{FAMILY}proj{k}")
    }

    /// 構文木に
    pub fn parse(&self, text: &str, more: &[&str]) -> Result<Expr, String> {
        let text = self.placed(text)?;
        let mut names: Vec<String> = self.funs.iter().filter(|(_, f)| !f.bare).map(|(n, _)| n.clone()).chain(more.iter().map(|s| s.to_string())).collect();
        if let Some(s) = Scan::new(&text) {
            // e_1(x)・f_2(x): 引数を書かずに決めた関数も、x・t の値の呼び出しなら
            for k in 0..s.len_tokens() {
                if let Some(Tok::Var(n)) = s.tok(k) {
                    let called = s.tok(k + 1) == Some(&Tok::LParen) && self.is_function(n) && !names.contains(n);
                    if n.contains(FAMILY) || called && matches!((s.tok(k + 2), s.tok(k + 3)), (Some(Tok::Var(_) | Tok::Num(_)), Some(Tok::RParen))) {
                        names.push(n.clone());
                    }
                }
            }
        }
        crate::parser::parse_with(&text, &names).map_err(|e| e.to_string())
    }

    /// 関数の名前だけの式を、x の式に
    pub fn function(&self, text: &str) -> Result<Term, String> {
        self.with_inner(text, &Env { var: "x".into(), ..Env::default() }, &[])
    }

    fn with_inner(&self, text: &str, env: &Env, more: &[&str]) -> Result<Term, String> {
        self.parse(text, more).and_then(|e| self.lower(&e, env)).and_then(|e| self.term(&e))
    }

    /// 名前 `key` の右辺をたどる。たどっている途中の名前に戻れば誤り
    fn once(&self, key: &str, go: impl FnOnce() -> Result<Term, String>) -> Result<Term, String> {
        if self.busy.borrow().iter().any(|k| k == key) {
            return Err(LOOPED.into());
        }
        self.busy.borrow_mut().push(key.into());
        let out = go();
        self.busy.borrow_mut().pop();
        out
    }

    /// 名前 `name` の右辺の種類を見る。見ている途中の名前に戻れば None
    pub fn asking<T>(&self, name: &str, go: impl FnOnce() -> T) -> Option<T> {
        let key = format!("{name}?");
        if self.busy.borrow().contains(&key) {
            return None;
        }
        self.busy.borrow_mut().push(key);
        let out = go();
        self.busy.borrow_mut().pop();
        Some(out)
    }

    /// 名前の無くなった式を、正確な式に
    pub fn term(&self, e: &Expr) -> Result<Term, String> {
        self.term_in(e, &["x"])
    }

    /// [`World::term`] の、動く文字が `letters` のもの
    pub fn term_in(&self, e: &Expr, letters: &[&str]) -> Result<Term, String> {
        let known = |v: &String| {
            let slider = self.params.contains_key(v);
            if slider && !letters.contains(&v.as_str()) {
                self.used.borrow_mut().insert(v.clone());
            }
            slider || letters.contains(&v.as_str())
        };
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        if let Some(n) = names.iter().find(|n| !known(n)) {
            return Err(format!("{} がどんな関数か数かの行を足してください", crate::expand::screen_name(n)));
        }
        let free: Vec<String> = letters.iter().map(|s| s.to_string()).collect();
        // 場合分けなど、書いた形のままでは式にできない記法は、開いてから
        let (t, a) = vanish::expr_with(e, self.params, &free).or_else(|why| crate::expand::isolated(|| crate::expand::expand(e, self.params)).ok().and_then(|e| vanish::expr_with(&e, self.params, &free).ok()).ok_or(why))?;
        Ok(vanish::simple(&crate::exact::commands::expand(&t), &a))
    }

    /// 番号の式の値
    pub fn whole(&self, e: &Expr) -> Option<i64> {
        let t = self.term(e).ok()?;
        t.as_rat().and_then(num::as_int).and_then(|n| i64::try_from(&n).ok())
    }

    pub fn expr(t: &Term) -> Result<Expr, String> {
        crate::parser::parse(&engine(t)).map_err(|_| "場合分けなどの入った関数の内積・射影は、まだ式で計算できません".to_string())
    }

    /// 関数・内積・射影・作用素を、全部 x の式に開いた構文木
    pub fn lower(&self, e: &Expr, env: &Env) -> Result<Expr, String> {
        let failed: RefCell<Option<String>> = RefCell::new(None);
        let out = e.rewrite(&|e| match self.open(e, env) {
            Ok(v) => v,
            Err(why) => {
                failed.borrow_mut().get_or_insert(why);
                Some(Expr::Num(0.0))
            }
        });
        match failed.into_inner() {
            Some(why) => Err(why),
            None => Ok(out),
        }
    }

    /// 関数 `t`（x の式）の、点 `at` での値
    fn at(&self, t: &Term, at: &Expr) -> Result<Expr, String> {
        let e = Self::expr(t)?;
        Ok(e.substitute(&|v| (v == "x").then(|| at.clone())))
    }

    fn open(&self, e: &Expr, env: &Env) -> Result<Option<Expr>, String> {
        let here = || Expr::Var(env.var.clone());
        let slope = |t: Term, primes: u8| (0..primes).try_fold(t, |t, _| crate::exact::diff::diff(&t, "x").map_err(|_| "導関数を式で計算できません".to_string()));
        Ok(match e {
            Expr::Var(v) => {
                if let Some(e) = env.put.get(v) {
                    Some(e.clone())
                } else if let Some(t) = env.given.get(v) {
                    Some(self.at(t, &here())?)
                } else if self.is_function(v) {
                    Some(self.at(&self.named(v)?, &here())?)
                } else {
                    // スライダーは今の値で（式のまま積分・平方根を開くには、正か負かが要る）
                    self.params.get(v).filter(|c| c.im == 0.0 && c.re.is_finite() && v != "x" && *v != env.var).map(|c| {
                        self.used.borrow_mut().insert(v.clone());
                        Expr::Num(c.re)
                    })
                }
            }
            Expr::Prime { name, order } => {
                let t = match env.given.get(name) {
                    Some(t) => t.clone(),
                    None if self.is_function(name) => self.named(name)?,
                    None => return Ok(None),
                };
                Some(self.at(&slope(t, *order)?, &here())?)
            }
            Expr::Apply { name, primes, args } => {
                let args = args.iter().map(|a| self.lower_argument(name, a, env)).collect::<Result<Vec<_>, _>>()?;
                if let Some(family) = name.strip_suffix(FAMILY) {
                    let k = self.whole(&args[0]).ok_or_else(|| format!("{family} の番号が整数になりません"))?;
                    let t = slope(self.member(family, k)?, *primes)?;
                    return Ok(Some(self.at(&t, args.get(1).unwrap_or(&here()))?));
                }
                let special = if let Some(k) = name.strip_prefix(&format!("{FAMILY}proj")) {
                    let low = self.shades.borrow().get(k.parse::<usize>().unwrap_or(usize::MAX)).cloned().ok_or("内部エラー: 射影の形")?;
                    Some(self.project(&self.basis(&low)?, &self.inner_function(&args[0], env)?)?)
                } else if let Some(t) = name.strip_suffix(&format!("{FAMILY}map")) {
                    Some(self.apply(t, &self.inner_function(&args[0], env)?)?)
                } else {
                    None
                };
                if let Some(t) = special {
                    return Ok(Some(self.at(&t, args.get(1).unwrap_or(&here()))?));
                }
                let t = match env.given.get(name) {
                    Some(t) => t.clone(),
                    None if self.is_function(name) => self.named(name)?,
                    None => return Ok(None),
                };
                Some(self.at(&slope(t, *primes)?, &args[0])?)
            }
            Expr::Op { op, args } if op == "dot" && args.len() == 2 => {
                let (f, g) = (self.inner_function(&self.lower_free(&args[0], env)?, env)?, self.inner_function(&self.lower_free(&args[1], env)?, env)?);
                Some(Self::expr(&self.product(&f, &g)?)?)
            }
            Expr::Op { op, args } if op == "norm" && args.len() == 1 && self.inner.is_some() => {
                let f = self.inner_function(&self.lower_free(&args[0], env)?, env)?;
                Some(Self::expr(&self.length(&f)?)?)
            }
            // 範囲の決まった和は、1 項ずつ
            Expr::Binder { op, var, args, body } if op == "sum" && args.len() == 2 => {
                let ends = (self.lower(&args[0], env)?, self.lower(&args[1], env)?);
                let (Some(a), Some(b)) = (self.whole(&ends.0), self.whole(&ends.1)) else { return Ok(None) };
                let mut sum = Expr::Num(0.0);
                for k in a..=b {
                    if crate::exact::exhausted() {
                        return Err("和の項が多すぎます".into());
                    }
                    let mut env = env.clone();
                    env.put.insert(var.clone(), Expr::Num(k as f64));
                    sum = crate::diff::add(sum, self.lower(body, &env)?);
                }
                Some(sum)
            }
            Expr::Binder { op, var, args, body } if op == "int" => {
                let args = args.iter().map(|a| self.lower(a, env)).collect::<Result<Vec<_>, _>>()?;
                let mut env = env.clone();
                env.put.remove(var);
                env.var = var.clone();
                let body = self.lower(body, &env)?;
                if args.len() == 2 {
                    if let Some(e) = self.primitive(var, &args, &body) {
                        return Ok(Some(e));
                    }
                }
                Some(Expr::Binder { op: op.clone(), var: var.clone(), args, body: Box::new(body) })
            }
            _ => None,
        })
    }

    /// 端か中身に x の残る積分 $\int_0^xf(t)\,dt$・$\int_0^1\min(x,t)f(t)\,dt$ を、どこでも途切れない原始関数で
    fn primitive(&self, var: &str, args: &[Expr], body: &Expr) -> Option<Expr> {
        if var == "x" || !(body.uses_var("x") || args.iter().any(|a| a.uses_var("x"))) || args.iter().any(|a| a.infinity_sign().is_some()) {
            return None;
        }
        let ends = [self.term(&args[0]).ok()?, self.term(&args[1]).ok()?];
        // min(x,t)・max(x,t)・|x−t| は、t = x で分ける（範囲が x をまたぐ、内積の範囲の全体のとき）
        let fold = Cell::new(false);
        body.rewrite(&|e| {
            fold.set(fold.get() || matches!(e, Expr::Call(Func::Min | Func::Max | Func::Abs, _)));
            None
        });
        let parts = if fold.get() {
            let d = self.range()?;
            let whole = [&d.0, &d.1].iter().zip(&ends).all(|(a, b)| self.function(a).is_ok_and(|a| vanish::vanishes(&sub(a, b.clone()))));
            if !whole {
                return None;
            }
            vec![(ends[0].clone(), x(), self.beside(body, var, false)?), (x(), ends[1].clone(), self.beside(body, var, true)?)]
        } else {
            vec![(ends[0].clone(), ends[1].clone(), body.clone())]
        };
        let mut sum = Vec::new();
        for (a, b, e) in parts {
            let f = self.term_in(&e, &["x", var]).ok()?;
            if !super::super::operators::smooth(&f) {
                return None;
            }
            let g = crate::exact::integrate::antiderivative(&f, var).ok().flatten().filter(super::super::operators::smooth)?;
            let at = |v: &Term| crate::exact::diff::subst_checked(&g, var, v).ok();
            sum.push(sub(at(&b)?, at(&a)?));
        }
        Self::expr(&vanish::simple(&crate::exact::commands::expand(&add(sum)), &Default::default())).ok()
    }

    /// 内積の行の、積分の両端の文
    fn range(&self) -> Option<(String, String)> {
        let s = Scan::new(&self.inner.as_ref()?.right)?;
        match s.arguments(1, s.close(1)?).as_slice() {
            [_, a, b] => Some((a.clone(), b.clone())),
            _ => None,
        }
    }

    /// $t<x$（`after` なら $t>x$）での、min・max・絶対値を決めた式。境目が t = x でなければ None
    fn beside(&self, body: &Expr, var: &str, after: bool) -> Option<Expr> {
        let lost = Cell::new(false);
        let out = body.rewrite(&|e| {
            let Expr::Call(f @ (Func::Min | Func::Max | Func::Abs), a) = e else { return None };
            if !e.uses_var(var) || !e.uses_var("x") {
                if e.uses_var(var) {
                    lost.set(true);
                }
                return None;
            }
            // 差 c(t − x) の符号
            let gap = match (f, a.as_slice()) {
                (Func::Abs, [u]) => u.clone(),
                (_, [u, v]) => crate::diff::sub(u.clone(), v.clone()),
                _ => {
                    lost.set(true);
                    return None;
                }
            };
            let c = self.term_in(&gap, &["x", var]).ok().and_then(|g| {
                let c = crate::exact::diff::diff(&g, var).ok()?;
                let line = mul(vec![c.clone(), sub(Term::Sym(var.into()), x())]);
                vanish::vanishes(&crate::exact::commands::expand(&sub(g, line))).then(|| sign(&c, self.params)).flatten()
            });
            let Some(c) = c.filter(|c| *c != 0) else {
                lost.set(true);
                return None;
            };
            let up = (c > 0) == after;
            Some(match f {
                Func::Abs => if up { gap } else { Expr::Neg(Box::new(gap)) },
                Func::Max => a[usize::from(!up)].clone(),
                _ => a[usize::from(up)].clone(),
            })
        });
        (!lost.get()).then_some(out)
    }

    /// 引数: 作用素・射影に渡す関数は、引数を書かない形のまま x の式に
    fn lower_argument(&self, name: &str, a: &Expr, env: &Env) -> Result<Expr, String> {
        if name.contains(FAMILY) && !name.ends_with(FAMILY) { self.lower_free(a, env) } else { self.lower(a, env) }
    }

    fn lower_free(&self, a: &Expr, env: &Env) -> Result<Expr, String> {
        self.lower(a, &Env { var: "x".into(), ..env.clone() })
    }

    fn inner_function(&self, a: &Expr, _: &Env) -> Result<Term, String> {
        self.term(a)
    }

    /// 決めた関数の x の式
    pub fn named(&self, name: &str) -> Result<Term, String> {
        if let Some(t) = self.known.borrow().get(name) {
            return Ok(t.clone());
        }
        self.used.borrow_mut().insert(name.into());
        let t = if let Some(f) = self.funs.get(name) {
            let mut env = Env { var: "x".into(), ..Env::default() };
            if f.var != "x" {
                env.put.insert(f.var.clone(), Expr::Var("x".into()));
            }
            self.once(name, || self.with_inner(&f.body, &env, &[]))?
        } else if let Some((family, k)) = self.family_member(name) {
            self.member(&family, k)?
        } else if let Some((items, k)) = self.listed_member(name) {
            let fs = items.iter().map(|f| self.function(f)).collect::<Result<Vec<_>, _>>()?;
            let (es, _) = self.orthogonal(&fs)?;
            es.get(k - 1).map(|e| e.0.clone()).ok_or_else(|| format!("直交化した関数は {} 個です", es.len()))?
        } else {
            return Err(format!("{} がどんな関数かの行を足してください（例: {}(x) = x²）", crate::expand::screen_name(name), crate::expand::screen_name(name)));
        };
        if matches!(t, Term::Tuple(_) | Term::List(_) | Term::Matrix(..)) {
            return Err(format!("{} の値が 1 つの数ではありません", crate::expand::screen_name(name)));
        }
        self.known.borrow_mut().insert(name.into(), t.clone());
        Ok(t)
    }

    /// 番号の付いた関数の k 番目。番号ごとの行があれば、それ
    pub fn member(&self, family: &str, k: i64) -> Result<Term, String> {
        for own in [format!("{family}{k}"), format!("{family}_{k}")] {
            if self.funs.contains_key(&own) {
                return self.named(&own);
            }
        }
        let key = format!("{family}({k})");
        if let Some(t) = self.known.borrow().get(&key) {
            return Ok(t.clone());
        }
        let Some((n, var, body)) = self.families.get(family) else { return Err(format!("{family} の {k} 番目を決める行がありません")) };
        self.used.borrow_mut().insert(family.into());
        let mut env = Env { var: "x".into(), ..Env::default() };
        env.put.insert(n.clone(), Expr::Num(k as f64));
        if var != "x" {
            env.put.insert(var.clone(), Expr::Var("x".into()));
        }
        // 前の番号を使う決まりは、小さい方から（深い入れ子にしない）
        if !self.rising.replace(true) {
            (0..k).for_each(|j| drop(self.member(family, j)));
            self.rising.set(false);
        }
        let t = self.once(&key, || self.with_inner(body, &env, &[]))?;
        self.known.borrow_mut().insert(key, t.clone());
        Ok(t)
    }

    /// 作用素を関数に
    pub fn apply(&self, name: &str, f: &Term) -> Result<Term, String> {
        let m = self.maps.get(name).ok_or("内部エラー: 作用素の名前")?;
        self.used.borrow_mut().insert(name.into());
        let mut env = Env { var: "x".into(), ..Env::default() };
        if m.var != "x" {
            env.put.insert(m.var.clone(), Expr::Var("x".into()));
        }
        env.given.insert(m.f.clone(), f.clone());
        self.with_inner(&m.body, &env, &[&m.f])
    }

    /// 数の式の正確な値。閉じた形が無ければ小数（[`World::near`]）
    pub fn number(&self, e: &Expr) -> Result<Term, String> {
        let exact = vanish::expr_with(e, self.params, &[]);
        match exact {
            Ok((t, a)) => return Ok(vanish::simple(&crate::exact::commands::expand(&t), &a)),
            Err(why) if why.contains("発散") => return Err(format!("積分が発散します（{why}）")),
            Err(_) => {}
        }
        let value = crate::expand::expand(e, self.params).ok().and_then(|e| {
            let p = crate::eval::Program::compile_with(&e, &[], self.params).ok()?;
            let mut out = [num_complex::Complex64::default()];
            p.eval_batch(&[], &mut out);
            Some(out[0])
        });
        let v = value.filter(|v| v.re.is_finite() && v.im.abs() < 1e-12).ok_or("内積の積分を計算できません")?;
        self.near.set(true);
        num::rat_of_literal((v.re * 1e13).round() / 1e13).map(Term::Num).ok_or_else(|| "内積の積分を計算できません".into())
    }

    /// $\langle f,g\rangle$ の値
    pub fn product(&self, f: &Term, g: &Term) -> Result<Term, String> {
        let r = self.inner.as_ref().ok_or("内積の行がありません（例: ⟨f, g⟩ = ∫₀¹ f(x) g(x) dx）")?;
        if f.is_zero() || g.is_zero() {
            return Ok(Term::zero());
        }
        if crate::exact::term::has_i(f) || crate::exact::term::has_i(g) {
            return Err("複素数の値の関数の内積は、まだこの道では計算できません".into());
        }
        let key = format!("⟨{}|{}⟩", to_engine(f), to_engine(g));
        if let Some(t) = self.known.borrow().get(&key) {
            return Ok(t.clone());
        }
        let mut env = Env { var: "x".into(), ..Env::default() };
        env.given.insert(r.names[0].clone(), f.clone());
        env.given.insert(r.names[1].clone(), g.clone());
        // 実数の値の関数どうしなので、共役は要らない
        let right = r.right.replace("conj(", "(");
        let names: Vec<&str> = r.names.iter().map(String::as_str).collect();
        let e = self.parse(&right, &names)?;
        let t = self.number(&self.lower(&e, &env)?)?;
        self.known.borrow_mut().insert(key, t.clone());
        Ok(t)
    }

    /// 長さの 2 乗。負なら、内積でない
    pub fn square(&self, f: &Term) -> Result<Term, String> {
        let s = self.product(f, f)?;
        match sign(&s, self.params) {
            Some(-1) => Err("⟨f, f⟩ が負になる関数があるので、この行は内積ではありません".into()),
            _ => Ok(s),
        }
    }

    pub fn length(&self, f: &Term) -> Result<Term, String> {
        let s = self.square(f)?;
        Ok(vanish::simple(&crate::exact::term::pow(s, Term::rat(1, 2)), &Default::default()))
    }

    /// 張る空間・関数 1 つの文から、もとになる関数の並び
    pub fn basis(&self, text: &str) -> Result<Vec<Term>, String> {
        let t = bare(text);
        let name = one_name(t).unwrap_or_else(|| unwritten(t));
        if let Some(v) = self.spans.get(&name) {
            self.used.borrow_mut().insert(name);
            return v.iter().map(|f| self.function(f)).collect();
        }
        if let Some(v) = whole_call(t, "span") {
            return v.iter().map(|f| self.function(f)).collect();
        }
        // e_1 は、名前に直すと e1（e × 1 とも読める）ので、名前のまま引く
        Ok(vec![if self.is_function(&name) { self.named(&name)? } else { self.function(t)? }])
    }

    /// $e_k=f_k-\sum_{j<k}\frac{\langle f_k,e_j\rangle}{\langle e_j,e_j\rangle}e_j$（前の関数の 1 次結合は除く）。返すのは $(e_k,\langle e_k,e_k\rangle)$
    pub fn orthogonal(&self, fs: &[Term]) -> Result<(Vec<(Term, Term)>, usize), String> {
        let mut out: Vec<(Term, Term)> = Vec::new();
        let mut dropped = 0;
        for f in fs {
            let e = sub(f.clone(), self.shadow(&out, f)?);
            let e = vanish::simple(&crate::exact::commands::expand(&e), &Default::default());
            let s = self.square(&e)?;
            if vanish::vanishes(&s) || self.near.get() && value(&s, self.params).is_some_and(|v| v.abs() < 1e-11) {
                if !vanish::vanishes(&e) && !self.near.get() {
                    return Err(format!("⟨f, f⟩ = 0 になる 0 でない関数 f = {} があるので、この行では正定値の内積ではありません", super::shown(&e)));
                }
                dropped += 1;
                continue;
            }
            out.push((e, s));
        }
        Ok((out, dropped))
    }

    fn shadow(&self, es: &[(Term, Term)], f: &Term) -> Result<Term, String> {
        let parts = es.iter().map(|(e, s)| Ok(mul(vec![div(self.product(f, e)?, s.clone()), e.clone()]))).collect::<Result<Vec<_>, String>>()?;
        Ok(add(parts))
    }

    /// $\operatorname{proj}_Vf$
    pub fn project(&self, basis: &[Term], f: &Term) -> Result<Term, String> {
        let (es, _) = self.orthogonal(basis)?;
        let t = self.shadow(&es, f)?;
        Ok(vanish::simple(&crate::exact::commands::expand(&t), &Default::default()))
    }

    /// 内積の行の、動く範囲と重み。積分 1 つで $f(x)g(x)w(x)$ の形のときだけ
    pub fn domain(&self) -> Option<Domain> {
        let r = self.inner.as_ref()?;
        let names: Vec<&str> = r.names.iter().map(String::as_str).collect();
        let Expr::Binder { op, var, args, body } = self.parse(&r.right.replace("conj(", "("), &names).ok()? else { return None };
        let [_, _] = <[Expr; 2]>::try_from(args).ok()?;
        if op != "int" {
            return None;
        }
        let side = |f: Term, g: Term| -> Option<Term> {
            let mut env = Env { var: var.clone(), ..Env::default() };
            env.given.insert(r.names[0].clone(), f);
            env.given.insert(r.names[1].clone(), g);
            let e = self.lower(&body, &env).ok()?;
            self.term(&e.substitute(&|v| (*v == var).then(|| Expr::Var("x".into())))).ok()
        };
        let weight = side(Term::one(), Term::one())?;
        // f と g を違う式にしても、積 × 重み
        let (f, g) = (add(vec![x(), Term::int(3)]), add(vec![mul(vec![x(), x()]), Term::int(5)]));
        if !vanish::vanishes(&sub(side(f.clone(), g.clone())?, mul(vec![f, g, weight.clone()]))) {
            return None;
        }
        let s = Scan::new(&r.right)?;
        let end = s.close(1)?;
        let ends = s.arguments(1, end);
        let [_, lo, hi] = ends.as_slice() else { return None };
        Some(Domain { lo: self.constant(lo)?, hi: self.constant(hi)?, weight })
    }

    /// 数の文（∞ はそのまま）
    pub fn constant(&self, text: &str) -> Option<String> {
        let t = text.trim();
        if t.contains('∞') {
            return Some(t.replace('+', ""));
        }
        self.function(t).ok().filter(|t| !crate::exact::circle::uses(t, "x")).map(|t| engine(&t))
    }

    /// 等式の両辺
    pub fn sides(line: &str) -> Option<[String; 2]> {
        let v = split_outside(line, '=').filter(|v| v.len() == 2)?;
        Some([v[0].text.trim().into(), v[1].text.trim().into()])
    }

    /// 行の中の関係の記号があるか
    pub fn related(line: &str) -> bool {
        Scan::new(line).is_none_or(|s| s.outside(|t| matches!(t, Tok::Rel(_)))) || line.contains(['≠', '∈', '∉', '⟂'])
    }
}

/// 直交化の命令の引数
pub(super) fn listed(text: &str) -> Option<Vec<String>> {
    ["gramschmidt", "orthogonalize"].iter().find_map(|o| whole_call(text, o))
}

/// 値が数でない右辺か（ベクトル・行列・並び・集合・命令で作るもの）
fn vector(right: &str) -> bool {
    right.contains(['⟦', '⦃', '…', '→']) || right.trim_start().starts_with('[') || split_args(bare(right)).is_some_and(|v| v.len() > 1)
}

/// `e_(n)(x)` の、名前・番号・残り
fn indexed(left: &str) -> Option<(String, String, String)> {
    let cs: Vec<char> = left.trim().chars().collect();
    if !cs.first()?.is_alphabetic() || cs.get(1) != Some(&'_') || cs.get(2) != Some(&'(') {
        return None;
    }
    let end = crate::views::matching(&cs, 2)?;
    Some((cs[0].to_string(), cs[3..end].iter().collect(), cs[end + 1..].iter().collect()))
}

/// 数の値（スライダーは今の値）
pub(super) fn value(t: &Term, params: &Params) -> Option<f64> {
    let t = vanish::at_sliders(t, params)?;
    if !t.is_number() {
        return None;
    }
    let (re, im) = crate::exact::ball::value(&t, 96).ok()?.to_f64();
    (im.abs() < 1e-20 && re.is_finite()).then_some(re)
}

/// 数の符号（0 と示せたときだけ 0）
pub(super) fn sign(t: &Term, params: &Params) -> Option<i32> {
    if vanish::vanishes(t) {
        return Some(0);
    }
    let v = value(t, params)?;
    (v.abs() > 1e-13).then_some(if v > 0.0 { 1 } else { -1 })
}

/// 計算エンジンの文。16 桁以上の整数は、読み戻すときに丸まらないように 2 つに分けて書く
pub(super) fn engine(t: &Term) -> String {
    fn digits(d: &str) -> String {
        if d.len() < 16 {
            let t = d.trim_start_matches('0');
            return if t.is_empty() { "0".into() } else { t.into() };
        }
        let (h, l) = d.split_at(d.len() - 15);
        format!("({}*10^(15)+{})", digits(h), digits(l))
    }
    let text = to_engine(t);
    if !text.as_bytes().windows(16).any(|w| w.iter().all(u8::is_ascii_digit)) {
        return text;
    }
    let (mut out, mut run) = (String::new(), String::new());
    for c in text.chars().chain([' ']) {
        if c.is_ascii_digit() {
            run.push(c);
            continue;
        }
        if !run.is_empty() {
            out.push_str(&digits(&run));
            run.clear();
        }
        out.push(c);
    }
    out.trim_end().into()
}
