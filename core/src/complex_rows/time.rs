//! 複素の時間 $t\in\mathbb C$ の微分方程式の解の値: $w'(t)=w(t)^2,\ w(0)=1$ のとき $w(i)=\frac1{1-i}$。
//!
//! | 書き方 | 値 |
//! |---|---|
//! | $w(i)$・$w'(1+i)$ | 初期条件の点からまっすぐ続けた値 |
//! | $w(C(2\pi))$（$C\colon t=-1+e^{is},\ 0\le s\le2\pi$ の行） | 経路 $C$ に沿って、そこまで続けた値 |
//! | 「$w$ の $C$ に沿った解析接続」 | $C$ の終わりまで続けた値 |
//! | $W'(s)=C'(s)\,W(s)^2,\ W(0)=1$ の $W(\pi)$ | 経路の上の方程式を、そのまま解いた値 |
//!
//! - 値は `fieldnum::complex_time`（解のテイラー級数を経路に沿って継ぎ足す）で求める。解の式 $\varphi$ があれば [`super::carried`] で
//!   同じ経路に沿って続け、2 つが合ったときだけ厳密な値にする。合わないか、式が無ければ近似と書く
//! - 経路が特異点に当たれば、値は無い（場所を言う）
//! - 実数だけの行の値は今までの道（[`crate::textbook`]・[`super::flow`]）のまま。ここは、複素数の時間か、道のあるとき・$i$ のある方程式だけ
//!
//! 図（ボタン「複素の時間でたどる」）は [`crate::views`] の `motion/time.rs`

use super::carried::{self, Path};
use super::flow::{self, mark, Reading};
use super::*;
use crate::exact::term::{div, mul, neg, pow, sub};
use crate::exact::{commands, diff, solve};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use fieldnum::complex_time::{Cx, Flow, Kind, Op, State, Stop as Halt, Trip, Why};
use num_complex::Complex64 as C;

/// 経路を分ける数（刻みは、特異点の近くで自分で縮む）
const STEPS: usize = 240;

pub(crate) fn cx(z: C) -> Cx {
    Cx::new(z.re, z.im)
}

pub(crate) fn c64(z: Cx) -> C {
    C::new(z.re, z.im)
}

/// $n\pi/d$ の文。簡単な分数倍でなければ None
fn turns(x: f64) -> Option<String> {
    let (n, d) = (1..=12).map(|d| (x / std::f64::consts::PI * f64::from(d), d)).find(|(n, _)| n.abs() > 0.5 && n.abs() < 49.0 && (n - n.round()).abs() < 1e-11)?;
    let head = if n.abs().round() == 1.0 { String::new() } else { format!("{}", n.abs().round()) };
    let tail = if d == 1 { String::new() } else { format!("/{d}") };
    Some(format!("{}{head}π{tail}", if n < 0.0 { "−" } else { "" }))
}

/// 複素数の文（`i`・`1−i`・`−2`・`0.5+0.25i`・`πi/2`）
pub(crate) fn shown(z: C) -> String {
    // π の簡単な分数倍（πi/2・2π）
    if let Some(t) = (z.re.abs() < 1e-12).then(|| turns(z.im)).flatten() {
        return if let Some((a, b)) = t.split_once('/') { format!("{a}i/{b}") } else { format!("{t}i") };
    }
    if let Some(t) = (z.im.abs() < 1e-12).then(|| turns(z.re)).flatten() {
        return t;
    }
    let t = short(z);
    let Some(body) = t.strip_suffix('i') else { return t };
    let cut = body.char_indices().rev().find(|(k, c)| *k > 0 && matches!(c, '+' | '−')).map(|p| p.0);
    let (re, im) = cut.map_or(("", body), |k| body.split_at(k));
    let im = match im {
        "+1" | "1" => "+",
        "−1" => "−",
        t => t,
    };
    if re.is_empty() || re == "0" { format!("{}i", im.trim_start_matches('+')) } else { format!("{re}{im}i") }
}

/// 初期条件のそろった、複素の時間でも意味のある（右辺が正則な）方程式
pub(crate) struct Equation {
    pub name: String,
    pub var: String,
    pub order: usize,
    pub flow: Flow,
    pub t0: C,
    pub w0: Vec<C>,
    from: Term,
    reading: Reading,
}

// ---- 式から、級数の計算の命令へ ----

struct Build<'a> {
    ops: Vec<Op>,
    params: &'a Params,
    order: usize,
}

