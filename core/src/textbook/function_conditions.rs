//! 式を決めていない関数についての等式を条件にした主張: $f(x+y)=f(x)+f(y)$ の下の $f(0)=0$・$f(-x)=-f(x)$、$f(f(x))=x$ の下の $f'(f(x))f'(x)=1$、
//! $P(x)=(x-a)Q(x)+R$ の下の $P(a)=R$、$f(x+2)=f(x)$・$\int_0^2f=3$ の下の $\int_0^6f=9$。
//!
//! 1. 関数の値・導関数・原始関数の値 $f^{(k)}(\text{式})$ を、1 つずつ文字に置く（$\int_a^bf=F(b)-F(a)$）
//! 2. 条件の等式の $x,y$ に、0・1・主張に出る引数とその差などを入れた等式を並べる。導関数のある主張には条件を微分した等式、積分のある主張には条件を積分した等式も
//! 3. 主張の左右の差が、並べた等式の有理数倍の和になれば真。条件の下で差が 0 でない数・$x$ の多項式になれば偽
//! 4. 差に $f$ の値が残るときは、条件を満たす具体的な関数（$s$・$2^s$ など。条件は式の計算で確かめる）で反例を探す
//!
//! 値 1 つを決める行 $f(1)=2$ は、次の行の条件かもしれないので、条件から出るか・条件と両立しないときだけ答える。
//! $f(xy)=f(x)+f(y)$ のように引数に積や商のある条件には、0 と負の数を入れない（定義域が正の数かもしれない）

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use super::chance::poly::{Frac, Key, Poly};
use super::{Read, Sheet};
use crate::derivatives::{answer, answered, Answer};
use crate::exact::num::{rat_of_literal, Rat};
use crate::generic::Scan;
use crate::parser::{parse_with, BinOp, Constant, Expr, Tok};
use crate::views::set_of_sets::{bare, matching, split};

/// 式を決めていない関数の名前
const NAMES: [&str; 12] = ["f", "g", "h", "F", "G", "H", "P", "Q", "R", "phi", "varphi", "psi"];
/// 条件の等式で「どの値でも」と読む文字
const MOVING: [&str; 8] = ["x", "y", "z", "s", "t", "u", "v", "w"];
/// 時間の守り: 入れる回数・並べる等式・文字に置く値
const ROUNDS: usize = 6;
const EQUATIONS: usize = 220;
const VALUES: usize = 70;

fn rat(n: i64) -> Rat {
    Rat::from(n)
}

fn zero() -> Poly {
    Poly::num(Rat::ZERO)
}

fn constant(p: &Poly) -> Option<Rat> {
    match p.0.len() {
        0 => Some(Rat::ZERO),
        1 => p.0.iter().next().filter(|(k, _)| k.is_empty()).map(|(_, c)| c.clone()),
        _ => None,
    }
}

/// 約分した分数式（共通の文字と、分母の係数）
fn neat(f: Frac) -> Option<Frac> {
    let Frac(mut p, mut q) = f;
    if q.is_zero() {
        return None;
    }
    if p.is_zero() {
        return Some(Frac::of(p));
    }
    // 分母が分子を割り切る簡単な形（同じ式の倍数）
    let lead = |p: &Poly| p.0.iter().next_back().map(|(_, c)| c.clone());
    let (a, b) = (lead(&p)?, lead(&q)?);
    if p.scale(&(Rat::ONE / a.clone())) == q.scale(&(Rat::ONE / b.clone())) {
        return Some(Frac::of(Poly::num(a / b)));
    }
    for n in q.letters() {
        let least = |p: &Poly| p.0.keys().map(|k| k.get(&n).copied().unwrap_or(0)).min().unwrap_or(0);
        let by = least(&p).min(least(&q));
        if by > 0 {
            let less = |p: &Poly| {
                Poly(p.0.iter().map(|(k, c)| {
                    let mut k = k.clone();
                    let e = k.remove(&n).unwrap_or(0) - by;
                    if e > 0 {
                        k.insert(n.clone(), e);
                    }
                    (k, c.clone())
                }).collect())
            };
            (p, q) = (less(&p), less(&q));
        }
    }
    let c = Rat::ONE / lead(&q)?;
    Some(Frac(p.scale(&c), q.scale(&c)))
}

/// 関数の値 $f^{(k)}(a)$（k = −1 は原始関数）
#[derive(Clone, Debug)]
struct Value {
    f: String,
    k: i32,
    at: Frac,
}

/// 文字に置いた値の表
#[derive(Default)]
struct Table {
    values: RefCell<Vec<Value>>,
    /// 条件の行で決まった値 $f(1)=2$
    known: RefCell<BTreeMap<String, Poly>>,
}

fn index(n: &str) -> Option<usize> {
    n.strip_prefix('#')?.parse().ok()
}

impl Table {
    fn get(&self, n: &str) -> Option<Value> {
        self.values.borrow().get(index(n)?).cloned()
    }

    fn value(&self, f: &str, k: i32, at: Frac) -> Option<Poly> {
        let at = neat(at)?;
        let mut all = self.values.borrow_mut();
        let j = match all.iter().position(|v| v.f == f && v.k == k && v.at.0 == at.0 && v.at.1 == at.1) {
            Some(j) => j,
            None => {
                all.push(Value { f: f.into(), k, at });
                all.len() - 1
            }
        };
        let n = format!("#{j}");
        Some(self.known.borrow().get(&n).cloned().unwrap_or_else(|| Poly::var(&n)))
    }

    /// 文字と、値の引数の中の文字に式を入れる
    fn put(&self, p: &Poly, by: &dyn Fn(&str) -> Option<Frac>) -> Option<Frac> {
        let mut out = Frac::of(zero());
        for (k, c) in &p.0 {
            let mut t = Frac::of(Poly::num(c.clone()));
            for (n, e) in k {
                let v = match self.get(n) {
                    Some(v) => {
                        let at = self.put_frac(&v.at, by)?;
                        Frac::of(self.value(&v.f, v.k, at)?)
                    }
                    None => by(n).unwrap_or_else(|| Frac::of(Poly::var(n))),
                };
                t = t.mul(&v.pow(*e)?)?;
            }
            out = neat(out.add(&t)?)?;
        }
        Some(out)
    }

    fn put_frac(&self, f: &Frac, by: &dyn Fn(&str) -> Option<Frac>) -> Option<Frac> {
        let (p, q) = (self.put(&f.0, by)?, self.put(&f.1, by)?);
        if q.0.is_zero() {
            return None;
        }
        neat(p.div(&q)?)
    }

    /// 文字 x を含むか（値の引数の中も）
    fn has(&self, p: &Poly, x: &str) -> bool {
        p.letters().iter().any(|n| n == x || self.get(n).is_some_and(|v| self.has(&v.at.0, x) || self.has(&v.at.1, x)))
    }

