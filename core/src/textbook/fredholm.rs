//! 両端の決まった積分方程式 $u(x)=g(x)+\lambda\int_a^bK(x,y)u(y)\,dy$ を解いて、$u(x)=\dots$ の定義の行に直す。
//!
//! | 核 | 解き方 | 答え |
//! |---|---|---|
//! | $\sum_ra_r(x)b_r(y)$ に分かれる（$x+y$・$xy$・$\cos(x-y)$） | [`separable`]: $c_r=\int b_ru$ の連立 1 次方程式 | 厳密 |
//! | 分かれない（$e^{-\lvert x-y\rvert}$・$\min(x,y)$） | [`numeric`]: 求積の点を増やしながら解く | 近似。残差は、解くのに使っていない点で測る |
//!
//! - $\lambda$ が固有値の逆数（$\det(I-\lambda A)=0$）なら、解が無いか、1 つに決まらない。定義の行にはできないので、印 `@inteq(番号)` に替えて
//!   `views/kernel.rs` が文と図にする。同次の式 $\int_a^bK(x,y)u(y)\,dy=\mu u(x)$（固有値の式）も同じ道
//! - 解いた行は、ほかの行の $u(0.5)$・$\int_0^1u$・図に、ふつうの関数として使える。解けなかった $u$ を使う行には、わけを出す
//! - $u(y)^2$ のように、$u$ について 1 次でない式は解かない（1 次として解くと違う答えになる）
//! - 解いた中身（核・$g$・$\lambda$・解き方）は、直した文ごとに覚えておき（[`found`]）、図が使う

use std::cell::RefCell;
use std::rc::Rc;

use super::{Read, Sheet};
use crate::diff::{add, neg};
use crate::eval::{Params, Program};
use crate::parser::{BinOp, Expr};
use crate::views::set_of_sets::{matching, name_of, split};

pub(crate) mod numeric;
pub(crate) mod separable;

/// 積分の中の $u(y)$・外の $u(x)$・積分の変数の代わりの文字
const INNER: &str = "\u{1}u";
const OUTER: &str = "\u{1}v";
const DUMMY: &str = "\u{1}y";
/// 核と右辺の、図と計算で使う変数の名前
pub(crate) const X: &str = "x";
pub(crate) const Y: &str = "y";

/// 解けなかった・解の行にできない式の印の頭
pub(crate) const MARK: &str = "@inteq(";
/// 近似の解の命令の頭
const NEAR: &str = "@nearsol(";
/// 覚えておく方程式の数（古いものから捨て、要れば解き直す）
const KEPT: usize = 256;

/// 読んだ方程式 $u(x)=g(x)+\lambda\int_a^bK(x,y)u(y)dy$。式の変数は [`X`]・[`Y`] にそろえてある
#[derive(Debug, Clone)]
pub(crate) struct Equation {
    pub unknown: String,
    pub var: String,
    pub dummy: String,
    pub from: Expr,
    pub to: Expr,
    pub kernel: Expr,
    pub free: Expr,
    /// 積分に掛かる数 $\lambda$
    pub factor: Expr,
    /// 固有値の式 $\int Ku=\mu u$ の $\mu$（$g=0$ のとき。値の決まっていない文字のままなら、固有値の全部を求める）
    pub eigen: Option<Expr>,
    /// 式の後ろに書いた範囲の文（`0<=x<=1`）
    pub domain: Option<String>,
}

/// 答え
#[derive(Debug, Clone)]
pub(crate) enum Answer {
    /// 厳密な解（エンジンの文・LaTeX・連立の元の数）
    Exact { text: String, latex: String, terms: usize },
    /// 近似の解
    Near(numeric::Near),
    /// 解が無い（わけの文）
    Nothing { why: String },
    /// 1 つに決まらない: 1 つの解と、足してよい関数（エンジンの文と LaTeX）
    Many { text: String, latex: String, null: Vec<(String, String)> },
    /// 決められない
    Unsure { why: String },
    /// 固有値の式
    Eigen,
}

/// 解いた方程式
#[derive(Debug)]
pub(crate) struct Found {
    pub eq: Equation,
    pub answer: Answer,
    pub lambda: f64,
    pub ends: (f64, f64),
    /// $K(x,y)$・$g(x)$ を計算する命令
    pub kernel: Program,
    pub free: Program,
    /// 折れ目・跳びの起こる所で 0 になる式（$x,y$ の命令と、$y$ を使うか・$x$ を使うか）
    pub kinks: Vec<numeric::Kink>,
    pub free_kinks: Vec<numeric::Kink>,
    /// 分かれる核の部品と、厳密な固有値（書ければ）
    pub parts: Option<separable::Parts>,
    /// 使ったスライダーと、その値
    pub sliders: Vec<String>,
    values: Vec<Option<num_complex::Complex64>>,
}