impl Build<'_> {
    fn push(&mut self, o: Op) -> usize {
        self.ops.iter().position(|x| *x == o && !matches!(o, Op::Ln(_))).unwrap_or_else(|| {
            self.ops.push(o);
            self.ops.len() - 1
        })
    }

    fn number(&mut self, v: f64) -> usize {
        self.push(Op::Const(Cx::new(v, 0.0)))
    }

    fn slot(&self, v: &str) -> Option<Op> {
        match v {
            "x" => Some(Op::Time),
            "y" => Some(Op::Value(0)),
            _ => (1..self.order).find(|k| mark(*k) == v).map(Op::Value),
        }
    }

    fn moves(&self, e: &Expr) -> bool {
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        names.iter().any(|n| self.slot(n).is_some())
    }

    fn constant(&self, e: &Expr) -> Result<C, String> {
        let p = crate::eval::Program::compile_with(e, &[], self.params).map_err(|e| e.to_string())?;
        crate::expand::note_params(p.used_params());
        let mut out = [C::default()];
        p.eval_batch(&[], &mut out);
        if out[0].is_finite() { Ok(out[0]) } else { Err("方程式の中の数の値が決まりません".into()) }
    }

    fn all(&mut self, e: &Expr) -> Result<usize, String> {
        if !self.moves(e) {
            let v = self.constant(e)?;
            return Ok(self.push(Op::Const(cx(v))));
        }
        match e {
            Expr::Var(v) => {
                let o = self.slot(v).ok_or_else(|| format!("{v} の値が決まっていません"))?;
                Ok(self.push(o))
            }
            Expr::Neg(a) => {
                let a = self.all(a)?;
                Ok(self.push(Op::Neg(a)))
            }
            Expr::Bin(BinOp::Pow, a, b) => self.power(a, b),
            Expr::Bin(op, a, b) => {
                let (a, b) = (self.all(a)?, self.all(b)?);
                Ok(self.push(match op {
                    BinOp::Add => Op::Add(a, b),
                    BinOp::Sub => Op::Sub(a, b),
                    BinOp::Mul => Op::Mul(a, b),
                    _ => Op::Div(a, b),
                }))
            }
            Expr::Call(f, args) => self.call(*f, args),
            _ => Err("この形の右辺は、複素の時間では解けません".into()),
        }
    }

    fn power(&mut self, a: &Expr, b: &Expr) -> Result<usize, String> {
        if !self.moves(b) {
            let p = self.constant(b)?;
            if p.im == 0.0 && p.re.fract() == 0.0 && p.re.abs() <= 64.0 {
                let a = self.all(a)?;
                let r = self.whole(a, p.re.abs() as u32);
                if p.re >= 0.0 {
                    return Ok(r);
                }
                let one = self.number(1.0);
                return Ok(self.push(Op::Div(one, r)));
            }
            let l = self.all(a)?;
            let l = self.push(Op::Ln(l));
            let p = self.push(Op::Const(cx(p)));
            let m = self.push(Op::Mul(p, l));
            return Ok(self.push(Op::Exp(m)));
        }
        let b = self.all(b)?;
        if matches!(a, Expr::Const(Constant::E)) {
            return Ok(self.push(Op::Exp(b)));
        }
        let l = self.all(a)?;
        let l = self.push(Op::Ln(l));
        let m = self.push(Op::Mul(b, l));
        Ok(self.push(Op::Exp(m)))
    }

    fn whole(&mut self, a: usize, n: u32) -> usize {
        match n {
            0 => self.number(1.0),
            1 => a,
            _ => {
                let h = self.whole(a, n / 2);
                let q = self.push(Op::Mul(h, h));
                if n % 2 == 1 { self.push(Op::Mul(q, a)) } else { q }
            }
        }
    }

    /// $e^{\pm ka}$ の 2 つ
    fn pair(&mut self, a: usize, k: C) -> (usize, usize) {
        let k = self.push(Op::Const(cx(k)));
        let m = self.push(Op::Mul(k, a));
        let n = self.push(Op::Neg(m));
        (self.push(Op::Exp(m)), self.push(Op::Exp(n)))
    }

    fn call(&mut self, f: Func, args: &[Expr]) -> Result<usize, String> {
        let refuse = || Err("右辺に、複素数の範囲で微分できない関数（絶対値・共役・実部・場合分けなど）があるので、複素の時間では解が決まりません".to_string());
        let [a] = args else { return refuse() };
        let known = matches!(
            f,
            Func::Exp | Func::Ln | Func::Log10 | Func::Sqrt | Func::Sin | Func::Cos | Func::Tan | Func::Cot | Func::Sec | Func::Csc | Func::Sinh | Func::Cosh | Func::Tanh | Func::Atan | Func::Asin | Func::Acos
        );
        if !known {
            return refuse();
        }
        let a = self.all(a)?;
        let i = C::new(0.0, 1.0);
        let one = C::new(1.0, 0.0);
        let c = |b: &mut Self, v: C| b.push(Op::Const(cx(v)));
        // (e^{ka} ± e^{−ka})/d
        let half = |b: &mut Self, k: C, plus: bool, d: C| {
            let (p, m) = b.pair(a, k);
            let s = b.push(if plus { Op::Add(p, m) } else { Op::Sub(p, m) });
            let d = c(b, one / d);
            b.push(Op::Mul(d, s))
        };
        let two = C::new(2.0, 0.0);
        Ok(match f {
            Func::Exp => self.push(Op::Exp(a)),
            Func::Ln => self.push(Op::Ln(a)),
            Func::Log10 => {
                let l = self.push(Op::Ln(a));
                let k = self.number(1.0 / std::f64::consts::LN_10);
                self.push(Op::Mul(k, l))
            }
            Func::Sqrt => {
                let l = self.push(Op::Ln(a));
                let k = self.number(0.5);
                let m = self.push(Op::Mul(k, l));
                self.push(Op::Exp(m))
            }
            Func::Sin => half(self, i, false, two * i),
            Func::Cos => half(self, i, true, two),
            Func::Sinh => half(self, one, false, two),
            Func::Cosh => half(self, one, true, two),
            Func::Tan | Func::Cot | Func::Sec | Func::Csc => {
                let (s, k) = (half(self, i, false, two * i), half(self, i, true, two));
                let one = self.number(1.0);
                self.push(match f {
                    Func::Tan => Op::Div(s, k),
                    Func::Cot => Op::Div(k, s),
                    Func::Sec => Op::Div(one, k),
                    _ => Op::Div(one, s),
                })
            }
            Func::Tanh => {
                let (s, k) = (half(self, one, false, two), half(self, one, true, two));
                self.push(Op::Div(s, k))
            }
            Func::Atan => {
                // (ln(1+ia) − ln(1−ia))/(2i)
                let (k, u) = (c(self, i), self.number(1.0));
                let m = self.push(Op::Mul(k, a));
                let (p, q) = (self.push(Op::Add(u, m)), self.push(Op::Sub(u, m)));
                let (p, q) = (self.push(Op::Ln(p)), self.push(Op::Ln(q)));
                let d = self.push(Op::Sub(p, q));
                let k = self.push(Op::Const(cx(one / (two * i))));
                self.push(Op::Mul(k, d))
            }
            _ => {
                // arcsin a = −i ln(ia + √(1−a²))、arccos a = π/2 − arcsin a
                let (k, u) = (c(self, i), self.number(1.0));
                let m = self.push(Op::Mul(k, a));
                let q = self.push(Op::Mul(a, a));
                let q = self.push(Op::Sub(u, q));
                let l = self.push(Op::Ln(q));
                let h = self.number(0.5);
                let l = self.push(Op::Mul(h, l));
                let r = self.push(Op::Exp(l));
                let s = self.push(Op::Add(m, r));
                let l = self.push(Op::Ln(s));
                let k = self.push(Op::Const(cx(-i)));
                let s = self.push(Op::Mul(k, l));
                if f == Func::Asin {
                    s
                } else {
                    let h = self.number(std::f64::consts::FRAC_PI_2);
                    self.push(Op::Sub(h, s))
                }
            }
        })
    }
}

