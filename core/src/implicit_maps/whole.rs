//! 値が整数の写像（文書 36 の RG5）: $d\mid a\land d\mid b\land\forall e\in\mathbb N(\dots\Rightarrow e\le d)$ のような条件を、引数の値ごとに全部調べて解く。
//!
//! - 値も、中の ∀・∃ の文字も、条件から出る範囲（[`Rule::bounds`]。割り切る数は割られる数以下・1 次の不等式）が有限なら、その中の整数の全部を調べる。
//!   範囲が片側に限りないときは、見つけた値を中の ∀ の文字に入れて、残りの範囲を狭める（いちばん小さい公倍数など）
//! - 真偽は 3 通り（真・偽・分からない）。調べ切れなければ値を出さない
//! - 定義の行は `g(a,b)=@condint(番号,a,b)`（[`crate::functions::Func::CondInt`]）。条件は [`RULES`] に番号で覚える

use std::sync::{Arc, Mutex};

use super::{say, Answer, Map};
use crate::eval::Params;
use crate::functions::Func;
use crate::judge;
use crate::parser::{BinOp, Constant, Expr, Formula, Rel, SetE};

/// 命令の名前
pub(crate) const NAME: &str = "condint";
/// 1 つの値を求めるのに、条件を見る回数
const WORK: i64 = 4_000_000;
/// 見本の引数 1 組に使う回数
const SAMPLE_WORK: i64 = 60_000;
/// 限りない側へ探す整数の数
const FAR: f64 = 100_000.0;
/// 見せる値の数
const SHOWN: usize = 6;

/// 条件（展開したもの）
#[derive(Debug, PartialEq)]
pub(crate) struct Rule {
    args: Vec<String>,
    value: String,
    cond: Formula,
}

static RULES: Mutex<Vec<(u64, Arc<Rule>)>> = Mutex::new(Vec::new());

/// 引数を決めたときの値
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Values {
    /// これで全部
    All(Vec<f64>),
    /// 2 つ以上ある（全部とは限らない）
    Several(Vec<f64>),
    /// 調べ切れない
    Unknown,
}

/// 整数の値を求める条件か: 「かつ」の外側に $y\in\mathbb N$・$y\in\mathbb Z$ があるか、y の割り切りがある
pub(super) fn wanted(f: &Formula, y: &str) -> bool {
    match f {
        Formula::And(v) => v.iter().any(|g| wanted(g, y)),
        Formula::Or(v) => !v.is_empty() && v.iter().all(|g| wanted(g, y) || zero(g, y)),
        Formula::In(Expr::Var(v), SetE::Numbers('ℕ' | 'ℤ')) => v == y,
        Formula::Chain(c) => c.rels == [Rel::Eq] && c.exprs.iter().any(|e| matches!(e, Expr::Call(Func::Mod, args) if args.iter().any(|a| a.uses_var(y)))),
        _ => false,
    }
}

/// $d\mid a$ の、$d=0\land a=0$ の側か
fn zero(f: &Formula, y: &str) -> bool {
    let nothing = |f: &Formula| matches!(f, Formula::Not(g) if matches!(&**g, Formula::Ne(_, Expr::Num(z)) if *z == 0.0));
    matches!(f, Formula::And(v) if v.iter().all(nothing) && v.iter().any(|g| { let mut n = Vec::new(); g.collect_vars(&mut n); n.iter().any(|v| v == y) }))
}

/// 整数だけを取る引数か（割り切り・$\mathbb N$・$\mathbb Z$ に出る）
fn whole(f: &Formula, a: &str) -> bool {
    match f {
        Formula::And(v) | Formula::Or(v) => v.iter().any(|g| whole(g, a)),
        Formula::Implies(p, q) | Formula::Iff(p, q) => whole(p, a) || whole(q, a),
        Formula::Not(g) => whole(g, a),
        Formula::Quant { body, .. } => whole(body, a),
        _ => wanted(f, a),
    }
}

/// 番号 `id` の条件の値（ちょうど 1 つでなければ NaN）
pub(crate) fn value(x: &[f64]) -> f64 {
    let rule = RULES.lock().ok().and_then(|r| r.iter().find(|r| r.0 as f64 == x[0]).map(|r| r.1.clone()));
    match rule.filter(|r| r.args.len() + 1 == x.len()).map(|r| r.solve(&x[1..])) {
        Some(Values::All(v)) if v.len() == 1 => v[0],
        _ => f64::NAN,
    }
}

