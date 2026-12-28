//! 自分で決めた密度・確率の行 $f_{X,Y}(x,y)=x+y\ (0\le x,y\le1)$・$p_X(k)=\frac k{10}\ (k=1,2,3,4)$・$F_X(x)=x^2$ で決まる乱数。
//!
//! # 読み（[`open`]。ほかの書き直しの前に 1 回）
//!
//! 添字が大文字の名前で、右辺がその引数の式（か、範囲つき）の行を「X の分布を決める行」と読み、命令の文に直す:
//!
//! | 行 | 直した文 |
//! |---|---|
//! | 名前をほかの行（$X\sim\dots$・$Y=X^2$・もっと多くの名前の同時密度）で決めていない | [`LAW`]: 分布を決める行 |
//! | 決めてある | [`CHECK`]: 同じ分布かを確かめる行。違えば、その名前を使う行も断る（書いた順で選ばない） |
//! | 右辺が引数を使わず範囲も無い $f_{X,Y}(x,y)=1$ | 等高線（決める行があれば、その式 $x+y=1,\ 0\le x\le1,\dots$） |
//!
//! $f_n(x)=x^n$ のように添字が小文字の行・$p_A(x)=\dots$（A と x が対応しない）は、今までの読みのまま。
//!
//! # 値
//!
//! - 全体の積分（とびとびの値なら和）が 1 でなければ、乱数として使う所で断る。何倍すれば密度になるかを言う（黙って割らない）
//! - 1 つの名前は、今までの「自分の密度」の表（[`Table::Density`]）、とびとびの値は確率つきの値の表（[`Table::Weighted`]）になる
//! - いくつかの名前の同時密度は、成分の節 [`JOINT`]（どの成分も同じ標本から引く）。とびとびなら、組の番号 1 つの乱数から成分を引く（[`PICK`]）
//! - 平均・確率・周辺の密度・条件つきの密度は、分数のままの積分（[`region`]）→ 数値の 2 重積分（[`super::pairs`]。[`numeric`]）→ 標本 の順

use super::expect::{atoms_of, nodes, Failure, How, Terms};
use super::words::is_condition;
use super::*;
use crate::exact::num::{rat_of_literal, Rat};
use crate::textbook::index_rows::has_letter;

pub(super) mod region;
mod reading;
mod rows;

use region::{Zone, Line, Stop, Sum};
pub(crate) use reading::{declares, open};
pub(super) use reading::claimed;
pub(super) use reading::Given;
pub(super) use rows::{clash, row};

/// 分布を決める行・確かめる行の命令
const LAW: &str = "@givenlaw(";
const CHECK: &str = "@lawcheck(";

/// 同時密度の成分の節: [`JOINT`], 表の番号, 何番目の成分か, 種, 名前の番号, 0, 標本の番号
pub(super) const JOINT: usize = 28;
/// 値の表から番号で引く節: [`PICK`], 表の番号, 番号, 0, 0, 0, 0
pub(super) const PICK: usize = 29;

/// 全体の積分・和が 1 と言える差
const NEAR: f64 = 1e-8;
/// 離散の値の組の数の目安
const WORLDS: usize = 4_000;

/// `i` 番目の名前の値の変数（利用者は書けない名前）
fn var(i: usize) -> String {
    format!("#g{i}")
}

/// 値の行 1 つ（区間）で書ける密度の、分数のままの形（変数は `#g0`）
pub(super) type Shape = Option<Vec<Zone>>;

/// 同時密度の表
pub(in crate::views) struct Joint {
    names: Vec<String>,
    /// 変数 `#g0`… の式
    body: Expr,
    prog: Program,
    cells: Shape,
    /// 1 つずつの分布（標本と、数値の積分の範囲に使う）
    sides: Vec<(Density, Program)>,
    /// 周辺の累積で測ったマス目の、重さの累積と、中のいちばん大きい比
    grid: usize,
    below: Vec<f64>,
    peaks: Vec<f64>,
}

impl Joint {
    /// 周辺の累積 `u` の点と、そこでの「同時密度 ÷ 周辺の密度の積」
    fn at(&self, u: &[f64]) -> (Vec<f64>, f64) {
        let p: Vec<f64> = u.iter().zip(&self.sides).map(|(u, s)| s.0.quantile(*u)).collect();
        let cols: Vec<&[f64]> = p.iter().map(std::slice::from_ref).collect();
        let mut out = [0.0];
        self.prog.eval_batch_real(&cols, &mut out);
        let apart: f64 = p.iter().zip(&self.sides).map(|(x, s)| {
            let mut v = [0.0];
            s.1.eval_batch_real(&[&[*x]], &mut v);
            v[0]
        }).product();
        let v = out[0] / apart;
        (p, if v.is_finite() && v > 0.0 { v } else { 0.0 })
    }

    /// マス目を選んでから、中を棄却法で（どの成分も、同じ標本の番号なら同じ組）
    fn sample(&self, d: &mut Draws, i: usize) -> f64 {
        let (n, k) = (self.sides.len(), self.grid);
        let total = self.below.last().copied().unwrap_or(0.0);
        for _ in 0..50 {
            let first = d.next() * total;
            let at = self.below.partition_point(|b| *b <= first).min(self.below.len() - 1);
            for _ in 0..100 {
                let mut rest = at;
                let u: Vec<f64> = (0..n).map(|_| {
                    let c = rest % k;
                    rest /= k;
                    (c as f64 + d.next()) / k as f64
                }).collect();
                let (p, v) = self.at(&u);
                if v > 0.0 && d.next() * self.peaks[at] <= v {
                    return p[i];
                }
            }
            // 範囲の角が少しだけ入るマスで当たらなければ、マスを選び直す
        }
        f64::NAN
    }
}

/// 節の値（[`super::rand_at_real`] から）
pub(super) fn draw_at(kind: usize, v: &[f64; 7]) -> f64 {
    match (kind, table(v[1] as u64).as_deref()) {
        (JOINT, Some(Table::Joint(j))) => j.sample(&mut Draws::new(v[3] as u64, v[4] as u64, 0, v[6] as u64), v[2] as usize),
        (PICK, Some(Table::Values(all, _))) => all.get(v[2] as usize).copied().unwrap_or(f64::NAN),
        _ => f64::NAN,
    }
}

// ---------------------------------------------------------------------------
// 分布を作る
// ---------------------------------------------------------------------------

/// 全体の積分・和
#[derive(Debug, Clone, PartialEq)]
enum Whole {
    One,
    /// 1 でない値と、その文・逆数の文
    Other(f64, String, String),
    Endless,
    Negative(Vec<f64>),
    /// 数値で確かめられない
    Unknown,
}

impl Given {
    fn title(&self) -> String {
        let head = match self.kind {
            Kind::Density => "f",
            Kind::Mass => "p",
            Kind::Below => "F",
        };
        let names: Vec<String> = self.names.iter().map(|n| crate::expand::pretty_name(n)).collect();
        format!("{head}_{}", if names.len() == 1 { names[0].clone() } else { format!("{{{}}}", names.join(",")) })
    }

    /// 引数に `at` を入れた右辺（分布関数なら、その微分）
    fn value(&self, x: &mut Expander, at: &[Expr]) -> Result<Expr, String> {
        if self.kind == Kind::Below {
            let slope = crate::diff::diff(&self.plain(x, &self.vars())?, &var(0))?;
            return Ok(slope.substitute(&|v| (v == var(0)).then(|| at[0].clone())));
        }
        self.plain(x, at)
    }

    /// 引数に `at` を入れた右辺
    fn plain(&self, x: &mut Expander, at: &[Expr]) -> Result<Expr, String> {
        // 右辺にも f_X(t)・E[X] を書ける
        let text = spoken(&self.body, &self.body, x.params).unwrap_or_else(|| self.body.clone());
        let e = crate::parser::parse_with(&text, &crate::expand::names()).map_err(|e| e.to_string())?;
        let find = |v: &str| self.letters.iter().position(|l| super::super::unwritten(l) == v).map(|k| at[k].clone());
        // 引数の文字 i・e は、式の中では定数と読まれている
        let e = e.rewrite(&|n: &Expr| match n {
            Expr::Const(Constant::I) => find("i"),
            Expr::Const(Constant::E) => find("e"),
            _ => None,
        });
        x.scalar(&e.substitute(&find)).map_err(explain)
    }

    fn vars(&self) -> Vec<Expr> {
        (0..self.names.len()).map(|k| Expr::Var(var(k))).collect()
    }

    /// 決めていない文字があれば、その誤り（全体が 1 になる値が分かれば、それも）
    fn missing(&self, e: &Expr, params: &Params) -> Option<String> {
        let own: Vec<String> = (0..self.names.len()).map(var).collect();
        let free: Vec<String> = free_vars(e, params).into_iter().filter(|v| !own.contains(v)).collect();
        let c = free.first()?;
        let shown = crate::expand::screen_name(c);
        let hint = (free.len() == 1 && self.kind != Kind::Mass)
            .then(|| region::cells(e, params).and_then(|cells| region::total(&cells, &own).ok()))
            .flatten()
            .and_then(|t| {
                // 全体 = 傾き × c（1 次で、c = 0 で 0）
                let at = |v: i64| t.put(c, &Line::number(Rat::from(v)))?.rational();
                let (a, b, d) = (at(0)?, at(1)?, at(2)?);
                (a.is_zero() && !b.is_zero() && &b + &b == d).then(|| (Rat::ONE / b).to_string())
            });
        Some(format!("変数 '{shown}' はここでは使えません（パラメータとして定義してください）{}", hint.map_or(String::new(), |v| format!("。全体の積分が 1 になるのは {shown} = {v} のときです"))))
    }
}

pub(super) use reading::Kind;

fn whole_of(total: Result<Sum, Stop>) -> Whole {
    match total {
        Err(Stop::Endless) => Whole::Endless,
        Err(Stop::Unknown) => Whole::Unknown,
        Ok(t) => match (t.rational(), t.value()) {
            (Some(r), _) if r == Rat::ONE => Whole::One,
            (Some(r), Some(v)) if !r.is_zero() => Whole::Other(v, r.to_string(), (Rat::ONE / r).to_string()),
            (_, Some(v)) => whole_near(v),
            _ => Whole::Unknown,
        },
    }
}

