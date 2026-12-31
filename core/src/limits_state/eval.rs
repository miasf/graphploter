//! 式から、値の状態を求める（積分・主値・有限部分・級数・極限と、その四則）。
//!
//! 積分する順・極限を取る順は、**書いたとおり**に計算する（[`Converter::keep_order`]）。順を替えて楽な形にしない（D4）。
//! 答えが出ないときは [`Stop::NotFound`]（理由つき）。

use super::{cases, ends, parts, State};
use crate::eval::Params;
use crate::exact::assume::{self, Props, Sign};
use crate::exact::convert::Converter;
use crate::exact::limit::Point;
use crate::exact::num::{Int, Rat};
use crate::exact::term::{pow, Term};
use crate::exact::{multiple, Stop};
use crate::expand::Def;
use crate::parser::{BinOp, Expr};

/// 1 つの行に使ってよい仕事の量（ネイティブで 1 秒ほど、式の大きさによる）
pub(crate) const WORK: u64 = 2_500_000;
/// もう答えのある行を確かめ直すときの仕事の量（スライダーを動かすたびに流れるので、軽く）
pub(crate) const LIGHT_WORK: u64 = 300_000;

/// 積分の約束
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Way {
    /// 広義積分（端ごとに別々に）
    Improper,
    /// 主値
    Principal,
    /// 有限部分
    FinitePart,
}

/// 積分の命令の名前
pub(crate) fn way(op: &str) -> Option<Way> {
    match op {
        "int" => Some(Way::Improper),
        "pvint" => Some(Way::Principal),
        crate::parser::FP_INT => Some(Way::FinitePart),
        _ => None,
    }
}

fn nf(m: impl Into<String>) -> Stop {
    Stop::NotFound(m.into())
}

/// 状態を求める道具
pub(crate) struct Reader<'a> {
    pub c: Converter<'a>,
    /// 行の下に添える文（「主値（PV）なら 0」など）
    pub notes: Vec<String>,
    depth: usize,
}

/// 式の状態と添える文を、仕事の量 `work` の中で求める
pub(crate) fn of_expr(e: &Expr, params: &Params, work: u64) -> (Result<State, Stop>, Vec<String>) {
    let defs = crate::expand::current_defs();
    let (out, _) = crate::exact::with_work_limit(work, || {
        let mut r = Reader::new(&defs, params);
        let e = &crate::views::with_members(&defs, params, e);
        // 部分和で決めた数列 a_n の極限は、右辺に開いて
        let e = &e.rewrite(&|e| match e {
            Expr::Binder { op, var, args, body } if matches!(op.as_str(), "lim" | "seqlim") && matches!(args.as_slice(), [to] if to.infinity_sign() == Some(1)) => {
                crate::exact::partial_sums::opened(&defs, var, body).map(|b| Expr::Binder { op: op.clone(), var: var.clone(), args: args.clone(), body: Box::new(b) })
            }
            _ => None,
        });
        // 決めた部分和の極限 lim_{N→∞} S(N,1) は、級数の状態で
        let series = match e {
            Expr::Binder { op, var, args, body } if matches!(op.as_str(), "lim" | "seqlim") && matches!(args.as_slice(), [to] if to.infinity_sign() == Some(1)) => crate::exact::convert::endless_sums(&defs, var, body),
            _ => None,
        };
        // 級数どうしの ∞ − ∞ は、極限の値を決めない（$\sum_{k=1}^{n+2}k-\sum_{k=1}^nk\to\infty$）
        let s = match series.map(|x| r.state(&x)) {
            Some(Ok(State::Cancels)) | None => r.state(e),
            Some(s) => s,
        };
        let s = if crate::exact::exhausted() { Err(Stop::TimeUp) } else { s };
        (s, r.notes)
    });
    out
}