/// 条件を覚えて、番号を返す
fn remember(rule: &Arc<Rule>) -> u64 {
    let n = format!("{rule:?}").bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)) % 1_000_000_000_000;
    if let Ok(mut r) = RULES.lock() {
        if !r.iter().any(|x| x.0 == n) {
            if r.len() >= 512 {
                r.remove(0);
            }
            r.push((n, rule.clone()));
        }
    }
    n
}

/// 名前の集合と、自分で決めた関数を開いた条件
fn opened(f: &Formula, params: &Params) -> Formula {
    let of = |s: &SetE| if let SetE::Named(n) = s { crate::expand::set_def(n).unwrap_or(s.clone()) } else { s.clone() };
    let go = |g: &Formula| Box::new(opened(g, params));
    let all = |v: &[Formula]| v.iter().map(|g| opened(g, params)).collect();
    match f {
        Formula::And(v) => Formula::And(all(v)),
        Formula::Or(v) => Formula::Or(all(v)),
        Formula::Not(a) => Formula::Not(go(a)),
        Formula::Implies(a, b) => Formula::Implies(go(a), go(b)),
        Formula::Iff(a, b) => Formula::Iff(go(a), go(b)),
        Formula::In(e, s) => Formula::In(e.clone(), of(s)),
        Formula::Quant { exists, var, range, body } => Formula::Quant { exists: *exists, var: var.clone(), range: range.as_ref().map(|s| Box::new(of(s))), body: go(body) },
        _ => f.rewrite_exprs(&|e| matches!(e, Expr::Apply { .. }).then(|| crate::expand::expand(e, params).ok()).flatten()),
    }
}

/// 写像の答え
pub(super) fn answer(map: &Map, f: &Formula, params: &Params) -> Answer {
    let cond = opened(f, params);
    let mut names = Vec::new();
    cond.collect_vars(&mut names);
    names.retain(|n| params.contains_key(n) && *n != map.value && !map.args.contains(n));
    let args: Vec<String> = map.args.iter().chain(&names).cloned().collect();
    let rule = Arc::new(Rule { args: args.clone(), value: map.value.clone(), cond });
    let id = remember(&rule);
    let written = |v: &[String]| v.iter().map(|a| crate::views::written(a)).collect::<Vec<_>>().join(",");
    let definition = format!("{}({})=@{NAME}({id},{})", crate::views::written(&map.name), written(&map.args), written(&args));

    // 見本の引数: 整数の引数は 1 から、ほかは 0.5 刻み
    let ints: Vec<bool> = map.args.iter().map(|a| whole(f, a)).collect();
    let most = [60, 12, 5][map.args.len().min(3) - 1];
    let list = |k: usize| -> Vec<f64> { if ints[k] { (1..=most).map(f64::from).collect() } else { (-(most / 2)..=most / 2).map(|k| 0.5 * f64::from(k)).collect() } };
    let tuples = (0..map.args.len()).fold(vec![Vec::new()], |rows: Vec<Vec<f64>>, k| rows.into_iter().flat_map(|r| list(k).into_iter().map(move |v| [r.clone(), vec![v]].concat())).collect());
    let sliders: Vec<f64> = names.iter().map(|n| params[n].re).collect();
    let (mut many, mut none, mut unknown) = (None, None, false);
    for t in &tuples {
        match rule.solve_within(&[t.clone(), sliders.clone()].concat(), SAMPLE_WORK) {
            Values::All(v) if v.len() == 1 => {}
            Values::All(v) if v.is_empty() => none = none.or_else(|| Some(t.clone())),
            Values::All(v) | Values::Several(v) => {
                many = Some((t.clone(), v));
                break;
            }
            Values::Unknown => unknown = true,
        }
    }
    // 見本が全部 1 つなら、全部の引数でもそうかを文の判定に聞く
    let sure = many.is_none() && none.is_none() && !unknown && {
        let quant = |exists: bool, v: &str, range: Option<char>, body: Formula| Formula::Quant { exists, var: v.into(), range: range.map(|c| Box::new(SetE::Numbers(c))), body: Box::new(body) };
        let all = |body: Formula| map.args.iter().zip(&ints).rev().fold(body, |b, (a, i)| quant(false, a, i.then_some('ℕ'), b));
        let (a, b) = (format!("{}′", map.value), format!("{}″", map.value));
        let at = |n: &str| crate::logic::substitute(f, &|v| (v == map.value).then(|| Expr::Var(n.into())));
        let same = Formula::Implies(Box::new(Formula::And(vec![at(&a), at(&b)])), Box::new(super::text::chain(Expr::Var(a.clone()), Rel::Eq, Expr::Var(b.clone()))));
        judge::holds(&all(quant(false, &a, Some('ℤ'), quant(false, &b, Some('ℤ'), same))), params) == Some(true)
            && judge::holds(&all(quant(true, &map.value, Some('ℤ'), f.clone())), params) == Some(true)
    };
    let span = map.args.iter().zip(&ints).enumerate().map(|(k, (a, _))| {
        let v = list(k);
        format!("{} ≤ {} ≤ {}", v[0], crate::expand::screen_name(a), v[v.len() - 1])
    });
    say::whole(map, definition, say::Checked { count: tuples.len(), span: span.collect::<Vec<_>>().join("、"), ints: ints.iter().all(|i| *i), sure, many, none, unknown })
}

