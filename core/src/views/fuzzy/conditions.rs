//! ⚙「[0, 1] の演算として見る」: 2 変数の関数の曲面に、角の 4 点（真理値表の値）と、t ノルムの条件の答えを足す。
//!
//! 条件の答え方は 3 つだけ:
//! - 分数の点の組に反例があれば「×」と、その組（分数で計算できる式なら、比べた値もちょうど）
//! - 反例が無ければ、文書 31 の判定（`judge`）に $\forall x,y,z\in[0,1]$ の文を渡し、真と決まれば「○」
//! - それでも決まらなければ「調べた $n$ 組では成り立つ（全部ではない）」

use fieldnum::tnorm::{check, fractions, Condition, Tried, CONDITIONS};

use crate::equation::format_number;
use crate::exact::num::{Int, Nat, Rat};
use crate::expand::{pretty_name, set_def_name};
use crate::judge::Answer;
use crate::parser::{Chain, Expr, Formula, Rel, SetE};
use crate::scene::{Act, Action, Layer, Role, Scene, BREAK};
use crate::value_logic::finite::Truth;
use crate::views::{Row, Shaped};

/// 点の分母の上限を、この順に広げる（簡単な反例を先に見つけるため）
const DENOMINATORS: [u32; 3] = [2, 4, 6];
/// 丸めのある計算で「違う」とみなす差
const ROUNDING: f64 = 1e-7;

/// 行が決める 2 変数の演算: 名前（`T(x,y)=…` の行だけ）と、x, y の式
struct Operation {
    name: Option<String>,
    body: Expr,
    /// 今までの道に渡す文（`z=…` の行は、[0, 1]² だけに切る）
    clipped: Option<String>,
}

fn operation(row: &Row) -> Option<Operation> {
    let one = |t: &str| row.exprs(t).ok().and_then(|mut v| if v.len() == 1 { v.pop() } else { None });
    let (name, text, clipped) = match row.source.split_once('=') {
        Some((l, r)) if l.trim() == "z" => (None, r.trim().to_string(), Some(row.source.to_string())),
        Some((l, _)) => {
            let (head, args) = l.trim().strip_suffix(')')?.split_once('(')?;
            if args.split(',').count() != 2 {
                return None;
            }
            (Some(set_def_name(head.trim())), format!("{}(x,y)", head.trim()), None)
        }
        None => (None, row.source.to_string(), Some(row.source.to_string())),
    };
    let body = one(&text)?;
    let mut vars = Vec::new();
    body.collect_vars(&mut vars);
    if vars.iter().any(|v| !matches!(v.as_str(), "x" | "y") && !row.params.contains_key(v)) || matches!(body, Expr::Tuple(_) | Expr::Matrix { .. }) {
        return None;
    }
    crate::expand::note_params(&vars.into_iter().filter(|v| row.params.contains_key(v)).collect::<Vec<_>>());
    // 範囲の付いた行は、もう切ってある
    Some(Operation { name, body, clipped: clipped.filter(|t| !t.contains(['<', '>', '∈'])).map(|t| format!("{t},0<=x<=1,0<=y<=1")) })
}

