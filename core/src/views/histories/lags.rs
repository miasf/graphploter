//! 遅れの積: 今までの入力の 1 次と 2 次（何次でも）の和で決まる出力
//! $y_t=\sum_ih_iu_{t-i}+\sum_{i,j}H_{ij}u_{t-i}u_{t-j}$ の行と、1 つの時刻の出力に効いた $(i,j)$ の組の格子。
//!
//! 命令の名前は要らない。`y_(t)=…` の右辺を足し算と Σ でほどき、番号に $t$ を使う $u_{t-d}$ の数を次数、$d$ を遅れと読む
//! （$H$ の名前・入れ子の形・Σ の範囲は何でもよい。$y$ 自身を使う漸化式は、ここでは扱わない）。
//!
//! 過去が無い所の決め方: 並び $u=[u_1,u_2,\dots]$ の、1 番目より前は 0。並びの終わりより後の時刻は値なし。
//! 式の中では `@pastof(u,t-i)`（[`past`]。`textbook/iterated.rs` が、並びの名前 u を使う `y_(t)=…u_(t-i)…` の行に付ける）。

use std::collections::BTreeMap;

use super::super::Row;
use super::{even, order, Show};
use crate::eval::Program;
use crate::expand::{Expander, Val};
use crate::parser::{BinOp, Expr};
use crate::raster::{Raster, RasterKind};
use crate::scene::{CellIndex, CellStyle, Cells, Layer, Role, Scene, BREAK, P3};

/// 式を読む前に、文の字だけで見分ける: `名前_(文字)=… @sum … _(文字-…)`
pub(crate) fn mentioned(source: &str) -> bool {
    let Some((left, right)) = source.split_once('=') else { return false };
    let Some(letter) = left.trim().strip_suffix(')').and_then(|l| l.split_once("_(")).map(|l| l.1) else { return false };
    letter.chars().all(char::is_alphabetic) && right.contains("@sum(") && (right.contains(&format!("_({letter}-")) || right.contains("@pastof("))
}

/// 並びの項。1 番目より前は 0
pub(crate) const PAST: &str = "pastof";

pub(crate) fn past(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [of, index] = args else { return Err("内部エラー: 並びの項の形".into()) };
    let at = x.scalar(index)?;
    let at = x.constant_value(&at).filter(|v| v.im == 0.0 && v.re.fract() == 0.0).map(|v| v.re);
    if at.is_some_and(|k| k < 1.0) {
        return Ok(Val::S(Expr::Num(0.0)));
    }
    match (of, at) {
        // 座標と同じ字の並び x=[1,2,3] は、名前でなく並びのまま届く
        (Expr::List(items, _), Some(k)) => match items.get(k as usize - 1) {
            Some(e) => x.val(e),
            None => Err(format!("入力は {} 個の並びなので、{k} 番目はありません", items.len())),
        },
        (Expr::List(..), None) => Err("入力の並びの番号が、整数に決まりません".into()),
        (Expr::Var(name), _) => x.val(&Expr::Index { name: name.clone(), index: Box::new(index.clone()) }),
        _ => Err("内部エラー: 並びの項の形".into()),
    }
}

/// 入力が並び `u=[…]` の、遅れの積の行か
pub(crate) fn listed(row: &Row) -> bool {
    row.source.contains("@pastof(") && mentioned(row.source)
}

/// 1 つの組: 遅れの並び・係数を掛けた積の命令（変数は入力の値）
struct Cell {
    lags: Vec<i64>,
    inputs: Vec<(String, i64)>,
    prog: Program,
}

pub(crate) struct Lagged {
    name: String,
    letter: String,
    cells: Vec<Cell>,
    /// 入力の数列の、番号ごとの値
    series: BTreeMap<String, Series>,
}

enum Series {
    List(Vec<f64>),
    /// 式で決めた数列（番号 → 値）
    Rule(BTreeMap<i64, Option<f64>>),
}

fn summands(e: &Expr, sign: f64, out: &mut Vec<(f64, Expr)>) {
    match e {
        Expr::Bin(BinOp::Add, a, b) => {
            summands(a, sign, out);
            summands(b, sign, out);
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            summands(a, sign, out);
            summands(b, -sign, out);
        }
        Expr::Neg(a) => summands(a, -sign, out),
        e => out.push((sign, e.clone())),
    }
}