    /// x で微分する
    fn slope(&self, p: &Poly, x: &str) -> Option<Poly> {
        let mut out = zero();
        for (k, c) in &p.0 {
            for (n, e) in k {
                let inner = if n == x {
                    Poly::num(Rat::ONE)
                } else if let Some(v) = self.get(n) {
                    if self.has(&v.at.1, x) {
                        return None;
                    }
                    let d = self.slope(&v.at.0, x)?;
                    if d.is_zero() {
                        continue;
                    }
                    let by = Rat::ONE / constant(&v.at.1)?;
                    self.value(&v.f, v.k + 1, v.at.clone())?.mul(&d)?.scale(&by)
                } else {
                    continue;
                };
                let mut rest = k.clone();
                if *e > 1 {
                    rest.insert(n.clone(), e - 1);
                } else {
                    rest.remove(n);
                }
                out = out.add(&Poly(BTreeMap::from([(rest, c.clone() * rat(i64::from(*e)))])).mul(&inner)?);
            }
        }
        Some(out)
    }

    /// $\int_a^bp\,dv$。$f(\alpha v+\beta)$ の 1 次の和と、v の多項式だけ
    fn integral(&self, p: &Poly, v: &str, a: &Frac, b: &Frac) -> Option<Poly> {
        let mut out = zero();
        for (k, c) in &p.0 {
            let moving: Vec<&String> = k.keys().filter(|n| *n != v && self.has(&Poly::var(n), v)).collect();
            let power = k.get(v).copied().unwrap_or(0);
            let rest = Poly(BTreeMap::from([(k.iter().filter(|(n, _)| *n != v && !moving.contains(n)).map(|(n, e)| (n.clone(), *e)).collect::<Key>(), c.clone())]));
            let whole = match moving.as_slice() {
                [] => {
                    let at = |x: &Frac| -> Option<Poly> {
                        let x = x.pow(power + 1)?;
                        Some(x.0.scale(&(Rat::ONE / constant(&x.1)?)))
                    };
                    at(b)?.sub(&at(a)?).scale(&(Rat::ONE / rat(i64::from(power) + 1)))
                }
                [n] if k[*n] == 1 && power == 0 => {
                    let f = self.get(n)?;
                    let (slope, _) = linear(&f.at.0, v)?;
                    let slope = constant(&slope)? / constant(&f.at.1)?;
                    let at = |x: &Frac| {
                        let at = self.put_frac(&f.at, &|n| (n == v).then(|| x.clone()))?;
                        self.value(&f.f, f.k - 1, at)
                    };
                    at(b)?.sub(&at(a)?).scale(&(Rat::ONE / slope))
                }
                _ => return None,
            };
            out = out.add(&rest.mul(&whole)?);
        }
        Some(out)
    }

    /// 画面に書く形
    fn text(&self, p: &Poly) -> String {
        let name = |n: &str| match self.get(n) {
            Some(v) => {
                let at = if v.at.1 == Poly::num(Rat::ONE) { self.text(&v.at.0) } else { format!("({})/({})", self.text(&v.at.0), self.text(&v.at.1)) };
                format!("{}{}({at})", crate::expand::screen_name(&v.f), "′".repeat(v.k.max(0) as usize))
            }
            None => crate::expand::screen_name(n),
        };
        let digits = |n: u32| n.to_string().chars().map(|c| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(c.to_digit(10).unwrap_or(0) as usize).unwrap_or('⁰')).collect::<String>();
        let mut terms: Vec<(&Key, &Rat)> = p.0.iter().collect();
        terms.sort_by_key(|(k, _)| std::cmp::Reverse(k.values().sum::<u32>()));
        let mut out = String::new();
        for (k, c) in terms {
            let minus = *c < Rat::ZERO;
            let size = if minus { -c.clone() } else { c.clone() };
            let body: String = k.iter().map(|(n, e)| if *e == 1 { name(n) } else { format!("{}{}", name(n), digits(*e)) }).collect();
            out += match (out.is_empty(), minus) {
                (true, false) => "",
                (true, true) => "−",
                (false, false) => " + ",
                (false, true) => " − ",
            };
            let number = size.to_string();
            out += &match (body.is_empty(), size == Rat::ONE) {
                (true, _) => number,
                (false, true) => body,
                (false, false) if number.contains('/') => format!("({number}){body}"),
                _ => format!("{number}{body}"),
            };
        }
        if out.is_empty() { "0".into() } else { out }
    }
}

/// $p=c\,x+r$ の (c, r)（c は 0 でない）
fn linear(p: &Poly, x: &str) -> Option<(Poly, Poly)> {
    let (mut c, mut r) = (zero(), zero());
    for (key, v) in &p.0 {
        let one = Poly(BTreeMap::from([(key.iter().filter(|(m, _)| *m != x).map(|(m, e)| (m.clone(), *e)).collect(), v.clone())]));
        match key.get(x).copied().unwrap_or(0) {
            0 => r = r.add(&one),
            1 => c = c.add(&one),
            _ => return None,
        }
    }
    (!c.is_zero()).then_some((c, r))
}

/// 式を、値を文字に置いた分数式に
struct Reader<'a> {
    table: &'a Table,
    names: &'a [String],
    sheet: &'a Sheet<'a>,
    /// 分母に出た式（0 でない）
    dens: RefCell<Vec<Poly>>,
}

impl Reader<'_> {
    fn read(&self, e: &Expr) -> Option<Frac> {
        Some(match e {
            Expr::Num(v) => Frac::of(Poly::num(rat_of_literal(*v)?)),
            Expr::Const(Constant::Pi) => Frac::of(Poly::var("pi")),
            Expr::Var(n) => {
                let plain = (n.chars().count() == 1 || super::given_equations::letter(n)) && !matches!(n.as_str(), "e" | "i");
                (plain && !self.sheet.applies(n) && !self.names.contains(n) && !self.sheet.params.contains_key(n)).then_some(())?;
                Frac::of(Poly::var(n))
            }
            Expr::Neg(a) => self.read(a)?.neg(),
            Expr::Bin(BinOp::Add, a, b) => neat(self.read(a)?.add(&self.read(b)?)?)?,
            Expr::Bin(BinOp::Sub, a, b) => neat(self.read(a)?.sub(&self.read(b)?)?)?,
            Expr::Bin(BinOp::Mul, a, b) => neat(self.read(a)?.mul(&self.read(b)?)?)?,
            Expr::Bin(BinOp::Div, a, b) => {
                let d = self.read(b)?;
                if constant(&d.0).is_none() {
                    self.dens.borrow_mut().push(d.0.clone());
                }
                neat(self.read(a)?.div(&d)?)?
            }
            Expr::Bin(BinOp::Pow, a, b) => {
                let n = self.read(b)?;
                let n: i64 = crate::exact::num::as_int(&(constant(&n.0)? / constant(&n.1)?))?.try_into().ok()?;
                let a = self.read(a)?;
                if n < 0 && constant(&a.0).is_none() {
                    self.dens.borrow_mut().push(a.0.clone());
                }
                let p = a.pow(u32::try_from(n.unsigned_abs()).ok().filter(|n| *n <= 12)?)?;
                neat(if n < 0 { Frac::of(Poly::num(Rat::ONE)).div(&p)? } else { p })?
            }
            Expr::Apply { name, primes, args } => {
                let [at] = args.as_slice() else { return None };
                self.names.contains(name).then_some(())?;
                Frac::of(self.table.value(name, i32::from(*primes), self.read(at)?)?)
            }
            Expr::Binder { op, var, args, body } if op == "int" => {
                let [a, b] = args.as_slice() else { return None };
                let (a, b) = (self.read(a)?, self.read(b)?);
                let f = self.read(body)?;
                let by = Rat::ONE / constant(&f.1)?;
                Frac::of(self.table.integral(&f.0.scale(&by), var, &a, &b)?)
            }
            Expr::Binder { op, var, args, body } if op == "diff" => {
                let n = match args.as_slice() {
                    [] => 1,
                    [Expr::Num(n)] if *n >= 1.0 && *n <= 3.0 && n.fract() == 0.0 => *n as usize,
                    _ => return None,
                };
                let f = self.read(body)?;
                let by = Rat::ONE / constant(&f.1)?;
                Frac::of((0..n).try_fold(f.0.scale(&by), |p, _| self.table.slope(&p, var))?)
            }
            _ => return None,
        })
    }
}