/// ⚙ を入れた行の絵。2 変数の関数でなければ、今までどおり
pub(super) fn attach(row: &Row) -> Result<Shaped, String> {
    let Some(op) = operation(row) else { return Ok(Shaped::No) };
    let name = op.name.as_deref().map_or("T".to_string(), pretty_name);
    let mut s = Scene::new("");
    let mut exact = Exact { truth: Truth::new(row.params), body: &op.body, known: Default::default() };
    let corners: Vec<([u32; 2], Option<Rat>)> = [[0, 0], [1, 0], [0, 1], [1, 1]].map(|c| (c, exact.at(&whole(c[0]), &whole(c[1])))).to_vec();
    let rough = rounded(row, &op.body)?;
    let heights: Vec<f64> = corners.iter().map(|(c, _)| rough(f64::from(c[0]), f64::from(c[1]))).collect();
    let shown: Vec<String> = corners.iter().zip(&heights).map(|((_, v), h)| v.as_ref().map_or_else(|| format_number(*h), Rat::to_string)).collect();
    let table = match heights.as_slice() {
        [0.0, 0.0, 0.0, 1.0] => "「かつ」の真理値表と同じ",
        [0.0, 1.0, 1.0, 1.0] => "「または」の真理値表と同じ",
        [1.0, 0.0, 1.0, 1.0] => "「ならば」の真理値表と同じ",
        _ => "0・1 の「かつ」「または」「ならば」のどれとも違う",
    };
    s.note(format!("角の値: {name}(0,0) = {}・{name}(1,0) = {}・{name}(0,1) = {}・{name}(1,1) = {}（{table}）", shown[0], shown[1], shown[2], shown[3]));
    conditions(row, &op, &name, &mut s, &mut exact, &rough);
    if let Some(n) = &op.name {
        let latex = crate::algebra::latex_name(n);
        s.actions.push(Action { label: format!("{name} の含意の行を足す"), what: Act::AddRows(vec![format!("z=x\\Rightarrow_{{{latex}}}y")]) });
        s.actions.push(Action { label: format!("{name} の双対の行を足す"), what: Act::AddRows(vec![format!("z={latex}^{{*}}\\left(x,y\\right)")]) });
    }
    if row.draw {
        marks(row, &mut s, &heights, &shown);
    }
    Ok(match op.clipped {
        Some(t) => Shaped::Recast(t, s),
        None => Shaped::Over(s),
    })
}

fn whole(v: u32) -> Rat {
    Rat::from_parts(Int::from(v), Nat::ONE)
}

/// 分数での計算
struct Exact<'a> {
    truth: Truth<'a>,
    body: &'a Expr,
    /// 計算した値。結合の条件は (x, y, z) の全部の組で T(T(x,y),z) と T(x,T(y,z)) を比べるので、同じ (x, y) が何度も出る
    known: std::collections::HashMap<(Rat, Rat), Option<Rat>>,
}

impl Exact<'_> {
    fn at(&mut self, a: &Rat, b: &Rat) -> Option<Rat> {
        let key = (a.clone(), b.clone());
        if let Some(v) = self.known.get(&key) {
            return v.clone();
        }
        let v = self.truth.value_at(&[("x".into(), a.clone()), ("y".into(), b.clone())], self.body);
        self.known.insert(key, v.clone());
        v
    }
}

/// 丸めのある計算
fn rounded(row: &Row, body: &Expr) -> Result<impl Fn(f64, f64) -> f64, String> {
    let p = row.compile(body, &["x", "y"])?;
    Ok(move |a: f64, b: f64| {
        let mut out = [f64::NAN];
        p.eval_batch_real(&[&[a], &[b]], &mut out);
        out[0]
    })
}

/// 条件の名前と、その文
fn words(c: Condition) -> &'static str {
    match c {
        Condition::Commutes => "交換",
        Condition::Associates => "結合",
        Condition::Monotone => "単調",
        Condition::Unit => "単位元 1",
    }
}

fn conditions(row: &Row, op: &Operation, name: &str, s: &mut Scene, exact: &mut Exact, rough: &dyn Fn(f64, f64) -> f64) {
    // 判定に時間のかかる式（場合分けの多い T の結合）もあるので、条件ごとに区切り、答えを覚える
    let key = crate::timing::digest(&[&"tnorm", &op.body, row.params, &row.coarse]);
    let (mut done, job) = match crate::timing::resume::<Vec<Told>>(&key) {
        crate::timing::Resumed::Done(v) | crate::timing::Resumed::Paused(v) => (v, None),
        crate::timing::Resumed::Continue(v) => (v.unwrap_or_default(), Some(crate::timing::job())),
    };
    if let Some(job) = job {
        while let Some(c) = CONDITIONS.get(done.len()) {
            done.push(settle(row, op, *c, 1, exact, rough));
            if job.out_of_time() {
                break;
            }
        }
    }
    if done.len() < CONDITIONS.len() {
        crate::timing::note_unfinished(&format!("条件 {} / {} まで", done.len(), CONDITIONS.len()));
    }
    crate::timing::save(&key, done.clone(), done.len() == CONDITIONS.len());
    let all = done.len() == CONDITIONS.len();
    let (mut yes, mut open) = (Vec::new(), Vec::new());
    for (c, told) in CONDITIONS.into_iter().zip(done) {
        match told {
            Told::Holds => yes.push(words(c)),
            Told::Tried(n) => open.push(format!("{}は、調べた {} 組では成り立つ（全部ではない）", words(c), crate::timing::count_text(n as f64))),
            Told::Unknown => open.push(format!("{}は、この方法では調べられません", words(c))),
            Told::Fails(at, p, q) => s.note(format!("× {}: {}", words(c), sentence(c, name, &at, &p, &q))),
        }
    }
    if !yes.is_empty() {
        s.note(format!("○ {}（x, y, z が 0 から 1 までのすべてで成り立つ）", yes.join("・")));
    }
    if yes.len() == CONDITIONS.len() {
        s.note(format!("4 つの条件がすべて成り立つので、{name} は t ノルム（「かつ」を 0 と 1 の間へ広げた演算）"));
    }
    // 1 が単位元でなければ、「または」の側（0 が単位元）かを見る
    if all && !yes.contains(&words(Condition::Unit)) && matches!(settle(row, op, Condition::Unit, 0, exact, rough), Told::Holds) {
        s.note(if yes.len() == CONDITIONS.len() - 1 {
            format!("0 が単位元で、ほかの 3 つの条件が成り立つので、{name} は t コノルム（「または」を 0 と 1 の間へ広げた演算）")
        } else {
            "○ 0 が単位元（「または」の側）".to_string()
        });
    }
    open.iter().for_each(|t| s.note(format!("？ {t}")));
}

