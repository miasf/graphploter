//! 2 変数の関数の汎関数 $J(u)=\iint_DL(x,y,u,u_x,u_y,\dots)\,dA$ の微分（文書 41 の CG9）。
//!
//! - $DJ(u)[h]=\left.\frac d{d\varepsilon}J(u+\varepsilon h)\right|_{\varepsilon=0}$ は、中身を $\varepsilon$ で微分した $\iint_D$
//! - $\frac{\delta J}{\delta u}=\sum_{i,j}(-1)^{i+j}\partial_x^i\partial_y^j\frac{\partial G}{\partial h_{ij}}$（$G$ は上の中身。$\iint\lvert\nabla u\rvert^2$ なら $-2\Delta u$）
//! - 部分積分で出る端の項 $\oint_{\partial D}h\,(P\cdot n)\,ds$、$P=(G_{h_x},G_{h_y})$ は別に残ると言う。端の項を落とした
//!   $DJ(u)[h]=-2\iint h\,\Delta u\,dA$ は「偽」
//!
//! 中身の $u$・$u_x$・$u_{xy}$・$\frac{\partial u}{\partial x}$・$\nabla u$・$\Delta u$ を、$u(x,y)$ とその微分にそろえてから計算する。長方形の上の積分は、
//! 端の数が決まっていれば、式のまま（部分積分して）比べる。ほかの範囲は、中身が恒等的に同じか、差が 0 でない定数になる例があるかで決める

use std::collections::BTreeSet;

use super::super::calc::{Calc, Verdict};
use super::super::{answer, formula, function, show, taken, Answer};
use super::{Found, STEP};
use crate::exact::term::{add, mul, neg, Term};
use crate::expand::screen_name;
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE, Tok};
use crate::textbook::{Read, Sheet};

type R<T> = Result<T, String>;

fn var(n: &str) -> Expr {
    Expr::Var(n.into())
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

fn times(a: Expr, b: Expr) -> Expr {
    bin(BinOp::Mul, a, b)
}

fn plus(a: Expr, b: Expr) -> Expr {
    bin(BinOp::Add, a, b)
}

/// 積分する範囲
#[derive(Clone, PartialEq)]
enum Range {
    /// $[a,b]\times[c,d]$（x の端、y の端）
    Box([Expr; 4]),
    /// 条件の文（座標は x, y）
    Where(String),
}

/// 2 重積分 1 つ（中身の座標は x, y）
struct Piece {
    by: Expr,
    range: Range,
    body: Expr,
}

/// 2 変数の汎関数の定義か（$u$ の名前と右辺）
pub(super) fn functional(sheet: &Sheet, name: &str) -> Option<(String, String)> {
    let (args, right) = function(sheet, name)?;
    let [u] = args.as_slice() else { return None };
    let twice = right.contains("@intset((") || right.matches("@int(").count() >= 2;
    if !twice || right.contains("{by_") || right.contains("{form}") {
        return None;
    }
    let s = Scan::new(&right)?;
    // 2 変数の関数としての使い方が 1 つでもあるか
    let diff_ends: Vec<usize> = (0..s.len_tokens()).filter(|k| matches!(s.tok(*k), Some(Tok::Op(d)) if d == "diff")).filter_map(|k| s.close(k + 1)).collect();
    let many = s.uses(u).any(|k| {
        let before = (1..=5).filter_map(|j| k.checked_sub(j)).find_map(|j| match s.tok(j) {
            Some(Tok::LParen) => None,
            Some(Tok::Op(o)) => Some(matches!(o.as_str(), "grad" | "lap")),
            Some(Tok::RParen) => Some(diff_ends.contains(&j)),
            _ => Some(false),
        });
        let after = match s.tok(k + 1) {
            Some(Tok::Sub) => true,
            Some(Tok::LParen) => s.close(k + 1).is_some_and(|e| s.arguments(k + 1, e).len() == 2),
            _ => false,
        };
        before == Some(true) || after
    });
    // u だけの ∬ u² dA も
    let only = right.contains("@intset((x,y)") && s.uses(u).next().is_some();
    (many || only).then(|| (u.clone(), right.clone()))
}

/// 値が数か、平面のベクトル
enum V {
    S(Expr),
    T(Expr, Expr),
}

/// 中身の書き方をそろえる道具: `on(名前)` が Some なら、その名前は座標の関数で、$u(x,y)$ の代わりの式を返す
struct Dresser<'a> {
    on: &'a dyn Fn(&str) -> Option<Expr>,
}