fn whole_near(v: f64) -> Whole {
    if !v.is_finite() {
        Whole::Endless
    } else if (v - 1.0).abs() <= NEAR {
        Whole::One
    } else {
        Whole::Other(v, format!("約 {}", short(v)), format!("約 {}", short(1.0 / v)))
    }
}

/// 続いた値の分布（表の番号と、全体の積分）。表は、どの値も 0 以上で、全体が 1 のときだけ
struct Made {
    id: Option<u64>,
    whole: Whole,
}

/// 1 変数の式（変数 [`SAMPLE`]）を、まとめて計算して表に
fn tabled(prog: &Program) -> Result<Density, Whole> {
    let last = std::cell::Cell::new(0.0);
    Density::new(&|xs, ys| prog.eval_batch_real(&[xs], ys)).map_err(|e| match e {
        DensityError::Negative(x) => {
            last.set(x);
            Whole::Negative(vec![x])
        }
        DensityError::Infinite => Whole::Endless,
        DensityError::Zero => Whole::Other(0.0, "0".into(), String::new()),
    })
}

/// 変数の名前を替えた範囲
fn renamed(cells: &[Zone], from: &str, to: &str) -> Option<Vec<Zone>> {
    region::put(cells, from, &Line::var(to))
}

/// 続いた値の 1 つの密度（変数 `#g0` の式）の表
fn single(e: &Expr, cells: Shape, params: &Params) -> Result<Made, String> {
    let body = e.substitute(&|v| (v == var(0)).then(|| Expr::Var(SAMPLE.into())));
    let prog = compile(&body, params)?;
    let exact = cells.as_ref().map(|c| whole_of(region::total(c, &[var(0)])));
    let mut whole = Whole::Unknown;
    let id = table_of(&format!("given\u{1}{}", print_of(&[&body], params)), || {
        let d = tabled(&prog).map_err(|w| {
            whole = w;
            String::new()
        })?;
        whole = match exact {
            Some(Whole::Unknown) | None => whole_near(d.total),
            Some(w) => w,
        };
        if whole != Whole::One {
            return Err(String::new());
        }
        Ok(Table::Density(d, Own { body: body.clone(), prog, given: Some(cells) }))
    });
    Ok(match id {
        Ok(id) => Made { id: Some(id), whole: Whole::One },
        Err(_) => Made { id: None, whole },
    })
}

/// 続いた値の分布の行の表
fn smooth(x: &mut Expander, g: &Given) -> Result<Made, String> {
    let vars = g.vars();
    let body = g.value(x, &vars)?;
    if random(&body) {
        return Err(format!("{} の式に、乱数は使えません", g.title()));
    }
    if let Some(e) = g.missing(&body, x.params) {
        return Err(e);
    }
    let names: Vec<String> = (0..vars.len()).map(var).collect();
    // 場合分けの外（値なし）は 0
    let cells = region::cells(&body, x.params);
    if vars.len() == 1 {
        return single(&body, cells, x.params);
    }
    let mut whole = match &cells {
        Some(c) => whole_of(region::total(c, &names)),
        None => Whole::Unknown,
    };
    if !matches!(whole, Whole::One) && cells.is_some() {
        return Ok(Made { id: None, whole });
    }
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let prog = Program::compile_with(&body, &refs, x.params)?;
    crate::expand::note_params(prog.used_params());
    let key = format!("joint\u{1}{}\u{1}{}", g.names.join(","), print_of(&[&body], x.params));
    let id = table_of(&key, || {
        let mut sides = Vec::new();
        for k in 0..vars.len() {
            // 表を作るときの注は、行の注にしない
            let Some(e) = crate::expand::isolated(|| side(x, &body, &cells, vars.len(), k)) else {
                whole = Whole::Unknown;
                return Err(String::new());
            };
            let e = e.substitute(&|v| (v == var(k)).then(|| Expr::Var(SAMPLE.into())));
            let prog = compile(&e, x.params)?;
            let d = tabled(&prog).map_err(|w| {
                whole = w;
                String::new()
            })?;
            if cells.is_none() {
                whole = whole_near(d.total);
                if whole != Whole::One {
                    return Err(String::new());
                }
            }
            sides.push((d, prog));
        }
        let n = sides.len();
        let grid = if n == 2 { 40 } else { (4_000f64.powf(1.0 / n as f64).floor() as usize).max(2) };
        let mut j = Joint { names: g.names.clone(), body: body.clone(), prog, cells: cells.clone(), sides, grid, below: Vec::new(), peaks: Vec::new() };
        let spots = [0.02, 0.5, 0.98];
        let mut sum = 0.0;
        for c in 0..grid.pow(n as u32) {
            let (mut own, mut peak) = (0.0, 0.0f64);
            for s in 0..3usize.pow(n as u32) {
                let u: Vec<f64> = (0..n).map(|i| ((c / grid.pow(i as u32) % grid) as f64 + spots[s / 3usize.pow(i as u32) % 3]) / grid as f64).collect();
                let (p, v) = j.at(&u);
                let cols: Vec<&[f64]> = p.iter().map(std::slice::from_ref).collect();
                let mut here = [0.0];
                j.prog.eval_batch_real(&cols, &mut here);
                if here[0] < -1e-12 {
                    whole = Whole::Negative(p);
                    return Err(String::new());
                }
                own += v;
                peak = peak.max(v);
            }
            sum += own;
            j.below.push(sum);
            j.peaks.push(1.2 * peak);
        }
        if !(sum > 0.0) {
            whole = Whole::Unknown;
            return Err(String::new());
        }
        Ok(Table::Joint(j))
    });
    match id {
        Ok(id) => Ok(Made { id: Some(id), whole: Whole::One }),
        Err(e) if e.is_empty() => Ok(Made { id: None, whole }),
        Err(e) => Err(e),
    }
}

/// `k` 番目だけの密度の式（変数は `#g{k}`）
fn side(x: &mut Expander, body: &Expr, cells: &Shape, n: usize, k: usize) -> Option<Expr> {
    if let Some(c) = cells {
        let mut now = c.clone();
        for i in (0..n).filter(|i| *i != k) {
            now = region::over(&now, &var(i)).ok()?;
        }
        return region::expr(&now);
    }
    (n == 2).then(|| across(x, body, &var(1 - k))).flatten()
}

/// $\int_{-\infty}^\infty e\,dt$ の式。場合分けの条件が $t$ の 2 次までなら、端をその根にする（ほかは、場合分けのまま積分する）
fn across(x: &mut Expander, e: &Expr, t: &str) -> Option<Expr> {
    let params = x.params;
    let list = match e {
        Expr::Call(Func::Piece, _) => region::branches(e)?,
        e => vec![(Vec::new(), e.clone())],
    };
    let mut out: Option<Expr> = None;
    for (on, value) in list {
        if value == num(0.0) || matches!(value, Expr::Num(v) if v.is_nan()) {
            continue;
        }
        let (mut low, mut high, mut free, mut rest) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for m in on {
            if !m.uses_var(t) {
                free.push(m);
                continue;
            }
            match region::sum(&m, params).and_then(|s| s.square(t)) {
                Some((a, b, c)) if a.is_zero() => {
                    // b t + c ≥ 0（b は数）
                    let Some(k) = b.rational().filter(|k| !k.is_zero()) else {
                        rest.push(m);
                        continue;
                    };
                    let end = Expr::Neg(Box::new(div(c.expr()?, region::fraction(&k)?)));
                    if region::float(&k) > 0.0 { low.push(end) } else { high.push(end) }
                }
                Some((a, b, c)) if a.rational().is_some_and(|a| region::float(&a) < 0.0) => {
                    // 根の間: (−b ± √(b² − 4ac))/2a
                    let (a, b, c) = (a.expr()?, b.expr()?, c.expr()?);
                    let d = sub(bin(BinOp::Pow, b.clone(), num(2.0)), mul(num(4.0), mul(a.clone(), c)));
                    let root = call(Func::Sqrt, vec![call(Func::Max, vec![d.clone(), num(0.0)])]);
                    free.push(d);
                    let half = |r: Expr| div(sub(r, b.clone()), mul(num(2.0), a.clone()));
                    // a < 0 なので、+√ のほうが小さい
                    low.push(half(root.clone()));
                    high.push(half(Expr::Neg(Box::new(root))));
                }
                _ => rest.push(m),
            }
        }
        let pick = |list: Vec<Expr>, f: Func| list.into_iter().reduce(|a, b| call(f, vec![a, b]));
        let (low, high) = (pick(low, Func::Max), pick(high, Func::Min));
        if let (Some(a), Some(b)) = (&low, &high) {
            free.push(sub(b.clone(), a.clone()));
        }
        let gated = |on: Vec<Expr>, v: Expr| if on.is_empty() { v } else { call(Func::Piece, [vec![num(on.len() as f64), num(0.0)], on, vec![v, num(0.0), num(0.0), num(0.0)]].concat()) };
        let inside = gated(rest, value);
        let end = |e: Option<Expr>, far: f64| e.unwrap_or(num(far));
        let whole = x.scalar(&Expr::Binder { op: "int".into(), var: t.into(), args: vec![end(low, f64::NEG_INFINITY), end(high, f64::INFINITY)], body: Box::new(inside) }).ok()?;
        let part = gated(free, whole);
        out = Some(match out {
            Some(o) => add(o, part),
            None => part,
        });
    }
    Some(out.unwrap_or(num(0.0)))
}

/// とびとびの値の組と確率
struct Atoms {
    at: Vec<Vec<f64>>,
    p: Vec<f64>,
    exact: Option<Vec<Rat>>,
    /// 値が限りなくあって、十分小さくなる所まで並べたか
    endless: bool,
}

/// 番号 1 つの向きに調べる広さの目安
const FAR: i64 = 1 << 15;

