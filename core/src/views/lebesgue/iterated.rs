//! 中身に、積む文字のほかの文字が残る積分 $\int_Af(x,t)\,d\mu(t)$ と、くり返しの積分 $\int_B\int_Af\,d\mu(x)\,d\nu(y)$（文書 41 の CG9）。
//!
//! 測度の計算は座標 x の式で持つので、中身の $f(x,t)$ の $t$ をそのまま $x$ に替えると、外から来た $x$ とぶつかる（$\int xt\,d\lambda(t)$ が
//! $\int x^2$ になる）。ここでは外から来た座標を別の名前によけてから（[`Parked`]）、値でなく**式**を作る:
//!
//! - 密度の部分は $\int f\,g\,dt$、点の重みの部分は $w\,f(a)$、番号の列は $\sum_nw_nf(a_n)$。内側の積分は、外側の文字の式になる
//! - くり返しの積分は**書いた順のまま**。順番を入れ替えて楽な形にしない
//! - $\iint\lvert f\rvert$ が有限かは、直積測度 $\mu\times\nu$ の側で別に確かめる（[`joint`]）。入れ替えの等式は [`row`]

use super::super::exprs::{self, mul, num, total, var};
use super::super::mass::{product_part, Kind, Measure, Meter, Part, COORDS, LISTED};
use super::super::sets::Sets;
use super::{almost, settled, Ask, Sides};
use crate::eval::Params;
use crate::expand::Expander;

use crate::parser::{Expr, SetE};
use crate::scene::Scene;
use crate::views::{Row, Shaped};

/// 計算の間の、積む文字の頭（入れ子の外側の文字と分けるため、使っていない番号を付ける）
const MOVING: &str = "lebmove";
const PARK: &str = "lebpark";
/// 積分の節の文字の頭（入れ子ごとに番号を付ける）
const LETTER: &str = "lebvar";

/// 束縛されていない文字
pub(super) fn loose(e: &Expr, params: &Params) -> Vec<String> {
    let mut all = Vec::new();
    e.collect_vars(&mut all);
    let bound = std::cell::RefCell::new(Vec::new());
    e.rewrite(&|n| {
        if let Expr::Binder { op, var, args, .. } = n {
            if op != "diff" {
                bound.borrow_mut().push(var.clone());
            }
            // 測度の名前 μ・λ は、値を決める文字ではない
            if let ("lebint", [_, m]) = (op.as_str(), args.as_slice()) {
                m.collect_vars(&mut bound.borrow_mut());
            }
        }
        None
    });
    let bound = bound.into_inner();
    all.retain(|v| !bound.contains(v) && !params.contains_key(v));
    all
}

/// 測度の積分の節か（$dx$ と書いたものも）
fn measured(e: &Expr) -> bool {
    matches!(e, Expr::Binder { op, .. } if op == "lebint" || op == "int") || matches!(e, Expr::Op { op, args } if op == "intset" && args.iter().any(|a| super::by(a).is_some()))
}

/// 中に、測度の積分があるか
pub(in crate::views) fn nested(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|n| {
        found.set(found.get() || measured(n));
        None
    });
    found.get()
}

/// 座標の名前をよけた中身: 積む文字は x、外から来た座標は [`PARK`] の名前
pub(super) struct Parked(pub Expr);

impl Parked {
    /// `f` の積む文字 `v` を [`MOVING`] にして展開し、外から来た座標をよける
    pub fn of(x: &mut Expander, f: &Expr, v: &str) -> Result<Parked, String> {
        let own = fresh(MOVING, f);
        let e = x.scalar(&exprs::put(f, v, &var(&own)))?;
        Ok(Self::apart(&e, &own))
    }

    /// 積む文字が `own` の式の、外から来た座標をよける
    fn apart(e: &Expr, own: &str) -> Parked {
        Parked(e.substitute(&|n| if n == own { Some(var("x")) } else { COORDS.contains(&n).then(|| var(&format!("{PARK}{n}"))) }))
    }