/// 定義の行の写像を、引数の値で解く（2 つ以上ある・無いと言うため）
pub(super) fn solve(definition: &str, x: &[f64]) -> Option<Values> {
    let (_, rest) = definition.split_once(&format!("@{NAME}("))?;
    let id: u64 = rest.split(',').next()?.parse().ok()?;
    let rule = RULES.lock().ok()?.iter().find(|r| r.0 == id)?.1.clone();
    (rule.args.len() == x.len()).then(|| rule.solve(x))
}

type Env = Vec<(String, f64)>;

/// 計算の途中の、残りの仕事と、中の ∀ の文字に入れてみる値
struct Job {
    left: i64,
    hints: Vec<f64>,
}

const EVERY: (f64, f64) = (f64::NEG_INFINITY, f64::INFINITY);
const NEVER: (f64, f64) = (f64::INFINITY, f64::NEG_INFINITY);

fn both(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    (a.0.max(b.0), a.1.min(b.1))
}

fn either(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    if a.0 > a.1 {
        b
    } else if b.0 > b.1 {
        a
    } else {
        (a.0.min(b.0), a.1.max(b.1))
    }
}

impl Rule {
    fn solve(&self, x: &[f64]) -> Values {
        self.solve_within(x, WORK)
    }

    fn solve_within(&self, x: &[f64], work: i64) -> Values {
        if x.iter().any(|v| !v.is_finite() || v.abs() > 9e15) {
            return Values::Unknown;
        }
        let mut env: Env = self.args.iter().cloned().zip(x.iter().copied()).collect();
        let mut job = Job { left: work, hints: Vec::new() };
        let mut range = bounds(&self.cond, &self.value, true, &mut env, &mut job);
        let mut found = Vec::new();
        let mut stuck = false;
        let mut at = Walk::new(range);
        while let Some(v) = at.next(range) {
            if v.abs() > FAR && (range.0.is_infinite() || range.1.is_infinite()) || job.left < 0 {
                stuck = true;
                break;
            }
            env.push((self.value.clone(), v));
            let t = truth(&self.cond, &mut env, &mut job);
            env.pop();
            match t {
                Some(true) => {
                    found.push(v);
                    if found.len() >= SHOWN {
                        found.sort_by(f64::total_cmp);
                        return Values::Several(found);
                    }
                    job.hints = found.clone();
                    range = both(range, bounds(&self.cond, &self.value, true, &mut env, &mut job));
                }
                Some(false) => {}
                None => stuck = true,
            }
        }
        found.sort_by(f64::total_cmp);
        match (stuck, found.len()) {
            (false, _) => Values::All(found),
            (true, n) if n > 1 => Values::Several(found),
            _ => Values::Unknown,
        }
    }
}

/// 範囲の中の整数を、近い端から（どちらも限りなければ 0 から外へ）
struct Walk {
    k: f64,
    way: i8,
}

impl Walk {
    fn new(r: (f64, f64)) -> Walk {
        if r.0.is_finite() {
            Walk { k: r.0.ceil(), way: 1 }
        } else if r.1.is_finite() {
            Walk { k: r.1.floor(), way: -1 }
        } else {
            Walk { k: 0.0, way: 0 }
        }
    }

