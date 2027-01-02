//! 行列・ベクトルの値の等式の、決めていない文字の入った行と、積の積分の行の真偽（文書 41 の CG6）。
//!
//! $A\int_0^te^{sA}\,ds=e^{tA}-I$・$\frac{d}{dt}\int_0^te^{sA}\,ds=e^{tA}$・$A(s)A(t)=A(t)A(s)$・$\det\prod_0^1(I+A\,ds)=e^{\int_0^1\operatorname{tr}A\,ds}$ など。
//!
//! 1. 両辺を**別々に**式の値にする。成分ごとの差が、式の計算だけですべて 0 なら「真」
//! 2. 式で書けない積の積分が残るときは、それを区間ごとの決まっていない行列に置いて（[`super::product_integral::closed::unknown`]）、
//!    方程式 $Y'=AY$ と区間のつなぎだけで差が 0 になれば「真」
//! 3. 文字に数を入れて両辺を比べ、違う値が 1 つでもあれば、それを反例にして「偽」
//! 4. どれでもなければ「決められません」（数が近いだけでは真と言わない）

use fieldnum::trees::CollectTree as _;
use super::product_integral::{self as product, closed};
use crate::equation::Plot;
use crate::eval::{Params, Program};
use crate::exact::convert::Converter;
use crate::exact::matrix::EMat;
use crate::exact::term::{add, neg, Term};
use crate::exact::limit::Point;
use crate::exact::{assume, ball, multiple, Stop};
use crate::expand::linalg::Mat;
use crate::expand::parts::place;
use crate::parser::{BinOp, Chain, Expr, Rel};
use num_complex::Complex64 as C;

/// 式の計算に使ってよい仕事の量
const WORK: u64 = 2_500_000;
/// 数を入れて比べる組の数
const TRIES: usize = 8;

/// 束縛していない、決めていない名前
fn letters(chain: &Chain, params: &Params) -> Vec<String> {
    let mut all = Vec::new();
    let bound = std::cell::RefCell::new(vec![product::STEP.to_string()]);
    for e in &chain.exprs {
        e.collect_vars(&mut all);
        e.rewrite(&|x| {
            if let Expr::Binder { op, var, .. } = x {
                if op != "diff" {
                    bound.borrow_mut().push(var.clone());
                }
            }
            // 経路の上を動く z（$\oint_{\lvert z\rvert=2}(zI-A)^{-1}dz$）
            if let Expr::Op { op, args } = x {
                if op == "intset" {
                    if let Some(Expr::Var(z)) = args.first().filter(|_| args.iter().any(|a| matches!(a, Expr::Op { op, .. } if op.starts_with("mode:d_") || op.starts_with(crate::contour::INNER)))) {
                        bound.borrow_mut().push(z.clone());
                    }
                }
            }
            None
        });
    }
    let bound = bound.into_inner();
    all.retain(|n| !bound.contains(n) && !params.contains_key(n) && !crate::expand::is_defined(n) && !matches!(n.as_str(), "I" | "E" | "O" | "T" | "∗" | "†"));
    all.sort();
    all.dedup();
    all
}

/// 座標 $x,y,z$ の入った行か（どの値でも成り立つかではなく、図にする）
pub(crate) fn has_coordinates(chain: &Chain, params: &Params) -> bool {
    letters(chain, params).iter().any(|n| matches!(n.as_str(), "x" | "y" | "z"))
}

/// 両辺を、単位行列 $I$・零行列 $O$・転置を開いた式に（大きさは相手の辺から決まる）
fn opened(l: &Expr, r: &Expr, params: &Params) -> (Expr, Expr) {
    let whole = |e: &Expr| crate::views::matrix_rows::opened(e, params).unwrap_or_else(|| e.clone());
    let zero = |e: &Expr| matches!(e, Expr::Var(n) if n == "O" && crate::views::matrix_words::free(n));
    match (zero(l), zero(r)) {
        (false, true) => return (whole(l), Expr::Num(0.0)),
        (true, false) => return (Expr::Num(0.0), whole(r)),
        _ => {}
    }
    match whole(&Expr::Bin(BinOp::Sub, Box::new(l.clone()), Box::new(r.clone()))) {
        Expr::Bin(BinOp::Sub, l, r) => (*l, *r),
        _ => (whole(l), whole(r)),
    }
}

