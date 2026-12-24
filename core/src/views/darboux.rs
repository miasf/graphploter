//! 上積分・下積分・振れ幅・全変動・スティルチェス積分と、「リーマン積分できるか」の判定（文書 28 の 2.7a・RL4b）。
//!
//! 命令の引数（解析器 `parser/notation.rs` が作る）:
//!
//! | 届く文 | 命令 | 引数 |
//! |---|---|---|
//! | `@upint(x,a,b)(f)`・`@lowint(x,a,b)(f,g(x))` | `upint`・`lowint` | x, a, b, f か組 (f, g) |
//! | `@infpart U(f,{Delta})`・`@suppart @choiceinf({zeta}) R(f,{Delta},{zeta})` | `infpart`・`suppart` | 和の式 |
//! | `@stieltjes(x,a,b)(f,g(x))`・`@int(g,a,b)(f)`（g は関数の定義） | `stieltjes` | x, a, b, 組 (f, g) |
//! | `V_(a)^(b)(f)`・`@variation(f,a,b)` | `variation` | f, a, b |
//! | `P_(a)^(b)(f)`・`N_(a)^(b)(f)` | `posvar`・`negvar` | f, a, b |
//! | `{omega}_(f)([a,b])`・`{omega}_(f)(x)` | `oscillation` | f, 集合（`Expr::Cond`）か点の式 |
//!
//! 考え方: 関数を、連続で折れ目の無い区間に分ける（[`shape`]）。$\mathbf1_{\mathbb Q}(x)$ を使う関数は「x が有理数のときの式」と
//! 「無理数のときの式」に分ける（どちらもどの区間にも詰まっているので、上限は大きいほう、下限は小さいほう）。
//! 不連続点が有限個で有界なら、上積分・下積分はそれぞれ「大きいほう」「小さいほう」のふつうの積分になる。
//! 分けきれない関数は、細かい分割の上の和・下の和を区間演算で挟む（[`squeeze`]）。
//!
//! 値は、今までの節（∫・数）だけの式 [`Outcome::form`] にして、数値も厳密値もそこから出す（厳密値の道からは [`exact_form`]）

use super::choice::reach::{branches, reach_over, Branch, Reach};
use super::partition::{plain, short};
use crate::eval::{Params, Program};
use crate::expand::{add_note, Def, Expander, Val};
use crate::functions::Func;
use crate::interval::Interval;
use crate::line_set::signs::{Sign, Solver};
use crate::parser::{Expr, Formula, SetE};
use crate::timing::{job, note_unfinished, resume, save, Resumed};

mod draw;
pub(super) mod shape;

pub use draw::row;
use shape::{blows_up, rises, shape, tiny, Gap, Node, Run, Shape};

const INF: f64 = f64::INFINITY;

// ---------------------------------------------------------------------------
// 式の道具
// ---------------------------------------------------------------------------

fn num(v: f64) -> Expr {
    Expr::Num(v)
}

fn call(f: Func, args: Vec<Expr>) -> Expr {
    Expr::Call(f, args)
}

/// $\int_a^b$ 式 $d$`var`
fn int(var: &str, a: Expr, b: Expr, body: Expr) -> Expr {
    Expr::Binder { op: "int".into(), var: var.into(), args: vec![a, b], body: Box::new(body) }
}

fn sum(items: Vec<Expr>) -> Expr {
    items.into_iter().reduce(crate::diff::add).unwrap_or(num(0.0))
}

fn put(e: &Expr, var: &str, with: &Expr) -> Expr {
    e.substitute(&|v| (v == var).then(|| with.clone()))
}

/// 短い小数で書ける数なら、その数（計算の途中で丸めた数 1.5707963… は `None`）
fn nice(v: f64) -> Option<f64> {
    let short: f64 = plain(v).parse().ok()?;
    ((short - v).abs() <= 4.0 * f64::EPSILON * v.abs() && plain(v).trim_start_matches('-').len() <= 10).then_some(short)
}

/// 短い小数で書ける数の式（0.5 は $\frac12$。小数の字句があると、厳密値の道が小数で答えるため）
fn exactly(v: f64) -> Option<Expr> {
    let v = nice(v)?;
    let digits = plain(v).split_once('.').map_or(0, |(_, d)| d.len());
    if digits == 0 {
        return Some(num(v));
    }
    let (mut p, mut q) = ((v * 10f64.powi(digits as i32)).round(), 10f64.powi(digits as i32));
    let (mut a, mut b) = (p.abs(), q);
    while b != 0.0 {
        (a, b) = (b, a % b);
    }
    (p, q) = (p / a, q / a);
    Some(Expr::Bin(crate::parser::BinOp::Div, Box::new(num(p)), Box::new(num(q))))
}

/// 条件がどれも数だけの場合分け（$\mathbf1_{\mathbb Q}$ を場合に分けた後の「1, 0 ≤ 0; 0」）を、選ばれる値にする
fn settled(e: &Expr) -> Expr {
    let e = match e {
        Expr::Neg(a) => return crate::diff::neg(settled(a)),
        Expr::Bin(op, a, b) => {
            let (a, b) = (settled(a), settled(b));
            return match op {
                crate::parser::BinOp::Add => crate::diff::add(a, b),
                crate::parser::BinOp::Sub => crate::diff::sub(a, b),
                crate::parser::BinOp::Mul => crate::diff::mul(a, b),
                crate::parser::BinOp::Div => crate::diff::div(a, b),
                crate::parser::BinOp::Pow => Expr::Bin(*op, Box::new(a), Box::new(b)),
            };
        }
        Expr::Call(f, args) => Expr::Call(*f, args.iter().map(settled).collect()),
        e => return e.clone(),
    };
    let Expr::Call(Func::Piece, args) = &e else { return e };
    let mut k = 0;
    while k + 2 < args.len() {
        let (Expr::Num(n), Expr::Num(strict)) = (&args[k], &args[k + 1]) else { return e };
        let (n, strict) = (*n as usize, *strict as u64);
        let Some(value) = args.get(k + 2 + n) else { return e };
        let fixed = |m: &Expr| match m {
            Expr::Num(v) => Some(*v),
            Expr::Neg(a) => if let Expr::Num(v) = **a { Some(-v) } else { None },
            _ => None,
        };
        let holds: Option<Vec<bool>> = args[k + 2..k + 2 + n].iter().enumerate().map(|(j, m)| fixed(m).map(|v| if strict >> j & 1 == 1 { v > 0.0 } else { v >= 0.0 })).collect();
        match holds {
            None => return e,
            Some(h) if h.iter().all(|h| *h) => return value.clone(),
            _ => k += n + 3,
        }
    }
    num(f64::NAN)
}

/// 数の説明（∞ も）
fn told(v: f64) -> String {
    if v == INF {
        "∞".into()
    } else if v == -INF {
        "−∞".into()
    } else {
        short(tidy(v))
    }
}

/// 和・差の丸めの分を取る
fn tidy(v: f64) -> f64 {
    let c: f64 = plain(v).parse().unwrap_or(v);
    if v.is_finite() && (c - v).abs() <= 1e-13 * v.abs() { c } else { v }
}

fn span(a: f64, b: f64) -> String {
    format!("[{}, {}]", told(a), told(b))
}

/// 数とスライダーだけの式の値（±∞ も。座標が残れば `None`）
fn constant(x: &mut Expander, e: &Expr) -> Result<Option<f64>, String> {
    let e = x.scalar(e)?;
    if let Some(s) = e.infinity_sign() {
        return Ok(Some(INF * s as f64));
    }
    Ok(x.constant_value(&e).filter(|v| v.im == 0.0).map(|v| v.re))
}

/// 関数の名前だけの所に、変数を入れた式（`f` → `f(x)`）。式ならそのまま
fn applied(x: &mut Expander, f: &Expr, var: &str) -> Expr {
    let at = || Expr::Var(var.into());
    if let Expr::Var(n) = f {
        if matches!(x.defs.get(n), Some(Def::Function { args, .. }) if args.len() == 1) {
            return Expr::Apply { name: n.clone(), primes: 0, args: vec![at()] };
        }
    }
    // 関数どうしの和・合成（f + g・f ∘ g）
    match crate::expand::isolated(|| x.val(f)) {
        Ok(Val::Fn { arity: 1, body }) => crate::expand::apply_body(&body, &[at()]),
        _ => f.clone(),
    }
}

/// 関数の引数の動く文字: x があれば（無ければ名前だけの関数でも）x、ただ 1 つ決めていない文字があればそれ
fn moving(x: &Expander, f: &Expr) -> String {
    let mut vars = Vec::new();
    f.collect_vars(&mut vars);
    let free: Vec<&String> = vars.iter().filter(|v| !x.params.contains_key(*v) && x.defs.get(v).is_none()).collect();
    match free.as_slice() {
        [one] => (*one).clone(),
        _ => "x".into(),
    }
}

fn solver<'a>(var: &'a str, params: &'a Params, a: f64, b: f64) -> Solver<'a> {
    let far = |v: f64| if v.abs() < crate::line_set::image::FAR { 2.0 * v.abs() } else { 0.0 };
    Solver::new(var, params, 10.0_f64.max(far(a)).max(far(b)))
}

// ---------------------------------------------------------------------------
// リーマン積分できるか
// ---------------------------------------------------------------------------

/// どれだけ確かか
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Basis {
    /// 決められなかった
    Unknown,
    /// 数値で確かめた
    Numeric,
    /// 式の形と定理から言える
    Proven,
}

impl Basis {
    pub fn text(self) -> &'static str {
        match self {
            Basis::Unknown => "分かりません",
            Basis::Numeric => "数値で確かめました",
            Basis::Proven => "証明ずみ",
        }
    }
}

/// 上積分・下積分と、その判定（[`integrable`]）
#[derive(Debug, Clone)]
pub(crate) struct Integrable {
    /// 上積分・下積分（±∞ もある。決められなければ `None`）
    pub upper: Option<f64>,
    pub lower: Option<f64>,
    /// 値になる、今までの節だけの式（厳密値の道に渡せる。±∞・決められないときは `None`）
    pub upper_form: Option<Expr>,
    pub lower_form: Option<Expr>,
    /// リーマン積分できるか（上積分 = 下積分で、有限か）。決められなければ `None`
    pub equal: Option<bool>,
    pub basis: Basis,
    /// 理由の 1 文（「不連続点は 1 個で、有界です」）
    pub reason: String,
}

