//! 遠くから見た電荷: 点電荷の集まりの値 $\sum_kq_k/\lvert x-p_k\rvert$（か $-\sum_kq_k\ln\lvert x-p_k\rvert$）を、単極・双極・四重極・…の順に足す。
//!
//! 命令の名前は要らない。`z=…`・`V(x,y)=…`・`y=…` の右辺を足し算でほどき、項ごとに「2 乗の逆数が $s((x-a)^2+(y-b)^2+h^2)$」であることを
//! 数値で確かめて、電荷 $q=\pm1/\sqrt s$ と位置 $(a,b,h)$ を読む（書き方は $\sqrt{\ }$・$\lvert\ \rvert$・$-\frac12$ 乗・$\sum_k$ のどれでも）。
//! 1 つでも当てはまらない項があれば、何もしない（今までの行のまま）。計算の芯は [`fieldnum::multipole`]。
//!
//! 図の円は電荷のある半径 $R$。近似が元の値に近づくのは $r>R$ だけなので、中では線・色を消さずに「範囲の外」と書く。

use fieldnum::multipole::{Charges, Kernel};

use super::super::Row;
use super::{even, order, Show};
use crate::eval::Program;
use crate::functions::Func;
use crate::parser::{BinOp, Expr};
use crate::raster::{Raster, RasterKind};
use crate::scene::{CellStyle, Cells, Follow, Label, Layer, MiniSeries, Palette, Role, Scene, Series, BREAK, P3};

/// 式を読む前に、文の字だけで見分ける
pub(crate) fn mentioned(source: &str) -> bool {
    source.matches('=').count() == 1
        && !source.contains(['<', '>', '∈', '⦃', '⟦', '∣', '⇔', '↦', '~', '∼'])
        && (source.starts_with("z=") || source.starts_with("y=") || source.split_once('=').is_some_and(|(l, _)| l.contains('(') && l.trim_end().ends_with(')')))
        && (["sqrt", "@norm", "|", "ln", "abs", "^("].iter().any(|w| source.contains(w)) || source.split_once('=').is_some_and(|(_, r)| r.contains('(')))
}

/// 使う定義の行まで見て、軽い式だけでできているか（積分・極限・漸化式などの重い行を、見分けのために 2 度計算しない）。
/// 距離の逆数か ln になりうる字が 1 つも無いときも偽
fn light(source: &str) -> bool {
    let defs = crate::expand::current_defs();
    let lines = defs.views.lines();
    let (mut wait, mut seen, mut far) = (vec![source.to_string()], Vec::<String>::new(), false);
    while let Some(text) = wait.pop() {
        let plain = text.replace("@sum(", "").replace("@norm(", "").replace("@falling(", "");
        if plain.contains(['@', '…', '⦃', '∈']) || seen.len() > 40 {
            return false;
        }
        far |= ["sqrt", "@norm", "|", "ln", "abs", "^("].iter().any(|w| text.contains(w));
        let Ok(toks) = crate::parser::tokenize(&text) else { return false };
        for t in toks {
            let crate::parser::Tok::Var(name) = t.tok else { continue };
            if seen.contains(&name) {
                continue;
            }
            for l in lines.iter().filter(|l| l.trim() != source.trim()) {
                let head = l.split(['=', '(']).next().unwrap_or("").trim().trim_end_matches('_');
                if l.contains('=') && super::super::unwritten(head) == name {
                    wait.push(l.to_string());
                }
            }
            seen.push(name);
        }
    }
    far
}

/// 読んだ電荷。`shift` は $\ln$ の中の倍率から出る定数
struct Found {
    charges: Charges,
    shift: f64,
    /// 横の変数（1 つか 2 つ）
    vars: Vec<String>,
}

/// 足し算をほどく（変数の無い倍率は外へ）
fn summands(e: &Expr, scale: &Expr, vars: &[String], out: &mut Vec<(Expr, Expr)>) {
    let moves = |e: &Expr| vars.iter().any(|v| e.uses_var(v));
    match e {
        Expr::Bin(BinOp::Add, a, b) => {
            summands(a, scale, vars, out);
            summands(b, scale, vars, out);
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            summands(a, scale, vars, out);
            summands(b, &crate::diff::neg(scale.clone()), vars, out);
        }
        Expr::Neg(a) => summands(a, &crate::diff::neg(scale.clone()), vars, out),
        Expr::Bin(BinOp::Mul, a, b) if !moves(a) => summands(b, &crate::diff::mul(scale.clone(), (**a).clone()), vars, out),
        Expr::Bin(BinOp::Mul, a, b) if !moves(b) => summands(a, &crate::diff::mul(scale.clone(), (**b).clone()), vars, out),
        Expr::Bin(BinOp::Div, a, b) if !moves(b) => summands(a, &crate::diff::div(scale.clone(), (**b).clone()), vars, out),
        e => out.push((scale.clone(), e.clone())),
    }
}

