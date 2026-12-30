//! 積の積分の、式で書ける形（文書 41 の CG6）。
//!
//! - 数だけの $\prod_a^b(1+f(s)\,ds)=e^{\int_a^bf}$
//! - $A(s)A(r)=A(r)A(s)$ を**記号で**確かめられたら $\exp\int_a^bA$
//! - 三角の $A(s)$（交換しなくてもよい）は、角から 1 つずつ $y_{ij}(s)=e_i(s)\int_a^se_i^{-1}\sum_ka_{ik}y_{kj}$（$e_i=e^{\int a_{ii}}$）
//! - ほかは、式では書けないと言う。行列式だけは、いつも $\det\prod(I+A\,ds)=e^{\int\operatorname{tr}A}$（リウヴィルの公式）
//!
//! 等式の行（[`super::super::matrix_claims`]）で、式で書けない $\prod_a^b$ が両辺に残るときは、[`unknown`] の中だけ、
//! 区間ごとの**決まっていない行列**に置く（$\prod_a^c=\prod_b^c\prod_a^b$ と $\prod_b^a=(\prod_a^b)^{-1}$ だけを使う）。

use super::solve::Field;
use crate::exact::convert::{each_part, Converter};
use crate::exact::limit::Point;
use crate::exact::matrix::{self, add_m, mul_m, scale, EMat};
use crate::exact::term::{add, call, has_i, mul, neg, pow, Atom, Term};
use crate::exact::zero_test::{self, Verdict};
use crate::exact::{assume, ball, commands, diff, integrate, matfun, multiple, Budget, Stop};
use crate::expand::linalg::Mat;
use crate::functions::Func;
use crate::parser::Expr;
use std::cell::RefCell;

/// 使った規則
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Way {
    /// 1 次（数）
    Scalar,
    /// $A(s)$ どうしが交換する
    Commutes,
    /// 三角の行列
    Triangular,
    /// 決まっていない行列に置いた（[`unknown`]）
    Unknown,
}

/// 式で書けないときの文
pub(crate) const NO_FORM: &str = "A(s) どうしが交換せず、三角の行列でもないので、積の積分を式で書けません（値は小数で出します）";

/// もう 1 つの時刻の文字
const OTHER: &str = "#r";

/// 決まっていない行列の表
#[derive(Default)]
struct Held {
    /// 出てきた A(s) の成分（時刻の文字をそろえたもの）
    fields: Vec<Vec<Term>>,
    /// 出てきた時刻。隣どうしの間の積の積分を、1 つの行列に置く
    ends: Vec<Term>,
}

thread_local! {
    static UNKNOWN: RefCell<Option<Held>> = const { RefCell::new(None) };
}

/// 試す時刻の並べ方の、時刻の数の上限
const ENDS: usize = 4;

/// 区間ごとの決まっていない行列に置いて、`f` が成り立つと言えるか。時刻をどの順に並べても、$\prod_a^c=\prod_b^c\prod_a^b$ は成り立つので、
/// 1 つの並べ方で同じ式になれば十分（逆行列の出ない並べ方を探す）
pub(crate) fn unknown(f: impl Fn() -> bool) -> bool {
    let run = |ends: Vec<Term>| {
        let old = UNKNOWN.replace(Some(Held { fields: Vec::new(), ends }));
        let out = f();
        let ends = UNKNOWN.replace(old).map_or_else(Vec::new, |h| h.ends);
        (out, ends)
    };
    let (first, ends) = run(Vec::new());
    if first || !(3..=ENDS).contains(&ends.len()) {
        return first;
    }
    let mut orders: Vec<Vec<Term>> = vec![Vec::new()];
    for e in &ends {
        orders = orders.iter().flat_map(|o| (0..=o.len()).map(|k| { let mut o = o.clone(); o.insert(k, e.clone()); o })).collect();
    }
    orders.into_iter().any(|o| run(o).0)
}

