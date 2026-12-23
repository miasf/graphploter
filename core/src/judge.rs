//! 文を調べる芯（文書 31 の LF1・LF2）: ∀・∃・∃! の入った、座標の無い行が、真か偽かを答える。
//!
//! 1. [`build`]: 論理式を、多項式の条件と量化の木にする（$\lvert\ \rvert$・分数・根号は正確に、$\sin$ などは成り立つ不等式で囲む）
//! 2. [`eval`]・[`algebra`]: 量化を内側から、式の計算だけで消す。強めた条件が真なら真、弱めた条件が偽なら偽
//! 3. それで決まらなければ、量化の変数に数を入れてみる（∀ が 1 つでも崩れれば偽、∃ が 1 つでも当たれば真）。数を入れた文も 1・2 で正確に調べる
//!
//! どれでも決まらなければ「決められない」と答える。見本の点だけで「真」とは言わない。

pub(crate) mod algebra;
mod build;
mod eval;
mod simplify;

pub(crate) use build::POWER_SET;

use crate::equation::Plot;
use crate::eval::Params;
use crate::exact::num::{Int, Rat};
use crate::parser::{BinOp, Expr, Formula, SetE};
use algebra::{Cond, Sample};
use build::{Builder, Kind, No, F};

/// 1 回の計算の仕事の量（原子の項の数）
const WORK: i64 = 1_500_000;
/// 軽い調べ方（絞った不等式・端の整数だけ）の仕事の量
const QUICK_WORK: i64 = 150_000;
/// 数を入れて調べるときの、1 回と全部の仕事の量
const TRY_WORK: i64 = 60_000;
const TRY_TOTAL: i64 = 3_000_000;

/// 答え
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Answer {
    /// 真か偽か（正確）と、例・反例（名前と値）
    Known(bool, Vec<(String, String)>),
    /// 決められない。`tried` は、数を入れて確かめた個数（全部成り立った ∀ の文だけ）
    Open { tried: usize },
}

/// ∀・∃ の行（座標を使わないもの）の答え。受けない行は None（今までの道で）
pub(crate) fn statement_row(source: &str, params: &Params) -> Option<Result<Plot, String>> {
    if !["@exists", "@forall", "@unique"].iter().any(|q| source.contains(q)) {
        return None;
    }
    let f = crate::parser::parse_formula(source, &crate::expand::names()).ok()?;
    if !quantified(&f) {
        return None;
    }
    let mut free = Vec::new();
    f.collect_vars(&mut free);
    if free.iter().any(|v| !params.contains_key(v)) {
        return None;
    }
    let (answer, used) = decide(&f, params)?;
    let mut when: Vec<String> = used.iter().filter_map(|n| params.get(n).map(|v| format!("{} = {}", crate::expand::pretty_name(n), v.re))).collect();
    when.dedup();
    let when = if when.is_empty() { String::new() } else { format!("（{} のとき）", when.join("、")) };
    let list = |w: &[(String, String)]| w.iter().map(|(n, v)| format!("{} {v}", crate::expand::pretty_name(n))).collect::<Vec<_>>().join("、");
    crate::expand::set_kind(match answer {
        Answer::Known(true, w) if w.is_empty() => format!("成り立つ（真）{when}"),
        Answer::Known(true, w) => format!("成り立つ（真）{when}。例: {}", list(&w)),
        Answer::Known(false, w) if w.is_empty() => format!("成り立たない（偽）{when}"),
        Answer::Known(false, w) => format!("成り立たない（偽）{when}。反例: {}", list(&w)),
        Answer::Open { tried: 0 } => format!("真か偽か、この方法では決められません{when}"),
        Answer::Open { tried } => format!("調べた {tried} 個の値では成り立つ（全部で成り立つかは決められません）{when}"),
    });
    Some(Ok(Plot::Multi(Vec::new())))
}

/// 論理の記号だけをたどって、∀・∃ があるか
fn quantified(f: &Formula) -> bool {
    match f {
        Formula::Quant { .. } => true,
        Formula::Not(a) => quantified(a),
        Formula::And(v) | Formula::Or(v) => v.iter().any(quantified),
        Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => quantified(a) || quantified(b),
        _ => false,
    }
}

