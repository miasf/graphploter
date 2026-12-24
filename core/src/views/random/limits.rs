//! 独立で同じ分布の乱数の和 $\sum_{k=1}^nX_k$ の、$n\to\infty$ の話（文書 36 の RG9）: 大数の法則と中心極限定理。
//!
//! | 届く文 | 意味 |
//! |---|---|
//! | `@converges(P,(L),(c))` | 確率収束 $L_n\xrightarrow{P}c$ |
//! | `@converges(as,(L),(c))`・`@lim(n,∞) L=c`・`@lim(n,∞) L` | 概収束（道ごとの極限） |
//! | `@converges(d,(L),N(0,1))` | 分布収束 |
//! | `@lim(n,∞) @prob(@cases(1,L<=z;0))`（`=c` も） | 確率の極限 |
//!
//! # 答え方
//!
//! 「標本では」と「分布の極限では」を分ける。真偽は定理からだけ言い、標本の道は図と注に「標本から」と書いて添える。
//!
//! 量を $L_n=c(n)\sum_{k=1}^nY_k+d(n)$（$Y_k=g(X_k)$）に直し（[`read`]）、$\mu=E[Y]$・$\sigma^2=V[Y]$ から
//! $E[L_n]=nc\mu+d$・$V[L_n]=nc^2\sigma^2$ の極限を厳密の道で求める（[`Sum::limits`]）。
//!
//! - 分散 → 0、平均 → m: チェビシェフの不等式から m に確率収束。概収束は、$nc(n)$ が有限の数に近づくとき（大数の強法則）だけ
//! - 分散 → v > 0、平均 → m: 中心極限定理から $N(m,v)$ に分布収束。数には収束しない
//! - 分散が有限でない分布: 平均があれば、標本の平均には大数の強法則。ほかは決めない

use fieldnum::dist::Dist;

use super::expect::nodes;
use super::*;
use crate::views::landau::{exact_limit, Limit};

const N: &str = "n";
const TOTAL: &str = "#total";
/// 図に描く道の数・道の長さ・分布の標本の数
const PATHS: usize = 12;
const LENGTH: usize = 400;
const DRAWS: usize = 1_000;

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Probability,
    Almost,
    Law,
}

/// 行の主張
enum Asked {
    /// 量が、値（無ければ聞くだけ）か分布に近づく
    Tends(Mode, String, Option<String>),
    /// 確率 $P(L\le z)$ の極限（余裕の式の文、値の文）
    Chance(String, Option<String>),
}

fn asked(text: &str) -> Option<Asked> {
    let t = text.trim();
    if let Some(inner) = t.strip_prefix("@converges(").and_then(|r| r.strip_suffix(')')) {
        let v = split_args(inner)?;
        let mode = match v.first()?.text.trim() {
            "P" => Mode::Probability,
            "as" => Mode::Almost,
            "d" => Mode::Law,
            _ => return None,
        };
        let plain = |s: &str| {
            let s = s.trim();
            let whole = s.starts_with('(') && crate::views::matching(&s.chars().collect::<Vec<_>>(), 0) == Some(s.chars().count() - 1);
            if whole { s[1..s.len() - 1].to_string() } else { s.to_string() }
        };
        let right = v[2..].iter().map(|a| a.text.clone()).collect::<Vec<_>>().join(",");
        return (v.len() >= 3).then(|| Asked::Tends(mode, plain(&v[1].text), Some(plain(&right))));
    }
    let body = t.strip_prefix("@lim(n,∞)")?.trim();
    let sides = crate::views::split_outside(body, '=')?;
    let (left, right) = match sides.as_slice() {
        [l] => (l.text.clone(), None),
        [l, r] if !l.text.trim_end().ends_with(['<', '>', '!', ':']) => (l.text.clone(), Some(r.text.clone())),
        _ => return None,
    };
    let left = left.trim().to_string();
    if let Some(inner) = left.strip_prefix("@prob(").and_then(|r| r.strip_suffix(')')) {
        return (split_args(inner)?.len() == 1).then(|| Asked::Chance(inner.trim().to_string(), right));
    }
    Some(Asked::Tends(Mode::Almost, left, right))
}

