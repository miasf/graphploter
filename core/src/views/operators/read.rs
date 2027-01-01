//! 作用素・数列を決める行と、それを使う行の読み方。
//!
//! | 決める行 | 読み方 |
//! |---|---|
//! | $S(a)=(0,a_1,a_2,\dots)$ | 書いた項から、$n$ 番目の項の式（[`listed`]）。初めの合わない項は 1 つずつ |
//! | $T(a)_n=a_{n+1}$・$S(a)_1=0,\ S(a)_n=a_{n-1}$ | 番号ごと |
//! | $D(p)=p'$・$E(p)=p(x+1)$・$J(p)=\int_0^xp(t)\,dt$・$(Tf)(x)=\dots$ | 関数を受け取って関数を返す |
//! | $M(p)=xp$・$H(p)=2p$・$N(a)=a-S(a)$ | ほかの作用素がある一覧でだけ、作用素（それだけなら、今までの 1 変数の関数） |
//!
//! 式は型（[`Val`]: 数・作用素・数列・関数）を付けて計算する。$DM$・$D(M(p))$・$(D\circ M)p$・$[D,M]p$ は、型が決まれば同じもの

use fieldnum::trees::CollectTree as _;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use crate::eval::Params;
use crate::exact::convert::Converter;
use crate::exact::term::{add, mul, pow, sub, Term};
use crate::exact::Stop;
use crate::expand::Defs;
use crate::generic::Scan;
use crate::parser::{BinOp, Expr, Rel, Tok};
use crate::views::{split_args, split_outside, unwritten};

use super::fun::{self, integer, Fun, Halt};
use super::seq::Seq;

pub(super) type R<T> = Result<T, Halt>;

/// 名前の中の、くり返し $D^2$・随伴 $S^*$ の印（英字の仲間なので、`{…}` の名前に入る。利用者は打てない）
const TIMES: char = 'ǃ';
/// くり返しの回数の限り
const REPEAT: usize = 60;
/// 関数を受け取る引数らしい文字
const FUNCTIONS: [&str; 11] = ["p", "q", "f", "g", "h", "u", "v", "w", "phi", "psi", "varphi"];
/// 関数の変数になる文字
const VARIABLES: [&str; 4] = ["x", "t", "s", "z"];

pub(in crate::views) fn is_function_letter(v: &str) -> bool {
    FUNCTIONS.contains(&v)
}

/// 作用素を決める行らしいか（ほかの行を見ずに）
pub(super) fn defines(line: &str) -> bool {
    let Some((left, right)) = sides(line) else { return false };
    match head(&left) {
        Some(Head::Whole(_, a)) => listing(&right).is_some() || sure(&right, &a),
        Some(Head::Entry(..) | Head::Curried(..)) => true,
        None => false,
    }
}

pub(super) fn halt<T>(s: impl Into<String>) -> R<T> {
    Err(Halt::Text(s.into()))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Seq,
    Fun,
}

#[derive(Debug, Clone)]
enum Body {
    /// 番号ごと: 1 つずつ決めた項と、`from` から先の一般項（文字 n）
    Entries { heads: BTreeMap<i64, Expr>, general: Option<(i64, Expr)> },
    /// 数列・関数の式（関数なら、その変数）
    Whole(Expr, String),
}

#[derive(Debug, Clone)]
pub(super) struct Rule {
    pub kind: Kind,
    param: String,
    body: Body,
    /// `(Tf)(x)=…`・`T(f)(x)=…` と、変数も書いて決めたか
    pub curried: bool,
    /// 関数を受け取る一般の定義（文書 29）としても読める行か（$f(x)$・$f(t)$ と呼ぶだけ。微分も、ずらした代入も無い）
    pub general: bool,
    /// 内積・有限の和を使って決めたか（文書 41 の D7 の道では計算できない）
    pub sums: bool,
    /// ほかの作用素があるので、作用素とも読める行（$xp$・$2p$）
    pub weak: bool,
    /// 決めた行
    pub lines: Vec<String>,
}

/// 作用素
#[derive(Debug, Clone)]
pub(super) enum Oper {
    Named(String),
    Same,
    /// 数・関数を掛ける
    Times(Box<Val>),
    Sum(Vec<(Oper, bool)>),
    /// 左が後
    Chain(Vec<Oper>),
    Star(Box<Oper>),
}

#[derive(Debug, Clone)]
pub(super) enum Val {
    Num(Term),
    Op(Oper),
    Seq(Seq),
    Fun(Fun),
}

pub(super) struct World<'a> {
    pub params: &'a Params,
    pub lines: Vec<String>,
    pub rules: BTreeMap<String, Rule>,
    /// 一般項の分かる数列と、決めた行
    pub seqs: BTreeMap<String, (Result<Seq, String>, String)>,
    funs: BTreeMap<String, (String, Expr)>,
    /// 番号の付いた関数 $s_k(x)=\sin kx$: 番号の文字・変数・右辺
    families: BTreeMap<String, (String, String, Expr)>,
    values: BTreeMap<String, Expr>,
    pub start: i64,
    defs: Defs,
    /// 使った名前
    pub used: RefCell<BTreeSet<String>>,
    /// 決まっていない数列・関数の文字
    pub letters: RefCell<BTreeSet<String>>,
    busy: RefCell<Vec<String>>,
}

fn text_of(s: Stop) -> String {
    match s {
        Stop::NotFound(s) | Stop::NotExist(s) => s,
        Stop::TimeUp => "計算が大きすぎます".into(),
    }
}

/// ラプラシアンの記号 Δ を、自分で決めた作用素の名前に
fn named_delta(lines: &mut [String]) {
    let own = |l: &String| {
        let l = l.trim_start();
        l.starts_with("@falling(@lap ") && l.contains('=') || l.strip_prefix("@lap").map(str::trim_start).is_some_and(|r| {
            let Some((head, body)) = r.split_once('=') else { return false };
            let arg = head.trim().strip_prefix('(').and_then(|h| h.strip_suffix(')')).map(str::trim);
            head.starts_with("@falling(") || arg.is_some_and(|a| FUNCTIONS.contains(&a) && body.replace(' ', "").contains(&format!("{a}(")))
        })
    };
    if lines.iter().any(own) {
        lines.iter_mut().filter(|l| l.contains("@lap")).for_each(|l| *l = l.replace("@lap", "{Delta}"));
    }
}

/// 行の `=` の左右（`=` が 1 つのときだけ）
fn sides(line: &str) -> Option<(String, String)> {
    let v = split_outside(line, '=')?;
    let [l, r] = v.as_slice() else { return None };
    (!l.text.is_empty() && !r.text.is_empty() && !l.text.contains(['<', '>', '≤', '≥', '∈', '≠', '⇔', '⇒'])).then(|| (l.text.clone(), r.text.clone()))
}

/// 決める行の左辺
enum Head {
    /// `S(a)`・`S(a_1,a_2,…)`
    Whole(String, String),
    /// `S(a)_n`・`(Sa)_3`: 番号の文字か、数
    Entry(String, String, Result<i64, (String, i64)>),
    /// `(Tf)(x)`・`T(f)(x)`
    Curried(String, String, String),
}

fn head(left: &str) -> Option<Head> {
    let s = Scan::new(left)?;
    let var = |k: usize| if let Some(Tok::Var(v)) = s.tok(k) { Some(v.clone()) } else { None };
    let end = s.len_tokens();
    let falling = |open: usize| -> Option<Vec<String>> { (s.close(open)? + 1 == end).then(|| s.arguments(open, end - 1)) };
    let place = |t: &str| -> Option<Result<i64, (String, i64)>> {
        if let Ok(k) = t.parse::<i64>() {
            return Some(Ok(k));
        }
        let t: String = t.chars().filter(|c| *c != ' ').collect();
        let cut = t.find(['+', '-']).unwrap_or(t.len());
        let shift = if cut == t.len() { 0 } else { t[cut..].trim_start_matches('+').parse().ok()? };
        let name = &t[..cut];
        (name.chars().count() == 1 && name.chars().all(char::is_alphabetic)).then(|| Err((name.to_string(), shift)))
    };
    match (s.tok(0)?, s.tok(1)?) {
        // S(a)_n → S @falling(a,n)
        (Tok::Var(name), Tok::Op(o)) if o == "falling" => {
            let args = falling(2)?;
            let [a, n] = args.as_slice() else { return None };
            Some(Head::Entry(name.clone(), unwritten(a), place(n)?))
        }
        (Tok::Op(o), Tok::LParen) if o == "falling" => {
            let (Some(name), Some(a), Some(Tok::Comma)) = (var(2), var(3), s.tok(4)) else { return None };
            let args = falling(1)?;
            Some(Head::Entry(name, a, place(args.get(1)?)?))
        }
        (Tok::Var(name), Tok::LParen) => {
            let close = s.close(1)?;
            let args = s.arguments(1, close);
            if close + 1 == end {
                if let [a] = args.as_slice() {
                    return (close == 3).then(|| Head::Whole(name.clone(), unwritten(a)));
                }
                // S(a_1,a_2,a_3,…)
                let (last, firsts) = args.split_last()?;
                let base = unwritten(firsts.first()?).trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('_').to_string();
                let at = |t: &String| unwritten(t).strip_prefix(&base).and_then(|d| d.trim_start_matches('_').parse::<i64>().ok());
                let ks: Vec<i64> = firsts.iter().map(at).collect::<Option<_>>()?;
                return (last == "…" && ks.len() > 1 && ks.windows(2).all(|w| w[1] == w[0] + 1) && ks[0] <= 1).then(|| Head::Whole(name.clone(), base));
            }
            let (Some(Tok::LParen), Some(x), [a]) = (s.tok(close + 1), var(close + 2), args.as_slice()) else { return None };
            (close == 3 && close + 4 == end).then(|| Head::Curried(name.clone(), unwritten(a), x))
        }
        (Tok::LParen, Tok::Var(name)) => {
            let (Some(a), Some(Tok::RParen), Some(Tok::LParen), Some(x)) = (var(2), s.tok(3), s.tok(4), var(5)) else { return None };
            (end == 7).then(|| Head::Curried(name.clone(), a, x))
        }
        _ => None,
    }
}

