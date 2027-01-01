//! 前の番号や自分自身を使って決める定義の下の主張を、決まりの式をそのままたどって決める。
//!
//! | 行 | 決め方 |
//! |---|---|
//! | $f(n)=\begin{cases}1&n=0\\nf(n-1)&n>0\end{cases}$ の下の $f(4)=24$・$\sum_{j=0}^3f(j)=10$・$f(n)=n!$ | 場合分けの決まりを、小さい番号から順に計算する。一般項は帰納法 |
//! | $f_0(x)=1,\ f_{n+1}(x)=\int_0^xf_n(t)\,dt$ の下の $f_n(x)=\frac{x^n}{n!}$ | 段を多項式（の比）のまま計算する。一般項は、$x^n$・$n!$ を文字と見て帰納法 |
//! | $f(n)=g(n-1),\ g(n)=f(n-1)+1$・$a_{n+1}=b_n,\ b_{n+1}=a_n$ | 互いに使う決まりを、1 つの組として進める |
//! | $X_{k+1}=AX_k$ の下の $X_k=A^kX_0$・$p_{n+1}=p_n+(1,2)$ の下の $p_3=(4,6)$ | 成分ごと。$A^k$ は、成分の決まらない行列と見る |
//! | 始めの値が無いときの $F_3(x)-F_2(x)=3$・$a_{n+2}=a_n$ | いちばん小さい番号の項を文字と見て、そこから進める |
//! | $a_n=a_{n+1}-1$・$(n+1)P_{n+1}=(2n+1)xP_n-nP_{n-1}$ | いちばん大きい番号の項について解いてから進める |
//!
//! 読むのは、決まりの行を全部読めたときだけ。偽は、同じ番号の 2 つの値が違うと計算で分かったときだけ言う。
//! 決まりの式は開かずに、番号ごとの値を覚えて進むので、右辺に自分が残っていても、仕事は番号の数だけで済む

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};

use super::chance::poly::{within, Frac, Key, Poly};
use super::open_letters::guarded;
use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::exact::num::{as_int, rat_of_literal, Rat};
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{BinOp, Constant, Expr, Formula, Rel, Tok};
use crate::views::set_of_sets::outside;

/// 掛ける項の組の数（時間の守り）
const WORK: u64 = 400_000;
/// 進める番号の数
const FAR: i64 = 4_000;
/// 番号をさかのぼる入れ子の深さ（小さい番号から順に覚えるので、ふつうは前の番号だけを見る）
const DEEP: usize = 64;
/// 係数の桁（ビット）の限り。2 乗する漸化式は、番号ごとに桁が 2 倍になる
const BITS: usize = 60_000;
/// 番号の文字・番号の階乗・虚数単位・(−1)^n の、式の中の名前
const INDEX: &str = "ν";
const FACTORIAL: &str = "ν!";
const IMAGINARY: &str = "ⅈ";
const ALTERNATING: &str = "-1^ν";
/// 番号に i を使う行の、i の代わりの名前
const OWN_I: &str = "ownindexi";

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

fn constant(r: Rat) -> Frac {
    Frac::of(Poly::num(r))
}

fn letter(n: &str) -> Frac {
    Frac::of(Poly::var(n))
}

fn whole(r: &Rat) -> Option<i64> {
    as_int(r)?.try_into().ok()
}

/// 文字の無い式の値
fn plain(f: &Frac) -> Option<Rat> {
    if f.letters().is_empty() { f.eval(&|_| None) } else { None }
}

/// $i^2=-1$・$((-1)^n)^2=1$ で直した多項式
fn folded(p: &Poly) -> Poly {
    if !p.0.keys().any(|k| k.contains_key(IMAGINARY) || k.contains_key(ALTERNATING)) {
        return p.clone();
    }
    let mut out = Poly(BTreeMap::new());
    for (k, c) in &p.0 {
        let (mut k, mut c) = (k.clone(), c.clone());
        if let Some(e) = k.remove(IMAGINARY) {
            if e % 4 > 1 {
                c = -c;
            }
            if e % 2 == 1 {
                k.insert(IMAGINARY.into(), 1);
            }
        }
        if k.remove(ALTERNATING).is_some_and(|e| e % 2 == 1) {
            k.insert(ALTERNATING.into(), 1);
        }
        out = out.add(&Poly(BTreeMap::from([(k, c)])));
    }
    out
}

/// 分母が数なら 1 に。桁が多すぎれば None
fn neat(f: Frac) -> Option<Frac> {
    let (top, bottom) = (folded(&f.0), folded(&f.1));
    (!bottom.is_zero()).then_some(())?;
    let f = if bottom.0.len() == 1 && bottom.0.contains_key(&Key::new()) {
        let d = bottom.0[&Key::new()].clone();
        Frac(top.scale(&(Rat::ONE / d)), Poly::num(Rat::ONE))
    } else {
        shared(top, bottom)
    };
    let bits = |p: &Poly| p.0.values().map(|c| dashu::base::BitTest::bit_len(c.numerator()) + dashu::base::BitTest::bit_len(c.denominator())).sum::<usize>();
    (bits(&f.0) + bits(&f.1) < BITS).then_some(f)
}

/// 分子と分母の、どの項にもある文字を約す
fn shared(top: Poly, bottom: Poly) -> Frac {
    let mut common: Option<Key> = None;
    for k in top.0.keys().chain(bottom.0.keys()) {
        common = Some(match common {
            None => k.clone(),
            Some(c) => c.into_iter().filter_map(|(n, e)| k.get(&n).map(|f| (n, e.min(*f)))).collect(),
        });
    }
    let Some(common) = common.filter(|c| !c.is_empty()) else { return Frac(top, bottom) };
    let less = |p: Poly| Poly(p.0.into_iter().map(|(k, c)| (k.into_iter().filter_map(|(n, e)| { let e = e - common.get(&n).copied().unwrap_or(0); (e > 0).then_some((n, e)) }).collect(), c)).collect());
    Frac(less(top), less(bottom))
}

/// 値: 式 1 つか、成分の並び（行・列・成分）
#[derive(Clone, Debug)]
enum Val {
    One(Frac),
    Many(usize, usize, Vec<Frac>),
}

impl Val {
    fn one(self) -> Option<Frac> {
        if let Val::One(f) = self { Some(f) } else { None }
    }

    fn each(&self, f: &dyn Fn(&Frac) -> Option<Frac>) -> Option<Val> {
        Some(match self {
            Val::One(a) => Val::One(f(a)?),
            Val::Many(r, c, v) => Val::Many(*r, *c, v.iter().map(f).collect::<Option<_>>()?),
        })
    }

    fn items(&self) -> Vec<&Frac> {
        match self {
            Val::One(a) => vec![a],
            Val::Many(_, _, v) => v.iter().collect(),
        }
    }

    fn letters(&self) -> BTreeSet<String> {
        self.items().iter().flat_map(|f| f.letters()).collect()
    }

    fn zip(&self, o: &Val, f: &dyn Fn(&Frac, &Frac) -> Option<Frac>) -> Option<Val> {
        match (self, o) {
            (Val::One(a), Val::One(b)) => Some(Val::One(f(a, b)?)),
            (Val::Many(r, c, a), Val::Many(s, d, b)) if (r, c) == (s, d) => Some(Val::Many(*r, *c, a.iter().zip(b).map(|(a, b)| f(a, b)).collect::<Option<_>>()?)),
            _ => None,
        }
    }

    fn times(&self, o: &Val) -> Option<Val> {
        Some(match (self, o) {
            (Val::One(a), v) | (v, Val::One(a)) => v.each(&|b| neat(a.mul(b)?))?,
            (Val::Many(r, m, a), Val::Many(n, c, b)) => {
                (m == n).then_some(())?;
                let cell = |i: usize, j: usize| (0..*m).try_fold(constant(Rat::ZERO), |s, k| neat(s.add(&a[i * m + k].mul(&b[k * c + j])?)?));
                let all: Vec<Frac> = (0..*r).flat_map(|i| (0..*c).map(move |j| (i, j))).map(|(i, j)| cell(i, j)).collect::<Option<_>>()?;
                if (*r, *c) == (1, 1) { Val::One(all.into_iter().next()?) } else { Val::Many(*r, *c, all) }
            }
        })
    }

    /// 2 つが同じ式か。形が違えば None
    fn same(&self, o: &Val) -> Option<bool> {
        let gap = self.zip(o, &|a, b| neat(a.sub(b)?))?;
        Some(gap.items().iter().all(|f| f.0.is_zero()))
    }

    fn shown(&self) -> String {
        let one = |f: &Frac| plain(f).map_or_else(|| "（文字の式）".to_string(), |r| r.to_string());
        match self {
            Val::One(f) => one(f),
            Val::Many(_, 1, v) | Val::Many(1, _, v) => format!("({})", v.iter().map(one).collect::<Vec<_>>().join(", ")),
            Val::Many(_, c, v) => format!("({})", v.chunks(*c).map(|r| r.iter().map(one).collect::<Vec<_>>().join(", ")).collect::<Vec<_>>().join("; ")),
        }
    }
}

/// 名前 1 つ: 書いた名前・$f(n)$ の形か（$f_n$ でなく）・番号のほかの引数の数
#[derive(Clone, Debug)]
struct Name {
    base: String,
    called: bool,
    args: usize,
}

/// 決まりの行: 左辺の番号は `var`+`shift`
#[derive(Clone, Debug)]
struct Rule {
    var: String,
    shift: i64,
    args: Vec<String>,
    body: Expr,
}

/// 行の左辺 `f(n+1)`・`F_(k)(x)`・`F_0(x)`・`a_(n)`
struct Head {
    base: String,
    called: bool,
    /// 番号の文字（数だけなら None）と、ずれ
    var: Option<String>,
    at: i64,
    args: Vec<String>,
}

/// `n`・`n+1`・`n-1`・`3` の、文字と数
fn step(s: &Scan, from: usize, to: usize) -> Option<(Option<String>, i64)> {
    let number = |k: usize| if let Some(Tok::Num(v)) = s.tok(k) { (v.fract() == 0.0 && v.abs() < 1e9).then_some(*v as i64) } else { None };
    let name = |k: usize| match s.tok(k) {
        Some(Tok::Var(v)) => Some(v.clone()),
        Some(Tok::Const(Constant::I)) => Some(OWN_I.to_string()),
        _ => None,
    };
    match to - from {
        1 => number(from).map(|v| (None, v)).or_else(|| Some((Some(name(from)?), 0))),
        2 if s.tok(from) == Some(&Tok::Minus) => Some((None, -number(from + 1)?)),
        3 => {
            let sign = match s.tok(from + 1)? {
                Tok::Plus => 1,
                Tok::Minus => -1,
                _ => return None,
            };
            Some((Some(name(from)?), sign * number(from + 2)?))
        }
        _ => None,
    }
}