/// 端が微分の文字の積の積分の微分 $\frac{d}{dt}\prod_a^t(I+A\,ds)=A(t)\prod_a^t(I+A\,ds)$。前後に掛かる、t の無い行列は、そのまま
fn differentiated(e: &Expr, params: &Params) -> Expr {
    e.rewrite(&|x| {
        let Expr::Binder { op, var: t, args, body } = x else { return None };
        if op != "diff" || !args.is_empty() {
            return None;
        }
        fn apart(e: &Expr, t: &str, params: &Params) -> Option<Expr> {
            match e {
                Expr::Neg(a) => Some(Expr::Neg(Box::new(apart(a, t, params)?))),
                Expr::Bin(BinOp::Mul, a, b) if !b.uses_var(t) => Some(Expr::Bin(BinOp::Mul, Box::new(apart(a, t, params)?), b.clone())),
                Expr::Bin(BinOp::Mul, a, b) if !a.uses_var(t) => Some(Expr::Bin(BinOp::Mul, a.clone(), Box::new(apart(b, t, params)?))),
                Expr::Binder { op, var, args, body } if product::is_name(op) => {
                    let [lo, hi] = args.as_slice() else { return None };
                    let moving = matches!(hi, Expr::Var(v) if v == t) && !lo.uses_var(t) && (var == t || !body.uses_var(t));
                    let a = product::generator(op, body, params).ok().filter(|_| moving)?;
                    let a = a.substitute(&|n| (n == var).then(|| Expr::Var(t.into())));
                    Some(Expr::Bin(BinOp::Mul, Box::new(a), Box::new(e.clone())))
                }
                _ => None,
            }
        }
        apart(body, t, params)
    })
}

/// 1 つの辺の、式の値。端が文字の積分の答えは、文字に 0 のまわり（`positive` なら正の数だけ）の数を入れて確かめる
fn side(e: &Expr, letters: &[String], params: &Params, positive: bool) -> Result<Term, Stop> {
    let at = if positive { 17 } else { 7 };
    let defs = crate::expand::current_defs();
    let mut c = Converter::new(&defs, params);
    let near: Vec<multiple::Step> = letters.iter().enumerate().flat_map(|(k, n)| multiple::near(n, &Point::Finite(Term::rat(at + 4 * k as i64, 10)), 0)).collect();
    let t = multiple::with_outer(&near, || {
        if positive {
            letters.iter().for_each(|n| {
                c.hold(n, Term::Sym(n.clone()), assume::Props::POSITIVE);
            });
            // |t| は t に
            c.term(e).map(|t| assume::refine(&t, &c.assume))
        } else {
            c.with_letters(letters, &[], e)
        }
    })?;
    if t.has_division_by_zero() { Err(Stop::NotFound("0 で割っています".into())) } else { Ok(t) }
}

/// 式だけで分かったこと
#[derive(Debug, PartialEq)]
enum Known {
    Same,
    /// 違う成分（場所の番号, 列の数）。文字の無いときだけ
    Differs(usize, usize),
    Unknown,
}

fn compare(l: &Term, r: &Term, letters: &[String]) -> Known {
    let names: Vec<&str> = letters.iter().map(String::as_str).collect();
    let size = |t: &Term| EMat::of_term(t);
    let (a, b, cols) = match (size(l), size(r)) {
        (Some(a), Some(b)) if a.rows == b.rows && a.cols == b.cols => (a.a, b.a, a.cols),
        // O と比べる
        (Some(a), None) if r.is_zero() => { let n = a.a.len(); (a.a, vec![Term::zero(); n], a.cols) }
        (None, Some(b)) if l.is_zero() => { let n = b.a.len(); (vec![Term::zero(); n], b.a, b.cols) }
        (None, None) => (vec![l.clone()], vec![r.clone()], 1),
        _ => return Known::Unknown,
    };
    let mut open = false;
    for (k, (x, y)) in a.iter().zip(&b).enumerate() {
        let d = add(vec![x.clone(), neg(y.clone())]);
        if closed::vanishes(&d, &names) {
            continue;
        }
        if d.is_number() && ball::is_zero(&d, &mut Vec::new()) == Some(false) {
            return Known::Differs(k, cols);
        }
        open = true;
    }
    if open { Known::Unknown } else { Known::Same }
}

/// どこまで分かったか
#[derive(PartialEq)]
enum How {
    /// 両辺の式の値から
    Plain,
    /// 文字を正の数とみなした答えから（$\int_1^t\frac{ds}s=\ln t$）。負の数で両辺が決まらないときだけ、全部で成り立つと言える
    Positive,
    /// 積の積分の規則から
    Rule,
}