/// $f=s\bigl((x-a)^2+(y-b)^2+h^2\bigr)$ なら $(s,[a,b,h])$
fn quadratic(f: &dyn Fn(&[[f64; 2]]) -> Vec<f64>, plane: bool) -> Option<(f64, [f64; 3])> {
    let v = f(&[[0.0, 0.0], [1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]]);
    let along = |p: f64, m: f64| ((p + m) / 2.0 - v[0], (m - p) / 4.0);
    let (s, sa) = along(v[1], v[2]);
    let (t, sb) = if plane { along(v[3], v[4]) } else { (s, 0.0) };
    if !(s.is_finite() && s > 0.0 && (s - t).abs() <= 1e-9 * s) {
        return None;
    }
    // 1/2・0.3 のような位置の、末尾の丸めを落とす
    let clean = |v: f64| { let near = (v * 1e9).round() / 1e9; if (v - near).abs() <= 1e-12 * (1.0 + v.abs()) { near + 0.0 } else { v } };
    let (a, b) = (clean(sa / s), clean(sb / s));
    let up = v[0] / s - a * a - b * b;
    if up < -1e-9 * (1.0 + v[0].abs() / s) {
        return None;
    }
    let h = if up.abs() <= 1e-9 * (1.0 + a * a + b * b) { 0.0 } else { clean(up.sqrt()) };
    let odd = [[0.37, 1.91], [-2.63, 0.71], [3.17, -2.29], [-0.83, -4.37], [7.13, 5.57], [-11.9, 8.3]];
    let odd = odd.map(|p| if plane { p } else { [p[0], 0.0] });
    let fits = f(&odd).iter().zip(&odd).all(|(g, p)| {
        let want = s * ((p[0] - a).powi(2) + (p[1] - b).powi(2) + h * h);
        (g - want).abs() <= 1e-9 * want.abs().max(s)
    });
    fits.then_some((s, [a, b, h]))
}

fn read(row: &Row) -> Option<Found> {
    if !light(row.source) {
        return None;
    }
    let chains = crate::parser::parse_system_with(row.source, &crate::expand::names()).ok()?;
    let [chain] = chains.as_slice() else { return None };
    let [left, right] = chain.exprs.as_slice() else { return None };
    let mut free = Vec::new();
    let (vars, right): (Vec<String>, Expr) = match left {
        Expr::Var(z) if z == "z" => (vec!["x".into(), "y".into()], right.clone()),
        Expr::Var(y) if y == "y" => (vec!["x".into()], right.clone()),
        Expr::Apply { args, primes: 0, .. } if matches!(args.len(), 1 | 2) => {
            let names = args.iter().map(|a| if let Expr::Var(v) = a { Some(v.clone()) } else { None }).collect::<Option<Vec<_>>>()?;
            (names, right.clone())
        }
        _ => return None,
    };
    let open = crate::expand::isolated(|| crate::expand::expand(&right, row.params)).ok()?;
    if matches!(open, Expr::Tuple(_) | Expr::List(..) | Expr::Matrix { .. }) || crate::parser::uses_i(&open) {
        return None;
    }
    open.collect_vars(&mut free);
    if !vars.iter().all(|v| free.contains(v)) || free.iter().any(|v| !vars.contains(v) && !row.params.contains_key(v)) {
        return None;
    }
    let mut parts = Vec::new();
    summands(&open, &Expr::Num(1.0), &vars, &mut parts);
    let names: Vec<&str> = vars.iter().map(String::as_str).collect();
    let plane = vars.len() == 2;
    let mut kind = None;
    let (mut list, mut shift) = (Vec::new(), 0.0);
    for (scale, e) in parts {
        let scale = *crate::expand::numbers(&[scale], row.params)?.first()?;
        let (log, inner) = match &e {
            Expr::Call(Func::Ln, a) if a.len() == 1 => (true, a[0].clone()),
            e => (false, e.clone()),
        };
        let own = if log { Kernel::Log } else { Kernel::Inverse };
        if *kind.get_or_insert(own) != own || !scale.is_finite() {
            return None;
        }
        let prog = Program::compile_with(&inner, &names, row.params).ok()?;
        let at = |p: &[[f64; 2]]| -> Vec<f64> {
            let (xs, ys): (Vec<f64>, Vec<f64>) = p.iter().map(|p| (p[0], p[1])).unzip();
            let mut out = vec![0.0; p.len()];
            prog.eval_batch_real(&[xs.as_slice(), ys.as_slice()][..names.len()], &mut out);
            out
        };
        if log {
            // ln u の u が距離の 2 乗か、距離
            if let Some((s, p)) = quadratic(&at, plane) {
                list.push((-2.0 * scale, p));
                shift += scale * s.ln();
            } else {
                let (s, p) = quadratic(&|q| at(q).iter().map(|v| if *v >= 0.0 { v * v } else { f64::NAN }).collect(), plane)?;
                list.push((-scale, p));
                shift += scale * s.ln() / 2.0;
            }
        } else {
            let (s, p) = quadratic(&|q| at(q).iter().map(|v| 1.0 / (v * v)).collect(), plane)?;
            let sign = at(&[[0.37, if plane { 1.91 } else { 0.0 }]])[0].signum();
            // 符号が途中で変わる項（1/x は 1/|x| ではない）
            let steady = at(&[[53.1, if plane { -47.3 } else { 0.0 }], [-61.7, if plane { 38.9 } else { 0.0 }], [p[0] + 0.01, p[1]], [p[0] - 0.01, p[1]]]).iter().all(|v| v.signum() == sign);
            if !steady {
                return None;
            }
            list.push((scale * sign / s.sqrt(), p));
        }
    }
    // −ln|x−p| が元の方程式（平面のラプラスの方程式）の値になるのは、平面の中の電荷だけ
    if kind == Some(Kernel::Log) && list.iter().any(|(_, p)| p[2] != 0.0) || list.iter().all(|c| c.0 == 0.0) {
        return None;
    }
    Some(Found { charges: Charges { kernel: kind?, list }, shift, vars })
}