// ---- 方程式を読む ----

/// 導関数の付いた名前のうち、式で決めた関数でないもの
fn unknown(line: &str, page: &Page) -> Option<String> {
    let s = Scan::new(line)?;
    let mut found: Vec<String> = Vec::new();
    for k in 0..s.len_tokens() {
        let v = match s.tok(k) {
            Some(Tok::Var(v)) if s.after_primes(k) > k + 1 => v,
            Some(Tok::Op(o)) if o == "diff" && s.tok(k + 1) == Some(&Tok::LParen) => match s.close(k + 1).and_then(|e| s.tok(e + 1)) {
                Some(Tok::Var(v)) => v,
                _ => continue,
            },
            _ => continue,
        };
        if !decided(v, page) && !found.contains(v) {
            found.push(v.clone());
        }
    }
    let [one] = found.as_slice() else { return None };
    Some(one.clone())
}

/// 式で決めた、1 変数の関数か経路
fn decided(name: &str, page: &Page) -> bool {
    page.function(name).is_some_and(|f| f.0.len() == 1 && !f.1.contains('\'')) || path_of(name, page).is_some()
}

/// 経路 `name` の、点の式・媒介変数・範囲の両端
pub(crate) fn path_of(name: &str, page: &Page) -> Option<(String, String, String, String)> {
    let sheet = crate::textbook::Sheet::new(page.params, &page.lines, &[]);
    crate::textbook::declared_path(name, &sheet)
}

/// 式の中の、経路や関数の値と導関数 $C'(s)$・$C(s)$・$f(w)$ を、その式に開く
pub(super) fn opened(line: &str, own: &str, page: &Page) -> Result<String, String> {
    let mut now = line.to_string();
    for _ in 0..16 {
        let Some(s) = Scan::new(&now) else { break };
        let found = (0..s.len_tokens()).find_map(|k| {
            let Some(Tok::Var(v)) = s.tok(k) else { return None };
            let open = s.after_primes(k);
            (v != own && s.tok(open) == Some(&Tok::LParen) && decided(v, page)).then(|| (k, open, v.clone()))
        });
        let Some((k, open, v)) = found else { break };
        let Some(end) = s.close(open) else { break };
        let (body, t) = match path_of(&v, page) {
            Some((point, t, _, _)) => (point, t),
            None => page.function(&v).map(|(a, b)| (b, a[0].clone())).ok_or("関数の式が読めません")?,
        };
        let primes = open - k - 1;
        let mut value = body.clone();
        if primes > 0 {
            let mut d = page.term(&body, &[(&t, sym(&t), Props::REAL)])?;
            for _ in 0..primes {
                d = diff::diff(&d, &t).map_err(why)?;
            }
            value = text(&neat(&d));
        }
        // 文字を、書いてある引数に
        let arg = s.chars(s.end(open), s.start(end));
        let inner = Scan::new(&value).ok_or("関数の式が読めません")?;
        let (mut out, mut from) = (String::from("("), 0);
        for j in inner.uses(&t) {
            out.push_str(&inner.chars(from, inner.start(j)));
            out.push_str(&format!("({arg})"));
            from = inner.end(j);
        }
        out.push_str(&inner.chars(from, inner.len()));
        out.push(')');
        now = format!("{}{out}{}", s.chars(0, s.start(k)), s.chars(s.end(end), s.len()));
    }
    Ok(now)
}

/// 微分方程式の行か（文字の並びだけを見る）
pub(crate) fn looks(line: &str) -> bool {
    line.contains('=') && (line.contains(['\'', '′']) || line.contains("@diff("))
}