/// $L_n=c(n)\sum_{k=1}^{n}Y_k+d(n)$
struct Sum {
    /// 和を文字 [`TOTAL`] にした $L_n$
    whole: Expr,
    scale: Expr,
    shift: Expr,
    /// 項 $Y$ の、番号 1 の式（標本の番号は変数）
    term: Expr,
    /// 番号 k の項を計算する命令（変数は k と標本の番号）
    prog: Program,
    mean: Option<(f64, Option<Expr>)>,
    var: Option<(f64, Option<Expr>)>,
}

/// `M_(n)=…` の行で決めた列なら、その右辺
fn unfolded(e: &Expr, lines: &[&str]) -> Expr {
    e.rewrite(&|x| {
        let Expr::Index { name, index } = x else { return None };
        if **index != Expr::Var(N.into()) {
            return None;
        }
        lines.iter().find_map(|l| {
            let (left, right) = l.split_once('=')?;
            let (own, sub) = named(left)?;
            (own == *name && sub == [N]).then(|| crate::parser::parse_with(right, &crate::expand::names()).ok())?
        })
    })
}

fn read(e: &Expr, params: &Params) -> Option<Sum> {
    let defs = current_defs();
    let e = unfolded(e, &defs.views.lines());
    // Σ の節が 1 種類だけ
    let found = std::cell::RefCell::new(Vec::<Expr>::new());
    let open = e.rewrite(&|x| match x {
        Expr::Binder { op, var: k, args, body } if op == "sum" && args.len() == 2 && args[0] == num(1.0) && args[1] == Expr::Var(N.into()) && body.uses_var(k) => {
            let mut f = found.borrow_mut();
            if !f.contains(x) {
                f.push(x.clone());
            }
            Some(Expr::Var(TOTAL.into()))
        }
        _ => None,
    });
    let [Expr::Binder { var: k, body, .. }] = &found.into_inner()[..] else { return None };
    if body.uses_var(N) || k == N {
        return None;
    }
    let all = |e: &Expr| reading(Which::All, || crate::expand::expand(e, params)).ok();
    // 和について 1 次式か
    let open = open.rewrite(&|_| None);
    let at = |v: f64| open.substitute(&|n: &str| (n == TOTAL).then(|| num(v)));
    let (zero, one, two) = (all(&at(0.0))?, all(&at(1.0))?, all(&at(2.0))?);
    if [&zero, &one].iter().any(|e| random(e) || free_vars(e, params).iter().any(|v| v != N)) {
        return None;
    }
    let value = |e: &Expr, n: f64| constant(&e.substitute(&|v: &str| (v == N).then(|| num(n))), params);
    for n in [3.0, 10.0, 57.0] {
        let (a, b, c) = (value(&zero, n)?, value(&one, n)?, value(&two, n)?);
        if (c - 2.0 * b + a).abs() > 1e-9 * (a.abs() + b.abs() + c.abs()) {
            return None;
        }
    }
    let whole = all(&open)?;
    let scale = crate::diff::diff(&whole, TOTAL).ok().filter(|c| !c.uses_var(TOTAL)).unwrap_or_else(|| sub(one, zero.clone()));
    // 項: 番号だけが違う、同じ分布の乱数 1 つ（か、同じ番号のいくつか）の式
    let term = |j: f64| all(&body.substitute(&|v: &str| (v == k).then(|| num(j))));
    let (first, second) = (term(1.0)?, term(2.0)?);
    if !random(&first) || !free_vars(&first, params).is_empty() {
        return None;
    }
    let own = nodes(&first)?;
    let moved = first.rewrite(&|n: &Expr| own.contains(n).then(|| { let Expr::Call(f, a) = n else { return n.clone() }; let mut a = a.clone(); a[5] = add(a[5].clone(), num(1.0)); Expr::Call(*f, a) }));
    let same = |a: &Expr, b: &Expr| (0..3).all(|j| {
        let put = |e: &Expr| constant(&e.substitute(&|v: &str| (v == SAMPLE).then(|| num(f64::from(j)))), params);
        put(a).is_some() && put(a) == put(b)
    });
    if own.is_empty() || !same(&moved, &second) {
        return None;
    }
    let general = first.rewrite(&|n: &Expr| own.contains(n).then(|| { let Expr::Call(f, a) = n else { return n.clone() }; let mut a = a.clone(); a[5] = Expr::Var("#index".into()); Expr::Call(*f, a) }));
    let prog = Program::compile_with(&general, &["#index", SAMPLE], params).ok()?;
    crate::expand::note_params(prog.used_params());
    let moment = |what: Statistic| -> Option<(f64, Option<Expr>)> {
        let v = moments::fixed(&first, what == Statistic::Var, params).filter(|v| v.is_finite())?;
        Some((v, closed::form(what, std::slice::from_ref(&first), params)))
    };
    let (mean, var) = (moment(Statistic::Mean), moment(Statistic::Var));
    Some(Sum { whole, scale, shift: zero, prog, mean, var, term: first })
}