fn by_form(l: &Expr, r: &Expr, letters: &[String], params: &Params) -> (Known, How) {
    let run = |l: &Expr, r: &Expr, positive: bool| {
        crate::exact::with_work_limit(WORK, || {
            let (Ok(p), Ok(q)) = (side(l, letters, params, positive), side(r, letters, params, positive)) else { return Known::Unknown };
            if crate::exact::exhausted() { Known::Unknown } else { compare(&p, &q, letters) }
        })
        .0
    };
    let plain = run(l, r, false);
    if plain == Known::Unknown && !letters.is_empty() && run(l, r, true) == Known::Same {
        return (Known::Same, How::Positive);
    }
    let holds = |e: &Expr| {
        let found = std::cell::Cell::new(false);
        e.rewrite(&|x| {
            found.set(found.get() || matches!(x, Expr::Binder { op, .. } if product::is_name(op)));
            None
        });
        found.get()
    };
    if plain != Known::Unknown || !(holds(l) || holds(r)) {
        return (plain, How::Plain);
    }
    // 決まっていない行列で同じと言えるときだけ使う（違うとは言えない）
    let (l, r) = (differentiated(l, params), differentiated(r, params));
    if closed::unknown(|| run(&l, &r, false) == Known::Same) { (Known::Same, How::Rule) } else { (Known::Unknown, How::Plain) }
}

/// 数を入れた値（成分）と、列の数。数値の手続きを通ったか
fn number(e: &Expr, params: &Params) -> Option<(Vec<C>, usize, bool)> {
    let (out, rough) = crate::expand::numeric_in(|| {
        crate::expand::isolated(|| {
            let v = crate::expand::units::settled(crate::expand::expand(e, params).ok()?).ok()?;
            let m = Mat::of(&v).unwrap_or(Mat { rows: 1, cols: 1, items: vec![v] });
            let items = m
                .items
                .iter()
                .map(|e| {
                    let p = Program::compile_with(e, &[], params).ok()?;
                    let mut out = [C::default()];
                    p.eval_batch(&[], &mut out);
                    (out[0].re.is_finite() && out[0].im.is_finite()).then_some(out[0])
                })
                .collect::<Option<Vec<_>>>()?;
            Some((items, m.cols))
        })
    });
    out.map(|(v, c)| (v, c, rough))
}

fn shown(z: C) -> String {
    let n = crate::limit::number_text;
    match z.im {
        y if y == 0.0 => n(z.re),
        y if z.re == 0.0 => format!("{}i", n(y)),
        y => format!("{} {} {}i", n(z.re), if y < 0.0 { "−" } else { "+" }, n(y.abs())),
    }
}

/// k 番目に試す文字の値
fn values(letters: &[String], k: usize) -> Vec<(String, f64)> {
    const AT: [f64; TRIES] = [0.7, 1.3, -0.6, 2.1, 0.4, -1.7, 1.9, 0.2];
    letters.iter().enumerate().map(|(j, n)| (n.clone(), AT[(k + 3 * j) % TRIES] + 0.11 * j as f64)).collect()
}

/// 数を入れて比べた結果
enum Tried {
    /// 反例の文
    Counter(String),
    /// 比べられた組の数と、いちばん大きかった違い（大きさに対して）、負の数を入れて比べられた組があったか
    Close(usize, f64, bool),
}

fn by_number(l: &Expr, r: &Expr, letters: &[String], params: &Params) -> Tried {
    let (mut good, mut worst, mut below) = (0, 0.0f64, false);
    for k in 0..if letters.is_empty() { 1 } else { TRIES } {
        let at = values(letters, k);
        let mut with = params.clone();
        with.extend(at.iter().map(|(n, v)| (n.clone(), C::new(*v, 0.0))));
        let (Some(p), Some(q)) = (number(l, &with), number(r, &with)) else { continue };
        let cols = p.1.max(q.1);
        let (a, b) = match (p.0.len(), q.0.len()) {
            (n, m) if n == m => (p.0, q.0),
            (n, 1) if q.0[0] == C::default() => (p.0, vec![C::default(); n]),
            (1, m) if p.0[0] == C::default() => (vec![C::default(); m], q.0),
            _ => continue,
        };
        let size = a.iter().chain(&b).fold(1.0f64, |s, z| s.max(z.norm()));
        // 数値の積分などを通った値は、その誤差より十分に大きく違うときだけ
        let far = if p.2 || q.2 { 1e-6 } else { 1e-9 } * size;
        let gap = |j: usize| (a[j] - b[j]).norm();
        if let Some(j) = (0..a.len()).find(|j| gap(*j) > far) {
            let when = at.iter().map(|(n, v)| format!("{} = {}", crate::expand::screen_name(n), crate::limit::number_text(*v))).collect::<Vec<_>>().join("、");
            let when = if when.is_empty() { String::new() } else { format!("{when} のとき、") };
            let part = if a.len() == 1 { String::new() } else { format!("{}が、", place(j, cols)) };
            return Tried::Counter(format!("{when}{part}左辺 {}・右辺 {}", shown(a[j]), shown(b[j])));
        }
        good += 1;
        below |= at.iter().any(|(_, v)| *v < 0.0);
        worst = (0..a.len()).fold(worst, |w, j| w.max(gap(j) / size));
    }
    Tried::Close(good, worst, below)
}