    /// くり返しの積分の外側の中身: 内側の測度の積分を、∫ と点の値の和に書き直しただけの式（計算はしない。外側と一緒に、書いた順で計算する）
    fn written(x: &mut Expander, f: &Expr, v: &str, over: Option<(f64, f64)>) -> Result<Parked, String> {
        let own = fresh(MOVING, f);
        let f = exprs::put(f, v, &var(&own));
        let failed = std::cell::RefCell::new(None);
        let cell = std::cell::RefCell::new(x);
        let e = f.rewrite(&|n| {
            let Expr::Binder { op, var: u, args, body } = n else { return None };
            if op != "lebint" || failed.borrow().is_some() {
                return None;
            }
            let [set, m] = args.as_slice() else { return None };
            let args = [var(u), set.clone(), m.clone(), (**body).clone()];
            let x = &mut cell.borrow_mut();
            let made = triangle(x, &args, &own, over).unwrap_or_else(|| spread(x, &args));
            match made {
                Ok(e) => Some(e),
                Err(e) => {
                    failed.replace(Some(e));
                    None
                }
            }
        });
        match failed.into_inner() {
            Some(e) => Err(e),
            None => Ok(Self::apart(&e, &own)),
        }
    }

    /// よけた名前を戻す
    pub fn back(e: &Expr) -> Expr {
        e.substitute(&|n| n.strip_prefix(PARK).filter(|n| COORDS.contains(n)).map(var))
    }
}

/// 頭が `head` で、式で使っていない文字
fn fresh(head: &str, e: &Expr) -> String {
    let text = format!("{e:?}");
    (1..).map(|k| format!("{head}{k}")).find(|n| !text.contains(&format!("\"{n}\""))).unwrap_or_default()
}

/// 使っていない、積分の節の文字
pub(super) fn letter(e: &Expr) -> String {
    fresh(LETTER, e)
}

/// 測度の部分を、集合 `on` の上の密度と点の重みに分ける
fn flat(x: &mut Expander, p: &Part, on: &SetE, out: &mut Vec<Part>) -> Result<(), String> {
    let more = match &p.kind {
        Kind::Increment { name, f, weight } => super::super::increment::parts(&mut Meter { x }, name, f, weight, on)?.parts,
        Kind::Cdf { ends, size, .. } => super::steps::of_cdf(&mut Meter { x }, ends, size, on)?,
        Kind::Similar { maps, weight, .. } => match super::super::selfsimilar::plain(maps, weight, x.params)? {
            Some(q) => vec![q],
            None => return Err("自己相似な測度では、中身にほかの文字が残る積分を、まだ計算できません".into()),
        },
        _ => {
            out.push(p.clone());
            return Ok(());
        }
    };
    for q in more {
        flat(x, &Part { scale: mul(p.scale.clone(), q.scale.clone()), ..q }, on, out)?;
    }
    Ok(())
}