const NAMES: [&str; 5] = ["単極", "双極", "四重極", "八重極", "十六重極"];

fn title(n: usize) -> String {
    NAMES.get(n).map_or(format!("{n} 次"), |s| format!("{n} 次（{s}）"))
}

/// 4 つの見方の値
struct Look<'a> {
    c: &'a Charges,
    shift: f64,
    centre: [f64; 3],
    n: usize,
    show: Show,
}

impl Look<'_> {
    /// (選んだ見方の値, 元の値, n 次まで足した値)
    fn at(&self, x: [f64; 3]) -> (f64, f64, f64) {
        let y = [x[0] - self.centre[0], x[1] - self.centre[1], x[2] - self.centre[2]];
        let whole = self.c.value(y) + self.shift;
        let terms = self.c.terms(y, self.n);
        let sum = terms.iter().sum::<f64>() + self.shift;
        let v = match self.show {
            Show::Whole => whole,
            Show::Term => terms[self.n] + if self.n == 0 { self.shift } else { 0.0 },
            Show::Sum => sum,
            Show::Rest => whole - sum,
        };
        (v, whole, sum)
    }
}

/// 展開の図（電荷の集まりでなければ None）。閉じているときは、行の形だけを見る
pub(crate) fn scene(row: &Row) -> Result<Option<Scene>, String> {
    let Some(f) = read(row) else { return Ok(None) };
    let n = order(row, 2).min(200);
    let show = Show::of(row);
    let what = match show {
        Show::Whole => "元の値".to_string(),
        Show::Term => format!("{}の項", title(n)),
        Show::Sum => format!("{}まで足した値", title(n)),
        Show::Rest => format!("元の値 − {}まで足した値", title(n)),
    };
    let mut out = Scene::new(format!("遠くから見た電荷: {what}"));
    if !super::opened(row) || !row.draw {
        return Ok(Some(out));
    }
    super::super::note_sliders(row.source, row.params);
    if let Some((left, _)) = row.source.split_once('(').filter(|(l, _)| !l.contains('=')) {
        crate::expand::mark_def_line(&super::super::unwritten(left.trim()), Some(out.kind.clone()));
    }
    let centre = [row.settings.number("excx", 0.0), if f.vars.len() == 2 { row.settings.number("excy", 0.0) } else { 0.0 }, 0.0];
    let c = f.charges.seen_from(centre);
    let radius = c.radius();
    let look = Look { c: &c, shift: f.shift, centre, n, show };
    // 比べる外の半径と、中の 1 点
    let (far, near) = (2.0 * radius, 0.5 * radius);
    let edge = if f.vars.len() == 2 { plane(row, &mut out, &look, radius, far) } else { line(row, &mut out, &look, radius, far) };

    let place = |p: [f64; 3]| row.place(&if f.vars.len() == 2 { p } else { [p[0], 0.0, 0.0] });
    for (sign, name, role) in [(1.0, "正の電荷", Role::Closed), (-1.0, "負の電荷", Role::Open)] {
        let spots: Vec<P3> = f.charges.list.iter().filter(|(q, _)| q * sign > 0.0).map(|(_, p)| place([p[0], p[1], 0.0])).collect();
        if !spots.is_empty() {
            out.point(Layer::new(role, &spots).named(name));
        }
    }
    for (q, p) in f.charges.list.iter().filter(|c| c.0 != 0.0) {
        out.labels.push(Label { at: place([p[0], p[1], 0.0]), text: format!("{}{}", if *q > 0.0 { "+" } else { "" }, crate::equation::format_number((q * 1e6).round() / 1e6)), role: Role::Main });
    }
    out.point(Layer::new(Role::Result, &[place(centre)]).named("見る中心"));
    if radius > 0.0 && show != Show::Whole {
        out.labels.push(Label { at: place([centre[0], centre[1] - if f.vars.len() == 2 { 0.6 * radius } else { 0.0 }, 0.0]), text: "範囲の外".into(), role: Role::Warn });
    }

    // 注（どの見方・次数でも同じ数の行）
    let p = c.dipole();
    let kernel = if c.kernel == Kernel::Inverse { "1/r" } else { "−ln r" };
    out.note(format!("電荷 {} 個の {kernel} の和。単極 Q = {}、双極 ({}, {})", c.list.len(), even(c.total()), even(p[0]), even(p[1])));
    out.note(match c.leading(8) {
        Some(k) => format!("遠くでいちばん大きい項は {}", title(k)),
        None => "8 次までの項は、丸めの範囲で全部 0".into(),
    });
    out.note(format!("足すほど元の値に近づくのは、中心から r > {} だけ（電荷のある半径の外）。円の中は範囲の外で、項を足しても元の値に近づくとは言えません", even(radius).trim()));
    let bound = c.rest(far, n).map_or("0".into(), even);
    out.note(match edge {
        Some(v) => format!("外の r ≥ {}: 図の格子の点の中の最大の差 {}（格子で見た数）。この外の全部の点での上限は {bound}（式で証明できる値）", even(far).trim(), even(v)),
        None => format!("外の r ≥ {} は図の中にありません。この外の全部の点での上限は {bound}（式で証明できる値）", even(far).trim()),
    });
    if radius > 0.0 {
        // 向きを 1 つに決めた 2 点で、次数ごとの差
        let turn = if f.vars.len() == 2 { 0.4f64 } else { 0.0 };
        let gap = |r: f64, n: usize| {
            let x = [r * turn.cos(), r * turn.sin(), 0.0];
            (c.terms(x, n).iter().sum::<f64>() - c.value(x)).abs()
        };
        out.note(format!("{}までの和と元の値の差: 外の 1 点（r = {}）で {}、中の 1 点（r = {}）で {}", title(n), even(far).trim(), even(gap(far, n)), even(near).trim(), even(gap(near, n))));
        let top = n.max(12);
        let ys = |r: f64| (0..=top).map(|k| gap(r, k)).map(|v| if v > 0.0 { v } else { f64::NAN }).collect::<Vec<_>>();
        out.graphs.push(MiniSeries {
            title: "次数ごとの、元の値との差（縦は対数）".into(),
            xs: (0..=top).map(|k| k as f64).collect(),
            series: vec![Series { name: "外の 1 点".into(), ys: ys(far) }, Series { name: "中の 1 点".into(), ys: ys(near) }],
            log: [false, true],
            follow: Follow::At(n as f64),
        });
    } else {
        out.note("電荷が見る中心の 1 点だけにあるので、0 次の項がそのまま元の値です");
    }
    Ok(Some(out))
}