impl Integrable {
    /// 画面に出す 1 行
    pub fn verdict(&self) -> String {
        let basis = self.basis.text();
        match (self.equal, self.upper, self.lower) {
            (Some(true), Some(u), _) => format!("リーマン積分できる（値 {}。{}・{basis}）", told(u), self.reason),
            (Some(false), Some(u), Some(l)) if u.is_finite() && l.is_finite() => {
                format!("リーマン積分できない（上積分 {}・下積分 {}、差 {}。{}・{basis}）", told(u), told(l), told(u - l), self.reason)
            }
            (Some(false), u, l) => {
                let side = |v: Option<f64>| v.map_or("分かりません".into(), told);
                format!("リーマン積分できない（上積分 {}・下積分 {}。{}・{basis}）", side(u), side(l), self.reason)
            }
            _ => format!("リーマン積分できるかは、数値では決められません（{}）", self.reason),
        }
    }
}

/// 関数 `f`（関数の名前か、`var` の式）を、有界な区間 $[a, b]$ で調べる: 上積分・下積分・等しいか・根拠。
/// **RL4・RL6 の入口**。$a > b$ なら入れ替えて調べる（値の符号は変えない）。時間が足りなければ「計算の途中です」の誤り
pub(crate) fn integrable(x: &mut Expander, f: &Expr, var: &str, a: &Expr, b: &Expr) -> Result<Integrable, String> {
    let ends = (constant(x, a)?, constant(x, b)?);
    let (Some(p), Some(q)) = ends else { return Err("上積分・下積分の区間の端は、数とスライダーで書いてください".into()) };
    if !p.is_finite() || !q.is_finite() {
        return Err("上積分・下積分は、有界な区間 [a, b] の分割で決めます（無限に長い区間は、有限個の区間に分けられません）".into());
    }
    let (a, b, p, q) = if p > q { (b, a, q, p) } else { (a, b, p, q) };
    if p == q {
        let zero = Some(num(0.0));
        return Ok(Integrable { upper: Some(0.0), lower: Some(0.0), upper_form: zero.clone(), lower_form: zero, equal: Some(true), basis: Basis::Proven, reason: "区間の長さが 0".into() });
    }
    let f = applied(x, f, var);
    let parts = parts(x, &f, var, p, q)?;
    let shapes: Vec<&Shape> = parts.iter().map(|p| &p.shape).collect();
    if let Some(&(u, v)) = shapes.iter().flat_map(|s| &s.holes).next() {
        return Err(format!("{} で値の無い関数です（上積分・下積分は、区間の全部で値のある関数で決めます）", span(u, v)));
    }
    let bodies = bodies(x, &f, &parts, var, p, q);
    let int = |e: &Expr| int(var, a.clone(), b.clone(), e.clone());
    // 片方が ∞ のときの、もう片方の側（広義の積分になる）
    let limits = |up: bool| shapes.iter().map(|s| if up { s.bounds().0 } else { s.bounds().1 }).try_fold(true, |all, b| b.map(|b| all && b));
    let (Some(above), Some(below)) = (limits(true), limits(false)) else {
        return squeezed(x, &bodies, var, (p, q), &int(&bodies.0));
    };
    let mut basis = if shapes.iter().any(|s| s.sampled) { Basis::Numeric } else { Basis::Proven };
    if !above || !below {
        let s = solver(var, x.params, p, q);
        let mut poles: Vec<f64> = Vec::new();
        for g in shapes.iter().flat_map(|s| &s.gaps) {
            for (at, v) in [(g.a, g.left), (g.b, g.right)] {
                if v.is_some_and(f64::is_infinite) {
                    if !poles.contains(&at) {
                        poles.push(at);
                    }
                    if !blows_up(&s, &g.e, at) {
                        basis = Basis::Numeric;
                    }
                }
            }
        }
        let word = match (above, below) {
            (false, true) => "上に",
            (true, false) => "下に",
            _ => "上にも下にも",
        };
        let at: Vec<String> = poles.iter().take(3).map(|v| told(*v)).collect();
        let reason = format!("x = {}{} の近くで{word}有界でない", at.join("・"), if poles.len() > 3 { " など" } else { "" });
        // 有界な側は、広義の積分の値（発散すれば ∞）
        let mut side = |bounded: bool, e: &Expr, far: f64| -> (Option<f64>, Option<Expr>) {
            if !bounded {
                return (Some(far), None);
            }
            let form = int(e);
            match crate::expand::isolated(|| constant(x, &form)) {
                Ok(Some(v)) if v.is_finite() => (Some(v), Some(form)),
                _ => {
                    basis = basis.min(Basis::Numeric);
                    (Some(-far), None)
                }
            }
        };
        let (upper, upper_form) = side(above, &bodies.0, INF);
        let (lower, lower_form) = side(below, &bodies.1, -INF);
        return Ok(Integrable { upper, lower, upper_form, lower_form, equal: Some(false), basis, reason });
    }
    // 有界で、不連続点は有限個
    let form = int(&bodies.0);
    let upper = constant(x, &form)?;
    if parts.len() == 1 {
        let n = shapes[0].jumps().count();
        let mut reason = if n == 0 { "連続で、有界".to_string() } else { format!("不連続点は {n} 個で、有界") };
        if let Some(n) = shapes[0].nodes.iter().find(|n| n.v.is_none()) {
            reason.push_str(&format!("。値の無い点 x = {} は除いた", told(n.x)));
        }
        return Ok(Integrable { upper, lower: upper, upper_form: Some(form.clone()), lower_form: Some(form), equal: Some(true), basis, reason });
    }
    let apart = differ(x, &parts, var, p, q);
    let low = int(&bodies.1);
    if apart == Some(false) {
        return Ok(Integrable { upper, lower: upper, upper_form: Some(form.clone()), lower_form: Some(form), equal: Some(true), basis, reason: "有理数と無理数での値の違いは有限個の点だけ".into() });
    }
    let lower = constant(x, &low)?;
    let equal = match apart {
        Some(d) => Some(!d),
        None => {
            basis = basis.min(Basis::Numeric);
            upper.zip(lower).map(|(u, l)| tiny(u - l, u.abs().max(l.abs())) == 0.0)
        }
    };
    let reason = "どの区間にも有理数と無理数があり、値が違う".to_string();
    Ok(Integrable { upper, lower, upper_form: Some(form), lower_form: Some(low), equal, basis, reason })
}

/// 場合（x が有理数・無理数）1 つの式と形
#[derive(Debug, Clone)]
struct Part {
    e: Expr,
    shape: Shape,
}

fn parts(x: &mut Expander, f: &Expr, var: &str, a: f64, b: f64) -> Result<Vec<Part>, String> {
    let mut list: Vec<Expr> = Vec::new();
    for Branch { e, .. } in branches(x, f, var)? {
        let e = settled(&e);
        if !list.contains(&e) {
            list.push(e);
        }
    }
    list.into_iter()
        .map(|e| {
            // 使ったスライダーを数える（ほかの文字が残っていれば誤り）
            let prog = Program::compile_with(&e, &[var], x.params)?;
            crate::expand::note_params(prog.used_params());
            Ok(Part { shape: shape(&e, var, x.params, a, b)?, e })
        })
        .collect()
}

/// 上の和・下の和の極限になる関数（場合が 1 つなら、もとの式のまま。厳密値の道が読みやすい）
fn bodies(x: &Expander, f: &Expr, parts: &[Part], var: &str, a: f64, b: f64) -> (Expr, Expr) {
    match parts {
        [] | [_] => (f.clone(), f.clone()),
        [p, q, ..] => {
            let s = solver(var, x.params, a, b);
            let cut = s.signs(&crate::diff::sub(p.e.clone(), q.e.clone()), a, b);
            // いつもどちらかが大きければ、max・min を書かずに済む
            if !s.sampled.get() && cut.gaps.iter().all(|g| matches!(g, Sign::Pos | Sign::Zero)) {
                (p.e.clone(), q.e.clone())
            } else if !s.sampled.get() && cut.gaps.iter().all(|g| matches!(g, Sign::Neg | Sign::Zero)) {
                (q.e.clone(), p.e.clone())
            } else {
                let both = || vec![p.e.clone(), q.e.clone()];
                (call(Func::Max, both()), call(Func::Min, both()))
            }
        }
    }
}

/// 場合ごとの値が、どこかの区間で違うか（有限個の点だけの違いは偽）。決められなければ `None`
fn differ(x: &Expander, parts: &[Part], var: &str, a: f64, b: f64) -> Option<bool> {
    let [p, q, ..] = parts else { return Some(false) };
    let s = solver(var, x.params, a, b);
    let cut = s.signs(&crate::diff::sub(p.e.clone(), q.e.clone()), a, b);
    if s.sampled.get() {
        return None;
    }
    if cut.gaps.iter().any(|g| matches!(g, Sign::Pos | Sign::Neg)) {
        return Some(true);
    }
    cut.gaps.iter().all(|g| *g == Sign::Zero).then_some(false)
}

/// 分けきれない関数: 上の和・下の和を区間演算で挟んだ答え
fn squeezed(x: &mut Expander, (top, bottom): &(Expr, Expr), var: &str, ends: (f64, f64), form: &Expr) -> Result<Integrable, String> {
    let none = |reason: &str| Integrable { upper: None, lower: None, upper_form: None, lower_form: None, equal: None, basis: Basis::Unknown, reason: reason.into() };
    let mut plain = |e: &Expr| -> Result<Expr, String> { crate::expand::isolated(|| x.scalar(e)) };
    let (Ok(top), Ok(bottom)) = (plain(top), plain(bottom)) else { return Ok(none("関数を、連続な区間に分けきれません")) };
    let Some((low, high, cells)) = squeeze(&top, &bottom, var, x.params, ends.0, ends.1)? else {
        return Ok(none("有界でないか、不連続点が限りなくあり、上の和と下の和の差が縮みません"));
    };
    // 挟んだ幅の中に、ふつうの積分の値があれば、それ
    let mid = 0.5 * (low + high);
    let value = crate::expand::isolated(|| constant(x, form)).ok().flatten().filter(|v| low <= *v && *v <= high).unwrap_or(mid);
    let reason = format!("{cells} 個の区間の下の和 {} と上の和 {} で挟んだ", told(low), told(high));
    Ok(Integrable { upper: Some(value), lower: Some(value), upper_form: None, lower_form: None, equal: Some(true), basis: Basis::Numeric, reason })
}