fn partial(e: Expr, by: &str) -> Expr {
    Expr::Binder { op: "diff".into(), var: by.into(), args: Vec::new(), body: Box::new(e) }
}

impl Dresser<'_> {
    /// 添字の `x`・`xy`（積で届く）の、文字の並び
    fn letters(e: &Expr) -> Option<Vec<&'static str>> {
        match e {
            Expr::Var(v) => v.chars().map(|c| match c { 'x' => Some("x"), 'y' => Some("y"), _ => None }).collect(),
            Expr::Bin(BinOp::Mul, a, b) => Some([Self::letters(a)?, Self::letters(b)?].concat()),
            _ => None,
        }
    }

    fn number(&self, e: &Expr) -> R<Expr> {
        match self.value(e)? {
            V::S(e) => Ok(e),
            V::T(..) => Err("汎関数の中身は、数の式にしてください（∇u は、∥∇u∥²・∇u·∇h の形で使います）".into()),
        }
    }

    fn value(&self, e: &Expr) -> R<V> {
        let same = |e: Expr| Ok(V::S(e));
        match e {
            Expr::Var(n) => same((self.on)(n).unwrap_or_else(|| e.clone())),
            Expr::Prime { name, .. } if (self.on)(name).is_some() => Err(format!("{} は 2 変数の関数なので、{0}′ でなく {0}_x・{0}_y と書いてください", screen_name(name))),
            Expr::Index { name, index } => match ((self.on)(name), Self::letters(index)) {
                (Some(u), Some(by)) => same(by.into_iter().fold(u, partial)),
                _ => same(e.clone()),
            },
            Expr::Apply { name, primes: 0, args } if (self.on)(name).is_some() => {
                let own = (self.on)(name).ok_or("内部エラー: 関数の名前")?;
                let [a, b] = args.as_slice() else { return Err(format!("{} は 2 変数の関数にしてください", screen_name(name))) };
                if (a, b) == (&var("x"), &var("y")) {
                    return same(own);
                }
                same(Expr::Op { op: "at".into(), args: vec![own, var("x"), a.clone(), var("y"), b.clone()] })
            }
            Expr::Apply { name, primes, args } => same(Expr::Apply { name: name.clone(), primes: *primes, args: args.iter().map(|a| self.number(a)).collect::<R<_>>()? }),
            Expr::Neg(a) => Ok(match self.value(a)? {
                V::S(a) => V::S(crate::diff::neg(a)),
                V::T(a, b) => V::T(crate::diff::neg(a), crate::diff::neg(b)),
            }),
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => match (self.value(a)?, self.value(b)?) {
                (V::S(a), V::S(b)) => same(bin(*op, a, b)),
                (V::T(a, b), V::T(c, d)) => Ok(V::T(bin(*op, a, c), bin(*op, b, d))),
                _ => Err("数とベクトルは足せません".into()),
            },
            Expr::Bin(BinOp::Mul, a, b) => Ok(match (self.value(a)?, self.value(b)?) {
                (V::S(a), V::S(b)) => V::S(times(a, b)),
                (V::S(c), V::T(a, b)) | (V::T(a, b), V::S(c)) => V::T(times(c.clone(), a), times(c, b)),
                (V::T(a, b), V::T(c, d)) => V::S(plus(times(a, c), times(b, d))),
            }),
            Expr::Bin(BinOp::Div, a, b) => {
                let b = self.number(b)?;
                Ok(match self.value(a)? {
                    V::S(a) => V::S(bin(BinOp::Div, a, b)),
                    V::T(p, q) => V::T(bin(BinOp::Div, p, b.clone()), bin(BinOp::Div, q, b)),
                })
            }
            // |∇u|² は、根号を通さずに
            Expr::Bin(BinOp::Pow, a, n) => {
                let inside = match &**a {
                    Expr::Call(Func::Abs, v) => v.first(),
                    Expr::Op { op, args } if op == "norm" => args.first(),
                    _ => None,
                };
                if let (Some(v), Expr::Num(k)) = (inside, &**n) {
                    let half = k / 2.0;
                    if let (V::T(p, q), true) = (self.value(v)?, half.fract() == 0.0 && half >= 1.0) {
                        let square = plus(times(p.clone(), p), times(q.clone(), q));
                        return same(if half == 1.0 { square } else { bin(BinOp::Pow, square, Expr::Num(half)) });
                    }
                }
                match self.value(a)? {
                    V::S(a) => same(bin(BinOp::Pow, a, self.number(n)?)),
                    V::T(p, q) if **n == Expr::Num(2.0) => same(plus(times(p.clone(), p), times(q.clone(), q))),
                    V::T(..) => Err("ベクトルの累乗は、2 乗（内積）だけ使えます".into()),
                }
            }
            Expr::Call(f, args) if args.len() == 1 => match self.value(&args[0])? {
                V::S(a) => same(Expr::Call(*f, vec![a])),
                V::T(p, q) if *f == Func::Abs => same(Expr::Call(Func::Sqrt, vec![plus(times(p.clone(), p), times(q.clone(), q))])),
                V::T(..) => Err("ベクトルには、この関数を使えません".into()),
            },
            Expr::Call(f, args) => same(Expr::Call(*f, args.iter().map(|a| self.number(a)).collect::<R<_>>()?)),
            Expr::Binder { op, var: v, args, body } if op == "diff" => {
                let k = match args.as_slice() {
                    [] => 1,
                    [Expr::Num(k)] if k.fract() == 0.0 && (1.0..=6.0).contains(k) => *k as usize,
                    _ => return Err("微分の回数は、数で書いてください".into()),
                };
                let e = self.number(body)?;
                same((0..k).fold(e, |e, _| partial(e, v)))
            }
            Expr::Op { op, args } => match (op.as_str(), args.as_slice()) {
                // ∇u·∇h は、∇(u·∇h) の形で届く
                ("grad", [Expr::Bin(BinOp::Mul, a, b)]) if matches!(self.value(b), Ok(V::T(..))) => self.value(&times(Expr::Op { op: "grad".into(), args: vec![(**a).clone()] }, (**b).clone())),
                ("grad", [f]) => {
                    let f = self.number(f)?;
                    Ok(V::T(partial(f.clone(), "x"), partial(f, "y")))
                }
                ("lap", [f]) => {
                    let f = self.number(f)?;
                    same(plus(partial(partial(f.clone(), "x"), "x"), partial(partial(f, "y"), "y")))
                }
                ("norm", [f]) => match self.value(f)? {
                    V::T(p, q) => same(Expr::Call(Func::Sqrt, vec![plus(times(p.clone(), p), times(q.clone(), q))])),
                    V::S(a) => same(Expr::Call(Func::Abs, vec![a])),
                },
                ("dot", [a, b]) => match (self.value(a)?, self.value(b)?) {
                    (V::T(a, b), V::T(c, d)) => same(plus(times(a, c), times(b, d))),
                    (V::S(a), V::S(b)) => same(times(a, b)),
                    _ => Err("数とベクトルの内積はありません".into()),
                },
                ("div", [f]) => match self.value(f)? {
                    V::T(p, q) => same(plus(partial(p, "x"), partial(q, "y"))),
                    V::S(_) => Err("div は、ベクトル場に使ってください".into()),
                },
                _ => same(e.clone()),
            },
            Expr::Tuple(v) => match v.as_slice() {
                [a, b] => Ok(V::T(self.number(a)?, self.number(b)?)),
                _ => Err("汎関数の中身のベクトルは、2 つの成分で書いてください".into()),
            },
            e => same(e.clone()),
        }
    }
}