/// 角の和 $\sin(p+q)$・$e^{p+q}$ を開く（文字の入った等式を比べるため）
fn opened_angles(t: &Term) -> Term {
    let go = |v: &[Term]| v.iter().map(opened_angles).collect::<Vec<_>>();
    match t {
        Term::Add(v) => add(go(v)),
        Term::Mul(v) => mul(go(v)),
        // e^{(5/2+√33/2)(t+u)} の肩もそろえる
        Term::Pow(b, e) if **b == Term::Atom(Atom::E) => pow((**b).clone(), commands::expand(e)),
        Term::Fn(Func::Exp, a) if a.len() == 1 => pow(Term::Atom(Atom::E), commands::expand(&a[0])),
        Term::Pow(b, e) => pow(opened_angles(b), opened_angles(e)),
        Term::Fn(f @ (Func::Sin | Func::Cos | Func::Sinh | Func::Cosh), a) if a.len() == 1 => {
            let Term::Add(v) = commands::expand(&a[0]) else { return t.clone() };
            if v.len() > 6 || v.iter().any(Term::is_number) {
                return t.clone();
            }
            let (p, q) = (v[0].clone(), add(v[1..].to_vec()));
            let one = |f: Func, x: &Term| opened_angles(&call(f, vec![x.clone()]));
            let two = |f: Func, g: Func| mul(vec![one(f, &p), one(g, &q)]);
            let round = matches!(f, Func::Sin | Func::Cos);
            let (s, c) = if round { (Func::Sin, Func::Cos) } else { (Func::Sinh, Func::Cosh) };
            match f {
                Func::Sin | Func::Sinh => add(vec![two(s, c), two(c, s)]),
                _ => add(vec![two(c, c), if round { neg(two(s, s)) } else { two(s, s) }]),
            }
        }
        t => t.clone(),
    }
}

fn nf(s: impl Into<String>) -> Stop {
    Stop::NotFound(s.into())
}

/// 式が 0 と、式の計算で示せるか
pub(crate) fn vanishes(t: &Term, letters: &[&str]) -> bool {
    if t.is_zero() {
        return true;
    }
    if t.is_number() {
        return ball::is_zero(t, &mut Vec::new()) == Some(true);
    }
    if crate::exact::radical_identity::zero(t) {
        return true;
    }
    let shown = |t: &Term| t.is_zero() || letters.iter().any(|v| zero_test::is_zero(t, v) == Verdict::Zero);
    let t = commands::expand(t);
    shown(&t) || {
        let open = commands::expand(&opened_angles(&t));
        open != t && shown(&open)
    }
}

/// $A(s)A(r)=A(r)A(s)$ か。式で示せれば真、範囲の中の 2 点で違うと分かれば偽、どちらでもなければ None。
/// `within` は範囲（数のとき）
pub(crate) fn commutes(f: &EMat, var: &str, within: Option<(&Term, &Term)>) -> Option<bool> {
    let at = |v: &Term| EMat { rows: f.rows, cols: f.cols, a: f.a.iter().map(|t| diff::subst(t, var, v)).collect() };
    let gap = |x: &EMat, y: &EMat| add_m(&mul_m(x, y).ok()?, &scale(&Term::int(-1), &mul_m(y, x).ok()?)).ok();
    let c = gap(f, &at(&Term::Sym(OTHER.into())))?;
    if c.a.iter().all(|t| vanishes(t, &[var, OTHER])) {
        return Some(true);
    }
    // 範囲の中の点を入れて、0 を含まない幅つきの値が 1 つでもあれば、交換しない
    let (a, b) = within?;
    let point = |p: i64, q: u64| add(vec![a.clone(), mul(vec![Term::rat(p, q), add(vec![b.clone(), neg(a.clone())])])]);
    for (p, q) in [((1, 5), (2, 3)), ((3, 7), (7, 8)), ((1, 11), (4, 9))] {
        let c = gap(&at(&point(p.0, p.1)), &at(&point(q.0, q.1)))?;
        if c.a.iter().any(|t| t.is_number() && ball::is_zero(t, &mut Vec::new()) == Some(false)) {
            return Some(false);
        }
    }
    None
}

fn exp(t: Term) -> Term {
    call(Func::Exp, vec![t])
}