/// 行 `line`（条件はほかの行でもよい）を、複素の時間の方程式に。微分方程式でなければ None、方程式でも解けない形なら誤り
pub(crate) fn equation(line: &str, page: &Page) -> Result<Option<Equation>, String> {
    if !looks(line) {
        return Ok(None);
    }
    let Some(own) = unknown(line, page) else { return Ok(None) };
    // t∈ℂ の断りは、いつもここの読み方
    let line: Vec<&str> = crate::views::set_of_sets::split(line, |c| c == ',').into_iter().filter(|p| !over_plane(p)).collect();
    let line = opened(&line.join(","), &own, page)?;
    let Some(r) = flow::reading(&line, page) else { return Ok(None) };
    let who = crate::expand::screen_name(&r.name);
    if r.conds.len() != r.order {
        return Err(format!("{who} の解が 1 つに決まりません。階数と同じ {} 個の条件（{who}(0) = 1 など）を書いてください", r.order));
    }
    let from = r.conds[0].1.clone();
    let same = |t: &Term| number(t).zip(number(&from)).is_some_and(|(a, b)| (a - b).norm() <= 1e-12 * (1.0 + a.norm()));
    let mut w0 = vec![C::default(); r.order];
    for k in 0..r.order {
        let Some(c) = r.conds.iter().find(|c| c.0 == k && same(&c.1)) else {
            return Err("条件は、1 つの点での値と導関数の値で書いてください（端が 2 つある条件では、複素の時間に続けられません）".into());
        };
        w0[k] = number(&c.2).ok_or("初めの値が数になりません")?;
    }
    let t0 = number(&from).ok_or("初めの時刻が数になりません")?;
    let e = right(&r, page)?;
    let e = page.with("0", |_| crate::expand::expand(&e, page.params))?;
    let mut b = Build { ops: Vec::new(), params: page.params, order: r.order };
    let mut outs: Vec<usize> = (1..r.order).map(|k| b.push(Op::Value(k))).collect();
    outs.push(b.all(&e)?);
    Ok(Some(Equation { name: r.name.clone(), var: r.var.clone(), order: r.order, flow: Flow::new(b.ops, outs), t0, w0, from, reading: r }))
}

/// 「$t\in\mathbb C$」だけの部分
pub(crate) fn over_plane(part: &str) -> bool {
    tight(part).trim_matches(['(', ')']).split_once('∈').is_some_and(|(v, set)| crate::views::set_of_sets::name_of(v).is_some() && set == "ℂ")
}

/// 最高階の導関数について解いた右辺
fn right(r: &Reading, page: &Page) -> Result<Expr, String> {
    let top = mark(r.order);
    let is_top = |e: &Expr| matches!(e, Expr::Var(v) if *v == top);
    match &r.sides {
        [a, b] if is_top(a) && !b.uses_var(&top) => return Ok(b.clone()),
        [a, b] if is_top(b) && !a.uses_var(&top) => return Ok(a.clone()),
        _ => {}
    }
    let marks: Vec<String> = (1..=r.order).map(mark).collect();
    let mut letters: Vec<(&str, Term, Props)> = vec![("x", sym("x"), Props::NONE), ("y", sym("y"), Props::NONE)];
    letters.extend(marks.iter().map(|m| (m.as_str(), sym(m), Props::NONE)));
    let whole = page.with("0", |_| Ok(sub(term_of(&r.sides[0], &letters, page.params)?, term_of(&r.sides[1], &letters, page.params)?)))?;
    let c = diff::diff(&whole, &top).map_err(why)?;
    if solve::contains(&c, &top) || c.is_zero() {
        return Err("最高階の導関数について 1 次の式でないので、複素の時間では解けません".into());
    }
    let mut f = neat(&div(neg(diff::subst(&whole, &top, &Term::zero())), c));
    // 計算エンジンの文に書ける名前（番号つきの文字。`zza` は z·z·a と読まれる）を通して、式に戻す
    let plain = |k: usize| format!("z_{}", 90 + k);
    for k in 1..r.order {
        f = diff::subst(&f, &mark(k), &sym(&plain(k)));
    }
    let e = crate::parser::parse(&text(&f)).map_err(|e| e.to_string())?;
    Ok(e.substitute(&|v| (1..r.order).find(|k| plain(*k).replace('_', "") == v).map(|k| Expr::Var(mark(k)))))
}

/// 経路
pub(crate) struct Route {
    /// 経路の名前（まっすぐなら None）
    pub name: Option<String>,
    /// 点の式・媒介変数・両端の文
    point: String,
    letter: String,
    ends: [String; 2],
    program: crate::eval::Program,
    range: [f64; 2],
}

impl Route {
    pub(crate) fn new(name: Option<String>, (point, letter, a, b): (String, String, String, String), page: &Page) -> Result<Route, String> {
        let value = |t: &str| page.term(t, &[]).ok().and_then(|t| number(&t)).filter(|v| v.im == 0.0).map(|v| v.re).ok_or("経路の端が、実数になりません".to_string());
        let range = [value(&a)?, value(&b)?];
        let point = opened(&point, "", page)?;
        let program = page.with(&point, |p| {
            let e = crate::parser::parse_with(p, &crate::expand::names()).map_err(|e| e.to_string())?;
            let e = crate::expand::expand(&e, page.params)?;
            crate::eval::Program::compile_with(&e, &[&letter], page.params).map_err(|e| e.to_string())
        })?;
        crate::expand::note_params(program.used_params());
        Ok(Route { name, point, letter, ends: [a, b], program, range })
    }

    /// 番号 0〜1 の点
    pub(crate) fn at(&self, u: f64) -> C {
        let s = if u >= 1.0 { self.range[1] } else { self.range[0] + (self.range[1] - self.range[0]) * u };
        let mut out = [C::default()];
        self.program.eval_batch(&[&[s]], &mut out);
        out[0]
    }
}