    fn next(&mut self, r: (f64, f64)) -> Option<f64> {
        if self.way != 0 {
            let v = self.k;
            self.k += f64::from(self.way);
            return (r.0 <= v && v <= r.1).then_some(v);
        }
        // 0, 1, −1, 2, −2, …（途中で範囲が狭まれば、外は飛ばす）
        loop {
            let n = self.k;
            self.k += 1.0;
            let v = if n % 2.0 == 1.0 { (n + 1.0) / 2.0 } else { -n / 2.0 };
            if r.0 <= v && v <= r.1 {
                return Some(v + 0.0);
            }
            if v > r.1.max(-r.0) || -v > r.1.max(-r.0) || r.0 > r.1 {
                return None;
            }
        }
    }
}

/// 式の値（決まらなければ None）
fn number(e: &Expr, env: &Env) -> Option<f64> {
    let v = match e {
        Expr::Num(v) => *v,
        Expr::Const(Constant::Pi) => std::f64::consts::PI,
        Expr::Const(Constant::E) => std::f64::consts::E,
        Expr::Var(n) => env.iter().rev().find(|x| x.0 == *n)?.1,
        Expr::Neg(a) => -number(a, env)?,
        Expr::Bin(op, a, b) => {
            let (a, b) = (number(a, env)?, number(b, env)?);
            match op {
                BinOp::Add => a + b,
                BinOp::Sub => a - b,
                BinOp::Mul => a * b,
                BinOp::Div => a / b,
                BinOp::Pow => a.powf(b),
            }
        }
        Expr::Call(f, args) => {
            let v: Vec<num_complex::Complex64> = args.iter().map(|a| Some(num_complex::Complex64::new(number(a, env)?, 0.0))).collect::<Option<_>>()?;
            crate::eval::as_real(f.call(&v))
        }
        _ => return None,
    };
    (v.is_finite() && v.abs() <= 9e15).then_some(v)
}

fn compare(a: f64, r: Rel, b: f64) -> bool {
    match r {
        Rel::Eq => a == b,
        Rel::Lt => a < b,
        Rel::Le => a <= b,
        Rel::Gt => a > b,
        Rel::Ge => a >= b,
    }
}

/// 条件の真偽（決められなければ None）
fn truth(f: &Formula, env: &mut Env, job: &mut Job) -> Option<bool> {
    job.left -= 1;
    if job.left < 0 {
        return None;
    }
    match f {
        Formula::True => Some(true),
        Formula::False => Some(false),
        Formula::Chain(c) => {
            let v: Vec<Option<f64>> = c.exprs.iter().map(|e| number(e, env)).collect();
            let mut out = Some(true);
            for (k, r) in c.rels.iter().enumerate() {
                match (v[k], v[k + 1]) {
                    (Some(a), Some(b)) if !compare(a, *r, b) => return Some(false),
                    (Some(_), Some(_)) => {}
                    _ => out = None,
                }
            }
            out
        }
        Formula::Ne(a, b) => Some(number(a, env)? != number(b, env)?),
        Formula::Not(a) => truth(a, env, job).map(|t| !t),
        Formula::And(v) | Formula::Or(v) => {
            let all = matches!(f, Formula::And(_));
            let mut out = Some(all);
            for g in v {
                match truth(g, env, job) {
                    Some(t) if t != all => return Some(t),
                    None => out = None,
                    _ => {}
                }
            }
            out
        }
        Formula::Implies(a, b) => match truth(a, env, job) {
            Some(false) => Some(true),
            Some(true) => truth(b, env, job),
            None => truth(b, env, job).filter(|t| *t),
        },
        Formula::Iff(a, b) => Some(truth(a, env, job)? == truth(b, env, job)?),
        Formula::Xor(a, b) => Some(truth(a, env, job)? != truth(b, env, job)?),
        Formula::In(e, s) => {
            let v = number(e, env)?;
            inside(v, s, env)
        }
        Formula::Quant { exists, var, range, body } => {
            let whole = match range.as_deref()? {
                SetE::Numbers('ℕ') => (1.0, f64::INFINITY),
                SetE::Numbers('ℤ') => EVERY,
                SetE::Finite(items) => {
                    let mut out = Some(!exists);
                    for e in items {
                        let v = number(e, env)?;
                        env.push((var.clone(), v));
                        let t = truth(body, env, job);
                        env.pop();
                        match t {
                            Some(t) if t == *exists => return Some(t),
                            None => out = None,
                            _ => {}
                        }
                    }
                    return out;
                }
                _ => return None,
            };
            // ∃ は中身が真、∀ は中身が偽になる所だけを探す。中の文字は、外の同じ名前を隠す
            let mut inner: Env = env.iter().filter(|x| x.0 != *var).cloned().collect();
            let r = both(whole, bounds(body, var, *exists, &mut inner, job));
            let mut out = Some(!exists);
            let mut walk = Walk::new(r);
            while let Some(v) = walk.next(r) {
                if job.left < 0 || v.abs() > FAR && (r.0.is_infinite() || r.1.is_infinite()) {
                    return None;
                }
                inner.push((var.clone(), v));
                let t = truth(body, &mut inner, job);
                inner.pop();
                match t {
                    Some(t) if t == *exists => return Some(t),
                    None => out = None,
                    _ => {}
                }
            }
            out
        }
        _ => None,
    }
}