/// 終わりが … の並び `(0,a_1,a_2,…)` の項の文
pub(super) fn listing(text: &str) -> Option<Vec<String>> {
    let inner = text.trim().strip_prefix('(')?.strip_suffix(')')?;
    let v = split_args(inner)?;
    let (last, items) = v.split_last()?;
    (last.text == "…" && items.len() > 1 && !items.iter().any(|i| i.text.contains('…'))).then(|| items.iter().map(|i| i.text.clone()).collect())
}

/// 文の、掛け算の左にくっついた作用素の名前の累乗 `D^(2)`・`S^(∗)` を、1 つの名前 `{Dǃ2}` に
fn powers(text: &str, names: &BTreeSet<String>) -> String {
    let Some(s) = Scan::new(text) else { return text.into() };
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let (Some(Tok::Var(v)), Some(Tok::Caret), Some(Tok::LParen)) = (s.tok(k), s.tok(k + 1), s.tok(k + 2)) else { continue };
        if !names.contains(v) || s.start(k) < from {
            continue;
        }
        let Some(end) = s.close(k + 2) else { continue };
        let e = s.chars(s.end(k + 2), s.start(end));
        let e = e.trim();
        if e != "∗" && e.parse::<usize>().is_err() {
            continue;
        }
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&format!("{{{v}{TIMES}{}}}", if e == "∗" { "ast" } else { e }));
        from = s.end(end);
    }
    out.push_str(&s.chars(from, s.len()));
    out
}

/// 作用素の値の項 `S @falling(a,n)`（$S(a)_n$）を、`@falling(S(a),n)` に
fn indexed(text: &str, names: &BTreeSet<String>) -> String {
    let mut text = text.to_string();
    for _ in 0..40 {
        let Some(s) = Scan::new(&text) else { return text };
        let own = |v: &String| names.contains(v) || v.contains(TIMES);
        let at = (0..s.len_tokens()).rev().find(|&k| matches!(s.tok(k), Some(Tok::Var(v)) if own(v)) && matches!(s.tok(k + 1), Some(Tok::Op(o)) if o == "falling") && s.tok(k + 2) == Some(&Tok::LParen));
        let Some((k, end)) = at.and_then(|k| Some((k, s.close(k + 2)?))) else { return text };
        let args = s.arguments(k + 2, end);
        let [a, n] = args.as_slice() else { return text };
        let new = format!("{}@falling({}({a}),{n}){}", s.until(k), s.chars(s.start(k), s.end(k)), s.chars(s.end(end), s.len()));
        text = new;
    }
    text
}

/// 番号の一致した 2 つの項から、一般項の式を作る。`lin` なら変わる数は 1 次式、でなければ等比
fn between(a: &Expr, b: &Expr, k: i64, lin: bool, param: Option<&str>) -> Option<Expr> {
    let go = |a: &Expr, b: &Expr| between(a, b, k, lin, param);
    let n = || Expr::Var("n".into());
    let int = |v: f64| Expr::Num(v);
    let bin = |o, a, b| Expr::Bin(o, Box::new(a), Box::new(b));
    let line = |u: f64, v: f64| {
        let d = v - u;
        let c = u - d * k as f64;
        let t = if d == 1.0 { n() } else { bin(BinOp::Mul, int(d), n()) };
        if c == 0.0 { t } else { bin(BinOp::Add, t, int(c)) }
    };
    let sub = |v: &str| param.and_then(|p| v.strip_prefix(p)?.trim_start_matches('_').parse::<i64>().ok());
    Some(match (a, b) {
        (Expr::Num(u), Expr::Num(v)) if u == v => a.clone(),
        (Expr::Num(u), Expr::Num(v)) if lin => line(*u, *v),
        (Expr::Num(u), Expr::Num(v)) => {
            if *u == 0.0 || *v == 0.0 {
                return None;
            }
            let e = bin(BinOp::Add, n(), int(-k as f64));
            // 比は分数のまま
            bin(BinOp::Mul, int(*u), bin(BinOp::Pow, bin(BinOp::Div, int(*v), int(*u)), e))
        }
        (Expr::Neg(x), Expr::Neg(y)) => Expr::Neg(Box::new(go(x, y)?)),
        // 符号が 1 つおき
        (Expr::Neg(x), y) | (y, Expr::Neg(x)) => {
            let first = matches!(a, Expr::Neg(_));
            let t = if first { go(x, y)? } else { go(y, x)? };
            let e = bin(BinOp::Add, n(), int(if first { 1 - k } else { -k } as f64));
            bin(BinOp::Mul, bin(BinOp::Pow, Expr::Neg(Box::new(int(1.0))), e), t)
        }
        (Expr::Var(u), Expr::Var(v)) => match (sub(u), sub(v)) {
            (Some(i), Some(j)) => Expr::Index { name: param?.into(), index: Box::new(line(i as f64, j as f64)) },
            _ if u == v => a.clone(),
            _ => return None,
        },
        (Expr::Const(u), Expr::Const(v)) if u == v => a.clone(),
        (Expr::Bin(o, a1, a2), Expr::Bin(q, b1, b2)) if o == q => bin(*o, go(a1, b1)?, go(a2, b2)?),
        (Expr::Call(f, x), Expr::Call(g, y)) if f == g && x.len() == y.len() => Expr::Call(*f, x.iter().zip(y).map(|(x, y)| go(x, y)).collect::<Option<_>>()?),
        (Expr::Index { name: u, index: i }, Expr::Index { name: v, index: j }) if u == v => Expr::Index { name: u.clone(), index: Box::new(go(i, j)?) },
        _ => return None,
    })
}

/// 数の式の中の、番号のほかに n で変わる数があるか
fn varies(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|e| {
        match e {
            Expr::Index { .. } => return Some(e.clone()),
            Expr::Var(v) if v == "n" => found.set(true),
            _ => {}
        }
        None
    });
    found.get()
}