/// 有限部分の積分 `@fpint(t, a, b) 項`・主値 `@pvint` の値（数）
pub(crate) fn agreed_value(op: &str, var: &str, args: &[Expr], body: &Expr, params: &Params) -> Result<Term, String> {
    let e = Expr::Binder { op: op.into(), var: var.into(), args: args.to_vec(), body: Box::new(body.clone()) };
    match of_expr(&e, params, WORK).0 {
        Ok(State::Value(t)) if t.is_number() => Ok(t),
        Ok(s) => Err(format!("有限部分の値がありません（{}）", s.told())),
        Err(Stop::NotFound(m) | Stop::NotExist(m)) => Err(format!("有限部分（f.p.）を計算できません: {m}")),
        Err(Stop::TimeUp) => Err("有限部分（f.p.）の計算が大きすぎるので、止めました".into()),
    }
}

/// 積分・級数・極限の記法があるか
pub(crate) fn endless(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        let hit = match x {
            Expr::Binder { op, args, .. } => way(op).is_some() && args.len() == 2
                || matches!(op.as_str(), "lim" | "seqlim" | "lebint" | "limsup" | "liminf")
                || matches!(op.as_str(), "sum" | "prod") && args.get(1).is_some_and(|h| h.infinity_sign() == Some(1)),
            _ => false,
        };
        found.set(found.get() || hit);
        None
    });
    found.get()
}

/// 積分・級数・極限の中に、また積分・級数・極限があるか
pub(crate) fn nested(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        if let Expr::Binder { op, body, .. } = x {
            found.set(found.get() || (way(op).is_some() || matches!(op.as_str(), "sum" | "lim" | "seqlim")) && endless(body));
        }
        None
    });
    found.get()
}

impl<'a> Reader<'a> {
    pub(crate) fn new(defs: &'a crate::expand::Defs, params: &'a Params) -> Self {
        let mut c = Converter::new(defs, params);
        c.keep_order = true;
        Reader { c, notes: Vec::new(), depth: 0 }
    }

    pub(crate) fn state(&mut self, e: &Expr) -> Result<State, Stop> {
        if self.depth > 24 {
            return Err(nf("式の入れ子が深すぎます"));
        }
        self.depth += 1;
        let r = self.state_inside(e);
        self.depth -= 1;
        r
    }

    fn state_inside(&mut self, e: &Expr) -> Result<State, Stop> {
        if let Some(s) = e.infinity_sign() {
            return Ok(State::Infinite(s > 0));
        }
        if !endless(e) {
            // 名前で書いた値・関数の中に積分があるか
            let inside = match e {
                Expr::Var(n) => match self.c.context().0.get(n) {
                    Some(Def::Value(v)) if endless(v) => Some(v.clone()),
                    _ => None,
                },
                Expr::Apply { .. } => crate::expand::inlined(e).filter(endless),
                _ => None,
            };
            return match inside {
                Some(v) => self.state(&v),
                None => self.c.term(e).map(State::Value),
            };
        }
        match e {
            Expr::Neg(a) => Ok(self.state(a)?.negated()),
            Expr::Bin(BinOp::Add, a, b) => Ok(self.state(a)?.plus(self.state(b)?)),
            Expr::Bin(BinOp::Sub, a, b) => Ok(self.state(a)?.plus(self.state(b)?.negated())),
            Expr::Bin(BinOp::Mul, a, b) => {
                let (a, b) = (self.state(a)?, self.state(b)?);
                product(a, b)
            }
            Expr::Bin(BinOp::Div, a, b) => {
                let (a, b) = (self.state(a)?, self.state(b)?);
                match b {
                    State::Value(t) if t.is_zero() => Err(nf("0 で割っています")),
                    State::Value(t) => product(a, State::Value(pow(t, Term::int(-1)))),
                    _ => Err(nf("値が有限の数でない式で割っているので、決められません")),
                }
            }
            Expr::Binder { op, var, args, body } if args.len() == 2 && way(op).is_some() => {
                let way = way(op).unwrap_or(Way::Improper);
                self.integral(way, var, &args[0], &args[1], body)
            }
            Expr::Binder { op, var, args, body } if op == "lebint" => self.over_set(var, args, body),
            Expr::Binder { op, var, args, body } if op == "sum" && args.len() == 2 => self.series(var, &args[0], body),
            Expr::Binder { op, var, args, body } if matches!(op.as_str(), "lim" | "seqlim") => self.limit(op == "seqlim", var, args, body),
            Expr::Binder { op, var, args, body } if op == "prod" && args.len() == 2 => match self.c.term(e) {
                Ok(t) => Ok(State::Value(t)),
                Err(why) => self.product_tail(var, &args[0], body)?.ok_or(why),
            },
            // 上極限・下極限は、限りが無ければ ±∞
            Expr::Binder { op, .. } if matches!(op.as_str(), "limsup" | "liminf") => match self.c.term(e) {
                Err(Stop::NotExist(why)) if why.starts_with("+∞") => Ok(State::Infinite(true)),
                Err(Stop::NotExist(why)) if why.starts_with("−∞") => Ok(State::Infinite(false)),
                t => t.map(State::Value),
            },
            _ => self.c.term(e).map(State::Value),
        }
    }