fn put(m: &(f64, Option<Expr>)) -> Expr {
    m.1.clone().unwrap_or(num(m.0))
}

impl Sum {
    fn limit(&self, e: &Expr, params: &Params) -> Limit {
        let e = if e.uses_var(N) { e.clone() } else { add(e.clone(), num(0.0)) };
        exact_limit(&e, N, &num(f64::INFINITY), 0, params)
    }

    fn middle(&self) -> Option<Expr> {
        // 和の平均 nμ を入れる
        let total = mul(Expr::Var(N.into()), put(self.mean.as_ref()?));
        Some(self.whole.substitute(&|v: &str| (v == TOTAL).then(|| total.clone())))
    }

    fn spread(&self) -> Option<Expr> {
        Some(mul(mul(Expr::Var(N.into()), bin(BinOp::Pow, self.scale.clone(), num(2.0))), put(self.var.as_ref()?)))
    }

    /// $L_n$ の、初めの `n` 個までの標本 `sample` 本目の値
    fn path(&self, sample: usize, n: usize, params: &Params) -> Option<Vec<f64>> {
        let ks: Vec<f64> = (1..=n).map(|k| k as f64).collect();
        let mut v = vec![0.0; n];
        self.prog.eval_batch_real(&[&ks, &vec![sample as f64; n]], &mut v);
        let both = [&self.scale, &self.shift].map(|e| Program::compile_with(e, &[N], params).ok());
        let [Some(c), Some(d)] = both else { return None };
        let (mut cs, mut ds) = (vec![0.0; n], vec![0.0; n]);
        c.eval_batch_real(&[&ks], &mut cs);
        d.eval_batch_real(&[&ks], &mut ds);
        let mut sum = 0.0;
        Some((0..n).map(|k| {
            sum += v[k];
            cs[k] * sum + ds[k]
        }).collect())
    }
}