// ---------------------------------------------------------------------------
// 積分の和に分ける
// ---------------------------------------------------------------------------

/// 条件 1 つの文（座標は、もう x, y）
fn condition(e: &Expr) -> Option<String> {
    let text = |e: &Expr| crate::views::measure::engine_text(e);
    match e {
        Expr::Cond(f) => match &**f {
            Formula::In(Expr::Tuple(p), SetE::Named(n)) if *p == [var("x"), var("y")] => Some(format!("(x,y)∈{}", crate::views::written(n))),
            _ => None,
        },
        Expr::Op { op, .. } if op.starts_with("rel:") => {
            let Chain { exprs, rels, .. } = crate::parser::chain_of_rel(e.clone());
            let mut out = text(exprs.first()?)?;
            for (r, e) in rels.iter().zip(&exprs[1..]) {
                out.push_str(match r { Rel::Eq => "=", Rel::Lt => "<", Rel::Le => "<=", Rel::Gt => ">", Rel::Ge => ">=" });
                out.push_str(&text(e)?);
            }
            Some(out)
        }
        _ => None,
    }
}

/// 2 重積分の節なら、範囲と中身
fn double(e: &Expr) -> Option<R<(Range, Expr)>> {
    let far = || "汎関数の範囲は、長方形か、x, y の不等式か、集合の名前で書いてください".to_string();
    let moved = |e: &Expr, names: [&str; 2]| if names == ["x", "y"] { e.clone() } else { e.substitute(&|n| names.iter().position(|m| *m == n).map(|k| var(["x", "y"][k]))) };
    match e {
        Expr::Op { op, args } if op == "intset" => {
            let (Some(Expr::Tuple(p)), Some(body)) = (args.first(), args.last()) else { return None };
            let [Expr::Var(p), Expr::Var(q)] = p.as_slice() else { return None };
            let names = [p.as_str(), q.as_str()];
            let conds: Vec<Expr> = args[1..args.len() - 1].iter().filter(|a| !matches!(a, Expr::Op { op, .. } if op.starts_with("mode:"))).map(|c| moved(c, names)).collect();
            // 0 ≤ x ≤ 1, 0 ≤ y ≤ 1
            let side = |c: &Expr, v: &str| -> Option<(Expr, Expr)> {
                let Expr::Op { op, .. } = c else { return None };
                let c = op.starts_with("rel:").then(|| crate::parser::chain_of_rel(c.clone()))?;
                let ([a, m, b], [Rel::Le | Rel::Lt, Rel::Le | Rel::Lt]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
                let still = |e: &Expr| !e.uses_var("x") && !e.uses_var("y");
                (*m == var(v) && still(a) && still(b)).then(|| (a.clone(), b.clone()))
            };
            let range = match conds.as_slice() {
                [a, b] => side(a, "x").zip(side(b, "y")).map(|((a, b), (c, d))| Range::Box([a, b, c, d])),
                _ => None,
            };
            let range = range.or_else(|| conds.iter().map(condition).collect::<Option<Vec<_>>>().map(|v| Range::Where(v.join(","))));
            Some(range.ok_or_else(far).map(|r| (r, moved(body, names))))
        }
        Expr::Binder { op, var: y, args, body } if op == "int" && args.len() == 2 => {
            let Expr::Binder { op, var: x, args: inner, body } = &**body else { return None };
            if op != "int" || inner.len() != 2 {
                return None;
            }
            // ∫∫ … dy dx も、文字の名前で x と y を見分ける
            let turned = x == "y" && y == "x";
            let names = if turned { ["x", "y"] } else { [x.as_str(), y.as_str()] };
            let (a, b) = if turned { (args, inner) } else { (inner, args) };
            if [a, b].iter().any(|v| v.iter().any(|e| names.iter().any(|n| e.uses_var(n)))) {
                return Some(Err(far()));
            }
            Some(Ok((Range::Box([a[0].clone(), a[1].clone(), b[0].clone(), b[1].clone()]), moved(body, names))))
        }
        _ => None,
    }
}

fn has_double(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|n| {
        found.set(found.get() || double(n).is_some());
        None
    });
    found.get()
}