/// 三角の行列の積の積分（`upper` でなければ、番号を逆に並べて上三角にしてから）。時刻 `b` の値
fn triangular(c: &Converter, f: &EMat, var: &str, a: &Term, b: &Term, upper: bool) -> Result<EMat, Stop> {
    let n = f.rows;
    let turn = |i: usize| if upper { i } else { n - 1 - i };
    let f = |i: usize, j: usize| f.at(turn(i), turn(j)).clone();
    // ∫_a^s g
    let from = |g: Term| -> Result<Term, Stop> {
        let g = commands::expand(&g);
        if g.is_zero() {
            return Ok(Term::zero());
        }
        let big = integrate::antiderivative_with(&g, var, &c.assume)?.ok_or_else(|| nf("三角の行列の成分を、式で積分できません（値は小数で出します）"))?;
        if zero_test::derivative_is(&big, &g, var) != Verdict::Zero {
            return Err(nf("原始関数を微分して、元に戻ることを確かめられません"));
        }
        let low = diff::subst_checked(&big, var, a).map_err(|()| nf("端で 0 で割っています"))?;
        Ok(add(vec![big, neg(low)]))
    };
    let mut size = Vec::new();
    for i in 0..n {
        size.push(from(f(i, i))?);
    }
    let mut y = vec![Term::zero(); n * n];
    for j in 0..n {
        y[j * n + j] = exp(size[j].clone());
        for i in (0..j).rev() {
            let sum = add((i + 1..=j).map(|k| mul(vec![f(i, k), y[k * n + j].clone()])).collect());
            y[i * n + j] = commands::expand(&mul(vec![exp(size[i].clone()), from(mul(vec![exp(neg(size[i].clone())), sum]))?]));
        }
    }
    let mut out = vec![Term::zero(); n * n];
    for i in 0..n {
        for j in 0..n {
            out[turn(i) * n + turn(j)] = diff::subst_checked(&y[i * n + j], var, b).map_err(|()| nf("端で 0 で割っています"))?;
        }
    }
    Ok(EMat { rows: n, cols: n, a: out })
}

/// 成分ごとの ∫A
fn integral(c: &Converter, f: &EMat, var: &str, a: &Point, b: &Point) -> Result<EMat, Stop> {
    if let [one] = f.a.as_slice() {
        return Ok(EMat { rows: 1, cols: 1, a: vec![if one.is_zero() { Term::zero() } else { multiple::definite(one, var, a, b, &c.assume)? }] });
    }
    let t = each_part(&Term::Matrix(f.rows, f.cols, f.a.clone()), |u| multiple::definite(u, var, a, b, &c.assume))?;
    EMat::of_term(&t).ok_or_else(|| nf("内部エラー: 積分の形"))
}

/// $e^M$
pub(crate) fn exponential(m: &EMat) -> Result<(EMat, Vec<String>), Stop> {
    let n = m.rows;
    // e^{iM} = cos M + i sin M（$-i\int H\,ds$ の形）
    if m.a.iter().any(has_i) {
        let over = |t: &Term| commands::expand(&mul(vec![Term::int(-1), Term::Atom(Atom::I), t.clone()]));
        let real = EMat { rows: n, cols: n, a: m.a.iter().map(over).collect() };
        if !real.a.iter().any(has_i) {
            let budget = Budget::new(crate::exact::DEFAULT_WORK);
            let (c, s) = (matfun::apply(&matfun::MatFn::Cos, &real, &budget)?, matfun::apply(&matfun::MatFn::Sin, &real, &budget)?);
            let a = c.items.into_iter().zip(s.items).map(|(c, s)| add(vec![c, mul(vec![Term::Atom(Atom::I), s])])).collect();
            return Ok((EMat { rows: n, cols: n, a }, Vec::new()));
        }
    }
    match matfun::apply(&matfun::MatFn::Exp, m, &Budget::new(crate::exact::DEFAULT_WORK)) {
        Ok(v) if !v.items.iter().any(Term::has_division_by_zero) => {
            let settled = m.a.iter().all(Term::is_number);
            Ok((EMat { rows: n, cols: n, a: v.items }, if settled { Vec::new() } else { v.notes }))
        }
        Ok(_) => matrix::exponential(m).map(|m| (m, Vec::new())),
        Err(e) => matrix::exponential(m).map(|m| (m, Vec::new())).map_err(|_| e),
    }
}