/// 文の答えと、使ったスライダー。受けない文は None
pub(crate) fn decide(f: &Formula, params: &Params) -> Option<(Answer, Vec<String>)> {
    // 軽い調べ方 → 数を入れる → 全部の不等式を使う調べ方
    let first = attempt(f, params, QUICK_WORK, &[true])?;
    let used = first.used;
    let mut search = Search { params, left: TRY_TOTAL, tried: 0, holds: 0 };
    let truth = first
        .truth
        .map(|t| (t, Vec::new()))
        .or_else(|| search.look(f))
        .or_else(|| attempt(f, params, WORK, &[false])?.truth.map(|t| (t, Vec::new())));
    Some(match truth {
        Some((t, mut w)) => {
            if w.is_empty() {
                w = evidence(f, t, params);
            }
            (Answer::Known(t, w), used)
        }
        None => {
            let all = search.tried > 0 && search.tried == search.holds && only_all(f);
            (Answer::Open { tried: if all { search.tried } else { 0 } }, used)
        }
    })
}

/// 中身に ∃ の無い ∀ だけの文か
fn only_all(f: &Formula) -> bool {
    match f {
        Formula::Quant { exists, body, .. } => !exists && (only_all(body) || !quantified(body)),
        _ => false,
    }
}

struct Tried {
    truth: Option<bool>,
    used: Vec<String>,
}

/// 1 回調べる（`ways`: 軽い調べ方か、の並び）。受けない文は None
fn attempt(f: &Formula, params: &Params, work: i64, ways: &[bool]) -> Option<Tried> {
    let mut used = Vec::new();
    // 長さが 2 つ以上あれば、三角不等式だけで先に調べる
    for norms in [true, false] {
        let mut b = if norms { Builder::with_norms(params) } else { Builder::new(params) };
        let made = algebra::within(work, || Ok(b.formula(f))).unwrap_or(Err(No::Big));
        used = b.used.clone();
        if norms && !b.has_norms() {
            continue;
        }
        let tree = match made {
            Ok(t) => t,
            Err(No::Leave) => return None,
            Err(_) => continue,
        };
        let constants = b.constants();
        for &quick in ways {
            let side = |strong: bool| eval::quickly(quick, || algebra::within(work, || eval::reduce(&tree, strong, &mut Vec::new()).and_then(|c| eval::close(c, &constants, strong))));
            let truth = if side(true) == Ok(Cond::True) {
                Some(true)
            } else if side(false) == Ok(Cond::False) {
                Some(false)
            } else {
                None
            };
            if truth.is_some() {
                return Some(Tried { truth, used });
            }
        }
    }
    Some(Tried { truth: None, used })
}

/// 数を入れて調べる
struct Search<'a> {
    params: &'a Params,
    left: i64,
    tried: usize,
    holds: usize,
}

impl Search<'_> {
    /// 外側から続く量化の 1 つか 2 つに数を入れて、文の全体が決まるか
    fn look(&mut self, f: &Formula) -> Option<(bool, Vec<(String, String)>)> {
        // 頭に続く量化（向き・名前・範囲）
        let mut depth = 0;
        let mut g = f;
        while let Formula::Quant { body, .. } = g {
            depth += 1;
            g = body;
        }
        for at in 0..depth {
            for pair in [false, true] {
                if pair && at + 1 >= depth {
                    continue;
                }
                for c in candidates(f, at, pair, self.params) {
                    if self.left < 0 {
                        return None;
                    }
                    let (h, exists, names) = put(f, at, &c)?;
                    let before = algebra::used();
                    let got = attempt(&h, self.params, TRY_WORK, &[true, false])?;
                    self.left -= algebra::used() - before + TRY_WORK / 60;
                    self.tried += 1;
                    self.holds += usize::from(got.truth == Some(true));
                    // ∀ を 1 つの値にした文は弱い: それが偽なら偽。∃ なら強い: それが真なら真
                    if got.truth == Some(exists) {
                        let shown = if at == 0 { names.into_iter().zip(c.iter().map(|e| format!("= {}", text(e)))).collect() } else { Vec::new() };
                        return Some((exists, shown));
                    }
                }
            }
        }
        None
    }
}