/// 求めた値
pub(crate) struct Found {
    pub exact: Option<Term>,
    pub near: C,
    pub note: String,
}

impl Equation {
    pub(crate) fn begin(&self) -> State {
        self.flow.begin(cx(self.t0), &self.w0.iter().map(|v| cx(*v)).collect::<Vec<_>>())
    }

    pub(crate) fn who(&self) -> String {
        crate::expand::screen_name(&self.name)
    }

    pub(crate) fn time(&self) -> String {
        crate::expand::screen_name(&self.var)
    }

    /// 経路に沿って解く
    pub(crate) fn follow(&self, route: &Route, steps: usize) -> Result<Trip, String> {
        let start = route.at(0.0);
        if (start - self.t0).norm() > 1e-9 * (1.0 + start.norm()) {
            let name = route.name.as_deref().map_or("経路".into(), crate::expand::screen_name);
            return Err(format!("{name} の始め {} = {} が、初期条件の点 {} と違います", self.time(), shown(start), shown(self.t0)));
        }
        Ok(self.flow.along(&self.begin(), &|u| cx(route.at(u)), steps))
    }

    /// 止まったわけ
    pub(crate) fn halted(&self, trip: &Trip, stop: &Halt) -> String {
        match stop.why {
            Why::Broken => "経路がつながっていないので、続けられません".into(),
            Why::Singular => {
                let at = trip.centers.iter().rev().filter(|c| (c64(c.t) - c64(stop.t)).norm() > 1e-3 * (1.0 + c64(c.t).norm())).take(8).find_map(|s| self.flow.singular(s)).map_or(c64(stop.t), |s| c64(s.at));
                // 近づけても値の決まらない点
                let at = if (at - c64(stop.t)).norm() < 1e-2 * (1.0 + at.norm()) { at } else { c64(stop.t) };
                format!("途中で特異点 {} = {} に当たるので、その先の値はありません", self.time(), shown(at))
            }
        }
    }

    /// 今までの道（[`crate::textbook`]）が、式の値を答えられるか
    fn explicit(&self, page: &Page) -> bool {
        crate::expand::isolated(|| crate::exact::ode_linear::solutions(&self.reading.shape, page.params, WORK).is_some() || crate::exact::ode::solution(&self.reading.shape, page.params, WORK).is_some())
    }

    /// 解の式が無くても、今までの道が、実数の時刻 `at` の値を数値で答えるか（解の式の候補があれば、こちらの道で確かめる）
    fn stepped(&self, at: f64, page: &Page) -> bool {
        let known = || (3..5).any(|step| self.candidate(step, page).is_some());
        crate::expand::isolated(|| crate::textbook::solutions::stepped(&self.reading.shape, at, page.params)) && !known()
    }

    /// 解の式（文字は x）の候補を、軽いものから順に作る。`fits` に合ったものを返す
    pub(crate) fn formula<T>(&self, page: &Page, fits: impl Fn(Term) -> Option<T>) -> Option<T> {
        (0..5).find_map(|k| self.candidate(k, page).and_then(&fits))
    }

    /// 解の式の候補の `step` 番目
    fn candidate(&self, step: usize, page: &Page) -> Option<Term> {
        let r = &self.reading;
        match step {
            0 => flow::formula(r, page),
            1 => crate::expand::isolated(|| crate::exact::ode::solution(&r.shape, page.params, WORK)).filter(|s| s.x == "x").map(|s| s.phi),
            2 => crate::expand::isolated(|| crate::exact::ode_linear::solutions(&r.shape, page.params, WORK)).and_then(|(v, l, side)| (v == "x" && side.is_none()).then(|| l.first().map(|p| p.1.clone())).flatten()),
            3 if self.order == 1 => self.separated(page),
            4 => crate::expand::isolated(|| crate::exact::ode::relation(&r.shape, page.params, WORK)).and_then(|f| self.rooted(&f)),
            _ => None,
        }
    }