/// 数に決まる整数
fn whole(x: &mut Expander, e: &Expr) -> Option<i64> {
    let v = x.scalar(e).ok()?;
    x.constant_value(&v).filter(|v| v.im == 0.0 && v.re.fract() == 0.0 && v.re.abs() < 1e9).map(|v| v.re as i64)
}

/// Σ の番号に数を入れて、全部の積にほどく
fn opened(x: &mut Expander, sign: f64, e: Expr, out: &mut Vec<(f64, Expr)>) -> Option<()> {
    if let Expr::Binder { op, var, args, body } = &e {
        if op == "sum" {
            let [lo, hi] = args.as_slice() else { return None };
            let (lo, hi) = (whole(x, lo)?, whole(x, hi)?);
            for k in lo..=hi {
                let mut parts = Vec::new();
                let number = if k < 0 { Expr::Neg(Box::new(Expr::Num(-k as f64))) } else { Expr::Num(k as f64) };
                summands(&body.substitute(&|n| (n == var).then(|| number.clone())), sign, &mut parts);
                for (s, p) in parts {
                    opened(x, s, p, out)?;
                }
            }
            return Some(());
        }
    }
    // h_0 (Σ …) のように、外の倍率の付いた和
    if let Expr::Bin(BinOp::Mul, a, b) = &e {
        if matches!(&**b, Expr::Binder { op, .. } if op == "sum") {
            let mut inner = Vec::new();
            opened(x, sign, (**b).clone(), &mut inner)?;
            out.extend(inner.into_iter().map(|(s, p)| (s, Expr::Bin(BinOp::Mul, a.clone(), Box::new(p)))));
            return Some(());
        }
    }
    out.push((sign, e));
    Some(())
}

fn read(row: &Row) -> Option<Lagged> {
    let chains = crate::parser::parse_system_with(row.source, &crate::expand::names()).ok()?;
    let [chain] = chains.as_slice() else { return None };
    let [Expr::Index { name, index }, body] = chain.exprs.as_slice() else { return None };
    let Expr::Var(letter) = &**index else { return None };
    if row.params.contains_key(letter) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    let (mut parts, mut all) = (Vec::new(), Vec::new());
    summands(body, 1.0, &mut parts);
    for (s, p) in parts {
        opened(&mut x, s, p, &mut all)?;
    }
    let mut out = Lagged { name: name.clone(), letter: letter.clone(), cells: Vec::new(), series: BTreeMap::new() };
    // 名前でなく、並びのまま書いた入力（名前は #0・#1）
    let lists = std::cell::RefCell::new(Vec::<Expr>::new());
    for (sign, e) in all {
        // u_(t-d) を、変数に替える
        let found = std::cell::RefCell::new(Vec::<(String, Expr)>::new());
        let held = e.rewrite(&|e| match e {
            Expr::Op { op, args } if op == PAST => {
                let [of, index] = args.as_slice() else { return None };
                let name = match of {
                    Expr::Var(name) => name.clone(),
                    of => {
                        let mut l = lists.borrow_mut();
                        let k = l.iter().position(|o| o == of).unwrap_or_else(|| {
                            l.push(of.clone());
                            l.len() - 1
                        });
                        format!("#{k}")
                    }
                };
                let mut f = found.borrow_mut();
                f.push((name, index.clone()));
                Some(Expr::Var(format!("#lag{}", f.len() - 1)))
            }
            Expr::Index { name, index } if index.uses_var(letter) => {
                let mut f = found.borrow_mut();
                f.push((name.clone(), (**index).clone()));
                Some(Expr::Var(format!("#lag{}", f.len() - 1)))
            }
            _ => None,
        });
        let mut inputs = Vec::new();
        for (u, index) in found.into_inner() {
            if u == *name {
                return None;
            }
            let mut at = |t: f64| whole(&mut x, &index.substitute(&|n| (n == letter).then_some(Expr::Num(t))));
            let (zero, one) = (at(0.0)?, at(1.0)?);
            if one - zero != 1 {
                return None;
            }
            inputs.push((u, -zero));
        }
        if held.uses_var(letter) {
            return None;
        }
        let vars: Vec<String> = (0..inputs.len()).map(|k| format!("#lag{k}")).collect();
        let made = x.scalar(&if sign < 0.0 { Expr::Neg(Box::new(held)) } else { held }).ok()?;
        let prog = Program::compile_with(&made, &vars.iter().map(String::as_str).collect::<Vec<_>>(), row.params).ok()?;
        crate::expand::note_params(prog.used_params());
        out.cells.push(Cell { lags: inputs.iter().map(|i| i.1).collect(), inputs, prog });
    }
    for u in out.cells.iter().flat_map(|c| &c.inputs).map(|i| i.0.clone()).collect::<std::collections::BTreeSet<_>>() {
        let of = u.strip_prefix('#').and_then(|k| lists.borrow().get(k.parse::<usize>().ok()?).cloned()).unwrap_or(Expr::Var(u.clone()));
        let list = match x.val(&of) {
            Ok(Val::S(Expr::List(items, _))) => Some(items),
            Ok(Val::S(Expr::Tuple(items))) => Some(items),
            _ => None,
        };
        let s = match list {
            Some(items) => Series::List(crate::expand::numbers(&items, row.params)?),
            None => Series::Rule(BTreeMap::new()),
        };
        crate::expand::note_used(&u);
        out.series.insert(u, s);
    }
    (!out.cells.is_empty() && out.cells.iter().any(|c| !c.lags.is_empty())).then_some(out)
}