    fn point(&mut self, e: &Expr) -> Result<Point, Stop> {
        Ok(match e.infinity_sign() {
            Some(s) => if s > 0 { Point::PlusInf } else { Point::MinusInf },
            None => Point::Finite(self.c.term(e)?),
        })
    }

    fn integral(&mut self, way: Way, var: &str, lo: &Expr, hi: &Expr, body: &Expr) -> Result<State, Stop> {
        let (a, b) = (self.point(lo)?, self.point(hi)?);
        let props = match (self.c.end_sign(&a), self.c.end_sign(&b)) {
            (Some(p), Some(q)) => assume::interval_props(p, q),
            _ => Props::NONE,
        };
        let range = [multiple::Step::Range(var.to_string(), a.clone(), b.clone())];
        let f = self.c.under(var, props, |c| multiple::with_outer(&range, || c.symbol_body(var, body)));
        match f {
            Ok(f) => {
                if endless(body) {
                    let inside = cases::midpoints(&f, var, &a, &b)?;
                    self.formula_holds(var, &inside, body, &f)?;
                }
                let old = self.c.assume.set(var, props);
                let r = self.over(way, &f, var, &a, &b);
                self.c.assume.restore(var, old);
                r
            }
            Err(Stop::TimeUp) => Err(Stop::TimeUp),
            // 中身が、変数の値で場合の分かれる極限・級数（$\lim_{n\to\infty}x^n$）
            Err(e) if way == Way::Improper && endless(body) => self.pointwise(var, &a, &b, body).map_err(|o| if o == Stop::TimeUp { o } else { e }),
            Err(e) => Err(e),
        }
    }

    /// 1 変数の積分 $\int_a^bf\,dx$
    pub(super) fn over(&mut self, way: Way, f: &Term, x: &str, a: &Point, b: &Point) -> Result<State, Stop> {
        use std::cmp::Ordering;
        let order = crate::exact::definite::cmp_points(a, b);
        if order == Some(Ordering::Greater) {
            return Ok(self.over(way, f, x, b, a)?.negated());
        }
        if order == Some(Ordering::Equal) {
            return Ok(State::Value(Term::zero()));
        }
        let asm = self.c.assume.clone();
        match way {
            Way::Principal => return parts::principal(f, x, a, b, &asm),
            Way::FinitePart => return parts::finite_part(f, x, a, b, &asm),
            Way::Improper => {}
        }
        // 振れ幅が限りなく大きくなる $\cos(ax)e^{x^2}$
        if let Some(Err(Stop::NotExist(_))) = crate::exact::fourier::waved_gauss(f, x, a, b, &asm) {
            return Ok(State::Oscillates);
        }
        let known = multiple::definite(f, x, a, b, &asm);
        match known {
            Ok(t) => return Ok(State::Value(t)),
            Err(Stop::TimeUp) => return Err(Stop::TimeUp),
            Err(_) if order.is_none() => return Err(nf("積分の端の大小が決まりません")),
            Err(_) => {}
        }
        let s = parts::improper(f, x, a, b, &asm)?;
        if s == State::Finite && matches!((a, b), (Point::Finite(t), Point::PlusInf) if t.is_zero()) && parts::folds_to_zero(f, x) {
            return Ok(State::Value(Term::zero()));
        }
        if s == State::Cancels {
            if let Ok(p) = parts::principal(f, x, a, b, &asm) {
                self.note(match &p {
                    State::Value(t) => format!("主値（PV）なら {}", super::number(t)),
                    s => format!("主値（PV）でも {}", s.told()),
                });
            }
        }
        Ok(s)
    }