/// 番号の付いた名前の、番号の後ろの字句の位置（`a_(n)`・`a_n`・`a3`）と、番号の文の範囲か数
enum Place {
    Text(usize, usize),
    Digits(String),
}

fn indexed(s: &Scan, k: usize) -> Option<(String, Place, usize)> {
    let Some(Tok::Var(v)) = s.tok(k) else { return None };
    if s.tok(k + 1) == Some(&Tok::Sub) {
        if s.tok(k + 2) == Some(&Tok::LParen) {
            let end = s.close(k + 2)?;
            return Some((v.clone(), Place::Text(k + 3, end), end + 1));
        }
        return Some((v.clone(), Place::Text(k + 2, k + 3), k + 3));
    }
    let (base, digits) = crate::expand::split_subscript(v)?;
    Some((base.to_string(), Place::Digits(digits.to_string()), k + 1))
}

/// 行の左辺と、右辺の始まりの字句
fn head(s: &Scan) -> Option<(Head, usize)> {
    let Some(Tok::Var(v)) = s.tok(0) else { return None };
    let letters = |from: usize, to: usize| -> Option<Vec<String>> {
        (to > from && (to - from) % 2 == 1).then_some(())?;
        (from..to).step_by(2).map(|k| if let Some(Tok::Var(v)) = s.tok(k) { Some(v.clone()) } else { None }).collect::<Option<Vec<_>>>().filter(|_| (from + 1..to).step_by(2).all(|k| s.tok(k) == Some(&Tok::Comma)))
    };
    let equals = |k: usize| s.tok(k) == Some(&Tok::Rel(Rel::Eq));
    if s.tok(1) == Some(&Tok::LParen) && crate::expand::split_subscript(v).is_none() {
        let end = s.close(1)?;
        let (var, at) = step(s, 2, end)?;
        return equals(end + 1).then(|| (Head { base: v.clone(), called: true, var, at, args: Vec::new() }, end + 2));
    }
    let (base, place, mut next) = indexed(s, 0)?;
    let (var, at) = match place {
        Place::Text(a, b) => step(s, a, b)?,
        Place::Digits(d) => (None, d.parse().ok()?),
    };
    let mut args = Vec::new();
    if s.tok(next) == Some(&Tok::LParen) {
        let end = s.close(next)?;
        args = letters(next + 1, end)?;
        next = end + 1;
    }
    equals(next).then(|| (Head { base, called: false, var, at, args }, next + 1))
}

/// 呼び出しを、`{ownrulea}(微分の回数, 番号, 引数…)` の形にそろえた文
fn encoded(text: &str, names: &[Name], index_i: bool) -> Option<String> {
    let s = Scan::new(text)?;
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    let again = |a: usize, b: usize| encoded(&s.chars(s.start(a), s.end(b - 1)), names, index_i);
    while k < s.len_tokens() {
        let start = k;
        if index_i && s.tok(k) == Some(&Tok::Const(Constant::I)) {
            out += &s.chars(from, s.start(k));
            out += &format!("{{{OWN_I}}}");
            from = s.end(k);
            k += 1;
            continue;
        }
        let Some(Tok::Var(v)) = s.tok(k) else {
            k += 1;
            continue;
        };
        let call = if let Some(j) = names.iter().position(|n| n.called && n.base == *v) {
            (s.tok(k + 1) == Some(&Tok::LParen)).then_some(())?;
            let end = s.close(k + 1)?;
            (end > k + 2).then_some(())?;
            let inner = again(k + 2, end)?;
            outside(&inner, |c| c == ',').is_empty().then_some(())?;
            k = end + 1;
            format!("{}(0,{inner})", code(j))
        } else if let Some((j, place, next)) = indexed(&s, k).and_then(|(b, p, e)| Some((names.iter().position(|n| !n.called && n.base == b)?, p, e))) {
            let index = match place {
                Place::Text(a, b) => again(a, b)?,
                Place::Digits(d) => d,
            };
            let mut primes = 0;
            k = next;
            while s.tok(k) == Some(&Tok::Prime) {
                primes += 1;
                k += 1;
            }
            if names[j].args > 0 {
                (s.tok(k) == Some(&Tok::LParen)).then_some(())?;
                let end = s.close(k)?;
                (end > k + 1).then_some(())?;
                let inner = again(k + 1, end)?;
                k = end + 1;
                format!("{}({primes},{index},{inner})", code(j))
            } else {
                (primes == 0).then_some(())?;
                format!("{}(0,{index})", code(j))
            }
        } else {
            // 引数の無い名前だけの使い方 f=…・数列の全体 (a_n) は読まない
            names.iter().all(|n| n.base != *v).then_some(())?;
            k += 1;
            continue;
        };
        out += &s.chars(from, s.start(start));
        // f(x-1)(x+1) の後ろの括弧は積
        out += &call;
        if s.tok(k) == Some(&Tok::LParen) {
            out += "*";
        }
        from = if k > start { s.end(k - 1) } else { from };
    }
    out += &s.chars(from, s.len());
    Some(out)
}

fn code(j: usize) -> String {
    format!("{{ownrule{}}}", char::from(b'a' + j as u8))
}

fn decoded(name: &str) -> Option<usize> {
    let c = name.strip_prefix("ownrule")?.bytes().next()?;
    Some(usize::from(c - b'a'))
}

/// 番号の文字の使い方
#[derive(Clone)]
enum Mode {
    /// 番号 ν+d の項のうち、`low` より小さい番号を使わないと決まらないものを文字に
    Relative(i64),
    /// 一般項を書いた式（名前・番号の文字・引数の名前・式）
    Closed(usize, String, Vec<String>, Box<Expr>),
}

#[derive(Clone, Default)]
struct Env(BTreeMap<String, Val>);

impl Env {
    fn with(&self, n: &str, v: Val) -> Env {
        let mut out = self.clone();
        out.0.insert(n.to_string(), v);
        out
    }
}

struct System<'a> {
    sheet: &'a Sheet<'a>,
    names: Vec<Name>,
    rules: Vec<Option<Rule>>,
    given: BTreeMap<(usize, i64), (Vec<String>, Expr)>,
    /// 自分に戻る定義の名前（[`crate::self_calls`]）。式に開かない
    own: BTreeSet<String>,
    memo: RefCell<BTreeMap<(usize, i64), Option<Val>>>,
    busy: RefCell<Vec<(usize, i64)>>,
    /// 始めの値が無いとき、この番号から先の項だけで進める
    cut: Option<i64>,
    mode: RefCell<Option<Mode>>,
    /// 番号の文字の入った場合分けが、いつも同じ場合になる番号
    settled: Cell<i64>,
    /// 行列の $A^n$ を、左に置くか
    left: Cell<bool>,
    /// 項が点・行列の名前の、行と列の数（始めの値から分かったとき）
    shapes: RefCell<BTreeMap<usize, (usize, usize)>>,
    /// 項が数か点か分からないので、点・行列の入った式を読まない
    numbers_only: Cell<bool>,
    /// いちばん大きい番号の項について解いて使う決まりがあるか
    turned: bool,
    /// 計算に使った名前
    used: RefCell<BTreeSet<String>>,
}