impl<'a> World<'a> {
    pub fn new(mut lines: Vec<String>, params: &'a Params) -> World<'a> {
        named_delta(&mut lines);
        let mut w = World {
            params, lines, rules: BTreeMap::new(), seqs: BTreeMap::new(), funs: BTreeMap::new(), families: BTreeMap::new(), values: BTreeMap::new(), start: 1, defs: Defs::default(),
            used: RefCell::default(), letters: RefCell::default(), busy: RefCell::default(),
        };
        w.scan();
        w.demote();
        w.used.borrow_mut().clear();
        w.letters.borrow_mut().clear();
        w
    }

    /// 行を 1 つずつの式に（`S(a)_1=0, S(a)_n=a_(n-1),n>=2`）
    fn pieces(line: &str) -> Vec<String> {
        split_args(line).map(|v| v.into_iter().map(|a| a.text).collect()).unwrap_or_default()
    }

    fn scan(&mut self) {
        let lines = self.lines.clone();
        // 番号の始まり: a_0 と書いてあれば 0
        let zero = |l: &String| {
            let t: String = l.chars().filter(|c| *c != ' ').collect();
            (l.contains('…') || l.contains("@falling(") || l.contains("_(n)=")) && (t.contains("_0,") || t.contains("_0)") || t.contains("_(0)") || t.contains("n>=0") || t.contains(",0)="))
        };
        if lines.iter().any(zero) {
            self.start = 0;
        }
        // 数の名前 c=2 は、ほかの行の右辺が使うので先に
        for l in &lines {
            let Some((left, right)) = sides(l) else { continue };
            let name = Scan::new(&left).filter(|s| s.len_tokens() == 1).and_then(|s| if let Some(Tok::Var(v)) = s.tok(0) { Some(v.clone()) } else { None });
            if let Some(name) = name.filter(|n| !self.params.contains_key(n) && !matches!(n.as_str(), "x" | "y" | "z") && listing(&right).is_none()) {
                if let Some(e) = self.expr(&right, &[]) {
                    self.values.entry(name).or_insert(e);
                }
            }
        }
        // s_(k)(x) = …
        for l in &lines {
            let Some((left, right)) = sides(l) else { continue };
            let Some(s) = Scan::new(&left).filter(|s| s.len_tokens() == 8) else { continue };
            if let (Some(Tok::Var(name)), Some(Tok::Sub), Some(Tok::Var(k)), Some(Tok::LParen), Some(Tok::Var(x))) = (s.tok(0), s.tok(1), s.tok(3), s.tok(5), s.tok(6)) {
                if !self.params.contains_key(k) && k != x {
                    if let Some(e) = self.expr(&right, &[]) {
                        self.families.entry(name.clone()).or_insert((k.clone(), x.clone(), e));
                    }
                }
            }
        }
        let mut weak: Vec<(String, String, String, String)> = Vec::new();
        for l in &lines {
            let parts = World::pieces(l);
            for (k, piece) in parts.iter().enumerate() {
                let Some((left, right)) = sides(piece) else { continue };
                let after = parts.get(k + 1).filter(|c| sides(c).is_none() || c.contains(['<', '>', '≤', '≥']));
                match head(&left) {
                    Some(Head::Entry(name, a, at)) => self.entry(l, name, a, at, &right, after.map(String::as_str)),
                    Some(Head::Whole(name, a)) if parts.len() == 1 => {
                        if self.rules.contains_key(&name) || self.params.contains_key(&name) {
                            continue;
                        }
                        if let Some(items) = listing(&right) {
                            if let Some((heads, general)) = self.listed(&items, Some(&a)) {
                                if self.mentions(&general, &a) || heads.values().any(|e| self.mentions(e, &a)) {
                                    let from = self.start + heads.len() as i64;
                                    self.rules.insert(name, Rule { kind: Kind::Seq, param: a, body: Body::Entries { heads, general: Some((from, general)) }, curried: false, weak: false, sums: false, general: false, lines: vec![l.clone()] });
                                }
                            }
                        } else if VARIABLES.contains(&a.as_str()) || a == "y" {
                            // f(x) = … は、ふつうの関数
                            self.plain(l, &left, &right, parts.len());
                        } else if sure(&right, &a) {
                            self.whole(name, a, &right, None, l);
                        } else {
                            weak.push((name, a, right, l.clone()));
                        }
                    }
                    Some(Head::Curried(name, f, x)) if parts.len() == 1 && VARIABLES.contains(&x.as_str()) && f != x => self.whole(name, f, &right, Some(x), l),
                    _ => self.plain(l, &left, &right, parts.len()),
                }
            }
        }
        // ほかの作用素を使うもの・$xp$ のような 1 次の式は、作用素のある一覧でだけ
        for _ in 0..4 {
            for (name, a, right, l) in &weak {
                if self.rules.contains_key(name) || !self.usable(right, a) {
                    continue;
                }
                let kind = self.rules.values().map(|r| r.kind).collect::<Vec<_>>();
                if kind.contains(&Kind::Seq) && !kind.contains(&Kind::Fun) || self.operators(right).iter().any(|k| *k == Kind::Seq) {
                    if let Some(e) = self.expr(right, &[a.clone()]) {
                        let weak = self.operators(right).is_empty();
                        self.rules.insert(name.clone(), Rule { kind: Kind::Seq, param: a.clone(), body: Body::Whole(e, String::new()), curried: false, weak, sums: false, general: false, lines: vec![l.clone()] });
                    }
                } else if kind.contains(&Kind::Fun) {
                    let weak = self.operators(right).is_empty() && !crate::generic::uses(right, "x") && !crate::generic::uses(right, "t");
                    self.whole(name.clone(), a.clone(), right, None, l);
                    if let Some(r) = self.rules.get_mut(name) {
                        r.weak = weak;
                    }
                }
            }
        }
    }

    /// 一覧が決めている名前か
    pub fn knows(&self, name: &str) -> bool {
        self.rules.contains_key(name) || self.seqs.contains_key(name) || self.funs.contains_key(name) || self.values.contains_key(name) || self.params.contains_key(name)
    }

    /// 作用素とだけ読める名前を使う行か
    pub fn decided(&self, text: &str) -> bool {
        Scan::new(text).is_some_and(|s| s.names().iter().any(|n| self.rules.get(n).is_some_and(|r| !r.weak)))
    }

    /// 漸化式・初めの項の行だけで決めた数列か（一般項の式が無い）
    pub fn recursive(&self, name: &str) -> bool {
        self.lines.iter().any(|l| {
            let Some(s) = split_outside(l, '=').filter(|v| v.len() == 2).and_then(|v| Scan::new(&v[0].text)) else { return false };
            matches!(s.tok(0), Some(Tok::Var(v)) if v == name) && s.tok(1) == Some(&Tok::Sub) && s.close(2) == Some(s.len_tokens() - 1)
        })
    }

    /// `f(x)=…` で決めた関数か
    pub fn is_function(&self, name: &str) -> bool {
        self.funs.contains_key(name)
    }

    /// 値が数 1 つの $E(f)=\int_0^1f(x)\,dx$・計算できないものは、今までの読み（関数を受け取る一般の定義・汎関数の微分）のまま。
    /// ほかの作用素と一緒に使う行でだけ、作用素として見る
    fn demote(&mut self) {
        let names: Vec<String> = self.rules.iter().filter(|(_, r)| r.kind == Kind::Fun && !r.curried && !r.weak).map(|(n, _)| n.clone()).collect();
        for n in names {
            let moves = match self.shape(&Oper::Named(n.clone()), Kind::Fun) {
                Ok(Val::Fun(f)) => f.parts.keys().any(|k| !k.a.is_zero() || k.more.iter().any(|m| !m.a.is_zero())),
                _ => false,
            };
            if let Some(r) = self.rules.get_mut(&n).filter(|_| !moves) {
                r.weak = true;
            }
        }
    }

    /// 文の中の作用素の種類
    pub fn operators(&self, text: &str) -> Vec<Kind> {
        let Some(s) = Scan::new(text) else { return Vec::new() };
        // 前から順に
        (0..s.len_tokens()).filter_map(|k| if let Some(Tok::Var(v)) = s.tok(k) { self.rules.get(v) } else { None }).map(|r| r.kind).collect()
    }

    /// 引数 a を 1 回だけ掛ける式（`xp`・`2p`・`a/2`）か、作用素に渡す式
    fn usable(&self, right: &str, a: &str) -> bool {
        let Some(s) = Scan::new(right) else { return false };
        let has = s.uses(a).next().is_some();
        let plain = (0..s.len_tokens()).all(|k| !matches!(s.tok(k), Some(Tok::Func(_) | Tok::Op(_) | Tok::Rel(_) | Tok::Sym(_) | Tok::LMat | Tok::Ellipsis | Tok::Sub)));
        has && (plain && s.uses(a).count() == 1 || !self.operators(right).is_empty())
    }

    fn mentions(&self, e: &Expr, a: &str) -> bool {
        let found = std::cell::Cell::new(false);
        e.rewrite(&|e| {
            let hit = match e {
                Expr::Index { name, .. } => name == a,
                Expr::Var(v) => v == a || v.strip_prefix(a).is_some_and(|d| !d.is_empty() && d.trim_start_matches('_').bytes().all(|b| b.is_ascii_digit())),
                _ => false,
            };
            if hit {
                found.set(true);
            }
            None
        });
        found.get()
    }

    fn whole(&mut self, name: String, f: String, right: &str, x: Option<String>, line: &str) {
        if self.rules.contains_key(&name) || self.params.contains_key(&name) || f == name {
            return;
        }
        let curried = x.is_some();
        let var = x.unwrap_or_else(|| {
            let own = Scan::new(right).map(|s| s.names()).unwrap_or_default();
            VARIABLES.iter().find(|v| own.iter().any(|n| n == *v) && !right.contains(&format!("@int({v}"))).map_or("x", |v| v).to_string()
        });
        let general = called_plainly(right, &f);
        if let Some(e) = self.expr(right, &[f.clone()]) {
            self.rules.insert(name, Rule { kind: Kind::Fun, param: f, body: Body::Whole(e, var), curried, weak: false, sums: right.contains("@dot(") || right.contains("@sum("), general, lines: vec![line.into()] });
        }
    }

    fn entry(&mut self, line: &str, name: String, a: String, at: Result<i64, (String, i64)>, right: &str, after: Option<&str>) {
        let own = self.rules.get(&name).map(|r| r.param.clone());
        if self.params.contains_key(&name) || own.is_some_and(|p| p != a) || matches!(&at, Err((n, _)) if self.params.contains_key(n)) {
            return;
        }
        let Some(mut e) = self.expr(right, &[]) else { return };
        let mut from = None;
        if let Err((n, shift)) = &at {
            // 番号の文字を n に、T(a)_{n+1} = … なら 1 つ戻して
            let to = Expr::Bin(BinOp::Add, Box::new(Expr::Var("n".into())), Box::new(Expr::Num(-shift as f64)));
            e = e.substitute(&|v| (v == n).then(|| to.clone()));
            from = Some(self.start + shift);
            if let Some(c) = after {
                let c: String = c.chars().filter(|c| *c != ' ').collect();
                let least = c.strip_prefix(&format!("{n}>=")).and_then(|k| k.parse::<i64>().ok()).or_else(|| c.strip_prefix(&format!("{n}>")).and_then(|k| k.parse::<i64>().ok()).map(|k| k + 1));
                match least {
                    Some(k) => from = Some(k + shift),
                    None => return,
                }
            }
        }
        let known = self.rules.contains_key(&name);
        // 一般項の行の後の S(a)_3 = … は、一般項で決まらない番号（a_0 が要る所）だけが決まり。ほかは主張
        if let (Ok(k), Some(Rule { body: Body::Entries { general: Some((from, g)), .. }, .. })) = (&at, self.rules.get(&name)) {
            let env = BTreeMap::from([(a.clone(), Seq::generic(&a, self.start))]);
            if *k >= *from && self.item(g, &env, Ok(*k), &std::cell::Cell::new(*k)).is_ok() {
                return;
            }
        }
        // 1 つの項だけでは作用素の行と言えないので、一般項の行があるときに数える
        if !known && at.is_ok() && !self.lines.iter().any(|l| World::pieces(l).iter().any(|p| sides(p).and_then(|(l, _)| head(&l)).is_some_and(|h| matches!(h, Head::Entry(n, b, Err(_)) if n == name && b == a)))) {
            return;
        }
        if !known && at.is_err() && !self.mentions(&e, &a) && !right.contains("@falling(") {
            return;
        }
        let rule = self.rules.entry(name).or_insert_with(|| Rule { kind: Kind::Seq, param: a, body: Body::Entries { heads: BTreeMap::new(), general: None }, curried: false, weak: false, sums: false, general: false, lines: Vec::new() });
        let Body::Entries { heads, general } = &mut rule.body else { return };
        match at {
            Ok(k) if !heads.contains_key(&k) => {
                heads.insert(k, e);
            }
            Err(_) if general.is_none() => *general = Some((from.unwrap_or(1), e)),
            // 2 つ目の行は、決めた後の主張
            _ => return,
        }
        if !rule.lines.iter().any(|l| l == line) {
            rule.lines.push(line.into());
        }
    }

    /// 作用素でない定義の行
    fn plain(&mut self, line: &str, left: &str, right: &str, parts: usize) {
        let Some(s) = Scan::new(left) else { return };
        let Some(Tok::Var(name)) = s.tok(0) else { return };
        let name = name.clone();
        if self.params.contains_key(&name) {
            return;
        }
        // a_(n) = …
        if let (Some(Tok::Sub), Some(Tok::LParen), Some(Tok::Var(n)), Some(Tok::RParen), 5) = (s.tok(1), s.tok(2), s.tok(3), s.tok(4), s.len_tokens()) {
            if self.seqs.contains_key(&name) || self.params.contains_key(n) || parts > 1 {
                return;
            }
            let Some(e) = self.expr(right, &[]) else { return };
            let e = e.substitute(&|v| (v == n).then(|| Expr::Var("n".into())));
            let made = if self.mentions(&e, &name) { Err(format!("{name} は漸化式で決めた数列です（一般項の行 {name}_n = … があれば計算できます）")) } else { self.formula(&BTreeMap::new(), Some(&(self.start, e)), &BTreeMap::new()).map_err(said) };
            self.seqs.insert(name, (made, line.into()));
            return;
        }
        if s.len_tokens() == 1 && parts == 1 {
            if let Some(items) = listing(right) {
                if self.seqs.contains_key(&name) {
                    return;
                }
                let made = match self.listed(&items, None) {
                    Some((heads, e)) => self.formula(&heads, Some(&(self.start + heads.len() as i64, e)), &BTreeMap::new()).map(Seq::neat).map_err(said),
                    None => Err(format!("{name} の … の規則が読み取れません（同じ規則の項を 3 つ以上か、一般項の行 {name}_n = … を書いてください）")),
                };
                self.seqs.insert(name, (made, line.into()));
            }
            return;
        }
        // f(x) = …
        if let (Some(Tok::LParen), Some(Tok::Var(x)), Some(Tok::RParen), 4) = (s.tok(1), s.tok(2), s.tok(3), s.len_tokens()) {
            let x = x.clone();
            if let Some(e) = self.expr(right, &[]) {
                self.funs.entry(name).or_insert((x, e));
            }
        }
    }

    /// 書いた項の並びの、初めの項と一般項
    fn listed(&self, items: &[String], param: Option<&str>) -> Option<(BTreeMap<i64, Expr>, Expr)> {
        let es: Vec<Expr> = items.iter().map(|t| self.expr(t, &[])).collect::<Option<_>>()?;
        let last = es.len() - 1;
        let k = self.start + last as i64 - 1;
        let env: BTreeMap<String, Seq> = param.map(|p| (p.to_string(), Seq::generic(p, self.start))).into_iter().collect_tree();
        for lin in [true, false] {
            let Some(g) = between(&es[last - 1], &es[last], k, lin, param) else { continue };
            // 後ろから、合う項を数える
            let matches = |i: usize| -> bool {
                let k = self.start + i as i64;
                let one = |e: &Expr| self.item(e, &env, Ok(k), &std::cell::Cell::new(k)).ok().map(|t| crate::exact::commands::expand(&t));
                one(&es[i]).is_some_and(|a| one(&g).is_some_and(|b| a == b))
            };
            if !matches(last) || !matches(last - 1) {
                continue;
            }
            let from = (0..=last).rev().take_while(|i| matches(*i)).last()?;
            let seen = last - from + 1;
            // 番号のほかの数が変わる規則は、3 つ以上そろったときだけ。(1, 0, 0, …) の 0 の並びは 2 つでよい（(0, 1, 1, …) は決まらない）
            let zeros = matches!(g, Expr::Num(v) if v == 0.0);
            if seen < 3 && (varies(&g) || param.is_none() && !zeros) {
                continue;
            }
            let heads = es[..from].iter().enumerate().map(|(i, e)| (self.start + i as i64, e.clone())).collect_tree();
            return Some((heads, g));
        }
        None
    }

    /// 文を式に（作用素・関数の名前は、呼び出しに読む）
    pub fn expr(&self, text: &str, more: &[String]) -> Option<Expr> {
        let chains = self.chain(text, more)?;
        let [c] = chains.0.as_slice() else { return None };
        chains.1.is_empty().then(|| c.clone())
    }

    /// 等式の並び
    pub fn chain(&self, text: &str, more: &[String]) -> Option<(Vec<Expr>, Vec<Rel>)> {
        let ops: BTreeSet<String> = self.rules.keys().cloned().collect();
        let text = self.placed(&indexed(&powers(text, &ops), &ops));
        let mut names: Vec<String> = ops.iter().cloned().chain(self.funs.keys().cloned()).chain(self.families.keys().map(|n| format!("{n}{TIMES}at"))).chain(["at".to_string()]).chain(more.iter().cloned()).collect();
        if let Some(s) = Scan::new(&text) {
            names.extend(s.names().into_iter().filter(|n| n.contains(TIMES)));
        }
        let mut v = crate::parser::parse_system_with(&text, &names).ok()?;
        let c = v.pop().filter(|_| v.is_empty())?;
        // 作用素の名前を左に書いた行 S = T は、決まりでなく主張
        let values: BTreeMap<String, Expr> = self.values.iter().filter(|(n, _)| !self.rules.contains_key(*n)).map(|(n, e)| (n.clone(), e.clone())).collect_tree();
        fn put(e: &Expr, values: &BTreeMap<String, Expr>, used: &RefCell<BTreeSet<String>>, depth: usize) -> Expr {
            e.substitute(&|v| {
                let to = values.get(v).filter(|_| depth < 8)?;
                used.borrow_mut().insert(v.into());
                Some(put(to, values, used, depth + 1))
            })
        }
        Some((c.exprs.iter().map(|e| put(e, &values, &self.used, 0)).collect(), c.rels))
    }

    /// 点での値 `D(f)(x)` を `{at}(D(f),x)` に、番号の付いた関数 `s_(k)`・`s_(k)(x)` を `{sǃat}(k)`・`{at}({sǃat}(k),x)` に
    fn placed(&self, text: &str) -> String {
        let mut text = text.to_string();
        for _ in 0..60 {
            let Some(s) = Scan::new(&text) else { return text };
            let family = (0..s.len_tokens()).find_map(|k| match s.tok(k) {
                Some(Tok::Var(v)) if self.families.contains_key(v) && s.tok(k + 1) == Some(&Tok::Sub) => Some((k, s.close(k + 2)?, format!("{{{v}{TIMES}at}}"))),
                _ => None,
            });
            if let Some((k, end, name)) = family {
                text = format!("{}{name}({}){}", s.until(k), s.chars(s.end(k + 2), s.start(end)), s.chars(s.end(end), s.len()));
                continue;
            }
            // {sǃat}(k)(x)・P(f)(x)
            let call = (0..s.len_tokens()).find_map(|k| match s.tok(k) {
                Some(Tok::Var(v)) if (v.contains(TIMES) || self.rules.contains_key(v)) && s.tok(k + 1) == Some(&Tok::LParen) => {
                    let end = s.close(k + 1)?;
                    (s.tok(end + 1) == Some(&Tok::LParen)).then(|| Some((k, end, s.close(end + 1)?)))?
                }
                _ => None,
            });
            let Some((k, mid, end)) = call else { return text };
            text = format!("{}{{at}}({},{}){}", s.until(k), s.chars(s.start(k), s.end(mid)), s.chars(s.end(mid + 1), s.start(end)), s.chars(s.end(end), s.len()));
        }
        text
    }

    /// 決まった数・スライダーだけの式を、厳密な式に。`table` は、文字に入れる値
    fn term(&self, e: &Expr, table: &[(String, Term)]) -> R<Term> {
        let mut vars = Vec::new();
        e.collect_vars(&mut vars);
        self.used.borrow_mut().extend(vars.into_iter().filter(|v| self.params.contains_key(v)));
        let (r, _) = crate::exact::with_work_limit(crate::exact::DEFAULT_WORK, || {
            let mut c = Converter::new(&self.defs, self.params);
            c.assume.set("n", crate::exact::assume::Props::NATURAL);
            c.term_with(table.to_vec(), e)
        });
        r.map_err(|s| Halt::Text(text_of(s)))
    }

    /// 番号ごとの式から、数列を作る。`env` は、引数の数列
    fn formula(&self, heads: &BTreeMap<i64, Expr>, general: Option<&(i64, Expr)>, env: &BTreeMap<String, Seq>) -> R<Seq> {
        let Some((from, e)) = general else { return halt("n 番目の項の行がありません") };
        // 番号の無い項（a_0）が要るときは、初めの項の行を頼む
        let first = |h: Halt, k: i64| match h {
            Halt::Text(s) if s.contains("番目の項はありません") => Halt::Text(format!("{k} 番目の項を決めるのに、{s}。{k} 番目の項の行（S(a)_{k} = 0 など）を足してください")),
            h => h,
        };
        let need = std::cell::Cell::new(*from);
        let tail = crate::exact::commands::expand(&self.item(e, env, Err(()), &need)?);
        let from = need.get().max(heads.keys().last().map_or(self.start, |k| k + 1)).max(self.start);
        let mut head = Vec::new();
        for k in self.start..from {
            let one = std::cell::Cell::new(k);
            let t = match heads.get(&k) {
                Some(h) => self.item(h, env, Ok(k), &one)?,
                None if k < general.map_or(k, |g| g.0) => return halt(format!("{k} 番目の項が決まっていません")),
                None => self.item(e, env, Ok(k), &one).map_err(|h| first(h, k))?,
            };
            head.push(crate::exact::commands::expand(&t));
        }
        let s = Seq { start: self.start, head, tail }.trimmed();
        if let Some(k) = s.broken() {
            return halt(format!("{k} 番目の項が決まりません（0 で割っています）"));
        }
        Ok(s)
    }

    /// 番号の式 $n+j$（`Ok` は決まった番号）
    fn place(&self, e: &Expr, at: Result<i64, ()>) -> R<Result<i64, i64>> {
        let n = at.map_or(Term::Sym("n".into()), Term::int);
        let t = self.term(e, &[("n".into(), n)])?;
        if let Some(k) = integer(&t) {
            return Ok(Ok(k));
        }
        integer(&sub(t, Term::Sym("n".into()))).map(Err).ok_or(Halt::Text("番号は n+1 のように、n に整数を足した形だけ読めます".into()))
    }

    /// n 番目（`at` が Ok なら決まった番号、Err なら大きい n）の項の式。`need` は、その式が使える初めの番号
    fn item(&self, e: &Expr, env: &BTreeMap<String, Seq>, at: Result<i64, ()>, need: &std::cell::Cell<i64>) -> R<Term> {
        let table: RefCell<Vec<(String, Term)>> = RefCell::new(vec![("n".into(), at.map_or(Term::Sym("n".into()), Term::int))]);
        let fault: RefCell<Option<Halt>> = RefCell::new(None);
        let keep = |r: R<Term>| -> Option<Expr> {
            match r {
                Ok(t) => {
                    let name = format!("#{}", table.borrow().len());
                    table.borrow_mut().push((name.clone(), t));
                    Some(Expr::Var(name))
                }
                Err(h) => {
                    fault.borrow_mut().get_or_insert(h);
                    Some(Expr::Num(0.0))
                }
            }
        };
        let pick = |s: &Seq, index: &Expr| -> R<Term> {
            match self.place(index, at)? {
                Ok(k) => s.at(k).map_err(Halt::Text),
                Err(j) => {
                    need.set(need.get().max(s.from() - j));
                    s.ahead(j).map_err(Halt::Text)
                }
            }
        };
        let seq = |name: &str| -> Option<R<Seq>> { env.get(name).cloned().map(Ok).or_else(|| self.sequence(name).map(|r| r.map_err(Halt::Text))) };
        let new = e.rewrite(&|e| match e {
            Expr::Index { name, index } => Some(seq(name)).flatten().map_or_else(|| keep(halt(format!("{} が決まっていません", crate::expand::screen_name(name)))), |s| keep(s.and_then(|s| pick(&s, index)))),
            Expr::Var(v) if !self.params.contains_key(v) => {
                let base = v.trim_end_matches(|c: char| c.is_ascii_digit());
                let digits = &v[base.len()..];
                let s = seq(base.trim_end_matches('_')).filter(|_| !digits.is_empty())?;
                keep(s.and_then(|s| pick(&s, &Expr::Num(digits.parse().unwrap_or(0.0)))))
            }
            Expr::Op { op, args } if op == "falling" && args.len() == 2 => match self.value(&args[0], &Scope { env, ..Scope::new(Kind::Seq) }) {
                Ok(Val::Seq(s)) => keep(pick(&s, &args[1])),
                Ok(_) => None,
                Err(h) => keep(Err(h)),
            },
            Expr::Op { op, args } if op == "cases" => keep(self.branch(args, env, at, need)),
            _ => None,
        });
        if let Some(h) = fault.into_inner() {
            return Err(h);
        }
        self.term(&new, &table.into_inner())
    }

    /// 番号の条件での場合分け
    fn branch(&self, cases: &[Expr], env: &BTreeMap<String, Seq>, at: Result<i64, ()>, need: &std::cell::Cell<i64>) -> R<Term> {
        for c in cases {
            let Expr::Op { op, args } = c else { return self.item(c, env, at, need) };
            if op != "case" {
                return self.item(c, env, at, need);
            }
            let Some((value, conds)) = args.split_first() else { break };
            let mut all = true;
            for c in conds {
                let Expr::Op { op, args } = c else { return halt("番号の条件は n = 1・n ≥ 2 の形だけ読めます") };
                let (Some(rel), [l, r]) = (op.strip_prefix("rel:"), args.as_slice()) else { return halt("番号の条件は n = 1・n ≥ 2 の形だけ読めます") };
                let (l, r) = (self.place(l, at)?, self.place(r, at)?);
                // 大きい n では、n + j > 決まった番号
                let order = match (l, r) {
                    (Ok(a), Ok(b)) | (Err(a), Err(b)) => a.cmp(&b),
                    (Err(j), Ok(k)) => {
                        need.set(need.get().max(k - j + 1));
                        std::cmp::Ordering::Greater
                    }
                    (Ok(k), Err(j)) => {
                        need.set(need.get().max(k - j + 1));
                        std::cmp::Ordering::Less
                    }
                };
                all &= match rel {
                    "=" => order.is_eq(),
                    "≠" => order.is_ne(),
                    "<" => order.is_lt(),
                    ">" => order.is_gt(),
                    "≤" | "<=" => order.is_le(),
                    "≥" | ">=" => order.is_ge(),
                    _ => return halt("番号の条件は n = 1・n ≥ 2 の形だけ読めます"),
                };
            }
            if all {
                return self.item(value, env, at, need);
            }
        }
        halt("場合分けに入らない番号があります")
    }

    /// 名前で決めた数列
    pub fn sequence(&self, name: &str) -> Option<Result<Seq, String>> {
        let s = self.seqs.get(name)?;
        self.used.borrow_mut().insert(name.into());
        Some(s.0.clone())
    }

    /// $n$ を含む項の式 `S(T(a))_n`・`a_{n+1}` を、数列に
    pub fn row_sequence(&self, e: &Expr) -> R<Seq> {
        let names = RefCell::new(BTreeSet::new());
        e.rewrite(&|e| {
            if let Expr::Index { name, .. } = e {
                names.borrow_mut().insert(name.clone());
            }
            None
        });
        let env: BTreeMap<String, Seq> = names.into_inner().into_iter().filter(|n| !self.seqs.contains_key(n)).map(|n| (n.clone(), self.free(&n))).collect_tree();
        self.formula(&BTreeMap::new(), Some(&(self.start, e.clone())), &env)
    }

    fn free(&self, name: &str) -> Seq {
        self.letters.borrow_mut().insert(name.into());
        Seq::generic(name, self.start)
    }

    /// 作用素を掛ける
    pub fn apply(&self, op: &Oper, v: &Val) -> R<Val> {
        match op {
            Oper::Same => Ok(v.clone()),
            Oper::Named(n) => self.call(n, v),
            Oper::Times(c) => times(c, v),
            Oper::Sum(items) => {
                let mut out: Option<Val> = None;
                for (o, minus) in items {
                    let mut t = self.apply(o, v)?;
                    if *minus {
                        t = times(&Val::Num(Term::int(-1)), &t)?;
                    }
                    out = Some(match out {
                        None => t,
                        Some(s) => plus(&s, &t)?,
                    });
                }
                out.ok_or(Halt::Text("空の和です".into()))
            }
            Oper::Chain(items) => items.iter().rev().try_fold(v.clone(), |v, o| self.apply(o, &v)),
            Oper::Star(o) => {
                let Val::Seq(s) = v else { return halt("関数の作用素の随伴 T* は、T* を決める行（T*(f)(x) = …）を書いてください") };
                let Val::Seq(m) = self.apply(o, &Val::Seq(Seq::generic("a", self.start)))? else { return halt("随伴を計算できません") };
                let t = m.banded("a").and_then(|b| b.transpose()).ok_or(Halt::Text("この作用素の随伴は、式で計算できません".into()))?;
                Ok(Val::Seq(t.put("b", s)?))
            }
        }
    }

    /// 行の変数。行の中の x・t と、使う作用素が決めた変数が、1 つにそろうときだけ
    pub fn variable(&self, line: &str) -> R<String> {
        let names = Scan::new(line).map(|s| s.names()).unwrap_or_default();
        let mut found: Vec<String> = Vec::new();
        let mut add = |v: &str| {
            if !found.iter().any(|f| f == v) {
                found.push(v.into());
            }
        };
        names.iter().filter(|n| VARIABLES.contains(&n.as_str()) && !self.knows(n) && !self.families.contains_key(*n)).for_each(|n| add(n));
        for n in &names {
            if let Some(Body::Whole(e, v)) = self.rules.get(n.split(TIMES).next().unwrap_or(n)).map(|r| &r.body) {
                let bare = e.uses_var(v) || self.rules.get(n).is_some_and(|r| r.curried);
                if !v.is_empty() && bare {
                    add(v);
                }
            }
        }
        match found.as_slice() {
            [] => Ok("x".into()),
            [v] => Ok(v.clone()),
            [v, w, ..] => halt(format!("変数 {v} と {w} が混ざっています（作用素を決めた行と、同じ変数で書いてください）")),
        }
    }

    fn call(&self, name: &str, v: &Val) -> R<Val> {
        if !self.rules.contains_key(name) {
            if let Some((base, k)) = name.split_once(TIMES) {
                let one = Oper::Named(base.into());
                if k == "ast" {
                    return self.apply(&Oper::Star(Box::new(one)), v);
                }
                let k: usize = k.parse().unwrap_or(REPEAT + 1);
                if k > REPEAT {
                    return halt(format!("{REPEAT} 回より多くは重ねられません"));
                }
                return (0..k).try_fold(v.clone(), |v, _| self.apply(&one, &v));
            }
        }
        let Some(rule) = self.rules.get(name) else { return halt(format!("作用素 {name} が決まっていません")) };
        self.used.borrow_mut().insert(name.into());
        if self.busy.borrow().iter().filter(|n| *n == name).count() > 2 || self.busy.borrow().len() > 40 {
            return halt(format!("{} が自分自身を使っています", crate::expand::screen_name(name)));
        }
        self.busy.borrow_mut().push(name.into());
        let out = self.run(rule, v);
        self.busy.borrow_mut().pop();
        out
    }

    fn run(&self, rule: &Rule, v: &Val) -> R<Val> {
        match (&rule.body, v, rule.kind) {
            (Body::Entries { heads, general }, Val::Seq(s), _) => {
                let env = BTreeMap::from([(rule.param.clone(), s.clone())]);
                Ok(Val::Seq(self.formula(heads, general.as_ref(), &env)?))
            }
            (Body::Whole(e, _), Val::Seq(s), Kind::Seq) => {
                let env = BTreeMap::from([(rule.param.clone(), s.clone())]);
                self.value(e, &Scope { env: &env, ..Scope::new(Kind::Seq) })
            }
            // 数を渡せば、ふつうの 1 変数の関数
            (Body::Whole(e, _), Val::Num(t), Kind::Seq) => Ok(Val::Num(self.term(e, &[(rule.param.clone(), t.clone())])?)),
            (Body::Whole(e, var), Val::Fun(_) | Val::Num(_), Kind::Fun) => {
                let f = match v {
                    Val::Fun(f) => f.clone(),
                    Val::Num(t) => Fun::of(t.clone()),
                    _ => return halt("読めません"),
                };
                let given = BTreeMap::from([(rule.param.clone(), f)]);
                self.value(e, &Scope { var: Some(var), given: &given, ..Scope::new(Kind::Fun) }).map(|v| match v {
                    Val::Num(t) => Val::Fun(Fun::of(t)),
                    v => v,
                })
            }
            (_, _, Kind::Seq) => halt("数列の作用素に、数列でないものを渡しています"),
            _ => halt("関数の作用素に、関数でないものを渡しています"),
        }
    }

    /// 式の値（型を付けて）
    pub fn value(&self, e: &Expr, scope: &Scope) -> R<Val> {
        let again = |e: &Expr| self.value(e, scope);
        let number = |e: &Expr| -> R<Term> { self.term(e, &[]) };
        match e {
            Expr::Num(_) | Expr::Const(_) => Ok(Val::Num(number(e)?)),
            Expr::Var(v) => self.letter(v, scope),
            Expr::Neg(a) => times(&Val::Num(Term::int(-1)), &again(a)?),
            Expr::Bin(BinOp::Add, a, b) => plus(&again(a)?, &again(b)?),
            Expr::Bin(BinOp::Sub, a, b) => plus(&again(a)?, &times(&Val::Num(Term::int(-1)), &again(b)?)?),
            Expr::Bin(BinOp::Mul, a, b) => self.product(&again(a)?, &again(b)?),
            Expr::Bin(BinOp::Div, a, b) => match (again(a)?, again(b)?) {
                (a, Val::Num(c)) if !c.is_zero() => times(&Val::Num(pow(c, Term::int(-1))), &a),
                (Val::Num(_) | Val::Fun(_), Val::Fun(_)) => self.pointwise(e, scope),
                _ => halt("この割り算は読めません"),
            },
            // (S+T)^*
            Expr::Bin(BinOp::Pow, a, b) if matches!(&**b, Expr::Var(v) if v == "∗") => match again(a)? {
                Val::Op(o) => Ok(Val::Op(Oper::Star(Box::new(o)))),
                _ => halt("* は、作用素に付けてください"),
            },
            Expr::Bin(BinOp::Pow, a, b) => match (again(a)?, again(b)?) {
                (Val::Num(a), Val::Num(b)) => Ok(Val::Num(pow(a, b))),
                (Val::Op(o), Val::Num(k)) => match integer(&k) {
                    Some(k) if (0..=REPEAT as i64).contains(&k) => Ok(Val::Op(Oper::Chain((0..k).map(|_| o.clone()).collect()))),
                    _ => halt("作用素の累乗は、0 以上の整数だけ読めます"),
                },
                // 決まっていない関数の、小さい整数の累乗 p²
                (Val::Fun(f), Val::Num(k)) if !f.parts.is_empty() => match integer(&k) {
                    Some(k) if (0..=6).contains(&k) => (0..k).try_fold(Fun::of(Term::one()), |s, _| s.times(&f)).map(Val::Fun),
                    _ => Err(Halt::Curved),
                },
                (Val::Fun(_) | Val::Num(_), Val::Num(_) | Val::Fun(_)) => self.pointwise(e, scope),
                _ => halt("この累乗は読めません"),
            },
            Expr::List(v, _) if v.len() == 2 => match (again(&v[0])?, again(&v[1])?) {
                (Val::Op(a), Val::Op(b)) => Ok(Val::Op(Oper::Sum(vec![(Oper::Chain(vec![a.clone(), b.clone()]), false), (Oper::Chain(vec![b, a]), true)]))),
                _ => halt("[A, B] の A・B は、作用素にしてください"),
            },
            Expr::Op { op, args } if op == "compose" => {
                let mut out = Vec::new();
                for a in args {
                    match again(a)? {
                        Val::Op(o) => out.push(o),
                        _ => return halt("∘ の両側は、作用素にしてください"),
                    }
                }
                Ok(Val::Op(Oper::Chain(out)))
            }
            Expr::Op { op, args } if op == "falling" && args.len() == 2 => self.pick(&again(&args[0])?, &args[1]),
            Expr::Index { name, index } => self.pick(&self.letter(name, scope)?, index),
            Expr::Apply { name, args, .. } if name == "at" && args.len() == 2 => {
                let (f, u) = (function(&again(&args[0])?)?, function(&again(&args[1])?)?);
                if !u.parts.is_empty() {
                    return halt("決まっていない関数を、関数の中には入れられません");
                }
                Ok(Val::Fun(f.compose(&u.rest)?))
            }
            Expr::Apply { name, args, .. } if args.len() == 1 && name.strip_suffix("at").and_then(|n| n.strip_suffix(TIMES)).is_some_and(|n| self.families.contains_key(n)) => {
                let base = name.trim_end_matches("at").trim_end_matches(TIMES);
                let (k, x, body) = &self.families[base];
                self.used.borrow_mut().insert(base.into());
                let Val::Num(at) = again(&args[0])? else { return halt("番号の式が、数ではありません") };
                let Some(at) = integer(&at) else { return halt(format!("{} の番号は、整数にしてください", crate::expand::screen_name(base))) };
                let body = body.substitute(&|v| (v == k).then(|| Expr::Num(at as f64)));
                function(&self.value(&body, &Scope { var: Some(x), ..Scope::new(Kind::Fun) })?).map(Val::Fun)
            }
            // 有限の和
            Expr::Binder { op, var, args, body } if op == "sum" && args.len() == 2 && scope.kind == Kind::Fun => {
                let ends = [again(&args[0])?, again(&args[1])?].map(|v| if let Val::Num(t) = v { integer(&t) } else { None });
                let [Some(lo), Some(hi)] = ends else { return halt("和の端は、整数にしてください（終わりの無い和は、まだ計算できません）") };
                if hi - lo > 80 {
                    return halt("計算が大きすぎます（和の項は 80 個まで）");
                }
                let mut out = Val::Num(Term::zero());
                for k in lo..=hi {
                    out = plus(&out, &again(&body.substitute(&|v| (v == var).then(|| Expr::Num(k as f64))))?)?;
                }
                Ok(out)
            }
            // 決まった関数どうしの内積
            Expr::Op { op, args } if op == "dot" && args.len() == 2 && scope.kind == Kind::Fun => {
                let Some(rule) = self.pairing() else { return halt("関数の内積の決まりがありません（⟨f, g⟩ = ∫₀¹ f(x)g(x) dx の行を足してください）") };
                let inner = Scope { var: Some(rule.var()), ..*scope };
                let (f, g) = (function(&self.value(&args[0], &inner)?)?, function(&self.value(&args[1], &inner)?)?);
                Ok(Val::Num(self.product_value(&rule, &f, &g)?))
            }
            Expr::Apply { name, primes, args } if args.len() == 1 => {
                if self.rules.contains_key(name) || name.contains(TIMES) {
                    if *primes > 0 {
                        // D(p)' は無い形なので、値の微分
                        let mut v = self.call(name, &again(&args[0])?)?;
                        for _ in 0..*primes {
                            v = Val::Fun(function(&v)?.slope()?);
                        }
                        return Ok(v);
                    }
                    return self.call(name, &again(&args[0])?);
                }
                let Val::Fun(mut f) = self.letter(name, scope)? else { return halt(format!("{} は関数ではありません", crate::expand::screen_name(name))) };
                for _ in 0..*primes {
                    f = f.slope()?;
                }
                let u = function(&again(&args[0])?)?;
                if !u.parts.is_empty() {
                    return halt("決まっていない関数を、関数の中には入れられません");
                }
                Ok(Val::Fun(f.compose(&u.rest)?))
            }
            Expr::Prime { name, order } => {
                let mut f = function(&self.letter(name, scope)?)?;
                for _ in 0..*order {
                    f = f.slope()?;
                }
                Ok(Val::Fun(f))
            }
            Expr::Binder { op, var, args, body } if op == "diff" && args.is_empty() && scope.is_var(var) => Ok(Val::Fun(function(&again(body)?)?.slope()?)),
            Expr::Binder { op, var, args, body } if op == "int" && args.len() == 2 => self.integral(var, args, body, scope),
            _ => self.pointwise(e, scope),
        }
    }

    fn pick(&self, v: &Val, k: &Expr) -> R<Val> {
        match (v, self.place(k, Err(()))?) {
            (Val::Seq(s), Ok(k)) => Ok(Val::Num(s.at(k)?)),
            _ => halt("n 番目の項の式は、等式の両側に書いてください"),
        }
    }

    fn integral(&self, var: &str, args: &[Expr], body: &Expr, scope: &Scope) -> R<Val> {
        let ends: Vec<Term> = args.iter().map(|a| function(&self.value(a, scope)?).map(|f| f.rest)).collect::<R<_>>()?;
        // 外の変数を含む中身 ∫₀ˣ (x − t) f(t) dt: 外の x の多項式として、値から戻す
        let outer = scope.var.filter(|v| *v != var && body.uses_var(v));
        let one = |at: Option<i64>| -> R<Fun> {
            let body = match (at, outer) {
                (Some(k), Some(v)) => body.substitute(&|n| (n == v).then(|| Expr::Num(k as f64))),
                _ => body.clone(),
            };
            function(&self.value(&body, &Scope { var: Some(var), ..*scope })?)?.integral(&ends[0], &ends[1])
        };
        let Some(v) = outer else { return Ok(Val::Fun(one(None)?)) };
        let Some(d) = degree(body, v).filter(|d| *d <= 12) else { return halt("積分の中の、積分しない変数は、多項式の形だけ読めます") };
        // ラグランジュの補間: Σ_k L_k(x) F_k(x)
        let xs: Vec<_> = (0..=d).map(super::coef::whole).collect();
        let mut out = Fun::of(Term::zero());
        for k in 0..=d as usize {
            let ys: Vec<_> = (0..xs.len()).map(|i| super::coef::whole(i64::from(i == k))).collect();
            let l = crate::exact::poly::interpolate(&xs, &ys);
            out = out.add(&one(Some(k as i64))?.times(&Fun::poly(&l))?)?;
        }
        Ok(Val::Fun(out))
    }

    /// 点ごとの計算（sin(x)・1/x・e^x）。決まっていない関数は入らない
    fn pointwise(&self, e: &Expr, scope: &Scope) -> R<Val> {
        if scope.kind == Kind::Seq {
            // √2 のような、数だけの式
            let mut vars = Vec::new();
            e.collect_vars(&mut vars);
            if vars.iter().all(|v| self.params.contains_key(v)) {
                if let Ok(t) = self.term(e, &[]) {
                    return Ok(Val::Num(t));
                }
            }
            return halt("この書き方は、数列の式では読めません");
        }
        let table: RefCell<Vec<(String, Term)>> = RefCell::new(Vec::new());
        let fault: RefCell<Option<Halt>> = RefCell::new(None);
        let new = e.rewrite(&|n| match n {
            // 読めない呼び出し p(t,t) そのもの（中身へ戻ると、終わらない）
            Expr::Apply { .. } | Expr::Prime { .. } if std::ptr::eq(n, e) => {
                fault.borrow_mut().get_or_insert(Halt::Curved);
                Some(Expr::Num(0.0))
            }
            Expr::Var(_) | Expr::Apply { .. } | Expr::Prime { .. } => {
                let r = self.value(n, scope).and_then(|v| function(&v)).and_then(|f| if f.parts.is_empty() { Ok(f.rest) } else { Err(Halt::Curved) });
                match r {
                    Ok(t) => {
                        let name = format!("#{}", table.borrow().len());
                        table.borrow_mut().push((name.clone(), t));
                        Some(Expr::Var(name))
                    }
                    Err(h) => {
                        fault.borrow_mut().get_or_insert(h);
                        Some(Expr::Num(0.0))
                    }
                }
            }
            _ => None,
        });
        match fault.into_inner() {
            Some(h) => Err(h),
            None => Ok(Val::Fun(Fun::of(self.term(&new, &table.into_inner())?))),
        }
    }

    fn letter(&self, v: &str, scope: &Scope) -> R<Val> {
        if let Some(s) = scope.env.get(v) {
            return Ok(Val::Seq(s.clone()));
        }
        if let Some(f) = scope.given.get(v) {
            return Ok(Val::Fun(f.clone()));
        }
        if scope.is_var(v) {
            return Ok(Val::Fun(Fun::of(fun::x())));
        }
        if self.rules.contains_key(v) || v.contains(TIMES) {
            return Ok(Val::Op(Oper::Named(v.into())));
        }
        if self.params.contains_key(v) {
            return Ok(Val::Num(self.term(&Expr::Var(v.into()), &[])?));
        }
        if let Some(s) = self.sequence(v) {
            return s.map(Val::Seq).map_err(Halt::Text);
        }
        if let Some((x, body)) = self.funs.get(v) {
            self.used.borrow_mut().insert(v.into());
            if self.busy.borrow().len() > 40 {
                return halt("定義が自分自身を使っています");
            }
            self.busy.borrow_mut().push(v.into());
            let out = self.value(body, &Scope { var: Some(x), ..Scope::new(Kind::Fun) }).and_then(|v| function(&v)).map(Val::Fun);
            self.busy.borrow_mut().pop();
            return out;
        }
        if matches!(v, "I" | "id") {
            return Ok(Val::Op(Oper::Same));
        }
        let shown = crate::expand::screen_name(v);
        let base = v.trim_end_matches(|c: char| c.is_ascii_digit());
        if scope.kind == Kind::Seq && base.len() < v.len() {
            let k: i64 = v[base.len()..].parse().unwrap_or(0);
            let base = base.trim_end_matches('_');
            if let Some(s) = scope.env.get(base).cloned().map(Ok).or_else(|| self.sequence(base)) {
                return Ok(Val::Num(s?.at(k)?));
            }
            // e_3 = (0, 0, 1, 0, …)
            if base == "e" && k >= self.start && k < 60 {
                let head = (self.start..=k).map(|i| Term::int(i64::from(i == k))).collect();
                return Ok(Val::Seq(Seq { start: self.start, head, tail: Term::zero() }));
            }
            if self.letters.borrow().contains(base) || base.chars().count() == 1 {
                return Ok(Val::Num(self.free(base).at(k)?));
            }
        }
        let one = v.chars().count() == 1 && v.chars().all(|c| c.is_ascii_lowercase());
        match scope.kind {
            Kind::Seq if one && !matches!(v, "n" | "k" | "i" | "e") => Ok(Val::Seq(self.free(v))),
            Kind::Fun if FUNCTIONS.contains(&v) && scope.open => {
                self.letters.borrow_mut().insert(v.into());
                Ok(Val::Fun(Fun::generic(v)))
            }
            _ => halt(format!("{shown} が決まっていません（{shown} = … の行か、スライダーを足してください）")),
        }
    }

    fn product(&self, a: &Val, b: &Val) -> R<Val> {
        match (a, b) {
            (Val::Op(f), Val::Op(g)) => Ok(Val::Op(Oper::Chain(vec![f.clone(), g.clone()]))),
            (Val::Op(o), Val::Seq(_) | Val::Fun(_)) => self.apply(o, b),
            (Val::Op(o), Val::Num(_)) if self.kind_of(o) == Some(Kind::Fun) => self.apply(o, b),
            (Val::Op(_), Val::Num(_)) => times(b, a),
            _ => times(a, b),
        }
    }

    /// 作用素が、数列のものか関数のものか
    pub fn kind_of(&self, o: &Oper) -> Option<Kind> {
        match o {
            Oper::Named(n) => self.rules.get(n).or_else(|| self.rules.get(n.split_once(TIMES)?.0)).map(|r| r.kind),
            Oper::Same => None,
            Oper::Times(v) => matches!(**v, Val::Fun(_)).then_some(Kind::Fun),
            Oper::Sum(v) => v.iter().find_map(|(o, _)| self.kind_of(o)),
            Oper::Chain(v) => v.iter().find_map(|o| self.kind_of(o)),
            Oper::Star(o) => self.kind_of(o),
        }
    }

    /// 作用素を、決まっていない数列 a・関数 p に掛けたもの
    pub fn shape(&self, o: &Oper, kind: Kind) -> R<Val> {
        match kind {
            Kind::Seq => self.apply(o, &Val::Seq(Seq::generic("a", self.start))),
            Kind::Fun => self.apply(o, &Val::Fun(Fun::generic("p"))),
        }
    }
}

/// 名前の見せ方・変数・引数に入れる値
#[derive(Clone, Copy)]
pub(super) struct Scope<'b> {
    pub kind: Kind,
    /// 関数の変数
    pub var: Option<&'b str>,
    pub env: &'b BTreeMap<String, Seq>,
    pub given: &'b BTreeMap<String, Fun>,
    /// 決まっていない関数の文字を受けるか
    pub open: bool,
}

