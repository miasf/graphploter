//! 行を「番号・刻みで変わる近似」として読む（文書 30 の DF5）。どの題材も [`Family`] になり、その先は同じ道。

use super::super::riemann::draw::halved;
use super::super::riemann::read::{self, Found};
use super::super::riemann::{number, Integrand, Kind, Sum, Tags};
use super::super::steps::{self, Path};
use super::super::{unwritten, Row, Settings};
use super::noise;
use crate::eval::Params;
use crate::expand::{current_defs, Def, Expander, Val};
use crate::parser::{Expr, Rel};
use crate::timing::{self, Resumed};

/// 引数・極限の変数の代わりの、計算の中だけのスライダー（利用者が書けない名前）
pub(super) const MOVING: &str = "#across";
/// 調べる番号の終わりの既定と、前の項から計算する数列の終わりの既定
const LAST: f64 = 1024.0;
const LAST_SLOW: f64 = 256.0;
/// 調べる刻みの、細かい側の既定
const FINEST: f64 = 1e-12;
/// 1 つずつ見る番号（その先は、およそ 1.19 倍ずつ）
const DENSE: f64 = 16.0;
/// 刻みの 10 倍の間の点の数
const PER_TEN: i32 = 4;

/// 横の量
#[derive(Debug, Clone, PartialEq)]
pub(super) enum By {
    /// 刻み（小さいほど細かい）
    Step(String),
    /// 番号（大きいほど細かい）
    Count(String),
    /// 歩数
    Walk,
}

impl By {
    pub fn name(&self) -> String {
        match self {
            By::Step(n) | By::Count(n) => shown(n),
            By::Walk => "k".into(),
        }
    }

    fn same(&self, other: &By) -> bool {
        matches!((self, other), (By::Step(_), By::Step(_)) | (By::Count(_), By::Count(_)) | (By::Walk, By::Walk))
    }
}

/// 名前の見せ方（`delta` → δ）
fn shown(n: &str) -> String {
    match n {
        "delta" => "δ".into(),
        "epsilon" | "varepsilon" => "ε".into(),
        n => n.into(),
    }
}

/// 積分の近似の決まり
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Rule {
    /// 行に書いた和
    Own,
    Left,
    Right,
    Middle,
    Trapezoid,
    Simpson,
}

impl Rule {
    fn parse(t: &str) -> Option<Rule> {
        Some(match t {
            "own" => Rule::Own,
            "left" => Rule::Left,
            "right" => Rule::Right,
            "mid" => Rule::Middle,
            "trap" => Rule::Trapezoid,
            "simpson" => Rule::Simpson,
            _ => return None,
        })
    }

    fn name(self) -> &'static str {
        match self {
            Rule::Own => "この行の和",
            Rule::Left => "左端",
            Rule::Right => "右端",
            Rule::Middle => "真ん中",
            Rule::Trapezoid => "台形則",
            Rule::Simpson => "シンプソン則",
        }
    }

    /// 重みと、小区間の中の割合
    fn parts(self) -> &'static [(f64, f64)] {
        match self {
            Rule::Own => &[],
            Rule::Left => &[(1.0, 0.0)],
            Rule::Right => &[(1.0, 1.0)],
            Rule::Middle => &[(1.0, 0.5)],
            Rule::Trapezoid => &[(0.5, 0.0), (0.5, 1.0)],
            Rule::Simpson => &[(1.0 / 6.0, 0.0), (4.0 / 6.0, 0.5), (1.0 / 6.0, 1.0)],
        }
    }
}

/// 近似の出どころ
#[derive(Debug, Clone)]
pub(super) enum Source {
    /// スライダー `var` の入った式（引数・極限の変数・部分和の終わりは [`MOVING`]）。`from` は番号の始まり、`near` は刻みの基点
    /// （$\lim_{x\to a}$ の a。式の中の `var` には a + 刻み が入る）、`whole` は本当の値の式（極限・無限和をそのまま書いた行）
    Body { var: String, body: Expr, from: f64, near: f64, whole: Option<Expr> },
    /// 前の項から決める数列の名前
    Terms { name: String, from: f64 },
    /// 分割の上の和
    Sum { sum: Box<Sum>, rule: Rule },
    Path(Path),
}