fn listed(x: &mut Expander, g: &Given) -> Result<(Atoms, Whole), String> {
    let vars = g.vars();
    let body = g.value(x, &vars)?;
    if random(&body) {
        return Err(format!("{} の式に、乱数は使えません", g.title()));
    }
    if let Some(e) = g.missing(&body, x.params) {
        return Err(e);
    }
    let names: Vec<String> = (0..vars.len()).map(var).collect();
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let prog = Program::compile_with(&body, &refs, x.params)?;
    crate::expand::note_params(prog.used_params());
    let mut lists: Vec<Option<Vec<f64>>> = Vec::new();
    for l in &g.letters {
        lists.push(match g.lists.iter().find(|t| t.0 == *l) {
            None => None,
            Some((_, items)) => {
                let mut v = Vec::new();
                for t in items {
                    let e = crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| e.to_string())?;
                    let e = x.scalar(&e)?;
                    let k = constant(&e, x.params).ok_or_else(|| unknown(&e, x.params, "値の並び"))?;
                    if !v.contains(&k) {
                        v.push(k);
                    }
                }
                Some(v)
            }
        });
    }
    let values = |points: &[Vec<f64>]| -> Vec<f64> {
        let cols: Vec<Vec<f64>> = (0..vars.len()).map(|i| points.iter().map(|p| p[i]).collect()).collect();
        let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        let mut out = vec![0.0; points.len()];
        prog.eval_batch_real(&refs, &mut out);
        out
    };
    let mut out = Atoms { at: Vec::new(), p: Vec::new(), exact: None, endless: false };
    let open: Vec<usize> = (0..lists.len()).filter(|k| lists[*k].is_none()).collect();
    let points = |to: i64| -> Vec<Vec<f64>> {
        let mut all = vec![Vec::new()];
        for l in &lists {
            let own = l.clone().unwrap_or_else(|| (-to..=to).map(|k| k as f64).collect());
            all = all.iter().flat_map(|p: &Vec<f64>| own.iter().map(move |v| [p.as_slice(), &[*v]].concat())).collect();
        }
        all
    };
    // 広げても増えなくなるまで
    let limit = match open.len() {
        0 | 1 => FAR,
        2 => 256,
        _ => 24,
    };
    let (mut to, mut before) = (if open.len() > 1 { 24 } else { 64 }, f64::NAN);
    loop {
        let all = points(if open.is_empty() { 0 } else { to });
        let p = values(&all);
        if let Some(k) = p.iter().position(|v| *v < 0.0) {
            return Ok((out, Whole::Negative(all[k].clone())));
        }
        if p.iter().any(|v| v.is_infinite()) {
            return Ok((out, Whole::Endless));
        }
        let total: f64 = p.iter().filter(|v| v.is_finite()).sum();
        let done = open.is_empty() || (total - before).abs() <= 1e-16 * total;
        if done || to >= limit {
            // 上か下の端が書いてなければ、限りなく続く（合計が変わらない大きさの確率は並べない）
            out.endless = !open.is_empty() && !g.ends && p.iter().filter(|v| **v > 0.0).count() > 24;
            let least = if out.endless { 1e-17 * total } else { 0.0 };
            let kept: Vec<usize> = (0..all.len()).filter(|k| p[*k] > least).collect();
            out.at = kept.iter().map(|k| all[*k].clone()).collect();
            out.p = kept.iter().map(|k| p[*k]).collect();
            if !done {
                return Ok((out, if total > 0.0 { Whole::Unknown } else { Whole::Other(0.0, "0".into(), String::new()) }));
            }
            break;
        }
        before = total;
        to *= 2;
    }
    if !out.endless && out.at.len() <= WORLDS {
        out.exact = out.at.iter().map(|p| {
            let e = body.substitute(&|v| names.iter().position(|n| n == v).map(|k| num(p[k])));
            settled(&e, x.params)?.rational()
        }).collect();
    }
    let whole = match &out.exact {
        Some(p) => whole_of(Ok(Sum::number(p.iter().fold(Rat::ZERO, |s, p| s + p)))),
        None => whole_near(out.p.iter().sum()),
    };
    Ok((out, whole))
}

/// 数だけの式の、分数の値（条件は数で決めてから）
fn settled(e: &Expr, params: &Params) -> Option<Sum> {
    match e {
        Expr::Call(Func::Piece, args) => {
            let v: Vec<f64> = args.iter().map(|a| constant(a, params).unwrap_or(f64::NAN)).collect();
            match crate::functions::piece_index(v.len(), |k| v[k]) {
                Some(k) => settled(&args[k], params),
                None => Some(Sum::default()),
            }
        }
        // 二項係数など、整数になる値
        Expr::Call(f, args) if !matches!(f, Func::Exp) => {
            let args = args.iter().map(|a| settled(a, params)?.rational()).collect::<Option<Vec<_>>>()?;
            let v = constant(&call(*f, args.iter().map(region::fraction).collect::<Option<_>>()?), params)?;
            // 整数の引数で整数になるものだけ（√2 などの丸めた値を分数にしない）
            let fine = args.iter().all(|a| a.denominator().to_string() == "1") && v.fract() == 0.0 && v.abs() < 1e15;
            Some(Sum::number(rat_of_literal(v).filter(|_| fine)?))
        }
        Expr::Neg(a) => Some(Sum::default().plus(&settled(a, params)?, &Rat::from(-1))),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div), a, b) => {
            let (a, b) = (settled(a, params)?, settled(b, params)?);
            match op {
                BinOp::Add => Some(a.plus(&b, &Rat::ONE)),
                BinOp::Sub => Some(a.plus(&b, &Rat::from(-1))),
                BinOp::Mul => a.times(&b),
                _ => {
                    let b = b.rational().filter(|b| !b.is_zero())?;
                    Some(Sum::default().plus(&a, &(Rat::ONE / b)))
                }
            }
        }
        e => region::sum(e, params),
    }
}

/// 使えない分布の、わけの文
fn refusal(g: &Given, whole: &Whole) -> String {
    let title = g.title();
    let (what, name) = if g.kind == Kind::Mass { ("確率の合計", "確率の分布") } else { ("全体の積分", "密度") };
    match whole {
        Whole::One => String::new(),
        Whole::Other(v, text, other) if *v > 0.0 => format!("{title} は{name}ではありません: {what}が {text} です（1 でなければなりません）。{other} 倍すれば{name}になります"),
        Whole::Other(..) => format!("{title} は{name}ではありません: {what}が 0 です"),
        Whole::Endless => format!("{title} は{name}ではありません: {what}が有限になりません（{} のように、範囲を書いてください）", if g.kind == Kind::Mass { "k = 1, 2, 3" } else { "0 ≤ x ≤ 1" }),
        Whole::Negative(at) => format!("{title} は{name}ではありません: 値が負の所があります（{} の近く）", place(g, at)),
        Whole::Unknown if g.kind == Kind::Mass => format!("{title} の{what}が 1 になるかを、確かめられません（番号を {FAR} まで足しても、合計が落ち着きません）"),
        Whole::Unknown => format!("{title} の{what}が 1 になるかを、確かめられません（1 次か 2 次の不等式で決まる範囲の、多項式・e の累乗の式なら確かめられます）"),
    }
}

fn place(g: &Given, at: &[f64]) -> String {
    let one = |(l, v): (&String, &f64)| format!("{} = {}", crate::expand::pretty_name(l), short(*v));
    g.letters.iter().zip(at).map(one).collect::<Vec<_>>().join(", ")
}

/// 決めた名前 `of.name` の、式の中での値
pub(super) fn value(x: &mut Expander, line: &str, g: &Given, of: &Use) -> Result<Val, String> {
    if of.index.is_some() {
        return Err(format!("乱数 {} には番号がありません", of.name));
    }
    let i = g.names.iter().position(|n| super::super::unwritten(n) == of.name).ok_or("内部エラー: 決めた分布の名前")?;
    let tail = |k: f64| [num(seed_of(line)), num(fieldnum::rng::name_id(&format!("#given{}", g.names.join(","))) as f64), num(k), sample_expr()];
    if g.kind == Kind::Mass {
        let (atoms, whole) = listed(x, g)?;
        if whole != Whole::One {
            return Err(refusal(g, &whole));
        }
        let single = g.names.len() == 1;
        let values: Vec<f64> = if single { atoms.at.iter().map(|p| p[0]).collect() } else { (0..atoms.at.len()).map(|k| k as f64).collect() };
        let id = table_of(&timing::digest(&[&"weighted", &values, &atoms.p, &atoms.endless]), || Ok(Table::Weighted(Weighted::new(values.clone(), atoms.p.clone(), atoms.exact.clone()))))?;
        let node = rand_node([num(FROM_TABLE as f64), num(id as f64), num(0.0)].into_iter().chain(tail(0.0)).collect());
        if single {
            return Ok(Val::S(node));
        }
        let column: Vec<f64> = atoms.at.iter().map(|p| p[i]).collect();
        let id = values_table(&column)?;
        return Ok(Val::S(rand_node(vec![num(PICK as f64), num(id as f64), node])));
    }
    let made = smooth(x, g)?;
    let Some(id) = made.id else { return Err(refusal(g, &made.whole)) };
    let kind = if g.names.len() == 1 { FROM_TABLE } else { JOINT };
    Ok(Val::S(rand_node([num(kind as f64), num(id as f64), num(if kind == JOINT { i as f64 } else { 0.0 })].into_iter().chain(tail(0.0)).collect())))
}

/// 確率つきの値の表
pub(in crate::views) struct Weighted {
    pub(super) at: Vec<f64>,
    pub(super) p: Vec<f64>,
    exact: Option<Vec<Rat>>,
}

impl Weighted {
    /// 値の小さい順に並べる
    fn new(at: Vec<f64>, p: Vec<f64>, exact: Option<Vec<Rat>>) -> Weighted {
        let mut order: Vec<usize> = (0..at.len()).collect();
        order.sort_by(|a, b| at[*a].total_cmp(&at[*b]));
        Weighted { exact: exact.map(|e| order.iter().map(|k| e[*k].clone()).collect()), p: order.iter().map(|k| p[*k]).collect(), at: order.iter().map(|k| at[*k]).collect() }
    }

    /// $P(X\le v)$（`strict` なら $P(X<v)$）
    pub(super) fn below(&self, v: f64, strict: bool) -> f64 {
        let v = v + snap(v) * if strict { -1.0 } else { 1.0 };
        let n = self.at.partition_point(|a| *a <= v);
        // 全部の値なら、丸めの無い 1
        if n == self.at.len() { 1.0 } else { self.p[..n].iter().sum() }
    }

    pub(super) fn sample(&self, u: f64) -> f64 {
        let mut sum = 0.0;
        for (a, p) in self.at.iter().zip(&self.p) {
            sum += p;
            if u < sum {
                return *a;
            }
        }
        self.at.last().copied().unwrap_or(f64::NAN)
    }