impl<'a> System<'a> {
    /// 一覧の決まりの行を読む。自分に戻る決まりが無いか、読めない行があれば None
    fn new(t: &str, sheet: &'a Sheet<'a>) -> Option<System<'a>> {
        let others: Vec<&String> = sheet.others.iter().filter(|l| l.trim() != t).collect();
        // 字の並びだけで、ほとんどの一覧をすぐ外す
        others.iter().any(|l| l.contains('=') && l.contains('(')).then_some(())?;
        if others.iter().any(|l| l.contains(['ℍ', '∼', '⇔', '↦']) || l.contains("@arrow")) {
            return None;
        }
        let scans: Vec<(&str, Scan)> = others.iter().filter_map(|l| Some((l.trim(), Scan::new(l.trim())?))).collect();
        let heads: Vec<Option<(Head, usize)>> = scans.iter().map(|(_, s)| head(s)).collect();
        let own = crate::self_calls::names(others.iter().copied());
        let mut names: Vec<Name> = Vec::new();
        for (h, _) in heads.iter().flatten() {
            // f(x)=… のうち、自分に戻るものだけ。番号の列は、組の中の番号の式も
            let recursive = own.contains(&h.base);
            if h.var.is_some() && recursive && !sheet.params.contains_key(&h.base) && !names.iter().any(|n| n.base == h.base) {
                names.push(Name { base: h.base.clone(), called: h.called, args: h.args.len() });
            }
        }
        // 左辺に係数のある (n+1)P_{n+1}(x)=… の名前
        let mut solve: Vec<usize> = Vec::new();
        for (k, (l, s)) in scans.iter().enumerate() {
            if heads[k].is_some() || outside(l, |c| "=<>≤≥≠∈,".contains(c)).len() != 1 || !l.contains('=') {
                continue;
            }
            let found = (0..s.len_tokens()).find_map(|k| {
                let (b, Place::Text(a, z), next) = indexed(s, k)? else { return None };
                let (Some(_), _) = step(s, a, z)? else { return None };
                let args = if s.tok(next) == Some(&Tok::LParen) { s.arguments(next, s.close(next)?).len() } else { 0 };
                Some(Name { base: b, called: false, args })
            });
            let Some(n) = found else { continue };
            // 始めの項の行か、スライダー P_0 があるものだけ
            let begun = heads.iter().flatten().any(|(h, _)| h.base == n.base && h.var.is_none()) || sheet.params.keys().any(|p| crate::expand::split_subscript(p).is_some_and(|(b, _)| b == n.base));
            if begun && !names.iter().any(|m| m.base == n.base) && !sheet.params.contains_key(&n.base) {
                names.push(n);
                solve.push(k);
            }
        }
        // 名前の印（[`code`]）は a〜z の 1 字
        (1..=26).contains(&names.len()).then_some(())?;
        // 主張が、そのどれかを使っているか
        let asked = Scan::new(t)?;
        (0..asked.len_tokens()).any(|k| {
            let v = if let Some(Tok::Var(v)) = asked.tok(k) { v } else { return false };
            names.iter().any(|n| n.base == *v || !n.called && crate::expand::split_subscript(v).is_some_and(|(b, _)| b == n.base))
        }).then_some(())?;
        let mut me = System { sheet, rules: vec![None; names.len()], names, given: BTreeMap::new(), own, memo: RefCell::default(), busy: RefCell::default(), cut: None, mode: RefCell::new(None), settled: Cell::new(0), left: Cell::new(true), shapes: RefCell::default(), numbers_only: Cell::new(false), turned: false, used: RefCell::default() };
        let mut begun: Vec<(usize, i64, Vec<String>, Expr)> = Vec::new();
        for (p, v) in sheet.params {
            let Some((b, d)) = crate::expand::split_subscript(p) else { continue };
            if let (Some(j), true) = (me.names.iter().position(|n| n.base == b && !n.called && n.args == 0), v.im == 0.0) {
                me.given.insert((j, d.parse().ok()?), (Vec::new(), Expr::Num(v.re)));
            }
        }
        for (k, (l, s)) in scans.iter().enumerate() {
            let touches = || me.names.iter().any(|n| (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(v)) if *v == n.base || crate::expand::split_subscript(v).is_some_and(|(b, _)| b == n.base))));
            if solve.contains(&k) {
                me.solved(l)?;
                continue;
            }
            let Some((h, right)) = &heads[k] else {
                // 条件の行は読めない。ほかの名前を決める行・値の行は、関わらない
                let defines = crate::derivatives::functions(&[l.to_string()]).len() == 1 || l.split_once('=').is_some_and(|(a, _)| crate::views::set_of_sets::name_of(a).is_some());
                if touches() && !defines && !outside(l, |c| "=<>≤≥≠∈".contains(c)).is_empty() {
                    return None;
                }
                continue;
            };
            let Some(j) = me.names.iter().position(|n| n.base == h.base) else { continue };
            (me.names[j].called == h.called && me.names[j].args == h.args.len()).then_some(())?;
            match &h.var {
                None => {
                    let body = me.parsed(&s.from(*right), false)?;
                    begun.push((j, h.at, h.args.clone(), body));
                }
                // 同じ名前の 2 つ目の行は、主張のことがある
                Some(_) if me.rules[j].is_some() => {}
                Some(v) => {
                    (!sheet.params.contains_key(v) && !h.args.contains(v)).then_some(())?;
                    let body = me.parsed(&s.from(*right), v == OWN_I)?;
                    // 先の番号を使うなら、いちばん大きい番号の項について解く
                    let ahead = me.calls(&body).iter().filter_map(|(_, i)| ahead(i, v)).any(|d| d > h.at);
                    if ahead {
                        me.solved(l)?;
                    } else {
                        me.rules[j] = Some(Rule { var: v.clone(), shift: h.at, args: h.args.clone(), body });
                    }
                }
            }
        }
        me.rules.iter().all(Option::is_some).then_some(())?;
        // 小さい番号から。もう決まっている番号の行は、主張
        begun.sort_by_key(|b| b.1);
        for (j, k, args, body) in begun {
            if me.strict(j, k).is_none() {
                me.given.insert((j, k), (args, body));
            }
            me.memo.borrow_mut().clear();
        }
        Some(me)
    }

    fn parsed(&self, text: &str, index_i: bool) -> Option<Expr> {
        let text = encoded(text, &self.names, index_i)?;
        let mut names: Vec<String> = (0..self.names.len()).map(|j| code(j).trim_matches(['{', '}']).to_string()).collect();
        names.extend(self.sheet.functions().keys().filter(|f| !self.own.contains(*f)).cloned());
        crate::parser::parse_with(text.trim(), &names).ok()
    }

    /// 式の中の、決まりの名前の呼び出し（名前と、番号の式）
    fn calls(&self, e: &Expr) -> Vec<(usize, Expr)> {
        let out = RefCell::new(Vec::new());
        e.rewrite(&|x| {
            if let Expr::Apply { name, args, .. } = x {
                if let (Some(j), Some(i)) = (decoded(name), args.get(1)) {
                    out.borrow_mut().push((j, i.clone()));
                }
            }
            None
        });
        out.into_inner()
    }

    /// 両辺の等式を、いちばん大きい番号の項について解いて、決まりにする
    fn solved(&mut self, line: &str) -> Option<()> {
        let (l, r) = line.split_once('=')?;
        let index_i = line.contains("_(i)") || line.contains("_(i+") || line.contains("_(i-");
        let gap = bin(BinOp::Sub, self.parsed(l, index_i)?, self.parsed(r, index_i)?);
        let all = self.calls(&gap);
        let mut vars = Vec::new();
        all.iter().for_each(|(_, i)| i.collect_vars(&mut vars));
        let [v] = vars.as_slice() else { return None };
        let (j, top) = all.iter().map(|(j, i)| Some((*j, ahead(i, v)?))).collect::<Option<Vec<_>>>()?.into_iter().max_by_key(|x| x.1)?;
        (self.rules[j].is_none() && !self.sheet.params.contains_key(v)).then_some(())?;
        // その項は 1 通りの書き方（微分・別の引数が無い）
        let found = RefCell::new(Vec::new());
        gap.rewrite(&|x| {
            if let Expr::Apply { name, args, .. } = x {
                if decoded(name) == Some(j) && args.get(1).and_then(|i| ahead(i, v)) == Some(top) && !found.borrow().contains(x) {
                    found.borrow_mut().push(x.clone());
                }
            }
            None
        });
        let [term] = &found.into_inner()[..] else { return None };
        let Expr::Apply { args, .. } = term else { return None };
        (args[0] == Expr::Num(0.0)).then_some(())?;
        let args: Vec<String> = args[2..].iter().map(|a| if let Expr::Var(v) = a { Some(v.clone()) } else { None }).collect::<Option<_>>()?;
        let (c, rest) = linear(&gap, term)?;
        self.calls(&c).is_empty().then_some(())?;
        let body = Expr::Neg(Box::new(bin(BinOp::Div, rest, c)));
        self.rules[j] = Some(Rule { var: v.clone(), shift: top, args, body });
        self.turned = true;
        Some(())
    }

    /// いちばん小さい、始めの番号
    fn low(&self) -> Option<i64> {
        self.cut.or_else(|| self.given.keys().map(|k| k.1).min())
    }

    /// 場合分けの決まりがあるか（始めの値の行が無くても始まる）
    fn by_cases(&self) -> bool {
        self.rules.iter().flatten().any(|r| matches!(&r.body, Expr::Op { op, .. } if op == "cases"))
    }

    /// 始めの値から進めた、名前 j の k 番の値（引数は `#0`, `#1`, …）
    fn strict(&self, j: usize, k: i64) -> Option<Val> {
        let low = match self.low() {
            Some(l) if self.by_cases() => l.min(0),
            Some(l) => l,
            None if self.by_cases() => 0,
            None => return None,
        };
        if k.abs() > FAR || k < low && !self.by_cases() {
            return None;
        }
        // 小さい番号から順に（深い入れ子にしない）
        for at in low..k {
            for j in 0..self.names.len() {
                self.term(j, at);
            }
        }
        self.term(j, k)
    }

    fn term(&self, j: usize, k: i64) -> Option<Val> {
        if let Some(v) = self.memo.borrow().get(&(j, k)) {
            return v.clone();
        }
        // 自分に戻る番号・さかのぼり続ける番号は決まらない
        if self.busy.borrow().contains(&(j, k)) || self.busy.borrow().len() > DEEP {
            return None;
        }
        self.busy.borrow_mut().push((j, k));
        let v = self.fresh(j, k);
        self.busy.borrow_mut().pop();
        self.memo.borrow_mut().insert((j, k), v.clone());
        v
    }

    fn slots(args: &[String]) -> Env {
        Env(args.iter().enumerate().map(|(k, a)| (a.clone(), Val::One(letter(&format!("#{k}"))))).collect())
    }

    fn fresh(&self, j: usize, k: i64) -> Option<Val> {
        if let Some((args, body)) = self.given.get(&(j, k)) {
            return self.value(body, &Self::slots(args));
        }
        let r = self.rules[j].as_ref()?;
        let below = !self.by_cases() && self.low().is_some_and(|l| k < l);
        let env = Self::slots(&r.args).with(&r.var, Val::One(constant(Rat::from(k - r.shift))));
        let made = if below { None } else { self.value(&r.body, &env) };
        made.or_else(|| self.cut.filter(|c| k >= *c && r.args.len() == self.names[j].args && self.reaches(r, k - r.shift, *c)).map(|_| self.atom(j, &k.to_string())))
    }

    /// 行と決まりに、座標・スライダー・決めた名前のほかの文字か、虚数単位があるか
    fn undrawn(&self, t: &str) -> bool {
        let other = |l: &str| {
            let Some(s) = Scan::new(l) else { return false };
            let index: Vec<&String> = self.rules.iter().flatten().map(|r| &r.var).collect();
            let bound = s.bound(&|_| false);
            (0..s.len_tokens()).any(|k| match s.tok(k) {
                Some(Tok::Const(Constant::I)) => !index_i(l),
                Some(Tok::Var(v)) => self.free(v) && !bound.contains(v) && crate::equation::coord_index(v).is_none() && !index.contains(&v) && !self.sheet.params.contains_key(v) && !self.names.iter().any(|n| n.base == *v) && self.defined(v).is_none() && !self.sheet.functions().contains_key(v) && !self.rules.iter().flatten().any(|r| r.args.contains(v)) && crate::expand::split_subscript(v).is_none(),
                _ => false,
            })
        };
        self.sheet.others.iter().filter(|l| self.names.iter().any(|n| crate::generic::uses(l, &n.base))).map(|l| l.trim()).chain([t]).any(other)
    }

    /// 番号 n を入れた決まりが、`cut` より小さい番号の項を使うか
    fn reaches(&self, r: &Rule, n: i64, cut: i64) -> bool {
        self.calls(&r.body).iter().any(|(_, i)| ahead(i, &r.var).is_some_and(|d| n + d < cut))
    }

    /// 決まっていない項の文字
    fn atom(&self, j: usize, at: &str) -> Val {
        let args: Vec<Frac> = (0..self.names[j].args).map(|k| letter(&format!("#{k}"))).collect();
        match self.shapes.borrow().get(&j) {
            Some((r, c)) => Val::Many(*r, *c, (0..r * c).map(|k| letter(&atom_name(j, &format!("{at}[{k}]"), &args))).collect()),
            None => Val::One(letter(&atom_name(j, at, &args))),
        }
    }

    /// 番号 ν+d の値
    fn general(&self, j: usize, d: i64) -> Option<Val> {
        let mode = self.mode.borrow().clone()?;
        match mode {
            Mode::Relative(low) => {
                let r = self.rules[j].as_ref()?;
                let uses = self.calls(&r.body).iter().map(|(_, i)| ahead(i, &r.var)).collect::<Option<Vec<_>>>()?;
                if d < low || uses.iter().any(|u| d - r.shift + u < low) {
                    return (d >= low).then(|| self.atom(j, &format!("ν{d:+}")));
                }
                if self.busy.borrow().len() > DEEP {
                    return None;
                }
                let n = letter(INDEX).add(&constant(Rat::from(d - r.shift)))?;
                self.busy.borrow_mut().push((usize::MAX, d));
                let v = self.value(&r.body, &Self::slots(&r.args).with(&r.var, Val::One(n)));
                self.busy.borrow_mut().pop();
                v
            }
            Mode::Closed(own, var, args, e) => {
                (own == j).then_some(())?;
                let n = letter(INDEX).add(&constant(Rat::from(d)))?;
                self.value(&e, &Self::slots(&args).with(&var, Val::One(n)))
            }
        }
    }

    /// 名前の値を決める行 `A=…`・`r=…` の右辺
    fn defined(&self, n: &str) -> Option<Expr> {
        (!self.own.contains(n)).then_some(())?;
        self.sheet.others.iter().find_map(|l| {
            let (a, b) = l.split_once('=')?;
            (crate::views::set_of_sets::name_of(a)? == n).then(|| self.parsed(b, false))?
        })
    }

    /// 値を決めていない数の文字と読んでよい名前か（作用素・四元数・乱数・行列の大文字は読まない）
    fn free(&self, n: &str) -> bool {
        let one = n.chars().count() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) || crate::parser::is_greek_letter(n) && n != "omega";
        let set = |l: &String| l.split_once('∈').is_some_and(|(a, s)| crate::generic::uses(a, n) && !matches!(s.trim(), "ℝ" | "ℕ" | "ℤ" | "ℂ" | "ℚ"));
        // d は、微分・外微分の記号でなければ公差
        let differential = || self.sheet.lines.iter().any(|l| l.contains('∧') || l.contains("@diff") || l.contains('∂') || ["d^", "dx", "dt", "d("].iter().any(|w| l.contains(w)));
        one && !(n == "d" && differential()) && !self.sheet.others.iter().any(set)
    }

    fn value(&self, e: &Expr, env: &Env) -> Option<Val> {
        let one = |e: &Expr| self.value(e, env)?.one();
        Some(match e {
            Expr::Num(v) => Val::One(constant(rat_of_literal(*v)?)),
            Expr::Const(Constant::I) => Val::One(letter(IMAGINARY)),
            Expr::Var(n) => {
                if let Some(v) = env.0.get(n) {
                    return Some(v.clone());
                }
                if let Some(v) = self.sheet.params.get(n) {
                    self.used.borrow_mut().insert(n.clone());
                    let re = constant(rat_of_literal(v.re)?);
                    return Some(Val::One(if v.im == 0.0 { re } else { re.add(&letter(IMAGINARY).mul(&constant(rat_of_literal(v.im)?))?)? }));
                }
                if let Some(e) = self.defined(n) {
                    self.used.borrow_mut().insert(n.clone());
                    return self.value(&e, &Env::default());
                }
                self.free(n).then(|| Val::One(letter(n)))?
            }
            Expr::Neg(a) => self.value(a, env)?.each(&|f| Some(f.neg()))?,
            Expr::Bin(op, a, b) => match op {
                BinOp::Add => self.value(a, env)?.zip(&self.value(b, env)?, &|a, b| neat(a.add(b)?))?,
                BinOp::Sub => self.value(a, env)?.zip(&self.value(b, env)?, &|a, b| neat(a.sub(b)?))?,
                BinOp::Mul => self.value(a, env)?.times(&self.value(b, env)?)?,
                BinOp::Div => {
                    let d = neat(one(b)?)?;
                    (!d.0.is_zero()).then_some(())?;
                    self.value(a, env)?.each(&|f| neat(f.div(&d)?))?
                }
                BinOp::Pow => self.power(&self.value(a, env)?, &one(b)?)?,
            },
            Expr::Tuple(_) | Expr::Matrix { .. } if self.numbers_only.get() => return None,
            Expr::Tuple(v) => Val::Many(v.len(), 1, v.iter().map(one).collect::<Option<_>>()?),
            Expr::Matrix { rows, cols, items } => Val::Many(*rows, *cols, items.iter().map(one).collect::<Option<_>>()?),
            Expr::Call(Func::Gamma, v) => Val::One(factorial(&one(v.first()?)?)?),
            Expr::Call(f @ (Func::Floor | Func::Ceil | Func::Abs), v) => {
                let r = plain(&one(v.first()?)?)?;
                Val::One(constant(match f {
                    Func::Floor => Rat::from(r.floor()),
                    Func::Ceil => Rat::from(r.ceil()),
                    _ => if r < Rat::ZERO { -r } else { r },
                }))
            }
            Expr::Op { op, args } if op == "cases" => self.chosen(args, env)?,
            Expr::Binder { op, var, args, body } if matches!(op.as_str(), "sum" | "prod") => {
                let [lo, hi] = args.as_slice() else { return None };
                let (lo, hi) = (whole(&plain(&one(lo)?)?)?, whole(&plain(&one(hi)?)?)?);
                (hi - lo < FAR).then_some(())?;
                let sum = op == "sum";
                let mut out = None;
                for k in lo..=hi {
                    let v = self.value(body, &env.with(var, Val::One(constant(Rat::from(k)))))?;
                    out = Some(match out {
                        None => v,
                        Some(o) if sum => Val::zip(&o, &v, &|a, b| neat(a.add(b)?))?,
                        Some(o) => Val::times(&o, &v)?,
                    });
                }
                out.unwrap_or_else(|| Val::One(constant(if sum { Rat::ZERO } else { Rat::ONE })))
            }
            Expr::Binder { op, var, args, body } if op == "int" => {
                let [lo, hi] = args.as_slice() else { return None };
                // 積分の文字は、外の同じ字と分ける
                let t = format!("∫{var}");
                let inside = self.value(body, &env.with(var, Val::One(letter(&t))))?.one()?;
                let whole = integral(&neat(inside)?, &t)?;
                let at = |v: &Expr| -> Option<Frac> { self.put(&whole, &|n| (n == t).then(|| one(v)).flatten()) };
                Val::One(neat(at(hi)?.sub(&at(lo)?)?)?)
            }
            Expr::Apply { name, primes: 0, args } => match decoded(name) {
                Some(j) => {
                    let (times, index) = (whole(&plain(&one(args.first()?)?)?)?, neat(one(args.get(1)?)?)?);
                    self.used.borrow_mut().insert(self.names[j].base.clone());
                    let mut v = match plain(&index) {
                        Some(k) => self.term(j, whole(&k)?)?,
                        None => self.general(j, shift_of(&index)?)?,
                    };
                    (args.len() - 2 == self.names[j].args).then_some(())?;
                    for _ in 0..times {
                        v = v.each(&|f| neat(slope(f, "#0")?))?;
                    }
                    let given: Vec<Frac> = args[2..].iter().map(one).collect::<Option<_>>()?;
                    if given.is_empty() { v } else { v.each(&|f| self.applied(f, &given))? }
                }
                None => {
                    (!self.own.contains(name)).then_some(())?;
                    let (own, text) = self.sheet.functions().get(name)?;
                    (own.len() == args.len()).then_some(())?;
                    self.used.borrow_mut().insert(name.clone());
                    let given = own.iter().cloned().zip(args.iter().map(|a| self.value(a, env)).collect::<Option<Vec<_>>>()?).collect();
                    self.value(&self.parsed(text, false)?, &Env(given))?
                }
            },
            _ => return None,
        })
    }

    /// 場合分けの、選ばれる値
    fn chosen(&self, cases: &[Expr], env: &Env) -> Option<Val> {
        for c in cases {
            let Expr::Op { args, .. } = c else { return None };
            let (v, conditions) = args.split_first()?;
            let mut all = true;
            for c in conditions {
                all &= match c {
                    Expr::Op { op, args } => self.chain(&op.strip_prefix("rel:")?.chars().collect::<Vec<_>>(), args, env)?,
                    Expr::Cond(f) => self.formula(f, env)?,
                    _ => return None,
                };
            }
            if all {
                return self.value(v, env);
            }
        }
        None
    }

    /// 大小の並び $0\le n<3$
    fn chain(&self, rels: &[char], sides: &[Expr], env: &Env) -> Option<bool> {
        rels.iter().enumerate().try_fold(true, |all, (k, r)| {
            let gap = neat(self.value(sides.get(k)?, env)?.one()?.sub(&self.value(sides.get(k + 1)?, env)?.one()?)?)?;
            Some(all & self.holds(*r, &gap)?)
        })
    }

    fn formula(&self, f: &Formula, env: &Env) -> Option<bool> {
        Some(match f {
            Formula::True => true,
            Formula::False => false,
            Formula::Chain(c) => {
                let rels: Vec<char> = c.rels.iter().map(|r| match r { Rel::Eq => '=', Rel::Lt => '<', Rel::Le => '≤', Rel::Gt => '>', Rel::Ge => '≥' }).collect();
                self.chain(&rels, &c.exprs, env)?
            }
            Formula::Ne(a, b) => !self.chain(&['='], &[a.clone(), b.clone()], env)?,
            Formula::Not(f) => !self.formula(f, env)?,
            Formula::And(v) => v.iter().map(|f| self.formula(f, env)).collect::<Option<Vec<_>>>()?.into_iter().all(|t| t),
            Formula::Or(v) => v.iter().map(|f| self.formula(f, env)).collect::<Option<Vec<_>>>()?.into_iter().any(|t| t),
            _ => return None,
        })
    }

    /// `gap` と 0 の大小。番号の文字の 1 次式なら、大きい番号での答え（その番号を `settled` に）
    fn holds(&self, rel: char, gap: &Frac) -> Option<bool> {
        let sign = match plain(gap) {
            Some(r) => r.cmp(&Rat::ZERO),
            None => {
                let (c, d) = line_of(gap)?;
                let root = (-d / c.clone()).to_f64().value().abs();
                (root < 50.0).then_some(())?;
                self.settled.set(self.settled.get().max(root.ceil() as i64 + 1));
                c.cmp(&Rat::ZERO)
            }
        };
        Some(match rel {
            '=' => sign.is_eq(),
            '<' => sign.is_lt(),
            '≤' => sign.is_le(),
            '>' => sign.is_gt(),
            '≥' => sign.is_ge(),
            _ => return None,
        })
    }

    fn power(&self, b: &Val, e: &Frac) -> Option<Val> {
        let e = neat(e.clone())?;
        if let Some(k) = plain(&e) {
            let k = whole(&k).filter(|k| k.abs() <= FAR)?;
            return powered(b, k);
        }
        let (c, d) = line_of(&e)?;
        let (c, d) = (whole(&c)?, whole(&d)?);
        match b {
            Val::One(b) => Some(Val::One(neat(nth(b)?.pow(u32::try_from(c.abs()).ok()?).and_then(|p| if c < 0 { constant(Rat::ONE).div(&p) } else { Some(p) })?.mul(&powered(&Val::One(b.clone()), d)?.one()?)?)?)),
            // $A^{n+d}$: $A^n$ の成分を文字と見る
            Val::Many(r, s, v) => {
                (r == s && c == 1 && d >= 0 && v.iter().all(|f| plain(f).is_some())).then_some(())?;
                let of = b.shown();
                let all = Val::Many(*r, *s, (0..r * s).map(|k| letter(&format!("{of}[{k}]^ν"))).collect());
                let more = powered(b, d)?;
                if d == 0 { Some(all) } else if self.left.get() { more.times(&all) } else { all.times(&more) }
            }
        }
    }

    /// 文字を式に置き換える（$t$ を置き換えるとき、$t^n$ も）
    fn put(&self, f: &Frac, by: &dyn Fn(&str) -> Option<Frac>) -> Option<Frac> {
        let side = |p: &Poly| -> Option<Frac> {
            let mut sum = constant(Rat::ZERO);
            for (k, c) in &p.0 {
                let mut t = constant(c.clone());
                for (n, e) in k {
                    let v = match by(n) {
                        Some(v) => v,
                        None => match n.strip_suffix("^ν").and_then(by) {
                            // 番号が 1 以上なら 0^n は 0
                            Some(v) if v.0.is_zero() => v,
                            Some(v) => nth(&v)?,
                            None => letter(n),
                        },
                    };
                    t = neat(t.mul(&v.pow(*e)?)?)?;
                }
                sum = neat(sum.add(&t)?)?;
            }
            Some(sum)
        };
        neat(side(&f.0)?.div(&side(&f.1)?)?)
    }

    /// 段の値の引数 `#0`, … に、渡した式を入れる。決まっていない段は、引数ごと 1 つの文字
    fn applied(&self, f: &Frac, given: &[Frac]) -> Option<Frac> {
        let slots: Vec<Frac> = (0..given.len()).map(|k| letter(&format!("#{k}"))).collect();
        let inner = canon(&slots);
        // もう別の引数を入れた文字に、`#0` が残っていれば読まない
        if f.letters().iter().any(|n| n.contains('@') && !n.ends_with(&inner) && n.contains('#')) {
            return None;
        }
        let now = canon(given);
        self.put(f, &|n| {
            if let Some(k) = n.strip_prefix('#').and_then(|k| k.parse::<usize>().ok()) {
                return given.get(k).cloned();
            }
            n.strip_suffix(inner.as_str()).filter(|n| n.contains('@')).map(|h| letter(&format!("{h}{now}")))
        })
    }

    fn told(&self, j: usize, k: &dyn std::fmt::Display) -> String {
        let n = self.shown(j);
        if self.names[j].called { format!("{n}({k})") } else { format!("{n}_{k}") }
    }

    fn listed(&self) -> String {
        (0..self.names.len()).map(|j| self.shown(j)).collect::<Vec<_>>().join("・")
    }

    fn shown(&self, j: usize) -> String {
        let n = &self.names[j].base;
        n.strip_prefix(ITERATE).filter(|f| f.len() == 1).map_or_else(|| crate::expand::screen_name(n), |f| format!("{f} のくり返しの合成"))
    }
}