/// 小区間 1 つと、その上の値の範囲
#[derive(Debug, Clone, Copy)]
struct Cell {
    a: f64,
    b: f64,
    lo: f64,
    hi: f64,
}

impl Cell {
    /// 上の和と下の和の差への分け前
    fn share(&self) -> f64 {
        (self.b - self.a) * (self.hi - self.lo)
    }
}

impl PartialEq for Cell {
    fn eq(&self, o: &Cell) -> bool {
        self.cmp(o).is_eq()
    }
}

impl Eq for Cell {}

impl PartialOrd for Cell {
    fn partial_cmp(&self, o: &Cell) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}

impl Ord for Cell {
    fn cmp(&self, o: &Cell) -> std::cmp::Ordering {
        self.share().total_cmp(&o.share()).then(o.a.total_cmp(&self.a))
    }
}

/// 上の和（`top` の上限）と下の和（`bottom` の下限）を、差の大きい小区間から半分にしながら区間演算で挟む。
/// 戻り値は（下の和, 上の和, 区間の数）。差が縮まらなくなったら `None`。時間が足りなければ、続きを頼む誤り
fn squeeze(top: &Expr, bottom: &Expr, var: &str, params: &Params, a: f64, b: f64) -> Result<Option<(f64, f64, usize)>, String> {
    let (from, to) = (a, b);
    let program = |e: &Expr| Program::compile_with(e, &[var], params).ok().filter(Program::supports_interval);
    let (Some(up), Some(down)) = (program(top), program(bottom)) else { return Ok(None) };
    let cell = |a: f64, b: f64| {
        let i = [Interval::new(a, b)];
        let (u, d) = (up.eval_interval_dec(&i), down.eval_interval_dec(&i));
        if (u.bounded() && d.bounded()) || to - from <= 0.0 || b - a > (to - from) / 4096.0 {
            return Cell { a, b, lo: d.lo, hi: u.hi };
        }
        // 区間演算では有界と言えない、とても狭い所（x⌊1/x⌋ の 0 の近く）は、端へ近づく標本の範囲を倍に広げて使う
        let mut xs: Vec<f64> = (1..48).map(|k| (b - a) * 0.75_f64.powi(k)).flat_map(|w| [a + w, b - w]).collect();
        xs.retain(|x| a < *x && *x < b);
        let values = |p: &Program| {
            let mut out = vec![f64::NAN; xs.len()];
            p.eval_batch_real(&[&xs], &mut out);
            out
        };
        let all: Vec<f64> = [values(&up), values(&down)].concat().into_iter().filter(|v| v.is_finite()).collect();
        let (lo, hi) = all.iter().fold((INF, -INF), |(l, h), v| (l.min(*v), h.max(*v)));
        // 端へ近づくほど大きくなるなら、有界ではない
        let first = all.iter().take(8).fold(0.0, |m: f64, v| m.max(v.abs()));
        if lo > hi || lo.abs().max(hi.abs()) > 1e3 * first.max(1e-9) {
            return Cell { a, b, lo: d.lo, hi: u.hi };
        }
        Cell { a, b, lo: lo - (hi - lo), hi: hi + (hi - lo) }
    };
    type State = (std::collections::BinaryHeap<Cell>, Vec<f64>);
    let key = crate::timing::digest(&[&"darboux.squeeze", top, bottom, &var, params, &a.to_bits(), &b.to_bits()]);
    let gap = |h: &std::collections::BinaryHeap<Cell>| h.iter().map(Cell::share).sum::<f64>();
    let (mut heap, mut gaps) = match resume::<State>(&key) {
        Resumed::Done(v) => v,
        Resumed::Paused(v) => {
            save(&key, v, false);
            return Err(BUSY_SUMS.into());
        }
        Resumed::Continue(Some(v)) => v,
        Resumed::Continue(None) => (std::collections::BinaryHeap::from([cell(a, b)]), Vec::new()),
    };
    let work = job();
    let found = loop {
        // 区間の数が倍になるごとに、差を見る
        if heap.len().is_power_of_two() && gaps.len() <= heap.len().ilog2() as usize {
            let d = gap(&heap);
            gaps.push(d);
            let (low, high) = heap.iter().fold((0.0, 0.0), |(l, h), c| (l + (c.b - c.a) * c.lo, h + (c.b - c.a) * c.hi));
            if d.is_finite() && d <= 1e-4 * low.abs().max(high.abs()).max(1e-3 * (b - a)) {
                break Some((low, high, heap.len()));
            }
            let n = gaps.len();
            if n >= 13 && !(d <= 0.8 * gaps[n - 3]) {
                break None;
            }
        }
        let Some(c) = heap.pop() else { break None };
        let mid = 0.5 * (c.a + c.b);
        if !(c.a < mid && mid < c.b) {
            break None;
        }
        heap.extend([cell(c.a, mid), cell(mid, c.b)]);
        if heap.len() % 256 == 0 && work.out_of_time() {
            note_unfinished(&format!("上の和・下の和の区間 {} 個まで", heap.len()));
            save(&key, (heap, gaps), false);
            return Err(BUSY_SUMS.into());
        }
    };
    save(&key, (heap, gaps[..gaps.len().saturating_sub(1)].to_vec()), true);
    Ok(found)
}

const BUSY_SUMS: &str = "計算の途中です（上の和と下の和を細かくしています）";

// ---------------------------------------------------------------------------
// 命令の値
// ---------------------------------------------------------------------------

/// 命令 1 つの答え
#[derive(Debug, Clone)]
pub(crate) struct Outcome {
    /// 値（±∞ もある）
    pub value: f64,
    /// 値になる、今までの節だけの式（無ければ、厳密値は出せない）
    pub form: Option<Expr>,
    pub notes: Vec<String>,
}

impl Outcome {
    fn val(self) -> Val {
        self.notes.iter().for_each(|n| add_note(n));
        Val::S(num(tidy(self.value)))
    }
}

/// 上積分・下積分の頼み（$\inf_\Delta U$ などの書き方も、ここに直す）
#[derive(Debug, Clone)]
struct Ask {
    /// 上積分か
    upper: bool,
    var: String,
    a: Expr,
    b: Expr,
    f: Expr,
    /// $dg$ の g（$dx$ なら `None`）
    g: Option<Expr>,
    /// 分割しないときの 1 つの和（$\inf_\Delta L$・$\sup_\Delta U$ は、いちばん粗い分割の値）
    whole: bool,
}

/// `@upint(x,a,b)(f)`・`@upint(x,a,b)(f,g(x))`・`@upint(g,a,b)(f)`（g は関数の定義）
fn ask_integral(x: &Expander, args: &[Expr], upper: bool) -> Result<Ask, String> {
    let [Expr::Var(v), a, b, body] = args else { return Err("内部エラー: 上積分・下積分の形".into()) };
    let ask = |var: &str, f: &Expr, g: Option<Expr>| Ask { upper, var: var.into(), a: a.clone(), b: b.clone(), f: f.clone(), g, whole: false };
    if let Expr::Tuple(pair) = body {
        if let [f, g] = pair.as_slice() {
            return Ok(ask(v, f, Some(g.clone())));
        }
    }
    let function = matches!(x.defs.get(v), Some(Def::Function { args, .. }) if args.len() == 1);
    if function && !body.uses_var(v) {
        return Ok(ask("x", body, Some(Expr::Var(v.clone()))));
    }
    Ok(ask(v, body, None))
}

/// `inf_Δ U(f,Δ)`・`sup_Δ inf_ζ R(f,Δ,ζ)` など
fn ask_partition(x: &mut Expander, args: &[Expr], inf: bool) -> Result<Ask, String> {
    let word = if inf { "inf_Δ" } else { "sup_Δ" };
    let shape = || format!("{word} の中は、U(f,Δ)・L(f,Δ)・sup_ζ R(f,Δ,ζ)・inf_ζ R(f,Δ,ζ) のどれか 1 つにしてください");
    let [Expr::Op { op, args: inner }] = args else { return Err(shape()) };
    let (up, name, f, delta, g) = match (op.as_str(), inner.as_slice()) {
        ("upsum" | "downsum", [name, f, delta]) => (op == "upsum", name, f, delta, None),
        ("choicesup" | "choiceinf" | "choicemax" | "choicemin", [Expr::Var(z), _, Expr::Op { op: sum, args: r }]) if sum == "rsum" => {
            let [name, f, delta, tag, rest @ ..] = r.as_slice() else { return Err(shape()) };
            if !matches!(tag, Expr::Var(t) if t == z) {
                return Err(format!("{word} の中の上限・下限は、R(f,Δ,ζ) の代表点 ζ について取ってください"));
            }
            (matches!(op.as_str(), "choicesup" | "choicemax"), name, f, delta, rest.first().cloned())
        }
        _ => return Err(shape()),
    };
    if let Expr::Var(n) = name {
        let n = n.trim_start_matches("bar_");
        if x.params.contains_key(n) {
            return Err(format!("{n} はスライダーなので、{word} の中の {n}(f,Δ) を和と読めません（スライダーの名前を変えてください）"));
        }
    }
    let nodes = super::partition::nodes_of(x, delta)?;
    let var = moving(x, f);
    Ok(Ask { upper: up, var, a: nodes.expr(0), b: nodes.expr(nodes.count()), f: f.clone(), g, whole: up != inf })
}