    /// 内側の積分・級数を文字のまま開いた式 `f` が、文字に数 `at` を入れて求めた値と同じか。内側の特異点が、外側の文字の値によって
    /// 区間に入ったり出たりすると、開いた式は途中から成り立たない（$\int_0^{10}\!\int_0^1\frac{dy\,dx}{(y-x)^2}$）
    fn formula_holds(&mut self, var: &str, at: &[Term], body: &Expr, f: &Term) -> Result<(), Stop> {
        for v in at {
            let old = self.c.hold(var, v.clone(), Props::NONE);
            let kept = self.notes.len();
            let s = self.state(body);
            self.notes.truncate(kept);
            self.c.release(var, old);
            let want = crate::exact::diff::subst_checked(f, var, v).map_err(|()| nf("内側の値が決まらない所があります"))?;
            match s {
                Ok(State::Value(s)) if super::same_value(&s, &want) == Some(true) => {}
                Err(Stop::TimeUp) => return Err(Stop::TimeUp),
                _ => return Err(nf("内側の積分・級数の値を、外側の変数のすべての値では確かめられません")),
            }
        }
        Ok(())
    }

    fn note(&mut self, s: String) {
        if !self.notes.contains(&s) {
            self.notes.push(s);
        }
    }

    /// 集合の上の積分 `@lebint(ℝ; {dx}; x) f`: 区間を並べた集合なら、区間ごとの広義積分の和（点は測度 0）
    fn over_set(&mut self, var: &str, args: &[Expr], body: &Expr) -> Result<State, Stop> {
        let refuse = || nf("この集合の上の積分の状態は、まだ決められません");
        let [set, m] = args else { return Err(refuse()) };
        // くり返しの積分は、書いた順のままの ∫ と点の値の和に（文書 41 の CG9）
        if let Some(e) = crate::views::measure::lowered(var, args, body, self.c.context().1) {
            return self.state(&e);
        }
        if !matches!(m, Expr::Var(m) if m == "dx") {
            return Err(refuse());
        }
        let set = crate::views::measure::set_of(set).ok_or_else(refuse)?;
        let ends = crate::views::line_ends(&set, self.c.context().1).ok_or_else(refuse)?;
        let mut total = State::Value(Term::zero());
        for (lo, hi) in &ends {
            if lo.0 < hi.0 {
                total = total.plus(self.integral(Way::Improper, var, &lo.1, &hi.1, body)?);
            }
        }
        // 区間ごとに分けたときの主値は、書いた積分の主値ではない
        if ends.len() != 1 {
            self.notes.retain(|n| !n.starts_with("主値"));
        }
        Ok(total)
    }

    /// 中身が変数の値で場合の分かれる極限・級数の積分: 場合ごとの区間に分ける（境目の点は面積 0）
    fn pointwise(&mut self, var: &str, a: &Point, b: &Point, body: &Expr) -> Result<State, Stop> {
        let list = cases::of_binder(self, body, var)?;
        let mut total = State::Value(Term::zero());
        for (lo, hi, s) in cases::inside(&list, a, b)? {
            let f = match s {
                State::Value(t) => t,
                State::Infinite(up) => {
                    total = total.plus(State::Infinite(up));
                    continue;
                }
                s => return Err(nf(format!("中身の値がない所があります（{}）", s.told()))),
            };
            total = total.plus(self.over(Way::Improper, &f, var, &lo, &hi)?);
        }
        Ok(total)
    }