/// 条件 1 つの答え
#[derive(Debug, Clone)]
enum Told {
    Holds,
    Tried(u64),
    Unknown,
    /// 反例の組と、比べた 2 つの値の文
    Fails(Vec<String>, String, String),
}

/// 反例の文「T(T(1/2, 1/2), 0) = 1/4、T(1/2, T(1/2, 0)) = 3/8」
fn sentence(c: Condition, t: &str, at: &[String], p: &str, q: &str) -> String {
    match (c, at) {
        (Condition::Commutes, [a, b]) => format!("{t}({a}, {b}) = {p}、{t}({b}, {a}) = {q}"),
        (Condition::Associates, [a, b, c]) => format!("{t}({t}({a}, {b}), {c}) = {p}、{t}({a}, {t}({b}, {c})) = {q}"),
        (Condition::Monotone, [a, b, c]) => format!("{a} < {b} なのに、{c} と組み合わせた値が {p} から {q} に減る"),
        (Condition::Unit, [a]) => format!("{a} と 1 を組み合わせた値が {p}"),
        _ => String::new(),
    }
}

fn settle(row: &Row, op: &Operation, c: Condition, unit: u32, exact: &mut Exact, rough: &dyn Fn(f64, f64) -> f64) -> Told {
    let mut tried = 0;
    let mut full = true;
    for n in DENOMINATORS {
        let points: Vec<Rat> = fractions(n).into_iter().map(|(p, q)| Rat::from_parts(Int::from(p), Nat::from(q))).collect();
        let r: Tried<Rat> = check(c, &points, &whole(unit), &mut |a, b| exact.at(a, b), &|p, q| p != q, &|p, q| p > q);
        if let Some((at, p, q)) = r.counter {
            return Told::Fails(at.iter().map(Rat::to_string).collect(), p.to_string(), q.to_string());
        }
        tried = r.count;
        // 分数で計算できない組（根号など）が残れば、丸めのある計算でも見る
        full = r.count == total(c, points.len());
    }
    if !full {
        for n in DENOMINATORS {
            let names = fractions(n);
            let points: Vec<f64> = names.iter().map(|(p, q)| f64::from(*p) / f64::from(*q)).collect();
            let value = &mut |a: &f64, b: &f64| Some(rough(*a, *b)).filter(|v| v.is_finite());
            let r = check(c, &points, &f64::from(unit), value, &|p, q| (p - q).abs() > ROUNDING, &|p, q| *p > q + ROUNDING);
            if let Some((at, p, q)) = r.counter {
                let name = |v: &f64| names.iter().zip(&points).find(|x| x.1 == v).map_or(format_number(*v), |(f, _)| if f.1 == 1 { f.0.to_string() } else { format!("{}/{}", f.0, f.1) });
                let about = |v: f64| format!("約 {}", crate::views::signal::num_short(v));
                return Told::Fails(at.iter().map(name).collect(), about(p), about(q));
            }
            tried = tried.max(r.count);
        }
    }
    // 動かしている間は、軽い調べだけ
    if !row.coarse {
        if let Some((Answer::Known(true, _), used)) = crate::expand::isolated(|| crate::judge::decide(&statement(&op.body, c, unit), row.params)) {
            crate::expand::note_params(&used);
            return Told::Holds;
        }
    }
    if tried == 0 { Told::Unknown } else { Told::Tried(tried) }
}