static NO_SEQ: std::sync::LazyLock<Empty> = std::sync::LazyLock::new(Empty::default);

#[derive(Default)]
struct Empty {
    seqs: BTreeMap<String, Seq>,
    funs: BTreeMap<String, Fun>,
}

impl Scope<'_> {
    pub fn new(kind: Kind) -> Scope<'static> {
        Scope { kind, var: None, env: &NO_SEQ.seqs, given: &NO_SEQ.funs, open: false }
    }

    fn is_var(&self, v: &str) -> bool {
        self.kind == Kind::Fun && self.var == Some(v)
    }
}

pub(super) fn said(h: Halt) -> String {
    match h {
        Halt::Text(s) => s,
        Halt::Curved => "決まっていない関数の積の積分・sin p(x) などは、関数を決めないと計算できません".into(),
    }
}

/// 引数を f(x)・f(t) と、文字 1 つで呼ぶだけの右辺か
fn called_plainly(right: &str, a: &str) -> bool {
    let Some(s) = Scan::new(right) else { return false };
    let plain = |k: usize| s.tok(k + 1) == Some(&Tok::LParen) && matches!(s.tok(k + 2), Some(Tok::Var(_))) && s.tok(k + 3) == Some(&Tok::RParen);
    s.uses(a).all(plain) && !(0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Op(o)) if o == "diff"))
}

