//! 関数の空間に入るかの行: $f\in C(\mathbb R)$・$f\in C^1([0,1])$・$f\in C^\infty(\mathbb R)$・$f\in L^2(\mathbb R)$・$f\notin C^2(\mathbb R)$。
//!
//! | 書き方 | 確かめること |
//! |---|---|
//! | $f\in C^k(D)$ | どの点でも値があり、$f,f',\dots,f^{(k)}$ が続いている（閉じた端では片側から） |
//! | $f\in L^p(D)$ | 定義の積分 $\int_D\lvert f\rvert^p<\infty$ の行に直す |
//!
//! $C^k$ は、式の形から「なめらかでなくなりうる点」（絶対値・分母・根号・対数の中が 0、段差の中が整数、場合分けの境）を
//! 方程式の道で**全部**求める。その間の区間では、式の値の有無は 1 点で決まり、導関数は何回でもある。点の上では左右の極限を比べる
//! （$f$ が続いていて $f'$ に極限があれば、そこで微分でき、$f'$ も続く）。点を全部は求められない式は、決められないと言う。
//!
//! `C`・`L` を自分で決めていれば、その名前のまま。テストは `core/tests/view_function_spaces.rs`
//!
//! 内積の行 $\langle f,g\rangle=\int\dots$・作用素の行 $(Tf)(x)=\dots$ のある一覧の、関数を元とする計算は [`open`] が開く（テストは `core/tests/function_spaces.rs`）:
//!
//! - `sheet`: 引数を書かない関数・番号の付いた関数・射影・作用素の入った式を、定義の行から $x$ の式 1 つに。内積・直交化・射影
//! - `rows`: 定義・値・等式・$f\perp g$・$f\in V$・最小の距離・$\lVert f\rVert_p$ の行
//! - `bounds`: 作用素のノルム
//! - `image`: 写した測度 $f_*\mu$ の密度と点の重み（式のまま）・$f_*\mu(A)=\mu(f^{-1}(A))$ の行

mod bounds;
mod compact;
pub(super) mod image;
mod rows;
mod sheet;

use std::cell::{Cell, RefCell};

use super::{Row, Shaped};
use crate::textbook::Sheet;
use crate::critical::num_text;
use crate::exact::term::{mul, Term};
use crate::exact::{ball, solve};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use crate::scene::Scene;
use crate::series::Near;

/// 調べる点の数の上限（周期で続く点は、0 に近いものから）
const POINTS: usize = 60;
/// $C^\infty$ で、点の上を調べる階
const ORDERS: usize = 6;

/// 階の数か、何回でも
#[derive(Clone, Copy, PartialEq)]
enum Order {
    Times(usize),
    Endless,
}

enum Space {
    Smooth(Order),
    /// 指数の文（`None` は ∞）
    Power(Option<String>),
}

/// 範囲の端: 値と、端を含むか
#[derive(Clone, Copy)]
struct End {
    at: f64,
    closed: bool,
}

struct Asked<'t> {
    names: Vec<String>,
    denied: bool,
    space: Space,
    lo: &'t str,
    hi: &'t str,
    closed: [bool; 2],
}

/// 丸括弧などの外で `c` のある所
fn outside(text: &str, c: char) -> Option<usize> {
    let mut depth = 0;
    text.char_indices().find_map(|(k, d)| {
        match d {
            '(' | '[' | '{' | '⟦' | '⦃' => depth += 1,
            ')' | ']' | '}' | '⟧' | '⦄' => depth -= 1,
            _ => {}
        }
        (d == c && depth == 0).then_some(k)
    })
}

