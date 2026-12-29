//! 行列の標準形の図（文書 37 の LN4）。答えの式は `crate::exact::canonical`、計算の芯は `fieldnum::canonical`。
//!
//! | 行 | 図 |
//! |---|---|
//! | `charpoly(A)`・`minpoly(A)` | $y=\chi_A(t)$ のグラフと、実数の固有値（`minpoly` は最小多項式を重ねる） |
//! | `minpoly(A, v)` | $\mathbf v,A\mathbf v,A^2\mathbf v,\ldots$ の矢印と、初めての 1 次関係の折れ線（▶） |
//! | `jordanblocks(A)` | 固有値ごとの箱の図。左から j 列目の高さは $\dim\ker(A-\lambda I)^j$ の増えた数（▶ で j を進める） |
//! | `gershgorin(A)` | 円板と固有値。▶ で、対角行列から A まで非対角の成分を大きくする |
//! | `neumann(A)` | $\lVert A^k\rVert$ と $\rho(A)^k$ の棒と、$\sum A^k$ が収束するか |
//! | `smith(M)`・`hermite(M)` | 整数の 2 次のとき、M の列（行）の張る格子と、標準形の基底 |
//! | $e^{tA}$ | 単位の正方形と矢印が、$x'=Ax$ の道すじに乗って運ばれる（▶ で t） |
//! | ほか | 図は無い（答えの式だけ） |

use fieldnum::canonical::{self as canon};
use fieldnum::matrices::{eigenvalues, singular_values, spectral_radius};

use super::{Arg, Row, Shaped};
use crate::exact::canonical::{read, real_roots, Command, Over};
use crate::exact::eigen::Eigen;
use crate::exact::poly::Poly;
use crate::exact::{matfun, Budget};
use crate::scene::{Arrow, Follow, Frames, InputPoint, Label, Layer, MiniSeries, Part, Role, Scene, Series, Target, Track, Write, BREAK, P3};

const WORK: u64 = 20_000_000;

/// 行列の成分の値と、有理数ならその分解
struct Numbers {
    rows: usize,
    cols: usize,
    a: Vec<(f64, f64)>,
    items: Vec<crate::parser::Expr>,
}

fn short(v: f64) -> String {
    crate::equation::format_number((v * 1e4).round() / 1e4 + 0.0)
}

fn complex_text(z: (f64, f64)) -> String {
    match z.1 {
        y if y.abs() < 5e-5 => short(z.0),
        y if z.0.abs() < 5e-5 => format!("{}i", short(y)),
        y => format!("{} {} {}i", short(z.0), if y < 0.0 { "−" } else { "+" }, short(y.abs())),
    }
}

fn below(k: usize) -> String {
    k.to_string().chars().filter_map(|c| "₀₁₂₃₄₅₆₇₈₉".chars().nth(c.to_digit(10)? as usize)).collect()
}

fn above(k: usize) -> String {
    if k == 1 { String::new() } else { k.to_string().chars().filter_map(|c| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(c.to_digit(10)? as usize)).collect() }
}

fn numbers(row: &Row, text: &str) -> Result<Numbers, String> {
    let e = crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string())?;
    let Some((rows, cols, items)) = crate::expand::matrix_value(&e, row.params)? else {
        return Err(format!("{text} は行列ではありません（A = … の行を足すか、行列を書いてください）"));
    };
    crate::expand::note_names(&items);
    let a = items
        .iter()
        .map(|e| {
            let p = row.compile(e, &[]).ok()?;
            let mut out = [num_complex::Complex64::new(0.0, 0.0)];
            p.eval_batch(&[], &mut out);
            (out[0].re.is_finite() && out[0].im.is_finite()).then_some((out[0].re, out[0].im))
        })
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| crate::eval::only_numbers(&items, row.params, || format!("{text} の成分は、数とスライダーだけで書いてください")))?;
    Ok(Numbers { rows, cols, a, items })
}

impl Numbers {
    fn square(&self, what: &str) -> Result<usize, String> {
        if self.rows == self.cols && self.cols > 1 { Ok(self.rows) } else { Err(format!("{what}は、2 次以上の正方行列で使います（{}×{} です）", self.rows, self.cols)) }
    }
    fn exact(&self, row: &Row) -> Option<Eigen> {
        super::matrix_functions::exact_eigen(&self.items, self.rows, row.params)?.ok()
    }
    /// 固有値。有理数の行列なら、因数分解した根
    fn eigenvalues(&self, exact: Option<&Eigen>) -> Result<Vec<(f64, f64)>, String> {
        let mut out = match exact.and_then(|e| Some((e, matfun::eigenvalues(e)?))) {
            Some((e, v)) => v.into_iter().flat_map(|(g, z)| std::iter::repeat_n(z, e.groups[g].mult)).collect(),
            None => eigenvalues(self.rows, &self.a).ok_or("固有値を求められませんでした")?,
        };
        out.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
        Ok(out)
    }
}

/// 名前だけでは見つからない行: 括弧の無い `smith ⟦…⟧`・体を書いた `diagonalize(A, ℝ)`・`eig(A, B)`、$x'=Ax$、$e^{tA}$ だけの行
pub fn shape(row: &Row) -> Result<Shaped, String> {
    let s = row.source;
    if s.starts_with(['{', '@']) {
        let Some(cmd) = read(s) else { return shape_equation(row) };
        super::note_sliders(s, row.params);
        if cmd.over.is_some() || cmd.args.len() == 1 || cmd.op == "eig" {
            return command(row, &cmd, &row.args()).map(|s| match (&cmd.over, cmd.op.as_str()) {
                // ℚ・ℝ・ℂ の上の固有値は、今までの固有空間の図
                (Some(Ok(Over::Q | Over::R | Over::C)), "eig" | "diagonalize" | "jordan") => Shaped::Rewrite(format!("@eig({})", cmd.args[0])),
                _ => Shaped::Scene(s),
            });
        }
        return Ok(Shaped::No);
    }
    shape_equation(row)
}