    /// 変数を分ける形 $w'=h(t)\,g(w)$（$i$ があってもよい）: $\int\frac{dw}{g(w)}=\int h\,dt$ を $w$ について解いた式
    fn separated(&self, page: &Page) -> Option<Term> {
        let letters = [("x", sym("x"), Props::REAL), ("y", sym("y"), Props::NONE)];
        let f = page.with("0", |_| term_of(&right(&self.reading, page)?, &letters, page.params)).ok()?;
        let start = self.reading.conds.iter().find(|k| k.0 == 0)?.2.clone();
        // h(t) = F(t, w₁)、g(w) = F(t₁, w)/F(t₁, w₁)。0 にならない点 t₁・w₁ を選ぶ
        let at = |t: &Term, v: &str, a: &Term| diff::subst_checked(t, v, a).ok().map(|t| neat(&t));
        let fixed = |a: &Term, b: &Term| at(&f, "x", a).and_then(|t| at(&t, "y", b)).filter(|t| !t.is_zero());
        let (t1, w1, c) = [self.from.clone(), Term::int(1), Term::int(2)].iter().find_map(|a| [start.clone(), Term::int(1), Term::int(2)].iter().find_map(|b| fixed(a, b).map(|c| (a.clone(), b.clone(), c))))?;
        let h = at(&f, "y", &w1)?;
        let g = neat(&div(at(&f, "x", &t1)?, c));
        let gap = sub(f, mul(vec![h.clone(), g.clone()]));
        if !crate::exact::vanish::vanishes(&gap) && !crate::exact::vanish::vanishes(&neat(&commands::expand(&gap))) {
            return None;
        }
        let left = crate::exact::integrate::antiderivative(&neat(&pow(g, Term::int(-1))), "y").ok()??;
        let along = crate::exact::integrate::antiderivative(&h, "x").ok()??;
        let left = super::deform::unsigned(&left);
        let along = super::deform::unsigned(&along);
        // G(w) = G(w₀) + H(t) − H(t₀)
        let right = crate::exact::term::add(vec![at(&left, "y", &start)?, along.clone(), neg(at(&along, "x", &self.from)?)]);
        // G が a·ln(bw)・a·arctan(bw) + 定数なら、逆関数で
        let mut calls = Vec::new();
        inverse_calls(&left, &mut calls);
        if let [Term::Fn(func, v)] = calls.as_slice() {
            let held = replaced(&left, &calls[0]);
            let c = solve::poly_in(&held, "zzl").filter(|c| c.len() == 2 && !c.iter().any(|t| solve::contains(t, "y")))?;
            let inner = solve::poly_in(&v[0], "y").filter(|c| c.len() == 2 && !c.iter().any(|t| solve::contains(t, "y")))?;
            let value = neat(&div(sub(right, c[0].clone()), c[1].clone()));
            let back = match func {
                Func::Ln => pow(Term::Atom(Atom::E), value),
                Func::Atan => crate::exact::term::call(Func::Tan, vec![value]),
                _ => return None,
            };
            return Some(neat(&div(sub(back, inner[0].clone()), inner[1].clone())));
        }
        self.rooted(&sub(left, right))
    }

    /// 陰の形 $F(x,y)=0$ が $y$ の累乗 1 つ（$ay^n+b(x)=0$・$ay^{-n}+b(x)=0$）なら、初めの値に合う根
    fn rooted(&self, f: &Term) -> Option<Term> {
        let flipped = |t: &Term| commands::expand(&diff::subst(t, "y", &pow(sym("y"), Term::int(-1))));
        let (c, under) = match solve::poly_in(f, "y") {
            Some(c) => (c, false),
            None => (solve::poly_in(&flipped(f), "y")?, true),
        };
        let n = c.len() - 1;
        if n == 0 || c[1..n].iter().any(|t| !t.is_zero()) {
            return None;
        }
        // y^n = q(x) を、初めの点での値 q(t₀) で割って、主値の根を 1 のまわりに置く
        let q = neat(&div(neg(c[0].clone()), c[n].clone()));
        // 1 次なら、根は要らない（w(0) = 0 でもよい）
        if n == 1 {
            return Some(neat(&if under { pow(q, Term::int(-1)) } else { q }));
        }
        let first = diff::subst_checked(&q, "x", &self.from).ok().map(|t| neat(&t))?;
        let start = self.reading.conds.iter().find(|k| k.0 == 0)?.2.clone();
        let value = mul(vec![if under { pow(start, Term::int(-1)) } else { start }, pow(neat(&div(q, first)), Term::rat(1, n as u64))]);
        Some(neat(&if under { pow(value, Term::int(-1)) } else { value }))
    }

    /// 経路に沿って続けた、`k` 階の導関数の値
    pub(crate) fn value(&self, route: &Route, k: usize, page: &Page) -> Result<Found, String> {
        let trip = self.follow(route, STEPS)?;
        if let Some(stop) = &trip.stop {
            return Err(format!("{}{}", route.name.as_deref().map_or(String::new(), |n| format!("{}: ", crate::expand::screen_name(n))), self.halted(&trip, stop)));
        }
        let near = match trip.end.w.get(k) {
            Some(v) => c64(*v),
            None if k == self.order => self.flow.slope(&trip.end).map(|v| c64(v[k - 1])).ok_or("この点では、導関数の値がありません")?,
            None => return Err(format!("{} 階より高い導関数の値は、書いた方程式からは求めていません", self.order)),
        };
        let path = Path { point: &route.point, t: &route.letter, ends: [&route.ends[0], &route.ends[1]] };
        let exact = self.formula(page, |phi| {
            let phi = (0..k).try_fold(super::deform::unsigned(&phi), |p, _| diff::diff(&p, "x")).ok()?;
            let v = carried::follow(page, &text(&phi), "x", &path).ok()?.last?;
            number(&v).filter(|n| (n - near).norm() <= 1e-8 * (1.0 + near.norm()))?;
            Some(neat(&v))
        });
        let (who, t) = (self.who(), self.time());
        let mut note = match &route.name {
            Some(n) => format!("{who} は、{} に沿って続けた値です（{t} = {} から {} まで）", crate::expand::screen_name(n), shown(self.t0), shown(route.at(1.0))),
            None => format!("{who} は、{t} = {} から {} へまっすぐ続けた値です", shown(self.t0), shown(route.at(1.0))),
        };
        // 実数の時間をまっすぐ進むだけなら、経路の違いは言わない
        let real = route.name.is_none() && self.t0.im == 0.0 && route.at(1.0).im == 0.0;
        if real {
            note = format!("{who} は、微分方程式の行の、条件で決まる解です");
        }
        if let Some(b) = self.flow.found(&trip).into_iter().find(|s| !real && matches!(s.kind, Kind::Branch { .. })) {
            note += &format!("。{t} = {} のまわりを回ると値が変わるので、経路が違えば、同じ点でも違う値になりえます", shown(c64(b.at)));
        }
        Ok(Found { exact, near, note })
    }