/// 両辺の差の分子と、0 でない分母
#[derive(Clone)]
struct Gap {
    p: Poly,
    dens: Vec<Poly>,
}

/// 条件の等式: 動く文字と差
#[derive(Clone)]
struct Law {
    vars: Vec<String>,
    gap: Gap,
}

/// ∀ の頭を外す。範囲が実数の全体でなければ None
fn unheaded(row: &str) -> Option<(Vec<String>, &str)> {
    let (mut rest, mut vars) = (row.trim(), Vec::new());
    while let Some(r) = rest.strip_prefix("@forall") {
        let close = matching(r)?;
        let head = &r[1..close];
        let name = head.split('∈').next()?.trim();
        if head.contains(',') || head.contains('∈') && !head.ends_with("∈ℝ") {
            return None;
        }
        vars.push(crate::views::unwritten(name));
        rest = r.get(close + 1..)?.trim_start();
    }
    Some((vars, bare(rest)))
}

/// 括弧の前に書いた関数の名前
fn called(row: &str) -> Vec<String> {
    let Some(s) = Scan::new(row) else { return Vec::new() };
    let mut out: Vec<String> = (0..s.len_tokens()).filter_map(|k| match s.tok(k) {
        Some(Tok::Var(n)) if NAMES.contains(&n.as_str()) && s.tok(s.after_primes(k)) == Some(&Tok::LParen) => Some(n.clone()),
        _ => None,
    }).collect();
    out.sort();
    out.dedup();
    out
}

/// 有理数の上の、項を 1 つずつの成分と見た部分空間
#[derive(Default)]
struct Span {
    rows: BTreeMap<(usize, usize, Key), Poly>,
}

/// 先に消す順: 関数の値の多い項から
fn rank(k: &Key) -> (usize, usize, Key) {
    let values: u32 = k.iter().filter(|(n, _)| n.starts_with('#')).map(|(_, e)| *e).sum();
    (values as usize, k.values().sum::<u32>() as usize, k.clone())
}

impl Span {
    fn reduce(&self, p: &Poly) -> Poly {
        let mut p = p.clone();
        let mut below: Option<(usize, usize, Key)> = None;
        loop {
            let next = p.0.keys().map(rank).filter(|r| below.as_ref().is_none_or(|b| r < b)).max();
            let Some(top) = next else { return p };
            if let Some(row) = self.rows.get(&top) {
                let c = p.0[&top.2].clone();
                p = p.sub(&row.scale(&c));
            }
            below = Some(top);
        }
    }

    fn add(&mut self, p: &Poly) {
        let p = self.reduce(p);
        let Some(top) = p.0.keys().map(rank).max() else { return };
        let c = Rat::ONE / p.0[&top.2].clone();
        self.rows.insert(top, p.scale(&c));
    }

    /// 0 でない数があるか（等式どうしが両立しない）
    fn broken(&self) -> bool {
        self.rows.contains_key(&(0, 0, Key::new()))
    }
}

/// 主張の形
struct Claim {
    /// 「または」でつないだ等式（1 つのこともある）
    any: Vec<Gap>,
    /// 値 1 つを決める行 $f(1)=2$ か
    sets: bool,
    /// $f(x)=\dots$ の形か（条件を満たす関数の例かもしれないので、反例では偽と言わない）
    defines: bool,
}

struct World<'a> {
    table: &'a Table,
    laws: Vec<Law>,
    /// 文字の無い条件 $f(1)=2$
    facts: Vec<Gap>,
    /// 0 でない条件
    nonzero: Vec<Poly>,
    unread: bool,
    rows: usize,
}

pub(crate) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    let Some(found) = told(line.trim(), sheet) else { return Ok(None) };
    // 微分・対称・周期だけで決まる行は、反例の値まで書く今までの段が答える
    let sure = |t: &String| answered(t).is_some_and(|a| a.kind.contains("（真）") || a.kind.contains("（偽）"));
    let plain = crate::derivatives::plain_answer(line, sheet);
    // 満たす f もあれば満たさない f もある行は、f へのもう 1 つの条件（$f(-3)=f(3)$・$f^\prime(x)=f(x)$）
    let example = answered(&found).is_some_and(|a| a.kind.contains("反例: "));
    let value = |s: &str| single_value(s.trim().trim_start_matches('-').trim());
    let condition = || split(line, |c| c == '=').iter().all(|s| value(s)) || split(line, |c| c == '=').iter().any(|s| called(s).is_empty());
    Ok(if plain.as_ref().is_some_and(sure) || example && (plain.is_some() && condition() || differential(line)) { None } else { Some(found) })
}

/// $f'(x)=\dots f\dots$ の形の微分方程式か
fn differential(line: &str) -> bool {
    line.split_once('=').is_some_and(|(l, r)| {
        let l = l.trim();
        let name = l.split('\'').next().unwrap_or("").trim();
        l.contains('\'') && single_value(l) && called(r).iter().any(|n| n == name.trim_matches(['{', '}']))
    })
}

/// ほかの段が「f への条件です」とだけ答えた行を、条件の行から決められれば、その答えに
pub(crate) fn firmer(own: &str, sheet: &Sheet, found: Option<String>) -> Option<String> {
    let sure = found.as_ref().and_then(|t| answered(t)).is_some_and(|a| a.kind.contains("（真）") || a.kind.contains("（偽）"));
    if sure {
        return found;
    }
    read(own, sheet, &mut Vec::new()).ok().flatten().or(found)
}