/// 頼みの答え
fn answer(x: &mut Expander, q: &Ask) -> Result<Outcome, String> {
    if q.whole {
        return coarsest(x, q);
    }
    if let Some(g) = &q.g {
        return weighted_sides(x, q, g);
    }
    let r = integrable(x, &q.f, &q.var, &q.a, &q.b)?;
    let (v, form) = if q.upper { (r.upper, r.upper_form.clone()) } else { (r.lower, r.lower_form.clone()) };
    let word = if q.upper { "上積分" } else { "下積分" };
    let Some(v) = v else { return Err(format!("{word}を、数値では決められません（{}）", r.reason)) };
    // 向きが逆（a > b）なら、符号を変える
    let back = matches!((constant(x, &q.a)?, constant(x, &q.b)?), (Some(a), Some(b)) if a > b);
    let form = form.map(|f| if back { Expr::Neg(Box::new(f)) } else { f });
    let mut notes = vec![r.verdict()];
    if back {
        notes.push("向きが逆なので、符号を変えた".into());
    }
    Ok(Outcome { value: if back { -v } else { v }, form, notes })
}

/// いちばん粗い分割（区間 1 つ）の和: $\sup f\cdot(b-a)$
fn coarsest(x: &mut Expander, q: &Ask) -> Result<Outcome, String> {
    let f = applied(x, &q.f, &q.var);
    let set = SetE::Interval { lo: q.a.clone(), hi: q.b.clone(), lo_open: false, hi_open: false };
    let r = reach_over(x, &f, &q.var, &set)?;
    let weight = match &q.g {
        None => crate::diff::sub(q.b.clone(), q.a.clone()),
        Some(g) => {
            let g = applied(x, g, &q.var);
            crate::diff::sub(put(&g, &q.var, &q.b), put(&g, &q.var, &q.a))
        }
    };
    let w = constant(x, &weight)?.ok_or("分割の端の値を計算できません")?;
    let v = if q.upper { r.hi } else { r.lo };
    let (sum, side) = if q.upper { ("上の和", "小さく") } else { ("下の和", "大きく") };
    let mut notes = vec![format!("{sum}は、分割を細かくするほど{side}なるので、分けないときの値")];
    notes.extend(unproven(&r));
    Ok(Outcome { value: if v == 0.0 || w == 0.0 { 0.0 } else { v * w }, form: exactly(v).map(|v| crate::diff::mul(v, weight)), notes })
}

fn unproven(r: &Reach) -> Option<String> {
    (!r.proven).then(|| "上限・下限は、標本で確かめた値".to_string())
}

/// 端に座標を使う上積分 $\overline{\int_0^x}f\,dt$: 見えている範囲の全部で有界で、不連続点が有限個なら、ふつうの積分の関数
fn running(x: &mut Expander, q: &Ask) -> Result<Val, String> {
    if q.g.is_some() || q.whole {
        return Err("dg で測る上積分・下積分の端は、数とスライダーで書いてください".into());
    }
    let (a, b) = (x.scalar(&q.a)?, x.scalar(&q.b)?);
    let (lo, hi) = seen(x, &[&a, &b])?;
    // 動く端と同じ文字は、中身の文字を付け替える
    let var = "darbouxvar".to_string();
    let f = put(&applied(x, &q.f, &q.var), &q.var, &Expr::Var(var.clone()));
    let parts = parts(x, &f, &var, lo, hi)?;
    let whole = parts.iter().all(|p| p.shape.complete() && p.shape.bounds() == (Some(true), Some(true)));
    if !whole {
        return Err(format!("端が動く上積分・下積分は、見えている範囲 {} で有界で、不連続点が有限個の関数で描けます", span(lo, hi)));
    }
    let bodies = bodies(x, &f, &parts, &var, lo, hi);
    if parts.len() == 1 {
        add_note("連続でない点は有限個なので、上積分と下積分は同じ");
    }
    x.val(&int(&var, a, b, if q.upper { bodies.0 } else { bodies.1 }))
}

/// 見えている範囲で、式たちが取る値の範囲（座標 1 つの式）
fn seen(x: &Expander, items: &[&Expr]) -> Result<(f64, f64), String> {
    let (left, right) = crate::expand::view_x();
    let (mut lo, mut hi) = (INF, -INF);
    for e in items {
        let mut vars = Vec::new();
        e.collect_vars(&mut vars);
        vars.retain(|v| !x.params.contains_key(v));
        let names: Vec<&str> = vars.iter().map(String::as_str).collect();
        if names.len() > 1 {
            return Err("端に使える座標は 1 つだけです".into());
        }
        let p = Program::compile_with(e, &names, x.params)?;
        crate::expand::note_params(p.used_params());
        let ts: Vec<f64> = (0..=256).map(|k| left + (right - left) * k as f64 / 256.0).collect();
        let cols: Vec<&[f64]> = names.iter().map(|_| ts.as_slice()).collect();
        let mut out = vec![f64::NAN; if names.is_empty() { 1 } else { ts.len() }];
        p.eval_batch_real(&cols, &mut out);
        for v in out.into_iter().filter(|v| v.is_finite()) {
            (lo, hi) = (lo.min(v), hi.max(v));
        }
    }
    if lo < hi { Ok((lo, hi)) } else { Err("動く端の値を、見えている範囲で計算できません".into()) }
}

fn integral(x: &mut Expander, args: &[Expr], upper: bool) -> Result<Val, String> {
    let q = ask_integral(x, args, upper)?;
    if constant(x, &q.a)?.is_none() || constant(x, &q.b)?.is_none() {
        return running(x, &q);
    }
    answer(x, &q).map(Outcome::val)
}

/// 上積分 $\overline{\int_a^b}f\,dx$・$\overline{\int_a^b}f\,dg$
pub(crate) fn upint(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    integral(x, args, true)
}

/// 下積分
pub(crate) fn lowint(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    integral(x, args, false)
}

/// $\inf_\Delta U(f, \Delta)$・$\inf_\Delta\sup_\zeta R(f, \Delta, \zeta)$
pub(crate) fn infpart(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let q = ask_partition(x, args, true)?;
    answer(x, &q).map(Outcome::val)
}

/// $\sup_\Delta L(f, \Delta)$・$\sup_\Delta\inf_\zeta R(f, \Delta, \zeta)$
pub(crate) fn suppart(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let q = ask_partition(x, args, false)?;
    answer(x, &q).map(Outcome::val)
}

/// $\int_a^b f\,dg$
pub(crate) fn stieltjes(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [Expr::Var(var), a, b, Expr::Tuple(pair)] = args else { return Err("内部エラー: スティルチェス積分の形".into()) };
    let [f, g] = pair.as_slice() else { return Err("内部エラー: スティルチェス積分の形".into()) };
    weighted(x, f, g, var, a, b).map(Outcome::val)
}

/// $V_a^b(f)$・$\int_a^b |df|$
pub(crate) fn variation(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    varied(x, args, Side::Both)
}

/// 正の変動 $P_a^b(f)$
pub(crate) fn posvar(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    varied(x, args, Side::Up)
}

/// 負の変動 $N_a^b(f)$
pub(crate) fn negvar(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    varied(x, args, Side::Down)
}

// ---------------------------------------------------------------------------
// 振れ幅
// ---------------------------------------------------------------------------

/// $\omega_f([a, b])$・$\omega_f(x)$
pub(crate) fn oscillation(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [f, at] = args else { return Err("内部エラー: 振れ幅の形".into()) };
    if let Some(set) = set_of(at) {
        let r = reach_of(x, f, set)?;
        unproven(&r).iter().for_each(|n| add_note(n));
        return Ok(Val::S(num(tidy(width(&r)))));
    }
    let at = x.scalar(at)?;
    if let Some(p) = constant(x, &at)? {
        if !p.is_finite() {
            return Err("振れ幅 ω_f(x) の x は、有限の数にしてください".into());
        }
        let (v, note) = at_point(x, f, p)?;
        add_note(&note);
        return Ok(Val::S(num(tidy(v))));
    }
    let (curve, _) = oscillation_curve(x, f, &at)?;
    Ok(Val::S(curve))
}

fn set_of(e: &Expr) -> Option<&SetE> {
    match e {
        Expr::Cond(f) => match &**f {
            Formula::Set(s) => Some(s),
            _ => None,
        },
        _ => None,
    }
}

fn reach_of(x: &mut Expander, f: &Expr, set: &SetE) -> Result<Reach, String> {
    let var = moving(x, f);
    let f = applied(x, f, &var);
    reach_over(x, &f, &var, set)
}

fn width(r: &Reach) -> f64 {
    if r.lo == r.hi { 0.0 } else { r.hi - r.lo }
}