/// 式を、係数 × 2 重積分の和と、積分の無い項の和に
fn split(e: &Expr, by: &Expr, out: &mut Vec<Piece>, rest: &mut Vec<Expr>) -> R<()> {
    if !has_double(e) {
        rest.push(times(by.clone(), e.clone()));
        return Ok(());
    }
    if let Some(d) = double(e) {
        let (range, body) = d?;
        out.push(Piece { by: by.clone(), range, body });
        return Ok(());
    }
    match e {
        Expr::Neg(a) => split(a, &crate::diff::neg(by.clone()), out, rest),
        Expr::Bin(BinOp::Add, a, b) => {
            split(a, by, out, rest)?;
            split(b, by, out, rest)
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            split(a, by, out, rest)?;
            split(b, &crate::diff::neg(by.clone()), out, rest)
        }
        Expr::Bin(BinOp::Mul, a, b) if !has_double(a) => split(b, &times(by.clone(), (**a).clone()), out, rest),
        Expr::Bin(BinOp::Mul, a, b) if !has_double(b) => split(a, &times(by.clone(), (**b).clone()), out, rest),
        Expr::Bin(BinOp::Div, a, b) if !has_double(b) => split(a, &bin(BinOp::Div, by.clone(), (**b).clone()), out, rest),
        _ => Err("2 変数の汎関数は、2 重積分の定数倍と和で書いてください".into()),
    }
}