impl Lagged {
    /// 使う番号の値を先に求める（式で決めた数列）
    fn fill(&mut self, row: &Row, times: &[i64]) {
        let defs = crate::expand::current_defs();
        let mut x = Expander::new(&defs, row.params);
        let wanted: std::collections::BTreeSet<(String, i64)> = self.cells.iter().flat_map(|c| &c.inputs).flat_map(|(u, d)| times.iter().map(move |t| (u.clone(), t - d))).collect();
        for (u, k) in wanted {
            if let Some(Series::Rule(m)) = self.series.get_mut(&u) {
                m.entry(k).or_insert_with(|| {
                    let number = if k < 0 { Expr::Neg(Box::new(Expr::Num(-k as f64))) } else { Expr::Num(k as f64) };
                    let v = x.scalar(&Expr::Index { name: u.clone(), index: Box::new(number) }).ok()?;
                    x.constant_value(&v).filter(|v| v.im == 0.0).map(|v| v.re)
                });
            }
        }
    }

    fn input(&self, u: &str, k: i64) -> Option<f64> {
        match self.series.get(u)? {
            Series::List(v) if k < 1 => Some(if v.is_empty() { f64::NAN } else { 0.0 }),
            Series::List(v) => v.get(k as usize - 1).copied(),
            Series::Rule(m) => m.get(&k).copied().flatten(),
        }
    }

    /// 時刻 t の、組ごとの値
    fn parts(&self, t: i64) -> Option<Vec<f64>> {
        self.cells
            .iter()
            .map(|c| {
                let v = c.inputs.iter().map(|(u, d)| self.input(u, t - d)).collect::<Option<Vec<f64>>>()?;
                let columns: Vec<[f64; 1]> = v.iter().map(|v| [*v]).collect();
                let mut out = [0.0];
                c.prog.eval_batch_real(&columns.iter().map(|c| &c[..]).collect::<Vec<_>>(), &mut out);
                Some(out[0]).filter(|v| v.is_finite())
            })
            .collect()
    }

    fn degree(&self) -> usize {
        self.cells.iter().map(|c| c.lags.len()).max().unwrap_or(0)
    }

    /// 時刻の範囲（入力が並びなら 1 から、要る入力が全部ある終わりまで。式なら図の横の範囲）
    fn times(&self, row: &Row) -> Vec<i64> {
        let long = self.series.values().filter_map(|s| if let Series::List(v) = s { Some(v.len() as i64) } else { None }).min();
        match long {
            Some(n) => (1..=n + self.cells.iter().flat_map(|c| &c.inputs).map(|i| i.1).min().unwrap_or(0).max(0)).collect(),
            None => ((row.view[0].ceil() as i64).max(1)..=(row.view[1].floor() as i64).min(100_000)).collect(),
        }
    }
}