    /// 初期条件の点から `to` までの、まっすぐな経路
    pub(crate) fn straight(&self, to: &str, page: &Page) -> Result<Route, String> {
        let letter = ["tau", "sigma", "rho", "kappa"].into_iter().find(|n| page.free(n)).ok_or("文字が足りません")?;
        let from = text(&self.from);
        Route::new(None, (format!("{from}+(({to})-{from})*{{{letter}}}"), letter.into(), "0".into(), "1".into()), page)
    }
}

/// y の入った ln・arctan の全部
fn inverse_calls(t: &Term, out: &mut Vec<Term>) {
    match t {
        Term::Fn(Func::Ln | Func::Atan, _) if solve::contains(t, "y") => {
            if !out.contains(t) {
                out.push(t.clone());
            }
        }
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().for_each(|t| inverse_calls(t, out)),
        Term::Pow(a, b) => {
            inverse_calls(a, out);
            inverse_calls(b, out);
        }
        _ => {}
    }
}

/// 式の中の `node` を、文字 `zzl` に
fn replaced(t: &Term, node: &Term) -> Term {
    if t == node {
        return sym("zzl");
    }
    match t {
        Term::Add(v) => crate::exact::term::add(v.iter().map(|t| replaced(t, node)).collect()),
        Term::Mul(v) => mul(v.iter().map(|t| replaced(t, node)).collect()),
        _ => t.clone(),
    }
}

/// 値を聞いている所 1 つ
struct Ask {
    /// 文の中の始まりと終わり（文字）
    from: usize,
    to: usize,
    primes: usize,
    route: Route,
}

/// 行の中の `w(式)`・「w の C に沿った解析接続」
fn asks(line: &str, eq: &Equation, page: &Page, plain: bool) -> Result<Vec<Ask>, String> {
    let mut out = Vec::new();
    let count = |t: &str| t.chars().count();
    if let Some((from, to, path, end)) = carried::find(line) {
        let own = Scan::new(&line[from..to]);
        let head = own.as_ref().filter(|s| s.tok(0) == Some(&Tok::Var(eq.name.clone()))).map(|s| (s.after_primes(0), s.len_tokens(), s.names()));
        if let Some((after, n, names)) = head {
            if n == after || n == after + 3 && names.last() == Some(&eq.var) {
                let name = crate::views::set_of_sets::name_of(&path).ok_or("続ける経路の名前を書いてください（C に沿った…）")?;
                let shown = crate::expand::screen_name(&name);
                let way = path_of(&name, page).ok_or_else(|| format!("経路 {shown} が決まっていません。{shown}: {} = 1 − e^{{−is}}, 0 ≤ s ≤ π のような行を足してください", eq.time()))?;
                out.push(Ask { from: count(&line[..from]), to: count(&line[..end]), primes: after - 1, route: Route::new(Some(name), way, page)? });
            }
        }
        return Ok(out);
    }
    let Some(s) = Scan::new(line) else { return Ok(out) };
    let mut done = 0;
    for k in s.uses(&eq.name) {
        let open = s.after_primes(k);
        if s.start(k) < done || s.tok(open) != Some(&Tok::LParen) {
            continue;
        }
        let Some(end) = s.close(open) else { continue };
        let arg = s.chars(s.end(open), s.start(end));
        // C(2π): 経路の途中の点まで
        let inner = Scan::new(&arg);
        let along = inner.as_ref().and_then(|a| match a.tok(0) {
            Some(Tok::Var(c)) if a.tok(1) == Some(&Tok::LParen) && a.close(1) == Some(a.len_tokens() - 1) => path_of(c, page).map(|p| (c.clone(), p, a.chars(a.end(1), a.start(a.len_tokens() - 1)))),
            _ => None,
        });
        let route = if let Some((c, (point, t, a, b), to)) = along {
            if !names(&to).iter().all(|n| page.taken(n)) {
                continue;
            }
            let route = Route::new(Some(c.clone()), (point, t.clone(), a, to.clone()), page)?;
            let last = page.term(&b, &[]).ok().and_then(|t| number(&t)).map(|v| v.re);
            let [lo, hi] = route.range;
            if hi < lo || last.is_some_and(|l| hi > l + 1e-12 * (1.0 + l.abs())) {
                return Err(format!("{t} = {to} は、{} の範囲の外です", crate::expand::screen_name(&c)));
            }
            route
        } else {
            if !plain || !names(&arg).iter().all(|n| page.taken(n)) {
                continue;
            }
            let at = page.with(&arg, |t| crate::equation::eval_constant_complex(t, page.params));
            let Ok(at) = at else { continue };
            // 実数の点は、今までの道が答えられないとき（条件が別の行・解の式が陽でない）だけ
            if at.im == 0.0 && !complex(eq) && !eq.reading.apart && (eq.explicit(page) || eq.stepped(at.re, page)) {
                continue;
            }
            eq.straight(&arg, page)?
        };
        done = s.end(end);
        out.push(Ask { from: s.start(k), to: done, primes: open - k - 1, route });
    }
    Ok(out)
}

/// 式か条件に虚数単位のある方程式か（実の時間の経路は、実数の解だけを出す）
fn complex(eq: &Equation) -> bool {
    flow::tokens_i(&eq.reading.shape) || eq.w0.iter().any(|w| w.im != 0.0) || eq.t0.im != 0.0
}