fn told(own: &str, sheet: &Sheet) -> Option<String> {
    if own.contains(['⟦', '⦃', ';', '…', '∣', '⇔', '¬']) || own.contains("@exists") || !own.contains('=') {
        return None;
    }
    // 矢印で決めた写像 f: ℝ → ℝ, f(x) = x³ は、式を決めていない関数ではない
    if sheet.lines.iter().filter_map(|l| l.trim_start().strip_prefix("@arrow")).any(|l| l.split('=').next().is_some_and(|n| crate::generic::uses(own, n.trim()))) {
        return None;
    }
    // $(\forall x,y\ f(x+y)=f(x)+f(y))\Rightarrow f(0)=0$
    let end = sheet.lines.iter().position(|l| l.trim() == own).unwrap_or(sheet.lines.len());
    let mut lines: Vec<String> = sheet.lines[..end].iter().map(|l| l.trim().to_string()).filter(|l| l != own).collect();
    let (mut body, mut inside) = (own.to_string(), false);
    let arrow = split(own, |c| c == '⇒');
    if let [given, claim] = arrow.as_slice() {
        lines.extend(split(bare(given), |c| c == '∧').iter().map(|p| bare(p).to_string()));
        body = claim.to_string();
        inside = true;
    } else if arrow.len() > 2 {
        return None;
    }
    let (_, body) = unheaded(&body)?;
    // y=f(x) は図の行
    if split(body, |c| c == '=').iter().any(|s| matches!(s.trim(), "y" | "z" | "w" | "r")) {
        return None;
    }
    let mut names = called(body);
    // m=f(b)/b は m を決める行
    let naming = |l: &str| l.split_once('=').is_some_and(|(v, _)| matches!(crate::parser::parse(v), Ok(Expr::Var(v)) if !Scan::new(body).is_some_and(|s| s.names().contains(&v))));
    let found = |l: &str| !called(l).is_empty() && l.contains(['=', '≠']) && !naming(l);
    // 1 行で決めた関数 f:ℝ→ℝ, f(x)=x³ は、式から調べる今までの道で
    if lines.iter().any(|l| l.contains('→') && found(l) && called(l).iter().any(|n| l.trim_start().starts_with(&format!("{n}:")))) {
        return None;
    }
    if !lines.iter().any(|l| found(l)) {
        return None;
    }
    let letters = |t: &str| Scan::new(t).map(|s| s.names()).unwrap_or_default();
    // 元を並べた集合 $S=\{p,q,r\}$ の上の写像 $g(p)=u$ は、値の表で。$y=g(x)$ はグラフの行
    let members: Vec<String> = sheet.lines.iter().filter_map(|l| l.split_once('=')).map(|(_, b)| b.trim().trim_start_matches('(')).filter(|b| b.starts_with('⦃')).filter_map(Scan::new).flat_map(|s| s.names()).collect();
    let uses = |t: &str| Scan::new(t).is_some_and(|s| s.names().iter().any(|n| members.contains(n)));
    if !members.is_empty() && lines.iter().map(String::as_str).chain([body]).any(|l| !called(l).is_empty() && uses(l)) {
        return None;
    }
    if body.split_once('=').is_some_and(|(a, b)| matches!(a.trim(), "y" | "z") && !letters(b).iter().any(|n| n == a.trim())) {
        return None;
    }
    // 値の無い文字だけの主張 a+b=3 は、条件の行にその文字があるとき
    let mut linked: BTreeSet<String> = letters(body).into_iter().collect();
    let mut used = vec![false; lines.len()];
    while let Some(k) = (0..lines.len()).find(|&k| {
        let l = &lines[k];
        let same = letters(l).iter().any(|n| linked.contains(n) && (!MOVING.contains(&n.as_str())));
        !used[k] && found(l) && same
    }) {
        used[k] = true;
        names.extend(called(&lines[k]));
        linked.extend(letters(&lines[k]));
    }
    // 値の表 h(p)=q・h(q)=s の文字は、集合の元の名前。「どの s でも」と読まない
    let element = |l: &String| {
        let sides = split(l, |c| c == '=');
        let [a, b] = sides.as_slice() else { return false };
        [(a, b), (b, a)].iter().any(|(f, v)| {
            let inner = f.trim().split_once('(').map_or("", |p| p.1.trim_end_matches(')')).trim().to_string();
            inner.chars().all(char::is_alphanumeric) && single_value(f.trim()) && MOVING.contains(&v.trim()) && inner != v.trim()
        })
    };
    if lines.iter().zip(&used).any(|(l, u)| *u && element(l)) {
        return None;
    }
    names.sort();
    names.dedup();
    if names.is_empty() || names.iter().any(|n| sheet.params.contains_key(n)) {
        return None;
    }
    // ほかの行で決めた、この段の名前にない関数 $d(x)=\frac{f(2x)-f(x)}x$ は、文字の積 dx ではない
    let texts = || lines.iter().zip(&used).filter(|(_, u)| **u).map(|(l, _)| l.as_str()).chain([body]);
    if sheet.functions().keys().any(|n| !names.contains(n) && texts().any(|t| Scan::new(t).is_some_and(|s| s.uses(n).any(|k| s.tok(s.after_primes(k)) == Some(&Tok::LParen))))) {
        return None;
    }
    // 大文字の P は確率のこともある
    let table = Table::default();
    let mut world = World { table: &table, laws: Vec::new(), facts: Vec::new(), nonzero: Vec::new(), unread: false, rows: 0 };
    let reader = |dens: Vec<Poly>| Reader { table: &table, names: &names, sheet, dens: RefCell::new(dens) };
    let gap = |text: &str| -> Option<Gap> {
        let sides = split(text, |c| c == '=');
        let [l, r] = sides.as_slice() else { return None };
        let reader = reader(Vec::new());
        let read = |t: &str| reader.read(&parse_with(t, &names).ok()?);
        let d = neat(read(l)?.sub(&read(r)?)?)?;
        Some(Gap { p: d.0, dens: reader.dens.take() })
    };
    // 値を決める行を先に（$f(f(1))$ の中の $f(1)$ を 2 に）
    let mut later: Vec<(Vec<String>, String)> = Vec::new();
    for l in lines.iter().zip(&used).filter(|(_, u)| **u).map(|(l, _)| l) {
        world.rows += 1;
        let Some((vars, text)) = unheaded(l) else {
            world.unread = true;
            continue;
        };
        let sides = split(text, |c| c == '=');
        // $f(0)\ne0$
        if let [a, b] = split(text, |c| c == '≠').as_slice() {
            match gap(&format!("({a})=({b})")) {
                Some(g) if g.dens.is_empty() => world.nonzero.push(g.p),
                _ => world.unread = true,
            }
            continue;
        }
        if sides.len() < 2 || text.contains(['∧', '∨', '<', '>', '≤', '≥', ',', '∈']) && !text.contains("@int(") {
            world.unread = true;
            continue;
        }
        for w in sides.windows(2) {
            later.push((vars.clone(), format!("{}={}", w[0], w[1])));
        }
    }
    later.sort_by_key(|(_, t)| !called(t).is_empty() && letters(t).iter().any(|n| MOVING.contains(&n.as_str())));
    for (vars, text) in later {
        let Some(g) = gap(&text) else {
            world.unread = true;
            continue;
        };
        let mut moving: Vec<String> = MOVING.iter().map(|v| v.to_string()).filter(|v| table.has(&g.p, v) || g.dens.iter().any(|d| table.has(d, v))).collect();
        moving.extend(vars.into_iter().filter(|v| !MOVING.contains(&v.as_str()) && table.has(&g.p, v)));
        if !moving.is_empty() {
            world.laws.push(Law { vars: moving, gap: g });
            continue;
        }
        // f(1)=2
        if let Some((n, by)) = g.p.0.iter().find_map(|(k, c)| {
            let (n, 1) = k.iter().next().filter(|_| k.len() == 1).map(|(n, e)| (n.clone(), *e))? else { return None };
            let rest = Poly(g.p.0.iter().filter(|(j, _)| *j != k).map(|(j, c)| (j.clone(), c.clone())).collect());
            (n.starts_with('#') && constant(&rest).is_some()).then(|| (n, rest.scale(&(-Rat::ONE / c.clone()))))
        }) {
            table.known.borrow_mut().entry(n.clone()).or_insert(by);
            // 同じ値を 2 通りに決めた行も、下の等式で見つかる
            let twice = Poly::var(&n).sub(&table.known.borrow()[&n]);
            world.facts.push(Gap { p: twice, dens: Vec::new() });
        }
        world.facts.push(g);
    }
    // f(x)=… の行は、f を決める行。f を決めた行か、f だけの等式 2f(x)+f(1−x)=3x が上にあるときだけ、主張と読む
    let head = crate::parser::definition_head(own).map(|h| h.0);
    if let Some(n) = &head {
        let about = |l: &String| match crate::parser::definition_head(l) {
            Some((m, _)) => m == *n,
            None => called(l).contains(n) && letters(l).iter().any(|v| MOVING.contains(&v.as_str())),
        };
        if !lines.iter().zip(&used).any(|(l, u)| *u && about(l)) {
            return None;
        }
    }
    // f'(x)=1 のように、どの値も同じ引数の条件は、微分方程式
    let functional = world.laws.iter().any(|l| {
        let vals: Vec<Value> = l.gap.p.letters().iter().filter_map(|n| table.get(n)).collect();
        vals.iter().all(|v| v.k == 0) || vals.iter().any(|v| !l.vars.iter().any(|x| v.at.0 == Poly::var(x))) || vals.iter().any(|v| v.f != vals[0].f)
    });
    // 定積分の値だけの条件 $\int_0^4f(x)dx=6$
    let totals = world.laws.is_empty() && world.facts.iter().any(|g| g.p.letters().iter().any(|n| table.get(n).is_some_and(|v| v.k < 0)));
    if !functional && !totals {
        return None;
    }
    // 式を決めた関数だけなら、今までの道
    let defined = |f: &String| world.laws.iter().any(|l| {
        let vals: Vec<Value> = l.gap.p.letters().iter().filter_map(|n| table.get(n)).collect();
        matches!(vals.as_slice(), [v] if v.f == *f && v.k == 0 && v.at.0 == Poly::var(&l.vars[0]))
    });
    // 係数の文字が残る f(x)=ax+b に値の条件 f(1)=3 があるか、同じ f(x)=… をもう一度書いた行は、ここで
    let open = world.laws.iter().any(|l| l.gap.p.letters().iter().any(|n| !n.starts_with('#') && n != "pi" && !l.vars.contains(n)));
    // 決めた関数どうしの f(t)=g(t) と、f(k)=3 は、解く方程式。同じ f(x) を x の式でもう一度書いた行だけ
    let rewritten = || {
        let (_, args) = crate::parser::definition_head(own)?;
        let (_, right) = own.split_once('=')?;
        (args == ["x"] && called(right).is_empty() && letters(right).iter().any(|n| n == "x")).then_some(())
    };
    let again = rewritten().is_some();
    if world.laws.is_empty() && !totals || names.iter().all(defined) && !(open && (!world.facts.is_empty() || again)) {
        return None;
    }
    let parts = split(body, |c| c == '∨');
    let any: Vec<Gap> = parts.iter().map(|p| gap(bare(p))).collect::<Option<_>>()?;
    let sets = !inside && any.len() == 1 && matches!(split(body, |c| c == '=').as_slice(), [a, b] if single_value(bare(a)) && called(b).is_empty() || single_value(bare(b)) && called(a).is_empty()) && !letters(body).iter().any(|n| MOVING.contains(&n.as_str()));
    // 恒等式は、条件が要らない
    if any.iter().any(|g| g.p.is_zero()) {
        return None;
    }
    let kind = world.decide(&Claim { any, sets: sets || totals, defines: head.is_some() }, &names, body)?;
    Some(answer(Answer { kind, latex: String::new() }))
}