thread_local! {
    /// 解いた方程式（読んだ形とスライダーの値の鍵ごと）
    static DONE: RefCell<Vec<(String, Result<Rc<Found>, String>)>> = const { RefCell::new(Vec::new()) };
    /// 直した行の文と、解いた中身
    static ROWS: RefCell<Vec<(String, Rc<Found>)>> = const { RefCell::new(Vec::new()) };
    /// 今読んでいる、ほかの行の未知の関数
    static BUSY: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// 近似の解（[`name_of_found`] の番号）
    static SOLVED: RefCell<Vec<(u64, Rc<Found>)>> = const { RefCell::new(Vec::new()) };
}

/// 直した行の文 `source` の中身
pub(crate) fn found(source: &str) -> Option<Rc<Found>> {
    let source = source.trim();
    ROWS.with(|r| r.borrow().iter().rev().find(|x| x.0 == source).map(|x| x.1.clone()))
}

fn keep(text: &str, f: &Rc<Found>) {
    ROWS.with(|r| {
        let mut r = r.borrow_mut();
        r.retain(|x| x.0 != text);
        if r.len() >= KEPT {
            r.remove(0);
        }
        r.push((text.into(), f.clone()));
    });
}

/// 近似の解を、番号で引けるように覚える
fn remember(f: &Rc<Found>) {
    if matches!(f.answer, Answer::Near(_)) {
        let id = name_of_found(f);
        SOLVED.with(|s| {
            let mut s = s.borrow_mut();
            s.retain(|x| x.0 != id);
            if s.len() >= KEPT {
                s.remove(0);
            }
            s.push((id, f.clone()));
        });
    }
}

// ---------------------------------------------------------------------------
// 読み
// ---------------------------------------------------------------------------

/// 未知の $u$ について 1 次の式: `slope`・u + `rest` + 積分の和
struct Linear {
    slope: Expr,
    rest: Expr,
    integrals: Vec<Integral>,
}

struct Integral {
    by: Expr,
    var: String,
    from: Expr,
    to: Expr,
    body: Expr,
}

/// 読めなかったわけ
enum Miss {
    /// この形の式ではない（今までの道へ）
    Other,
    /// この形だが、解かない（わけ）
    Refused(String),
}

fn zero() -> Expr {
    Expr::Num(0.0)
}

fn one() -> Expr {
    Expr::Num(1.0)
}

/// 積・商。`diff::mul`・`div` と違い、数どうしを f64 で計算しない（1/3 を 0.333… にすると、厳密に解けない）
fn mul(a: Expr, b: Expr) -> Expr {
    match (&a, &b) {
        (Expr::Num(v), _) | (_, Expr::Num(v)) if *v == 0.0 => zero(),
        (Expr::Num(v), _) if *v == 1.0 => b,
        (_, Expr::Num(v)) if *v == 1.0 => a,
        _ => Expr::Bin(BinOp::Mul, Box::new(a), Box::new(b)),
    }
}

fn div(a: Expr, b: Expr) -> Expr {
    if b == one() || is_zero(&a) { a } else { Expr::Bin(BinOp::Div, Box::new(a), Box::new(b)) }
}

fn is_zero(e: &Expr) -> bool {
    *e == zero()
}

fn has_integral(e: &Expr) -> bool {
    let hit = std::cell::Cell::new(false);
    e.rewrite(&|e| {
        hit.set(hit.get() || matches!(e, Expr::Binder { op, .. } if op == "int"));
        None
    });
    hit.get()
}