/// 番号・刻みで変わる近似
#[derive(Debug, Clone)]
pub(super) struct Family {
    /// 図の名前（1 本だけのときは出さない）
    pub name: String,
    pub by: By,
    pub source: Source,
    /// 今の番号・刻み（スライダーの値・今の分割）
    pub now: Option<f64>,
}

/// 点 1 つ
#[derive(Debug, Clone)]
pub(super) struct Sample {
    /// 横の量（番号・刻み）
    pub x: f64,
    /// 近似の値（成分ごと。無ければ `None`）
    pub at: Option<Vec<f64>>,
    /// 丸めだけから出うる誤差の大きさ
    pub noise: f64,
}

// ---------------------------------------------------------------------------
// 読む
// ---------------------------------------------------------------------------

const USABLE: &str = "番号 n か刻み h で変わる値の行（n・h のスライダーの入った式・数列・関数・極限・無限和・リーマン和・定積分・orbit の反復）で使えます";

/// 番号とみる文字
fn is_index(name: &str) -> bool {
    matches!(name, "n" | "N" | "m" | "M" | "k" | "K" | "j" | "l" | "L" | "p" | "q")
}

/// 刻みとみる文字
fn is_step(name: &str) -> bool {
    matches!(name, "h" | "d" | "s" | "delta" | "epsilon" | "varepsilon" | "tau")
}

/// 行の文 `text`（`name` は、重ねる相手の行の名前）を読む
pub(super) fn read(row: &Row, x: &mut Expander, text: &str, name: Option<&str>) -> Result<Vec<Family>, String> {
    let title = name.map_or("この行".to_string(), super::super::partition::shown_name);
    let paths = steps::paths(&Row { source: text, ..*row })?;
    if !paths.is_empty() {
        let many = paths.len() > 1;
        return Ok(paths
            .into_iter()
            .map(|p| Family { name: if many { p.name.clone() } else { title.clone() }, by: By::Walk, source: Source::Path(p), now: None })
            .collect());
    }
    let chains = crate::parser::parse_system_with(text, &crate::expand::names()).map_err(|_| USABLE.to_string())?;
    if let Some(r) = crate::expand::sequence_row(&chains) {
        return Ok(vec![sequence(row, &r.name, title)?]);
    }
    let [chain] = chains.as_slice() else { return Err(USABLE.into()) };
    let (left, right) = match (chain.exprs.as_slice(), chain.rels.as_slice()) {
        ([e], []) => (None, e),
        ([l, r], [Rel::Eq]) => (Some(l), r),
        _ => return Err(USABLE.into()),
    };
    // D(h) = …・y = …: 引数が横の量
    let argument = match left {
        Some(Expr::Apply { primes: 0, args, .. }) => match args.as_slice() {
            [Expr::Var(v)] => Some(v.clone()),
            _ => return Err("引数が 1 つの関数で使えます".into()),
        },
        Some(Expr::Var(v)) if v == "y" => Some("x".to_string()),
        Some(Expr::Var(_)) | None => None,
        _ => return Err(USABLE.into()),
    };
    if let Some(v) = argument {
        if !right.uses_var(&v) {
            return Err(format!("式に {v} がないので、近似の列になりません"));
        }
        let by = by_name(row.settings, &v, None);
        let body = moved(right, &v, &Expr::Var(MOVING.into()));
        return Ok(vec![Family { name: title, by, now: None, source: Source::Body { var: MOVING.into(), body, from: 1.0, near: 0.0, whole: None } }]);
    }
    expression(row, x, right, title).map(|f| vec![f])
}

fn moved(e: &Expr, var: &str, to: &Expr) -> Expr {
    e.substitute(&|v| (v == var).then(|| to.clone()))
}

/// 横の量の種類: ⚙ で選んだもの、名前、今の値の順に決める
fn by_name(s: &Settings, name: &str, now: Option<f64>) -> By {
    let count = match s.text("errBy") {
        Some("count") => true,
        Some("step") => false,
        _ => is_index(name) || !is_step(name) && now.is_some_and(|v| v.fract() == 0.0 && v >= 1.0),
    };
    if count { By::Count(name.into()) } else { By::Step(name.into()) }
}