    pub(super) fn moments(&self) -> (f64, f64) {
        let m: f64 = self.at.iter().zip(&self.p).map(|(a, p)| a * p).sum();
        (m, self.at.iter().zip(&self.p).map(|(a, p)| p * (a - m) * (a - m)).sum())
    }
}

// ---------------------------------------------------------------------------
// 平均・確率
// ---------------------------------------------------------------------------

fn kind_of(node: &Expr) -> Option<(usize, u64)> {
    let Expr::Call(Func::RandAt, args) = node else { return None };
    let (Expr::Num(kind), Expr::Num(id)) = (&args[0], &args[1]) else { return None };
    Some((*kind as usize, *id as u64))
}

/// 自分で決めた分布の乱数の入った式か
pub(super) fn involved(e: &Expr) -> bool {
    let mut found = false;
    walk(e, &mut |n| {
        found |= kind_of(n).is_some_and(|(k, id)| match k {
            JOINT | PICK => true,
            FROM_TABLE => matches!(table(id).as_deref(), Some(Table::Weighted(_)) | Some(Table::Density(_, Own { given: Some(_), .. }))),
            _ => false,
        });
        found
    });
    found
}

/// 式の中の乱数の節（同時密度の成分も）。ほかの形の乱数があれば `None`
fn draws(es: &[Expr]) -> Option<Vec<Expr>> {
    let mut out: Vec<Expr> = Vec::new();
    for e in es {
        let mut inside: Vec<Expr> = Vec::new();
        let plain = e.rewrite(&|n: &Expr| kind_of(n).is_some_and(|k| k.0 == JOINT).then(|| num(0.0)));
        walk(e, &mut |n| {
            let hit = kind_of(n).is_some_and(|k| k.0 == JOINT);
            if hit && !inside.contains(n) {
                inside.push(n.clone());
            }
            hit
        });
        inside.extend(nodes(&plain)?);
        for n in inside {
            if !out.contains(&n) {
                out.push(n);
            }
        }
    }
    Some(out)
}

/// 続いた値の節を変数にした、分数のままの場所
struct Space {
    /// 節と、替える変数
    swaps: Vec<(Expr, String)>,
    /// 積分する変数の全部（使っていない成分も）
    vars: Vec<String>,
    cells: Vec<Zone>,
}

impl Space {
    fn new(list: &[Expr], params: &Params) -> Option<Space> {
        let mut out = Space { swaps: Vec::new(), vars: Vec::new(), cells: vec![Zone { on: Vec::new(), value: Sum::number(Rat::ONE) }] };
        let mut done: Vec<Expr> = Vec::new();
        for (k, n) in list.iter().enumerate() {
            let (kind, id) = kind_of(n)?;
            if kind == JOINT {
                let Expr::Call(_, args) = n else { return None };
                let t = table(id)?;
                let Table::Joint(j) = &*t else { return None };
                let Expr::Num(i) = args[2] else { return None };
                // 同じ組の成分は、同じ変数の並びに
                let mut whole = args.clone();
                whole[2] = num(0.0);
                let whole = call(Func::RandAt, whole);
                let at = done.iter().position(|d| *d == whole);
                let g = at.unwrap_or(done.len());
                let name = |i: usize| format!("#s{g}_{i}");
                if at.is_none() {
                    done.push(whole);
                    let mut own = j.cells.clone()?;
                    for i in 0..j.names.len() {
                        own = renamed(&own, &var(i), &name(i))?;
                        out.vars.push(name(i));
                    }
                    out.cells = region::product(&out.cells, &own)?;
                }
                out.swaps.push((n.clone(), name(i as usize)));
                continue;
            }
            let v = format!("#d{k}");
            let own = if kind == FROM_TABLE {
                match &*table(id)? {
                    Table::Density(_, Own { given: Some(c), .. }) => renamed(c.as_ref()?, &var(0), &v)?,
                    _ => return None,
                }
            } else {
                named(n, &v, params)?
            };
            out.cells = region::product(&out.cells, &own)?;
            out.vars.push(v.clone());
            out.swaps.push((n.clone(), v));
        }
        Some(out)
    }

    fn put(&self, e: &Expr) -> Expr {
        e.rewrite(&|n: &Expr| self.swaps.iter().find(|s| s.0 == *n).map(|s| Expr::Var(s.1.clone())))
    }

    /// 因子を掛けた範囲
    fn with(&self, factors: &[Expr], params: &Params) -> Option<Vec<Zone>> {
        factors.iter().try_fold(self.cells.clone(), |c, f| region::product(&c, &region::cells(&self.put(f), params)?))
    }
}

/// 名前のある分布のうち、「多項式 × e の 1 次式乗」の密度
fn named(node: &Expr, v: &str, params: &Params) -> Option<Vec<Zone>> {
    let (d, _) = law_of_node(node)?;
    let x = || Expr::Var(v.into());
    let whole = |k: f64| k.fract() == 0.0 && (1.0..=12.0).contains(&k);
    let on = |margins: Vec<Expr>, body: Expr| call(Func::Piece, [vec![num(margins.len() as f64), num(0.0)], margins, vec![body, num(0.0), num(0.0), num(0.0)]].concat());
    let power = |b: Expr, k: f64| bin(BinOp::Pow, b, num(k));
    let factorial = |k: f64| (1..=k as u32).map(f64::from).product::<f64>();
    let e = match d {
        Dist::Uniform { a, b } => on(vec![sub(x(), num(a)), sub(num(b), x())], div(num(1.0), sub(num(b), num(a)))),
        Dist::Exp { rate } => on(vec![x()], mul(num(rate), call(Func::Exp, vec![mul(num(-rate), x())]))),
        Dist::Gamma { k, theta } if whole(k) => on(vec![x()], div(mul(power(x(), k - 1.0), call(Func::Exp, vec![Expr::Neg(Box::new(div(x(), num(theta))))])), mul(num(factorial(k - 1.0)), power(num(theta), k)))),
        Dist::Beta { a, b } if whole(a) && whole(b) => {
            let c = factorial(a + b - 1.0) / factorial(a - 1.0) / factorial(b - 1.0);
            on(vec![x(), sub(num(1.0), x())], mul(num(c.round()), mul(power(x(), a - 1.0), power(sub(num(1.0), x()), b - 1.0))))
        }
        _ => return None,
    };
    region::cells(&e, params)
}

/// 離散の節の値と、分数の確率
fn exact_atoms(node: &Expr) -> Option<Vec<(f64, Rat)>> {
    let (kind, id) = kind_of(node)?;
    if kind != FROM_TABLE {
        return None;
    }
    match &*table(id)? {
        Table::Weighted(w) => Some(w.at.iter().copied().zip(w.exact.clone()?).collect()),
        Table::Values(v, _) => Some(v.iter().map(|v| (*v, Rat::ONE / Rat::from(v_count(node)))).collect()),
        _ => None,
    }
}

fn v_count(node: &Expr) -> i64 {
    atoms_of(node).map_or(1, |a| a.len() as i64)
}

/// 因子の積の平均を、分数（と e の累乗）のまま。自分で決めた乱数が無いか、形が合わなければ `None`
fn exact(factors: &[Expr], params: &Params) -> Option<Result<Sum, Stop>> {
    if !factors.iter().any(involved) || factors.iter().any(|f| !free_vars(f, params).is_empty()) {
        return None;
    }
    let all = draws(factors)?;
    let (jumps, smooth): (Vec<Expr>, Vec<Expr>) = all.into_iter().partition(|n| kind_of(n).is_none_or(|k| k.0 != JOINT) && atoms_of(n).is_some());
    let lists = jumps.iter().map(exact_atoms).collect::<Option<Vec<_>>>()?;
    let size = lists.iter().map(Vec::len).fold(1usize, usize::saturating_mul);
    if size > if smooth.is_empty() { WORLDS } else { 200 } {
        return None;
    }
    let space = Space::new(&smooth, params)?;
    let mut out = Sum::default();
    for k in 0..size {
        let (mut rest, mut chance) = (k, Rat::ONE);
        let at: Vec<f64> = lists.iter().map(|l| {
            let (v, p) = &l[rest % l.len()];
            rest /= l.len();
            chance = &chance * p;
            *v
        }).collect();
        let put = |e: &Expr| {
            let e = e.rewrite(&|n: &Expr| jumps.iter().position(|j| j == n).map(|j| num(at[j])));
            e.rewrite(&|n: &Expr| match n {
                Expr::Call(Func::RandAt, a) if kind_of(n).is_some_and(|k| k.0 == PICK) && matches!(a[2], Expr::Num(_)) => constant(n, params).map(num),
                _ => None,
            })
        };
        let now: Vec<Expr> = factors.iter().map(put).collect();
        let (fixed, moving): (Vec<Expr>, Vec<Expr>) = now.into_iter().partition(|f| !random(f));
        // 条件（後ろの因子）が外れれば、値の無い量も見ない
        let mut value = Sum::number(chance);
        for f in fixed.iter().rev() {
            if value.is_zero() {
                break;
            }
            value = value.times(&settled(f, params)?)?;
        }
        if value.is_zero() {
            continue;
        }
        if !moving.is_empty() {
            match region::total(&space.with(&moving, params)?, &space.vars) {
                Ok(t) => value = value.times(&t)?,
                Err(e) => return Some(Err(e)),
            }
        }
        out = out.plus(&value, &Rat::ONE);
    }
    Some(Ok(out))
}

/// $e^t$。t が大きすぎる所（そこの密度は $e^{-700}$ より小さい）は、あふれないように止める
fn grown(t: Expr) -> Expr {
    call(Func::Exp, vec![call(Func::Min, vec![t, num(700.0)])])
}