/// `e` を、文字 `u` の 1 次式に。1 次でなければ Refused
fn linear(e: &Expr, u: &str, name: &str) -> Result<Linear, Miss> {
    let plain = |rest: Expr| Linear { slope: zero(), rest, integrals: Vec::new() };
    let curved = || Miss::Refused(format!("{name} について 1 次でない積分方程式（{name}² や sin {name} が入ったもの）は解きません。1 次の式 u(x) = g(x) + λ∫K(x,y)u(y)dy だけを解きます"));
    let scaled = |l: Linear, by: &Expr| Linear {
        slope: mul(by.clone(), l.slope),
        rest: mul(by.clone(), l.rest),
        integrals: l.integrals.into_iter().map(|i| Integral { by: mul(by.clone(), i.by.clone()), ..i }).collect(),
    };
    let holds = |e: &Expr| e.uses_var(u) || has_unknown_integral(e, u);
    Ok(match e {
        Expr::Var(v) if v == u => Linear { slope: one(), rest: zero(), integrals: Vec::new() },
        e if !holds(e) => plain(e.clone()),
        Expr::Neg(a) => scaled(linear(a, u, name)?, &Expr::Num(-1.0)),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let (a, mut b) = (linear(a, u, name)?, linear(b, u, name)?);
            if *op == BinOp::Sub {
                b = scaled(b, &Expr::Num(-1.0));
            }
            Linear { slope: add(a.slope, b.slope), rest: add(a.rest, b.rest), integrals: a.integrals.into_iter().chain(b.integrals).collect() }
        }
        Expr::Bin(BinOp::Mul, a, b) if !holds(a) => scaled(linear(b, u, name)?, a),
        Expr::Bin(BinOp::Mul, a, b) if !holds(b) => scaled(linear(a, u, name)?, b),
        Expr::Bin(BinOp::Div, a, b) if !holds(b) => scaled(linear(a, u, name)?, &div(one(), (**b).clone())),
        Expr::Binder { op, var, args, body } if op == "int" => {
            let [from, to] = args.as_slice() else { return Err(Miss::Other) };
            Linear { slope: zero(), rest: zero(), integrals: vec![Integral { by: one(), var: var.clone(), from: from.clone(), to: to.clone(), body: (**body).clone() }] }
        }
        _ => return Err(curved()),
    })
}

/// 中に $u(\cdot)$ の代わりの文字を持つ積分があるか
fn has_unknown_integral(e: &Expr, _u: &str) -> bool {
    let hit = std::cell::Cell::new(false);
    e.rewrite(&|e| {
        if matches!(e, Expr::Binder { op, body, .. } if op == "int" && calls(body)) {
            hit.set(true);
        }
        None
    });
    hit.get()
}

/// 未知の関数を使っているか（[`mark`] の後の式）
fn calls(e: &Expr) -> bool {
    let hit = std::cell::Cell::new(false);
    e.rewrite(&|e| {
        hit.set(hit.get() || matches!(e, Expr::Apply { name, .. } if name == INNER));
        None
    });
    hit.get()
}

/// ほかの行の積分方程式が決める関数 `name` の、解いた文と変数。積分方程式の行でなければ None
fn solved_elsewhere(name: &str, sheet: &Sheet) -> Option<Result<(String, String), String>> {
    let l = sheet.lines.iter().find(|l| l.contains("@int(") && defines(l, name) && calls_itself(l, name))?;
    if BUSY.with(|b| b.borrow().iter().any(|n| n == name)) {
        return Some(Err(format!("{name} を決める積分方程式と、互いに相手を使っているので、解けません")));
    }
    BUSY.with(|b| b.borrow_mut().push(name.into()));
    let got = equation(l, sheet).and_then(|eq| solve(eq, sheet.params));
    BUSY.with(|b| b.borrow_mut().pop());
    Some(match got {
        Ok(f) => {
            remember(&f);
            match &f.answer {
                Answer::Exact { text, .. } => Ok((text.clone(), X.into())),
                Answer::Near(_) => Ok((format!("{NEAR}{},{X})", name_of_found(&f)), X.into())),
                _ => Err(unsettled(&f)),
            }
        }
        Err(Miss::Refused(why)) => Err(why),
        // 上の端が動くものなど
        Err(Miss::Other) => Err(format!("右辺の {name} は、自分自身で決まる関数なので、その式を使えません")),
    })
}

/// 行の右辺が、左辺で決める関数 `name` を使っているか
fn calls_itself(line: &str, name: &str) -> bool {
    line.split_once('=').is_some_and(|(_, r)| heads(r).iter().any(|h| h.0 == name) || r.contains(&format!("{}(", crate::views::written(name))) || r.contains(&format!("{}'", crate::views::written(name))))
}