fn canon(args: &[Frac]) -> String {
    format!("[{}]", args.iter().map(|a| format!("{:?}", a.0.0) + &if a.1 == Poly::num(Rat::ONE) { String::new() } else { format!("/{:?}", a.1.0) }).collect::<Vec<_>>().join(";"))
}

fn atom_name(j: usize, at: &str, args: &[Frac]) -> String {
    let head = format!("{}@{at}", char::from(b'a' + j as u8));
    if args.is_empty() { head } else { head + &canon(args) }
}

/// 番号の式 `v`+d の d
fn ahead(i: &Expr, v: &str) -> Option<i64> {
    let f = super::chance::poly::read(i, &|n| (n == v).then(|| letter(INDEX)))?;
    shift_of(&neat(f)?)
}

/// 番号の文字の 1 次式の (係数, 定数)
fn line_of(f: &Frac) -> Option<(Rat, Rat)> {
    (f.1 == Poly::num(Rat::ONE)).then_some(())?;
    let one = Key::from([(INDEX.to_string(), 1)]);
    f.0.0.keys().all(|k| k.is_empty() || *k == one).then_some(())?;
    Some((f.0.0.get(&one)?.clone(), f.0.0.get(&Key::new()).cloned().unwrap_or(Rat::ZERO)))
}