/// 等式の行（`differ` なら、= を ≠ と書いた行）の答えの文。どちらの辺の値も分からなければ None
pub(crate) fn decide(chain: &Chain, differ: bool, params: &Params) -> Option<String> {
    if chain.rels.is_empty() || !chain.rels.iter().all(|r| *r == Rel::Eq) || differ && chain.rels.len() > 1 {
        return None;
    }
    let letters = letters(chain, params);
    let mut by_rule = false;
    let mut open: Option<(usize, f64)> = None;
    for pair in chain.exprs.windows(2) {
        let (l, r) = opened(&pair[0], &pair[1], params);
        let (known, how) = by_form(&l, &r, &letters, params);
        by_rule |= how == How::Rule;
        if known == Known::Same && how != How::Positive {
            continue;
        }
        let tried = by_number(&l, &r, &letters, params);
        if known == Known::Same && matches!(tried, Tried::Close(n, _, false) if n > 0) {
            continue;
        }
        let why = match (tried, known) {
            (Tried::Counter(why), _) => why,
            (_, Known::Differs(k, cols)) => format!("{}が違います", place(k, cols)),
            (Tried::Close(0, ..), _) => return None,
            (Tried::Close(n, gap, _), _) => {
                open = Some(open.map_or((n, gap), |o| (o.0.min(n), o.1.max(gap))));
                continue;
            }
        };
        return Some(match (differ, letters.is_empty()) {
            (true, true) => format!("成り立つ（真）（{why}）"),
            // 文字の全部の値で違うかは、1 組の値では分からない
            (true, false) => format!("両辺は、いつも同じではありません（{why}）。どの値でも違うかは決められません"),
            (false, true) => format!("成り立たない（偽）（{why}）"),
            (false, false) => format!("成り立たない（偽）。反例: {why}"),
        });
    }
    let any = if letters.is_empty() { String::new() } else { format!("。両辺が決まるどの {} でも", letters.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("、")) };
    Some(match open {
        Some((n, gap)) => {
            let digits = if gap < 1e-15 { 15 } else { (-gap.log10()).floor() as i32 };
            let sets = if letters.is_empty() { String::new() } else { format!("調べた {n} 組の値で、") };
            format!("決められません（{sets}数値では両辺が {digits} 桁ほど一致しますが、式で同じとは示せません）")
        }
        None if differ => format!("成り立たない（偽）（両辺は等しい{any}）"),
        None if by_rule => format!("成り立つ（真）{any}（Y′ = A Y の解の規則から。両辺を別々に計算した式が同じ）"),
        None if letters.is_empty() => "成り立つ（真）（両辺を別々に計算した式が同じ）".into(),
        // $(A\otimes I)(I\otimes B)=B\otimes A$・$AX+XB=O$（A・B は行列）の、決めていない大文字は、数とは限らない
        None => crate::discrete::beside_matrices(&letters).unwrap_or_else(|| format!("成り立つ（真）{any}（両辺を別々に計算した式が同じ）")),
    })
}