/// 同時密度 1 つ（名前 2 つ）の因子の積の平均を、数値の 2 重積分で
fn numeric(factors: &[Expr], params: &Params) -> Option<f64> {
    let all = draws(factors)?;
    let mut joint: Option<(u64, Vec<Expr>)> = None;
    for n in &all {
        let (kind, id) = kind_of(n)?;
        if kind != JOINT {
            return None;
        }
        let Expr::Call(_, args) = n else { return None };
        joint = Some((id, args.clone())).filter(|_| joint.as_ref().is_none_or(|j| j.0 == id && j.1[3..] == args[3..]));
        joint.as_ref()?;
    }
    let (id, args) = joint?;
    let t = table(id)?;
    let Table::Joint(j) = &*t else { return None };
    if j.sides.len() != 2 {
        return None;
    }
    // 成分ごとの、一様な乱数 u からの置き換えと、その傾き
    let maps: Vec<Vec<(Expr, Expr)>> = (0..2).map(|i| {
        let d = &j.sides[i].0;
        let [lo, a, m, b, hi] = [0.0, 0.25, 0.5, 0.75, 1.0].map(|u| d.quantile(u));
        let wide = 60.0 * (b - a).max(1e-300);
        let unit = |from: f64, to: f64| {
            let id = fieldnum::rng::name_id(&format!("#unit{i}")) as f64;
            rand_node(vec![num(laws::find("U").map_or(1.0, |k| k.0 as f64)), num(from), num(to), num(0.0), num(id), num(0.0), Expr::Var(SAMPLE.into())])
        };
        // 端から遠くへ: x = 端 ± s·u/(1 − u)
        let far = |from: f64, way: f64| {
            let u = unit(0.0, 1.0);
            let rest = sub(num(1.0), u.clone());
            (add(num(from), div(mul(num(way), u), rest.clone())), div(num(way.abs()), bin(BinOp::Pow, rest, num(2.0))))
        };
        // 裾の軽い分布は、似た形の分布で引く（重さ = 密度 ÷ その分布の密度）
        let light = |end: f64| (end - m).abs() < 12.0 * (b - a);
        let drawn = |name: &str, p: f64, q: f64| {
            let id = fieldnum::rng::name_id(&format!("#like{i}")) as f64;
            rand_node(vec![num(laws::find(name).map_or(0.0, |k| k.0 as f64)), num(p), num(q), num(0.0), num(id), num(0.0), Expr::Var(SAMPLE.into())])
        };
        let ends = [m - lo < wide, hi - m < wide];
        if ends == [false, false] && d.var > 0.0 && light(d.quantile(1e-9)) && light(d.quantile(1.0 - 1e-9)) {
            let n = drawn("N", d.mean, d.var);
            let off = bin(BinOp::Pow, sub(n.clone(), num(d.mean)), num(2.0));
            return vec![(n, mul(num((std::f64::consts::TAU * d.var).sqrt()), grown(div(off, num(2.0 * d.var)))))];
        }
        if ends == [true, false] && d.mean > lo && d.var.is_finite() && (d.quantile(1.0 - 1e-9) - m) < 60.0 * (b - a) {
            let rate = 1.0 / (d.mean - lo);
            let n = drawn("Exp", rate, 0.0);
            let at = if lo == 0.0 { n.clone() } else { add(num(lo), n.clone()) };
            return vec![(at, div(grown(mul(num(rate), n)), num(rate)))];
        }
        match (m - lo < wide, hi - m < wide) {
            (true, true) => vec![(unit(lo, hi), num(hi - lo))],
            (true, false) => vec![far(lo, b - a)],
            (false, true) => vec![far(hi, a - b)],
            _ => vec![far(m, b - a), far(m, a - b)],
        }
    }).collect();
    let mut total = 0.0;
    for p in &maps[0] {
        for q in &maps[1] {
            let place = [&p.0, &q.0];
            let body = apart(&j.body.substitute(&|v| (0..2).find(|i| var(*i) == v).map(|i| place[i].clone())));
            let own = factors.iter().map(|f| {
                f.rewrite(&|n: &Expr| match (kind_of(n), n) {
                    (Some((JOINT, _)), Expr::Call(_, a)) if a[3..] == args[3..] => (0..2).find(|i| a[2] == num(*i as f64)).map(|i| place[i].clone()),
                    _ => None,
                })
            });
            let whole = own.chain([body, p.1.clone(), q.1.clone()]).reduce(mul)?;
            total += Terms::new(None, params).total(&whole).ok()?;
        }
    }
    Some(total)
}

/// 場合が 1 つの密度を、条件（1 か 0）× 値に
fn apart(e: &Expr) -> Expr {
    let Expr::Call(Func::Piece, args) = e else { return e.clone() };
    let Expr::Num(k) = args[0] else { return e.clone() };
    let k = k as usize;
    let end = args.len();
    let rest = &args[3 + k..];
    let zero = |e: &Expr| matches!(e, Expr::Num(v) if *v == 0.0 || v.is_nan());
    if end > 3 + k && !(rest.len() == 3 && rest.iter().all(zero)) {
        return e.clone();
    }
    let on = call(Func::Piece, [&args[..2 + k], &[num(1.0), num(0.0), num(0.0), num(0.0)]].concat());
    mul(args[2 + k].clone(), on)
}

type Found = Result<(f64, How), Failure>;

/// 別々の行で分布を決めた乱数を一緒に使うときの注
fn apart_note(factors: &[Expr]) {
    let mut laws: Vec<String> = Vec::new();
    for f in factors {
        walk(f, &mut |n| {
            if let (true, Expr::Call(_, a)) = (kind_of(n).is_some_and(|k| k.0 != PICK) && involved(n), n) {
                let key = format!("{:?}", &a[3..6]);
                if !laws.contains(&key) {
                    laws.push(key);
                }
                return true;
            }
            false
        });
    }
    if laws.len() > 1 {
        crate::expand::add_note("別々の行で分布を決めた乱数は、互いに独立とみています（独立でなければ、同時密度の行を書いてください）");
    }
}

/// 因子の積の平均。求められなければ [`Failure::Unknown`]
fn average(factors: &[Expr], params: &Params) -> Found {
    apart_note(factors);
    match exact(factors, params) {
        Some(Ok(s)) => return s.value().filter(|v| v.is_finite()).map(|v| (v, How::Sum)).ok_or(Failure::Unknown),
        // 発散する項が 1 つでもあれば、量の全部は無限大か決まらない（0 以上の因子だけなら無限大）
        Some(Err(Stop::Endless)) => return Err(Failure::Endless),
        _ => {}
    }
    numeric(factors, params).map(|v| (v, How::Integral)).ok_or(Failure::Unknown)
}

/// 平均（`square` なら分散）を、条件つきでも。自分で決めた乱数が無いか、求められなければ `None`
pub(super) fn moment(e: &Expr, cond: Option<&Expr>, square: bool, params: &Params) -> Option<Result<Found, String>> {
    if !involved(e) && !cond.is_some_and(involved) {
        return None;
    }
    let with = |g: Vec<Expr>| -> Vec<Expr> { g.into_iter().chain(cond.cloned()).collect() };
    let run = || -> Found {
        let (p, mut how) = match cond {
            Some(c) => average(std::slice::from_ref(c), params)?,
            None => (1.0, How::Sum),
        };
        if p <= 0.0 {
            return Ok((f64::NAN, how));
        }
        let mut mean = |g: Vec<Expr>| -> Result<f64, Failure> {
            let (v, h) = average(&with(g), params)?;
            how = if h > how { h } else { how };
            Ok(v / p)
        };
        let m = mean(vec![e.clone()]);
        if !square {
            return m.map(|m| (m, how));
        }
        let m = m?;
        let off = sub(e.clone(), num(m));
        let v = match exact(&with(vec![e.clone(), e.clone()]), params) {
            // 分数のままなら、2 乗の平均 − 平均の 2 乗で桁が落ちない
            Some(Ok(_)) => return closed(Statistic::Var, &with(vec![e.clone()]), params).and_then(|s| Some((s.0.value()?, How::Sum))).ok_or(Failure::Unknown),
            _ => mean(vec![off.clone(), off])?,
        };
        Ok((v.max(0.0), how))
    };
    match run() {
        Err(Failure::Unknown) => None,
        Ok((v, _)) if v.is_nan() => Some(Err(moments::NEVER.into())),
        r => Some(Ok(r)),
    }
}

/// 2 つの量の共分散
pub(super) fn shared(a: &Expr, b: &Expr, params: &Params) -> Option<(f64, How)> {
    if !involved(a) && !involved(b) {
        return None;
    }
    let both = [a.clone(), b.clone()];
    if let Some((s, None)) = closed(Statistic::Cov, &both, params) {
        return s.value().map(|v| (v, How::Sum));
    }
    let ((p, _), (q, _)) = (average(&both[..1], params).ok()?, average(&both[1..], params).ok()?);
    average(&[sub(a.clone(), num(p)), sub(b.clone(), num(q))], params).ok()
}

/// 平均・分散・共分散・条件つきの確率の、分数のままの値（分子と、あれば分母）
fn closed(what: Statistic, parts: &[Expr], params: &Params) -> Option<(Sum, Option<Sum>)> {
    let mean = |f: &[Expr]| exact(f, params).and_then(Result::ok).or_else(|| f.iter().all(|e| !random(e)).then(|| f.iter().try_fold(Sum::number(Rat::ONE), |s, e| s.times(&settled(e, params)?))).flatten());
    // 数で割れるなら割る（e の累乗の入った分母は、分数の式のまま）
    let over = |a: Sum, b: Sum| -> Option<(Sum, Option<Sum>)> {
        match b.rational() {
            Some(r) if r.is_zero() => None,
            Some(r) => Some((Sum::default().plus(&a, &(Rat::ONE / r)), None)),
            None => Some((a, Some(b))),
        }
    };
    let minus = |a: Sum, b: Sum| a.plus(&b, &Rat::from(-1));
    match (what, parts) {
        (Statistic::Mean | Statistic::Ratio, [g]) => Some((mean(&[g.clone()])?, None)),
        (Statistic::Mean | Statistic::Ratio | Statistic::Given, [g, c]) => over(mean(&[g.clone(), c.clone()])?, mean(&[c.clone()])?),
        (Statistic::Var, [g]) => {
            let m = mean(&[g.clone()])?;
            Some((minus(mean(&[g.clone(), g.clone()])?, m.times(&m)?), None))
        }
        (Statistic::Var | Statistic::GivenVar, [g, c]) => {
            // (E[g²1]·p − E[g1]²)/p²
            let (s, m, p) = (mean(&[g.clone(), g.clone(), c.clone()])?, mean(&[g.clone(), c.clone()])?, mean(&[c.clone()])?);
            over(minus(s.times(&p)?, m.times(&m)?), p.times(&p)?)
        }
        (Statistic::Cov, [a, b]) => Some((minus(mean(&[a.clone(), b.clone()])?, mean(&[a.clone()])?.times(&mean(&[b.clone()])?)?), None)),
        _ => None,
    }
}