fn shift_of(f: &Frac) -> Option<i64> {
    let (c, d) = line_of(f)?;
    (c == Rat::ONE).then(|| whole(&d))?
}

fn powered(b: &Val, k: i64) -> Option<Val> {
    let one = match b {
        Val::One(_) => Val::One(constant(Rat::ONE)),
        Val::Many(r, c, _) => {
            (r == c && k >= 0).then_some(())?;
            Val::Many(*r, *c, (0..r * c).map(|i| constant(if i % (r + 1) == 0 { Rat::ONE } else { Rat::ZERO })).collect())
        }
    };
    let (mut out, mut square, mut left) = (one.clone(), b.clone(), k.unsigned_abs());
    while left > 0 {
        if left % 2 == 1 {
            out = out.times(&square)?;
        }
        left /= 2;
        if left > 0 {
            square = square.times(&square)?;
        }
    }
    if k >= 0 {
        return Some(out);
    }
    let d = out.one()?;
    (!d.0.is_zero()).then(|| neat(constant(Rat::ONE).div(&d)?).map(Val::One))?
}

/// $b^n$。数は素因数ごと、文字の積は文字ごとの文字に
fn nth(b: &Frac) -> Option<Frac> {
    let b = neat(b.clone())?;
    let of_number = |r: &Rat| -> Option<Frac> {
        let mut out = constant(Rat::ONE);
        let (top, bottom) = (whole(&Rat::from(r.numerator().clone()))?, whole(&Rat::from(crate::exact::num::Int::from(r.denominator().clone())))?);
        (top != 0).then_some(())?;
        if top < 0 {
            out = out.mul(&letter(ALTERNATING))?;
        }
        for (mut n, up) in [(top.unsigned_abs(), true), (bottom.unsigned_abs(), false)] {
            let mut p = 2;
            while n > 1 {
                while n % p == 0 {
                    let l = letter(&format!("{p}^ν"));
                    out = if up { out.mul(&l)? } else { out.div(&l)? };
                    n /= p;
                }
                p = if p * p > n { n.max(2) } else { p + 1 };
                (p < 1_000_000).then_some(())?;
            }
        }
        Some(out)
    };
    let single = |p: &Poly| -> Option<Frac> {
        let (k, c) = p.0.iter().next().filter(|_| p.0.len() == 1)?;
        k.keys().all(|n| !n.contains('^') && !n.contains('@') && n != INDEX && n != FACTORIAL).then_some(())?;
        k.iter().try_fold(of_number(c)?, |o, (n, e)| o.mul(&letter(&format!("{n}^ν")).pow(*e)?))
    };
    match (single(&b.0), single(&b.1)) {
        (Some(p), Some(q)) => neat(p.div(&q)?),
        _ => {
            (b.letters().iter().all(|n| !n.contains('#') && !n.contains('∫') && n != INDEX) && !b.0.is_zero()).then_some(())?;
            Some(letter(&format!("({:?}/{:?})^ν", b.0.0, b.1.0)))
        }
    }
}

/// $(a-1)!=\Gamma(a)$
fn factorial(a: &Frac) -> Option<Frac> {
    let a = neat(a.clone())?;
    if let Some(r) = plain(&a) {
        let k = whole(&r).filter(|k| (1..=1_000).contains(k))?;
        return Some(constant((1..k).fold(Rat::ONE, |p, j| p * Rat::from(j))));
    }
    let d = shift_of(&a)? - 1;
    (d.abs() <= 8).then_some(())?;
    let at = |k: i64| letter(INDEX).add(&constant(Rat::from(k)));
    let out = if d >= 0 { (1..=d).try_fold(letter(FACTORIAL), |p, k| p.mul(&at(k)?)) } else { (d + 1..=0).try_fold(letter(FACTORIAL), |p, k| p.div(&at(k)?)) };
    neat(out?)
}

/// 文字 `t` の入り方: 次数と、$t^n$ の次数
fn degrees(k: &Key, t: &str) -> (u32, u32) {
    (k.get(t).copied().unwrap_or(0), k.get(&format!("{t}^ν")).copied().unwrap_or(0))
}

/// 文字 `t` の入った、まだ決まっていない関数・かたまりの文字があるか
fn held(f: &Frac, t: &str) -> bool {
    f.letters().iter().any(|n| n != t && *n != format!("{t}^ν") && n.contains(t))
}

/// 多項式の、`t` についての原始関数
fn integral(f: &Frac, t: &str) -> Option<Frac> {
    // 分母は、どの項も t の同じ次数（x^{n-1} は x^n/x と持つ）
    let down = degrees(f.1.0.keys().next()?, t);
    (!held(f, t) && f.1.0.keys().all(|k| degrees(k, t) == down)).then_some(())?;
    let mut out = constant(Rat::ZERO);
    for (k, c) in &f.0.0 {
        let (a, b) = degrees(k, t);
        let mut next = k.clone();
        next.insert(t.to_string(), a + 1);
        // 番号が大きいとき、積分した次数は正（0 での値は 0）
        let (p, q) = (i64::from(a) - i64::from(down.0) + 1, i64::from(b) - i64::from(down.1));
        (q > 0 || q == 0 && p > 0).then_some(())?;
        let by = constant(Rat::from(p)).add(&constant(Rat::from(q)).mul(&letter(INDEX))?)?;
        out = neat(out.add(&Frac::of(Poly(BTreeMap::from([(next, c.clone())]))).div(&by)?)?)?;
    }
    neat(out.div(&Frac::of(f.1.clone()))?)
}

/// `t` での微分
fn slope(f: &Frac, t: &str) -> Option<Frac> {
    (!held(f, t)).then_some(())?;
    let one = |p: &Poly| -> Option<Frac> {
        let mut out = constant(Rat::ZERO);
        for (k, c) in &p.0 {
            let (a, b) = degrees(k, t);
            if (a, b) == (0, 0) {
                continue;
            }
            let by = constant(Rat::from(i64::from(a))).add(&constant(Rat::from(i64::from(b))).mul(&letter(INDEX))?)?;
            let m = Frac::of(Poly(BTreeMap::from([(k.clone(), c.clone())])));
            out = neat(out.add(&m.mul(&by)?.div(&letter(t))?)?)?;
        }
        Some(out)
    };
    let (p, q) = (Frac::of(f.0.clone()), Frac::of(f.1.clone()));
    one(&f.0)?.mul(&q)?.sub(&p.mul(&one(&f.1)?)?)?.div(&q.mul(&q)?)
}