/// 決まっていない行列の積に
fn held(f: &EMat, var: &str, a: &Term, b: &Term) -> Option<EMat> {
    let n = f.rows;
    let key: Vec<Term> = f.a.iter().map(|t| diff::subst(t, var, &Term::Sym(OTHER.into()))).collect();
    UNKNOWN.with_borrow_mut(|all| {
        let Held { fields, ends } = all.as_mut()?;
        let which = fields.iter().position(|k| *k == key).unwrap_or_else(|| {
            fields.push(key);
            fields.len() - 1
        });
        let mut place = |t: &Term| ends.iter().position(|e| add(vec![e.clone(), neg(t.clone())]).is_zero()).unwrap_or_else(|| {
            ends.push(t.clone());
            ends.len() - 1
        });
        let (i, j) = (place(a), place(b));
        let piece = |k: usize| EMat { rows: n, cols: n, a: (0..n * n).map(|p| Term::Sym(format!("#Y{which}_{k}_{p}"))).collect() };
        let mut out = EMat::identity(n);
        for k in i.min(j)..i.max(j) {
            out = mul_m(&piece(k), &out).ok()?;
        }
        if i > j { matrix::inverse(&out).ok() } else { Some(out) }
    })
}

fn point(c: &mut Converter, e: &Expr) -> Result<Point, Stop> {
    Ok(match e.infinity_sign() {
        Some(s) if s > 0 => Point::PlusInf,
        Some(_) => Point::MinusInf,
        None => Point::Finite(c.term(e)?),
    })
}

/// 読み取った積の積分: A(s) の成分と、両端
pub(crate) struct Read {
    pub f: EMat,
    pub a: Point,
    pub b: Point,
}

impl Read {
    fn finite(&self) -> Option<(&Term, &Term)> {
        match (&self.a, &self.b) {
            (Point::Finite(a), Point::Finite(b)) => Some((a, b)),
            _ => None,
        }
    }
    /// 両端が数なら
    pub(super) fn numbers(&self) -> Option<(&Term, &Term)> {
        self.finite().filter(|(a, b)| a.is_number() && b.is_number())
    }
}

pub(crate) fn read(c: &mut Converter, op: &str, var: &str, args: &[Expr], body: &Expr) -> Result<Read, Stop> {
    let [lo, hi] = args else { return Err(nf(super::NEEDS_ENDS)) };
    let (a, b) = (point(c, lo)?, point(c, hi)?);
    let params = c.context().1;
    let made = super::generator(op, body, params).map_err(Stop::NotFound)?;
    let made = crate::views::matrix_rows::opened(&made, params).unwrap_or(made);
    let props = match (c.end_sign(&a), c.end_sign(&b)) {
        (Some(x), Some(y)) => assume::interval_props(x, y),
        _ => assume::Props::REAL,
    };
    let t = c.under(var, props, |c| c.symbol_body(var, &made))?;
    let f = match &t {
        Term::Tuple(_) | Term::List(_) => return Err(nf(super::NEEDS_SQUARE)),
        t => EMat::of_term(t).unwrap_or_else(|| EMat { rows: 1, cols: 1, a: vec![t.clone()] }),
    };
    if f.rows != f.cols {
        return Err(nf(super::NEEDS_SQUARE));
    }
    Ok(Read { f, a, b })
}

/// 式で書ける形と、使った規則
pub(crate) fn value(c: &mut Converter, r: &Read, var: &str) -> Result<(EMat, Way), Stop> {
    let f = &r.f;
    c.analytic = true;
    if f.rows == 1 {
        let m = integral(c, f, var, &r.a, &r.b)?;
        return Ok((EMat { rows: 1, cols: 1, a: vec![exp(m.a[0].clone())] }, Way::Scalar));
    }
    c.matrix_function = true;
    let mut why = nf(NO_FORM);
    if commutes(f, var, r.numbers()) == Some(true) {
        match integral(c, f, var, &r.a, &r.b).and_then(|m| exponential(&m)) {
            Ok((m, notes)) => {
                for n in notes {
                    if !c.matrix_notes.contains(&n) {
                        c.matrix_notes.push(n);
                    }
                }
                return Ok((m, Way::Commutes));
            }
            Err(e @ Stop::NotExist(_)) => return Err(e),
            Err(e) => why = e,
        }
    }
    let n = f.rows;
    let zero = |lower: bool| (0..n * n).all(|k| (if lower { k / n >= k % n } else { k / n <= k % n }) || f.a[k].is_zero());
    if let (Some((a, b)), true) = (r.finite(), zero(true) || zero(false)) {
        match triangular(c, f, var, a, b, zero(false)) {
            Ok(m) => return Ok((m, Way::Triangular)),
            Err(e) => why = e,
        }
    }
    if let Some(m) = r.finite().and_then(|(a, b)| held(f, var, a, b)) {
        return Ok((m, Way::Unknown));
    }
    Err(why)
}