/// 解の行にできない方程式の $u$ を、ほかの行で使えないわけ
fn unsettled(f: &Found) -> String {
    let u = &f.eq.unknown;
    match &f.answer {
        Answer::Nothing { .. } => format!("{u} を決める積分方程式に解が無いので、{u} の値はありません"),
        Answer::Many { .. } => format!("{u} を決める積分方程式の解が 1 つに決まらないので、{u} の値は決まりません"),
        Answer::Unsure { why } => format!("{u} の値は決められません（{why}）"),
        _ => format!("{u} の式には右辺の g が無いので（固有値の式）、{u} の値は 1 つに決まりません"),
    }
}

/// 決めた関数 $K(x,y)$・$g(x)$ を、その式に開く。未知の関数の呼び出しは名前 [`INNER`] に。使えない関数があれば、そのわけを `why` に
fn open(e: &Expr, unknown: &str, sheet: &Sheet, names: &[String], depth: usize, why: &RefCell<Option<String>>) -> Expr {
    let refuse = |t: String| {
        why.borrow_mut().get_or_insert(t);
        None
    };
    e.rewrite(&|e| {
        if matches!(e, Expr::Apply { name, primes, .. } if name == unknown && *primes > 0) {
            return refuse(format!("{unknown} の導関数の入った積分方程式は、まだ解けません"));
        }
        let Expr::Apply { name, primes: 0, args } = e else { return None };
        let args: Vec<Expr> = args.iter().map(|a| open(a, unknown, sheet, names, depth, why)).collect();
        if name == unknown {
            return Some(Expr::Apply { name: INNER.into(), primes: 0, args });
        }
        let (own, body) = sheet.functions().get(name)?;
        if depth >= 16 || sheet.returns(name) && solved_elsewhere(name, sheet).is_none() || own.len() != args.len() {
            return None;
        }
        let (own, body) = match solved_elsewhere(name, sheet) {
            Some(Ok((text, x))) => (vec![x], crate::parser::parse(&text).ok()?),
            Some(Err(t)) => return refuse(t),
            None => (own.clone(), open(&crate::parser::parse_with(body, names).ok()?, unknown, sheet, names, depth + 1, why)),
        };
        Some(body.substitute(&|v: &str| own.iter().position(|o| o == v).map(|k| args[k].clone())))
    })
}

fn renamed(e: &Expr, from: &str, to: &str) -> Expr {
    e.substitute(&|v: &str| (v == from).then(|| Expr::Var(to.into())))
}

/// 行の右辺が `@cases(式, 範囲)` 1 つなら、その式と範囲
fn guarded(right: &str) -> Option<(&str, &str)> {
    let inner = right.trim().strip_prefix("@cases")?;
    let end = matching(inner)?;
    let parts = split(inner.get(1..end)?, |c| c == ',');
    match parts.as_slice() {
        [e, d] if inner[end + 1..].trim().is_empty() && split(d, |c| c == ';').len() == 1 && split(e, |c| c == ';').len() == 1 => Some((e, d)),
        _ => None,
    }
}

/// 行の中の、文字だけを渡した呼び出し `u(x)` の (u, x) の候補
fn heads(line: &str) -> Vec<(String, String)> {
    use crate::parser::Tok;
    let Ok(toks) = crate::parser::tokenize(line) else { return Vec::new() };
    let mut out = Vec::new();
    for w in toks.windows(4) {
        if let [Tok::Var(u), Tok::LParen, Tok::Var(x), Tok::RParen] = [&w[0].tok, &w[1].tok, &w[2].tok, &w[3].tok] {
            if u != x && !out.contains(&(u.clone(), x.clone())) {
                out.push((u.clone(), x.clone()));
            }
        }
    }
    out
}

/// 行が、名前 `u` の関数を決める行か
fn defines(line: &str, u: &str) -> bool {
    line.split_once('=').and_then(|(h, _)| crate::parser::definition_head(&format!("{h}=0"))).is_some_and(|h| h.0 == u)
}