/// 行を読む。形が違えば None
fn asked<'t>(text: &'t str, params: &crate::eval::Params, own: &dyn Fn(&str) -> bool) -> Option<Asked<'t>> {
    let denied = text.contains('∉');
    let (left, right) = text.split_once(['∈', '∉'])?;
    let names: Vec<String> = left.split(',').map(super::set_of_sets::name_of).collect::<Option<_>>()?;
    let (kind, rest) = [("{cal_C}", 'C'), ("C", 'C'), ("L", 'L')].iter().find_map(|(w, k)| right.strip_prefix(w).filter(|_| !own(k.to_string().as_str())).map(|r| (*k, r)))?;
    // 上の添字
    let (power, rest) = match rest.strip_prefix('^') {
        Some(r) => {
            let end = super::set_of_sets::matching(r).filter(|_| r.starts_with('('))?;
            (Some(&r[1..end]), &r[end + 1..])
        }
        None => (None, rest),
    };
    let space = match (kind, power) {
        ('C', None) => Space::Smooth(Order::Times(0)),
        ('C', Some("∞")) => Space::Smooth(Order::Endless),
        ('C', Some(k)) => {
            let k = k.parse::<f64>().ok().or_else(|| params.get(k).map(|v| v.re)).filter(|k| (0.0..=12.0).contains(k) && k.fract() == 0.0)?;
            Space::Smooth(Order::Times(k as usize))
        }
        ('L', Some("∞")) => Space::Power(None),
        ('L', Some(p)) => Space::Power(Some(p.to_string())),
        _ => return None,
    };
    // 範囲: (ℝ)・([a,b])・[a,b]・(a,b)
    let inside = |t: &'t str| t.strip_prefix(['(', '[']).and_then(|t| t.strip_suffix([')', ']']));
    let inner = inside(rest)?;
    if inner == "ℝ" {
        return Some(Asked { names, denied, space, lo: "-∞", hi: "∞", closed: [false; 2] });
    }
    let whole = if outside(inner, ',').is_some() { rest } else { inner };
    let ends = inside(whole)?;
    let cut = outside(ends, ',')?;
    (outside(&ends[cut + 1..], ',').is_none()).then(|| Asked { names, denied, space, lo: &ends[..cut], hi: &ends[cut + 1..], closed: [whole.starts_with('['), whole.ends_with(']')] })
}

/// なめらかでなくなりうる所: 式が 0 になる所。知らない関数があれば Err（その名前）
fn margins(e: &Expr, x: &str, out: &mut Vec<Expr>) -> Result<(), String> {
    if !e.uses_var(x) {
        return Ok(());
    }
    let less = |a: &Expr, b: &Expr| Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()));
    match e {
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => Ok(()),
        Expr::Neg(a) => margins(a, x, out),
        Expr::Bin(op, a, b) => {
            margins(a, x, out)?;
            margins(b, x, out)?;
            match op {
                BinOp::Div if b.uses_var(x) => out.push((**b).clone()),
                BinOp::Pow if a.uses_var(x) && !matches!(**b, Expr::Num(k) if k >= 0.0 && k.fract() == 0.0) => out.push((**a).clone()),
                _ => {}
            }
            Ok(())
        }
        Expr::Call(f, a) => {
            a.iter().try_for_each(|u| margins(u, x, out))?;
            match f {
                Func::Sin | Func::Cos | Func::Exp | Func::Sinh | Func::Cosh | Func::Tanh | Func::Atan => {}
                Func::Abs | Func::Sign | Func::Sqrt | Func::Ln => out.push(a[0].clone()),
                Func::Tan => out.push(Expr::Call(Func::Cos, a.clone())),
                Func::Asin | Func::Acos => out.extend([less(&a[0], &Expr::Num(1.0)), less(&a[0], &Expr::Num(-1.0))]),
                Func::Max | Func::Min => (1..a.len()).for_each(|i| out.extend(a[..i].iter().map(|b| less(&a[i], b)))),
                // 段差: 中が整数（四捨五入は半整数）
                Func::Floor | Func::Ceil => out.push(turning(a[0].clone())),
                Func::Piece => {
                    let mut at = 0;
                    while let (Some(Expr::Num(k)), true) = (a.get(at), at + 2 < a.len()) {
                        let next = at + 2 + *k as usize;
                        out.extend(a.get(at + 2..next).into_iter().flatten().filter(|m| m.uses_var(x)).cloned());
                        at = next + 1;
                    }
                }
                f => return Err(format!("{f:?}")),
            }
            Ok(())
        }
        _ => Err("この書き方".into()),
    }
}

/// $\sin\pi u$（$u$ が整数の所で 0）
fn turning(u: Expr) -> Expr {
    Expr::Call(Func::Sin, vec![Expr::Bin(BinOp::Mul, Box::new(Expr::Const(Constant::Pi)), Box::new(u))])
}