/// 組の値を求めずに、式の形だけで遅れの積の行かを見る（閉じている行の計算を増やさない）
fn shaped(row: &Row) -> bool {
    let Ok(chains) = crate::parser::parse_system_with(row.source, &crate::expand::names()) else { return false };
    let [chain] = chains.as_slice() else { return false };
    let [Expr::Index { name, index }, body] = chain.exprs.as_slice() else { return false };
    let Expr::Var(letter) = &**index else { return false };
    let (late, own) = (std::cell::Cell::new(false), std::cell::Cell::new(row.params.contains_key(letter)));
    body.rewrite(&|e| {
        match e {
            Expr::Index { name: u, .. } if u == name => own.set(true),
            Expr::Index { index, .. } if index.uses_var(letter) => late.set(true),
            Expr::Op { op, .. } if op == PAST => late.set(true),
            Expr::Binder { op, .. } if op != "sum" => own.set(true),
            _ => {}
        }
        None
    });
    late.get() && !own.get()
}

pub(crate) fn scene(row: &Row) -> Result<Option<Scene>, String> {
    let listed = listed(row);
    if !super::opened(row) && !(listed && row.draw) {
        return Ok(shaped(row).then(|| Scene::new(if listed { "数列の点" } else { "遅れの積" })));
    }
    let Some(mut f) = read(row) else { return Ok(None) };
    let top = f.degree();
    let n = order(row, top.min(2)).min(top);
    let show = match row.settings.text("exshow") {
        _ if !super::opened(row) => Show::Whole,
        None => Show::Term,
        _ => Show::of(row),
    };
    let (y, t) = (crate::expand::screen_name(&f.name).to_string(), f.letter.clone());
    let what = match show {
        Show::Whole => "元の出力".to_string(),
        Show::Term => format!("{n} 次の項に効いた組"),
        Show::Sum => format!("{n} 次まで足した出力"),
        Show::Rest => format!("元の出力 − {n} 次まで足した出力"),
    };
    let mut out = Scene::new(if super::opened(row) { format!("遅れの積: {what}") } else { "数列の点".into() });
    if !row.draw {
        return Ok(Some(out));
    }
    super::super::note_sliders(row.source, row.params);
    crate::expand::mark_def_line(&f.name, Some(out.kind.clone()));
    let times = f.times(row);
    f.fill(row, &times);
    let now = row.settings.number("exat", *times.last().ok_or("時刻の範囲が図の中にありません")? as f64).round() as i64;
    f.fill(row, &[now]);
    let sums = |t: i64| -> Option<Vec<f64>> {
        let parts = f.parts(t)?;
        Some((0..=top).map(|n| f.cells.iter().zip(&parts).filter(|(c, _)| c.lags.len() == n).map(|p| p.1).sum()).collect())
    };
    let place = |x: f64, y: f64| row.place(&[x, y]);
    if show == Show::Term {
        grid(row, &mut out, &f, n, now);
    } else {
        let mut dots: Vec<P3> = Vec::new();
        let mut stems: Vec<P3> = Vec::new();
        let mut whole: Vec<P3> = Vec::new();
        for t in &times {
            let Some(s) = sums(*t) else { continue };
            let (all, some): (f64, f64) = (s.iter().sum(), s[..=n].iter().sum());
            let v = match show {
                Show::Whole => all,
                Show::Sum => some,
                _ => all - some,
            };
            dots.push(place(*t as f64, v));
            stems.extend([place(*t as f64, 0.0), place(*t as f64, v), BREAK]);
            whole.push(place(*t as f64, all));
        }
        out.line(Layer::new(Role::Faint, &stems));
        if show != Show::Whole {
            out.point(Layer::new(Role::Aux, &whole).named("元の出力"));
        }
        out.point(Layer::new(Role::Main, &dots).named(&what));
    }
    match sums(now) {
        Some(s) => {
            let names: Vec<String> = s.iter().enumerate().filter(|(k, _)| f.cells.iter().any(|c| c.lags.len() == *k)).map(|(k, v)| format!("{k} 次 {}", even(*v))).collect();
            out.note(format!("{y}({now}) = {} = {}", even(s.iter().sum()), names.join(" ＋ ")));
        }
        None => out.note(format!("{y}({now}) は値なし（入力が、その時刻まで決まっていません）")),
    }
    out.note(match f.series.values().any(|s| matches!(s, Series::List(_))) {
        true => format!("過去が無い所の決め方: 並びの 1 番目より前の入力は 0（{t} の始めの方では、その組は効きません）"),
        false => "入力は式で決めた数列なので、番号が 1 より前の値も、式のとおりに使います".to_string(),
    });
    if top >= 2 {
        out.note(format!("{}2 次の組 (i, j) と (j, i) は同じ入力の積なので、出力に効くのは 2 つの係数の和だけです（係数の表を対称にしても、出力は同じ）", if row.settings.on("exsym", false) { "対称にした表の値。" } else { "" }));
    }
    out.note(format!("有限個の過去の値の、{top} 次の多項式です。{top} 次まで足すと、元の出力とちょうど同じです"));
    Ok(Some(out))
}