fn sequence(row: &Row, name: &str, title: String) -> Result<Family, String> {
    let from = crate::expand::first_term(name, row.params).map(|k| k as f64);
    if let Some((n, body)) = crate::expand::seq_def(name).as_ref().and_then(|s| s.explicit()) {
        let body = moved(body, n, &Expr::Var(MOVING.into()));
        let source = Source::Body { var: MOVING.into(), body, from: from.unwrap_or(1.0), near: 0.0, whole: None };
        return Ok(Family { name: title, by: By::Count(n.to_string()), source, now: None });
    }
    let from = from.or_else(|| (0..=1).map(f64::from).find(|k| crate::expand::current_defs().coordinate_start(name, *k as i64).is_some()));
    Ok(Family { name: title, by: By::Count("n".into()), source: Source::Terms { name: name.into(), from: from.unwrap_or(0.0) }, now: None })
}

/// 値の式（名前の行の右辺も）
fn expression(row: &Row, x: &mut Expander, e: &Expr, title: String) -> Result<Family, String> {
    let family = |by: By, now: Option<f64>, source: Source| Family { name: title.clone(), by, source, now };
    let summed = |s: Sum| {
        let now = Some(s.nodes.mesh());
        family(By::Step("|Δ|".into()), now, Source::Sum { sum: Box::new(s), rule: Rule::Own })
    };
    match e {
        // 名前だけの行 A は、その定義を
        Expr::Var(name) if !row.params.contains_key(name) => {
            if let Some(Def::Value(body)) = x.defs.get(name) {
                crate::expand::note_used(name);
                return expression(row, x, body, title);
            }
        }
        Expr::Op { op, args } if matches!(op.as_str(), "rsum" | "upsum" | "downsum") && !super::super::riemann::is_taken(x, args) => {
            if !super::super::riemann::pieces::applies(x, op, args) {
                return Sum::of(x, op, args).map(summed);
            }
        }
        Expr::Binder { op, var, args, body } => match (op.as_str(), args.as_slice()) {
            ("int", [lo, hi]) => {
                let (a, b) = (number(x, lo)?, number(x, hi)?);
                if !(a.is_finite() && b.is_finite() && a < b) {
                    return Err("端が有限で、下の端 < 上の端 の定積分で使えます".into());
                }
                let whole = Expr::Op { op: "partition".into(), args: vec![Expr::list(vec![lo.clone(), hi.clone()]), Expr::Num(8.0)] };
                let nodes = super::super::partition::nodes_of(x, &whole)?;
                let f = Integrand::Body(var.clone(), (**body).clone());
                let sum = Sum { kind: Kind::Tagged, name: String::new(), f, nodes, tags: Tags::Share(0.0), weight: None, written: Vec::new(), count: None, letter: None };
                return Ok(Family { now: None, ..summed(sum) });
            }
            ("lim" | "seqlim", [to, side @ ..]) => {
                let whole = Some(e.clone());
                let moving = moved(body, var, &Expr::Var(MOVING.into()));
                if to.infinity_sign() == Some(1) {
                    return Ok(family(By::Count(var.clone()), None, Source::Body { var: MOVING.into(), body: moving, from: 1.0, near: 0.0, whole }));
                }
                if to.infinity_sign().is_some() || side.first().is_some_and(Expr::is_minus_one) {
                    return Err("x → −∞・左から近づく極限には、まだ使えません（変数を取り替えてください）".into());
                }
                let near = number(x, to)?;
                let name = if near == 0.0 { var.clone() } else { format!("{} − {}", shown(var), crate::limit::number_text(near)) };
                return Ok(family(By::Step(name), None, Source::Body { var: MOVING.into(), body: moving, from: 1.0, near, whole }));
            }
            ("sum" | "prod", [lo, hi]) if hi.infinity_sign() == Some(1) => {
                let from = number(x, lo)?;
                let partial = Expr::Binder { op: op.clone(), var: var.clone(), args: vec![lo.clone(), Expr::Var(MOVING.into())], body: body.clone() };
                // 横は、足し終わりの番号
                return Ok(family(By::Count("N".into()), None, Source::Body { var: MOVING.into(), body: partial, from: from.max(1.0), near: 0.0, whole: Some(e.clone()) }));
            }
            _ => {}
        },
        _ => {}
    }
    // Σ で書いたリーマン和（n のスライダーがあってもなくても、分割の幅で見る）
    if let Found::Sum(s) = read::read(x, e) {
        if s.on(&s.nodes).is_some() || crate::expand::isolated(|| s.even_share(x)).is_some() {
            return Ok(summed(*s));
        }
    }
    // スライダーの入った式
    let (value, _, used) = crate::expand::recorded(|| crate::expand::isolated(|| components(x, e)));
    value.map_err(|w| format!("{w}（{USABLE}）"))?;
    let var = match row.settings.text("errVar").map(str::trim).filter(|v| used.iter().any(|u| u == v)) {
        Some(v) => v.to_string(),
        None => {
            let pick = |f: &dyn Fn(&str) -> bool| used.iter().find(|n| f(n)).cloned();
            let one = || if let [one] = used.as_slice() { Some(one.clone()) } else { None };
            pick(&is_step).or_else(|| pick(&is_index)).or_else(one).ok_or_else(|| {
                if used.is_empty() { format!("番号・刻みになるスライダーがありません。{USABLE}") } else { "どのスライダーが番号・刻みかを、⚙ の「動かす数」で選んでください".to_string() }
            })?
        }
    };
    let now = row.params.get(&var).map(|v| v.re);
    Ok(family(by_name(row.settings, &var, now), now, Source::Body { var, body: e.clone(), from: 1.0, near: 0.0, whole: None }))
}