/// 辺の値: 範囲ごとの積分の中身と、積分の無い項
#[derive(Default)]
struct Side {
    ints: Vec<(Range, Term)>,
    rest: Vec<Term>,
}

impl Side {
    fn put(&mut self, r: Range, t: Term) {
        match self.ints.iter_mut().find(|p| p.0 == r) {
            Some(p) => p.1 = add(vec![p.1.clone(), t]),
            None => self.ints.push((r, t)),
        }
    }

    fn minus(&self, o: &Side) -> Side {
        let mut out = Side { ints: self.ints.clone(), rest: self.rest.clone() };
        o.ints.iter().for_each(|(r, t)| out.put(r.clone(), neg(t.clone())));
        out.rest.extend(o.rest.iter().map(|t| neg(t.clone())));
        out
    }
}

/// 計算の道具
struct Work<'a> {
    calc: Calc<'a>,
    /// 座標の関数の名前（$u$・$h$ と、式の中の決めた 2 変数の関数）
    functions: BTreeSet<String>,
}

impl Work<'_> {
    fn term(&self, e: &Expr) -> R<Term> {
        crate::exact::with_work_limit(crate::exact::DEFAULT_WORK, || self.calc.term(e, &[])).0
    }

    fn plain(name: &str) -> Expr {
        Expr::Apply { name: name.into(), primes: 0, args: vec![var("x"), var("y")] }
    }

    /// 1 つの式の値。`on` は、名前の代わりに入れる式
    fn dressed(&self, e: &Expr, on: &dyn Fn(&str) -> Option<Expr>) -> R<Term> {
        self.term(&Dresser { on }.number(e)?)
    }

    fn own(&self, n: &str) -> Option<Expr> {
        self.functions.contains(n).then(|| Self::plain(n))
    }

    /// $J$ の第 1 変分: 範囲ごとの中身
    fn variation(&self, sheet: &Sheet, name: &str, at: &str, along: &str) -> R<Side> {
        let (u, right) = functional(sheet, name).ok_or("汎関数の形")?;
        let mut names = crate::expand::names();
        names.push(u.clone());
        let body = crate::parser::parse_with(&right, &names).map_err(|e| e.to_string())?;
        let (mut pieces, mut rest) = (Vec::new(), Vec::new());
        split(&body, &Expr::Num(1.0), &mut pieces, &mut rest)?;
        if rest.iter().any(|e| e.uses_var(&u)) {
            return Err("2 変数の汎関数は、u を 2 重積分の中だけで使ってください".into());
        }
        let moved = plus(Self::plain(at), times(var(STEP), Self::plain(along)));
        let on = |n: &str| if n == u { Some(moved.clone()) } else { self.own(n) };
        let mut out = Side::default();
        for p in pieces {
            let f = self.dressed(&times(p.by, p.body), &on)?;
            let g = self.calc.put(&self.calc.diff(&f, STEP)?, STEP, &Term::zero())?;
            out.put(p.range, g);
        }
        Ok(out)
    }

    /// $\frac{\delta J}{\delta u}$（x, y の式）と、端の項の $P$
    fn gradient(&self, sheet: &Sheet, name: &str, at: &str, hidden: &str) -> R<(Term, [Term; 2], bool)> {
        let side = self.variation(sheet, name, at, hidden)?;
        let [(_, g)] = side.ints.as_slice() else {
            return Err("2 変数の汎関数の δJ/δu は、範囲の同じ 2 重積分で書いた J で計算できます（範囲の違う積分の和は、DJ(u)[h] で計算できます）".into());
        };
        let mut all = Vec::new();
        let mut edge = [Term::zero(), Term::zero()];
        let mut higher = false;
        for (order, mark) in self.calc.orders(g, hidden) {
            let c = self.calc.partial(g, &mark)?;
            let (i, j) = (usize::from(order[0]), usize::from(order[1]));
            match (i, j) {
                (1, 0) => edge[0] = c.clone(),
                (0, 1) => edge[1] = c.clone(),
                (0, 0) => {}
                _ => higher = true,
            }
            let d = self.calc.diff_n(&self.calc.diff_n(&c, "x", i)?, "y", j)?;
            all.push(if (i + j) % 2 == 0 { d } else { neg(d) });
        }
        Ok((self.calc.neat(&add(all)), edge, higher))
    }

    /// 範囲の上の積分の、式のままの値（長方形で、端が数のとき）
    fn whole(&self, side: &Side) -> Option<Term> {
        let mut all = side.rest.clone();
        for (r, t) in &side.ints {
            let Range::Box(ends) = r else { return None };
            let ends: Vec<Term> = ends.iter().map(|e| self.term(e).ok().filter(Term::is_number)).collect::<Option<_>>()?;
            self.calc.hold(true);
            let made = self.calc.integral(t, "x", &ends[0], &ends[1]).and_then(|t| self.calc.integral(&t, "y", &ends[2], &ends[3]));
            self.calc.hold(false);
            all.push(made.ok()?);
        }
        Some(add(all))
    }

    /// 差が、いつも 0 か
    fn decide(&self, d: &Side) -> Verdict {
        if d.ints.iter().all(|(_, t)| self.calc.zero(t)) {
            return self.calc.decide(&add(d.rest.clone()));
        }
        if let Some(t) = self.whole(d) {
            return self.calc.decide(&t);
        }
        // ほかの範囲: 差の中身が、0 でない定数になる例（面積が正なら、積分も 0 でない）
        if let ([(_, t)], true) = (d.ints.as_slice(), d.rest.iter().all(|t| self.calc.zero(t))) {
            if let Some(why) = self.calc.constant_example(t) {
                return Verdict::False(format!("{why}（範囲の面積が 0 でないとき）"));
            }
        }
        Verdict::Unknown
    }

    fn latex(&self, side: &Side) -> String {
        let mut out = String::new();
        for (r, t) in &side.ints {
            let t = self.calc.latex(&self.calc.neat(t));
            let wrap = if t.contains(['+', '-']) { format!("\\left({t}\\right)") } else { t };
            let (head, tail) = match r {
                Range::Box(e) => {
                    let end = |k: usize| self.term(&e[k]).map(|t| self.calc.latex(&t)).unwrap_or_default();
                    (format!("\\int_{{{}}}^{{{}}}\\int_{{{}}}^{{{}}}", end(2), end(3), end(0), end(1)), "\\,dx\\,dy")
                }
                Range::Where(c) => {
                    let named = c.strip_prefix("(x,y)∈").filter(|n| n.chars().count() == 1);
                    (named.map_or("\\iint_{D}".into(), |n| format!("\\iint_{{{n}}}")), "\\,dA")
                }
            };
            out.push_str(&format!("{}{head}{wrap}{tail}", if out.is_empty() { "" } else { "+" }));
        }
        out
    }

    /// 計算エンジンの文（$u$・$h$ が決まっているとき）
    fn engine(&self, side: &Side) -> Option<String> {
        let mut all = Vec::new();
        for (r, t) in &side.ints {
            let t = self.calc.engine(t)?;
            all.push(match r {
                Range::Box(e) => {
                    let end = |k: usize| self.term(&e[k]).ok().and_then(|t| self.calc.engine(&t));
                    format!("@int(y,{},{})(@int(x,{},{})({t}))", end(2)?, end(3)?, end(0)?, end(1)?)
                }
                Range::Where(c) => format!("@intset((x,y),{c}; {{d_A}})({t})"),
            });
        }
        Some(all.join("+"))
    }
}