/// [`check`] が調べる組の数（どれも値があるとき）
fn total(c: Condition, n: usize) -> u64 {
    let n = n as u64;
    match c {
        Condition::Commutes => n * (n - 1) / 2,
        Condition::Associates => n * n * n,
        Condition::Monotone => 2 * n * (n - 1),
        Condition::Unit => 2 * n,
    }
}

/// 条件を、$x,y,z\in[0,1]$ の全部についての文に
fn statement(body: &Expr, c: Condition, unit: u32) -> Formula {
    let v = |n: &str| Expr::Var(n.into());
    let t = |a: &Expr, b: &Expr| body.substitute(&|n: &str| match n {
        "x" => Some(a.clone()),
        "y" => Some(b.clone()),
        _ => None,
    });
    let rel = |a: Expr, r: Rel, b: Expr| Formula::Chain(Chain { pos: vec![0; 2], exprs: vec![a, b], rels: vec![r] });
    let (x, y, z, unit) = (v("x"), v("y"), v("z"), Expr::Num(f64::from(unit)));
    let (vars, inner): (&[&str], Formula) = match c {
        Condition::Commutes => (&["x", "y"], rel(t(&x, &y), Rel::Eq, t(&y, &x))),
        Condition::Associates => (&["x", "y", "z"], rel(t(&t(&x, &y), &z), Rel::Eq, t(&x, &t(&y, &z)))),
        Condition::Monotone => (
            &["x", "y", "z"],
            Formula::Implies(Box::new(rel(x.clone(), Rel::Le, y.clone())), Box::new(Formula::And(vec![rel(t(&x, &z), Rel::Le, t(&y, &z)), rel(t(&z, &x), Rel::Le, t(&z, &y))]))),
        ),
        Condition::Unit => (&["x"], Formula::And(vec![rel(t(&x, &unit), Rel::Eq, x.clone()), rel(t(&unit, &x), Rel::Eq, x.clone())])),
    };
    let range = SetE::Interval { lo: Expr::Num(0.0), hi: Expr::Num(1.0), lo_open: false, hi_open: false };
    vars.iter().rev().fold(inner, |f, n| Formula::Quant { exists: false, var: n.to_string(), range: Some(Box::new(range.clone())), body: Box::new(f) })
}

/// 角の点と、床の正方形
fn marks(row: &Row, s: &mut Scene, heights: &[f64], shown: &[String]) {
    let mut lines: Vec<_> = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [0.0, 0.0]].iter().map(|p| row.place(&[p[0], p[1], 0.0])).collect();
    lines.push(BREAK);
    let mut groups = [(Role::Closed, Vec::new(), Vec::new()), (Role::Open, Vec::new(), Vec::new()), (Role::Result, Vec::new(), Vec::new())];
    for (k, h) in heights.iter().enumerate().filter(|h| h.1.is_finite()) {
        let (a, b) = ((k % 2) as f64, (k / 2) as f64);
        if !row.flat {
            lines.extend([row.place(&[a, b, 0.0]), row.place(&[a, b, *h]), BREAK]);
        }
        let g = &mut groups[if *h == 1.0 { 0 } else if *h == 0.0 { 1 } else { 2 }];
        g.1.push(row.place(&[a, b, *h]));
        g.2.push(format!("({a}, {b}): {}", shown[k]));
    }
    s.line(Layer::new(Role::Aux, &lines));
    for (role, points, tags) in groups.into_iter().filter(|g| !g.1.is_empty()) {
        s.point(Layer { pieces: (0..points.len() as u32).collect(), tags, ..Layer::new(role, &points) });
    }
    let v = &row.view;
    let axes = if row.flat { 2 } else { 3 };
    if (0..axes).any(|k| v[2 * k] > 0.05 || v[2 * k + 1] < 0.95) || v[1] - v[0] > 6.0 {
        s.actions.push(Action { label: "図に合わせて拡大".into(), what: Act::Zoom([0.5, 0.5, if row.flat { 0.0 } else { 0.5 }, 0.8]) });
    }
}