/// 数直線の集合 `on` の上の $\int f\,d\mu$ の式（`f` は x と、よけた名前の式）
fn formula(x: &mut Expander, m: &Measure, on: &SetE, f: &Expr) -> Result<Expr, String> {
    // 有理数かどうかを尋ねる中身だけ、測度 0 の点を除いた式に（ほかは、内側の ∫ を展開せずに残す）
    let e = if super::mentions_rational(f, 0) { almost(x, f, 1)? } else { f.clone() };
    let own = letter(f);
    let mut terms = Vec::new();
    for p in &m.parts {
        let on = match &p.on {
            Some(o) => SetE::Inter(Box::new(o.clone()), Box::new(on.clone())),
            None => on.clone(),
        };
        let mut parts = Vec::new();
        flat(x, p, &on, &mut parts)?;
        for q in parts {
            let still = nested_integral(f);
            let at = |x: &mut Expander, a: &Expr| -> Result<Expr, String> {
                let here = exprs::put(f, "x", a);
                Ok(if still { here } else { settled(&x.scalar(&here)?, x.params) })
            };
            let inner = match &q.kind {
                Kind::Density(g) => {
                    let h = exprs::put(&mul(e.clone(), x.scalar(g)?), "x", &var(&own));
                    let sets = Sets::new(x.params);
                    let c = sets.line(&on).ok_or_else(|| sets.unknown(&on))?;
                    sets.learn(&on);
                    let one = |s: &crate::line_set::Span| {
                        let (lo, hi) = (sets.end(s.lo).0, sets.end(s.hi).0);
                        // 多項式などは、文字のまま積む（書いた順のまま。端が有限のとき）
                        let closed = (s.lo.is_finite() && s.hi.is_finite() && !still).then(|| {
                            let h = crate::expand::isolated(|| Expander::new(x.defs, x.params).scalar(&h)).ok()?;
                            let e = crate::views::stochastic::closed_integral(&h, &own, &lo, &hi, x.params)?;
                            // 0.5 は 1/2 に（厳密値の欄を分数で）
                            Some(e.rewrite(&|n| if let Expr::Num(v) = n { (v.fract() != 0.0).then(|| super::exactly(*v)) } else { None }))
                        }).flatten();
                        closed.unwrap_or_else(|| Expr::Binder { op: "int".into(), var: own.clone(), args: vec![lo, hi], body: Box::new(h.clone()) })
                    };
                    total(c.irrational.spans.iter().filter(|s| s.hi > s.lo).map(one).collect())
                }
                Kind::Point(a) => {
                    if !(Meter { x }).inside(a, &on)? {
                        continue;
                    }
                    at(x, &a[0])?
                }
                Kind::Points { n, from, to, weight, at: a } => {
                    let ranges = (Meter { x }).ranges(n, *from, *to, a, &on).ok_or_else(|| Sets::new(x.params).unknown(&on))?;
                    let mut all = Vec::new();
                    for (first, last) in ranges {
                        match last {
                            Some(last) if last - first < LISTED => {
                                for k in first..=last {
                                    let k = num(k as f64);
                                    all.push(mul(exprs::put(weight, n, &k), at(x, &exprs::put(&a[0], n, &k))?));
                                }
                            }
                            last => {
                                let index = format!("{own}n");
                                let k = var(&index);
                                let body = mul(exprs::put(weight, n, &k), exprs::put(f, "x", &exprs::put(&a[0], n, &k)));
                                all.push(Expr::Binder { op: "sum".into(), var: index, args: vec![num(first as f64), num(last.map_or(f64::INFINITY, |b| b as f64))], body: Box::new(body) });
                            }
                        }
                    }
                    total(all)
                }
                Kind::Count => {
                    let list = crate::relation::enumerate(&super::sets::opened(&on, x.params), x.params).ok_or("数える測度で積む集合の要素を、並べられません")?;
                    let mut all = Vec::new();
                    for v in list.iter().filter_map(|v| v.first()) {
                        all.push(at(x, &super::exactly(*v))?);
                    }
                    total(all)
                }
                _ => return Err("この測度では、中身にほかの文字が残る積分を、まだ計算できません".into()),
            };
            terms.push(mul(q.scale.clone(), inner));
        }
    }
    Ok(total(terms))
}

/// 引数 [動く文字, 集合, 測度の式, 中身] の、測度（$dx$ なら長さ。増分なら `None` でなくその測度）
fn measure(x: &mut Expander, v: &str, m: &Expr, f: &Expr) -> Result<Measure, String> {
    if matches!(m, Expr::Var(m) if m == "dx") {
        return Ok(super::increment(x, v, f)?.unwrap_or_else(Measure::lebesgue));
    }
    super::super::measure_value(x, m)
}

/// ∫ の節があるか
fn nested_integral(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|n| {
        found.set(found.get() || matches!(n, Expr::Binder { op, .. } if op == "int" || op == "sum"));
        None
    });
    found.get()
}