fn literal(z: C) -> String {
    format!("(({:.17})+({:.17})*i)", z.re, z.im)
}

pub(super) fn read(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    if !page.lines.iter().any(|l| looks(l)) || !rows.iter().any(|r| r.contains('(') || r.contains("に沿")) {
        return Ok(edit);
    }
    for l in page.lines.iter().filter(|l| looks(l)) {
        let Some(name) = unknown(l, page) else { continue };
        let wanted: Vec<usize> = (0..rows.len()).filter(|k| rows[*k].trim() != l && !looks_for(&rows[*k], &name, page) && names(&rows[*k]).contains(&name)).collect();
        if wanted.is_empty() {
            continue;
        }
        let others = Page { lines: page.lines.iter().filter(|x| !wanted.iter().any(|k| rows[*k].trim() == **x)).cloned().collect(), params: page.params };
        // 値を聞いている所が無ければ、読めない方程式の誤りは出さない
        let hinted = |k: &usize| rows[*k].contains("に沿") || Scan::new(&rows[*k]).is_some_and(|s| s.uses(&name).any(|j| s.tok(s.after_primes(j)) == Some(&Tok::LParen)));
        let eq = match equation(l, &others) {
            Ok(Some(eq)) => eq,
            Ok(None) => continue,
            // 読めない方程式でも、複素の時間の値を聞いていれば、わけを言う（実数の時間の値は、今までの道）
            Err(why) if wanted.iter().any(|k| nonreal(&rows[*k], &name, &others)) => return Err(why),
            Err(_) => continue,
        };
        // 今までの道が式で答えるもの（i のある線形の方程式）は、そのまま
        let plain = flow::solution(l, &others).is_none();
        for k in wanted.into_iter().filter(hinted) {
            let row = rows[k].trim();
            let found = asks(row, &eq, &others, plain)?;
            if found.is_empty() {
                continue;
            }
            if let Some(r) = settled_row(row, &found, &eq, &others)? {
                let (text, mut told) = r;
                told.uses(names(l).into_iter().chain(found.iter().flat_map(|a| a.route.name.clone().into_iter().chain(names(&a.route.point)))).filter(|n| page.taken(n)));
                edit.rows.push((k, text, told));
            }
        }
        break;
    }
    Ok(edit)
}

/// 実数でない時間での値 `name(…)` か、経路に沿った値を聞いているか
fn nonreal(row: &str, name: &str, page: &Page) -> bool {
    row.contains("に沿")
        || Scan::new(row).is_some_and(|s| {
            s.uses(name).any(|k| {
                let open = s.after_primes(k);
                s.tok(open) == Some(&Tok::LParen)
                    && s.close(open).is_some_and(|e| {
                        let arg = s.chars(s.end(open), s.start(e));
                        page.with(&arg, |t| crate::equation::eval_constant_complex(t, page.params)).is_ok_and(|v| v.im != 0.0)
                    })
            })
        })
}

/// `name` の方程式の行か（値を聞く行 `w(i)=…` と分ける）
fn looks_for(row: &str, name: &str, page: &Page) -> bool {
    let sheet = crate::textbook::Sheet::new(page.params, &page.lines, &[]);
    looks(row) && crate::textbook::ode_shape(row, &sheet).is_some_and(|s| s.1.iter().any(|n| n.0 == name))
}

/// 聞いている所を値にした行
fn settled_row(row: &str, found: &[Ask], eq: &Equation, page: &Page) -> Result<Option<(String, Told)>, String> {
    let mut told = Told::default();
    let values = found.iter().map(|a| eq.value(&a.route, a.primes, page)).collect::<Result<Vec<_>, _>>()?;
    for v in &values {
        told.note(v.note.clone());
    }
    let cs: Vec<char> = row.chars().collect();
    let put = |exact: bool| -> String {
        let (mut out, mut at) = (String::new(), 0);
        for (a, v) in found.iter().zip(&values) {
            out.extend(&cs[at..a.from]);
            out += &match &v.exact {
                Some(t) if exact => text(t),
                _ => literal(v.near),
            };
            at = a.to;
        }
        out.extend(&cs[at..]);
        // 「…は −1」の書き方
        match out.split_once("は") {
            Some((l, r)) if row.contains("に沿") => format!("{l}={}", r.trim()),
            _ => out,
        }
    };
    if values.iter().all(|v| v.exact.is_some()) {
        return Ok(Some((put(true), told)));
    }
    let new = put(false);
    if let [a] = found {
        if a.from == 0 && a.to == cs.len() {
            return Ok(Some((said(format!("約 {}（解の式が無いので、級数で求めた近似の値です。{}）", shown(values[0].near), values[0].note), ""), Told { notes: Vec::new(), ..told })));
        }
    }
    let Some((a, b)) = sides(&new) else {
        return Err(format!("{} の値は近似（約 {}）でしか分からないので、この式の中では使えません", eq.who(), shown(values[0].near)));
    };
    let side = |t: &str| page.with(t, |t| crate::equation::eval_constant_complex(t, page.params));
    let (a, b) = (side(a)?, side(b)?);
    let kind = if (a - b).norm() > 1e-6 * (1.0 + a.norm() + b.norm()) {
        format!("成り立たない（偽）。左辺は約 {}、右辺は約 {}", shown(a), shown(b))
    } else {
        format!("数値では決められません（両辺とも約 {} で、数値では合いますが、解の式が無いので、等しいことは示せません）", shown(a))
    };
    Ok(Some((said(kind, ""), told)))
}