fn shape_equation(row: &Row) -> Result<Shaped, String> {
    let s = row.source;
    if s.contains("'") {
        return Ok(super::matrix_functions::vector_equation(s, row.params).map_or(Shaped::No, |text| {
            crate::expand::add_note("x は (x, y) などの点と読みました");
            Shaped::Rewrite(text)
        }));
    }
    if (s.starts_with("e^(") || s.starts_with("exp")) && s.contains('t') && !s.contains(['=', '<', '>', '∈', ',']) || s.starts_with("e^(") && s.contains('⟦') && !s.contains('=') {
        return flow(row).map(|f| f.map_or(Shaped::No, Shaped::Scene));
    }
    Ok(Shaped::No)
}

/// $e^{tA}$ だけの行（t はスライダーでない。2 次）: 正方形が運ばれる図と、$x'=Ax$ の道すじ
pub(crate) fn flow(row: &Row) -> Result<Option<Scene>, String> {
    if row.params.contains_key("t") || crate::expand::is_defined("t") {
        return Ok(None);
    }
    let Ok(e) = crate::parser::parse_with(row.source, &crate::expand::names()) else { return Ok(None) };
    let Some((rows, cols, items)) = crate::expand::matrix_value(&e, row.params)? else { return Ok(None) };
    if cols < 2 {
        return Ok(None);
    }
    crate::expand::note_names(&items);
    super::note_sliders(row.source, row.params);
    let programs = items.iter().map(|e| row.compile(e, &["t"])).collect::<Result<Vec<_>, _>>();
    let Ok(programs) = programs else { return Ok(None) };
    let mut out = Scene::new(format!("e^(tA)（{rows}×{cols} の行列。x' = Ax の流れで、t 秒後の点は e^(tA) x）"));
    // A = λI + N なら、伸びとせん断の積
    let velocity = crate::exact::vanish::term_with(row.source, row.params, &[]).ok().and_then(|(t, _)| crate::exact::matrix::EMat::of_term(&t)).and_then(|m| {
        let a = m.a.iter().map(|x| crate::exact::diff::subst_checked(&crate::exact::diff::diff(x, "t").ok()?, "t", &crate::exact::term::Term::zero()).ok()).collect::<Option<_>>()?;
        super::symmetry::shear::stretch_and_shear(&crate::exact::matrix::EMat { a, ..m })
    });
    velocity.into_iter().for_each(|n| out.note(n));
    if rows != 2 {
        out.note("図は 2 次の行列で描きます");
        return Ok(Some(out));
    }
    if !row.draw {
        return Ok(Some(out));
    }
    const STEPS: usize = 80;
    const SPAN: f64 = 4.0;
    let at = |t: f64| -> [f64; 4] {
        let mut v = [0.0; 4];
        for (k, p) in programs.iter().enumerate() {
            let mut z = [num_complex::Complex64::new(0.0, 0.0)];
            p.eval_batch(&[&[t]], &mut z);
            v[k] = z[0].re;
        }
        v
    };
    let half = 0.5 * (row.view[1] - row.view[0]).max(row.view[3] - row.view[2]);
    // −2〜2 秒の行列。大きくなりすぎた所からは道すじを切る
    let count = if row.coarse { 60 } else { 240 };
    let mats: Vec<[f64; 4]> = (0..=2 * count).map(|k| at(0.5 * SPAN * (k as f64 / count as f64 - 1.0))).collect();
    let map = |m: &[f64; 4], p: [f64; 2]| [m[0] * p[0] + m[1] * p[1], m[2] * p[0] + m[3] * p[1]];
    let mut lines: Vec<P3> = Vec::new();
    for k in 0..8 {
        let a = std::f64::consts::TAU * k as f64 / 8.0;
        let p = [0.45 * half * a.cos(), 0.45 * half * a.sin()];
        for m in &mats {
            let q = map(m, p);
            lines.push(if q[0].hypot(q[1]) <= 3.0 * half { row.place(&[q[0], q[1], 0.0]) } else { BREAK });
        }
        lines.push(BREAK);
    }
    out.line(Layer::new(Role::Aux, &lines));
    let square = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    let place = |p: [f64; 2]| row.place(&[p[0], p[1], 0.0]);
    let fill = |m: &[f64; 4]| -> Vec<P3> { [0, 1, 2, 0, 2, 3].iter().map(|&k| place(map(m, square[k]))).collect() };
    let arrows = |m: &[f64; 4]| -> Vec<P3> { vec![place([0.0, 0.0]), place(map(m, [1.0, 0.0])), place([0.0, 0.0]), place(map(m, [0.0, 1.0]))] };
    let times: Vec<f64> = (0..=STEPS).map(|k| SPAN * k as f64 / STEPS as f64).collect();
    let frames: Vec<[f64; 4]> = times.iter().map(|t| at(*t)).collect();
    if frames.iter().flatten().any(|v| !v.is_finite()) {
        out.note("t = 4 までに大きくなりすぎるので、動かす図は描けません");
        return Ok(Some(out));
    }
    let start = STEPS / 4;
    let f = out.fill(Layer::new(Role::Main, &fill(&frames[start])));
    let ends = arrows(&frames[start]);
    out.arrows = vec![
        Arrow { role: Role::Result, tone: 0, from: ends[0], to: ends[1], tag: "e₁ の先".into() },
        Arrow { role: Role::Main, tone: 2, from: ends[2], to: ends[3], tag: "e₂ の先".into() },
    ];
    out.frames = Some(Frames {
        name: "t".into(),
        times: times.clone(),
        at: start,
        tracks: vec![
            Track { target: Target::Fills(f), part: Part::All, data: frames.iter().flat_map(|m| fill(m).into_iter().flatten()).collect() },
            Track { target: Target::Arrows, part: Part::All, data: frames.iter().flat_map(|m| arrows(m).into_iter().flatten()).collect() },
        ],
        texts: frames.iter().zip(&times).map(|(m, t)| format!("t = {}: 面積 {} 倍 = e^(t tr A)", short(*t), short(m[0] * m[3] - m[1] * m[2]))).collect(),
    });
    Ok(Some(out))
}