/// 端が外側の文字 `outer` の 1 次式で動く、長さと密度だけの $\int_{[0,y]}f\,d\lambda$ は、外側の範囲 `over` の全部で下の端 ≤ 上の端なら、
/// ふつうの $\int_0^y$ に（端の順が入れ替わる所では、範囲は空）
fn triangle(x: &mut Expander, args: &[Expr], outer: &str, over: Option<(f64, f64)>) -> Option<Result<Expr, String>> {
    let ([Expr::Var(v), set, m, f], Some((from, to))) = (args, over) else { return None };
    let SetE::Interval { lo, hi, .. } = super::super::set_of(set)? else { return None };
    if !lo.uses_var(outer) && !hi.uses_var(outer) || nested(f) {
        return None;
    }
    let gap = exprs::sub(hi.clone(), lo.clone());
    let slope = crate::diff::diff(&x.scalar(&gap).ok()?, outer).ok()?;
    let at = |t: f64| exprs::value(&exprs::put(&gap, outer, &num(t)), x.params);
    let ordered = exprs::value(&slope, x.params).is_some() && at(from)? >= 0.0 && at(to)? >= 0.0;
    let measure = measure(x, v, m, f).ok()?;
    let mut density = Vec::new();
    for p in &measure.parts {
        let (Kind::Density(g), None) = (&p.kind, &p.on) else { return None };
        density.push(mul(p.scale.clone(), g.clone()));
    }
    if !ordered {
        return None;
    }
    let own = letter(f);
    let body = mul(exprs::put(f, v, &var(&own)), exprs::put(&total(density), "x", &var(&own)));
    Some(Ok(Expr::Binder { op: "int".into(), var: own, args: vec![lo.clone(), hi.clone()], body: Box::new(body) }))
}

/// 数直線の上の積分の、今までの ∫ と点の値の和の式（展開しない）
fn spread(x: &mut Expander, args: &[Expr]) -> Result<Expr, String> {
    let [Expr::Var(v), set, m, f] = args else { return Err("内部エラー: 測度の積分の形".into()) };
    // 端が外側の文字で動くもの
    if let Some(e) = super::running(x, args) {
        return e;
    }
    let on = super::named(super::super::set_of(set).ok_or("内部エラー: 集合の引数の形")?);
    if (Meter { x }).arity(&on)? != 1 {
        return Err("くり返しの積分は、どの積分も数直線の集合の上で書いてください".into());
    }
    let over = Sets::new(x.params).line(&on).and_then(|c| c.reach());
    let parked = if nested(f) { Parked::written(x, f, v, over.filter(|r| r.0.is_finite() && r.1.is_finite()))? } else { Parked::of(x, f, v)? }.0;
    let m = measure(x, v, m, f)?;
    if m.dim() > 1 {
        return Err("平面の測度で積む範囲は、平面の集合で書いてください".into());
    }
    let e = formula(x, &m, &on, &parked)?;
    if let Some(name) = &m.assumed {
        crate::expand::add_note(&format!("長さで測りました（{name} を決めていないとき）"));
    }
    Ok(Parked::back(&e))
}

/// 中身にほかの文字が残る積分・くり返しの積分の式（展開する前）。どちらでもなければ `None`（今までの、値を求める道）
pub(super) fn value(x: &mut Expander, args: &[Expr]) -> Option<Result<Expr, String>> {
    let [Expr::Var(v), set, _, f] = args else { return None };
    if v.contains("auto") || super::super::capacity::pointed(x, args) {
        return None;
    }
    let on = super::named(super::super::set_of(set)?);
    if (Meter { x }).arity(&on) != Ok(1) {
        return None;
    }
    if nested(f) {
        let made = spread(x, args);
        if let (Ok(e), Some(sides)) = (&made, joint(x, args)) {
            let endless = sides.plus.value.is_infinite() || sides.minus.value.is_infinite();
            if endless && loose(e, x.params).iter().all(|n| crate::expand::is_defined(n)) {
                crate::expand::add_note(ENDLESS);
            }
        }
        return Some(made);
    }
    let parked = crate::expand::isolated(|| Parked::of(x, f, v)).ok()?.0;
    loose(&parked, x.params).iter().any(|n| n != "x").then(|| spread(x, args))
}

const ENDLESS: &str = "|f| の積分（∬|f|）は ∞ なので、積む順番を入れ替えると、値が変わることがあります";