/// 厳密値の道に渡す式（自分で決めた乱数が無ければ外の `None`）
pub(super) fn form(what: Statistic, parts: &[Expr], params: &Params) -> Option<Option<Expr>> {
    if !parts.iter().any(involved) {
        return None;
    }
    let write = |(a, b): (Sum, Option<Sum>)| Some(match b {
        Some(b) => div(a.expr()?, b.expr()?),
        None => a.expr()?,
    });
    Some(match (what, parts) {
        (Statistic::Corr, [a, b]) => (|| {
            let one = |w: Statistic, p: &[Expr]| closed(w, p, params).and_then(write);
            let (p, q) = (one(Statistic::Var, std::slice::from_ref(a))?, one(Statistic::Var, std::slice::from_ref(b))?);
            if constant(&p, params)? <= 0.0 || constant(&q, params)? <= 0.0 {
                return None;
            }
            Some(div(one(Statistic::Cov, parts)?, call(Func::Sqrt, vec![mul(p, q)])))
        })(),
        _ => closed(what, parts, params).and_then(write),
    })
}

/// 条件の確率 $P(A)$・$P(A\mid B)$（`parts` は $\mathbf 1_{A\cap B}$ と $\mathbf 1_B$）。文字が残っていれば、その式
pub(super) fn chance(parts: &[Expr], params: &Params) -> Option<Result<(Expr, How), String>> {
    if !parts.iter().any(involved) {
        return None;
    }
    if parts.iter().any(|p| !free_vars(p, params).is_empty()) {
        // 続いた値だけなら、残った文字の式
        let list = draws(parts)?;
        if list.iter().any(|n| kind_of(n).is_none_or(|k| k.0 != JOINT) && atoms_of(n).is_some()) {
            return mixture(parts, params).map(Ok);
        }
        let space = Space::new(&list, params)?;
        let whole = |p: &Expr| space.vars.iter().try_fold(space.with(std::slice::from_ref(p), params)?, |c, v| region::over(&c, v).ok());
        let top = whole(&parts[0])?;
        let Some(b) = parts.get(1) else {
            tell(&top, &crate::expand::pretty_name);
            return Some(Ok((region::expr(&top)?, How::Sum)));
        };
        return Some(Ok((div(region::expr(&top)?, region::expr(&whole(b)?)?), How::Sum)));
    }
    let (whole, how) = match parts.get(1) {
        Some(b) => average(std::slice::from_ref(b), params).ok()?,
        None => (1.0, How::Sum),
    };
    if whole <= 0.0 {
        return Some(Err(moments::NEVER.into()));
    }
    let (v, h) = average(&parts[..1], params).ok()?;
    Some(Ok((num((v / whole).clamp(0.0, 1.0)), if h > how { h } else { how })))
}

/// 値が有限個の乱数だけの、文字の残った量の平均: 値ごとの和 $\sum_kp_k\,g(v_k)$（母関数 $E[s^X]$）
fn mixture(parts: &[Expr], params: &Params) -> Option<(Expr, How)> {
    const MOST: usize = 200;
    let names = draws(parts)?;
    let lists: Vec<Vec<(f64, Expr)>> = names.iter().map(|n| match exact_atoms(n) {
        Some(l) => l.iter().map(|(v, p)| Some((*v, region::fraction(p)?))).collect::<Option<_>>(),
        None => atoms_of(n).map(|l| l.into_iter().map(|(v, p)| (v, num(p))).collect()),
    }).collect::<Option<_>>()?;
    let size = lists.iter().map(Vec::len).fold(1usize, usize::saturating_mul);
    if names.is_empty() || size > MOST {
        return None;
    }
    let mut sums: Vec<Option<Expr>> = vec![None; parts.len()];
    for k in 0..size {
        let mut rest = k;
        let mut chance: Option<Expr> = None;
        let at: Vec<f64> = lists.iter().map(|l| {
            let (v, p) = &l[rest % l.len()];
            rest /= l.len();
            chance = Some(chance.take().map_or(p.clone(), |c| mul(c, p.clone())));
            *v
        }).collect();
        for (s, p) in sums.iter_mut().zip(parts) {
            let g = p.rewrite(&|n: &Expr| names.iter().position(|m| m == n).map(|j| num(at[j])));
            // 組の番号から引いた成分は、数にする
            let g = g.rewrite(&|n: &Expr| kind_of(n).filter(|k| k.0 == PICK).and_then(|_| constant(n, params)).map(num));
            let t = mul(chance.clone()?, crate::diff::exactly(|| g.clone()));
            *s = Some(s.take().map_or(t.clone(), |o| add(o, t)));
        }
    }
    let mut sums = sums.into_iter().flatten();
    let first = sums.next()?;
    Some((sums.next().map_or(first.clone(), |b| div(first, b)), How::Sum))
}

/// 文字の残った量の平均（$E[s^X]$・$E[e^{tX}]$）
pub(super) fn lettered(x: &mut Expander, e: &Expr, cond: Option<&Expr>, spread: bool) -> Option<(Expr, How)> {
    if let Some(c) = cond.filter(|c| !spread && !free_vars(c, x.params).is_empty() && involved(c)) {
        // 値を文字で書いた条件 E[Y ∣ X=x] は、条件つきの密度の平均
        let Expr::Call(Func::Piece, args) = c else { return None };
        let (Expr::Num(1.0), Some(Expr::Neg(a))) = (&args[0], args.get(2)) else { return None };
        let Expr::Call(Func::Abs, d) = &**a else { return None };
        return given_value(e, &d[..1], &[num(0.0)], x.params);
    }
    if spread || cond.is_some() || !random(e) {
        return None;
    }
    let list = draws(std::slice::from_ref(e))?;
    if list.iter().all(|n| kind_of(n).is_some_and(|k| k.0 != JOINT) && atoms_of(n).is_some()) {
        // 名前のある分布で値が限りなくあるものは、並べた所までの和になるので使わない
        let ends = list.iter().all(|n| law_of_node(n).is_none_or(|(d, _)| d.whole_range().0.is_finite() && d.whole_range().1.is_finite()));
        return ends.then(|| mixture(std::slice::from_ref(e), x.params)).flatten();
    }
    if !involved(e) {
        return None;
    }
    // 多項式なら、分数のまま
    if let Some(space) = Space::new(&list, x.params) {
        let done = space.with(std::slice::from_ref(e), x.params).and_then(|c| space.vars.iter().try_fold(c, |c, v| region::over(&c, v).ok()));
        if let Some(c) = done {
            tell(&c, &crate::expand::pretty_name);
            return Some((region::expr(&c)?, How::Sum));
        }
    }
    // 1 つだけなら、密度を掛けた積分の式
    let [node] = list.as_slice() else { return None };
    let (node, e) = match kind_of(node)? {
        (JOINT, _) => {
            let own = alone(x, node)?;
            (own.clone(), e.rewrite(&|n: &Expr| (n == node).then(|| own.clone())))
        }
        _ => (node.clone(), e.clone()),
    };
    let t = table(kind_of(&node)?.1)?;
    let Table::Density(_, own) = &*t else { return None };
    const INNER: &str = "#inner";
    let on = e.rewrite(&|n: &Expr| (*n == node).then(|| Expr::Var(INNER.into())));
    let body = own.body.substitute(&|v| (v == SAMPLE).then(|| Expr::Var(INNER.into())));
    let whole = match apart(&body) {
        // 条件の中へ量を入れて、端を根から決める
        Expr::Bin(BinOp::Mul, value, gate) if matches!(*gate, Expr::Call(Func::Piece, _)) => {
            let Expr::Call(f, mut args) = *gate else { return None };
            let k = args.len() - 4;
            args[k] = mul(on, *value);
            call(f, args)
        }
        _ => mul(on, body),
    };
    across(x, &whole, INNER).map(|e| (e, How::Integral))
}

// ---------------------------------------------------------------------------
// 密度
// ---------------------------------------------------------------------------

/// 残った文字の式を、行の注にするために覚える（量だけの行 $f_X(x)$・$y=F_X(x)$ のとき）
fn tell(cells: &[Zone], name: &dyn Fn(&str) -> String) {
    if rows::telling() {
        rows::told(text(cells, name));
    }
}

/// 範囲ごとの値の文 `x + 1/2（0 ≤ x ≤ 1）、ほかは 0`（長すぎれば `None`）
fn text(cells: &[Zone], name: &dyn Fn(&str) -> String) -> Option<String> {
    let mut names: Vec<&String> = cells.iter().flat_map(|c| c.on.iter().flat_map(|l| l.at.keys())).collect();
    names.sort();
    names.dedup();
    let number = |r: &Rat| Sum::number(r.clone()).text(name);
    let parts: Vec<String> = match names.as_slice() {
        [] => cells.iter().map(|c| c.value.text(name)).collect(),
        [v] => region::intervals(cells, v)?.iter().map(|(a, b, s)| {
            let v = name(v);
            let on = match (a, b) {
                (Some(a), Some(b)) => format!("（{} ≤ {v} ≤ {}）", number(a), number(b)),
                (Some(a), None) => format!("（{v} ≥ {}）", number(a)),
                (None, Some(b)) => format!("（{v} ≤ {}）", number(b)),
                _ => String::new(),
            };
            format!("{}{on}", s.text(name))
        }).collect(),
        _ => match cells {
            [c] => vec![format!("{}（{}）", c.value.text(name), within(&c.on, name))],
            _ => return None,
        },
    };
    let whole = parts.join("、");
    let ranged = !names.is_empty();
    // スライダーの値で長さが変わっても、注の数は変えない
    let long = whole.chars().count() > 160;
    (!parts.is_empty()).then(|| if long { "長くなるので、書きません".into() } else if ranged { format!("{whole}。ほかの所は 0") } else { whole })
}