/// at 番目（`pair` なら次も）の量化に入れてみる数
fn candidates(f: &Formula, at: usize, pair: bool, params: &Params) -> Vec<Vec<Expr>> {
    let mut heads = Vec::new();
    let mut g = f;
    while let Formula::Quant { exists, range, body, .. } = g {
        heads.push((*exists, range.as_deref()));
        g = body;
    }
    let Some((ex, range)) = heads.get(at) else { return Vec::new() };
    let int = |r: &Option<&SetE>| r.is_some_and(|s| matches!(Builder::new(params).range_kind(s), Some(Kind::Int)));
    let num = |k: f64| Expr::Num(k);
    let part = |a: f64, b: f64| if b == 1.0 { num(a) } else { Expr::Bin(BinOp::Div, Box::new(num(a)), Box::new(num(b))) };
    let reals = [(0.0, 1.0), (1.0, 1.0), (-1.0, 1.0), (1.0, 2.0), (2.0, 1.0), (-2.0, 1.0), (1.0, 4.0), (-1.0, 2.0), (3.0, 1.0), (-3.0, 1.0), (1.0, 10.0), (10.0, 1.0), (3.0, 4.0), (1.0, 100.0), (-10.0, 1.0), (100.0, 1.0)];
    if pair {
        let Some((next, r2)) = heads.get(at + 1).filter(|h| h.0 == *ex) else { return Vec::new() };
        let _ = next;
        let pool = |r: &Option<&SetE>| -> Vec<Expr> {
            if int(r) { (0..=5).flat_map(|k| if k == 0 { vec![0.0] } else { vec![k as f64, -(k as f64)] }).map(num).collect() } else { reals[..9].iter().map(|(a, b)| part(*a, *b)).collect() }
        };
        let (a, b) = (pool(range), pool(r2));
        let mut out: Vec<(usize, Vec<Expr>)> = a.iter().enumerate().flat_map(|(i, x)| b.iter().enumerate().map(move |(j, y)| (i + j, vec![x.clone(), y.clone()]))).collect();
        out.sort_by_key(|(k, _)| *k);
        return out.into_iter().map(|(_, v)| v).collect();
    }
    if int(range) {
        return (0..=120).flat_map(|k| if k == 0 { vec![0.0] } else { vec![k as f64, -(k as f64)] }).map(|k| vec![num(k)]).collect();
    }
    reals.iter().map(|(a, b)| vec![part(*a, *b)]).collect()
}

/// at 番目からの量化に数を入れた文（向きが違う量化は入れない）
fn put(f: &Formula, at: usize, values: &[Expr]) -> Option<(Formula, bool, Vec<String>)> {
    let Formula::Quant { exists, var, range, body } = f else { return None };
    if at > 0 {
        let (body, ex, names) = put(body, at - 1, values)?;
        return Some((Formula::Quant { exists: *exists, var: var.clone(), range: range.clone(), body: Box::new(body) }, ex, names));
    }
    let (first, rest) = values.split_first()?;
    let (inner, mut names) = if rest.is_empty() {
        ((**body).clone(), Vec::new())
    } else {
        let (g, _, names) = put(body, 0, rest)?;
        (g, names)
    };
    let inner = crate::logic::substitute(&inner, &|v| (v == var).then(|| first.clone()));
    names.insert(0, var.clone());
    let inner = match range {
        None => inner,
        Some(s) => {
            let inside = Formula::In(first.clone(), (**s).clone());
            if *exists { Formula::And(vec![inside, inner]) } else { Formula::Implies(Box::new(inside), Box::new(inner)) }
        }
    };
    Some((inner, *exists, names))
}

