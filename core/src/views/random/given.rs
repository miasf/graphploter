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
//! | $f_{Y\mid X}(y\mid x)=\dots$・$f_{X+Y}(z)=\dots$・$G_X(s)=\dots$（X を決めてあるとき） | [`CLAIM`]: 両辺を比べる行（関数の列の定義と読まない） |
//! | 右辺が引数を使わず範囲も無い $f_{X,Y}(x,y)=1$ | 等高線（決める行があれば、その式 $x+y=1,\ 0\le x\le1,\dots$） |
//!
//! $f_n(x)=x^n$ のように添字が小文字の行・$p_A(x)=\dots$（A と x が対応しない）は、今までの読みのまま。
//!
//! # 値
//!
//! - 全体の積分（とびとびの値なら和）が 1 でなければ、乱数として使う所で断る。何倍すれば密度になるかを言う（黙って割らない）
//! - 1 つの名前は、今までの「自分の密度」の表（[`Table::Density`]）、とびとびの値は確率つきの値の表（[`Table::Weighted`]）になる
//! - いくつかの名前の同時密度は、成分の節 [`JOINT`]（どの成分も同じ標本から引く）。とびとびなら、組の番号 1 つの乱数から成分を引く（[`PICK`]）
//! - 平均・確率・周辺の密度・条件つきの密度は、分数のままの積分（[`region`]）→ 数値の 2 重積分（[`super::pairs`]。[`values`]）→ 標本 の順

use super::expect::{atoms_of, nodes, Failure, How, Terms};
use super::words::is_condition;
use super::*;
use crate::exact::num::{rat_of_literal, Rat};
use crate::textbook::index_rows::has_letter;

pub(super) mod region;
mod reading;
mod rows;
mod values;

use region::{Zone, Line, Stop, Sum};
pub(crate) use reading::{declares, named, open};
pub(super) use reading::claimed;
pub(super) use reading::Given;
pub(super) use rows::{clash, row};
pub(super) use values::{chance, conditional, density, form, given_value, independent, involved, lettered, moment, shared};

/// 分布を決める行・確かめる行の命令
const LAW: &str = "@givenlaw(";
const CHECK: &str = "@lawcheck(";
/// 文字を残した主張 $f_{Y\mid X}(y\mid x)=\dots$・$G_X(s)=\dots$ の命令: 左辺, 右辺
const CLAIM: &str = "@lawclaim(";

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
    /// 数値の 2 重積分で、全体の積分が 1 になるか
    fine: std::cell::OnceCell<bool>,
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
    if bell(&body, vars.len(), x.params).is_some() && vars.len() > 1 {
        return Ok(Made { id: None, whole: Whole::One });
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
        let mut j = Joint { names: g.names.clone(), body: body.clone(), prog, cells: cells.clone(), sides, grid, below: Vec::new(), peaks: Vec::new(), fine: std::cell::OnceCell::new() };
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

/// 式が正規分布の密度 $c\,e^{-\frac12(v-m)^{\mathsf T}\Sigma^{-1}(v-m)}$ で、全体の積分が 1 なら、平均と共分散。
/// 係数は $\ln f$ の差から読み、ほかの点で 2 次式と合うことを確かめる
fn bell(e: &Expr, n: usize, params: &Params) -> Option<(Vec<f64>, Vec<Vec<f64>>)> {
    let mut plain = true;
    walk(e, &mut |e| {
        plain &= !matches!(e, Expr::Call(f, _) if !matches!(f, Func::Exp | Func::Sqrt | Func::Ln));
        !plain
    });
    let own: Vec<String> = (0..n).map(var).collect();
    if !plain || random(e) || own.iter().any(|v| !e.uses_var(v)) || free_vars(e, params).len() != n {
        return None;
    }
    let refs: Vec<&str> = own.iter().map(String::as_str).collect();
    let prog = Program::compile_with(e, &refs, params).ok()?;
    crate::expand::note_params(prog.used_params());
    let at = |p: &[f64]| -> f64 {
        let cols: Vec<&[f64]> = p.iter().map(std::slice::from_ref).collect();
        let mut out = [0.0];
        prog.eval_batch_real(&cols, &mut out);
        out[0].ln()
    };
    let unit = |list: &[(usize, f64)]| {
        let mut p = vec![0.0; n];
        list.iter().for_each(|(i, v)| p[*i] += v);
        at(&p)
    };
    let zero = unit(&[]);
    let mut form = vec![vec![0.0; n]; n];
    let mut slope = vec![0.0; n];
    for i in 0..n {
        let (a, b) = (unit(&[(i, 1.0)]), unit(&[(i, -1.0)]));
        (form[i][i], slope[i]) = (-(a + b - 2.0 * zero), 0.5 * (a - b));
        for j in 0..i {
            let v = -(unit(&[(i, 1.0), (j, 1.0)]) - a - unit(&[(j, 1.0)]) + zero);
            (form[i][j], form[j][i]) = (v, v);
        }
    }
    // 2 次式と合うか
    let fits = (0..8).all(|k| {
        let p: Vec<f64> = (0..n).map(|i| 3.7 * ((f64::from(k) + 1.3) * (0.754_877 + 0.211 * i as f64)).fract() - 1.9).collect();
        let want = zero + (0..n).map(|i| slope[i] * p[i] - 0.5 * (0..n).map(|j| form[i][j] * p[i] * p[j]).sum::<f64>()).sum::<f64>();
        let got = at(&p);
        got.is_finite() && (got - want).abs() <= 1e-10 * (1.0 + got.abs().max(want.abs()))
    });
    let d = density::det(&form);
    if !fits || !(d > 0.0) || (1..=n).any(|k| !(density::det(&form[..k].iter().map(|r| r[..k].to_vec()).collect::<Vec<_>>()) > 0.0)) {
        return None;
    }
    // 丸めだけ違う短い分数は、その分数に
    let near = |v: f64| (1..=720).map(|d| (v * f64::from(d)).round() / f64::from(d)).find(|r| (r - v).abs() <= 1e-11 * v.abs().max(1e-3)).unwrap_or(v);
    let cov: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| near(density::adjugate(&form, i, j) / d)).collect()).collect();
    let mean: Vec<f64> = (0..n).map(|i| near((0..n).map(|j| cov[i][j] * slope[j]).sum())).collect();
    let whole = (zero + 0.5 * (0..n).map(|i| slope[i] * mean[i]).sum::<f64>()).exp() * (std::f64::consts::TAU.powi(n as i32) / d).sqrt();
    ((whole - 1.0).abs() <= NEAR).then_some((mean, cov))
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
    thread_local! {
        /// 作っている途中の分布（f_X が Y を、f_Y が X を使う図で、回り続けないように）
        static MAKING: RefCell<Vec<Vec<String>>> = const { RefCell::new(Vec::new()) };
    }
    if MAKING.with(|m| m.borrow().contains(&g.names)) {
        return Err(format!("{} の式が、めぐりめぐって自分自身を使っています", g.title()));
    }
    MAKING.with(|m| m.borrow_mut().push(g.names.clone()));
    let out = made_value(x, line, g, of);
    MAKING.with(|m| m.borrow_mut().pop());
    out
}

fn made_value(x: &mut Expander, line: &str, g: &Given, of: &Use) -> Result<Val, String> {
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
    // 正規分布の形なら、独立な正規分布の 1 次式に（まとめて決めた正規分布の組と同じ道）
    let vars = g.vars();
    let body = g.value(x, &vars)?;
    if let Some((mean, cov)) = bell(&body, vars.len(), x.params) {
        return vector::component(line, &mean, &cov, i).map(Val::S);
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