fn inside(v: f64, s: &SetE, env: &Env) -> Option<bool> {
    Some(match s {
        SetE::Numbers('ℕ') => v.fract() == 0.0 && v >= 1.0,
        SetE::Numbers('ℤ') => v.fract() == 0.0,
        SetE::Numbers('ℝ') => true,
        SetE::Finite(items) => {
            let all: Vec<f64> = items.iter().map(|e| number(e, env)).collect::<Option<_>>()?;
            all.contains(&v)
        }
        SetE::Interval { lo, hi, lo_open, hi_open } => {
            let end = |e: &Expr| if let Some(s) = e.infinity_sign() { Some(f64::from(s) * f64::INFINITY) } else { number(e, env) };
            let (a, b) = (end(lo)?, end(hi)?);
            (if *lo_open { a < v } else { a <= v }) && if *hi_open { v < b } else { v <= b }
        }
        _ => return None,
    })
}

/// 条件が `want` になる $x$（名前 `x`）の、いる範囲（外にあれば `want` にならない。広めでよい）
fn bounds(f: &Formula, x: &str, want: bool, env: &mut Env, job: &mut Job) -> (f64, f64) {
    job.left -= 1;
    let constant = |t: bool| if t == want { EVERY } else { NEVER };
    match f {
        Formula::True => constant(true),
        Formula::False => constant(false),
        Formula::Not(a) => bounds(a, x, !want, env, job),
        Formula::And(v) | Formula::Or(v) => {
            let narrow = matches!(f, Formula::And(_)) == want;
            v.iter().fold(if narrow { EVERY } else { NEVER }, |r, g| {
                let b = bounds(g, x, want, env, job);
                if narrow { both(r, b) } else { either(r, b) }
            })
        }
        Formula::Implies(a, b) => {
            let (p, q) = (bounds(a, x, !want, env, job), bounds(b, x, want, env, job));
            if want { either(p, q) } else { both(p, q) }
        }
        Formula::Chain(c) => {
            let pairs = c.rels.iter().enumerate().map(|(k, r)| pair(&c.exprs[k], *r, &c.exprs[k + 1], x, want, env));
            if want { pairs.fold(EVERY, both) } else { pairs.fold(NEVER, either) }
        }
        Formula::Ne(a, b) => pair(a, Rel::Eq, b, x, !want, env),
        Formula::In(Expr::Var(v), s) if v == x && want => match s {
            SetE::Numbers('ℕ') => (1.0, f64::INFINITY),
            SetE::Finite(items) => items.iter().map(|e| number(e, env)).collect::<Option<Vec<_>>>().map_or(EVERY, |v| v.into_iter().fold(NEVER, |r, v| (r.0.min(v), r.1.max(v)))),
            SetE::Interval { lo, hi, .. } => (number(lo, env).unwrap_or(f64::NEG_INFINITY), number(hi, env).unwrap_or(f64::INFINITY)),
            _ => EVERY,
        },
        // x によらない ∃・∀ は、その真偽だけ
        Formula::Quant { .. } if !mentions(f, x) => truth(f, env, job).map_or(EVERY, constant),
        // ∀e: 見つけた値を e に入れた条件も成り立つ
        Formula::Quant { exists, var, range, body } if *exists != want && var != x => {
            let mut r = EVERY;
            for h in job.hints.clone() {
                if range.as_deref().is_some_and(|s| inside(h, s, env) != Some(true)) {
                    continue;
                }
                env.push((var.clone(), h));
                r = both(r, bounds(body, x, want, env, job));
                env.pop();
            }
            r
        }
        _ => EVERY,
    }
}