/// 引数を関数として使っていると、書き方だけで分かる右辺か（`p'`・`p(x+1)`・`∫ p(t) dt`・`dp/dx`）
fn sure(right: &str, a: &str) -> bool {
    if !FUNCTIONS.contains(&a) {
        return false;
    }
    let Some(s) = Scan::new(right) else { return false };
    let moves = (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Op(o)) if o == "diff" || o == "int"));
    // 命令は微分・積分だけ（極限・集合の入った定義は、今までの読みのまま）
    let only = (0..s.len_tokens()).all(|k| !matches!(s.tok(k), Some(Tok::Op(o)) if o != "diff" && o != "int") && !matches!(s.tok(k), Some(Tok::Sym(_) | Tok::Rel(_) | Tok::LMat | Tok::Ellipsis | Tok::Cross)));
    let called = s.uses(a).any(|k| match s.tok(k + 1) {
        Some(Tok::Prime) => true,
        // p(x+1)・p(0)
        Some(Tok::LParen) if s.close(k + 1) == Some(k + 3) && matches!(s.tok(k + 2), Some(Tok::Num(_))) => matches!(a, "p" | "q" | "f" | "g" | "h"),
        Some(Tok::LParen) => s.close(k + 1).is_some_and(|e| (k + 2..e).any(|j| matches!(s.tok(j), Some(Tok::Var(v)) if VARIABLES.contains(&v.as_str())))),
        _ => false,
    });
    only && s.uses(a).next().is_some() && (called || moves)
}