/// 点 1 つ: 小数の値と、その小数がちょうどの値か
struct Spot {
    at: f64,
    exact: bool,
    term: Term,
}

struct Search {
    spots: Vec<Spot>,
    /// 範囲の中の点を全部求めたか
    all: bool,
}

/// 範囲の中の、式 `u` が 0 になる点を足す。求め方が分からなければ None
fn zeros(u: &Term, x: &str, (lo, hi): (End, End), found: &mut Search) -> Option<()> {
    let budget = crate::exact::Budget::new(300_000);
    let s = solve::solve_zero(u, x, &budget, 0).ok()?;
    let real = |t: &Term| ball::value(t, 64).ok().map(|b| b.to_f64()).filter(|v| v.1 == 0.0 && v.0.is_finite()).map(|v| v.0);
    if s.all || !s.spans.is_empty() {
        return None;
    }
    let mut put = |t: Term| -> Option<bool> {
        let at = real(&t)?;
        let near = 1e-9 * at.abs().max(1.0);
        let inside = at > lo.at - near && at < hi.at + near && !(at - lo.at < near && !lo.closed) && !(hi.at - at < near && !hi.closed);
        if inside && !found.spots.iter().any(|p| (p.at - at).abs() <= near) {
            let exact = matches!(&t, Term::Num(r) if crate::exact::num::rat_of_literal(at).as_ref() == Some(r));
            found.spots.push(Spot { at, exact, term: t });
        }
        Some(inside)
    };
    for p in s.points {
        put(p)?;
    }
    for (base, period, range) in s.families {
        let (b, p) = (real(&base)?, real(&period).filter(|p| *p > 0.0)?);
        // 範囲の中の番号。限りがなければ、0 に近いものから
        let (from, to) = (((lo.at.max(-1e9) - b) / p).floor() as i64, ((hi.at.min(1e9) - b) / p).ceil() as i64);
        let (from, to) = (from.max(range.lo.unwrap_or(i64::MIN)), to.min(range.hi.unwrap_or(i64::MAX)));
        let middle = 0i64.clamp(from.min(to), to.max(from));
        let few = POINTS as i64 / 4;
        for n in (from.max(middle - few)..=to.min(middle + few)).filter(|n| !range.except.contains(n)) {
            put(crate::exact::term::add(vec![base.clone(), mul(vec![Term::int(n), period.clone()])]))?;
        }
        found_all(&mut found.all, from >= middle - few && to <= middle + few);
    }
    Some(())
}

fn found_all(all: &mut bool, now: bool) {
    *all &= now;
}

enum Verdict {
    True(String),
    False(String),
    Unknown(String),
}

fn order_name(j: usize) -> String {
    match j {
        0 => "値".into(),
        1 => "導関数".into(),
        j => format!("{j} 階の導関数"),
    }
}