/// 印 1 つの計算した値
enum Slot {
    Side(Side),
    Term(Term),
}

pub(super) fn read(line: &str, s: &Scan, spots: &[Found], sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let mut opaque = BTreeSet::new();
    let mut functions = BTreeSet::new();
    let mut add_name = |n: &str, must: bool| -> R<()> {
        let one = Scan::new(n).filter(|s| s.len_tokens() == 1).and_then(|s| if let Some(Tok::Var(v)) = s.tok(0) { Some(v.clone()) } else { None });
        let Some(v) = one else { return Err(format!("{n} の所には、関数の名前を 1 つ書いてください（h(x, y) = … と決めて、[h] の形で）")) };
        match function(sheet, &v) {
            Some((a, _)) if a.len() == 2 => {}
            Some(_) if must => return Err(format!("{0} は 2 変数の関数にしてください（{0}(x, y) = …）", screen_name(&v))),
            Some(_) => return Ok(()),
            None if taken(sheet, &v) => return if must { Err(format!("{0} は関数ではありません（{0}(x, y) = … と決めてください）", screen_name(&v))) } else { Ok(()) },
            None => {
                opaque.insert(v.clone());
            }
        }
        functions.insert(v);
        Ok(())
    };
    for f in spots {
        add_name(&f.at, true)?;
        if let Some(h) = &f.along {
            add_name(h, true)?;
        }
    }
    // J の中と、行のほかの所で使う 2 変数の関数
    for text in std::iter::once(line.to_string()).chain(spots.iter().filter_map(|f| functional(sheet, &f.name).map(|p| p.1))) {
        for n in Scan::new(&text).map(|s| s.names()).unwrap_or_default() {
            if function(sheet, &n).is_some_and(|(a, _)| a.len() == 2) {
                add_name(&n, false)?;
            }
        }
    }
    let mut used = super::super::slope::names(line, sheet);
    used.extend(functions.iter().filter(|f| !opaque.contains(*f)).cloned());
    super::super::remember(used);
    for n in &opaque {
        notes.push(format!("{} は、何回でも偏微分できる 2 変数の関数として、文字のまま計算しました", screen_name(n)));
    }
    let hidden = ["h", "k", "w", "eta"].into_iter().find(|h| !functions.contains(*h) && !taken(sheet, h)).unwrap_or("h1").to_string();
    super::super::with_definitions(sheet, || {
        let mut with_hidden = opaque.clone();
        if spots.iter().any(|f| f.along.is_none()) {
            with_hidden.insert(hidden.clone());
        }
        let work = Work { calc: Calc::new(sheet.params, with_hidden), functions: functions.clone() };
        let (mut text, mut from) = (String::new(), 0);
        let mut slots = Vec::new();
        for (j, f) in spots.iter().enumerate() {
            slots.push(match &f.along {
                Some(h) => Slot::Side(work.variation(sheet, &f.name, &f.at, h)?),
                None => {
                    let (mut t, edge, higher) = work.gradient(sheet, &f.name, &f.at, &hidden)?;
                    let show = |t: &Term| show::words(&work.calc.latex(&work.calc.neat(t))).unwrap_or_else(|| "…".into());
                    if higher {
                        notes.push("2 階の微分があるので、部分積分の端の項（∂D の上の積分）が 2 種類以上、別に残ります".into());
                    } else if !edge.iter().all(Term::is_zero) {
                        let h = screen_name(&hidden);
                        notes.push(format!("δJ/δu は、DJ(u)[{h}] を部分積分して {h} に掛かる式です。端の項 ∮ {h} (P·n) ds、P = ({}, {}) は別に残ります（{h} が範囲の端で 0 なら消えます）", show(&edge[0]), show(&edge[1])));
                    }
                    if let Some(p) = &f.point {
                        let at = Scan::new(&format!("({p})")).map(|s| s.arguments(0, s.len_tokens() - 1)).unwrap_or_default();
                        let [a, b] = at.as_slice() else { return Err("δJ/δu(…) の点は、(1, 2) のように 2 つの数で書いてください".into()) };
                        let (a, b) = (formula::read(a, &work.calc)?, formula::read(b, &work.calc)?);
                        t = work.calc.put(&work.calc.put(&t, "x", &Term::Sym("#px".into()))?, "y", &b)?;
                        t = work.calc.put(&t, "#px", &a)?;
                    }
                    Slot::Term(t)
                }
            });
            text.push_str(&s.chars(from, s.start(f.from)));
            text.push_str(&format!(" {{slot{j}}} "));
            from = s.end(f.to);
        }
        text.push_str(&s.chars(from, s.len()));
        let mut names = crate::expand::names();
        names.extend(functions.iter().cloned());
        // 辺ごとに
        let mut sides: Vec<Side> = Vec::new();
        for t in crate::views::split_outside(&text, '=').ok_or("式の括弧の数が合いません")?.iter().map(|a| a.text.as_str()) {
            let e = crate::parser::parse_with(t.trim(), &names).map_err(|e| e.to_string())?;
            let (mut pieces, mut rest, mut out) = (Vec::new(), Vec::new(), Side::default());
            split(&e, &Expr::Num(1.0), &mut pieces, &mut rest)?;
            let on = |n: &str| work.own(n);
            for p in pieces {
                out.put(p.range, work.dressed(&times(p.by, p.body), &on)?);
            }
            for e in rest {
                // DJ(u)[h] の係数（1 次）
                let mut left = e.clone();
                for (j, v) in slots.iter().enumerate() {
                    let n = format!("slot{j}");
                    let (Slot::Side(v), true) = (v, left.uses_var(&n)) else { continue };
                    let c = crate::diff::diff(&left, &n)?;
                    if c.uses_var(&n) {
                        return Err("DJ(u)[h] は、1 次式で使ってください".into());
                    }
                    let c = work.dressed(&c, &on)?;
                    v.ints.iter().for_each(|(r, t)| out.put(r.clone(), mul(vec![c.clone(), t.clone()])));
                    left = left.substitute(&|v| (v == n).then_some(Expr::Num(0.0)));
                }
                let marks: Vec<(String, Term)> = slots.iter().enumerate().filter_map(|(j, v)| if let Slot::Term(t) = v { Some((format!("slot{j}"), t.clone())) } else { None }).collect();
                let ready = Dresser { on: &on }.number(&left)?;
                out.rest.push(crate::exact::with_work_limit(crate::exact::DEFAULT_WORK, || work.calc.term(&ready, &marks)).0?);
            }
            sides.push(out);
        }
        let marked = sides.iter().any(|s| s.ints.iter().any(|(_, t)| work.calc.marked(t)) || s.rest.iter().any(|t| work.calc.marked(t)));
        if let [one] = sides.as_slice() {
            let rest = work.calc.neat(&add(one.rest.clone()));
            if !marked {
                let mut out = work.engine(one).unwrap_or_default();
                if out.is_empty() || !rest.is_zero() {
                    let r = work.calc.engine(&rest).ok_or("内部エラー: 汎関数の値の式")?;
                    out = if out.is_empty() { r } else { format!("{out}+{r}") };
                }
                return Ok(Some(out));
            }
            let mut latex = work.latex(one);
            if latex.is_empty() || !rest.is_zero() {
                let r = work.calc.latex(&rest);
                latex = if latex.is_empty() { r } else { format!("{latex}+{r}") };
            }
            let kind = format!("式のまま計算すると: {}", show::words(&latex).unwrap_or_else(|| "右下の式".into()));
            return Ok(Some(answer(Answer { kind, latex })));
        }
        // 決めていない u の オイラー–ラグランジュ方程式 δJ/δu = 0
        let zero = |s: &Side| s.ints.is_empty() && add(s.rest.clone()).is_zero();
        if let ([a, b], true, [f]) = (sides.as_slice(), marked, spots) {
            if zero(b) && f.along.is_none() && opaque.contains(&f.at) {
                let latex = format!("{}=0", work.calc.latex(&work.calc.neat(&add(a.rest.clone()))));
                let kind = format!("オイラー–ラグランジュ方程式: {}", show::words(&latex).unwrap_or_else(|| "右下の式".into()));
                return Ok(Some(answer(Answer { kind, latex })));
            }
        }
        let mut open = false;
        for p in sides.windows(2) {
            match crate::exact::with_work_limit(crate::exact::DEFAULT_WORK, || work.decide(&p[0].minus(&p[1]))).0 {
                Verdict::True => {}
                Verdict::False(why) => return Ok(Some(answer(Answer { kind: format!("成り立たない（偽）。{why}"), latex: String::new() }))),
                Verdict::Unknown => open = true,
            }
        }
        let kind = if open {
            "真か偽か、この方法では決められません".to_string()
        } else {
            let left = if sides[0].ints.is_empty() { work.calc.latex(&work.calc.neat(&add(sides[0].rest.clone()))) } else { work.latex(&sides[0]) };
            format!("成り立つ（真）{}", show::words(&left).map(|l| format!("。（左辺を計算すると {l}）")).unwrap_or_default())
        };
        Ok(Some(answer(Answer { kind, latex: String::new() })))
    })
}