    fn series(&mut self, var: &str, lo: &Expr, body: &Expr) -> Result<State, Stop> {
        let a = self.c.integer(lo, "Σ の下端")?;
        let range = [multiple::Step::Range(var.to_string(), Point::Finite(Term::Num(Rat::from(a.clone()))), Point::PlusInf)];
        let t = match self.c.under(var, assume::index_props(&a), |c| multiple::with_outer(&range, || c.symbol_body(var, body))) {
            // 端のそばだけでなく、下端から先の全部で同じ式のときだけ
            Err(e @ Stop::NotFound(_)) => self.whole_formula(var, &a, body).ok_or(e)?,
            t => t?,
        };
        if endless(body) {
            self.formula_holds(var, &[Term::int(1000), Term::int(1_000_003)], body, &t)?;
        }
        series_state(&t, var, &a)
    }

    fn limit(&mut self, sequence: bool, var: &str, args: &[Expr], body: &Expr) -> Result<State, Stop> {
        // 番号を使う漸化式の項は、一般項に。集中する核・相似変換の極限
        let general = if args.first().is_some_and(|t| t.infinity_sign() == Some(1)) { crate::exact::limit_methods::with_general_terms(&mut self.c, var, body) } else { None };
        let body = general.as_ref().unwrap_or(body);
        match crate::exact::limit_methods::limit_of(&mut self.c, var, args, body) {
            Some(Ok(v)) => return Ok(State::Value(v)),
            Some(Err(Stop::NotExist(why))) if why.starts_with("+∞") => return Ok(State::Infinite(true)),
            Some(Err(Stop::NotExist(why))) if why.starts_with("−∞") => return Ok(State::Infinite(false)),
            _ => {}
        }
        let main = crate::views::landau::theorems::main_part(var, args, body, self.c.params);
        let body = main.as_ref().unwrap_or(body);
        let (to, side) = match args {
            [t] => (t, 0),
            [t, s] => (t, if s.is_minus_one() { -1 } else { 1 }),
            _ => return Err(nf("極限の書き方が違います")),
        };
        let p = self.point(to)?;
        if side != 0 && !matches!(p, Point::Finite(_)) {
            return Err(nf("∞ には片側がありません"));
        }
        let sequence = sequence || (var == "n" && matches!(p, Point::PlusInf));
        let t = match self.limit_body(var, &p, side, sequence, body) {
            Err(e @ Stop::NotFound(_)) => match self.near_formula(var, &p, side, body) {
                Some(t) => t,
                None => return if matches!(p, Point::PlusInf) { self.partial_product(var, body)?.ok_or(e) } else { Err(e) },
            },
            t => t?,
        };
        if endless(body) {
            let near: Vec<Term> = match &p {
                Point::PlusInf => vec![Term::int(1000), Term::int(1_000_003)],
                Point::MinusInf => vec![Term::int(-1000), Term::int(-1_000_003)],
                Point::Finite(c) => [1i64, -1].iter().filter(|s| side == 0 || i64::from(side) == **s).flat_map(|s| [1000u64, 1_000_003].map(|d| crate::exact::term::add(vec![c.clone(), Term::rat(*s, d)]))).collect(),
            };
            self.formula_holds(var, &near, body, &t)?;
        }
        ends::limit_state(&t, var, &p, side, sequence)
    }

    /// 部分積 $\prod_{k=a}^{n+c}t(k)$ の、$n\to\infty$ の状態（当てはまらなければ None）
    fn partial_product(&mut self, n: &str, body: &Expr) -> Result<Option<State>, Stop> {
        let Expr::Binder { op, var, args, body } = body else { return Ok(None) };
        let [lo, hi] = args.as_slice() else { return Ok(None) };
        let last = match hi {
            Expr::Var(v) => v == n,
            Expr::Bin(BinOp::Add | BinOp::Sub, v, c) => matches!((&**v, &**c), (Expr::Var(v), Expr::Num(_)) if v == n),
            _ => false,
        };
        if op != "prod" || !last || var == n || lo.uses_var(n) || body.uses_var(n) {
            return Ok(None);
        }
        self.product_tail(var, lo, body)
    }