/// 時刻 `t` の、n 次の組の格子（1 次は横 1 列、2 次は (i, j)、それより上は初めの 2 つの遅れにまとめる）
fn grid(row: &Row, out: &mut Scene, f: &Lagged, n: usize, t: i64) {
    let own: Vec<usize> = (0..f.cells.len()).filter(|k| f.cells[*k].lags.len() == n).collect();
    let parts = f.parts(t);
    let spot = |c: &Cell| (c.lags.first().copied().unwrap_or(0), c.lags.get(1).copied().unwrap_or(0));
    let spots: Vec<(i64, i64)> = own.iter().map(|k| spot(&f.cells[*k])).collect();
    let (Some(l0), Some(l1)) = (spots.iter().map(|s| s.0).min(), spots.iter().map(|s| s.0).max()) else {
        out.note(format!("{n} 次の項はありません"));
        return;
    };
    let (m0, m1) = (spots.iter().map(|s| s.1).min().unwrap_or(0), spots.iter().map(|s| s.1).max().unwrap_or(0));
    let (w, h) = ((l1 - l0 + 1) as usize, (m1 - m0 + 1) as usize);
    let mut data = vec![f32::NAN; w * h];
    let mut sums: BTreeMap<(i64, i64), f64> = BTreeMap::new();
    for (k, s) in own.iter().zip(&spots) {
        *sums.entry(*s).or_insert(0.0) += parts.as_ref().map_or(f64::NAN, |p| p[*k]);
    }
    let symmetric = n == 2 && row.settings.on("exsym", false);
    let mut most = 0.0f64;
    for (i, j) in (l0..=l1).flat_map(|i| (m0..=m1).map(move |j| (i, j))) {
        let here = sums.get(&(i, j)).copied();
        let v = if symmetric {
            let there = sums.get(&(j, i)).copied();
            if here.is_none() && there.is_none() { None } else { Some((here.unwrap_or(0.0) + there.unwrap_or(0.0)) / 2.0) }
        } else {
            here
        };
        if let Some(v) = v {
            most = most.max(if v.is_finite() { v.abs() } else { 0.0 });
            data[(j - m0) as usize * w + (i - l0) as usize] = v as f32;
        }
    }
    let rect = [l0 as f64 - 0.5, l1 as f64 + 0.5, m0 as f64 - 0.5, m1 as f64 + 0.5];
    out.cells = Some(Cells {
        raster: Raster { data, ..Raster::new(RasterKind::Value, rect, w, h, 1) },
        numbers: true,
        texts: Vec::new(),
        index: Some(CellIndex { first: [l0, m0], right: [1, 0], up: [0, 1] }),
    });
    let most = if most > 0.0 { most } else { 1.0 };
    out.cell_style = CellStyle { range: Some((-most, most)), over: true, ..CellStyle::default() };
    out.note(match n {
        0 => "過去の入力を使わない項です".to_string(),
        1 => format!("横が遅れ i。マスの値は、時刻 {t} の出力に効いた、遅れ i の項"),
        2 => format!("横が遅れ i、縦が遅れ j。マスの値は、時刻 {t} の出力に効いた、組 (i, j) の項"),
        _ => format!("横と縦が初めの 2 つの遅れ。マスの値は、残りの遅れで足した、時刻 {t} の項"),
    });
}