/// 点 p での振れ幅と、説明
fn at_point(x: &mut Expander, f: &Expr, p: f64) -> Result<(f64, String), String> {
    let var = moving(x, f);
    let e = applied(x, f, &var);
    let near = 2.0_f64.powi(-6) * p.abs().max(1.0);
    let list = parts(x, &e, &var, p - near, p + near)?;
    let nodes: Vec<Option<Node>> = list.iter().map(|q| q.shape.nodes.iter().find(|n| (n.x - p).abs() <= 1e-12 * p.abs().max(1.0)).copied()).collect();
    // p のまわりの区間の端の極限が、全部分かっているか
    let plain = list.iter().zip(&nodes).all(|(q, n)| {
        q.shape.complete()
            && match n {
                Some(n) => q.shape.gaps.iter().filter(|g| g.a == n.x || g.b == n.x).all(|g| if g.a == n.x { g.left.is_some() } else { g.right.is_some() }),
                None => true,
            }
    });
    if !plain {
        // 限りなく振動する点: 区間演算の範囲（外側）と、近くの標本の範囲（内側）が合えば、その間のいちばん短い小数
        if let [q] = list.as_slice() {
            if let Some(w) = crowded_swing(&q.e, &var, x.params, p, near) {
                return Ok((w, if w == 0.0 { "連続（数値で確かめました）" } else { "不連続（まわりを狭めても振れ幅が残る。数値で確かめました）" }.into()));
            }
        }
        // まわりを狭めたときの振れ幅の行き先
        let mut last = f64::NAN;
        for k in [6, 12, 18] {
            let h = near * 2.0_f64.powi(-k);
            let set = SetE::Interval { lo: num(p - h), hi: num(p + h), lo_open: false, hi_open: false };
            let w = width(&reach_over(x, &e, &var, &set)?);
            if (w - last).abs() <= 1e-6 * w.abs().max(1e-9) || w == last {
                return Ok((w, "不連続（まわりを狭めても振れ幅が残る。数値で確かめました）".into()));
            }
            last = w;
        }
        return if last <= 1e-4 { Ok((0.0, "連続（まわりを狭めると振れ幅が 0 に近づく。数値で確かめました）".into())) } else { Err("この点の振れ幅を、数値では決められません".into()) };
    }
    let mut all: Vec<f64> = Vec::new();
    for (q, n) in list.iter().zip(&nodes) {
        match n {
            Some(n) => all.extend([n.v, n.before, n.after].into_iter().flatten()),
            None => all.push(solver(&var, x.params, p, p).value(&q.e, p).v),
        }
    }
    let (lo, hi) = all.iter().fold((INF, -INF), |(l, h), &v| (l.min(v), h.max(v)));
    if lo > hi || all.iter().any(|v| v.is_nan()) {
        return Err(format!("x = {} のまわりで値がありません", told(p)));
    }
    let v = if lo == hi { 0.0 } else { tiny(hi - lo, if hi.is_finite() && lo.is_finite() { hi.abs().max(lo.abs()) } else { 0.0 }) };
    let note = if v == 0.0 { format!("f は x = {} で連続", told(p)) } else { format!("f は x = {} で不連続", told(p)) };
    Ok((v, note))
}

/// 点 p のすぐ近くの振れ幅（区間演算の外側の範囲と、p へ近づく標本の内側の範囲が合うときだけ）
fn crowded_swing(e: &Expr, var: &str, params: &Params, p: f64, near: f64) -> Option<f64> {
    let prog = Program::compile_with(e, &[var], params).ok().filter(Program::supports_interval)?;
    let h = near / 64.0;
    let outer = prog.eval_interval_dec(&[Interval::new(p - h, p + h)]);
    // 1/|x − p| が等間隔の標本（1/x で振動する関数の山と谷に当たる）
    let xs: Vec<f64> = (0..40_000).map(|k| 1.0 / (1.0 / h + 0.037 * k as f64)).flat_map(|d| [p - d, p + d]).chain([p]).collect();
    let mut out = vec![f64::NAN; xs.len()];
    prog.eval_batch_real(&[&xs], &mut out);
    let (lo, hi) = out.iter().filter(|v| v.is_finite()).fold((INF, -INF), |(l, h), v| (l.min(*v), h.max(*v)));
    let (inner, outer) = (hi - lo, outer.hi - outer.lo);
    (outer.is_finite() && inner > 0.0 && outer - inner <= 1e-3 * outer).then(|| crate::boundary::shortest(inner, outer))
}

/// 曲線 $y = \omega_f(x)$ の式と、不連続な点（所, 振れ幅）
fn oscillation_curve(x: &mut Expander, f: &Expr, at: &Expr) -> Result<(Expr, Vec<(f64, f64)>), String> {
    let (lo, hi) = seen(x, &[at])?;
    let var = moving(x, f);
    let e = applied(x, f, &var);
    let list = parts(x, &e, &var, lo, hi)?;
    let base = match list.as_slice() {
        [p, q, ..] => call(Func::Abs, vec![crate::diff::sub(p.e.clone(), q.e.clone())]),
        _ => num(0.0),
    };
    let mut points: Vec<f64> = list.iter().flat_map(|p| p.shape.jumps().map(|n| n.x)).filter(|v| *v > lo && *v < hi).collect();
    points.sort_by(f64::total_cmp);
    points.dedup();
    let mut args = Vec::new();
    let mut found = Vec::new();
    for p in points {
        let (w, _) = at_point(x, f, p)?;
        found.push((p, w));
        // 場合分け: |at − p| = 0 なら w
        let margin = Expr::Neg(Box::new(call(Func::Abs, vec![crate::diff::sub(at.clone(), num(p))])));
        args.extend([num(1.0), num(0.0), margin, num(w)]);
    }
    if let Some((u, v)) = list.iter().flat_map(|p| &p.shape.unknown).next() {
        add_note(&format!("{} には、分けきれない不連続点がある", span(*u, *v)));
    }
    let moved = put(&base, &var, at);
    if args.is_empty() {
        return Ok((moved, found));
    }
    args.extend([num(0.0), num(0.0), moved]);
    Ok((call(Func::Piece, args), found))
}

// ---------------------------------------------------------------------------
// 全変動
// ---------------------------------------------------------------------------

/// 全変動・正の変動・負の変動
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    Both,
    Up,
    Down,
}

impl Side {
    fn word(self) -> &'static str {
        match self {
            Side::Both => "全変動",
            Side::Up => "正の変動",
            Side::Down => "負の変動",
        }
    }

    /// 差 d のうち、数える分
    fn of(self, d: f64) -> f64 {
        match self {
            Side::Both => d.abs(),
            Side::Up => d.max(0.0),
            Side::Down => (-d).max(0.0),
        }
    }
}

/// 上がり下がりの全部
#[derive(Debug, Clone, Default)]
struct Path {
    /// 上がるだけ・下がるだけの区間と、その区間での式
    runs: Vec<(Run, Expr)>,
    /// 跳び: 所と、前の値 → 点の値 → 後の値
    jumps: Vec<(f64, f64, f64, f64)>,
    /// 全変動が ∞ の理由
    endless: Option<String>,
    /// 限りなく振動する端の近くを、数値で足した分（上がり, 下がり）
    rest: Option<(f64, f64)>,
    sampled: bool,
}

impl Path {
    fn total(&self, side: Side) -> f64 {
        let runs = self.runs.iter().map(|(r, _)| side.of(r.to - r.from)).sum::<f64>();
        let jumps = self.jumps.iter().map(|j| side.of(j.2 - j.1) + side.of(j.3 - j.2)).sum::<f64>();
        let rest = self.rest.map_or(0.0, |(u, d)| match side {
            Side::Both => u + d,
            Side::Up => u,
            Side::Down => d,
        });
        runs + jumps + rest
    }
}

fn path(x: &mut Expander, f: &Expr, var: &str, a: f64, b: f64) -> Result<Path, String> {
    let list = parts(x, f, var, a, b)?;
    let mut out = Path::default();
    if list.len() > 1 {
        match differ(x, &list, var, a, b) {
            Some(false) => {}
            Some(true) => {
                out.endless = Some("どの区間でも、有理数と無理数で値が違って限りなく跳ぶ".into());
                return Ok(out);
            }
            None => return Err("有理数と無理数での値の違いを、数値では決められません".into()),
        }
    }
    let shape = &list[0].shape;
    if let Some(&(u, v)) = shape.holes.first() {
        return Err(format!("{} で値の無い関数です", span(u, v)));
    }
    out.sampled = shape.sampled;
    if matches!(shape.bounds(), (Some(false), _) | (_, Some(false))) {
        out.endless = Some("f が有界でない".into());
        return Ok(out);
    }
    let e = &list[0].e;
    let mut rest = (0.0, 0.0);
    let mut stuck: Vec<(f64, f64, Expr)> = shape.unknown.iter().map(|&(u, v)| (u, v, e.clone())).collect();
    let size = 10.0_f64.max(2.0 * if b.is_finite() { b.abs() } else { 0.0 });
    for g in &shape.gaps {
        let (runs, more) = rises(g, var, x.params, size);
        // 分けきれない所があれば、区間の全部を標本で足す（端へ近づく増え方を、広い所から見るため）
        if more.is_empty() {
            out.runs.extend(runs.into_iter().map(|r| (r, g.e.clone())));
        } else {
            stuck.push((g.a, g.b, g.e.clone()));
        }
    }
    for (u, v, e) in stuck {
        out.sampled = true;
        match crowded(&e, var, x.params, u, v)? {
            Some((p, q)) => rest = (rest.0 + p, rest.1 + q),
            None => {
                let far = |v: f64| v.abs() >= crate::line_set::image::FAR;
                let at = if far(v) || far(u) { "遠く".into() } else { format!("{} の近く", if shape.gaps.iter().any(|g| g.b == v && g.right.is_none()) { told(v) } else { told(u) }) };
                out.endless = Some(format!("{at}の上がり下がりの合計が限りなく増える（数値で確かめました）"));
                return Ok(out);
            }
        }
        out.rest = Some(rest);
    }
    out.runs.sort_by(|p, q| p.0.a.total_cmp(&q.0.a));
    for n in &shape.nodes {
        let v = n.filled();
        let (before, after) = (n.before.or(v), n.after.or(v));
        if let (Some(v), Some(p), Some(q)) = (v, before, after) {
            let scale = v.abs().max(p.abs()).max(q.abs());
            if tiny(v - p, scale) != 0.0 || tiny(q - v, scale) != 0.0 {
                out.jumps.push((n.x, p, v, q));
            }
        }
    }
    Ok(out)
}

/// 分けきれない所（端の近くの限りない振動）の、上がりと下がりの合計。合計が限りなく増えるなら `None`、決められなければ誤り
fn crowded(e: &Expr, var: &str, params: &Params, u: f64, v: f64) -> Result<Option<(f64, f64)>, String> {
    let prog = Program::compile_with(e, &[var], params)?;
    let far = crate::line_set::image::FAR;
    let mid = if u.abs() >= far && v.abs() >= far {
        0.0
    } else if v.abs() >= far {
        u + 1.0
    } else if u.abs() >= far {
        v - 1.0
    } else {
        0.5 * (u + v)
    };
    let (mut up, mut down) = (0.0, 0.0);
    for end in [u, v] {
        let Some((p, q)) = shells(&prog, mid, end)? else { return Ok(None) };
        // 端へ近づく向きなので、左の端では上がりと下がりが入れ替わる
        let (p, q) = if end < mid { (q, p) } else { (p, q) };
        (up, down) = (up + p, down + q);
    }
    Ok(Some((up, down)))
}