    /// 終わりの無い積 $\prod_{k\ge a}(1+c_k)$ の状態を、$\sum c_k$ から。因子が全部正で $c_k$ の符号が先のほうで決まっているとき、
    /// $c_k\ge0$ で $\sum c_k$ が発散すれば $+\infty$（$\prod(1+c_k)\ge1+\sum c_k$）、$c_k\le0$ で発散すれば 0（$1-c\le e^{-c}$）、収束すれば有限の値
    fn product_tail(&mut self, var: &str, lo: &Expr, body: &Expr) -> Result<Option<State>, Stop> {
        let a = self.c.integer(lo, "Π の下端")?;
        let Ok(t) = self.c.under(var, assume::index_props(&a), |c| c.symbol_body(var, body)) else { return Ok(None) };
        let c = crate::exact::commands::expand(&crate::exact::term::add(vec![t, Term::int(-1)]));
        let Ok(sign @ (1 | -1)) = crate::exact::gruntz::sign_at_infinity(&c, var) else { return Ok(None) };
        // 因子が 1 つでも 0 や負なら、この決め方は使えない
        let positive = crate::parser::Formula::Quant {
            exists: false,
            var: var.into(),
            range: Some(Box::new(crate::parser::SetE::Inter(Box::new(crate::parser::SetE::Numbers('ℤ')), Box::new(crate::parser::SetE::Interval { lo: lo.clone(), hi: Expr::Num(f64::INFINITY), lo_open: false, hi_open: true })))),
            body: Box::new(crate::parser::Formula::Chain(crate::parser::Chain { exprs: vec![body.clone(), Expr::Num(0.0)], rels: vec![crate::parser::Rel::Gt], pos: vec![0; 2] })),
        };
        if crate::expand::isolated(|| crate::judge::truth(&positive, self.c.params)) != Some(true) {
            return Ok(None);
        }
        Ok(Some(match ends::converges(&ends::far_terms(&c, var), var)? {
            ends::Tail::Converges => State::Finite,
            ends::Tail::Diverges(up) if up == (sign > 0) => if up { State::Infinite(true) } else { State::Value(Term::zero()) },
            ends::Tail::Diverges(_) => return Ok(None),
        }))
    }

    /// 中身（前に掛かる因子と、積分・級数 1 つ）の、文字 `var` の条件つきの答えのうち、`p` のそばで成り立つ式
    fn near_formula(&mut self, var: &str, p: &Point, side: i32, body: &Expr) -> Option<Term> {
        self.with_factor(var, body, &|r| match p {
            Point::PlusInf => r.hi.is_none(),
            Point::MinusInf => r.lo.is_none(),
            Point::Finite(c) => r.holds_near(c, side),
        })
    }

    /// [`Self::near_formula`] の、番号 `from` から先の全部で成り立つ式
    fn whole_formula(&mut self, var: &str, from: &Int, body: &Expr) -> Option<Term> {
        let from = Term::Num(Rat::from(from.clone()));
        self.with_factor(var, body, &|r| r.hi.is_none() && r.holds_near(&from, 1) && r.contains(&from))
    }

    fn with_factor(&mut self, var: &str, body: &Expr, fits: &dyn Fn(&cases::Range) -> bool) -> Option<Term> {
        match body {
            Expr::Neg(a) => self.with_factor(var, a, fits).map(crate::exact::term::neg),
            Expr::Bin(op @ (BinOp::Mul | BinOp::Div), a, b) => {
                let (inner, other, turned) = if endless(a) { (a, b, false) } else { (b, a, true) };
                if endless(other) || turned && *op == BinOp::Div {
                    return None;
                }
                let t = self.with_factor(var, inner, fits)?;
                let old = self.c.hold(var, Term::Sym(var.to_string()), Props::REAL);
                let k = self.c.term(other);
                self.c.release(var, old);
                let k = k.ok()?;
                Some(crate::exact::term::mul(vec![t, if *op == BinOp::Div { pow(k, Term::int(-1)) } else { k }]))
            }
            e => {
                let list = cases::of_binder(self, e, var).ok()?;
                match list.iter().find(|r| fits(r))?.state.clone()? {
                    State::Value(t) => Some(t),
                    _ => None,
                }
            }
        }
    }