/// ⚙ で選んだ積分の近似の決まりを、和の行に足す（定積分の行は、何も選んでいなければ左端・真ん中・台形則）
pub(super) fn ruled(row: &Row, mut families: Vec<Family>) -> Vec<Family> {
    let Some(Family { source: Source::Sum { sum, .. }, now, name, by }) = families.first().cloned() else { return families };
    let integral = now.is_none();
    let text = row.settings.text("errRules").unwrap_or(if integral { "left,mid,trap" } else { "" });
    let mut rules: Vec<Rule> = text.split(',').filter_map(|t| Rule::parse(t.trim())).filter(|r| *r != Rule::Own).collect();
    if integral {
        if rules.is_empty() {
            rules.push(Rule::Left);
        }
        families.clear();
    }
    families.extend(rules.into_iter().map(|rule| Family { name: rule.name().into(), by: by.clone(), now, source: Source::Sum { sum: sum.clone(), rule } }));
    if families.len() > 1 && families[0].name == name && !integral {
        families[0].name = Rule::Own.name().into();
    }
    families
}

// ---------------------------------------------------------------------------
// 重ねる行
// ---------------------------------------------------------------------------

/// 名前 `name` を決める行の文
fn line_of(name: &str) -> Option<String> {
    let defs = current_defs();
    let found = defs.views.lines().into_iter().find(|l| {
        l.split_once('=').is_some_and(|(left, _)| {
            let left = left.trim();
            // T_(n+1)=…・D(h)=… の頭
            let head = left.split('(').next().unwrap_or(left).trim_end_matches('_');
            unwritten(left) == name || unwritten(head) == name
        })
    });
    found.map(String::from)
}

/// 重ねる相手の行を読む。横の量は、この行に合わせる（和の行は、番号の図では小区間の数で見る）
pub(super) fn partner(row: &Row, x: &mut Expander, name: &str, by: &By) -> Result<Vec<Family>, String> {
    let line = line_of(name).ok_or("この名前の行がありません")?;
    if line == row.source {
        return Err("この行そのものです".into());
    }
    crate::expand::note_used(name);
    let mut found = read(row, x, &line, Some(name))?;
    for f in &mut found {
        if matches!((&f.source, by), (Source::Sum { sum, .. }, By::Count(_)) if sum.nodes.even().is_some()) {
            f.by = By::Count("n".into());
        }
        if !f.by.same(by) {
            return Err(format!("横の量が違います（この図は {}、相手は {}）", by.name(), f.by.name()));
        }
        f.now = None;
    }
    Ok(found)
}