/// 今までの道が「行列どうしの等式は描けません」と断った行を受ける。決められなければ、もとの誤り `why` のまま
pub(crate) fn settle(source: &str, params: &Params, why: String) -> Result<Plot, String> {
    // 成分が決めていない文字の行列の文（文書 37 の LN8）
    if let Some(kind) = super::conditions::lettered(source, params) {
        crate::expand::clear_notes();
        crate::expand::set_kind(kind);
        super::note_sliders(source, params);
        return Ok(Plot::Multi(Vec::new()));
    }
    // det(λI − M) = (det(λI − A))^2 の λ
    if let Some(kind) = Some(&why).filter(|w| w.contains("ここでは使えません")).and_then(|_| super::block_quantified::lettered(source, params)) {
        crate::expand::clear_notes();
        crate::expand::set_kind(kind);
        super::note_sliders(source, params);
        return Ok(Plot::Multi(Vec::new()));
    }
    // Q∈O(3)・S∈Sym(3): 行列の名前の性質を決めるだけの行（views/expansion/isotropy.rs）
    if let Some(kind) = super::expansion::declared(source, params) {
        crate::expand::clear_notes();
        crate::expand::set_kind(kind);
        return Ok(Plot::Multi(Vec::new()));
    }
    // e^{t(A+B)+t^2[A,B]} のように、文字のままでは指数の値を書けない行も、数を入れて比べる
    // 決めた関数の引数だけが残る等式 det DT(r,s)=r²・L(u,v)N(u,v)−M(u,v)²=…
    let named = why.contains("ここでは使えません") || why.contains(crate::equation::NO_COORDINATE);
    if !named && !why.contains(crate::equation::MATRIX_EQUATION) && !why.contains(super::matrix_functions::NO_LETTERS) {
        return Err(why);
    }
    let Ok(mut chains) = crate::parser::parse_system_with(source, &crate::expand::names()) else { return Err(why) };
    let [chain] = chains.as_mut_slice() else { return Err(why) };
    if named && !arguments_only(chain, params) {
        return Err(why);
    }
    hessians(chain, params);
    let chain = &*chain;
    // 名前・関数の値だけの左辺は、定義の行
    if matches!(chain.exprs[0], Expr::Var(_)) {
        return Err(why);
    }
    // 成分が決めていない文字の行列は、成分を書いた式にして（文字の値も変えて調べるため。文書 37 の LN8）
    let inside = std::cell::RefCell::new(Vec::new());
    let exprs: Vec<Expr> = chain.exprs.iter().map(|e| crate::judge::matrices::entries_written(e, params, &inside)).collect();
    let written = if inside.borrow().is_empty() { chain.clone() } else { Chain { exprs, ..chain.clone() } };
    let Some(kind) = decide(&written, false, params) else { return Err(why) };
    crate::expand::clear_notes();
    crate::expand::set_kind(kind);
    super::note_sliders(source, params);
    Ok(Plot::Multi(Vec::new()))
}

/// 等式に残る文字が全部、決めた関数の行と同じ引数（$T(r,s)=\dots$ の行の下の $T(r,s)$ の r と s）か。座標の文字があれば、図の行。
/// $f(x)=x^2$ の下の $f(a)$ の a は、決め忘れた文字かもしれないので、ここでは読まない（「スライダーを追加」の誤りのまま）
fn arguments_only(chain: &Chain, params: &Params) -> bool {
    let free = letters(chain, params);
    if chain.rels.is_empty() || free.is_empty() || free.iter().any(|n| matches!(n.as_str(), "x" | "y" | "z") || n.strip_prefix('x').is_some_and(|k| !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit()))) {
        return false;
    }
    let seen = std::cell::RefCell::new(Vec::new());
    let defs = crate::expand::current_defs();
    for e in &chain.exprs {
        e.rewrite(&|x| {
            let (name, args) = match x {
                Expr::Apply { name, args, .. } => (name, args.as_slice()),
                Expr::Op { op, args } if op == crate::parser::INDEXED || matches!(op.as_str(), "jacobian" | "hessian") => match args.as_slice() {
                    [Expr::Var(f), _, rest @ ..] if op == crate::parser::INDEXED => (f, rest),
                    [Expr::Var(f), rest @ ..] => (f, rest),
                    _ => return None,
                },
                _ => return None,
            };
            if let Some(crate::expand::Def::Function { args: own, .. }) = defs.get(name) {
                own.iter().zip(args).for_each(|(o, a)| if matches!(a, Expr::Var(n) if n == o) { seen.borrow_mut().push(o.clone()) });
            }
            None
        });
    }
    let seen = seen.into_inner();
    free.iter().all(|n| seen.contains(n))
}