/// `mid` から端 `end` へ、幅が半分（無限の端なら 2 倍）ずつの殻に分けて、上がり・下がりを足す
fn shells(prog: &Program, mid: f64, end: f64) -> Result<Option<(f64, f64)>, String> {
    let far = end.abs() >= crate::line_set::image::FAR;
    let edge = |k: i32| {
        if far {
            if k == 0 { mid } else { mid + 2.0_f64.powi(k - 1).copysign(end) }
        } else {
            end + (mid - end) * 0.5_f64.powi(k)
        }
    };
    let mut list: Vec<(f64, f64)> = Vec::new();
    for k in 0..16 {
        let Some(s) = swing(prog, edge(k), edge(k + 1)) else { break };
        list.push(s);
    }
    let sums: Vec<f64> = list.iter().map(|s| s.0 + s.1).collect();
    let n = sums.len();
    let unsettled = || "全変動が有限かを、数値では決められません（上がり下がりが 1 点に集まっています）".to_string();
    if n < 5 {
        return Err(unsettled());
    }
    let total = list.iter().fold((0.0, 0.0), |(a, b), s| (a + s.0, b + s.1));
    let last = sums[n - 1];
    if last <= 1e-13 * (total.0 + total.1) {
        return Ok(Some(total));
    }
    // 続いた何段かの和どうしの比の平均（殻の合計が等比より速く減れば有限、減らなければ ∞）
    let m = (n / 2).min(4);
    let few = |end: usize| -> f64 { sums[end - m..end].iter().sum() };
    let ratio = (few(n) / few(n - m)).powf(1.0 / m as f64);
    if ratio >= 0.985 {
        return Ok(None);
    }
    if ratio > 0.9 {
        return Err(unsettled());
    }
    let tail = 0.5 * last * ratio / (1.0 - ratio);
    Ok(Some((total.0 + tail, total.1 + tail)))
}

/// $[a, b]$ の標本の上がり・下がりの合計（標本を倍にして値が変わらなくなるまで。落ち着かなければ `None`）
fn swing(prog: &Program, a: f64, b: f64) -> Option<(f64, f64)> {
    let mut last: Option<(f64, f64)> = None;
    let mut n = 512;
    while n <= 1 << 18 {
        let xs: Vec<f64> = (0..=n).map(|k| a + (b - a) * k as f64 / n as f64).collect();
        let mut out = vec![f64::NAN; xs.len()];
        prog.eval_batch_real(&[&xs], &mut out);
        out.retain(|v| v.is_finite());
        let s = out.windows(2).fold((0.0, 0.0), |(u, d), w| if w[1] > w[0] { (u + w[1] - w[0], d) } else { (u, d + w[0] - w[1]) });
        if let Some(l) = last {
            let (old, new) = (l.0 + l.1, s.0 + s.1);
            if (new - old).abs() <= 1e-5 * new.max(1e-300) || new < 1e-300 {
                return Some(s);
            }
        }
        last = Some(s);
        n *= 2;
    }
    None
}

/// 変動の引数: 関数の式・動く文字・端の式と値
struct Range {
    f: Expr,
    var: String,
    a: Expr,
    b: Expr,
}

fn range_of(x: &mut Expander, args: &[Expr]) -> Result<Range, String> {
    let [f, a, b] = args else { return Err("変動は、V_a^b(f)・P_a^b(f)・N_a^b(f) の形で書いてください".into()) };
    let var = moving(x, f);
    Ok(Range { f: applied(x, f, &var), var, a: a.clone(), b: b.clone() })
}

/// 端の値（$a \le b$。±∞ もよい）
fn ordered(x: &mut Expander, r: &Range, word: &str) -> Result<Option<(f64, f64)>, String> {
    let (Some(a), Some(b)) = (constant(x, &r.a)?, constant(x, &r.b)?) else { return Ok(None) };
    if a > b {
        return Err(format!("{word}の区間は、小さいほうの端を下に書いてください（{} > {}）", told(a), told(b)));
    }
    Ok(Some((a, b)))
}

fn varied(x: &mut Expander, args: &[Expr], side: Side) -> Result<Val, String> {
    let r = range_of(x, args)?;
    match ordered(x, &r, side.word())? {
        Some(ends) => variation_value(x, &r, side, ends).map(Outcome::val),
        None => variation_curve(x, &r, side).map(Val::S),
    }
}

/// 無限の端は、数直線の計算の端に置き換える
fn near_ends((a, b): (f64, f64)) -> (f64, f64) {
    let far = crate::line_set::image::FAR;
    (a.max(-far), b.min(far))
}

fn variation_value(x: &mut Expander, r: &Range, side: Side, ends: (f64, f64)) -> Result<Outcome, String> {
    let word = side.word();
    if ends.0 == ends.1 {
        return Ok(Outcome { value: 0.0, form: Some(num(0.0)), notes: vec!["区間の長さが 0".into()] });
    }
    let (a, b) = near_ends(ends);
    let p = path(x, &r.f, &r.var, a, b)?;
    if let Some(why) = &p.endless {
        // 正・負の変動も、f が有界なら両方 ∞（差は f(b) − f(a)）
        if side != Side::Both && why.contains("有界でない") {
            return Err(format!("{word}は、f が有界でないので、まだ決められません（全変動は ∞）"));
        }
        return Ok(Outcome { value: INF, form: None, notes: vec![format!("{word}は ∞（有界変動でない。{why}）")] });
    }
    let value = p.total(side);
    // 標本で足した値は、確かな 6 桁だけ
    let value = if p.rest.is_some() { short(value).parse().unwrap_or(value) } else { value };
    let mut notes = Vec::new();
    if p.sampled {
        notes.push(format!("有界変動（{word}は有限。数値で確かめました）"));
    } else {
        let (u, d) = (p.total(Side::Up), p.total(Side::Down));
        notes.push(match side {
            Side::Both => format!("有界変動（上がり {} + 下がり {}）", told(u), told(d)),
            _ => format!("全変動 {} のうち、{}の分", told(u + d), if side == Side::Up { "上がり" } else { "下がり" }),
        });
    }
    if !p.jumps.is_empty() {
        notes.push(format!("跳び {} 個の大きさを足した", p.jumps.len()));
    }
    Ok(Outcome { value, form: variation_form(&p, r, side, ends), notes })
}

/// 点の座標の式（端は書いた形、間の点は短い小数で書けるときだけ）
fn place(v: f64, (a, b): (f64, f64), (ea, eb): (&Expr, &Expr)) -> Option<Expr> {
    if v == a { Some(ea.clone()) } else if v == b { Some(eb.clone()) } else { exactly(v) }
}

/// 変動の値になる式: 山と谷が書ける点なら $\sum|f(x_k)-f(x_{k-1})|$、書けなければ $\int|f'|$ と跳びの大きさ
fn variation_form(p: &Path, r: &Range, side: Side, ends: (f64, f64)) -> Option<Expr> {
    if p.rest.is_some() || p.sampled {
        return None;
    }
    let put_at = |e: &Expr, v: f64| -> Option<Expr> {
        let at = place(v, ends, (&r.a, &r.b))?;
        // その点で式の値があるときだけ
        let s = Program::compile_with(&put(e, &r.var, &num(v)), &[], &crate::expand::sliders()).ok()?;
        let mut out = [f64::NAN];
        s.eval_batch_real(&[], &mut out);
        out[0].is_finite().then(|| put(e, &r.var, &at))
    };
    let mut items = Vec::new();
    // 続いた区間は、式が同じならまとめて ∫ にする
    let mut k = 0;
    while k < p.runs.len() {
        let e = &p.runs[k].1;
        let end = k + p.runs[k..].windows(2).take_while(|w| w[1].1 == *e && w[0].0.b == w[1].0.a).count();
        let direct: Option<Vec<Expr>> = p.runs[k..=end]
            .iter()
            .filter(|(n, _)| side.of(n.to - n.from) != 0.0)
            .map(|(n, e)| {
                let (from, to) = (put_at(e, n.a)?, put_at(e, n.b)?);
                Some(if n.to > n.from { crate::diff::sub(to, from) } else { crate::diff::sub(from, to) })
            })
            .collect();
        match direct {
            Some(v) => items.extend(v),
            None => {
                let (a, b) = (place(p.runs[k].0.a, ends, (&r.a, &r.b))?, place(p.runs[end].0.b, ends, (&r.a, &r.b))?);
                let d = crate::diff::diff(e, &r.var).ok()?;
                let size = int(&r.var, a.clone(), b.clone(), call(Func::Abs, vec![d.clone()]));
                items.push(match side {
                    Side::Both => size,
                    _ => {
                        let net = int(&r.var, a, b, d);
                        let both = if side == Side::Up { crate::diff::add(size, net) } else { crate::diff::sub(size, net) };
                        crate::diff::div(both, num(2.0))
                    }
                });
            }
        }
        k = end + 1;
    }
    for j in &p.jumps {
        items.push(exactly(side.of(j.2 - j.1) + side.of(j.3 - j.2))?);
    }
    Some(sum(items))
}

/// 曲線 $y = V_a^x(f)$（$x \ge a$ だけ）の式
fn variation_curve(x: &mut Expander, r: &Range, side: Side) -> Result<Expr, String> {
    let word = side.word();
    let Some(a) = constant(x, &r.a)?.filter(|a| a.is_finite()) else { return Err(format!("{word}の曲線の下の端は、数とスライダーで書いてください")) };
    let at = x.scalar(&r.b)?;
    let (_, hi) = seen(x, &[&at])?;
    if hi <= a {
        return Ok(num(f64::NAN));
    }
    let p = path(x, &r.f, &r.var, a, hi)?;
    if let Some(why) = p.endless {
        return Err(format!("{word}の曲線を描けません（{} で ∞。{why}）", span(a, hi)));
    }
    if p.rest.is_some() {
        return Err(format!("{word}の曲線を描けません（上がり下がりが 1 点に集まっています）"));
    }
    add_note(&format!("x ≥ {} の所だけ", told(a)));
    Ok(steps_of(&p, side, &r.var, &at, a))
}