fn equation(line: &str, sheet: &Sheet) -> Result<Equation, Miss> {
    if !line.contains("@int(") || line.contains(['∀', '∃', '⇒', '⇔', '⦃']) || line.contains("@forall") || line.contains("@exists") {
        return Err(Miss::Other);
    }
    let sides = split(line, |c| c == '=');
    let [left, right] = sides.as_slice() else { return Err(Miss::Other) };
    if left.is_empty() || right.is_empty() || left.contains(['<', '>', '≤', '≥', '≠', '∈']) {
        return Err(Miss::Other);
    }
    let (right, domain) = match guarded(right) {
        Some((e, d)) => (e, Some(d.to_string())),
        None => (*right, None),
    };
    // 場合分けの条件（括弧の中）の < はよい
    if !crate::views::set_of_sets::outside(right, |c| "<>≤≥≠∈".contains(c)).is_empty() {
        return Err(Miss::Other);
    }
    // 未知の関数: 両辺に 2 つの文字で現れる、ほかの行で決めていない名前。左が u(x) だけなら、それ
    let all = heads(&format!("{left} = {right}"));
    let own = |u: &str| !sheet.params.contains_key(u) && !sheet.lines.iter().any(|l| l.trim() != line.trim() && defines(l, u));
    let alone = left.trim().strip_suffix(')').and_then(|h| h.split_once('(')).and_then(|(u, x)| Some((name_of(u)?, name_of(x)?)));
    let (unknown, var) = match alone {
        Some(h) if own(&h.0) => h,
        _ => {
            // 積分の変数でない文字を渡したほうが、外の u(x)
            let bound = |x: &str| line.contains(&format!("@int({},", crate::views::written(x)));
            all.iter().find(|(u, x)| own(u) && !bound(x) && all.iter().any(|(v, y)| v == u && y != x)).cloned().ok_or(Miss::Other)?
        }
    };
    if sheet.params.contains_key(&var) || unknown == var {
        return Err(Miss::Other);
    }
    let mut names: Vec<String> = sheet.functions().keys().cloned().collect();
    names.push(unknown.clone());
    names.sort();
    names.dedup();
    let why = RefCell::new(None);
    let read = |t: &str| crate::parser::parse_with(t, &names).map_err(|_| Miss::Other).map(|e| open(&e, &unknown, sheet, &names, 0, &why));
    let whole = Expr::Bin(BinOp::Sub, Box::new(read(right)?), Box::new(read(left)?));
    if let Some(t) = why.take().filter(|_| has_integral(&whole)) {
        return Err(Miss::Refused(t));
    }
    if !has_integral(&whole) || !has_unknown_integral(&whole, INNER) {
        return Err(Miss::Other);
    }
    // 外の u(x) だけを文字に（積分の中は、後で積分の変数ごとに）
    let outside = |e: &Expr| -> Expr {
        e.rewrite(&|e| match e {
            Expr::Binder { op, .. } if op == "int" => Some(e.clone()),
            Expr::Apply { name, args, .. } if name == INNER && args.as_slice() == [Expr::Var(var.clone())] => Some(Expr::Var(OUTER.into())),
            _ => None,
        })
    };
    let l = linear(&outside(&whole), OUTER, &unknown)?;
    let refuse = |t: String| Err(Miss::Refused(t));
    if calls(&l.rest) || calls(&l.slope) {
        return refuse(format!("積分の外の {unknown} は {unknown}({var}) の形だけを読みます（{unknown}(1−{var}) などの入った積分方程式は、まだ解けません）"));
    }
    let mut free = l.rest;
    let mut parts: Vec<(Expr, Expr)> = Vec::new();
    let mut ends: Option<(Expr, Expr)> = None;
    let mut dummy = String::from("y");
    for i in l.integrals {
        if i.from.uses_var(&var) || i.to.uses_var(&var) {
            // 端の動く積分は [`super::integral_equations`] の受け持ち
            return Err(Miss::Other);
        }
        if i.var == var {
            return refuse(format!("積分の変数 {var} が、外の {unknown}({var}) の文字と同じです。別の文字（y など）にしてください"));
        }
        if ends.as_ref().is_some_and(|(a, b)| *a != i.from || *b != i.to) {
            return refuse("範囲の違う 2 つの積分が入った積分方程式は、まだ解けません".into());
        }
        if ends.is_none() {
            dummy = i.var.clone();
        }
        ends = Some((i.from, i.to));
        let var_of = i.var.clone();
        let body = i.body.rewrite(&|e| matches!(e, Expr::Apply { name, args, .. } if name == INNER && args.as_slice() == [Expr::Var(var_of.clone())]).then(|| Expr::Var(INNER.into())));
        if calls(&body) {
            return refuse(format!("積分の中の {unknown} は {unknown}({var_of}) の形だけを読みます（{unknown}({var}−{var_of}) などの入った積分方程式は、まだ解けません）"));
        }
        let b = linear(&renamed(&body, &i.var, DUMMY), INNER, &unknown)?;
        if !b.integrals.is_empty() {
            return refuse("積分の中に、もう 1 つ積分の入った積分方程式は、まだ解けません".into());
        }
        if !is_zero(&b.rest) {
            let (a, e) = ends.clone().unwrap_or((zero(), one()));
            free = add(free, mul(i.by.clone(), Expr::Binder { op: "int".into(), var: DUMMY.into(), args: vec![a, e], body: Box::new(b.rest) }));
        }
        parts.push((i.by, b.slope));
    }
    let (from, to) = ends.ok_or(Miss::Other)?;
    // 変数でない x・y が残っていれば、値の決まっていない文字
    let stray = |e: &Expr| (var != X && e.uses_var(X)) || (var != Y && e.uses_var(Y));
    if stray(&free) || parts.iter().any(|p| stray(&p.0) || stray(&p.1)) {
        return Err(Miss::Other);
    }
    let turn = |e: &Expr| renamed(&renamed(e, &var, X), DUMMY, Y);
    // D·u(x) = g + ∫…（whole は右辺 − 左辺なので、符号を替える）
    let slope = turn(&neg(l.slope));
    let free = turn(&free);
    if is_zero(&slope) || is_zero(&settled(&slope)) {
        return refuse(format!("積分の外に {unknown}({var}) の無い式（第 1 種の積分方程式）は、わずかな違いで答えが大きく変わるので、解きません"));
    }
    if slope.uses_var(X) {
        return refuse(format!("{unknown}({var}) に {var} の式が掛かった積分方程式は、まだ解けません"));
    }
    // 積分に掛かる数。どれも同じで x によらなければ、核から分ける
    let constant = parts.first().map(|p| p.0.clone()).filter(|by| !by.uses_var(&var) && parts.iter().all(|p| p.0 == *by));
    let (by, kernel) = match constant {
        Some(by) => (by, parts.into_iter().fold(zero(), |s, p| add(s, p.1))),
        None => (one(), parts.into_iter().fold(zero(), |s, p| add(s, mul(p.0, p.1)))),
    };
    let eigen = is_zero(&free).then(|| div(slope.clone(), by.clone()));
    let unit = slope == one();
    let over = |e: Expr| if unit { e } else { div(e, slope.clone()) };
    Ok(Equation { factor: over(by), free: over(free), kernel: turn(&kernel), unknown, var, dummy, from, to, eigen, domain })
}