/// $f\in C^k$ か
fn smooth(f: &Expr, order: Order, (lo, hi): (End, End), row: &Row) -> Result<Verdict, String> {
    let x = "x";
    let mut on = Vec::new();
    if let Err(name) = margins(f, x, &mut on) {
        return Ok(Verdict::Unknown(format!("{name} を含む式の、なめらかでない点の求め方が分かりません")));
    }
    let defs = crate::expand::current_defs();
    let term = |e: &Expr| crate::exact::convert::Converter::new(&defs, row.params).term_with(vec![(x.to_string(), Term::Sym(x.to_string()))], e).ok();
    let mut found = Search { spots: Vec::new(), all: true };
    for u in &on {
        let known = term(u).and_then(|t| zeros(&t, x, (lo, hi), &mut found));
        if known.is_none() && !apart(u, x, row) {
            found.all = false;
        }
    }
    let Search { mut spots, all } = found;
    spots.sort_by(|a, b| a.at.total_cmp(&b.at));
    let complex = format!("{f:?}").contains("Const(I)");
    let program = crate::eval::Program::compile_with(f, &[x], row.params).map_err(|e| e.to_string())?;
    let value = |at: f64| {
        let mut out = [num_complex::Complex64::default()];
        program.eval_batch(&[&[at]], &mut out);
        Some(out[0]).filter(|v| v.re.is_finite() && v.im.is_finite() && (complex || v.im == 0.0))
    };
    // 点と点の間では、値の有無は変わらない
    let mut edges = vec![if lo.at.is_finite() { lo.at } else { spots.first().map_or(-1.0, |p| p.at.min(0.0) - 2.0) }];
    edges.extend(spots.iter().map(|p| p.at));
    edges.push(if hi.at.is_finite() { hi.at } else { spots.last().map_or(1.0, |p| p.at.max(0.0) + 2.0) });
    for w in edges.windows(2).filter(|w| w[1] - w[0] > 1e-9) {
        let mid = w[0] + (w[1] - w[0]) / 2.0;
        if value(mid).is_none() {
            return Ok(Verdict::False(format!("x = {} で値がありません", num_text(mid))));
        }
    }
    let top = if let Order::Times(k) = order { k } else { ORDERS };
    let whole = term(f);
    for p in &spots {
        let at = num_text(p.at);
        // 端では片側から: x = 端 ± s² と置いて s = 0 を見る
        let near = |a: End| (p.at - a.at).abs() <= 1e-9 * p.at.abs().max(1.0);
        let side = if near(lo) { 1.0 } else if near(hi) { -1.0 } else { 0.0 };
        // 点の値。小数がちょうどの値でなければ、正確な式で値の有無を見る
        let here = if p.exact {
            value(p.at)
        } else {
            match &whole {
                Some(t) => crate::exact::diff::subst_checked(t, x, &p.term).ok().and_then(|v| ball::value(&v, 64).ok()).and(value(p.at)),
                None => return Ok(Verdict::Unknown(format!("x = {at} での値を正確に求められません"))),
            }
        };
        let Some(here) = here else { return Ok(Verdict::False(format!("x = {at} で値がありません"))) };
        for j in 0..=top {
            let d = if j == 0 { f.clone() } else { crate::diff::diff_n_marked(f, x, j)? };
            let (d, center) = if side == 0.0 {
                (d, p.at)
            } else {
                let moved = Expr::Bin(BinOp::Add, Box::new(Expr::Num(p.at)), Box::new(Expr::Bin(BinOp::Mul, Box::new(Expr::Num(side)), Box::new(Expr::Bin(BinOp::Pow, Box::new(Expr::Var(x.into())), Box::new(Expr::Num(2.0)))))));
                (d.substitute(&|v| (v == x).then(|| moved.clone())), 0.0)
            };
            let what = order_name(j);
            let Some((_, near)) = crate::expand::point_near(&d, x, center, row.params) else { return Ok(Verdict::Unknown(format!("x = {at} での{what}の極限が分かりません"))) };
            let num = |v: num_complex::Complex64| num_text(v.re);
            match near {
                Near::Limit(l, err) if j == 0 && (l - here).norm() > 10.0 * err + 1e-8 * l.norm().max(1.0) => {
                    return Ok(Verdict::False(format!("x = {at} での値 {} と極限 {} が違います", num(here), num(l))));
                }
                Near::Limit(..) => {}
                Near::Jump(l, r) => return Ok(Verdict::False(format!("x = {at} で、{what}の左の極限 {} と右の極限 {} が違います", num(l), num(r)))),
                Near::Diverges => return Ok(Verdict::False(format!("x = {at} の近くで、{what}が限りなく大きくなります"))),
                Near::Unknown => return Ok(Verdict::Unknown(format!("x = {at} での{what}の極限が分かりません"))),
            }
        }
    }
    let list = || spots.iter().take(4).map(|p| num_text(p.at)).collect::<Vec<_>>().join(", ") + if spots.len() > 4 { ", …" } else { "" };
    Ok(match (all, spots.is_empty()) {
        (false, _) => Verdict::Unknown("なめらかでなくなりうる点を、全部は調べられません".into()),
        (true, true) => Verdict::True("折れ目や値の無い点は、範囲の中にありません".into()),
        (true, false) if order == Order::Endless => Verdict::Unknown(format!("x = {} で {ORDERS} 階までの導関数は続いています。すべての階は調べられません", list())),
        (true, false) => Verdict::True(format!("折れ目になりうる x = {} でも、{}", list(), if top == 0 { "値が続いています".into() } else { format!("{}まで続いています", order_name(top)) })),
    })
}