/// 関数の値 1 つ $f(1)$・$f'(0)$ か
fn single_value(t: &str) -> bool {
    Scan::new(t).is_some_and(|s| {
        let open = s.after_primes(0);
        matches!(s.tok(0), Some(Tok::Var(n)) if NAMES.contains(&n.as_str())) && s.tok(open) == Some(&Tok::LParen) && s.close(open).is_some_and(|e| e + 1 == s.len_tokens())
    })
}

/// 積分の端が動く条件の等式があるか
fn written_integral(laws: &[Law], t: &Table) -> bool {
    laws.iter().any(|l| l.gap.p.letters().iter().filter_map(|n| t.get(n)).any(|v| v.k < 0 && l.vars.iter().any(|x| t.has(&v.at.0, x))))
}

impl World<'_> {
    /// 条件を微分・積分した等式も足す
    fn extend(&mut self, low: i32, high: i32) {
        let plain = self.laws.clone();
        let mut level = plain.clone();
        for _ in 0..high.min(3) {
            let mut next = Vec::new();
            for l in &level {
                for v in &l.vars {
                    if l.gap.dens.iter().any(|d| self.table.has(d, v)) {
                        continue;
                    }
                    if let Some(p) = self.table.slope(&l.gap.p, v).filter(|p| !p.is_zero()) {
                        next.push(Law { vars: l.vars.clone(), gap: Gap { p, dens: l.gap.dens.clone() } });
                    }
                }
            }
            self.laws.extend(next.iter().cloned());
            level = next;
        }
        if low < 0 {
            for l in &plain {
                for v in l.vars.iter().filter(|_| l.gap.dens.is_empty()) {
                    if let Some(p) = self.table.integral(&l.gap.p, v, &Frac::of(zero()), &Frac::of(Poly::var(v))) {
                        self.laws.push(Law { vars: l.vars.clone(), gap: Gap { p, dens: Vec::new() } });
                    }
                }
            }
        }
    }

    /// 条件の引数に、積・商があるか（0 と負の数を入れない）
    fn guarded(&self, l: &Law) -> bool {
        l.gap.p.letters().iter().filter_map(|n| self.table.get(n)).any(|v| {
            let times = v.at.0 .0.keys().any(|k| k.iter().filter(|(n, _)| l.vars.contains(n)).map(|(_, e)| *e).sum::<u32>() > 1);
            times || l.vars.iter().any(|x| self.table.has(&v.at.1, x))
        })
    }

    /// 条件の等式に値を入れて並べる
    fn instances(&self, claim: &[Gap]) -> (Vec<Poly>, Vec<Poly>) {
        let t = self.table;
        let allowed: Vec<&Poly> = claim.iter().flat_map(|g| &g.dens).collect();
        let mut seen: BTreeSet<String> = BTreeSet::new();
        let values_in = |p: &Poly| -> Vec<String> {
            fn go(t: &Table, p: &Poly, out: &mut Vec<String>) {
                for n in p.letters() {
                    if let Some(v) = t.get(&n) {
                        if !out.contains(&n) {
                            out.push(n);
                            go(t, &v.at.0, out);
                            go(t, &v.at.1, out);
                        }
                    }
                }
            }
            let mut out = Vec::new();
            go(t, p, &mut out);
            out
        };
        for p in claim.iter().map(|g| &g.p).chain(self.facts.iter().map(|g| &g.p)).chain(&self.nonzero) {
            seen.extend(values_in(p));
        }
        let (mut out, mut tried): (Vec<Poly>, BTreeSet<String>) = (self.facts.iter().map(|g| g.p.clone()).collect(), BTreeSet::new());
        let mut below: Vec<Poly> = Vec::new();
        let guarded: Vec<bool> = self.laws.iter().map(|l| self.guarded(l)).collect();
        for round in 0..ROUNDS {
            let before = out.len();
            let targets: Vec<Value> = seen.iter().filter_map(|n| t.get(n)).collect();
            // 入れる値の候補
            let mut pool: Vec<Frac> = Vec::new();
            let mut offer = |f: Frac| {
                if pool.len() < 14 && !pool.iter().any(|g| g.0 == f.0 && g.1 == f.1) {
                    pool.push(f);
                }
            };
            offer(Frac::of(zero()));
            offer(Frac::of(Poly::num(Rat::ONE)));
            targets.iter().for_each(|v| offer(v.at.clone()));
            for v in &targets {
                v.at.0.letters().into_iter().filter(|n| index(n).is_none()).for_each(|n| offer(Frac::of(Poly::var(&n))));
                offer(Frac(v.at.0.scale(&(Rat::ONE / rat(2))), v.at.1.clone()));
            }
            // 積分の端の文字 $\int_a^xf$ の a
            for l in &self.laws {
                let still = |n: &String| index(n).is_none() && n != "pi" && !l.vars.contains(n);
                l.gap.p.letters().iter().filter_map(|n| t.get(n)).filter(|v| v.k < 0).flat_map(|v| v.at.0.letters()).filter(still).for_each(|n| offer(Frac::of(Poly::var(&n))));
            }
            for (l, guard) in self.laws.iter().zip(&guarded) {
                let positive = |f: &Frac| !guard || [&f.0, &f.1].iter().all(|p| p.0.len() == 1 && p.0.values().all(|c| *c > Rat::ZERO));
                let mut ways: Vec<Vec<Frac>> = Vec::new();
                // そのまま入れる
                let good: Vec<&Frac> = pool.iter().filter(|f| positive(f)).collect();
                match l.vars.len() {
                    1 => ways.extend(good.iter().map(|f| vec![(*f).clone()])),
                    2 if round < 3 => ways.extend(good.iter().take(8).flat_map(|a| good.iter().take(8).map(|b| vec![(*a).clone(), (*b).clone()]))),
                    _ => {}
                }
                // 条件の引数が、目当ての引数になるように解く
                for n in l.gap.p.letters() {
                    let Some(pattern) = t.get(&n) else { continue };
                    for target in targets.iter().filter(|v| v.f == pattern.f && v.k == pattern.k) {
                        for (j, v) in l.vars.iter().enumerate() {
                            let others: Vec<&String> = l.vars.iter().filter(|o| *o != v).collect();
                            let picks: Vec<Option<&Frac>> = if others.is_empty() { vec![None] } else { good.iter().map(|f| Some(*f)).collect() };
                            for pick in picks {
                                // 3 つ目からの文字は 0（引数に積があれば 1）
                                let base = Frac::of(Poly::num(if *guard { Rat::ONE } else { Rat::ZERO }));
                                let other = |m: &str| others.iter().position(|o| *o == m).map(|k| if k == 0 { pick.cloned().unwrap_or_else(|| base.clone()) } else { base.clone() });
                                let solved = || {
                                    let at = t.put_frac(&pattern.at, &other)?;
                                    // at = target: (c v + r)/q = T
                                    let (c, r) = linear(&at.0, v)?;
                                    if t.has(&at.1, v) || t.has(&c, v) || t.has(&r, v) {
                                        return None;
                                    }
                                    let whole = target.at.mul(&Frac::of(at.1.clone()))?.sub(&Frac::of(r))?;
                                    neat(whole.div(&Frac::of(c))?)
                                };
                                let Some(by) = solved().filter(|f| (constant(&f.1).is_some() || *guard) && positive(f)) else { continue };
                                ways.push(l.vars.iter().enumerate().map(|(i, m)| if i == j { by.clone() } else { other(m).unwrap_or_else(|| base.clone()) }).collect());
                            }
                        }
                    }
                }
                for way in ways {
                    if out.len() >= EQUATIONS || seen.len() >= VALUES {
                        return (out, below);
                    }
                    let put = |n: &str| l.vars.iter().position(|v| v == n).map(|k| way[k].clone());
                    let Some(whole) = t.put(&l.gap.p, &put) else { continue };
                    // 条件の分母は 0 でない所だけ。主張に無い分母の文字は使わない
                    let fine = l.gap.dens.iter().all(|d| t.put(d, &put).is_some_and(|d| match constant(&d.0) {
                        Some(c) => c != Rat::ZERO,
                        None => allowed.iter().any(|a| **a == d.0),
                    }));
                    if !fine || whole.0.is_zero() || constant(&whole.1).is_none() && !allowed.contains(&&whole.1) && !guard {
                        continue;
                    }
                    let fresh = values_in(&whole.0).into_iter().filter(|n| !seen.contains(n)).collect::<Vec<_>>();
                    if fresh.len() > 1 || !tried.insert(format!("{:?}", whole.0)) {
                        continue;
                    }
                    seen.extend(fresh);
                    if constant(&whole.1).is_none() && !below.contains(&whole.1) {
                        below.push(whole.1);
                    }
                    out.push(whole.0);
                }
            }
            if out.len() == before {
                break;
            }
        }
        (out, below)
    }

    fn decide(&mut self, claim: &Claim, names: &[String], body: &str) -> Option<String> {
        let t = self.table;
        let (mut low, mut high) = (0, 0);
        t.values.borrow().iter().for_each(|v| {
            low = low.min(v.k);
            high = high.max(v.k);
        });
        // $\int_0^xf(t)dt=x^2+x$ は、微分して f の等式に
        if written_integral(&self.laws, t) {
            high += 1;
        }
        let written = self.laws.clone();
        self.extend(low, high);
        let (mut list, below) = self.instances(&claim.any);
        let whole = claim.any.iter().try_fold(Poly::num(Rat::ONE), |p, g| p.mul(&g.p))?;
        let mut span = Span::default();
        list.iter().for_each(|p| span.add(p));
        let mut inverse = Vec::new();
        for (k, d) in self.nonzero.iter().chain(claim.any.iter().flat_map(|g| &g.dens)).enumerate() {
            let u = Poly::var(&format!("#u{k}"));
            let p = d.mul(&u)?.sub(&Poly::num(Rat::ONE));
            span.add(&p);
            list.push(p);
            inverse.push(u);
        }
        let mut rest = span.reduce(&whole);
        // 積のある等式は、主張に出る値・逆数を掛けたものも
        let mut times: Vec<Poly> = inverse.clone();
        times.extend(whole.letters().iter().filter(|n| index(n).is_some()).take(3).map(|n| Poly::var(n)));
        // 係数の文字の積 ab は、a・b を決める 1 次の等式に a・b を掛けて
        let coefficient = |n: &&String| !n.starts_with('#') && *n != "pi" && !MOVING.contains(&n.as_str());
        times.extend(whole.letters().iter().filter(coefficient).take(3).map(|n| Poly::var(n)));
        // 値に掛かっている式 (x−1)Q(x) と、入れた値の分母
        let mut factors: Vec<Poly> = below;
        for p in list.iter().take(12) {
            for n in p.letters().iter().filter(|n| index(n).is_some()) {
                let c = linear(p, n).map(|l| l.0).filter(|c| constant(c).is_none() && !c.letters().iter().any(|m| m.starts_with('#')));
                factors.extend(c.filter(|c| !factors.contains(c)));
            }
        }
        times.extend(factors.into_iter().take(4));
        if !rest.is_zero() && constant(&rest).is_none() {
            for by in &times {
                for p in list.iter().rev().take(20).chain(list.iter().take(60)) {
                    span.add(&p.mul(by)?);
                }
            }
            rest = span.reduce(&whole);
        }
        let shown = names.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("、");
        let count = if self.rows <= 1 { "条件の等式".to_string() } else { format!("{} つの条件の等式", self.rows) };
        if span.broken() {
            return Some(format!("{count}を同時に満たす {shown} はありません"));
        }
        if rest.is_zero() {
            return Some(format!("成り立つ（真）。{count}を満たす、どの {shown} でも（条件の等式に値や式を入れて導きました）"));
        }
        // 主張を足すと矛盾するか
        let mut with = Span { rows: span.rows.clone() };
        with.add(&rest);
        for by in &times {
            with.add(&rest.mul(by)?);
        }
        let values = rest.letters().iter().any(|n| n.starts_with('#'));
        let moving = rest.letters().iter().any(|n| MOVING.contains(&n.as_str()));
        let free = rest.letters().iter().any(|n| !n.starts_with('#') && !MOVING.contains(&n.as_str()) && n != "pi");
        if with.broken() || !values && !free {
            let note = if claim.any.len() == 1 && !values && claim.any[0].dens.is_empty() { format!("。条件の等式からは、左辺 − 右辺 = {} です", t.text(&rest)) } else { String::new() };
            return Some(format!("成り立たない（偽）。{count}を満たす {shown} では、成り立ちません{note}"));
        }
        // 文字の条件が残る: $P(a)=0$ は $R=0$ のときだけ。条件から何も引けない a=1 は、a の値を決める行（スライダー）なので言い直さない
        if !values && !moving && rest != whole && claim.any.len() == 1 && claim.any[0].dens.is_empty() {
            let lead = rest.0.iter().max_by_key(|(k, _)| rank(k)).map_or(Rat::ONE, |(_, c)| c.clone());
            return Some(format!("{} = 0 のときだけ成り立ちます（条件の等式からは、左辺 − 右辺 = {}）", t.text(&rest.scale(&(Rat::ONE / lead))), t.text(&rest)));
        }
        if claim.sets || claim.defines || claim.any.iter().any(|g| !g.dens.is_empty()) {
            return None;
        }
        // f(x) が恒等的に 0 のときだけ
        let two = written.iter().any(|l| l.vars.len() > 1);
        let only = rest.0.len() == 1 && rest.0.keys().next().is_some_and(|k| k.len() == 1);
        if only && !free {
            let n = rest.letters()[0].clone();
            let v = t.get(&n)?;
            if v.k == 0 && !self.unread {
                let one = Poly::var(&n);
                let what = if moving { format!("{}（恒等的に 0）", t.text(&one)) } else { t.text(&one) };
                let example = self.example(&written, &claim.any[0].p, names)?;
                return Some(format!("成り立たない（偽）。{count}の下では、{what} = 0 のときだけ成り立ちます。反例: {example}"));
            }
        }
        // 対称・周期の条件の行そのもの（次の行の条件）には、2 つの文字の条件の下でだけ
        let symmetric = split(body, |c| c == '=').iter().all(|s| single_value(s.trim_start_matches('-').trim()));
        if self.unread || free || symmetric && !two {
            return None;
        }
        let example = self.example(&written, &claim.any[0].p, names).filter(|_| claim.any.len() == 1)?;
        Some(format!("一般には成り立たない（偽）。反例: {example}"))
    }

    /// 条件を満たし、主張を満たさない具体的な関数
    fn example(&self, laws: &[Law], claim: &Poly, names: &[String]) -> Option<String> {
        let models = models(laws, self.table);
        let many = match names.len() {
            1 => models.len(),
            2 => 9,
            _ => return None,
        };
        let total = many.pow(names.len() as u32);
        (0..total).find_map(|k| {
            let pick = |f: &str| names.iter().position(|n| n == f).map(|j| &models[k / many.pow(j as u32) % many]);
            let holds = |p: &Poly| filled(p, self.table, &pick).map(|p| p.is_zero());
            let met = laws.iter().map(|l| &l.gap.p).chain(self.facts.iter().map(|g| &g.p)).all(|p| holds(p) == Some(true)) && self.nonzero.iter().all(|p| holds(p) == Some(false));
            let broken = || match holds(claim) {
                Some(good) => !good,
                // ln(x+y) のように式のまま計算できなければ、点を入れて
                None => [[1, 1, 1], [1, 2, 3], [2, 3, 1]].iter().any(|at| {
                    let put = |n: &str| MOVING.iter().position(|v| *v == n).map(|k| Frac::of(Poly::num(rat(at[k % 3]))));
                    self.table.put(claim, &put).is_some_and(|p| holds(&p.0) == Some(false))
                }),
            };
            (met && broken()).then(|| names.iter().filter_map(|n| Some(format!("{}(s) = {}", crate::expand::screen_name(n), pick(n)?.text()))).collect::<Vec<_>>().join("、"))
        })
    }
}