/// 式の、文字 v についての多項式としての次数の上の限り
fn degree(e: &Expr, v: &str) -> Option<i64> {
    if !e.uses_var(v) {
        return Some(0);
    }
    match e {
        Expr::Var(_) => Some(1),
        Expr::Neg(a) => degree(a, v),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => Some(degree(a, v)?.max(degree(b, v)?)),
        Expr::Bin(BinOp::Mul, a, b) => Some(degree(a, v)? + degree(b, v)?),
        Expr::Bin(BinOp::Div, a, b) if !b.uses_var(v) => degree(a, v),
        Expr::Bin(BinOp::Pow, a, b) => match &**b {
            Expr::Num(k) if *k >= 0.0 && k.fract() == 0.0 => Some(degree(a, v)? * *k as i64),
            _ => None,
        },
        _ => None,
    }
}

pub(super) fn function(v: &Val) -> R<Fun> {
    match v {
        Val::Fun(f) => Ok(f.clone()),
        Val::Num(t) => Ok(Fun::of(t.clone())),
        Val::Op(_) => halt("作用素に、渡す関数がありません"),
        Val::Seq(_) => halt("数列と関数は、一緒に計算できません"),
    }
}

fn times(a: &Val, b: &Val) -> R<Val> {
    Ok(match (a, b) {
        (Val::Num(a), Val::Num(b)) => Val::Num(mul(vec![a.clone(), b.clone()])),
        (Val::Num(c), Val::Seq(s)) | (Val::Seq(s), Val::Num(c)) => Val::Seq(s.map(&|t| mul(vec![c.clone(), t]))),
        (Val::Num(c), Val::Fun(f)) | (Val::Fun(f), Val::Num(c)) => Val::Fun(f.times(&Fun::of(c.clone()))?),
        (Val::Fun(f), Val::Fun(g)) => Val::Fun(f.times(g)?),
        (Val::Num(_) | Val::Fun(_), Val::Op(o)) => Val::Op(Oper::Chain(vec![Oper::Times(Box::new(a.clone())), o.clone()])),
        (Val::Op(o), Val::Num(_)) => Val::Op(Oper::Chain(vec![Oper::Times(Box::new(b.clone())), o.clone()])),
        (Val::Seq(_), Val::Seq(_)) => return halt("数列どうしの積は、項ごとに a_n b_n と書いてください"),
        _ => return halt("この積は読めません（作用素は左から掛けます）"),
    })
}