/// 範囲の文 `0 ≤ x ≤ 1, y ≥ 0, y − x ≥ 0`
fn within(on: &[Line], name: &dyn Fn(&str) -> String) -> String {
    let number = |r: &Rat| Sum::number(r.clone()).text(name);
    let mut ends: Vec<(String, Option<Rat>, Option<Rat>)> = Vec::new();
    let mut rest = Vec::new();
    for l in on {
        let (Some((v, a)), 1) = (l.at.iter().next(), l.at.len()) else {
            rest.push(format!("{} ≥ 0", region::line_text(l, name)));
            continue;
        };
        let at = -l.c.clone() / a;
        let k = ends.iter().position(|e| e.0 == *v).unwrap_or_else(|| {
            ends.push((v.clone(), None, None));
            ends.len() - 1
        });
        if *a > Rat::ZERO { ends[k].1 = Some(at) } else { ends[k].2 = Some(at) }
    }
    let side = |(v, a, b): &(String, Option<Rat>, Option<Rat>)| match (a, b) {
        (Some(a), Some(b)) => format!("{} ≤ {} ≤ {}", number(a), name(v), number(b)),
        (Some(a), None) => format!("{} ≥ {}", name(v), number(a)),
        (_, Some(b)) => format!("{} ≤ {}", name(v), number(b)),
        _ => name(v),
    };
    ends.iter().map(side).chain(rest).collect::<Vec<_>>().join(", ")
}

/// 条件つきの密度 $f_{Q\mid C}$（`qs` の初めの `k` 個が量、残りが条件）
pub(super) fn conditional(x: &mut Expander, qs: &[Expr], vs: &[Expr], k: usize) -> Option<Result<Expr, String>> {
    if !qs.iter().any(involved) || draws(qs)?.iter().any(|n| kind_of(n).is_none_or(|k| k.0 != JOINT) && atoms_of(n).is_some()) {
        return None;
    }
    let one = num(1.0);
    let ((a, top), (b, below)) = match (slice(x, &one, qs, vs)?, slice(x, &one, &qs[k..], &vs[k..])?) {
        (Ok(a), Ok(b)) => (a, b),
        (Err(e), _) | (_, Err(e)) => return Some(Err(e)),
    };
    if constant(&b, x.params) == Some(0.0) {
        return Some(Err("条件の値のところの密度が 0 なので、条件つきの密度は決まりません".into()));
    }
    let letters: Option<Vec<String>> = vs.iter().map(|v| if let Expr::Var(n) = v { Some(crate::expand::pretty_name(n)) } else { None }).collect();
    if let (true, Some([t]), Some([u]), Some(l)) = (rows::telling(), top.as_deref(), below.as_deref(), letters) {
        // 分母の文字は、条件の量だけの番号
        let name = |from: usize| {
            let l = l.clone();
            move |v: &str| v.strip_prefix("#v").and_then(|j| l.get(from + j.parse::<usize>().ok()?).cloned()).unwrap_or_else(|| crate::expand::pretty_name(v))
        };
        let wrap = |t: String| if t.contains(' ') { format!("({t})") } else { t };
        let shown = format!("{}/{}（{}）", wrap(t.value.text(&name(0))), wrap(u.value.text(&name(k))), within(&t.on, &name(0)));
        rows::told(Some(if shown.chars().count() > 160 { "長くなるので、書きません".into() } else { shown }));
    }
    Some(Ok(div(a, b)))
}

/// 組の成分の節 1 つの、それだけの分布の節
fn alone(x: &mut Expander, node: &Expr) -> Option<Expr> {
    let (JOINT, id) = kind_of(node)? else { return None };
    let Expr::Call(_, args) = node else { return None };
    let Expr::Num(i) = args[2] else { return None };
    let t = table(id)?;
    let Table::Joint(j) = &*t else { return None };
    let (n, i) = (j.names.len(), i as usize);
    let cells = match &j.cells {
        Some(c) => {
            let mut now = c.clone();
            for k in (0..n).filter(|k| *k != i) {
                now = region::over(&now, &var(k)).ok()?;
            }
            Some(renamed(&now, &var(i), &var(0))?)
        }
        None => None,
    };
    let e = match &cells {
        Some(c) => region::expr(c)?,
        None => crate::expand::isolated(|| side(x, &j.body, &None, n, i))?.substitute(&|v| (v == var(i)).then(|| Expr::Var(var(0)))),
    };
    let id = single(&e, cells, x.params).ok()?.id?;
    let mut args = args.clone();
    (args[0], args[1], args[2], args[4]) = (num(FROM_TABLE as f64), num(id as f64), num(0.0), num(fieldnum::rng::name_id(&format!("#alone{id}/{i}")) as f64));
    Some(call(Func::RandAt, args))
}

/// 量 `qs` が値 `vs` になる所の $\int w\,f$（`weight` を掛けた、残りの成分の積分）。分数のままなら範囲も返す
fn slice(x: &mut Expander, weight: &Expr, qs: &[Expr], vs: &[Expr]) -> Option<Result<(Expr, Option<Vec<Zone>>), String>> {
    let params = x.params;
    let list = draws(&[qs, std::slice::from_ref(weight)].concat())?;
    let out = |k: usize| format!("#v{k}");
    let back = |e: Expr| e.substitute(&|v| (0..vs.len()).find(|k| out(*k) == v).map(|k| vs[k].clone()));
    // 1 次式を値について解く: 変数と、替える 1 次式。傾きの積も
    let solve = |own: &[Expr]| -> Option<Result<(Vec<(String, Line)>, Rat), String>> {
        let mut lines: Vec<Line> = own.iter().map(|q| region::line(q, params)).collect::<Option<_>>()?;
        let (mut found, mut size): (Vec<(String, Line)>, Rat) = (Vec::new(), Rat::ONE);
        for k in 0..lines.len() {
            let l = lines[k].clone();
            let Some((v, a)) = l.at.iter().find(|t| t.0.starts_with("#s") || t.0.starts_with("#d")) else {
                return Some(Err(if own.len() == 1 { "この量は 1 つの決まった値なので、密度がありません" } else { "この組の値は、いつも 1 本の直線（か平面）の上にあるので、密度がありません" }.into()));
            };
            // v = (値 − 残り)/a
            let to = l.solved(v, &Line::var(&out(k)));
            size = size * a;
            for o in lines.iter_mut().skip(k + 1) {
                *o = o.put(v, &to);
            }
            for f in found.iter_mut() {
                f.1 = f.1.put(v, &to);
            }
            found.push((v.clone(), to));
        }
        Some(Ok((found, size)))
    };
    if let Some(space) = Space::new(&list, params) {
        let own: Vec<Expr> = qs.iter().map(|q| space.put(q)).collect();
        if let Some(found) = solve(&own) {
            let (found, size) = match found {
                Ok(f) => f,
                Err(e) => return Some(Err(e)),
            };
            let run = || -> Option<Vec<Zone>> {
                let mut cells = space.with(std::slice::from_ref(weight), params)?;
                for (v, to) in &found {
                    cells = region::put(&cells, v, to)?;
                }
                for v in space.vars.iter().filter(|v| !found.iter().any(|f| f.0 == **v)) {
                    cells = region::over(&cells, v).ok()?;
                }
                let shrink = Sum::number(Rat::ONE / region::size(&size));
                region::product(&cells, &[Zone { on: Vec::new(), value: shrink }])
            };
            if let Some(cells) = run() {
                return Some(Ok((back(region::expr(&cells)?), Some(cells))));
            }
        }
    }
    // 名前 2 つの同時密度 1 つ: 残りの成分の数値の積分
    let (_, id) = kind_of(list.first()?).filter(|k| k.0 == JOINT)?;
    let t = table(id)?;
    let Table::Joint(j) = &*t else { return None };
    let Expr::Call(_, first) = &list[0] else { return None };
    if j.names.len() != 2 {
        return None;
    }
    let name = |i: usize| format!("#s0_{i}");
    let mut fine = true;
    let put = |e: &Expr| e.rewrite(&|n: &Expr| match (kind_of(n), n) {
        (Some((JOINT, k)), Expr::Call(_, a)) if k == id && a[3..] == first[3..] => (0..2).find(|i| a[2] == num(*i as f64)).map(|i| Expr::Var(name(i))),
        _ => None,
    });
    let own: Vec<Expr> = qs.iter().map(put).collect();
    let (found, size) = match solve(&own)? {
        Ok(f) => f,
        Err(e) => return Some(Err(e)),
    };
    let body = j.body.substitute(&|v| (0..2).find(|i| var(*i) == v).map(|i| Expr::Var(name(i))));
    let w = put(weight);
    fine &= !random(&w) && own.iter().all(|q| !random(q));
    if !fine {
        return None;
    }
    // 条件の中に重さを入れる（端を根から決めるため）
    let whole = if w == num(1.0) { body } else {
        match apart(&body) {
            Expr::Bin(BinOp::Mul, value, gate) if matches!(*gate, Expr::Call(Func::Piece, _)) => {
                let Expr::Call(f, mut args) = *gate else { return None };
                let k = args.len() - 4;
                args[k] = mul(w, *value);
                call(f, args)
            }
            _ => mul(w, body),
        }
    };
    let whole = found.iter().try_fold(whole, |e, (v, to)| {
        let to = to.expr()?;
        Some(e.substitute(&|n| (n == v).then(|| to.clone())))
    })?;
    let rest: Vec<String> = (0..2).map(name).filter(|v| !found.iter().any(|f| f.0 == *v)).collect();
    let e = match rest.as_slice() {
        [] => whole,
        [t] => across(x, &whole, t)?,
        _ => return None,
    };
    let size = region::float(&region::size(&size));
    Some(Ok((back(if size == 1.0 { e } else { div(e, num(size)) }), None)))
}