/// 色・高さの範囲（4 つの見方で同じ。元の値の、大きすぎる所を除いた範囲）
fn range(mut v: Vec<f64>) -> (f64, f64) {
    v.retain(|v| v.is_finite());
    if v.is_empty() {
        return (-1.0, 1.0);
    }
    v.sort_by(f64::total_cmp);
    let at = |p: f64| v[((v.len() - 1) as f64 * p).round() as usize];
    let (lo, hi) = (at(0.02), at(0.98));
    if lo < 0.0 && hi > 0.0 {
        let m = hi.max(-lo);
        return (-m, m);
    }
    if hi > lo { (lo, hi) } else { (lo - 1.0, hi + 1.0) }
}

/// 平面の図。図の中の、外の側の格子の点の最大の差
fn plane(row: &Row, out: &mut Scene, look: &Look, radius: f64, far: f64) -> Option<f64> {
    let [x0, x1, y0, y1, z0, z1] = row.view;
    let side = if row.coarse { 72 } else if row.flat { 220 } else { 130 };
    let grid: Vec<[f64; 2]> = if row.flat {
        let r = Raster::new(RasterKind::Value, [x0, x1, y0, y1], side, side, 1);
        (0..side * side).map(|k| { let (x, y) = r.center(k % side, k / side); [x, y] }).collect()
    } else {
        let at = |a: f64, b: f64, k: usize| a + (b - a) * k as f64 / (side - 1) as f64;
        (0..side * side).map(|k| [at(x0, x1, k % side), at(y0, y1, k / side)]).collect()
    };
    let all: Vec<(f64, f64, f64)> = grid.iter().map(|p| look.at([p[0], p[1], 0.0])).collect();
    let (lo, hi) = range(all.iter().map(|v| v.1).collect());
    let mut worst: Option<f64> = None;
    for (p, v) in grid.iter().zip(&all) {
        if (p[0] - look.centre[0]).hypot(p[1] - look.centre[1]) >= far && v.1.is_finite() {
            let gap = (v.1 - v.2).abs();
            worst = Some(worst.map_or(gap, |w| w.max(gap)));
        }
    }
    if row.flat {
        out.cells = Some(Cells {
            raster: Raster { data: all.iter().map(|v| v.0 as f32).collect(), ..Raster::new(RasterKind::Value, [x0, x1, y0, y1], side, side, 1) },
            numbers: false,
            texts: Vec::new(),
            index: None,
        });
        out.cell_style = CellStyle { range: Some((lo, hi)), over: true, ..CellStyle::default() };
    } else {
        // 高い所は図の箱の端で止める（色は帯の端の色）
        let points: Vec<P3> = grid.iter().zip(&all).map(|(p, v)| row.place(&[p[0], p[1], if v.0.is_nan() { 0.0 } else { v.0.clamp(z0, z1) }])).collect();
        let values = all.iter().map(|v| if v.0.is_nan() { 0.0 } else { v.0.clamp(lo, hi) as f32 }).collect();
        out.fill(Layer { grid: Some([side, side]), range: Some((lo, hi)), ..Layer::new(Role::Main, &points).colored(values, Palette::Value) });
    }
    let ring = |r: f64| -> Vec<P3> { (0..=120).map(|k| k as f64 * std::f64::consts::TAU / 120.0).map(|t| row.place(&[look.centre[0] + r * t.cos(), look.centre[1] + r * t.sin(), 0.0])).collect() };
    out.line(Layer::new(Role::Warn, &ring(radius)).named("電荷のある半径"));
    out.line(Layer::new(Role::Aux, &ring(far)).named("その 2 倍（差を比べる外の円）"));
    worst
}