/// 数だけの式なら、その値
fn settled(e: &Expr) -> Expr {
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    if !vars.is_empty() {
        return e.clone();
    }
    value(e, &Params::new()).map_or(e.clone(), Expr::Num)
}

/// 数とスライダーだけの式の値
pub(crate) fn value(e: &Expr, params: &Params) -> Option<f64> {
    let e = crate::expand::isolated(|| crate::expand::expand(e, params)).ok()?;
    let p = Program::compile_with(&e, &[], params).ok()?;
    let mut out = [num_complex::Complex64::new(0.0, 0.0)];
    p.eval_batch(&[], &mut out);
    Some(crate::eval::as_real(out[0])).filter(|v| v.is_finite())
}

/// 式を、変数 `vars` の命令に
pub(crate) fn program(e: &Expr, vars: &[&str], params: &Params) -> Result<(Expr, Program), String> {
    let e = crate::expand::isolated(|| crate::expand::expand(e, params))?;
    let p = Program::compile_with(&e, vars, params)?;
    Ok((e, p))
}

// ---------------------------------------------------------------------------
// 解く
// ---------------------------------------------------------------------------

/// 値の決まっていない文字
fn unknown_letters(eq: &Equation, params: &Params) -> Vec<String> {
    let mut vars = Vec::new();
    for e in [&eq.kernel, &eq.free, &eq.factor, &eq.from, &eq.to] {
        e.collect_vars(&mut vars);
    }
    vars.retain(|v| v != X && v != Y && !params.contains_key(v));
    vars
}