/// 式 `e` を、`term` の 1 次式 c·term + rest と見た (c, rest)
fn linear(e: &Expr, term: &Expr) -> Option<(Expr, Expr)> {
    let has = |e: &Expr| {
        let hit = Cell::new(false);
        e.rewrite(&|x| {
            hit.set(hit.get() || x == term);
            None
        });
        hit.get()
    };
    let zero = Expr::Num(0.0);
    if e == term {
        return Some((Expr::Num(1.0), zero));
    }
    if !has(e) {
        return Some((zero, e.clone()));
    }
    Some(match e {
        Expr::Neg(a) => {
            let (c, r) = linear(a, term)?;
            (Expr::Neg(Box::new(c)), Expr::Neg(Box::new(r)))
        }
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let (a, b) = (linear(a, term)?, linear(b, term)?);
            (bin(*op, a.0, b.0), bin(*op, a.1, b.1))
        }
        Expr::Bin(BinOp::Mul, a, b) => match (has(a), has(b)) {
            (true, false) => {
                let (c, r) = linear(a, term)?;
                (bin(BinOp::Mul, c, (**b).clone()), bin(BinOp::Mul, r, (**b).clone()))
            }
            (false, true) => {
                let (c, r) = linear(b, term)?;
                (bin(BinOp::Mul, (**a).clone(), c), bin(BinOp::Mul, (**a).clone(), r))
            }
            _ => return None,
        },
        Expr::Bin(BinOp::Div, a, b) if !has(b) => {
            let (c, r) = linear(a, term)?;
            (bin(BinOp::Div, c, (**b).clone()), bin(BinOp::Div, r, (**b).clone()))
        }
        _ => return None,
    })
}

/// 違う 2 つの式の、値の違う例
fn example(a: &Val, b: &Val) -> Option<String> {
    let names: Vec<String> = a.letters().into_iter().chain(b.letters()).collect::<BTreeSet<_>>().into_iter().collect();
    // 段の文字・$x^n$ の値は、勝手に選べない
    names.iter().all(|n| !n.contains(['@', '^', '∫', '#', 'ν', 'ⅈ'])).then_some(())?;
    (0..8i64).find_map(|s| {
        let at = |n: &str| names.iter().position(|m| m == n).map(|k| Rat::from((k as i64 * 2 + s + 1) % 9 + 1));
        let of = |v: &Val| v.each(&|f| Some(constant(f.eval(&at)?)));
        let (p, q) = (of(a)?, of(b)?);
        (p.same(&q) == Some(false)).then(|| {
            let list = names.iter().filter_map(|n| Some(format!("{} = {}", crate::views::choice::greek(n), at(n)?))).collect::<Vec<_>>().join("、");
            format!("{}左辺 {}・右辺 {}", if list.is_empty() { String::new() } else { format!("{list} のとき、") }, p.shown(), q.shown())
        })
    })
}

/// 等式 1 つの両辺
fn sides(t: &str) -> Option<(&str, &str)> {
    let cuts = outside(t, |c| "=<>≤≥≠≈∼∈∉⊂⊆,;⇒⇔∧∨:∪∩".contains(c));
    let [(at, '=')] = cuts.as_slice() else { return None };
    Some((t[..*at].trim(), t[at + 1..].trim()))
}

fn index_i(t: &str) -> bool {
    Scan::new(t).is_some_and(|s| (0..s.len_tokens()).any(|k| matches!(indexed(&s, k), Some((_, Place::Text(a, b), _)) if matches!(step(&s, a, b), Some((Some(v), _)) if v == OWN_I))))
}

/// 決まりから決めた真偽と、そのわけ
struct Verdict {
    truth: bool,
    why: String,
}

fn judged(me: &mut System, l: &str, r: &str, named: bool) -> Option<Verdict> {
    let i = index_i(l) || index_i(r);
    let (a, b) = (me.parsed(l, i)?, me.parsed(r, i)?);
    let all: Vec<(usize, Expr)> = me.calls(&a).into_iter().chain(me.calls(&b)).collect();
    // 中の呼び出しの番号は、Σ の文字のことがある
    let mut vars = Vec::new();
    all.iter().for_each(|(_, i)| i.collect_vars(&mut vars));
    let bound = bound_letters(&a).into_iter().chain(bound_letters(&b)).collect::<BTreeSet<_>>();
    vars.retain(|v| !bound.contains(v) && !me.sheet.params.contains_key(v));
    vars.dedup();
    let single = |e: &Expr| matches!(e, Expr::Apply { name, .. } if decoded(name).is_some());
    let verdict = |truth: bool, why: String| Some(Verdict { truth, why });
    let from = me.listed();
    match vars.as_slice() {
        // 番号がどれも数
        [] => {
            // 遠い番号は、小さい番号から順に
            for (j, i) in &all {
                if let Some(k) = me.value(i, &Env::default()).and_then(Val::one).and_then(|f| whole(&plain(&f)?)) {
                    me.strict(*j, k);
                }
            }
            if let (Some(p), Some(q)) = (me.strictly(&a), me.strictly(&b)) {
                if p.same(&q)? {
                    return verdict(true, format!("{from} を決まりの式で順に計算すると、両辺は同じです{}", if p.letters().is_empty() { format!("（値は {}）", p.shown()) } else { String::new() }));
                }
                // T_3(x)=T_2(x) は、x を求める方程式（図）のことがある。差が 0 でない数か、段を決める形の行だけ偽と言う
                let gap = p.zip(&q, &|a, b| neat(a.sub(b)?))?;
                let never = gap.items().iter().any(|f| plain(f).is_some_and(|r| r != Rat::ZERO));
                let heads = named && (single(&a) && me.calls(&b).is_empty() || single(&b) && me.calls(&a).is_empty());
                (never || heads).then_some(())?;
                let why = example(&p, &q).unwrap_or_else(|| "両辺は違う式です".into());
                return verdict(false, format!("{from} を決まりの式で順に計算すると、{why}"));
            }
            // 始めの値が無い: 左辺が項 1 つだけの行は、始めの値を決める行
            if me.by_cases() || named && (single(&a) && me.calls(&b).is_empty() || single(&b) && me.calls(&a).is_empty()) {
                return None;
            }
            let places: Vec<i64> = all.iter().map(|(_, i)| whole(&plain(&me.value(i, &Env::default())?.one()?)?)).collect::<Option<_>>()?;
            let low = *places.iter().min()?;
            (places.iter().max()? - low <= FAR).then_some(())?;
            me.cut = Some(low);
            me.numbers_only.set(true);
            me.memo.borrow_mut().clear();
            for k in low..=*places.iter().max()? {
                (0..me.names.len()).for_each(|j| drop(me.term(j, k)));
            }
            let (p, q) = (me.value(&a, &Env::default())?, me.value(&b, &Env::default())?);
            if p.same(&q)? {
                return verdict(true, format!("始めの値がどれでも、決まりの式を使うと両辺が同じになります（{from}）"));
            }
            // 差に始めの値が残れば、値によるので決まらない
            let gap = p.zip(&q, &|a, b| neat(a.sub(b)?))?;
            let sure = gap.items().iter().any(|f| plain(f).is_some_and(|r| r != Rat::ZERO));
            if sure { verdict(false, format!("始めの値がどれでも、決まりの式を使うと両辺の差が 0 になりません（{from}）")) } else { None }
        }
        [v] => {
            let v = v.clone();
            let mut started = (0..me.names.len()).all(|j| (0..3).any(|k| me.strict(j, me.low().unwrap_or(0) + k).is_some()));
            started &= !all.is_empty();
            let first = me.low().filter(|_| !me.by_cases()).unwrap_or(0);
            // 数を入れて比べる（違えば偽）。`k` は番号の文字の値
            let tried = |me: &System, to: i64| -> Option<Result<bool, String>> {
                let (mut any, mut skipped) = (false, false);
                for k in first..=to {
                    for (j, i) in &all {
                        if let Some(at) = me.value(i, &Env::default().with(&v, Val::One(constant(Rat::from(k))))).and_then(Val::one).and_then(|f| whole(&plain(&f)?)) {
                            me.strict(*j, at);
                        }
                    }
                    let env = Env::default().with(&v, Val::One(constant(Rat::from(k))));
                    let (Some(p), Some(q)) = (me.value(&a, &env), me.value(&b, &env)) else { continue };
                    if !p.same(&q)? {
                        // 場合分けの決まりの 0 番は、番号の範囲に入るか分からない
                        if k == 0 && me.by_cases() {
                            skipped = true;
                            continue;
                        }
                        let more = example(&p, &q).unwrap_or_else(|| "両辺は違う式です".into());
                        return Some(Err(format!("{} = {k} のとき、{more}", if v == OWN_I { "i".into() } else { crate::expand::screen_name(&v) })));
                    }
                    any = true;
                }
                (!skipped).then_some(Ok(any))
            };
            // 一般項の式の中の、始めの項 X_0 は値
            let settled = |e: &Expr| me.calls(e).iter().all(|(_, i)| !i.uses_var(&v));
            let closed = if single(&a) && settled(&b) {
                Some((a.clone(), b.clone()))
            } else if single(&b) && settled(&a) {
                Some((b.clone(), a.clone()))
            } else {
                // (x-1)B_n(x)=x^{n+1}-1 は、B_n(x) について解く
                solved_for_one(&bin(BinOp::Sub, a.clone(), b.clone()), &v)
            };
            if let Some((Expr::Apply { name, args, .. }, e)) = closed {
                let j = decoded(&name)?;
                let own = &me.names[j];
                // 数の数列の一般項は、点を描く今までの道が答える
                let numbers = !own.called && own.args == 0 && !me.by_cases() && !me.strict(j, first + 1).is_some_and(|v| matches!(v, Val::Many(..)));
                if !started || numbers || args[0] != Expr::Num(0.0) || args[1] != Expr::Var(v.clone()) {
                    return None;
                }
                let names: Option<Vec<String>> = args[2..].iter().map(|a| if let Expr::Var(n) = a { Some(n.clone()) } else { None }).collect();
                if let Err(why) = tried(me, first + 8)? {
                    return verdict(false, format!("反例: {why}"));
                }
                let r = me.rules[j].clone()?;
                // 引数が数の U_n(1) は、決まりの中の段も同じ引数のときだけ、その点だけの漸化式になる
                let (names, slots) = match names {
                    Some(n) => (n, System::slots(&r.args)),
                    None => {
                        let same = Cell::new(true);
                        r.body.rewrite(&|x| {
                            if let Expr::Apply { name, args, .. } = x {
                                let own = decoded(name).is_none() || args[0] == Expr::Num(0.0) && args[2..].iter().zip(&r.args).all(|(a, v)| *a == Expr::Var(v.clone()));
                                same.set(same.get() && own);
                            }
                            None
                        });
                        let moving = !bound_letters(&r.body).is_empty();
                        (same.get() && !moving).then_some(())?;
                        let at: Vec<Val> = args[2..].iter().map(|a| me.value(a, &Env::default()).filter(|v| v.letters().is_empty())).collect::<Option<_>>()?;
                        (Vec::new(), Env(r.args.iter().cloned().zip(at).collect()))
                    }
                };
                let back = me.calls(&r.body).iter().map(|(_, i)| ahead(i, &r.var)).collect::<Option<Vec<_>>>()?;
                let least = back.into_iter().min()?;
                let back = r.shift - least;
                // 使う番号が ν から始まるように進めて比べる（A^{n-1}・(n-1)! を作らない）
                let ahead = letter(INDEX).add(&constant(Rat::from(-least)))?;
                *me.mode.borrow_mut() = Some(Mode::Closed(j, v.clone(), names, Box::new(e)));
                let held = [true, false].into_iter().any(|left| {
                    me.left.set(left);
                    (|| {
                        let next = me.value(&r.body, &slots.with(&r.var, Val::One(ahead.clone())))?;
                        next.same(&me.general(j, r.shift - least)?)
                    })() == Some(true)
                });
                *me.mode.borrow_mut() = None;
                if !held || tried(me, first + 2 + back + me.settled.get().max(6))? != Ok(true) {
                    return None;
                }
                // f(x)=f(x-1)+1, f(0)=0 の x が実数なら、整数の間の値は決まらない
                if me.names[j].called && !matches!(v.as_str(), "n" | "k" | "m" | "i" | "j" | "l" | "N" | "M" | "K" | OWN_I) {
                    return None;
                }
                let shown = if v == OWN_I { "i".into() } else { crate::expand::screen_name(&v) };
                return verdict(true, format!("始めの {} で合い、書いた式は決まりの式を満たします（{shown} についての帰納法）", me.told(j, &first)));
            }
            // 番号の違う項どうしの等式
            let places: Vec<i64> = all.iter().map(|(_, i)| ahead(i, &v)).collect::<Option<_>>()?;
            let low = *places.iter().min()?;
            (places.iter().max()? - low <= 12).then_some(())?;
            if started {
                if let Err(why) = tried(me, first + 8)? {
                    return verdict(false, format!("反例: {why}"));
                }
            }
            // 始めの値が無ければ、項は数と読む
            me.numbers_only.set(!started);
            for j in 0..me.names.len() {
                if let Some(Val::Many(r, c, _)) = (0..3).find_map(|k| me.strict(j, first + k)) {
                    me.shapes.borrow_mut().insert(j, (r, c));
                }
            }
            *me.mode.borrow_mut() = Some(Mode::Relative(low));
            let env = Env::default().with(&v, Val::One(letter(INDEX)));
            let (p, q) = (me.value(&a, &env), me.value(&b, &env));
            *me.mode.borrow_mut() = None;
            let (p, q) = (p?, q?);
            if p.same(&q)? {
                if me.by_cases() && tried(me, first + 8 + me.settled.get())? != Ok(true) {
                    return None;
                }
                return verdict(true, format!("決まりの式を使って番号をそろえると、どの番号でも両辺が同じになります（{from}）"));
            }
            // 始めの値が自由なら、項に数を入れて違いを見せる
            (!started && me.given.is_empty() && !me.by_cases()).then_some(())?;
            let shown = |n: &str| -> Option<String> {
                let (j, at) = n.split_once("@ν")?;
                let j = usize::from(j.bytes().next()? - b'a');
                let at: i64 = at.parse().ok()?;
                let base = crate::expand::screen_name(&v);
                Some(me.told(j, &if at == 0 { base } else if at > 0 { format!("({base} + {at})") } else { format!("({base} − {})", -at) }))
            };
            let names: Vec<String> = p.letters().into_iter().chain(q.letters()).collect::<BTreeSet<_>>().into_iter().collect();
            names.iter().all(|n| n == INDEX || shown(n).is_some()).then_some(())?;
            let why = (0..6i64).find_map(|s| {
                let at = |n: &str| names.iter().position(|m| m == n).map(|k| Rat::from((k as i64 * 2 + s) % 7 + 1));
                let of = |v: &Val| v.each(&|f| Some(constant(f.eval(&at)?)));
                let (x, y) = (of(&p)?, of(&q)?);
                (x.same(&y) == Some(false)).then(|| {
                    let list = names.iter().filter_map(|n| Some(format!("{} = {}", if n == INDEX { crate::expand::screen_name(&v) } else { shown(n)? }, at(n)?))).collect::<Vec<_>>().join("、");
                    format!("始めの値が決まっていないので、{list} と選べて、左辺 {}・右辺 {}", x.shown(), y.shown())
                })
            })?;
            verdict(false, format!("反例: {why}"))
        }
        _ => None,
    }
}