/// 量の組の密度の式。自分で決めた続いた値の乱数が無ければ `None`（とびとびの値は、今までの道）
pub(super) fn density(x: &mut Expander, qs: &[Expr], vs: &[Expr]) -> Option<Result<Expr, String>> {
    if !qs.iter().any(involved) {
        return None;
    }
    let list = draws(qs)?;
    if list.iter().any(|n| kind_of(n).is_none_or(|k| k.0 != JOINT) && atoms_of(n).is_some()) {
        return None;
    }
    if let Some(r) = slice(x, &num(1.0), qs, vs) {
        return Some(r.map(|(e, cells)| {
            // 値の所がただの文字なら、式を注に
            let letters: Option<Vec<String>> = vs.iter().map(|v| if let Expr::Var(n) = v { Some(crate::expand::pretty_name(n)) } else { None }).collect();
            if let (Some(c), Some(l)) = (cells, letters) {
                tell(&c, &|v| v.strip_prefix("#v").and_then(|k| l.get(k.parse::<usize>().ok()?).cloned()).unwrap_or_else(|| crate::expand::pretty_name(v)));
            }
            e
        }));
    }
    // 1 つの乱数の累乗 Xⁿ は、分数のままの式になることがある
    if let ([q], [v]) = (qs, vs) {
        if let Some(c) = raised(q, &crate::expand::pretty_name(if let Expr::Var(n) = v { n } else { "" }), x.params) {
            if let Some(e) = region::expr(&c) {
                return Some(Ok(e.substitute(&|n| (n == "#v0").then(|| v.clone()))));
            }
        }
    }
    // 成分 1 つの曲がった式 X²・ln X は、その成分だけの分布から
    let joint: Vec<Expr> = list.iter().filter(|n| kind_of(n).is_some_and(|k| k.0 == JOINT)).cloned().collect();
    let ([q], [n]) = (qs, joint.as_slice()) else { return (!joint.is_empty()).then(|| Err(super::density::UNKNOWN.into())) };
    let own = alone(x, n)?;
    let q = q.rewrite(&|m: &Expr| (m == n).then(|| own.clone()));
    Some(super::density::joint(x, &[q], vs))
}

/// $X^n$（n は 2 以上の整数）の密度 $\sum f(\pm v^{1/n})\frac{v^{1/n-1}}n$ が、$v$ の多項式になるなら、その範囲（変数は `#v0`）
fn raised(q: &Expr, shown: &str, params: &Params) -> Option<Vec<Zone>> {
    let Expr::Bin(BinOp::Pow, node, k) = q else { return None };
    let n = constant(k, params).filter(|k| k.fract() == 0.0 && (2.0..=12.0).contains(k))? as u32;
    let list = draws(std::slice::from_ref(node))?;
    if list != [(**node).clone()] {
        return None;
    }
    let space = Space::new(&list, params)?;
    let own = &space.swaps[0].1;
    let mut cells = space.cells.clone();
    for v in space.vars.iter().filter(|v| *v != own) {
        cells = region::over(&cells, v).ok()?;
    }
    let mut out = Vec::new();
    for (a, b, s) in region::intervals(&cells, own)? {
        out.extend(region::powered(&s, own, (a.as_ref(), b.as_ref()), n, "#v0")?);
    }
    tell(&out, &|_| shown.to_string());
    Some(out)
}

/// $E[g\mid Y=v]$ の式（`vs` は、条件の量の値の式）
pub(super) fn given_value(g: &Expr, ys: &[Expr], vs: &[Expr], params: &Params) -> Option<(Expr, How)> {
    if !involved(g) && !ys.iter().any(involved) {
        return None;
    }
    let defs = current_defs();
    let mut x = Expander::new(&defs, params);
    let list = draws(&[ys, std::slice::from_ref(g)].concat())?;
    if list.iter().any(|n| kind_of(n).is_none_or(|k| k.0 != JOINT) && atoms_of(n).is_some()) {
        return None;
    }
    let (a, p) = slice(&mut x, g, ys, vs)?.ok()?;
    let (b, _) = slice(&mut x, &num(1.0), ys, vs)?.ok()?;
    Some((div(a, b), if p.is_some() { How::Sum } else { How::Integral }))
}

/// 式が、変数 1 つずつの式の積（範囲の条件も 1 つずつ）か
fn separate(e: &Expr) -> bool {
    let alone = |e: &Expr| {
        let mut v = Vec::new();
        e.collect_vars(&mut v);
        v.iter().filter(|v| v.starts_with("#g")).count() <= 1
    };
    /// 和が、変数 1 つずつの項の和か（数を掛ける・数で割るのは、項ごとに）
    fn sum(e: &Expr, alone: &dyn Fn(&Expr) -> bool) -> bool {
        let fixed = |e: &Expr| {
            let mut v = Vec::new();
            e.collect_vars(&mut v);
            !v.iter().any(|v| v.starts_with("#g"))
        };
        alone(e) || match e {
            Expr::Neg(a) => sum(a, alone),
            Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => sum(a, alone) && sum(b, alone),
            Expr::Bin(BinOp::Mul, a, b) => fixed(a) && sum(b, alone) || fixed(b) && sum(a, alone),
            Expr::Bin(BinOp::Div, a, b) => fixed(b) && sum(a, alone),
            _ => false,
        }
    }
    fn product(e: &Expr, alone: &dyn Fn(&Expr) -> bool) -> bool {
        alone(e) || match e {
            Expr::Neg(a) => product(a, alone),
            Expr::Bin(BinOp::Mul | BinOp::Div, a, b) => product(a, alone) && product(b, alone),
            Expr::Call(Func::Exp, a) => sum(&a[0], alone),
            Expr::Bin(BinOp::Pow, a, k) if matches!(**a, Expr::Const(Constant::E)) => sum(k, alone),
            // 場合が 1 つで、条件が 1 つずつの変数だけ
            Expr::Call(Func::Piece, args) => {
                let Expr::Num(k) = args[0] else { return false };
                let k = k as usize;
                args.len() == k + 6 && args[2..2 + k].iter().all(alone) && product(&args[2 + k], alone) && args[k + 5] == num(0.0)
            }
            _ => false,
        }
    }
    product(e, &alone)
}

/// 分数のままにできない同時密度（名前 2 つ）で、別々の密度の積と違う点があれば、独立でない
fn uneven(list: &[Expr]) -> Option<(bool, String)> {
    let [a, b] = list else { return None };
    let (Expr::Call(_, p), Expr::Call(_, q)) = (a, b) else { return None };
    let t = table(kind_of(a)?.1)?;
    let Table::Joint(j) = &*t else { return None };
    if p[1] != q[1] || p[3..] != q[3..] || j.sides.len() != 2 {
        return None;
    }
    if separate(&j.body) {
        return Some((true, "同時密度が、X だけの式と Y だけの式の積で、範囲も別々に決まります".replace('X', &j.names[0]).replace('Y', &j.names[1])));
    }
    (0..60).find_map(|k| {
        let u = [0.754_877_67, 0.569_840_29].map(|r| ((f64::from(k) + 0.5) * r).fract());
        let (at, v) = j.at(&u);
        ((v - 1.0).abs() > 1e-4).then(|| (false, format!("点 ({}, {}) で、同時密度は別々の密度の積の {} 倍です", short(at[0]), short(at[1]), short(v))))
    })
}

/// 同時密度の成分どうしが独立か（決められなければ `None`）
pub(super) fn independent(a: &[Expr], b: &[Expr], params: &Params) -> Option<(bool, String)> {
    let all = [a, b].concat();
    if !all.iter().any(involved) {
        return None;
    }
    let list = draws(&all)?;
    if list.iter().any(|n| kind_of(n).is_none_or(|k| k.0 != JOINT)) || all.iter().any(|e| !list.contains(e)) {
        // 成分そのものでなければ、共分散が 0 でないことだけを使う
        for p in a {
            for q in b {
                let (v, _) = shared(p, q, params)?;
                if v.abs() > 1e-6 {
                    return Some((false, format!("共分散が {} で、0 ではありません", short(v))));
                }
            }
        }
        return None;
    }
    let Some(space) = Space::new(&list, params) else { return uneven(&list) };
    let names = |v: &[Expr]| -> Vec<String> { v.iter().filter_map(|e| space.swaps.iter().find(|s| s.0 == *e).map(|s| s.1.clone())).collect() };
    let (p, q) = (names(a), names(b));
    if p.iter().any(|v| q.contains(v)) {
        return Some((false, "同じ乱数が両方にあります".into()));
    }
    let keep = |on: &[&Vec<String>]| space.vars.iter().filter(|v| !on.iter().any(|l| l.contains(v))).try_fold(space.cells.clone(), |c, v| region::over(&c, v).ok());
    let (both, left, right) = (keep(&[&p, &q])?, keep(&[&p])?, keep(&[&q])?);
    let apart = region::product(&left, &right)?;
    // 範囲ごとの値が全部同じなら、式として等しい
    let same = both.len() == apart.len() && both.iter().all(|c| apart.contains(c));
    if same {
        return Some((true, "同時密度が、別々の密度の積と同じ式です".into()));
    }
    // 違う点を 1 つ挙げる
    let vars: Vec<String> = [p, q].concat();
    let refs: Vec<&str> = vars.iter().map(String::as_str).collect();
    let progs = [&both, &apart].map(|c| region::expr(c).and_then(|e| Program::compile_with(&e, &refs, params).ok()));
    let [Some(f), Some(g)] = progs else { return None };
    let sides: Vec<Vec<f64>> = (0..60).map(|k| vars.iter().enumerate().map(|(i, v)| {
        let e = keep(&[&vec![v.clone()]]).and_then(|c| region::intervals(&c, v));
        let u = ((k as f64 + 0.5) * [0.754_877_67, 0.569_840_29, 0.436_1][i % 3]).fract();
        e.and_then(|e| {
            let (a, b) = (e.first()?.0.as_ref().map(region::float), e.last()?.1.as_ref().map(region::float));
            Some(match (a, b) {
                (Some(a), Some(b)) => a + (b - a) * u,
                (Some(a), None) => a + 3.0 * u,
                (None, Some(b)) => b - 3.0 * u,
                _ => 6.0 * u - 3.0,
            })
        }).unwrap_or(0.0)
    }).collect()).collect();
    for s in &sides {
        let cols: Vec<&[f64]> = s.iter().map(std::slice::from_ref).collect();
        let (mut u, mut v) = ([0.0], [0.0]);
        f.eval_batch_real(&cols, &mut u);
        g.eval_batch_real(&cols, &mut v);
        if (u[0] - v[0]).abs() > 1e-9 * u[0].abs().max(v[0].abs()).max(1e-12) {
            let at = s.iter().map(|v| short(*v)).collect::<Vec<_>>().join(", ");
            return Some((false, format!("点 ({at}) で、同時密度は {}、別々の密度の積は {} です", short(u[0]), short(v[0]))));
        }
    }
    None
}