/// 大小・等しい 1 つから出る範囲
fn pair(a: &Expr, r: Rel, b: &Expr, x: &str, want: bool, env: &Env) -> (f64, f64) {
    // d ∣ n（n ≠ 0）なら |d| ≤ |n|
    if let (Expr::Call(Func::Mod, args), Rel::Eq, true, Expr::Num(z)) = (a, r, want, b) {
        if let ([n, Expr::Var(d)], true) = (args.as_slice(), *z == 0.0) {
            if let (true, Some(n)) = (d == x, number(n, env).filter(|n| *n != 0.0)) {
                return (-n.abs(), n.abs());
            }
        }
    }
    let d = Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()));
    let Some(p) = polynomial(&d, x, env) else { return EVERY };
    let (k, c) = (p.get(1).copied().unwrap_or(0.0), p[0]);
    if p.len() > 2 {
        // 根は全部 |x| ≤ R の中にある（コーシーの評価）。その外では、いちばん高い次数の項の符号
        let top = p[p.len() - 1];
        let reach = 1.0 + p[..p.len() - 1].iter().fold(0.0f64, |m, c| m.max((c / top).abs()));
        // その側で、比べた答えが want でなければ、その側は R まで
        let outside = |right: bool| {
            let sign = if right || p.len() % 2 == 1 { top.signum() } else { -top.signum() };
            compare(sign, r, 0.0) == want
        };
        return (if outside(false) { f64::NEG_INFINITY } else { -reach }, if outside(true) { f64::INFINITY } else { reach });
    }
    if k == 0.0 {
        return if compare(c, r, 0.0) == want { EVERY } else { NEVER };
    }
    let end = -c / k;
    // 端は丸めの分だけ広く
    let slack = 1e-9 * (1.0 + end.abs());
    let (down, up) = ((f64::NEG_INFINITY, end + slack), (end - slack, f64::INFINITY));
    match (r, want) {
        (Rel::Eq, true) => (end - slack, end + slack),
        (Rel::Eq, false) => EVERY,
        (Rel::Lt | Rel::Le, true) | (Rel::Gt | Rel::Ge, false) => if k > 0.0 { down } else { up },
        _ => if k > 0.0 { up } else { down },
    }
}

fn mentions(f: &Formula, x: &str) -> bool {
    let mut names = Vec::new();
    f.collect_vars(&mut names);
    names.iter().any(|n| n == x)
}

/// 式を、x の多項式と見たときの係数（低い次数から。頭は 0 でない。8 次まで）
fn polynomial(e: &Expr, x: &str, env: &Env) -> Option<Vec<f64>> {
    if !e.uses_var(x) {
        return number(e, env).map(|c| vec![c]);
    }
    let trim = |mut v: Vec<f64>| {
        while v.len() > 1 && v.last() == Some(&0.0) {
            v.pop();
        }
        v
    };
    let times = |p: &[f64], q: &[f64]| {
        let mut out = vec![0.0; p.len() + q.len() - 1];
        for (i, a) in p.iter().enumerate() {
            for (j, b) in q.iter().enumerate() {
                out[i + j] += a * b;
            }
        }
        out
    };
    let out = match e {
        Expr::Var(_) => vec![0.0, 1.0],
        Expr::Neg(a) => polynomial(a, x, env)?.into_iter().map(|c| -c).collect(),
        Expr::Bin(op, a, b) => {
            let p = polynomial(a, x, env)?;
            let q = polynomial(b, x, env)?;
            match op {
                BinOp::Add | BinOp::Sub => {
                    let s = if *op == BinOp::Add { 1.0 } else { -1.0 };
                    (0..p.len().max(q.len())).map(|k| p.get(k).unwrap_or(&0.0) + s * q.get(k).unwrap_or(&0.0)).collect()
                }
                BinOp::Mul => times(&p, &q),
                BinOp::Div if q.len() == 1 && q[0] != 0.0 => p.iter().map(|c| c / q[0]).collect(),
                BinOp::Pow if q.len() == 1 && q[0].fract() == 0.0 && (0.0..=8.0).contains(&q[0]) => (0..q[0] as usize).fold(vec![1.0], |r, _| times(&r, &p)),
                _ => return None,
            }
        }
        _ => return None,
    };
    Some(trim(out)).filter(|v| v.len() <= 9 && v.iter().all(|c| c.is_finite()))
}