fn solve(mut eq: Equation, params: &Params) -> Result<Rc<Found>, Miss> {
    // 固有値の式 ∫Ku = μu の μ が、値の決まっていない文字だけなら、固有値の全部を求める
    let mut open = unknown_letters(&eq, params);
    if let Some(mu) = &eq.eigen {
        let mut own = Vec::new();
        mu.collect_vars(&mut own);
        own.retain(|v| !params.contains_key(v));
        if own.len() == 1 {
            open.retain(|v| !own.contains(v));
            eq.factor = one();
        }
    }
    if let Some(v) = open.first() {
        return Err(Miss::Refused(format!("変数 '{v}' はここでは使えません（積分方程式を解くのに、値が決まっていません）")));
    }
    let mut sliders = Vec::new();
    for e in [&eq.kernel, &eq.free, &eq.factor, &eq.from, &eq.to].into_iter().chain(&eq.eigen) {
        e.collect_vars(&mut sliders);
    }
    sliders.retain(|v| params.contains_key(v));
    sliders.sort();
    sliders.dedup();
    let key = format!("{eq:?}|{:?}", sliders.iter().map(|p| (p, params.get(p))).collect::<Vec<_>>());
    if let Some(d) = DONE.with(|d| d.borrow().iter().find(|x| x.0 == key).map(|x| x.1.clone())) {
        return d.map_err(Miss::Refused);
    }
    let made = crate::expand::isolated(|| work(eq, params, sliders)).map(Rc::new);
    DONE.with(|d| {
        let mut d = d.borrow_mut();
        if d.len() >= KEPT {
            drop(d.remove(0));
        }
        d.push((key, made.clone()));
    });
    made.map_err(Miss::Refused)
}

fn work(mut eq: Equation, params: &Params, sliders: Vec<String>) -> Result<Found, String> {
    let bad = |what: &str| format!("積分方程式の{what}の値が決まりません");
    let lambda = value(&eq.factor, params).ok_or_else(|| bad("、積分に掛かる数"))?;
    let end = |e: &Expr| e.infinity_sign().map(|s| f64::from(s) * f64::INFINITY).or_else(|| value(e, params)).ok_or_else(|| bad("積分の端"));
    let mut ends = (end(&eq.from)?, end(&eq.to)?);
    let mut lambda = lambda;
    if ends.0 > ends.1 {
        // ∫_b^a = −∫_a^b
        ends = (ends.1, ends.0);
        std::mem::swap(&mut eq.from, &mut eq.to);
        eq.factor = neg(eq.factor);
        eq.eigen = eq.eigen.map(neg);
        lambda = -lambda;
    }
    if ends.0 == ends.1 {
        return Err("積分方程式の積分の端が同じなので、積分は 0 です".into());
    }
    let (k, kernel) = program(&eq.kernel, &[X, Y], params)?;
    let (g, free) = program(&eq.free, &[X], params)?;
    let kinks = numeric::kinks(&k, params);
    let free_kinks = numeric::kinks(&g, params);
    let mut f = Found { answer: Answer::Eigen, lambda, ends, kernel, free, kinks, free_kinks, parts: None, values: sliders.iter().map(|s| params.get(s).copied()).collect(), sliders, eq };
    f.parts = separable::parts(&f, params);
    f.answer = if f.eq.eigen.is_some() {
        Answer::Eigen
    } else {
        match f.parts.as_ref().and_then(|p| separable::answer(&f, p, params)) {
            Some(a) => a,
            None if ends.0.is_infinite() || ends.1.is_infinite() => return Err("端が ∞ の積分方程式は、核が a(x)b(y) の有限個の和に分かれて、積分が式で書けるときだけ解けます".into()),
            None => numeric::answer(&f)?,
        }
    };
    Ok(f)
}

// ---------------------------------------------------------------------------
// 行を直す
// ---------------------------------------------------------------------------

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if line.starts_with(MARK) || !sheet.lines.iter().any(|l| l.contains("@int(") && l.contains('=')) {
        return Ok(None);
    }
    match equation(line, sheet).and_then(|eq| solve(eq, sheet.params)) {
        Ok(f) => Ok(Some(written(&f, sheet, notes))),
        Err(Miss::Refused(why)) => Err(why),
        Err(Miss::Other) => borrowed(line, sheet),
    }
}