/// 番号 `v` の項が 1 種類だけの等式 `gap`=0 を、その項について解く（項・式）
fn solved_for_one(gap: &Expr, v: &str) -> Option<(Expr, Expr)> {
    let found = RefCell::new(Vec::new());
    gap.rewrite(&|x| {
        if let Expr::Apply { name, args, .. } = x {
            if decoded(name).is_some() && args.get(1).is_some_and(|i| i.uses_var(v)) && !found.borrow().contains(x) {
                found.borrow_mut().push(x.clone());
            }
        }
        None
    });
    let [term] = &found.into_inner()[..] else { return None };
    let (c, rest) = linear(gap, term)?;
    Some((term.clone(), Expr::Neg(Box::new(bin(BinOp::Div, rest, c)))))
}

/// Σ・∏・∫ の文字
fn bound_letters(e: &Expr) -> Vec<String> {
    let out = RefCell::new(Vec::new());
    e.rewrite(&|x| {
        if let Expr::Binder { var, .. } = x {
            out.borrow_mut().push(var.clone());
        }
        None
    });
    out.into_inner()
}

impl System<'_> {
    /// 始めの値から進めた項だけで決まる値
    fn strictly(&self, e: &Expr) -> Option<Val> {
        // Σ の中の項も、小さい番号から順に
        if !bound_letters(e).is_empty() {
            let low = self.low().unwrap_or(0).min(0);
            (low..32).for_each(|k| (0..self.names.len()).for_each(|j| drop(self.strict(j, k))));
        }
        (self.low().is_some() || self.by_cases()).then(|| self.value(e, &Env::default()))?
    }
}

/// 読まない行: 量化・極限・集合・大小・条件の並び
fn plain_row(t: &str) -> bool {
    !t.is_empty() && !t.contains(['⇒', '⇔', '⦃', '∈', '∀', '∃', '<', '>', '≤', '≥', '≠', '∞', '…', '∼', ':', '∘']) && outside(t, |c| c == ';').is_empty() && t.split('@').skip(1).all(|w| ["sum(", "prod(", "int("].iter().any(|h| w.starts_with(h)))
}

/// くり返しの合成 $f^{n+1}(x)=f(f^n(x))$ の行があれば、$f^k(x)$ を関数の列の書き方にした行と一覧
fn iterates(t: &str, sheet: &Sheet) -> Option<(String, Vec<String>)> {
    let f = sheet.others.iter().filter(|l| l.trim() != t).find_map(|l| {
        let tight: String = l.chars().filter(|c| !c.is_whitespace()).collect();
        let f = tight.chars().next().filter(char::is_ascii_alphabetic)?;
        let (v, rest) = tight[1..].strip_prefix("^(")?.split_once(")(")?;
        let (x, _) = rest.split_once(")=")?;
        let letter = |t: &str| t.len() == 1 && t.starts_with(|c: char| c.is_ascii_lowercase());
        let (n, before) = match v.strip_suffix("+1") { Some(n) => (n, n.to_string()), None => (v, format!("{v}-1")) };
        let forms = [format!("{f}^({v})({x})={f}({f}^({before})({x}))"), format!("{f}^({v})({x})={f}^({before})({f}({x}))")];
        (letter(n) && letter(x) && forms.contains(&tight)).then_some(f)
    })?;
    let head = format!("{{{ITERATE}{f}}}_");
    let spelled = |l: &str| -> String {
        let (mut out, mut from) = (String::new(), 0);
        while let Some(k) = l[from..].find(&format!("{f}^(")).map(|k| k + from) {
            let end = crate::views::set_of_sets::matching(&l[k + 2..]).map(|e| k + 2 + e);
            let own = !l[..k].ends_with(|c: char| c.is_ascii_alphabetic() || matches!(c, '_' | '{' | '@'));
            out += &l[from..k];
            match end.filter(|e| own && l[e + 1..].trim_start().starts_with('(')) {
                Some(e) => {
                    out += &format!("{head}{}", &l[k + 2..=e]);
                    from = e + 1 + (l[e + 1..].len() - l[e + 1..].trim_start().len());
                }
                None => {
                    out += &l[k..k + 3];
                    from = k + 3;
                }
            }
        }
        out + &l[from..]
    };
    let lines = sheet.others.iter().filter(|l| l.trim() != t).map(|l| spelled(l.trim())).chain([format!("{head}0(x)=x")]).collect();
    Some((spelled(t), lines)).filter(|(s, _)| s != t)
}

/// [`iterates`] の列の名前の頭
const ITERATE: &str = "iter";

fn told(t: &str, sheet: &Sheet) -> Option<String> {
    plain_row(t).then_some(())?;
    if let Some((now, lines)) = iterates(t, sheet) {
        return followed(&now, &Sheet::new(sheet.params, &lines, std::slice::from_ref(&now)));
    }
    followed(t, sheet)
}