/// 重ねる相手に選べる名前
pub(super) fn partners(row: &Row) -> Vec<String> {
    let defs = current_defs();
    let mut x = Expander::new(&defs, row.params);
    let Ok(Some(by)) = crate::expand::isolated(|| read(row, &mut x, row.source, None)).map(|f| f.first().map(|f| f.by.clone())) else { return Vec::new() };
    let mut out: Vec<String> = Vec::new();
    for l in defs.views.lines() {
        let Some((left, _)) = l.split_once('=') else { continue };
        let left = left.trim();
        let name = if left.contains('(') { unwritten(left.split('(').next().unwrap_or(left).trim_end_matches('_')) } else { unwritten(left) };
        if name.is_empty() || name == "y" || l == row.source || out.contains(&name) || crate::expand::is_set_name(&name) {
            continue;
        }
        if crate::expand::isolated(|| partner(row, &mut x, &name, &by)).is_ok() {
            out.push(name);
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 値
// ---------------------------------------------------------------------------

/// 式の値（組なら成分ごと、虚部のある数なら実部と虚部）
pub(super) fn components(x: &mut Expander, e: &Expr) -> Result<Vec<f64>, String> {
    let one = |x: &Expander, e: &Expr| x.constant_value(e).ok_or_else(|| "値が決まった数になりません".to_string());
    match x.val(e)? {
        Val::S(Expr::Tuple(v)) => v.iter().map(|e| one(x, e).and_then(|c| if c.im == 0.0 { Ok(c.re) } else { Err("組の成分は実数にしてください".into()) })).collect(),
        Val::S(s) => {
            let c = one(x, &s)?;
            Ok(if c.im.abs() <= 1e-14 * c.re.abs() { vec![c.re] } else { vec![c.re, c.im] })
        }
        Val::Fn { .. } => Err("値が数ではなく関数です".into()),
    }
}

/// スライダー `name` を `v` にした値の表
pub(super) fn with(params: &Params, name: &str, v: f64) -> Params {
    let mut p = params.clone();
    p.insert(name.into(), num_complex::Complex64::new(v, 0.0));
    p
}

impl Family {
    /// 調べる番号・刻み（粗い側から）
    fn grid(&self, s: &Settings) -> Vec<f64> {
        let get = |k: &str| s.text(k).and_then(|t| t.trim().parse::<f64>().ok()).filter(|v| v.is_finite() && *v > 0.0);
        let (lo, hi) = (get("errFrom"), get("errTo"));
        if let By::Step(_) = self.by {
            let (a, b) = (hi.unwrap_or(1.0), lo.unwrap_or(FINEST));
            let (a, b) = (a.max(b), a.min(b));
            let top = (a.log10() * f64::from(PER_TEN) + 1e-9).floor() as i32;
            let low = (b.log10() * f64::from(PER_TEN) - 1e-9).ceil() as i32;
            // 10 のべきは、書いたとおりの小数に
            return (low..=top)
                .rev()
                .map(|k| if k % PER_TEN == 0 { format!("1e{}", k / PER_TEN).parse().unwrap_or(f64::NAN) } else { 10f64.powf(f64::from(k) / f64::from(PER_TEN)) })
                .collect();
        }
        let (from, usual) = match &self.source {
            Source::Body { from, .. } => (*from, LAST),
            Source::Terms { from, .. } => (*from, LAST_SLOW),
            _ => (1.0, LAST),
        };
        let from = lo.map_or(from, |v| v.ceil().max(from));
        let to = hi.map_or(usual.max(from + 16.0), f64::floor).max(from);
        let mut out = Vec::new();
        let mut k = from;
        while k <= to {
            out.push(k);
            k = if s.text("errGrid") == Some("double") { (2.0 * k).max(k + 1.0) } else if k < from + DENSE { k + 1.0 } else { (k * 2f64.powf(0.25)).round().max(k + 1.0) };
        }
        out
    }

    /// すべての点（時間で区切って、続きは次の頼みで）
    pub fn samples(&self, row: &Row, x: &mut Expander) -> Result<Vec<Sample>, String> {
        if let Source::Path(p) = &self.source {
            let size = p.points.iter().flatten().fold(0.0f64, |m, v| m.max(v.abs()));
            return Ok(p.points.iter().enumerate().map(|(k, q)| Sample { x: k as f64, at: Some(q[..p.d].to_vec()), noise: 4.0 * f64::EPSILON * size }).collect());
        }
        if let Source::Sum { sum, rule } = &self.source {
            return summed(row, x, sum, *rule, matches!(self.by, By::Count(_)));
        }
        let grid = self.grid(row.settings);
        let key = timing::digest(&[&"convergence", &self.source, &grid, x.params, &current_defs()]);
        let mut done: Vec<Sample> = match timing::resume(&key) {
            Resumed::Done(v) => {
                timing::save(&key, Vec::clone(&v), true);
                return Ok(v);
            }
            Resumed::Paused(v) => v,
            Resumed::Continue(v) => v.unwrap_or_default(),
        };
        let job = timing::job();
        let mut why = None;
        while done.len() < grid.len() {
            let v = grid[done.len()];
            let made = crate::expand::isolated(|| self.at(x, v));
            done.push(match made {
                Ok(s) => s,
                Err(e) => {
                    why.get_or_insert(e);
                    Sample { x: v, at: None, noise: 0.0 }
                }
            });
            if done.len() < grid.len() && job.out_of_time() {
                timing::note_unfinished(&format!("誤差の図 {} 点まで", done.len()));
                timing::save(&key, done.clone(), false);
                break;
            }
        }
        if done.len() == grid.len() {
            timing::save(&key, done.clone(), true);
        }
        if done.iter().all(|s| s.at.is_none()) {
            return Err(why.unwrap_or_else(|| "値のある点がありません".into()));
        }
        Ok(done)
    }

    /// 番号・刻み `v` の点
    fn at(&self, x: &mut Expander, v: f64) -> Result<Sample, String> {
        match &self.source {
            Source::Body { var, body, near, .. } => {
                // 基点 a のある刻みは、丸めた後の a + h と a の差（引き算に誤差は出ない）
                let put = near + v;
                let across = if *near == 0.0 { v } else { put - near };
                if across <= 0.0 {
                    return Err("刻みが小さすぎて、近づく先と同じ数になります".into());
                }
                let params = with(x.params, var, put);
                let hidden = |f: &mut dyn FnMut(&mut Expander) -> Result<Sample, String>| crate::expand::without_param(MOVING, || f(&mut Expander::new(x.defs, &params)));
                hidden(&mut |y| {
                    let at = components(y, body)?;
                    // 近づく先のある極限では、変数そのものが丸めた数ではない
                    let noise = noise::of(y, body, &at);
                    Ok(Sample { x: across, at: Some(at), noise })
                })
            }
            Source::Terms { name, .. } => {
                let at = components(x, &Expr::Index { name: name.clone(), index: Box::new(Expr::Num(v)) })?;
                let size = at.iter().fold(0.0f64, |m, v| m.max(v.abs()));
                Ok(Sample { x: v, at: Some(at), noise: 4.0 * f64::EPSILON * size })
            }
            _ => Err("内部エラー: 誤差の図の点".into()),
        }
    }
}

/// 分割を細かくしながら、和の値を並べる
fn summed(row: &Row, x: &mut Expander, sum: &Sum, rule: Rule, count: bool) -> Result<Vec<Sample>, String> {
    let get = |k: &str| row.settings.text(k).and_then(|t| t.trim().parse::<f64>().ok()).filter(|v| v.is_finite() && *v > 0.0);
    let (a, b) = sum.nodes.ends();
    // 調べる範囲は、番号の図なら小区間の数、幅の図なら |Δ|
    let most = if count { get("errTo") } else { get("errFrom").map(|h| (b - a) / h) }.unwrap_or(LAST);
    let least = if count { get("errFrom") } else { get("errTo").map(|h| (b - a) / h) }.unwrap_or(1.0);
    let key = timing::digest(&[&"convergence.sum", sum, &rule, &count, &most, &least, x.params, &current_defs(), row.settings]);
    let mut all = Vec::new();
    match sum.nodes.even() {
        // 1, 2, 3, 4, 6, 8, 12, … 個
        Some((lo, hi, _)) => {
            let mut n = 1.0;
            while n <= most * (1.0 + 1e-9) {
                for m in [n, 1.5 * n] {
                    if m.fract() == 0.0 && m >= least * (1.0 - 1e-9) && m <= most * (1.0 + 1e-9) {
                        let e = Expr::Op { op: "partition".into(), args: vec![Expr::list(vec![lo.clone(), hi.clone()]), Expr::Num(m)] };
                        all.push(super::super::partition::nodes_of(x, &e)?);
                    }
                }
                n *= 2.0;
            }
        }
        // 等分でなければ、今の分割から半分ずつ
        None => {
            let mut nodes = sum.nodes.clone();
            while (all.is_empty() || nodes.count() as f64 <= most) && all.len() < 40 {
                all.push(nodes.clone());
                match halved(x, &nodes) {
                    Some(d) => nodes = d,
                    None => break,
                }
            }
        }
    }
    let mut done: Vec<Sample> = match timing::resume(&key) {
        Resumed::Done(v) => {
            timing::save(&key, Vec::clone(&v), true);
            return Ok(v);
        }
        Resumed::Paused(v) => v,
        Resumed::Continue(v) => v.unwrap_or_default(),
    };
    let job = timing::job();
    let mut why = None;
    let share = if rule == Rule::Own { crate::expand::isolated(|| sum.even_share(x)) } else { None };
    while done.len() < all.len() {
        let nodes = &all[done.len()];
        let made = crate::expand::isolated(|| -> Result<(f64, f64), String> {
            let on = |s: f64| Sum { nodes: nodes.clone(), count: None, ..sum.with_share(s) };
            let sums: Vec<(f64, Sum)> = match rule {
                Rule::Own => {
                    let own = sum.on(nodes).or_else(|| share.map(on)).ok_or("書き並べた代表点は、ほかの分割に使えません")?;
                    vec![(1.0, own)]
                }
                r => r.parts().iter().map(|(w, s)| (*w, on(*s))).collect(),
            };
            let (mut v, mut size) = (0.0, 0.0);
            for (w, s) in &sums {
                let part = if s.kind == Kind::Tagged {
                    let e = s.value(x)?;
                    number(x, &e)?
                } else {
                    let e = s.extremes(x)?;
                    if e.done < nodes.count() {
                        return Err("上の和・下の和の計算が途中です".into());
                    }
                    if s.kind == Kind::Upper { e.upper } else { e.lower }
                };
                v += w * part;
                size += w * noise::weight(x, s);
            }
            Ok((v, 4.0 * f64::EPSILON * size))
        });
        let across = if count { nodes.count() as f64 } else { nodes.mesh() };
        done.push(match made {
            Ok((v, noise)) => Sample { x: across, at: v.is_finite().then(|| vec![v]), noise },
            Err(e) => {
                why.get_or_insert(e);
                Sample { x: across, at: None, noise: 0.0 }
            }
        });
        if done.len() < all.len() && job.out_of_time() {
            timing::note_unfinished(&format!("誤差の図 {} 点まで", done.len()));
            timing::save(&key, done.clone(), false);
            break;
        }
    }
    // 小片の数が違っても、丸めの大きさは同じくらい（粗い分割で、たまたま 0 の点だけを見たときに小さく見積もらない）
    let most = done.iter().map(|s| s.noise).fold(0.0, f64::max);
    done.iter_mut().for_each(|s| s.noise = most);
    if done.len() == all.len() {
        timing::save(&key, done.clone(), true);
    }
    if done.iter().all(|s| s.at.is_none()) {
        return Err(why.unwrap_or_else(|| "値のある点がありません".into()));
    }
    Ok(done)
}