// ---------------------------------------------------------------------------
// 直積の側
// ---------------------------------------------------------------------------

/// 2 重のくり返しの積分 1 つ: 内側と外側の、文字・集合・測度の式と、中身
struct Twice<'a> {
    inner: (&'a str, SetE, Expr),
    outer: (&'a str, SetE, Expr),
    body: &'a Expr,
}

/// 積分の節の、文字・集合・測度・中身（$\int_a^b\dots dx$ は、長さで測る閉区間）
fn layer(e: &Expr) -> Option<(&str, SetE, Expr, &Expr)> {
    let Expr::Binder { op, var: v, args, body } = e else { return None };
    match (op.as_str(), args.as_slice()) {
        ("lebint", [set, m]) => Some((v, super::named(super::super::set_of(set)?), m.clone(), body)),
        ("int", [a, b]) => {
            let open = |e: &Expr| e.infinity_sign().is_some();
            Some((v, SetE::Interval { lo: a.clone(), hi: b.clone(), lo_open: open(a), hi_open: open(b) }, var("dx"), body))
        }
        _ => None,
    }
}

impl<'a> Twice<'a> {
    fn read(e: &'a Expr) -> Option<Twice<'a>> {
        let (y, on, nu, inside) = layer(e)?;
        let (x, at, mu, body) = layer(inside)?;
        // 範囲が外の文字で動くもの・3 重の積分は、直積の上の積分ではない
        let mut inner = Vec::new();
        super::super::free_vars(&at, &mut inner);
        (x != y && !inner.iter().any(|n| n == y) && layer(body).is_none()).then_some(Twice { inner: (x, at, mu), outer: (y, on, nu), body })
    }

    /// 直積測度の上の積分の頼み（内側の文字が x、外側の文字が y）
    fn joint(&self, x: &mut Expander) -> Result<Ask, String> {
        let (u, v) = (self.inner.0, self.outer.0);
        let f = self.body.substitute(&|n| if n == u { Some(var("lebfirst")) } else { (n == v).then(|| var("lebsecond")) });
        let f = x.scalar(&f)?.substitute(&|n| match n {
            "lebfirst" => Some(var("x")),
            "lebsecond" => Some(var("y")),
            _ => None,
        });
        let mu = measure(x, u, &self.inner.2, self.body)?;
        let nu = measure(x, v, &self.outer.2, self.body)?;
        if mu.dim() > 1 || nu.dim() > 1 {
            return Err("平面の測度".into());
        }
        let on = SetE::Product(vec![self.inner.1.clone(), self.outer.1.clone()]);
        let parts = mu.parts.iter().flat_map(|p| nu.parts.iter().map(move |q| product_part(p, q))).collect();
        Ask::of(x, &f, "x", &on, Measure { parts, assumed: None })
    }
}

/// くり返しの積分の、直積測度の上での正の部分と負の部分（求められなければ `None`）
fn joint(x: &mut Expander, args: &[Expr]) -> Option<Sides> {
    let [Expr::Var(v), set, m, f] = args else { return None };
    let whole = Expr::Binder { op: "lebint".into(), var: v.clone(), args: vec![set.clone(), m.clone()], body: Box::new(f.clone()) };
    let twice = Twice::read(&whole)?;
    crate::expand::isolated(|| twice.joint(x).and_then(|q| q.sides(x))).ok()
}

// ---------------------------------------------------------------------------
// 順番を入れ替えた等式の行
// ---------------------------------------------------------------------------

/// 式を展開して、文字を替えても同じ中身か
fn same_body(x: &mut Expander, a: &Twice, b: &Twice) -> bool {
    // b は順番が逆なので、a の内側の文字が b の外側の文字
    let put = |e: &Expr, u: &str, v: &str| e.substitute(&|n| if n == u { Some(var("lebfirst")) } else { (n == v).then(|| var("lebsecond")) });
    let (f, g) = (put(a.body, a.inner.0, a.outer.0), put(b.body, b.outer.0, b.inner.0));
    f == g || matches!((x.scalar(&f), x.scalar(&g)), (Ok(f), Ok(g)) if f == g)
}

/// 順番だけを入れ替えた 2 つのくり返しの積分の等式。$\iint\lvert f\rvert$ が有限と分かる・分からない行の真偽は、両辺を別々に計算する今までの道が言う。
/// $\iint\lvert f\rvert=\infty$ の行だけ引き受け、値が同じでも、入れ替えてよいとは言わない
pub(in crate::views) fn row(row: &Row) -> Option<Result<Shaped, String>> {
    let text = row.source;
    if !(text.contains("@lebint(") || text.contains("@int(")) || !text.contains('=') {
        return None;
    }
    let chains = crate::parser::parse_system_with(text, &crate::expand::names()).ok()?;
    let [chain] = chains.as_slice() else { return None };
    let ([l, r], [crate::parser::Rel::Eq]) = (chain.exprs.as_slice(), chain.rels.as_slice()) else { return None };
    let (a, b) = (Twice::read(l)?, Twice::read(r)?);
    if a.inner.1 != b.outer.1 || a.outer.1 != b.inner.1 || a.inner.2 != b.outer.2 || a.outer.2 != b.inner.2 {
        return None;
    }
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    if !same_body(&mut x, &a, &b) || !loose(l, row.params).iter().all(|n| crate::expand::is_defined(n) || n == "dx") {
        return None;
    }
    let sides = crate::expand::isolated(|| a.joint(&mut x).and_then(|q| q.sides(&mut x))).ok()?;
    if !sides.plus.value.is_infinite() && !sides.minus.value.is_infinite() {
        return None;
    }
    use crate::limits_state::{eval, same, State};
    let state = |e: &Expr| crate::expand::isolated(|| eval::of_expr(e, row.params, eval::WORK).0);
    let (p, q) = (state(l).ok()?, state(r).ok()?);
    let equal = same(&p, &q);
    let mut s = Scene::new(match (equal, &p) {
        (Some(false), _) => format!("成り立たない（偽）（左 {}、右 {}）。∬|f| = ∞ なので、フビニの定理は使えない例です", p.told(), q.told()),
        (Some(true), State::Value(_) | State::Finite) => format!("両辺の値は、別々に計算してどちらも {}。ただし ∬|f| = ∞ なので、順番を入れ替えてよいことにはなりません", p.told()),
        (Some(true), _) => format!("両辺とも {}", p.told()),
        (None, _) => "真か偽か、この方法では決められません".into(),
    });
    s.note("両辺を、書いた順のまま別々に計算しました。∬|f| は、直積測度の上で、正の部分と負の部分を分けて調べました");
    let mut used = Vec::new();
    l.collect_vars(&mut used);
    used.retain(|v| row.params.contains_key(v));
    crate::expand::note_params(&used);
    Some(Ok(Shaped::Scene(s)))
}

/// くり返しの積分の節を、今までの積分と点の値の和の式に（極限・状態の道へ渡す形。`limits_state/eval.rs`）。くり返しでなければ `None`
pub(crate) fn lowered(v: &str, args: &[Expr], body: &Expr, params: &Params) -> Option<Expr> {
    if !nested(body) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, params);
    let [set, m] = args else { return None };
    crate::expand::isolated(|| value(&mut x, &[var(v), set.clone(), m.clone(), body.clone()]))?.ok()
}

/// 端の動く積分の [`super::running`] に渡す中身（よけた名前のまま。[`Parked::back`] で戻す）
pub(super) fn parked_ask(x: &mut Expander, f: &Expr, v: &str, measure: Measure) -> Result<Ask, String> {
    // 関数の名前だけの中身（∫ f dμ）は、今までどおり x の式に
    match Parked::of(x, f, v) {
        Ok(p) => Ok(Ask { f: p.0, on: SetE::Numbers('ℝ'), measure, dim: 1 }),
        Err(_) => Ask::of(x, f, v, &SetE::Numbers('ℝ'), measure),
    }
}