/// 上がり下がりを順に足した、場合分けの式
fn steps_of(p: &Path, side: Side, var: &str, at: &Expr, a: f64) -> Expr {
    let mut args = Vec::new();
    let mut sum = 0.0;
    let minus = |a: Expr, b: Expr| crate::diff::sub(a, b);
    let jump = |v: f64| p.jumps.iter().find(|j| j.0 == v);
    for (r, e) in &p.runs {
        // 区間の左の端の点
        let (before, after) = jump(r.a).map_or((0.0, 0.0), |j| (side.of(j.2 - j.1), side.of(j.3 - j.2)));
        sum += before;
        let node = Expr::Neg(Box::new(call(Func::Abs, vec![minus(at.clone(), num(r.a))])));
        args.extend([num(1.0), num(0.0), node, num(sum)]);
        sum += after;
        // 区間の中（右の端は、次の点の場合が先に決めるように、開いた不等号）
        let grown = minus(put(e, var, at), num(r.from));
        let part = match (side, r.to >= r.from) {
            (Side::Both, true) | (Side::Up, true) => grown,
            (Side::Both, false) | (Side::Down, false) => crate::diff::neg(grown),
            _ => num(0.0),
        };
        args.extend([num(2.0), num(3.0), minus(at.clone(), num(r.a)), minus(num(r.b), at.clone()), crate::diff::add(num(sum), part)]);
        sum += side.of(r.to - r.from);
    }
    if let Some((last, _)) = p.runs.last() {
        let more = jump(last.b).map_or(0.0, |j| side.of(j.2 - j.1));
        args.extend([num(1.0), num(0.0), minus(at.clone(), num(last.b)), num(sum + more)]);
    }
    if args.is_empty() {
        args.extend([num(1.0), num(0.0), minus(at.clone(), num(a)), num(0.0)]);
    }
    call(Func::Piece, args)
}

// ---------------------------------------------------------------------------
// スティルチェス積分
// ---------------------------------------------------------------------------

/// g の跳び 1 つ
#[derive(Debug, Clone, Copy)]
struct Step {
    x: f64,
    /// 左の跳び $g(x)-g(x-)$・右の跳び $g(x+)-g(x)$
    left: f64,
    right: f64,
}

/// g の形と跳び
struct Weight {
    e: Expr,
    shape: Shape,
    steps: Vec<Step>,
}

fn weight(x: &mut Expander, g: &Expr, var: &str, a: f64, b: f64) -> Result<Weight, String> {
    let g = applied(x, g, var);
    let mut list = parts(x, &g, var, a, b)?;
    if list.len() > 1 && differ(x, &list, var, a, b) != Some(false) {
        return Err("g が有理数と無理数で違う値を取り、どの区間でも限りなく跳ぶので、∫ f dg の値はありません".into());
    }
    let Part { e, shape } = list.swap_remove(0);
    if let Some(&(u, v)) = shape.holes.first() {
        return Err(format!("g の値が {} でありません", span(u, v)));
    }
    if let Some(&(u, v)) = shape.unknown.first() {
        return Err(format!("g の跳びが {} の中に限りなくあり、∫ f dg をまだ計算できません", span(u, v)));
    }
    if let Some(g) = shape.gaps.iter().find(|g| [g.left, g.right].iter().any(|v| v.is_some_and(f64::is_infinite))) {
        return Err(format!("g が {} で有界でないので、∫ f dg の値はありません", span(g.a, g.b)));
    }
    let mut steps = Vec::new();
    for n in &shape.nodes {
        let Some(v) = n.filled() else { return Err(format!("g の x = {} での値と極限を、数値では決められません", told(n.x))) };
        if n.v.is_none() {
            add_note(&format!("g は x = {} で値が無いので、極限の値で補った", told(n.x)));
        }
        let size = [n.before, n.after, Some(v)].into_iter().flatten().fold(0.0, |m: f64, v| m.max(v.abs()));
        let d = Step { x: n.x, left: tidy(tiny(v - n.before.unwrap_or(v), size)), right: tidy(tiny(n.after.unwrap_or(v) - v, size)) };
        if d.left != 0.0 || d.right != 0.0 {
            steps.push(d);
        }
    }
    Ok(Weight { e, shape, steps })
}

/// 積分の端: 式と値（小さい順）と、向きが逆だったか
fn oriented(x: &mut Expander, a: &Expr, b: &Expr) -> Result<(Expr, Expr, f64, f64, bool), String> {
    let (Some(p), Some(q)) = (constant(x, a)?, constant(x, b)?) else { return Err("∫ f dg の端は、数とスライダーで書いてください".into()) };
    if !p.is_finite() || !q.is_finite() {
        return Err("∫ f dg の端は、有限の数にしてください".into());
    }
    Ok(if p > q { (b.clone(), a.clone(), q, p, true) } else { (a.clone(), b.clone(), p, q, false) })
}

/// 点 x での、f の値と両側の極限
fn around(shape: &Shape, e: &Expr, var: &str, params: &Params, at: f64) -> Node {
    if let Some(n) = shape.nodes.iter().find(|n| (n.x - at).abs() <= 1e-12 * at.abs().max(1.0)) {
        return *n;
    }
    let v = Some(solver(var, params, at, at).value(e, at).v).filter(|v| v.is_finite());
    Node { x: at, v, before: v, after: v }
}

fn weighted(x: &mut Expander, f: &Expr, g: &Expr, var: &str, a: &Expr, b: &Expr) -> Result<Outcome, String> {
    let (ea, eb, a, b, back) = oriented(x, a, b)?;
    if a == b {
        return Ok(Outcome { value: 0.0, form: Some(num(0.0)), notes: vec!["区間の長さが 0".into()] });
    }
    // カントール関数の増分は、自己相似の式から（文書 41 の CG1）。残りの g は今までどおり
    let (own, whole_f) = (applied(x, g, var), applied(x, f, var));
    if let Some(found) = super::measure::singular_increment(x, &whole_f, &own, var, [&ea, &eb]) {
        let (part, rest) = found?;
        let more = if rest.uses_var(var) { weighted(x, f, &rest, var, &ea, &eb)? } else { Outcome { value: 0.0, form: Some(num(0.0)), notes: Vec::new() } };
        let value = part.value + more.value;
        let form = more.form.filter(|_| part.exact).map(|e| crate::diff::add(part.expr, e)).map(|e| if back { Expr::Neg(Box::new(e)) } else { e });
        return Ok(Outcome { value: if back { -value } else { value }, form, notes: part.notes.into_iter().chain(more.notes).collect() });
    }
    let w = weight(x, g, var, a, b)?;
    let f = applied(x, f, var);
    let list = parts(x, &f, var, a, b)?;
    if let Some(&(u, v)) = list.iter().flat_map(|p| &p.shape.holes).next() {
        return Err(format!("f の値が {} でありません", span(u, v)));
    }
    let still = |g: &Gap| matches!(crate::diff::diff(&g.e, var), Ok(Expr::Num(v)) if v == 0.0);
    if list.len() > 1 && differ(x, &list, var, a, b) != Some(false) {
        // f がどこでも不連続: g が動く所があれば、値は無い
        let clash = w.steps.iter().any(|_| true) || !w.shape.gaps.iter().all(still);
        if clash {
            return Err("値がありません（f は有理数と無理数で違う値を取り、g が動く所で、上の和と下の和が近づきません）".into());
        }
        return Ok(Outcome { value: 0.0, form: Some(num(0.0)), notes: vec!["g が動かないので 0".into()] });
    }
    let mut items = Vec::new();
    let mut notes = Vec::new();
    let mut value = 0.0;
    let mut whole = true;
    for s in &w.steps {
        let n = around(&list[0].shape, &list[0].e, var, x.params, s.x);
        // 端の点の外側の極限は無いので、f の値と同じとみなす
        let Some(v) = n.v else { return Err(format!("値がありません（g が跳ぶ x = {} で、f の値がありません）", told(s.x))) };
        let size = [n.before, n.after, n.v].into_iter().flatten().fold(0.0, |m: f64, v| m.max(v.abs()));
        let broken = |side: Option<f64>, inside: bool| inside && side.is_none_or(|w| tiny(w - v, size) != 0.0);
        let (left, right) = (broken(n.before, s.x > a), broken(n.after, s.x < b));
        if left || right {
            let mut why = format!("値がありません（f と g が、同じ x = {} で跳びます。代表点を跳びのどちら側に取るかで、和が変わります", told(s.x));
            if !(left && s.left != 0.0) && !(right && s.right != 0.0) {
                why.push_str("。跳びの点をいつも分割の点に入れるなら、値が決まります");
            }
            return Err(why + "）");
        }
        let d = s.left + s.right;
        value += v * d;
        match (place(s.x, (a, b), (&ea, &eb)), exactly(d)) {
            (Some(at), Some(d)) => items.push(crate::diff::mul(put(&f, var, &at), d)),
            _ => whole = false,
        }
    }
    let mut parts_failed = false;
    for g in w.shape.gaps.iter().filter(|g| !still(g)) {
        let (ga, gb) = (place(g.a, (a, b), (&ea, &eb)), place(g.b, (a, b), (&ea, &eb)));
        whole &= ga.is_some() && gb.is_some();
        let d = crate::diff::diff(&g.e, var)?;
        let item = int(var, ga.unwrap_or(num(g.a)), gb.unwrap_or(num(g.b)), crate::diff::mul(f.clone(), d));
        match crate::expand::isolated(|| constant(x, &item)) {
            Ok(Some(v)) if v.is_finite() => value += v,
            _ => parts_failed = true,
        }
        items.push(item);
    }
    if parts_failed {
        // 部分積分 ∫ f dg = [f g] − ∫ g df（f がなめらかで、g が連続なとき）
        let smooth = list[0].shape.complete() && list[0].shape.jumps().next().is_none() && w.steps.is_empty();
        let edge = |e: &Expr, at: &Expr| put(e, var, at);
        let (p, q) = (w.shape.nodes.first().and_then(Node::filled), w.shape.nodes.last().and_then(Node::filled));
        let (Some(p), Some(q), true) = (p, q, smooth) else { return Err("∫ f dg の値を、数値では決められません".into()) };
        let (fa, fb) = (constant(x, &edge(&f, &ea))?, constant(x, &edge(&f, &eb))?);
        let d = crate::diff::diff(&list[0].e, var)?;
        let rest = constant(x, &int(var, ea.clone(), eb.clone(), crate::diff::mul(w.e.clone(), d)))?;
        let (Some(fa), Some(fb), Some(rest)) = (fa, fb, rest) else { return Err("∫ f dg の値を、数値では決められません".into()) };
        value = fb * q - fa * p - rest;
        whole = false;
        notes.push("部分積分 ∫ f dg = [f g] − ∫ g df で計算した".into());
    } else {
        let smooth = w.shape.gaps.iter().any(|g| !still(g));
        notes.push(match (smooth, w.steps.len()) {
            (true, 0) => "∫ f g′ dx と同じ".into(),
            (false, 0) => "g が動かないので 0".into(),
            (true, n) => format!("なめらかな所の ∫ f g′ dx と、g の跳び {n} 個の f × 跳びの大きさ"),
            (false, n) => format!("g の跳び {n} 個の f × 跳びの大きさ"),
        });
    }
    notes.extend(outer_jump(x, &own, var, [&ea, &eb]));
    if list[0].shape.bounds() != (Some(true), Some(true)) {
        notes.push("f が有界でないか、決められないので、広義の積分として".into());
    }
    let form = whole.then(|| sum(items)).map(|e| if back { Expr::Neg(Box::new(e)) } else { e });
    Ok(Outcome { value: if back { -value } else { value }, form, notes })
}