/// `名前(…)` の行
pub fn row(row: &Row) -> Result<Shaped, String> {
    let args = row.args();
    let head = super::head(row.source).map(|h| h.name).unwrap_or_default();
    let first = |what: &str| args.first().cloned().filter(|_| args.len() == 1).ok_or_else(|| format!("{what}(A) の引数は、行列 1 つです"));
    super::note_sliders(row.source, row.params);
    Ok(Shaped::Scene(match head.as_str() {
        "jordanblocks" => blocks(row, &first("jordanblocks")?)?,
        "gershgorin" => gershgorin(row, &first("gershgorin")?)?,
        "neumann" => neumann(row, &first("neumann")?)?,
        _ => {
            let Some(cmd) = read(row.source) else { return Ok(Shaped::No) };
            command(row, &cmd, &args)?
        }
    }))
}

fn command(row: &Row, cmd: &Command, args: &[Arg]) -> Result<Scene, String> {
    if let Some(Err(why)) = &cmd.over {
        return Err(why.clone());
    }
    let first = cmd.args.first().ok_or_else(|| format!("{}(A) の中に、行列を書いてください", cmd.op))?;
    let over = cmd.over.is_some();
    match (cmd.op.as_str(), cmd.args.len()) {
        ("minpoly", 2) if !over => return krylov(row, cmd, args),
        ("charpoly" | "minpoly", _) if !over => {
            if let Ok(m) = numbers(row, first) {
                return curve(row, &m, cmd.op == "minpoly");
            }
        }
        ("smith" | "hermite", 1) => {
            if let Ok(m) = numbers(row, first) {
                if let Some(s) = lattice(row, &m, cmd.op == "smith") {
                    return Ok(s);
                }
            }
        }
        _ => {}
    }
    let field = if let Some(Ok(Over::P(p))) = &cmd.over { format!("𝔽{} の上の", below(*p as usize)) } else { String::new() };
    Ok(Scene::new(field + match cmd.op.as_str() {
        "charpoly" => "固有多項式 det(tI − A)",
        "minpoly" => "最小多項式（A を代入すると零行列になる、最低次のモニック多項式）",
        "rcf" => "有理標準形（不変因子の同伴行列を並べた形）",
        "smith" => "スミス標準形 UMV = D",
        "hermite" => "行のエルミート標準形 UM = H",
        "triangularize" => "三角化 P⁻¹AP = T",
        "simdiag" => "同時対角化 P⁻¹AP・P⁻¹BP",
        "eig" if cmd.args.len() == 2 => "一般化固有値 Ax = λBx",
        "eig" => "固有値",
        "diagonalize" => "対角化",
        "jordan" => "ジョルダン標準形",
        "schur" => "シュア分解 A = QTQ*（T は上三角、Q はユニタリ）",
        "realschur" => "実シュア分解 A = QTQᵀ（Q は直交行列）",
        "matpow" => "A のべき Aᵏ（k は文字）",
        _ => "行列の標準形",
    }))
}

// ---------------------------------------------------------------------------
// 多項式のグラフ
// ---------------------------------------------------------------------------