/// 反例に使う関数
#[derive(Clone, Debug)]
enum Model {
    /// 係数（次数の低い順）
    Power(Vec<Rat>, &'static str),
    /// $b^s$（b は素数か、その逆数）
    Exp(i64, &'static str),
    /// $\ln s$（引数は単項式だけ）
    Log,
    /// $\sin(2\pi rs)$・$\cos(2\pi rs)$
    Wave(Rat, bool),
}

impl Model {
    fn text(&self) -> String {
        match self {
            Model::Power(_, t) | Model::Exp(_, t) => t.to_string(),
            Model::Log => "ln s".into(),
            Model::Wave(r, sine) => {
                let twice = r.clone() * rat(2);
                let rate = if twice == Rat::ONE { "πs".to_string() } else if twice.numerator() == &1.into() { format!("πs/{}", twice.denominator()) } else { format!("({twice})πs") };
                format!("{}({rate})", if *sine { "sin" } else { "cos" })
            }
        }
    }
}

fn models(laws: &[Law], t: &Table) -> Vec<Model> {
    let p = |c: &[(i64, i64)], s: &'static str| Model::Power(c.iter().map(|(a, b)| rat(*a) / rat(*b)).collect(), s);
    let mut out = vec![
        p(&[(0, 1), (1, 1)], "s"),
        p(&[(0, 1), (0, 1), (1, 1)], "s²"),
        Model::Exp(2, "2^s"),
        p(&[(1, 1), (-1, 1)], "1 − s"),
        p(&[(0, 1), (2, 1)], "2s"),
        p(&[(0, 1), (0, 1), (0, 1), (1, 1)], "s³"),
        p(&[(1, 1)], "1"),
        Model::Log,
        p(&[(0, 1), (-1, 1)], "−s"),
        p(&[(1, 1), (1, 1)], "s + 1"),
        p(&[(0, 1), (1, 1), (1, 2)], "s²/2 + s"),
        p(&[(0, 1), (0, 1), (1, 2)], "s²/2"),
        p(&[(0, 1), (1, 1), (1, 1)], "s² + s"),
        p(&[(0, 1), (2, 1), (1, 2)], "s²/2 + 2s"),
        p(&[(1, 1), (0, 1), (1, 1)], "s² + 1"),
        p(&[(0, 1), (3, 1)], "3s"),
        p(&[(0, 1), (5, 1)], "5s"),
        Model::Exp(3, "3^s"),
        Model::Exp(5, "5^s"),
        p(&[(0, 1)], "0"),
        p(&[(2, 1)], "2"),
    ];
    // f(x+p)=±f(x) の周期
    let mut shifts: Vec<Rat> = Vec::new();
    for l in laws {
        for v in l.gap.p.letters().iter().filter_map(|n| t.get(n)) {
            if let Some(c) = v.at.0 .0.get(&Key::new()).filter(|c| **c != Rat::ZERO && v.at.0 .0.len() > 1) {
                shifts.push(if *c < Rat::ZERO { -c.clone() } else { c.clone() });
            }
        }
    }
    shifts.dedup();
    for c in shifts.into_iter().take(3) {
        for r in [Rat::ONE / c.clone(), Rat::ONE / (rat(2) * c.clone())] {
            out.extend([true, false].map(|s| Model::Wave(r.clone(), s)));
        }
    }
    out
}

/// 値の文字に、具体的な関数の値を入れる。計算できない形は None
fn filled<'a>(p: &Poly, t: &Table, pick: &dyn Fn(&str) -> Option<&'a Model>) -> Option<Poly> {
    let mut out = zero();
    for (k, c) in &p.0 {
        let mut one = Poly::num(c.clone());
        for (n, e) in k {
            let v = match t.get(n) {
                Some(v) => {
                    let at = filled(&v.at.0, t, pick)?;
                    let below = filled(&v.at.1, t, pick)?;
                    value_of(pick(&v.f)?, v.k, &at, &below)?
                }
                None => Poly::var(n),
            };
            for _ in 0..*e {
                one = one.mul(&v)?;
            }
        }
        out = out.add(&one);
    }
    reduced(&out)
}

/// $S^2=1-C^2$（三角関数の値の文字 `@S…`・`@C…`）
fn reduced(p: &Poly) -> Option<Poly> {
    let mut out = zero();
    for (k, c) in &p.0 {
        let mut key = k.clone();
        let mut more = Poly::num(Rat::ONE);
        for (n, e) in k.iter().filter(|(n, e)| n.starts_with("@S") && **e > 1) {
            let c = Poly::var(&format!("@C{}", &n[2..]));
            let less = Poly::num(Rat::ONE).sub(&c.mul(&c)?);
            for _ in 0..e / 2 {
                more = more.mul(&less)?;
            }
            if e % 2 == 1 { key.insert(n.clone(), 1) } else { key.remove(n) };
        }
        out = out.add(&Poly(BTreeMap::from([(key, c.clone())])).mul(&more)?);
    }
    Some(out)
}

fn value_of(m: &Model, k: i32, at: &Poly, below: &Poly) -> Option<Poly> {
    let whole = || Some(at.scale(&(Rat::ONE / constant(below).filter(|c| *c != Rat::ZERO)?)));
    match m {
        Model::Power(c, _) => {
            let mut c = c.clone();
            for _ in 0..k.max(0) {
                c = c.iter().enumerate().skip(1).map(|(j, v)| v.clone() * rat(j as i64)).collect();
            }
            for _ in 0..(-k).max(0) {
                c = std::iter::once(Rat::ZERO).chain(c.iter().enumerate().map(|(j, v)| v.clone() / rat(j as i64 + 1))).collect();
            }
            let at = whole()?;
            c.iter().rev().try_fold(zero(), |p, v| Some(p.mul(&at)?.add(&Poly::num(v.clone()))))
        }
        Model::Exp(b, _) => {
            let mut out = Poly::num(Rat::ONE);
            for (key, c) in &whole()?.0 {
                let n: i64 = crate::exact::num::as_int(c)?.try_into().ok().filter(|n: &i64| n.abs() <= 40)?;
                let times = n.unsigned_abs() as u32;
                out = if key.is_empty() {
                    let size = (0..times).fold(Rat::ONE, |p, _| p * rat(*b));
                    out.scale(&if n < 0 { Rat::ONE / size } else { size })
                } else {
                    // $b^{-x}$ は別の文字（b^x b^{-x}=1 は使わないので、0 でないとは言わない）
                    if n < 0 {
                        return None;
                    }
                    out.mul(&Poly(BTreeMap::from([(Key::from([(format!("@E{b}{key:?}"), times)]), Rat::ONE)])))?
                };
            }
            match k {
                0 => Some(out),
                1.. => (0..k).try_fold(out, |p, _| p.mul(&Poly::var(&format!("@L{b}")))),
                _ => None,
            }
        }
        Model::Log => {
            (k == 0).then_some(())?;
            let logs = |p: &Poly| -> Option<Poly> {
                let (key, c) = p.0.iter().next().filter(|_| p.0.len() == 1)?;
                let mut out = zero();
                for (n, e) in key {
                    out = out.add(&Poly::var(&format!("@ln{n}")).scale(&rat(i64::from(*e))));
                }
                let n: i64 = crate::exact::num::as_int(&Rat::from(crate::exact::num::Int::from(c.numerator().clone())))?.try_into().ok()?;
                let d: i64 = crate::exact::num::as_int(&Rat::from(crate::exact::num::Int::from(c.denominator().clone())))?.try_into().ok()?;
                for (mut n, sign) in [(n, 1), (d, -1)] {
                    (n > 0 && n < 100_000).then_some(())?;
                    let mut q = 2;
                    while n > 1 {
                        if n % q == 0 {
                            out = out.add(&Poly::var(&format!("@ln{q}")).scale(&rat(sign)));
                            n /= q;
                        } else {
                            q += 1;
                        }
                    }
                }
                Some(out)
            };
            Some(logs(at)?.sub(&logs(below)?))
        }
        Model::Wave(r, sine) => {
            if k < 0 {
                return None;
            }
            let num = |n: i64| Poly::num(rat(n));
            let times = |(a, b): &(Poly, Poly), (c, d): &(Poly, Poly)| Some((a.mul(c)?.sub(&b.mul(d)?), b.mul(c)?.add(&a.mul(d)?)));
            let mut out = (num(1), num(0));
            for (key, c) in &whole()?.0 {
                if key.is_empty() {
                    let quarter: i64 = crate::exact::num::as_int(&(c.clone() * r.clone() * rat(4)))?.try_into().ok()?;
                    for _ in 0..quarter.rem_euclid(4) {
                        out = times(&out, &(num(0), num(1)))?;
                    }
                } else {
                    let n: i64 = crate::exact::num::as_int(c)?.try_into().ok().filter(|n: &i64| n.abs() <= 6)?;
                    let s = Poly::var(&format!("@S{key:?}"));
                    let one = (Poly::var(&format!("@C{key:?}")), if n < 0 { num(0).sub(&s) } else { s });
                    for _ in 0..n.abs() {
                        out = times(&out, &one)?;
                    }
                }
            }
            // k 回の微分は、角を 90° ずつ進めて (2πr)^k 倍
            for _ in 0..k {
                out = times(&out, &(num(0), num(1)))?;
            }
            let v = if *sine { out.1 } else { out.0 };
            (0..k).try_fold(v, |p, _| p.mul(&Poly::var("pi")).map(|p| p.scale(&(rat(2) * r.clone()))))
        }
    }
}