/// $\int_a^bf\,dg$ は $[a,b]$ の中での g の動きだけを足す。端で g が範囲の外へも跳んでいれば、集合 $[a,b]$ の上の積分とは違うことを言う（文書 41 の D2）
fn outer_jump(x: &mut Expander, g: &Expr, var: &str, ends: [&Expr; 2]) -> Option<String> {
    let g = crate::expand::isolated(|| x.scalar(g)).ok()?;
    if !super::onesided::jumps(&g, var) {
        return None;
    }
    let mut out = Vec::new();
    for (at, right) in ends.into_iter().zip([false, true]) {
        let outside = super::onesided::at_number(&g, var, at, right, x.params).ok().and_then(|e| super::measure::number(&e, x.params));
        let own = super::onesided::settled(&put(&g, var, at), x.params).and_then(|e| super::measure::number(&e, x.params));
        let (Some(p), Some(q), Some(at)) = (outside, own, super::measure::number(at, x.params)) else { continue };
        let d = if right { p - q } else { q - p };
        if tiny(d, p.abs().max(q.abs())) != 0.0 {
            out.push(format!("x = {} の{}側の跳び {}", told(at), if right { "右" } else { "左" }, told(d)));
        }
    }
    (!out.is_empty()).then(|| format!("∫_a^b では、範囲の外へ出る {} は入らない（入れるなら、∫ の下に集合 [a, b] を書く）", out.join("・")))
}

/// $\overline{\int}f\,dg$・$\underline{\int}f\,dg$（g が増えるとき）
fn weighted_sides(x: &mut Expander, q: &Ask, g: &Expr) -> Result<Outcome, String> {
    let (ea, eb, a, b, back) = oriented(x, &q.a, &q.b)?;
    if a == b {
        return Ok(Outcome { value: 0.0, form: Some(num(0.0)), notes: vec!["区間の長さが 0".into()] });
    }
    let var = &q.var;
    let w = weight(x, g, var, a, b)?;
    let size = 10.0_f64.max(2.0 * a.abs()).max(2.0 * b.abs());
    let mut flat: Vec<bool> = Vec::new();
    for g in &w.shape.gaps {
        let (runs, stuck) = rises(g, var, x.params, size);
        if !stuck.is_empty() {
            return Err("g が増えるかどうかを、数値では決められません".into());
        }
        if runs.iter().any(|r| r.to < r.from) {
            return Err(format!("dg で測る上積分・下積分は、g が増えるときだけです（{} で減ります）", span(g.a, g.b)));
        }
        flat.push(runs.iter().all(|r| r.to == r.from));
    }
    if let Some(s) = w.steps.iter().find(|s| s.left < 0.0 || s.right < 0.0) {
        return Err(format!("dg で測る上積分・下積分は、g が増えるときだけです（x = {} で下がります）", told(s.x)));
    }
    let f = applied(x, &q.f, var);
    let list = parts(x, &f, var, a, b)?;
    if list.iter().any(|p| !p.shape.complete()) {
        return Err("f を連続な区間に分けきれないので、dg で測る上積分・下積分をまだ計算できません".into());
    }
    if list.iter().any(|p| p.shape.bounds() != (Some(true), Some(true))) {
        return Err("dg で測る上積分・下積分は、f が有界なときだけ計算できます".into());
    }
    let bodies = bodies(x, &f, &list, var, a, b);
    // 上と下の両方を求めて、等しいかを言う
    let mut sides = [(0.0, Vec::new(), true), (0.0, Vec::new(), true)];
    for (k, (value, items, whole)) in sides.iter_mut().enumerate() {
        let up = k == 0;
        let body = if up { &bodies.0 } else { &bodies.1 };
        let pick = |v: &[Option<f64>]| v.iter().flatten().copied().reduce(if up { f64::max } else { f64::min });
        for (g, _) in w.shape.gaps.iter().zip(&flat).filter(|(_, flat)| !**flat) {
            let (ga, gb) = (place(g.a, (a, b), (&ea, &eb)), place(g.b, (a, b), (&ea, &eb)));
            *whole &= ga.is_some() && gb.is_some();
            let d = crate::diff::diff(&g.e, var)?;
            let item = int(var, ga.unwrap_or(num(g.a)), gb.unwrap_or(num(g.b)), crate::diff::mul(body.clone(), d));
            *value += constant(x, &item)?.ok_or("dg で測る上積分・下積分の値を計算できません")?;
            items.push(item);
        }
        for s in &w.steps {
            let near: Vec<Node> = list.iter().map(|p| around(&p.shape, &p.e, var, x.params, s.x)).collect();
            let at = |side: fn(&Node) -> Option<f64>| -> Option<f64> { pick(&near.iter().flat_map(|n| [n.v, side(n)]).collect::<Vec<_>>()) };
            for (d, v) in [(s.left, at(|n| n.before)), (s.right, at(|n| n.after))] {
                if d == 0.0 {
                    continue;
                }
                let v = v.ok_or("g が跳ぶ所で、f の値がありません")?;
                *value += v * d;
                match (exactly(v), exactly(d)) {
                    (Some(v), Some(d)) => items.push(crate::diff::mul(v, d)),
                    _ => *whole = false,
                }
            }
        }
    }
    let [(upper, up_items, up_whole), (lower, low_items, low_whole)] = sides;
    let same = tiny(upper - lower, upper.abs().max(lower.abs())) == 0.0;
    let mut notes = vec![if same {
        format!("上積分と下積分が等しい（値 {}）", told(upper))
    } else {
        format!("上積分 {}・下積分 {}、差 {}（∫ f dg の値はありません）", told(upper), told(lower), told(upper - lower))
    }];
    if back {
        notes.push("向きが逆なので、符号を変えた".into());
    }
    let (value, items, whole) = if q.upper { (upper, up_items, up_whole) } else { (lower, low_items, low_whole) };
    let form = whole.then(|| sum(items)).map(|e| if back { Expr::Neg(Box::new(e)) } else { e });
    Ok(Outcome { value: if back { -value } else { value }, form, notes })
}

// ---------------------------------------------------------------------------
// 厳密値の道の入口
// ---------------------------------------------------------------------------

/// 命令 `op`（引数は [変数, 頭の引数…, 中身] か、並べた引数）の値になる、今までの節だけの式。ここの命令でなければ `None`、
/// 厳密な式にできなければ誤り（`exact/convert.rs` から）
pub(crate) fn exact_form(defs: &crate::expand::Defs, params: &Params, op: &str, args: &[Expr]) -> Option<Result<Expr, String>> {
    if !matches!(op, "upint" | "lowint" | "infpart" | "suppart" | "stieltjes" | "variation" | "posvar" | "negvar" | "oscillation") {
        return None;
    }
    let find = |x: &mut Expander| -> Result<Option<Expr>, String> {
        let out = match op {
            "upint" | "lowint" => {
                let q = ask_integral(x, args, op == "upint")?;
                answer(x, &q)?
            }
            "infpart" | "suppart" => {
                let q = ask_partition(x, args, op == "infpart")?;
                answer(x, &q)?
            }
            "stieltjes" => {
                let [Expr::Var(var), a, b, Expr::Tuple(pair)] = args else { return Ok(None) };
                let [f, g] = pair.as_slice() else { return Ok(None) };
                weighted(x, f, g, var, a, b)?
            }
            "oscillation" => {
                let [f, at] = args else { return Ok(None) };
                let v = match set_of(at) {
                    Some(set) => {
                        let r = reach_of(x, f, set)?;
                        // 上限と下限が別々に短い小数で書けるときだけ
                        return Ok(exactly(r.hi).zip(exactly(r.lo)).filter(|_| r.proven).map(|(h, l)| crate::diff::sub(h, l)));
                    }
                    None => match constant(x, at)? {
                        Some(p) => at_point(x, f, p)?.0,
                        None => return Ok(None),
                    },
                };
                return Ok(exactly(v));
            }
            _ => {
                let side = match op {
                    "variation" => Side::Both,
                    "posvar" => Side::Up,
                    _ => Side::Down,
                };
                let r = range_of(x, args)?;
                match ordered(x, &r, side.word())? {
                    Some(ends) => variation_value(x, &r, side, ends)?,
                    None => return Ok(None),
                }
            }
        };
        Ok(out.form)
    };
    let found = crate::expand::isolated(|| find(&mut Expander::new(defs, params)));
    Some(found.and_then(|f| f.ok_or_else(|| "この値の厳密な式は、まだ作れません".into())))
}