/// 数だけの答えを、方程式を数値で解いた値と照らし合わせる
fn agrees(m: &EMat, r: &Read, var: &str) -> bool {
    let Some((a, b)) = r.numbers() else { return true };
    if !m.a.iter().all(Term::is_number) {
        return true;
    }
    let params = crate::eval::Params::new();
    let exprs = |v: &[Term]| v.iter().map(crate::judge::closed::expr).collect::<Option<Vec<_>>>();
    let number = |t: &Term| ball::value(t, 64).ok().map(|b| b.to_f64());
    let made = || {
        let field = Field::new(m.rows, exprs(&r.f.a)?, var, &params).ok()?;
        let y = field.along(&[number(a)?.0, number(b)?.0], &params).ok()?.pop()?.y;
        let v = m.a.iter().map(number).collect::<Option<Vec<_>>>()?;
        let size = super::solve::largest(&y).max(1.0);
        Some(y.iter().zip(&v).all(|(x, z)| (x.re - z.0).hypot(x.im - z.1) <= 1e-7 * size))
    };
    // 数値で解けないもの（端が特異点など）は、式の規則のまま
    crate::expand::isolated(made).unwrap_or(true)
}

/// 厳密値の道の値（`exact/convert.rs` から）
pub(crate) fn exact(c: &mut Converter, op: &str, var: &str, args: &[Expr], body: &Expr) -> Result<Term, Stop> {
    let r = read(c, op, var, args, body)?;
    let (m, _) = value(c, &r, var)?;
    if !agrees(&m, &r, var) {
        return Err(nf("照らし合わせで食い違いました（積の積分）"));
    }
    Ok(m.into_term())
}

/// $\det\prod_a^b(I+A\,ds)$: 式で書ければその行列式、書けなくても $e^{\int\operatorname{tr}A}$
pub(crate) fn det(c: &mut Converter, op: &str, var: &str, args: &[Expr], body: &Expr) -> Result<Term, Stop> {
    let r = read(c, op, var, args, body)?;
    let n = r.f.rows;
    let trace = commands::expand(&add((0..n).map(|i| r.f.at(i, i).clone()).collect()));
    c.analytic = true;
    let m = integral(c, &EMat { rows: 1, cols: 1, a: vec![trace] }, var, &r.a, &r.b)?;
    Ok(exp(m.a[0].clone()))
}

/// 展開した成分の式（文字の端・無限の端のとき）。式で書けなければ理由
pub(crate) fn form(x: &crate::expand::Expander, op: &str, var: &str, args: &[Expr], body: &Expr) -> Result<Mat, String> {
    let work = crate::exact::DEFAULT_WORK / 5;
    let made = crate::exact::with_work_limit(work, || {
        let mut c = Converter::new(x.defs, x.params);
        // 端の文字は、文字のまま
        let mut names = Vec::new();
        args.iter().chain([body]).for_each(|e| e.collect_vars(&mut names));
        names.retain(|n| n != var && n != super::STEP && !x.params.contains_key(n) && !crate::expand::is_defined(n) && !matches!(n.as_str(), "I" | "E" | "O" | "T"));
        names.sort();
        names.dedup();
        for n in &names {
            c.hold(n, Term::Sym(n.clone()), assume::Props::REAL);
        }
        // 端が文字の積分の答えは、文字に数を入れて確かめる
        let near: Vec<multiple::Step> = names.iter().enumerate().flat_map(|(k, n)| multiple::near(n, &Point::Finite(Term::rat(7 + 4 * k as i64, 10)), 0)).collect();
        multiple::with_outer(&near, || {
            let r = read(&mut c, op, var, args, body)?;
            value(&mut c, &r, var).map(|v| v.0)
        })
    })
    .0;
    match made {
        Ok(m) => {
            let items = m.a.iter().map(crate::judge::closed::expr).collect::<Option<Vec<_>>>().ok_or("積の積分の答えを、画面の式に書けません")?;
            Ok(Mat { rows: m.rows, cols: m.cols, items })
        }
        Err(Stop::NotFound(s) | Stop::NotExist(s)) => Err(s),
        Err(Stop::TimeUp) => Err("積の積分の計算が大きすぎます".into()),
    }
}