fn followed(t: &str, sheet: &Sheet) -> Option<String> {
    let mut me = System::new(t, sheet)?;
    let out = match sides(t) {
        Some((l, r)) => {
            // y=F_2(x)・名前を決める行は、図と定義
            let defines = crate::views::set_of_sets::name_of(l).is_some_and(|n| !me.names.iter().any(|m| !m.called && crate::expand::split_subscript(&n).is_some_and(|(b, _)| b == m.base))) || crate::derivatives::functions(&[t.to_string()]).keys().any(|n| !me.own.contains(n) && !me.names.iter().any(|m| !m.called && crate::expand::split_subscript(n).is_some_and(|(b, _)| b == m.base)));
            if defines {
                return None;
            }
            // 関数の段を決める行 F_3(x)=… は、図を描いて真偽を添える（[`staged`]）
            if Scan::new(t).and_then(|s| head(&s)).is_some_and(|(h, _)| h.var.is_none() && !h.args.is_empty() && !h.base.starts_with(ITERATE)) {
                let claim = me.parsed(r, false).is_some_and(|e| !me.calls(&e).is_empty());
                // 値の決まっていない文字・虚数単位の入った段は、図にならない
                let drawn = me.undrawn(t);
                if !claim && !drawn {
                    return None;
                }
            }
            // 数の項を書いた行 a_6=1/7 は、スライダーの行でもある（今までの道が、真偽を添えて値にする）
            if let Some((h, _)) = Scan::new(t).and_then(|s| head(&s)).filter(|(h, _)| h.var.is_none() && h.args.is_empty() && !h.called && !me.turned) {
                let j = me.names.iter().position(|n| n.base == h.base && !n.called);
                let claim = me.parsed(r, false).is_some_and(|e| !me.calls(&e).is_empty());
                // 点・行列、値の決まっていない文字の入った項、負の番号から始まる列は、今までの道では比べられない
                let beyond = me.given.keys().any(|k| k.1 < 0) || me.undrawn(t) || j.and_then(|j| me.strict(j, h.at)).is_some_and(|v| matches!(v, Val::Many(..)) || !v.letters().is_empty());
                if !claim && !beyond {
                    return None;
                }
            }
            let v = judged(&mut me, l, r, true)?;
            answer(Answer { kind: format!("{}。{}", if v.truth { "成り立つ（真）" } else { "成り立たない（偽）" }, v.why), latex: String::new() })
        }
        None => {
            outside(t, |c| "=,".contains(c)).is_empty().then_some(())?;
            // 値の行: 今までの道が読めない、引数で書いた決まりと、座標の名前の段
            let e = me.parsed(t, false)?;
            let hard = me.names.iter().any(|n| n.called || n.args > 0 && crate::equation::coord_index(&n.base).is_some());
            (hard && !me.calls(&e).is_empty()).then_some(())?;
            for (j, i) in me.calls(&e) {
                if let Some(k) = me.value(&i, &Env::default()).and_then(Val::one).and_then(|f| whole(&plain(&f)?)) {
                    me.strict(j, k);
                }
            }
            let r = plain(&me.strictly(&e)?.one()?)?;
            if r.is_int() { r.to_string() } else { format!("(({})/({}))", r.numerator(), r.denominator()) }
        }
    };
    let names = me.used.borrow().iter().map(|n| n.strip_prefix(ITERATE).filter(|f| f.len() == 1).unwrap_or(n).to_string()).collect();
    crate::derivatives::remember(names);
    Some(out)
}

pub(crate) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    let t = line.trim();
    let (_, out) = within(WORK, || told(t, sheet));
    // 決まりの行は、全部読めている
    let known = |l: &str| Scan::new(l).is_some_and(|s| head(&s).is_some()) || l.contains("_(") || iterates(t, sheet).is_some() && l.contains("^(");
    Ok(guarded(out, t, sheet, &known))
}

/// 段を決める行 `F_3(x)=…` が、決まりの式から作った段と同じか（同じ・違いの例）。決められなければ None。
/// $T_2(x)=0$・$T_3(x)=T_2(x)$ は x を求める方程式なので、違っても真偽を言わない（真偽が None）
pub(super) fn staged(line: &str, sheet: &Sheet) -> Option<(Option<bool>, String)> {
    let t = line.trim();
    plain_row(t).then_some(())?;
    let (l, r) = sides(t)?;
    within(WORK, || {
        let mut me = System::new(t, sheet)?;
        // 始めの値から決まる段だけ
        let (h, _) = head(&Scan::new(t)?)?;
        let j = me.names.iter().position(|n| n.base == h.base && !n.called)?;
        (h.var.is_none() && me.strict(j, h.at).is_some()).then_some(())?;
        let stage = me.strict(j, h.at)?;
        let right = me.parsed(r, false)?;
        let solves = !stage.letters().is_empty() && (!h.args.iter().any(|a| right.uses_var(a)) || !me.calls(&right).is_empty());
        if solves {
            let same = me.strictly(&right).and_then(|q| me.strictly(&me.parsed(l, false)?)?.same(&q)) == Some(true);
            return Some((same.then_some(true), String::new()));
        }
        judged(&mut me, l, r, true).map(|v| (Some(v.truth), v.why))
    }).1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eval::Params;

    fn says(rows: &[&str], own: &str) -> Option<String> {
        let others: Vec<String> = rows.iter().map(|r| r.to_string()).collect();
        let params = Params::new();
        let sheet = Sheet::new(&params, &others, &[own.to_string()]);
        told(own, &sheet).map(|t| crate::derivatives::answered(&t).map_or(t, |a| a.kind))
    }

    fn truth(rows: &[&str], own: &str) -> Option<bool> {
        says(rows, own).map(|t| t.starts_with("成り立つ（真）"))
    }

    const FACTORIALS: &[&str] = &["f(n)= @cases(1, n=0; nf(n-1), n>0)"];

    #[test]
    fn rules_by_cases_are_followed() {
        assert_eq!(truth(FACTORIALS, "f(4)=24"), Some(true));
        assert_eq!(truth(FACTORIALS, "f(4)=25"), Some(false));
        assert_eq!(truth(FACTORIALS, "f(n)=n!"), Some(true));
        assert_eq!(truth(FACTORIALS, "f(n)=2^(n)"), Some(false));
        assert_eq!(says(&["f(n)= @cases(n, n<=1; f(n-1)+f(n-2), n>=2)"], "f(30)").as_deref(), Some("832040"));
    }

    /// 仕事の量は、番号の数に比例する（2 つに分かれる決まりを開くと、番号ごとに 1.6 倍になる）
    #[test]
    fn work_grows_with_the_index_only() {
        let rows: Vec<String> = vec!["f(n)= @cases(n, n<=1; f(n-1)+f(n-2), n>=2)".into()];
        let params = Params::new();
        let sheet = Sheet::new(&params, &rows, &["f(90)".to_string()]);
        let me = System::new("f(90)", &sheet).unwrap();
        assert!(me.strict(0, 90).is_some());
        assert!(me.memo.borrow().len() <= 100, "{}", me.memo.borrow().len());
        let (spent, _) = within(2_000, || me.strict(0, 90));
        assert!(!spent);
    }

    #[test]
    fn rules_without_a_start_say_only_what_every_start_gives() {
        let f = &["F_(k)(x)=F_(k-1)(x)+k"];
        assert_eq!(truth(f, "F_3(x)-F_2(x)=3"), Some(true));
        assert_eq!(truth(f, "F_3(x)-F_2(x)=4"), Some(false));
        assert_eq!(truth(f, "F_3(x)-F_2(x)=x"), None);
        let swap = &["a_(n+1)=b_(n)", "b_(n+1)=a_(n)"];
        assert_eq!(truth(swap, "a_(n+2)=a_(n)"), Some(true));
        assert_eq!(truth(swap, "a_(n+2)=b_(n)"), Some(false));
        assert_eq!(truth(swap, "a_7=b_0"), Some(true));
        assert_eq!(truth(swap, "a_7=2"), None);
    }

    #[test]
    fn definitions_that_never_settle_stop() {
        for rows in [&["f(x)=f(x)+1"][..], &["f(x)=f(f(x))"], &["f(x)=g(x)", "g(x)=f(x)+1"], &["f(n)=f(n+1)+f(n+2)"], &["f(n)=f(2n)"], &["f(n)= @cases(f(n+1), n>0; f(n-1), n<=0)"]] {
            assert_eq!(says(rows, "f(3)"), None, "{rows:?}");
            assert_eq!(truth(rows, "f(3)=1"), None, "{rows:?}");
        }
    }

    #[test]
    fn iterated_compositions() {
        let f = &["f(x)=x+2", "f^(n+1)(x)=f(f^(n)(x))"];
        assert_eq!(truth(f, "f^(3)(x)=x+6"), Some(true));
        assert_eq!(truth(f, "f^(3)(x)=x+7"), Some(false));
        assert_eq!(truth(f, "f^(n)(x)=x+2n"), Some(true));
        assert_eq!(truth(&["g(t)=3t", "g^(k)(t)=g^(k-1)(g(t))"], "g^(k)(t)=3^(k)t"), Some(true));
    }

    #[test]
    fn stages_of_functions_and_points() {
        let f = &["f_0(x)=1", "f_(n+1)(x)= @int(t,0,x)(f_(n)(t))"];
        assert_eq!(truth(f, "f_(n)(x)=((x^(n))/(n!))"), Some(true));
        assert_eq!(truth(f, "f_(n)(x)=((x^(n))/(n))"), Some(false));
        let x = &["A= ⟦1,1;0,1⟧", "X_0= ⟦1;2⟧", "X_(k+1)=AX_(k)"];
        assert_eq!(truth(x, "X_(k)=A^(k)X_0"), Some(true));
        assert_eq!(truth(x, "X_(k)=A^(k+1)X_0"), Some(false));
        assert_eq!(truth(&[x[0], x[1], "X_(n)=AX_(n-1)"], "X_(n)=A^(n)X_0"), Some(true));
        assert_eq!(truth(x, "X_3= ⟦7;2⟧"), Some(true));
        assert_eq!(truth(x, "X_(k+2)=A^(2)X_(k)"), Some(true));
        assert_eq!(truth(x, "X_(k+2)=A^(3)X_(k)"), Some(false));
        let u = &["U_0(x)=1", "U_1(x)=2x", "U_(n+1)(x)=2xU_(n)(x)-U_(n-1)(x)"];
        assert_eq!(truth(u, "U_(n)(1)=n+1"), Some(true));
        assert_eq!(truth(u, "U_(n)(1)=n+2"), Some(false));
        // x を求める方程式は、偽と言わない
        assert_eq!(truth(u, "U_2(x)+U_1(x)=0"), None);
        let b = &["B_0(x)=1", "B_(n)(x)=xB_(n-1)(x)+1"];
        assert_eq!(truth(b, "(x-1)B_(n)(x)=x^(n+1)-1"), Some(true));
        let others: Vec<String> = ["P_0(x)=1", "P_1(x)=x", "(n+1)P_(n+1)(x)=(2n+1)xP_(n)(x)-nP_(n-1)(x)"].map(String::from).to_vec();
        let params = Params::new();
        let of = |own: &str| staged(own, &Sheet::new(&params, &others, &[own.to_string()])).and_then(|v| v.0);
        assert_eq!(of("P_2(x)=((3x^(2)-1)/(2))"), Some(true));
        assert_eq!(of("P_2(x)=((3x^(2)+1)/(2))"), Some(false));
        assert_eq!(of("P_2(x)=0"), None);
        // 実数の引数では、整数の間の値は決まらない
        assert_eq!(truth(&["f(0)=0", "f(x)=f(x-1)+1"], "f(x)=x"), None);
        assert_eq!(truth(&["f(0)=0", "f(n)=f(n-1)+1"], "f(n)=n"), Some(true));
    }
}