/// 式がどの $x$ でも 0 にならないと分かるか
fn apart(u: &Expr, x: &str, row: &Row) -> bool {
    use crate::parser::{Chain, Formula, Rel};
    [Rel::Gt, Rel::Lt].into_iter().any(|r| {
        let body = Formula::Chain(Chain { exprs: vec![u.clone(), Expr::Num(0.0)], rels: vec![r], pos: vec![0; 2] });
        crate::judge::truth(&Formula::Quant { exists: false, var: x.into(), range: None, body: Box::new(body) }, row.params) == Some(true)
    })
}

/// $f\in L^p(D)$ を、定義の積分・上限の主張 $\int_D\lvert f\rvert^p<\infty$ に書き直した文（`textbook::open` の段）
pub(crate) fn integrable(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> crate::textbook::Read {
    if !line.contains(['∈', '∉']) || !line.contains("L^(") {
        return Ok(None);
    }
    let text: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    let own = |n: &str| sheet.params.contains_key(n) || sheet.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, _)| super::set_of_sets::name_of(h).as_deref() == Some(n)));
    let Some(asked) = asked(&text, sheet.params, &own) else { return Ok(None) };
    let Space::Power(p) = &asked.space else { return Ok(None) };
    let [name] = asked.names.as_slice() else { return Err("L^p の行は、関数 1 つずつ書いてください".into()) };
    if sheet.functions().get(name).is_none_or(|f| f.0.len() != 1) {
        return Ok(None);
    }
    let name = super::written(name);
    let (lo, hi) = (asked.lo, asked.hi);
    notes.push(match p {
        Some(p) => format!("L^p の定義（p = {p}）: |f|^p の積分が有限か"),
        None => "L^∞ の定義: |f| の上限が有限か".into(),
    });
    let goal = if asked.denied { "=∞" } else { "<∞" };
    Ok(Some(match p {
        Some(p) => format!("@int(x,{lo},{hi})(abs({name}(x))^({p})){goal}"),
        None => {
            let (open, shut) = (if asked.closed[0] { '[' } else { '(' }, if asked.closed[1] { ']' } else { ')' });
            format!("@sup(x∈{open}{lo},{hi}{shut}) abs({name}(x)){goal}")
        }
    }))
}

/// 文で答える行
#[derive(Debug, Clone, Default)]
struct Said {
    kind: String,
    notes: Vec<String>,
    /// この行が決める名前
    defines: Option<String>,
    /// 式の一覧が決まってから調べる等式（両辺と、集合の文字）
    check: Option<[String; 3]>,
}

/// 行が使った名前（スライダーと定義）
type Used = Vec<String>;

thread_local! {
    static SAID: RefCell<Vec<(String, Said, Used)>> = const { RefCell::new(Vec::new()) };
    /// 計算した式の文に書き直した行の、注と使った名前
    static TOLD: RefCell<Vec<(Vec<String>, Used)>> = const { RefCell::new(Vec::new()) };
    /// 今のスライダーの値で計算した式を、行に入れたか
    static PUT: Cell<bool> = const { Cell::new(false) };
}

/// 行の式に、スライダーで変わる数を入れたか
pub(crate) fn numbers_put() -> bool {
    PUT.with(Cell::get)
}

/// 関数の式の文
fn shown(t: &Term) -> String {
    // 小数にした数は、分数でなく小数で
    let text = super::operators::function_text(t).replace(")1/", ")·1/");
    let cs: Vec<char> = text.chars().collect();
    let (mut out, mut k) = (String::new(), 0);
    while k < cs.len() {
        let run = |from: usize| cs[from..].iter().take_while(|c| c.is_ascii_digit()).count();
        let n = run(k);
        let m = if n > 0 && cs.get(k + n) == Some(&'/') { run(k + n + 1) } else { 0 };
        if n > 0 && m >= 9 {
            let number = |a: usize, b: usize| cs[a..b].iter().collect::<String>().parse::<f64>().unwrap_or(f64::NAN);
            out.push_str(&crate::equation::format_number(number(k, k + n) / number(k + n + 1, k + n + 1 + m)));
            k += n + 1 + m;
        } else {
            out.extend(&cs[k..k + n.max(1)]);
            k += n.max(1);
        }
    }
    out
}