/// 分布の極限について分かったこと
enum Fate {
    /// 数 m に確率収束（道ごとにも収束するか）
    Point(Expr, Option<bool>),
    /// 正規分布 $N(m,v)$ に分布収束
    Normal(Expr, Expr),
    /// 平均か分散が限りなく大きくなる
    Spreads,
    Unknown(&'static str),
}

fn fate(s: &Sum, params: &Params) -> Fate {
    let finite = |l: &Limit| matches!(l, Limit::Value(_));
    let average = finite(&s.limit(&mul(Expr::Var(N.into()), s.scale.clone()), params));
    let Some(middle) = s.middle() else {
        // 標本の平均もコーシー分布のまま
        let own = nodes(&s.term).unwrap_or_default();
        let cauchy = own.len() == 1 && law_of_node(&own[0]).is_some_and(|(d, _)| matches!(d, Dist::Cauchy { .. })) && linear(&s.term, params, &is_draw).is_some();
        let same = matches!(s.limit(&mul(Expr::Var(N.into()), s.scale.clone()), params), Limit::Value(v) if v != 0.0);
        return if cauchy && same { Fate::Spreads } else { Fate::Unknown("この分布には平均が無いので、大数の法則・中心極限定理は使えません") };
    };
    let at = s.limit(&middle, params);
    let Some(spread) = s.spread() else {
        return match at {
            Limit::Value(v) if average => Fate::Point(num(v), Some(true)),
            _ => Fate::Unknown("分散が有限でないので、中心極限定理は使えません"),
        };
    };
    match (at, s.limit(&spread, params)) {
        (Limit::Value(m), Limit::Value(0.0)) => Fate::Point(num(m), average.then_some(true)),
        (Limit::Value(m), Limit::Value(v)) => Fate::Normal(num(m), num(v)),
        (Limit::Infinite(_), Limit::Value(_)) | (_, Limit::Infinite(_)) => Fate::Spreads,
        _ => Fate::Unknown("平均・分散の極限が決められません"),
    }
}

/// 数の式の値（乱数の平均も）
fn number(text: &str, params: &Params) -> Option<(Expr, f64)> {
    let text = spoken(text, text, params).unwrap_or_else(|| text.to_string());
    let e = crate::parser::parse_with(&text, &crate::expand::names()).ok()?;
    let e = reading(Which::All, || crate::expand::expand(&e, params)).ok()?;
    let v = constant(&e, params)?;
    Some((e, v))
}

pub(super) fn row(row: &Row) -> Result<Option<Scene>, String> {
    let text = row.source;
    if !(text.starts_with("@converges(") || text.starts_with("@lim(n,∞)")) || !text.contains("@sum(") && !text.contains("_(n)") {
        return Ok(None);
    }
    let defs = current_defs();
    if !mentions(text, &defs.views) {
        return Ok(None);
    }
    let Some(asked) = asked(text) else { return Ok(None) };
    let params = row.params;
    let parse = |t: &str| crate::parser::parse_with(t, &crate::expand::names()).ok();
    match asked {
        Asked::Tends(mode, left, right) => {
            let Some(s) = parse(&left).and_then(|e| read(&e, params)) else {
                return if text.starts_with("@converges(") { Err(SHAPE.into()) } else { Ok(None) };
            };
            let f = fate(&s, params);
            let scene = tends(row, &s, &f, mode, right.as_deref())?;
            Ok(Some(scene))
        }
        Asked::Chance(cond, right) => chance(row, &cond, right.as_deref()),
    }
}

const SHAPE: &str = "この収束は、独立で同じ分布の乱数の和 Σ_{k=1}^n X_k（に番号の式を掛けて足したもの）のときだけ調べられます（X_k ∼ U(0, 1) のような行を足してください）";
const BOTH: &str = "真偽は、分布の極限の定理から。下の図は標本から（有限の n までなので、図は証明ではありません）";

/// 番号の式 `a` の極限（`near` は、その近い値）が `b` か。厳密に 0 になる差だけを「同じ」、はっきり違うときだけを「違う」と言う
fn equal(s: &Sum, a: Option<Expr>, near: &Expr, b: &Expr, params: &Params) -> Option<bool> {
    if s.limit(&sub(a?, b.clone()), params) == Limit::Value(0.0) {
        return Some(true);
    }
    let (a, b) = (constant(near, params)?, constant(b, params)?);
    ((a - b).abs() > 1e-6 * a.abs().max(b.abs()).max(1e-3)).then_some(false)
}

/// 右辺の分布
enum Aim {
    /// 正規分布の平均と分散の式
    Normal(Expr, Expr),
    Other,
}

fn tends(row: &Row, s: &Sum, f: &Fate, mode: Mode, right: Option<&str>) -> Result<Scene, String> {
    let params = row.params;
    let show = |e: &Expr| constant(e, params).map_or("?".into(), short);
    let facts = match (&s.mean, &s.var) {
        (Some(m), Some(v)) => format!("独立で同じ分布の項: 平均 {}、分散 {}", short(m.0), short(v.0)),
        (Some(m), None) => format!("独立で同じ分布の項: 平均 {}、分散は有限でない", short(m.0)),
        _ => "独立で同じ分布の項: 平均が有限でない".into(),
    };
    // 右辺: 分布か、数
    let law = right.and_then(|r| laws::read(r)).and_then(|(kind, args)| {
        let v: Vec<(Expr, f64)> = args.iter().map(|a| number(a, params)).collect::<Option<_>>()?;
        let d = dist(kind, v.first()?.1, v.get(1).map_or(0.0, |v| v.1))?;
        Some(if matches!(d, Dist::Normal { .. }) && v.len() == 2 { Aim::Normal(v[0].0.clone(), v[1].0.clone()) } else { Aim::Other })
    });
    let target = if law.is_none() { right.map(|r| number(r, params).ok_or_else(|| format!("右辺 {r} が、決まった数か分布（N(0, 1) など）になりません"))).transpose()? } else { None };
    let unsure = |why: &str| (format!("真か偽か、決められません: {why}"), None);
    let (kind, truth): (String, Option<bool>) = match (f, &law, &target) {
        (Fate::Unknown(why), _, _) => unsure(why),
        // 聞くだけ
        (Fate::Point(m, sure), None, None) => match sure {
            Some(true) => (format!("極限 {}（大数の強法則。確率 1 の道で）", show(m)), Some(true)),
            _ => (format!("{} に確率収束します（どの道でも極限があるかは決められません）", show(m)), None),
        },
        (Fate::Normal(m, v), None, None) => (format!("数には近づきません。分布が N({}, {}) に近づきます（中心極限定理）", show(m), show(v)), None),
        (Fate::Spreads, None, None) => ("数にも、1 つの分布にも近づきません".into(), None),
        (Fate::Point(m, sure), None, Some((c, _))) => match equal(s, s.middle(), m, c, params) {
            Some(true) if mode != Mode::Almost => ("大数の弱法則から（平均 → 右辺、分散 → 0）".into(), Some(true)),
            Some(true) if *sure == Some(true) => ("大数の強法則から（確率 1 の道で）".into(), Some(true)),
            Some(true) => unsure("確率収束はしますが、どの道でも収束するかは決められません"),
            Some(false) => (format!("{} に近づきます", show(m)), Some(false)),
            None => unsure("極限の値と右辺が、計算の丸めの範囲で同じです"),
        },
        (Fate::Normal(m, v), Some(Aim::Normal(mean, var)), _) => {
            let hit = equal(s, s.middle(), m, mean, params).zip(equal(s, s.spread(), v, var, params));
            match hit {
                Some((true, true)) if mode == Mode::Law => ("中心極限定理から".into(), Some(true)),
                Some((true, true)) => unsure("分布は近づきますが、右辺の乱数との差が小さくなるかは別の話です。分布収束 →d で書いてください"),
                Some(_) => (format!("分布は N({}, {}) に近づきます", show(m), show(v)), Some(false)),
                None => unsure("極限の分布と右辺が、計算の丸めの範囲で同じです"),
            }
        }
        (Fate::Normal(m, v), Some(_), _) => (format!("分布は N({}, {}) に近づきます", show(m), show(v)), Some(false)),
        (Fate::Normal(m, v), None, Some(_)) => (format!("分散が 0 に近づかず、分布が N({}, {}) に近づきます", show(m), show(v)), Some(false)),
        (Fate::Point(m, _), Some(_), _) => (format!("分散が 0 に近づき、数 {} に集まります", show(m)), Some(false)),
        (Fate::Spreads, _, _) => ("散らばりが小さくならず、限りなく広がるか、同じ広がりのままです".into(), Some(false)),
    };
    let kind = match truth {
        Some(t) if right.is_some() => format!("{}: {kind}", if t { "成り立つ（真）" } else { "成り立たない（偽）" }),
        _ => kind,
    };
    let mut scene = Scene::new(kind);
    scene.note(facts);
    scene.note(BOTH);
    if row.draw {
        match f {
            Fate::Normal(m, v) => bell(row, &mut scene, s, (constant(m, params).unwrap_or(0.0), constant(v, params).unwrap_or(1.0))),
            f => paths(row, &mut scene, s, if let Fate::Point(m, _) = f { constant(m, params) } else { None }),
        }
    }
    Ok(scene)
}

/// 標本の道の束と、近づく先の線
fn paths(row: &Row, scene: &mut Scene, s: &Sum, target: Option<f64>) {
    let [_, x1, ..] = row.view;
    let n = (x1.max(10.0).ceil() as usize).clamp(10, LENGTH);
    let mut lines: Vec<P3> = Vec::new();
    let mut ends = Vec::new();
    for k in 0..PATHS {
        let Some(v) = s.path(k, LENGTH, row.params) else { return };
        lines.extend(v.iter().take(n).enumerate().map(|(j, y)| if y.is_finite() { row.place(&[(j + 1) as f64, *y]) } else { BREAK }));
        lines.push(BREAK);
        ends.push(v[LENGTH - 1]);
    }
    scene.line(Layer::new(Role::Main, &lines).named("標本の道"));
    if let Some(m) = target {
        scene.line(Layer::new(Role::Result, &[row.place(&[0.0, m]), row.place(&[n as f64, m])]).named("極限"));
    }
    ends.sort_by(f64::total_cmp);
    scene.note(format!("標本では: 道 {PATHS} 本の n = {LENGTH} の値は {} 〜 {}（標本から。横は n）", short(ends[0]), short(ends[PATHS - 1])));
}

/// 番号 n の量の標本のヒストグラムと、極限の正規分布の密度
fn bell(row: &Row, scene: &mut Scene, s: &Sum, (m, v): (f64, f64)) {
    let n = row.settings.number("terms", 30.0).round().clamp(1.0, 2_000.0) as usize;
    let values: Vec<f64> = (0..DRAWS).filter_map(|k| s.path(k, n, row.params)?.last().copied()).filter(|v| v.is_finite()).collect();
    let mut sorted = values.clone();
    sorted.sort_by(f64::total_cmp);
    if sorted.len() < 10 || v <= 0.0 {
        return;
    }
    let sd = v.sqrt();
    let width = 0.25 * sd;
    let mut fill: Vec<P3> = Vec::new();
    for b in -20..20 {
        let (a, c) = (m + f64::from(b) * width, m + f64::from(b + 1) * width);
        let count = sorted.partition_point(|x| *x < c) - sorted.partition_point(|x| *x < a);
        if count == 0 {
            continue;
        }
        let h = count as f64 / (sorted.len() as f64 * width);
        let q = [row.place(&[a, 0.0]), row.place(&[c, 0.0]), row.place(&[c, h]), row.place(&[a, h])];
        fill.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
    }
    scene.fill(Layer::new(Role::Main, &fill).named("標本"));
    let curve: Vec<P3> = (0..=200).map(|k| m + sd * (f64::from(k) - 100.0) * 0.045).map(|x| row.place(&[x, fieldnum::dist::normal_density((x - m) / sd) / sd])).collect();
    scene.line(Layer::new(Role::Result, &curve).named("極限の正規分布"));
    let below = sorted.partition_point(|x| *x <= m + sd) as f64 / sorted.len() as f64;
    scene.note(format!("標本では: n = {n} の {} 個のうち、平均 + 標準偏差以下の割合 {}（標本から。極限の正規分布では 0.841345）", timing::count_text(sorted.len() as f64), short(below)));
}

/// 確率の極限 $\lim P(L_n\le z)$・$\lim P(\lvert L_n\rvert>\varepsilon)$
fn chance(row: &Row, cond: &str, right: Option<&str>) -> Result<Option<Scene>, String> {
    let params = row.params;
    let open = Ok(Some(Scene::new("この確率の極限は決められません（独立で同じ分布の乱数の和の、1 つの不等式の確率だけを調べられます）".to_string())));
    // `@cases(1,条件;0)` の条件: 1 つの関係
    let Some(inner) = cond.strip_prefix("@cases(1,").and_then(|c| c.strip_suffix(";0)")) else { return open };
    let Some(crate::parser::Formula::Chain(c)) = crate::parser::parse_formula(inner, &crate::expand::names()).ok() else { return open };
    let ([l, r], [rel]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return open };
    // 量を左に
    let (l, r, below) = match (rel, l.uses_var(TOTAL)) {
        (Rel::Eq, _) => return open,
        (Rel::Le | Rel::Lt, _) => (l, r, true),
        _ => (l, r, false),
    };
    let (body, edge, folded) = match l {
        Expr::Call(Func::Abs, a) => (a[0].clone(), r.clone(), true),
        l => (sub(l.clone(), r.clone()), num(0.0), false),
    };
    let edge = crate::expand::expand(&edge, params).ok().and_then(|e| constant(&e, params));
    let (Some(s), Some(edge)) = (read(&body, params), edge) else { return open };
    let phi = |z: f64| crate::views::spread::below(&Dist::Normal { mean: 0.0, var: 1.0 }, z);
    let (p, how) = match fate(&s, params) {
        Fate::Normal(m, v) => {
            let (m, sd) = (constant(&m, params).unwrap_or(f64::NAN), constant(&v, params).unwrap_or(f64::NAN).sqrt());
            let p = phi((edge - m) / sd) - if folded { phi((-edge - m) / sd) } else { 0.0 };
            (p, "中心極限定理から".to_string())
        }
        Fate::Point(m, _) => {
            let m = constant(&m, params).unwrap_or(f64::NAN);
            let m = if folded { m.abs() } else { m };
            if !((m - edge).abs() > 1e-9) {
                return Ok(Some(Scene::new("決められません（量の集まる点が、ちょうど条件の境目です）".to_string())));
            }
            (f64::from(u8::from(m < edge)), "大数の法則から（量は 1 点に集まる）".into())
        }
        _ => return open,
    };
    let p = if below { p } else { 1.0 - p };
    let mut scene = Scene::new(match right {
        None => format!("極限 {}（{how}）", short(p)),
        Some(r) => {
            let (_, c) = number(r, params).ok_or_else(|| format!("右辺 {r} が、決まった数になりません"))?;
            if (c - p).abs() > 1e-9 {
                format!("成り立たない（偽）: 極限は {}（{how}）", short(p))
            } else if p == 0.0 || p == 1.0 {
                format!("成り立つ（真）: 極限は {}（{how}）", short(p))
            } else {
                format!("両辺は同じ値 {} です（計算の丸めの範囲で。{how}）", short(p))
            }
        }
    });
    scene.note(BOTH);
    if row.draw {
        let n = 30;
        let values: Vec<f64> = (0..DRAWS).filter_map(|k| s.path(k, n, params)?.last().copied()).map(|v| if folded { v.abs() } else { v }).collect();
        let hits = values.iter().filter(|v| (**v <= edge) == below).count();
        scene.note(format!("標本では: n = {n} の割合 {}（標本 {} 個から）", short(hits as f64 / values.len().max(1) as f64), timing::count_text(values.len() as f64)));
    }
    Ok(Some(scene))
}