/// 1 変数の図
fn line(row: &Row, out: &mut Scene, look: &Look, radius: f64, far: f64) -> Option<f64> {
    let [x0, x1, y0, y1, ..] = row.view;
    let count = if row.coarse { 400 } else { 1600 };
    let xs: Vec<f64> = (0..=count).map(|k| x0 + (x1 - x0) * k as f64 / count as f64).collect();
    let all: Vec<(f64, f64, f64)> = xs.iter().map(|x| look.at([*x, 0.0, 0.0])).collect();
    let mut curve = |pick: &dyn Fn(&(f64, f64, f64)) -> f64, role: Role, name: &str| {
        let points: Vec<P3> = xs.iter().zip(&all).map(|(x, v)| (x, pick(v))).map(|(x, v)| if v.is_finite() && v.abs() < 1e3 * (y1 - y0) { row.place(&[*x, v]) } else { BREAK }).collect();
        out.line(Layer::new(role, &points).named(name));
    };
    curve(&|v| v.1, Role::Aux, "元の値");
    curve(&|v| v.0, Role::Main, "選んだ見方の値");
    let c = look.centre[0];
    let walls: Vec<P3> = [c - radius, c + radius].iter().flat_map(|x| [row.place(&[*x, y0]), row.place(&[*x, y1]), BREAK]).collect();
    out.line(Layer::new(Role::Warn, &walls).named("電荷のある半径"));
    xs.iter().zip(&all).filter(|(x, v)| (*x - c).abs() >= far && v.1.is_finite()).map(|(_, v)| (v.1 - v.2).abs()).reduce(f64::max)
}