/// 場合分け・絶対値・段差の無い式か（値が一定の区間があれば、どこでも一定）
fn analytic(t: &Term) -> bool {
    match t {
        Term::Num(_) | Term::Atom(_) | Term::Sym(_) => true,
        Term::Add(v) | Term::Mul(v) => v.iter().all(analytic),
        Term::Pow(a, b) => analytic(a) && analytic(b),
        Term::Fn(Func::Sin | Func::Cos | Func::Tan | Func::Exp | Func::Ln | Func::Sqrt | Func::Sinh | Func::Cosh | Func::Tanh | Func::Atan, v) => v.iter().all(analytic),
        _ => false,
    }
}

/// 数列・関数の作用素に決めている名前か（行列と、行列で決めた写像 f(v)=Av は、今までの道）
fn operator(lines: &[String], name: &str) -> bool {
    let own = super::written(name);
    lines.iter().any(|l| {
        let l = l.trim_start();
        l.strip_prefix(&own).is_some_and(|r| r.trim_start().starts_with("@falling(") || r.trim_start().starts_with('(') && r.contains('=') && (r.contains('…') || r.split('=').next().is_some_and(|h| h.contains(")(")))) || l.strip_prefix('(').and_then(|l| l.strip_prefix(&own)).is_some_and(|r| r.contains(")("))
    })
}

/// 式の一覧の行 `src`（改行区切り）と、これから読む行 `rows` の、関数を元とする行を開く。返すのは書き直した `src`（変わらなければ None）
pub(crate) fn open(src: &str, rows: &mut [String], params: &crate::eval::Params) -> Result<Option<String>, String> {
    SAID.with(|s| s.borrow_mut().clear());
    TOLD.with(|s| s.borrow_mut().clear());
    PUT.with(|p| p.set(false));
    let worth = |l: &str| l.contains("→L^(2)") || l.contains("@min(") && l.contains("@int(") || l.contains("@dot(") || l.contains("norm(") || l.contains("_(*)") || l.contains("_(∗)");
    if !src.lines().any(worth) && !rows.iter().any(|r| worth(r)) {
        return Ok(None);
    }
    let mut lines: Vec<String> = src.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
    for r in rows.iter() {
        if !lines.iter().any(|l| l == r.trim()) {
            lines.push(r.trim().to_string());
        }
    }
    for r in rows.iter_mut() {
        if let Some(t) = rows::suprema(r, &|n| operator(&lines, n)) {
            *r = t;
        }
        if let Some(s) = image::identity(r.trim(), &lines, params) {
            *r = keep(r, s, Vec::new());
        }
    }
    let Some(world) = sheet::World::read(&lines, params) else { return Ok(None) };
    for r in rows.iter_mut() {
        let line = r.trim().to_string();
        let Some((out, used)) = world.fresh().answer(&line)? else { continue };
        match out {
            rows::Out::Said(s) => *r = keep(&line, s, used),
            rows::Out::Text(t, notes) => {
                PUT.with(|p| p.set(p.get() || used.iter().any(|u| params.contains_key(u))));
                TOLD.with(|x| x.borrow_mut().push((notes, used)));
                *r = t;
            }
        }
    }
    // ほかの行が使う定義 e_2=f_2−… を、x の式に
    let mut changed = false;
    let all: Vec<String> = src
        .lines()
        .map(|l| match world.fresh().defined(l.trim()) {
            Some(t) => {
                changed = true;
                t
            }
            None => l.to_string(),
        })
        .collect();
    Ok(changed.then(|| all.join("\n")))
}

/// 答えの文を覚えて、行の代わりの印を返す
fn keep(line: &str, s: Said, used: Used) -> String {
    let n = line.bytes().chain(s.kind.bytes()).fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
    let key = format!("@functionspace({})", n % 1_000_000_007);
    SAID.with(|x| x.borrow_mut().push((key.clone(), s, used)));
    key
}

fn used_names(names: &[String], params: &crate::eval::Params) {
    for n in names {
        if params.contains_key(n) {
            crate::expand::note_params(std::slice::from_ref(n));
        } else {
            crate::expand::note_used(n);
        }
    }
}