fn curve(row: &Row, m: &Numbers, minimal: bool) -> Result<Scene, String> {
    let n = m.square(if minimal { "最小多項式" } else { "固有多項式" })?;
    let exact = m.exact(row);
    if minimal && exact.is_none() {
        return Err("最小多項式は、成分が整数か分数の行列で決まります（小数の誤差で変わるため）".into());
    }
    let ev = m.eigenvalues(exact.as_ref())?;
    let real = match &exact {
        Some(e) => real_roots(&e.charpoly, None),
        None => ev.iter().filter(|z| z.1.abs() < 1e-9).count(),
    };
    let name = if minimal { "最小多項式" } else { "固有多項式" };
    let mut out = Scene::new(format!("{name}のグラフ（{n} 次の行列、違う実数の固有値 {real} 個）"));
    let mut shown = ev.clone();
    shown.dedup_by(|a, b| (a.0 - b.0).hypot(a.1 - b.1) < 1e-9);
    out.note(format!("固有値 {}{}", if exact.is_some() { "" } else { "≈ " }, shown.iter().map(|z| complex_text(*z)).collect::<Vec<_>>().join("、")));
    if !row.draw {
        return Ok(out);
    }
    // 根から値を作る（展開した係数より、桁落ちが少ない）
    let value = |roots: &[((f64, f64), usize)], t: f64| roots.iter().fold((1.0, 0.0), |p: (f64, f64), (z, k)| (0..*k).fold(p, |p, _| (p.0 * (t - z.0) + p.1 * z.1, p.1 * (t - z.0) - p.0 * z.1))).0;
    let all: Vec<((f64, f64), usize)> = ev.iter().map(|z| (*z, 1)).collect();
    let (lo, hi) = (row.view[0], row.view[1]);
    let count = if row.coarse { 201 } else { 801 };
    let line = |roots: &[((f64, f64), usize)]| -> Vec<P3> { (0..count).map(|k| lo + (hi - lo) * k as f64 / (count - 1) as f64).map(|t| row.place(&[t, value(roots, t), 0.0])).collect() };
    if minimal {
        out.line(Layer::new(Role::Aux, &line(&all)).tone(1).named("固有多項式"));
        let e = exact.as_ref().ok_or("内部エラー: 分解がありません")?;
        let minpoly = matfun::minimal(&e.a, &Budget::new(WORK));
        let mut roots = Vec::new();
        let values = matfun::eigenvalues(e).ok_or("固有値を求められませんでした")?;
        for (g, z) in values {
            let factor = &e.groups[g].factor;
            let mut k = 0;
            let mut p = minpoly.divrem(factor);
            while p.1.is_zero() {
                k += 1;
                p = p.0.divrem(factor);
            }
            roots.push((z, k));
        }
        out.line(Layer::new(Role::Main, &line(&roots)).named("最小多項式"));
    } else {
        out.line(Layer::new(Role::Main, &line(&all)));
    }
    let points: Vec<P3> = shown.iter().filter(|z| z.1.abs() < 1e-9).map(|z| row.place(&[z.0, 0.0, 0.0])).collect();
    if !points.is_empty() {
        out.point(Layer::new(Role::Result, &points));
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// v, Av, A²v, …
// ---------------------------------------------------------------------------

fn krylov(row: &Row, cmd: &Command, args: &[Arg]) -> Result<Scene, String> {
    let m = numbers(row, &cmd.args[0])?;
    let n = m.square("minpoly(A, v)")?;
    let v = numbers(row, &cmd.args[1]).map_err(|_| "minpoly(A, v) の v は、数のベクトルにしてください".to_string())?;
    if v.a.len() != n || v.rows != 1 && v.cols != 1 {
        return Err(format!("minpoly(A, v) の v は、{n} 成分のベクトルにしてください"));
    }
    let rational = |items: &[crate::parser::Expr]| items.iter().map(|e| crate::linalg::rational_value(e, row.params).map(|q| q.0)).collect::<Option<Vec<_>>>();
    let (Some(a), Some(w)) = (rational(&m.items), rational(&v.items)) else {
        return Err("ベクトルの最小多項式は、成分が整数か分数のときに決まります（小数の誤差で変わるため）".into());
    };
    let budget = Budget::new(WORK);
    let c = canon::vector_minpoly(&crate::exact::canonical::Ratios(&budget), &canon::Mat::new(n, n, a), &w);
    let d = c.len() - 1;
    let mut out = Scene::new(format!("ベクトルの最小多項式（{d} 次。v, Av, A²v, … の張る空間は {d} 次元）"));
    let room = if row.flat { 2 } else { 3 };
    if n > room {
        out.note(format!("{n} 次元のベクトルなので、図は描けません{}", if n == 3 { "（3D 表示にすると描けます）" } else { "" }));
        return Ok(out);
    }
    if !row.draw || d == 0 {
        return Ok(out);
    }
    let mut seq: Vec<Vec<f64>> = vec![v.a.iter().map(|z| z.0).collect()];
    for k in 0..d {
        let x = &seq[k];
        seq.push((0..n).map(|i| (0..n).map(|j| m.a[i * n + j].0 * x[j]).sum()).collect());
    }
    let at = |v: &[f64]| row.place(&[v[0], v[1], v.get(2).copied().unwrap_or(0.0)]);
    let origin = vec![0.0; n];
    let name = |k: usize| match k {
        0 => "v".to_string(),
        k => format!("A{}v", above(k)),
    };
    out.arrows = seq.iter().enumerate().map(|(k, w)| Arrow { role: if k == d { Role::Result } else { Role::Main }, tone: 0, from: at(&origin), to: at(w), tag: name(k) }).collect();
    // A^d v = −c₀v − c₁Av − … を、原点から継ぎ足した折れ線で
    let mut path = vec![origin.clone()];
    let mut words = Vec::new();
    for k in (0..d).filter(|&k| !c[k].is_zero()) {
        let x = -c[k].to_f64().value();
        let last = path[path.len() - 1].clone();
        path.push(last.iter().zip(&seq[k]).map(|(p, q)| p + x * q).collect());
        words.push(format!("{}{}", if x == 1.0 { String::new() } else if x == -1.0 { "−".into() } else { short(x) }, name(k)));
    }
    let relation = format!("{} = {}", name(d), if words.is_empty() { "0".into() } else { words.join(" + ").replace("+ −", "− ").replace("+ -", "− ") });
    out.note(relation.clone());
    let line = out.line(Layer::new(Role::Aux, &path.iter().map(|p| at(p)).collect::<Vec<_>>()).tone(2));
    let steps = d + path.len();
    let total = d + 1;
    out.frames = Some(Frames {
        name: "段".into(),
        times: (0..steps).map(|k| k as f64).collect(),
        at: steps - 1,
        tracks: vec![
            Track { target: Target::Arrows, part: Part::Shown, data: (0..steps).flat_map(|k| [0.0, (k + 1).min(total) as f64]).collect() },
            Track { target: Target::Lines(line), part: Part::Shown, data: (0..steps).flat_map(|k| [0.0, if k < total { 0.0 } else { (k - total + 2) as f64 }]).collect() },
        ],
        texts: (0..steps).map(|k| if k < d { format!("{} まで独立", name(k)) } else if k == d { format!("{} は、前のベクトルの 1 次結合になる", name(d)) } else { relation.clone() }).collect(),
    });
    // v をつかんで動かす
    if row.flat {
        out.handles.extend(args.get(1).and_then(|a| row.handle(a, at(&seq[0]))));
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// ジョルダン細胞の箱
// ---------------------------------------------------------------------------

fn blocks(row: &Row, arg: &Arg) -> Result<Scene, String> {
    let m = numbers(row, &arg.text)?;
    let n = m.square("ジョルダン細胞の図")?;
    let e = m.exact(row).ok_or("ジョルダン細胞は、成分が整数か分数の行列で決まります（小数の誤差で変わるため）")?;
    let budget = Budget::new(WORK);
    let values = matfun::eigenvalues(&e).ok_or("固有値を求められませんでした")?;
    // 因数ごとの細胞の大きさ（長い順）
    let sizes = e
        .groups
        .iter()
        .map(|g| crate::exact::eigen::jordan_chains(g, n, &budget).map(|c| c.iter().map(Vec::len).collect::<Vec<_>>()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| "計算が大きすぎます".to_string())?;
    let mut roots = values;
    roots.sort_by(|a, b| a.1 .0.total_cmp(&b.1 .0).then(a.1 .1.total_cmp(&b.1 .1)));
    let one = |g: usize, z: (f64, f64)| format!("λ = {}: {}", complex_text(z), sizes[g].iter().map(usize::to_string).collect::<Vec<_>>().join(" + "));
    let mut out = Scene::new(format!("ジョルダン細胞（{}）", if sizes.iter().flatten().all(|s| *s == 1) { "すべてのジョルダン細胞の大きさが 1 なので、対角化できる" } else { "大きさ 2 以上の細胞があるので、対角化できない" }));
    out.note(format!("細胞の大きさ {}", roots.iter().map(|(g, z)| one(*g, *z)).collect::<Vec<_>>().join("、")));
    if !row.draw {
        return Ok(out);
    }
    let widths: Vec<usize> = roots.iter().map(|(g, _)| sizes[*g].iter().copied().max().unwrap_or(0)).collect();
    let gap = 1.5;
    let total = widths.iter().sum::<usize>() as f64 + gap * (roots.len() - 1) as f64;
    let deepest = widths.iter().copied().max().unwrap_or(1);
    let mut left = -total / 2.0;
    let mut tracks = Vec::new();
    for (k, ((g, z), w)) in roots.iter().zip(&widths).enumerate() {
        // j 列目には、大きさが j 以上の細胞の数だけ箱を積む
        let heights: Vec<usize> = (1..=*w).map(|j| sizes[*g].iter().filter(|s| **s >= j).count()).collect();
        let (mut fill, mut edge) = (Vec::new(), Vec::new());
        for (j, h) in heights.iter().enumerate() {
            for i in 0..*h {
                let (x, y, d) = (left + j as f64, i as f64, 0.06);
                let c = [[x + d, y + d], [x + 1.0 - d, y + d], [x + 1.0 - d, y + 1.0 - d], [x + d, y + 1.0 - d]].map(|p| row.place(&[p[0], p[1], 0.0]));
                fill.extend([c[0], c[1], c[2], c[0], c[2], c[3]]);
                edge.extend([c[0], c[1], c[2], c[3], c[0], BREAK]);
            }
            out.labels.push(Label { at: row.place(&[left + j as f64 + 0.5, -0.35, 0.0]), text: (j + 1).to_string(), role: Role::Aux });
        }
        out.labels.push(Label { at: row.place(&[left + *w as f64 / 2.0, -1.1, 0.0]), text: format!("λ = {}", complex_text(*z)), role: Role::Main });
        let (f, l) = (out.fill(Layer::new(Role::Main, &fill).tone(k as u8)), out.line(Layer::new(Role::Main, &edge).tone(k as u8)));
        let boxes = |j: usize| heights.iter().take(j).sum::<usize>() as f64 * 6.0;
        for target in [Target::Fills(f), Target::Lines(l)] {
            tracks.push(Track { target, part: Part::Shown, data: (1..=deepest).flat_map(|j| [0.0, boxes(j)]).collect() });
        }
        left += *w as f64 + gap;
    }
    let dims = |j: usize| roots.iter().map(|(g, z)| format!("λ = {}: {}", complex_text(*z), sizes[*g].iter().map(|s| (*s).min(j)).sum::<usize>())).collect::<Vec<_>>().join("、");
    out.frames = Some(Frames {
        name: "j".into(),
        times: (1..=deepest).map(|j| j as f64).collect(),
        at: deepest - 1,
        tracks,
        texts: (1..=deepest).map(|j| format!("dim ker (A − λI){} は {}", above(j), dims(j))).collect(),
    });
    out.note("横の 1 段が細胞 1 つ。j 列目の箱の数は dim ker (A − λI)ʲ の増えた数");
    Ok(out)
}

// ---------------------------------------------------------------------------
// ゲルシュゴリンの円板
// ---------------------------------------------------------------------------

/// 前のコマの並びに合わせて、固有値を並べ替える（近い組から順に）
fn follow(before: &[(f64, f64)], now: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    let n = before.len();
    let mut pairs: Vec<(f64, usize, usize)> = (0..n * n).map(|k| ((before[k / n].0 - now[k % n].0).hypot(before[k / n].1 - now[k % n].1), k / n, k % n)).collect();
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0).then((a.1, a.2).cmp(&(b.1, b.2))));
    let mut out = vec![None; n];
    let mut used = vec![false; n];
    for (_, i, j) in pairs {
        if out[i].is_none() && !used[j] {
            out[i] = Some(now[j]);
            used[j] = true;
        }
    }
    out.into_iter().zip(before).map(|(z, b)| z.unwrap_or(*b)).collect()
}

fn gershgorin(row: &Row, arg: &Arg) -> Result<Scene, String> {
    const STEPS: usize = 40;
    const AROUND: usize = 96;
    let m = numbers(row, &arg.text)?;
    let n = m.square("ゲルシュゴリンの円板")?;
    let radius: Vec<f64> = (0..n).map(|i| (0..n).filter(|&j| j != i).map(|j| m.a[i * n + j].0.hypot(m.a[i * n + j].1)).sum()).collect();
    let center: Vec<(f64, f64)> = (0..n).map(|i| m.a[i * n + i]).collect();
    let mut out = Scene::new(format!("ゲルシュゴリンの円板（{n} 枚。固有値は、どれかの円板に入る）"));
    let exact = m.exact(row);
    let ev = m.eigenvalues(exact.as_ref())?;
    // 共役な組は 1 つにまとめ、桁をそろえる（スライダーを動かしても、行の高さが変わりにくいように）
    let digits = |v: f64| format!("{v:.2}").replace('-', "−");
    let mirrored = |z: (f64, f64)| ev.iter().any(|w| (w.0 - z.0).hypot(w.1 + z.1) < 1e-9);
    let shown: Vec<String> = ev
        .iter()
        .filter_map(|z| match z.1 {
            y if y.abs() < 5e-3 => Some(digits(z.0)),
            y if mirrored(*z) => (y > 0.0).then(|| format!("{} ± {}i", digits(z.0), digits(y))),
            y => Some(format!("{} {} {}i", digits(z.0), if y < 0.0 { "−" } else { "+" }, digits(y.abs()))),
        })
        .collect();
    out.note(format!("固有値 ≈ {}", shown.join("、")));
    // つながった塊
    let mut part: Vec<usize> = (0..n).collect();
    for _ in 0..n {
        for i in 0..n {
            for j in 0..n {
                if (center[i].0 - center[j].0).hypot(center[i].1 - center[j].1) <= radius[i] + radius[j] {
                    let low = part[i].min(part[j]);
                    (part[i], part[j]) = (low, low);
                }
            }
        }
    }
    let mut kinds: Vec<usize> = part.clone();
    kinds.sort_unstable();
    kinds.dedup();
    // 離れた塊ごとに、円板の枚数と同じ数の固有値が入る
    out.note(format!("離れた塊 {} つ（固有値は {} 個）", kinds.len(), kinds.iter().map(|k| part.iter().filter(|p| *p == k).count().to_string()).collect::<Vec<_>>().join("・")));
    let clear = (0..n).all(|i| center[i].0.hypot(center[i].1) > radius[i]);
    out.note(if clear { "0 を含む円板が無い: A は正則" } else { "0 を含む円板がある: 正則かは決まらない" });
    if !row.draw {
        return Ok(out);
    }
    let ring = |s: f64| -> Vec<P3> {
        (0..n)
            .flat_map(|i| (0..=AROUND + 1).map(move |k| (i, k)))
            .map(|(i, k)| {
                if k > AROUND {
                    return BREAK;
                }
                let t = std::f64::consts::TAU * k as f64 / AROUND as f64;
                row.place(&[center[i].0 + s * radius[i] * t.cos(), center[i].1 + s * radius[i] * t.sin(), 0.0])
            })
            .collect()
    };
    let flat = |p: &[P3]| p.iter().flatten().copied().collect::<Vec<f64>>();
    // A(s) = D + s(A − D) の固有値を、s = 0 の対角の成分から追う
    let mut paths = vec![center.clone()];
    for k in 1..=STEPS {
        let s = k as f64 / STEPS as f64;
        let a: Vec<(f64, f64)> = (0..n * n).map(|k| if k / n == k % n { m.a[k] } else { (s * m.a[k].0, s * m.a[k].1) }).collect();
        let now = if k == STEPS { ev.clone() } else { eigenvalues(n, &a).ok_or("固有値を求められませんでした")? };
        paths.push(follow(&paths[k - 1], now));
    }
    let at = |z: &(f64, f64)| row.place(&[z.0, z.1, 0.0]);
    for i in 0..n {
        // 円板の塗り（扇形の三角形）
        let r: Vec<P3> = ring(1.0)[i * (AROUND + 2)..i * (AROUND + 2) + AROUND + 1].to_vec();
        let c = at(&center[i]);
        out.fill(Layer::new(Role::Aux, &r.windows(2).flat_map(|w| [c, w[0], w[1]]).collect::<Vec<_>>()).tone(i as u8));
    }
    let circles = out.line(Layer::new(Role::Main, &ring(1.0)));
    let trail: Vec<P3> = (0..n).flat_map(|i| paths.iter().map(move |p| p[i]).map(|z| at(&z)).chain([BREAK]).collect::<Vec<_>>()).collect();
    out.line(Layer::new(Role::Aux, &trail));
    out.point(Layer::new(Role::Open, &center.iter().map(at).collect::<Vec<_>>()).named("対角の成分"));
    let eigen = out.point(Layer::new(Role::Result, &paths[STEPS].iter().map(at).collect::<Vec<_>>()).named("固有値"));
    out.frames = Some(Frames {
        name: "s".into(),
        times: (0..=STEPS).map(|k| k as f64 / STEPS as f64).collect(),
        at: STEPS,
        tracks: vec![
            Track { target: Target::Lines(circles), part: Part::All, data: (0..=STEPS).flat_map(|k| flat(&ring(k as f64 / STEPS as f64))).collect() },
            Track { target: Target::Points(eigen), part: Part::All, data: paths.iter().flat_map(|p| flat(&p.iter().map(at).collect::<Vec<_>>())).collect() },
        ],
        texts: (0..=STEPS).map(|k| format!("対角の外の成分を {} 倍した行列", short(k as f64 / STEPS as f64))).collect(),
    });
    // 行に書いた行列なら、中心をつかんで対角の成分を動かす
    let found = row.numbers_in();
    if arg.text.starts_with('⟦') && found.len() == n * n {
        for (i, c) in center.iter().enumerate() {
            out.handles.push(InputPoint { at: at(c), write: [Write::Number(i * n + i), Write::None, Write::None], within: None });
        }
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// ノイマン級数
// ---------------------------------------------------------------------------

/// $\rho(A)<1$ か（1 の際は、分かるときだけ）
enum Circle {
    Inside,
    Outside,
    /// ちょうど 1（有理数の行列の固有値に ±1・絶対値 1 の複素数がある）
    On,
    Unsure,
}

fn circle(rho: f64, exact: Option<&Eigen>) -> Circle {
    if (rho - 1.0).abs() > 1e-9 {
        return if rho < 1.0 { Circle::Inside } else { Circle::Outside };
    }
    // 絶対値がちょうど 1 の根 α は、α と 1/α（= 共役）がどちらも根なので、因数が係数を逆に並べたものの ± 倍になる
    let Some(e) = exact else { return Circle::Unsure };
    let own = |p: &Poly| {
        let mut r = p.0.clone();
        r.reverse();
        let r = Poly::new(r);
        !r.is_zero() && r.deg() == p.deg() && r.monic() == p.monic()
    };
    let near = |g: usize| matfun::roots(&e.groups[g].factor).is_some_and(|v| v.iter().any(|z| (z.0.hypot(z.1) - 1.0).abs() <= 1e-9));
    let mut on = false;
    for (_, g) in e.groups.iter().enumerate().filter(|(k, _)| near(*k)) {
        // 1 次と、判別式が負の 2 次なら、逆に並べて同じ因数の根の絶対値はちょうど 1
        if g.factor.deg() <= 2 && own(&g.factor) {
            on = true;
        } else {
            return Circle::Unsure;
        }
    }
    if on { Circle::On } else { Circle::Unsure }
}

/// Σ Aᵏ が収束するかの文
fn power_words(told: &Circle, rho: f64) -> String {
    match told {
        Circle::Inside => format!("Σ Aᵏ は収束して、和は (I − A)⁻¹（スペクトル半径 ρ(A) ≈ {} < 1）", short(rho)),
        Circle::Outside => format!("Σ Aᵏ は発散（スペクトル半径 ρ(A) ≈ {} > 1）", short(rho)),
        Circle::On => "Σ Aᵏ は発散（スペクトル半径 ρ(A) = 1 なので、Aᵏ が 0 に近づかない）".into(),
        Circle::Unsure => "Σ Aᵏ が収束するかは、数値では決められません（スペクトル半径 ρ(A) が 1 に近すぎる）".into(),
    }
}

/// 行列の文の Σ Aᵏ が収束するか（文と、収束すると分かったか）。項ごとに開く図（[`super::histories::orders`]）が使う
pub(crate) fn power_sum(row: &Row, text: &str) -> Result<(String, bool), String> {
    let m = numbers(row, text)?;
    let n = m.square("ノイマン級数 Σ Aᵏ ")?;
    let exact = m.exact(row);
    let rho = m.eigenvalues(exact.as_ref()).map(|v| v.iter().map(|z| z.0.hypot(z.1)).fold(0.0, f64::max)).unwrap_or_else(|_| spectral_radius(n, &m.a));
    let told = circle(rho, exact.as_ref());
    Ok((power_words(&told, rho), matches!(told, Circle::Inside)))
}

fn neumann(row: &Row, arg: &Arg) -> Result<Scene, String> {
    let m = numbers(row, &arg.text)?;
    let n = m.square("ノイマン級数 Σ Aᵏ ")?;
    let exact = m.exact(row);
    let rho = m.eigenvalues(exact.as_ref()).map(|v| v.iter().map(|z| z.0.hypot(z.1)).fold(0.0, f64::max)).unwrap_or_else(|_| spectral_radius(n, &m.a));
    let told = circle(rho, exact.as_ref());
    let mut out = Scene::new(power_words(&told, rho));
    // ‖A^k‖₂（作用素ノルム）
    const TERMS: usize = 40;
    let times = |p: &[(f64, f64)], q: &[(f64, f64)]| -> Vec<(f64, f64)> {
        (0..n * n).map(|k| (0..n).fold((0.0, 0.0), |s: (f64, f64), l| { let (x, y) = (p[k / n * n + l], q[l * n + k % n]); (s.0 + x.0 * y.0 - x.1 * y.1, s.1 + x.0 * y.1 + x.1 * y.0) })).collect()
    };
    let mut power: Vec<(f64, f64)> = (0..n * n).map(|k| (f64::from(u8::from(k / n == k % n)), 0.0)).collect();
    let mut norms = Vec::new();
    for _ in 0..=TERMS {
        norms.push(singular_values(n, n, &power).first().copied().unwrap_or(f64::NAN));
        power = times(&power, &m.a);
    }
    let peak = (0..norms.len()).filter(|&k| norms[k].is_finite()).max_by(|&a, &b| norms[a].total_cmp(&norms[b]).then(b.cmp(&a))).unwrap_or(0);
    if matches!(told, Circle::Inside) {
        out.note(format!("‖Aᵏ‖ は、k = {peak} の {} が最大で、その後 0 に近づく", short(norms[peak])));
    }
    if matches!(told, Circle::Inside) && norms.iter().any(|v| *v < 1e-300) {
        out.note("A はべき零なので、和は有限で終わる");
    }
    if !row.draw {
        return Ok(out);
    }
    let kept: Vec<usize> = (0..=TERMS).filter(|&k| norms[k].is_finite() && norms[k] < 1e12).collect();
    let at = |k: usize, y: f64| row.place(&[k as f64, y, 0.0]);
    let bars: Vec<P3> = kept.iter().flat_map(|&k| [at(k, 0.0), at(k, norms[k]), BREAK]).collect();
    let stems = out.line(Layer::new(Role::Aux, &bars));
    let tips = out.point(Layer::new(Role::Main, &kept.iter().map(|&k| at(k, norms[k])).collect::<Vec<_>>()).named("‖Aᵏ‖"));
    let last = kept.len().saturating_sub(1) as f64;
    out.line(Layer::new(Role::Result, &(0..=400).map(|i| i as f64 * last / 400.0).map(|x| row.place(&[x, rho.powf(x), 0.0])).collect::<Vec<_>>()).named("ρ(A)ᵏ"));
    out.frames = Some(Frames {
        name: "k".into(),
        times: kept.iter().map(|k| *k as f64).collect(),
        at: kept.len() - 1,
        tracks: vec![
            Track { target: Target::Lines(stems), part: Part::Shown, data: (1..=kept.len()).flat_map(|k| [0.0, 3.0 * k as f64]).collect() },
            Track { target: Target::Points(tips), part: Part::Shown, data: (1..=kept.len()).flat_map(|k| [0.0, k as f64]).collect() },
        ],
        texts: kept.iter().map(|&k| format!("‖A{}‖ ≈ {}", if k == 0 { "⁰".into() } else { above(k) }, crate::equation::format_number(norms[k]))).collect(),
    });
    let log = |v: f64| if v > 0.0 { v } else { f64::NAN };
    out.graphs.push(MiniSeries {
        title: "‖Aᵏ‖（縦は対数）".into(),
        xs: kept.iter().map(|k| *k as f64).collect(),
        series: vec![Series { name: "‖Aᵏ‖".into(), ys: kept.iter().map(|&k| log(norms[k])).collect() }, Series { name: "ρ(A)ᵏ".into(), ys: kept.iter().map(|&k| log(rho.powi(k as i32))).collect() }],
        log: [false, true],
        follow: Follow::Frames,
    });
    Ok(out)
}

// ---------------------------------------------------------------------------
// 整数の行列の格子
// ---------------------------------------------------------------------------

/// 平面の格子: `smith` は M の列、エルミートは M の行の、整数を係数にした 1 次結合の全部。2 次元で、階数が 2 のときだけ
fn lattice(row: &Row, m: &Numbers, smith: bool) -> Option<Scene> {
    let whole = |v: f64| (v.fract() == 0.0 && v.abs() < 1e9).then_some(v as i64);
    let a: Vec<i64> = m.a.iter().map(|z| if z.1 == 0.0 { whole(z.0) } else { None }).collect::<Option<_>>()?;
    // 張るベクトルの並び
    let given: Vec<[i64; 2]> = match (smith, m.rows, m.cols) {
        (true, 2, c) => (0..c).map(|j| [a[j], a[c + j]]).collect(),
        (false, r, 2) => (0..r).map(|i| [a[2 * i], a[2 * i + 1]]).collect(),
        _ => return None,
    };
    // 標準形の基底（ユークリッドの互除法）: (g, s), (0, d)
    let mut rest = given.clone();
    while let Some(p) = (0..rest.len()).filter(|&i| rest[i][0] != 0).min_by_key(|&i| rest[i][0].abs()) {
        let head = rest[p];
        if rest.iter().filter(|v| v[0] != 0).count() == 1 {
            break;
        }
        for (i, v) in rest.iter_mut().enumerate() {
            if i != p {
                let q = v[0].div_euclid(head[0]);
                *v = [v[0] - q * head[0], v[1] - q * head[1]];
            }
        }
    }
    let gcd = |a: i64, b: i64| { let (mut a, mut b) = (a.abs(), b.abs()); while b != 0 { (a, b) = (b, a % b); } a };
    let head = rest.iter().find(|v| v[0] != 0).map(|v| if v[0] < 0 { [-v[0], -v[1]] } else { *v })?;
    let d = rest.iter().filter(|v| v[0] == 0).fold(0, |g, v| gcd(g, v[1]));
    if d == 0 {
        return None;
    }
    let (g, s) = (head[0], head[1].rem_euclid(d));
    let index = g * d;
    // スミスの基底: ℤ² の基底 u₁, u₂ で、d₁u₁, d₂u₂ が格子の基底になるもの
    let basis: Vec<([i64; 2], i64)> = if smith {
        let q = canon::smith(&Whole, &canon::Mat::new(2, m.cols, a.clone()))?;
        let diagonal = q.diagonal();
        let mut u = [0, 1].map(|k| [*q.u_inv.at(0, k), *q.u_inv.at(1, k)]);
        // 短い向きに選び直す: u₂ に u₁ の整数倍、u₁ に (d₂/d₁)u₂ の整数倍を足しても、格子の基底のまま
        for _ in 0..8 {
            for (k, step) in [(1, 1), (0, diagonal[1] / diagonal[0])] {
                let w = u[1 - k].map(|x| x * step);
                let c = ((u[k][0] * w[0] + u[k][1] * w[1]) as f64 / (w[0] * w[0] + w[1] * w[1]) as f64).round() as i64;
                u[k] = [u[k][0] - c * w[0], u[k][1] - c * w[1]];
            }
        }
        // 右上の側に向ける
        let up = |v: [i64; 2]| if v[1] < 0 || v[1] == 0 && v[0] < 0 { v.map(|x| -x) } else { v };
        (0..2).map(|k| (up(u[k]), diagonal[k])).collect()
    } else {
        vec![([g, s], 1), ([0, d], 1)]
    };
    let kind = if smith { format!("スミス標準形: 列の張る格子は、ℤ² の中の {index} 分の 1（d₁d₂ = {} · {}）", basis[0].1, basis[1].1) } else { format!("エルミート標準形: 行の張る格子の、三角の基底 ({g}, {s}), (0, {d})") };
    let mut out = Scene::new(kind);
    if smith {
        out.note(format!("ℤ² の基底 u₁, u₂ を選ぶと、格子の基底が {}u₁, {}u₂ になる", if basis[0].1 == 1 { String::new() } else { basis[0].1.to_string() }, if basis[1].1 == 1 { String::new() } else { basis[1].1.to_string() }));
    }
    if !row.draw {
        return Some(out);
    }
    let at = |v: [i64; 2]| row.place(&[v[0] as f64, v[1] as f64, 0.0]);
    let area = (row.view[1] - row.view[0]) * (row.view[3] - row.view[2]);
    let span = |k: usize, step: i64, from: i64| -> Vec<i64> {
        let (lo, hi) = (row.view[2 * k].ceil() as i64, row.view[2 * k + 1].floor() as i64);
        let first = lo + (from - lo).rem_euclid(step);
        (0..).map(|i| first + i * step).take_while(|x| *x <= hi).collect()
    };
    if area <= 4000.0 {
        let all: Vec<P3> = span(0, 1, 0).into_iter().flat_map(|x| span(1, 1, 0).into_iter().map(move |y| [x, y])).map(at).collect();
        out.point(Layer::new(Role::Faint, &all).named("ℤ²"));
    }
    if area / index as f64 <= 20_000.0 {
        let points: Vec<P3> = span(0, g, 0).into_iter().flat_map(|x| span(1, d, x / g * s).into_iter().map(move |y| [x, y])).map(at).collect();
        out.point(Layer::new(Role::Main, &points).named("格子"));
    } else {
        out.note("点が多いので、拡大すると格子の点を描きます");
    }
    let origin = at([0, 0]);
    let ends: Vec<[i64; 2]> = basis.iter().map(|(u, k)| [u[0] * k, u[1] * k]).collect();
    let corner = [ends[0][0] + ends[1][0], ends[0][1] + ends[1][1]];
    let cell = [origin, at(ends[0]), at(corner), at(ends[1])];
    out.fill(Layer::new(Role::Result, &[cell[0], cell[1], cell[2], cell[0], cell[2], cell[3]]));
    out.arrows.extend(given.iter().enumerate().map(|(k, v)| Arrow { role: Role::Faint, tone: 0, from: origin, to: at(*v), tag: format!("m{}", below(k + 1)) }));
    for (k, (u, d)) in basis.iter().enumerate() {
        let tag = if !smith { format!("h{}", below(k + 1)) } else { format!("{}u{}", if *d == 1 { String::new() } else { d.to_string() }, below(k + 1)) };
        out.arrows.push(Arrow { role: Role::Result, tone: 0, from: origin, to: at(ends[k]), tag });
        if smith && *d != 1 {
            out.arrows.push(Arrow { role: Role::Main, tone: 0, from: origin, to: at(*u), tag: format!("u{}", below(k + 1)) });
        }
    }
    Some(out)
}

/// 整数（図の小さな数だけ）
struct Whole;

impl canon::Ring for Whole {
    type E = i64;
    fn zero(&self) -> i64 {
        0
    }
    fn one(&self) -> i64 {
        1
    }
    fn add(&self, a: &i64, b: &i64) -> i64 {
        a.wrapping_add(*b)
    }
    fn neg(&self, a: &i64) -> i64 {
        a.wrapping_neg()
    }
    fn mul(&self, a: &i64, b: &i64) -> i64 {
        a.wrapping_mul(*b)
    }
}
impl canon::Euclid for Whole {
    fn divrem(&self, a: &i64, b: &i64) -> (i64, i64) {
        (a.div_euclid(*b), a.rem_euclid(*b))
    }
    fn smaller(&self, a: &i64, b: &i64) -> bool {
        a.abs() < b.abs()
    }
    fn unit(&self, a: &i64) -> (i64, i64) {
        (a.signum(), a.signum())
    }
}