    /// 極限の中身を、変数を文字のままにした式に
    pub(super) fn limit_body(&mut self, var: &str, p: &Point, side: i32, sequence: bool, body: &Expr) -> Result<Term, Stop> {
        let props = if sequence {
            Props::NATURAL
        } else {
            match p {
                Point::PlusInf => assume::limit_props(Sign::Pos, true, side),
                Point::MinusInf => assume::limit_props(Sign::Neg, true, side),
                p => self.c.end_sign(p).map_or(Props::NONE, |s| assume::limit_props(s, false, side)),
            }
        };
        let body = &crate::exact::gruntz::asymptotic_sums(body, var);
        let near = multiple::near(var, p, side);
        self.c.under(var, props, |c| multiple::with_outer(&near, || c.symbol_body(var, body)))
    }
}

fn product(a: State, b: State) -> Result<State, Stop> {
    match (a, b) {
        (State::Value(a), State::Value(b)) => Ok(State::Value(crate::exact::term::mul(vec![a, b]))),
        (State::Value(c), s) | (s, State::Value(c)) => {
            if c.is_zero() {
                return if s == State::Finite { Ok(State::Value(Term::zero())) } else { Err(nf("0 × ∞ の形は、値が決まりません")) };
            }
            let up = super::apart(&c).ok_or_else(|| nf("掛ける数の符号が決まりません"))?;
            Ok(s.scaled(&c, up))
        }
        (State::Infinite(a), State::Infinite(b)) => Ok(State::Infinite(a == b)),
        (State::Finite, State::Finite) => Ok(State::Finite),
        _ => Err(nf("値の無い式の積は、決められません")),
    }
}

/// 下端から先のどの番号でも、項に値があるか（$\sum_{k\ge1}\frac1{k-5}$ は $k=5$ で値が無いので、$+\infty$ と言わない）
fn every_term_exists(t: &Term, n: &str, a: &Int) -> Result<(), Stop> {
    let from = Rat::from(a.clone()) - Rat::from_parts(Int::ONE, crate::exact::num::Nat::from(2u8));
    // 符号・公比の因子（$(-1)^n$・$r^n$）はどこでも値がある
    let (_, _, rest) = crate::exact::infinite_sum::split_geometric(t, n);
    let (points, _) = crate::exact::definite::split_points(&rest, n, &Point::Finite(Term::Num(from)), &Point::PlusInf)?;
    match points.iter().all(|p| p.as_rat().map_or(p.is_number(), |q| crate::exact::num::as_int(q).is_none())) {
        true => Ok(()),
        false => Err(nf("値の無い項があります")),
    }
}

/// $\sum_{n\ge a}t$ の状態
pub(super) fn series_state(t: &Term, n: &str, a: &Int) -> Result<State, Stop> {
    let t = &i64::try_from(a).map_or_else(|_| t.clone(), |from| ends::no_zero_powers(t, n, from));
    match crate::exact::infinite_sum::infinite_sum(t, n, a) {
        Ok(v) => return Ok(State::Value(v)),
        Err(Stop::TimeUp) => return Err(Stop::TimeUp),
        Err(_) => {}
    }
    every_term_exists(t, n, a)?;
    // 部分和の閉じた形があれば、その列の極限
    let last = "#N";
    let budget = crate::exact::Budget::new(400_000);
    if let Ok(Some(s)) = crate::exact::finite_sum::closed_form(t, n, &Term::Num(Rat::from(a.clone())), &Term::Sym(last.into()), &budget) {
        if let Ok(s) = ends::limit_state(&s, last, &Point::PlusInf, 0, true) {
            return Ok(s);
        }
    }
    match ends::alternating(&ends::far_terms(t, n), n) {
        Some(true) => return Ok(State::Finite),
        Some(false) => return Ok(State::Oscillates),
        None => {}
    }
    match ends::converges(&ends::far_terms(t, n), n)? {
        ends::Tail::Converges => Ok(State::Finite),
        ends::Tail::Diverges(up) => Ok(State::Infinite(up)),
    }
}