/// 例（真の ∃）・反例（偽の ∀）: 外側から続く同じ向きの量化に入れる値を、1 つずつ決める
fn evidence(f: &Formula, truth: bool, params: &Params) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut f = match f {
        // ∃! の例は、∃ の側から
        Formula::And(v) if truth && v.len() == 2 => v[0].clone(),
        f => f.clone(),
    };
    while let Formula::Quant { exists, var, range, body } = &f {
        if *exists != truth || out.len() >= 4 {
            break;
        }
        // 書き並べた範囲
        if let Some(items) = range.as_deref().and_then(listed) {
            let found = items.into_iter().find_map(|(shown, g)| {
                let h = match &g {
                    Item::Value(e) => crate::logic::substitute(body, &|v| (v == var).then(|| e.clone())),
                    Item::Set(s) => build::put_set(body, var, s),
                };
                (attempt(&h, params, TRY_WORK, &[true, false])?.truth == Some(truth)).then_some((shown, h))
            });
            let Some((shown, h)) = found else { break };
            out.push((var.clone(), format!("= {shown}")));
            f = h;
            continue;
        }
        let Some((sample, exact)) = first_value(&f, truth, params) else { break };
        out.push((var.clone(), sample));
        let Some(v) = exact else { break };
        let Some((g, _, _)) = put(&f, 0, &[v]) else { break };
        // 範囲の条件は確かめ済み
        f = match g {
            Formula::And(mut v) if range.is_some() => v.pop().unwrap_or(Formula::True),
            Formula::Implies(_, b) if range.is_some() => *b,
            g => g,
        };
    }
    out
}

enum Item {
    Value(Expr),
    Set(SetE),
}

/// 有限の範囲の要素（と、その文）
fn listed(s: &SetE) -> Option<Vec<(String, Item)>> {
    match s {
        SetE::Named(n) => listed(&crate::expand::set_def(n)?),
        SetE::Finite(v) => Some(v.iter().map(|e| (text(e), Item::Value(e.clone()))).collect()),
        SetE::Image(n, s) if n == POWER_SET => {
            let v = listed(s)?;
            if v.len() > 10 {
                return None;
            }
            Some(
                (0..1usize << v.len())
                    .map(|bits| {
                        let part: Vec<&(String, Item)> = v.iter().enumerate().filter(|(k, _)| bits >> k & 1 == 1).map(|(_, e)| e).collect();
                        let items: Vec<Expr> = part.iter().filter_map(|(_, i)| if let Item::Value(e) = i { Some(e.clone()) } else { None }).collect();
                        if items.is_empty() {
                            ("∅".to_string(), Item::Set(SetE::Empty))
                        } else {
                            (format!("{{{}}}", part.iter().map(|(t, _)| t.as_str()).collect::<Vec<_>>().join(", ")), Item::Set(SetE::Finite(items)))
                        }
                    })
                    .collect(),
            )
        }
        _ => None,
    }
}

/// いちばん外側の変数の値（文と、正確に書ければその式）
fn first_value(f: &Formula, truth: bool, params: &Params) -> Option<(String, Option<Expr>)> {
    let mut b = Builder::new(params);
    let tree = algebra::within(WORK, || Ok(b.formula(f))).ok()?.ok()?;
    let constants = b.constants();
    // 余りごとに分けた整数は、当たる余りを探す
    let trees: Vec<&F> = match &tree {
        F::And(v) | F::Or(v) => v.iter().collect(),
        t => vec![t],
    };
    for t in trees {
        let F::Q { step, .. } = t else { continue };
        let Some(sample) = algebra::within(WORK, || Ok(eval::witness(t, truth, &constants))).ok().flatten() else { continue };
        return Some(match sample {
            Sample::Exact(v) => {
                let v = v * Rat::from(Int::from(step.0)) + Rat::from(Int::from(step.1));
                (format!("= {v}"), Some(ratio(&v)))
            }
            Sample::Near(v) => (format!("≈ {}", (v * 1e6).round() / 1e6), None),
        });
    }
    None
}

fn ratio(v: &Rat) -> Expr {
    let int = |k: Int| Expr::Num(k.to_f64().value());
    let n = int(v.numerator().clone());
    let d = Int::from(v.denominator().clone());
    if d == Int::ONE { n } else { Expr::Bin(BinOp::Div, Box::new(n), Box::new(int(d))) }
}

/// 値の文
fn text(e: &Expr) -> String {
    match e {
        Expr::Num(v) => format!("{v}"),
        Expr::Neg(a) => format!("−{}", text(a)),
        Expr::Bin(BinOp::Div, a, b) => format!("{}/{}", text(a), text(b)),
        Expr::Tuple(v) => format!("({})", v.iter().map(text).collect::<Vec<_>>().join(", ")),
        Expr::Var(v) => crate::expand::pretty_name(v),
        _ => crate::expand::numbers(std::slice::from_ref(e), &Params::default()).map_or("（式の値）".into(), |v| format!("{}", v[0])),
    }
}