/// 行列と比べた $\nabla^2f(x,y)$ は、ラプラシアンでなくヘッセ行列
fn hessians(chain: &mut Chain, params: &Params) {
    let table = |e: &Expr| matches!(crate::expand::matrix_value(e, params), Ok(Some((r, c, _))) if r == c && r > 1);
    let lap = |e: &Expr| if let Expr::Op { op, args } = e { (op == "lap" && args.len() == 1).then(|| args[0].clone()) } else { None };
    if !chain.exprs.iter().any(table) || !chain.exprs.iter().any(|e| lap(e).is_some()) {
        return;
    }
    let mut changed = false;
    for e in &mut chain.exprs {
        let Some(f) = lap(e) else { continue };
        let Ok(body) = crate::expand::isolated(|| crate::expand::expand(&f, params)) else { continue };
        let names: Vec<String> = match &f {
            Expr::Apply { args, .. } => args.iter().filter_map(|a| if let Expr::Var(n) = a { Some(n.clone()) } else { None }).collect(),
            _ => ["x", "y", "z"].iter().filter(|n| body.uses_var(n)).map(|n| n.to_string()).collect(),
        };
        let items: Result<Vec<Expr>, String> = names.iter().flat_map(|a| names.iter().map(|b| (a.clone(), b.clone()))).map(|(a, b)| crate::diff::diff(&body, &a).and_then(|d| crate::diff::diff(&d, &b))).collect();
        if let (Ok(items), 2..) = (items, names.len()) {
            *e = Expr::Matrix { rows: names.len(), cols: names.len(), items };
            changed = true;
        }
    }
    if changed {
        crate::expand::add_note("行列と比べた ∇²f は、ヘッセ行列（2 階の偏導関数を並べた行列）と読みました");
    }
}

/// 値がベクトル・行列の積分の入った、文字の等式 $\int_0^t(\cos s,\sin s)\,ds=(\sin t,1-\cos t)$（どの t でも成り立つか）。
/// 座標の入った行・文字の無い行・定義の行は、今までの道
pub(crate) fn row(row: &super::Row) -> Result<super::Shaped, String> {
    use super::Shaped;
    let s = row.source;
    if s.starts_with("@int(") && !s.contains('=') {
        return Ok(indefinite(row).map_or(Shaped::No, Shaped::Scene));
    }
    if !s.contains('=') || !(s.contains("@int(") && (s.contains(',') || s.contains('⟦'))) || s.contains(|c| "⇔⇒∧∨¬∈⦃∣≠<>≤≥;".contains(c) && c != ';') {
        return Ok(Shaped::No);
    }
    let Ok(chains) = crate::parser::parse_system_with(s, &crate::expand::names()) else { return Ok(Shaped::No) };
    let [chain] = chains.as_slice() else { return Ok(Shaped::No) };
    if has_coordinates(chain, row.params) || chain.exprs.len() < 2 || chain.rels.iter().any(|r| *r != Rel::Eq) || crate::expand::definition_line(&chain.exprs[0]).is_some() || !chain.exprs.iter().any(crate::expand::parts::has_integral) {
        return Ok(Shaped::No);
    }
    let free = letters(chain, row.params);
    if free.is_empty() {
        return Ok(Shaped::No);
    }
    let at: Params = row.params.iter().map(|(n, v)| (n.clone(), *v)).chain(values(&free, 0).into_iter().map(|(n, v)| (n, C::new(v, 0.0)))).collect_tree();
    if !chain.exprs.iter().any(|e| number(e, &at).is_some_and(|v| v.0.len() > 1)) {
        return Ok(Shaped::No);
    }
    let Some(kind) = decide(chain, false, row.params) else { return Ok(Shaped::No) };
    crate::expand::clear_notes();
    super::note_sliders(s, row.params);
    Ok(Shaped::Scene(crate::scene::Scene::new(kind)))
}

/// 値が行列の不定積分だけの行 $\int A(s)\,ds$: 描く図形は無い。成分は厳密値の欄に出る
fn indefinite(row: &super::Row) -> Option<crate::scene::Scene> {
    let e = crate::parser::parse_with(row.source, &crate::expand::names()).ok()?;
    let Expr::Binder { op, var, args, .. } = &e else { return None };
    if op != "int" || !args.is_empty() || row.params.contains_key(var) || !crate::expand::parts::has_integral(&e) {
        return None;
    }
    let m = crate::expand::isolated(|| crate::expand::expand(&e, row.params)).ok()?;
    let Expr::Matrix { rows, cols, .. } = m else { return None };
    super::note_sliders(row.source, row.params);
    Some(crate::scene::Scene::new(format!("不定積分（{rows}×{cols} の行列。成分ごとの原始関数は、厳密値の欄）")))
}