/// 行を読んだ後に、書き直した所で使った名前と注を付ける
pub(crate) fn explain(params: &crate::eval::Params) {
    TOLD.with(|t| {
        for (notes, used) in t.borrow().iter() {
            notes.iter().for_each(|n| crate::expand::add_note(n));
            used_names(used, params);
        }
    });
}

fn said_row(source: &str) -> Option<(Said, Used)> {
    SAID.with(|s| s.borrow().iter().find(|x| x.0 == source.trim()).map(|x| (x.1.clone(), x.2.clone())))
}

/// 右下の式（答えは行の下に書く）
pub(crate) fn report(source: &str) -> Option<crate::exact::Report> {
    said_row(source).map(|_| crate::exact::Report::new(crate::exact::Outcome::NotFound("答えは式の下に書きました".into())))
}

pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    if let Some((mut s, used)) = said_row(row.source) {
        if let Some(c) = &s.check {
            s.kind = image::checked(c, row.params);
        }
        used_names(&used, row.params);
        if let Some(n) = &s.defines {
            crate::expand::mark_def_line(n, Some(s.kind.clone()));
        }
        crate::expand::set_kind(s.kind.clone());
        let mut out = Scene::new(s.kind.clone());
        s.notes.iter().for_each(|n| out.note(n.clone()));
        return Ok(Shaped::Scene(out));
    }
    if !row.source.contains(['∈', '∉']) || !row.source.contains('C') {
        return Ok(Shaped::No);
    }
    let text: String = row.source.chars().filter(|c| !c.is_whitespace()).collect();
    let own = |n: &str| crate::expand::is_defined(n) || row.params.contains_key(n);
    let Some(asked) = asked(&text, row.params, &own) else { return Ok(Shaped::No) };
    let Space::Smooth(order) = asked.space else { return Ok(Shaped::No) };
    for n in &asked.names {
        match crate::expand::function_sides(n) {
            Some((1, 1)) => {}
            Some(_) => return Err(format!("{n} は、1 つの数から 1 つの数への関数ではありません（C^k(D) は 1 変数の関数で調べます）")),
            // 決めた集合・数の名前は、今までの道
            None if crate::expand::is_defined(n) || row.params.contains_key(n) => return Ok(Shaped::No),
            None => return Err(format!("{n} がどんな関数かの行を足してください（例: {n}(x) = |x|）")),
        }
    }
    let end = |t: &str, k: usize| -> Result<End, String> {
        let at = match t {
            "∞" | "+∞" => f64::INFINITY,
            "-∞" => f64::NEG_INFINITY,
            t => match row.exprs(t)?.as_slice() {
                [e] => crate::eval::Program::compile_with(e, &[], row.params)
                    .ok()
                    .map(|p| {
                        let mut out = [num_complex::Complex64::default()];
                        p.eval_batch(&[], &mut out);
                        out[0].re
                    })
                    .filter(|v| v.is_finite())
                    .ok_or("範囲の端が数になりません")?,
                _ => return Err("範囲の端は数にしてください".into()),
            },
        };
        Ok(End { at, closed: asked.closed[k] && at.is_finite() })
    };
    let ends = (end(asked.lo, 0)?, end(asked.hi, 1)?);
    if ends.0.at >= ends.1.at {
        return Err("範囲は、左の端を右の端より小さくしてください".into());
    }
    let mut last = String::new();
    let mut open = None;
    for n in &asked.names {
        let sides = row.exprs(&format!("{}(x)", super::written(n)))?;
        let [f] = sides.as_slice() else { return Err(format!("{n} の値が 1 つの数ではありません")) };
        let own = |why: String| if asked.names.len() > 1 { format!("{}: {why}", crate::expand::screen_name(n)) } else { why };
        match smooth(f, order, ends, row)? {
            Verdict::True(why) => last = own(why),
            Verdict::False(why) => return Ok(said(asked.denied, &own(why))),
            Verdict::Unknown(why) => open = Some(own(why)),
        }
    }
    Ok(match open {
        Some(why) => Shaped::Scene(Scene::new(format!("真か偽か、この方法では決められません（{why}）"))),
        None => said(!asked.denied, &last),
    })
}

fn said(truth: bool, why: &str) -> Shaped {
    Shaped::Scene(Scene::new(format!("{}。{why}", if truth { "成り立つ（真）" } else { "成り立たない（偽）" })))
}