/// 解の決まらない積分方程式の $u$ を使う行には、わけを出す
fn borrowed(line: &str, sheet: &Sheet) -> Read {
    let used: Vec<String> = match crate::parser::tokenize(line) {
        Ok(t) => t.windows(2).filter_map(|w| if let (crate::parser::Tok::Var(v), crate::parser::Tok::LParen) = (&w[0].tok, &w[1].tok) { Some(v.clone()) } else { None }).collect(),
        Err(_) => return Ok(None),
    };
    for l in sheet.lines.iter().filter(|l| l.trim() != line.trim() && l.contains("@int(") && l.contains('=')) {
        let hit: Vec<String> = heads(l).into_iter().map(|h| h.0).filter(|u| used.contains(u)).collect();
        if hit.is_empty() {
            continue;
        }
        match equation(l, sheet).map(|eq| (eq.unknown.clone(), solve(eq, sheet.params))) {
            Ok((u, got)) if used.contains(&u) => match got {
                Ok(f) if !matches!(f.answer, Answer::Exact { .. } | Answer::Near(_)) => return Err(unsettled(&f)),
                Err(Miss::Refused(why)) => return Err(why),
                _ => {}
            },
            Err(Miss::Refused(why)) if hit.iter().any(|u| defines(l, u)) => return Err(why),
            _ => {}
        }
    }
    Ok(None)
}

fn written(f: &Rc<Found>, sheet: &Sheet, notes: &mut Vec<String>) -> String {
    let (u, x) = (crate::views::written(&f.eq.unknown), crate::views::written(&f.eq.var));
    let (body, own) = match &f.answer {
        Answer::Exact { text, terms, .. } => (Some(text.clone()), format!("核は {terms} 個の a(x)b(y) の和なので、積分 {terms} 個を未知数にした {terms} 元の連立 1 次方程式で厳密に解きました")),
        Answer::Near(n) => (Some(format!("{NEAR}{},{X})", name_of_found(f))), n.note(&f.eq.unknown, f.parts.as_ref().map(|p| p.pairs.len()))),
        _ => (None, String::new()),
    };
    let text = match body {
        Some(body) => {
            let body = if f.eq.var == X { body } else { renamed_text(&body, X, &x) };
            let body = match &f.eq.domain {
                Some(d) => guard(&body, d),
                None => body,
            };
            notes.push(own);
            notes.push(numeric::iteration_note(f));
            format!("{u}({x})={body}")
        }
        None => format!("{MARK}{})", name_of_found(f)),
    };
    keep(&text, f);
    remember(f);
    let mut names = f.sliders.clone();
    names.extend(sheet.functions().keys().filter(|n| **n != f.eq.unknown).cloned());
    super::depends(&text, names);
    text
}

/// 範囲つきの式
fn guard(body: &str, domain: &str) -> String {
    format!("@cases({body},{domain})")
}

/// 解いた方程式の番号（同じ式・同じスライダーの値なら、いつも同じ。f64 で正確に書ける大きさ）
fn name_of_found(f: &Found) -> u64 {
    number(&format!("{:?}{:?}{:?}{:?}", f.eq, f.lambda, f.ends, f.values)) >> 20
}

/// 近似の解の値 `@nearsol(番号, x)`。厳密値の道はこの命令を読まないので、近似の数を正確な数と取り違えない
pub(crate) fn near(x: &mut crate::expand::Expander, args: &[Expr]) -> Result<crate::expand::Val, String> {
    let [Expr::Num(id), at] = args else { return Err("内部エラー: 近似の解の形".into()) };
    let f = SOLVED.with(|s| s.borrow().iter().find(|x| x.0 as f64 == *id).map(|x| x.1.clone())).ok_or("近似の解が見つかりません（積分方程式の行を書き直してください）")?;
    let Answer::Near(n) = &f.answer else { return Err("内部エラー: 近似の解でない".into()) };
    crate::expand::mark_numeric();
    if n.error() > 1e-10 {
        crate::expand::add_note(&format!("{}に届いていません（積分方程式の近似の解。誤差のめやす {}）", crate::claim::ROUGH, numeric::small(n.error())));
    }
    let body = crate::parser::parse(&n.text).map_err(|e| e.to_string())?;
    let at = x.scalar(at)?;
    let body = body.substitute(&|v: &str| (v == X).then(|| at.clone()));
    Ok(crate::expand::Val::S(x.scalar(&body)?))
}

/// 文の中の文字 `from` を `to` に
fn renamed_text(text: &str, from: &str, to: &str) -> String {
    let all: Vec<char> = text.chars().collect();
    let Ok(toks) = crate::parser::tokenize(text) else { return text.into() };
    let (mut out, mut at) = (String::new(), 0);
    for t in &toks {
        if matches!(&t.tok, crate::parser::Tok::Var(v) if v == from) {
            out.extend(&all[at..t.pos]);
            out.push_str(&format!("({to})"));
            at = t.pos + from.chars().count();
        }
    }
    out.extend(&all[at..]);
    out
}

/// 文の番号（同じ文なら、いつも同じ数）
fn number(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}