fn plus(a: &Val, b: &Val) -> R<Val> {
    let op = |v: &Val| match v {
        Val::Op(o) => Some(o.clone()),
        // 作用素 + 数は、数 × 恒等
        Val::Num(t) if !t.is_zero() => Some(Oper::Times(Box::new(Val::Num(t.clone())))),
        _ => None,
    };
    Ok(match (a, b) {
        (Val::Num(a), Val::Num(b)) => Val::Num(add(vec![a.clone(), b.clone()])),
        (Val::Num(z), v) | (v, Val::Num(z)) if z.is_zero() => v.clone(),
        (Val::Seq(a), Val::Seq(b)) => Val::Seq(a.zip(b, &|x, y| add(vec![x, y]))?),
        (Val::Fun(_), Val::Fun(_) | Val::Num(_)) | (Val::Num(_), Val::Fun(_)) => Val::Fun(function(a)?.add(&function(b)?)?),
        (Val::Op(_), _) | (_, Val::Op(_)) => match (op(a), op(b)) {
            (Some(a), Some(b)) => Val::Op(Oper::Sum(vec![(a, false), (b, false)])),
            _ => return halt("作用素と、数列・関数は足せません（作用素に a や p を渡してください）"),
        },
        _ => return halt("数列と数・関数は足せません"),
    })
}
