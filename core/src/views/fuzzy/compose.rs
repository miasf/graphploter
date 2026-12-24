//! 関係の合成 $\max_kT(R_{ik},S_{kj})$ の値と、通る道を囲んだ表。
//!
//! 式の中では `@relcomp(外, 中の式, R, S, 番号の数)`（[`super::notation`] が作る。外は 1 なら最大、0 なら最小。中の式の `{relp}` が $R_{ik}$、`{relq}` が $S_{kj}$）。
//!
//! ```text
//!            S          行列の積と同じ並べ方。S の列 j の真下、R の行 i の真横が
//!   R     R∘S          合成の (i, j) のマス
//! ```
//!
//! ⚙ の値: `rcX`・`rcY`（たたいたマスの座標。合成の表の外なら、左上のマス）

use fieldnum::tnorm::{joined, Joined};

use crate::expand::{mark_def_line, pretty_name, set_def_name, set_kind, Expander, Val};
use crate::functions::Func;
use crate::parser::Expr;
use crate::scene::{Act, Action, Frames, Label, Layer, Part, Role, Scene, Target, Track, BREAK, P3};
use crate::views::table::{board, number_text, Color, Paint, Place};
use crate::views::{head, Row, Shaped};

use super::notation::{LEFT, RIGHT};

/// ▶ のコマの数の上限の目安（合成のマスの数。これより多ければ、選んだマスだけ）
const FRAMES: usize = 400;
/// 升に数を書く、升の数の上限の目安
const WRITTEN: usize = 900;

/// 合成 1 つ（展開した後の式）
struct Composition {
    /// 最小を取るか
    least: bool,
    rows: usize,
    middle: usize,
    cols: usize,
    r: Vec<Expr>,
    s: Vec<Expr>,
    /// $T(R_{ik},S_{kj})$（i, j, k の順）
    cells: Vec<Expr>,
}

/// 行列の行・列の数と成分。組は、左なら 1 行、右なら 1 列
fn matrix(x: &mut Expander, e: &Expr, left: bool) -> Result<(usize, usize, Vec<Expr>), String> {
    match x.val(e)? {
        Val::S(Expr::Matrix { rows, cols, items }) => Ok((rows, cols, items)),
        Val::S(Expr::Tuple(v)) => Ok(if left { (1, v.len(), v) } else { (v.len(), 1, v) }),
        _ => Err("合成 R ∘ S の R と S は、行列（関係の強さの表）にしてください".into()),
    }
}

fn read(x: &mut Expander, args: &[Expr]) -> Result<Composition, String> {
    let (which, inner, r, s, count) = match args {
        [w, t, r, s] => (w, t, r, s, None),
        [w, t, r, s, n] => (w, t, r, s, Some(n)),
        _ => return Err("合成は R ∘_(max,min) S のように書いてください".into()),
    };
    let (rows, middle, r) = matrix(x, r, true)?;
    let (other, cols, s) = matrix(x, s, false)?;
    if middle != other {
        return Err(format!("合成では、左の表の列の数（{middle}）と右の表の行の数（{other}）をそろえてください"));
    }
    if let Some(n) = count {
        let n = x.scalar(n)?;
        if n != Expr::Num(middle as f64) {
            return Err(format!("番号 k の範囲が、真ん中の大きさと合いません（1 から {middle} まで動かしてください）"));
        }
    }
    let mut cells = Vec::with_capacity(rows * middle * cols);
    for i in 0..rows {
        for j in 0..cols {
            for k in 0..middle {
                let e = inner.substitute(&|n: &str| match n {
                    LEFT => Some(r[i * middle + k].clone()),
                    RIGHT => Some(s[k * cols + j].clone()),
                    _ => None,
                });
                cells.push(x.scalar(&e)?);
            }
        }
    }
    Ok(Composition { least: matches!(which, Expr::Num(v) if *v == 0.0), rows, middle, cols, r, s, cells })
}

/// 式の中の `@relcomp(…)`: 行列（1 列なら組）
pub(crate) fn value(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let c = read(x, args)?;
    let f = if c.least { Func::Min } else { Func::Max };
    let items: Vec<Expr> = c.cells.chunks(c.middle.max(1)).filter_map(|v| v.iter().cloned().reduce(|a, b| Expr::Call(f, vec![a, b]))).collect();
    Ok(Val::S(if c.cols == 1 && c.rows > 1 { Expr::Tuple(items) } else { Expr::Matrix { rows: c.rows, cols: c.cols, items } }))
}

/// 行の全体が合成（か、合成に名前を付けた定義の行）なら、表の絵
pub(super) fn shape(row: &Row) -> Result<Shaped, String> {
    let (name, right) = match row.source.split_once('=') {
        Some((n, r)) if !n.contains(['@', '(']) => (Some(set_def_name(n.trim())), r.trim()),
        _ => (None, row.source),
    };
    let Some(args) = head(right).filter(|h| h.name == "relcomp").and_then(|h| h.args) else { return Ok(Shaped::No) };
    let exprs: Vec<Expr> = args.iter().map(|a| crate::parser::parse_with(&a.text, &crate::expand::names()).map_err(|e| e.to_string())).collect::<Result<_, _>>()?;
    let defs = crate::expand::current_defs();
    let c = read(&mut Expander::new(&defs, row.params), &exprs)?;
    let titles = [title(&args[2].text, "左の表"), title(&args[3].text, "右の表")];
    let shown = name.as_deref().map_or("合成".to_string(), pretty_name);
    let what = format!("関係の合成 {} ∘ {}（{} 行 {} 列、真ん中 {} 個）", titles[0], titles[1], c.rows, c.cols, c.middle);
    if let Some(n) = &name {
        mark_def_line(n, Some(what.clone()));
    }
    set_kind(what.clone());
    let mut scene = Scene::new(what);
    if row.draw {
        draw(row, &mut scene, &c, &titles, &shown)?;
    }
    Ok(Shaped::Scene(scene))
}

/// 表の上の名前（式なら、長くない文だけ）
fn title(text: &str, other: &str) -> String {
    let t = text.trim();
    if t.chars().all(|c| c.is_alphanumeric() || matches!(c, '{' | '}' | '_')) { pretty_name(&crate::views::unwritten(t)) } else { other.into() }
}

fn numbers(row: &Row, v: &[Expr]) -> Result<Vec<f64>, String> {
    v.iter()
        .map(|e| {
            let p = row.compile(e, &[]).map_err(|err| crate::eval::param_error(err, || "合成の表は、数とスライダーだけで書いてください".to_string()))?;
            let mut out = [num_complex::Complex64::new(0.0, 0.0)];
            p.eval_batch(&[], &mut out);
            Ok(crate::eval::as_real(out[0]))
        })
        .collect()
}

/// 升 (i, j)（上から・左から）を囲む線。`inset` は升の端からの隙間
fn frame(top: usize, left: usize, h: usize, w: usize, inset: f64) -> [P3; 6] {
    let (x0, x1) = (left as f64 + inset, (left + w) as f64 - inset);
    let (y0, y1) = (-(top as f64) - inset, -((top + h) as f64) + inset);
    [[x0, y0, 0.0], [x1, y0, 0.0], [x1, y1, 0.0], [x0, y1, 0.0], [x0, y0, 0.0], BREAK]
}

fn draw(row: &Row, s: &mut Scene, c: &Composition, titles: &[String; 2], shown: &str) -> Result<(), String> {
    let (m, k, n) = (c.rows, c.middle, c.cols);
    let (r, t, cells) = (numbers(row, &c.r)?, numbers(row, &c.s)?, numbers(row, &c.cells)?);
    let made = joined(&cells, k, c.least);
    if m * k * n == 0 {
        return Ok(());
    }
    // 全体の升目（左上が空き。1 行 1 列の隙間）: 左上の角を原点に、上から
    let (h, w) = (k + 1 + m, k + 1 + n);
    let mut values = vec![f64::NAN; h * w];
    let mut put = |i: usize, j: usize, v: f64| values[(h - 1 - i) * w + j] = v;
    for a in 0..k {
        (0..m).for_each(|i| put(k + 1 + i, a, r[i * k + a]));
        (0..n).for_each(|j| put(a, k + 1 + j, t[a * n + j]));
    }
    for (q, v) in made.iter().enumerate() {
        put(k + 1 + q / n, k + 1 + q % n, v.value);
    }
    let place = Place { corner: [0.5, 0.5 - h as f64], index: None, ..Place::matrix([0, 0], h, w) };
    let paint = Paint::new(values.iter().copied(), Color::Value);
    s.cells = Some(board(&values, &place, &paint, values.iter().map(|v| number_text(*v)).collect(), h * w <= WRITTEN));
    let finite = values.iter().copied().filter(|v| v.is_finite());
    s.cell_style.range = Some(finite.fold((0.0, 1.0), |(a, b), v| (f64::min(a, v), f64::max(b, v))));
    s.cell_style.pick = Some(["rcX".into(), "rcY".into()]);

    let mut label = |x: f64, y: f64, text: String, role| s.labels.push(Label { at: [x, y, 0.0], text, role });
    let side = k as f64 + 1.0;
    // 表の名前は、番号の外側に
    label(0.5 * k as f64, -side + 1.05, format!("{}（行 i・列 k）", titles[0]), Role::Main);
    label(side + 0.5 * n as f64, 1.05, format!("{}（行 k・列 j）", titles[1]), Role::Main);
    label(side + n as f64 + 0.4, -side - 0.5 * m as f64, shown.into(), Role::Result);
    if h + w <= 60 {
        // 番号だけ（狭い画面で升が小さくても、升の数に重ならない）
        (0..k).for_each(|a| label(a as f64 + 0.5, -side + 0.35, (a + 1).to_string(), Role::Aux));
        (0..k).for_each(|a| label(side - 0.35, -(a as f64) - 0.5, (a + 1).to_string(), Role::Aux));
        (0..m).for_each(|i| label(-0.35, -side - i as f64 - 0.5, (i + 1).to_string(), Role::Aux));
        (0..n).for_each(|j| label(side + j as f64 + 0.5, 0.35, (j + 1).to_string(), Role::Aux));
    }

    // たたいたマス（合成の表の外なら、左上のマス）
    let at = |key: &str| row.settings.text(key).and_then(|v| v.trim().parse::<f64>().ok());
    let picked = at("rcX").zip(at("rcY")).and_then(|(x, y)| {
        let (i, j) = ((-y - side).floor(), (x - side).floor());
        (i >= 0.0 && j >= 0.0 && i < m as f64 && j < n as f64).then_some(i as usize * n + j as usize)
    });
    let q = picked.unwrap_or(0);
    let most = made.iter().map(|v| v.through.len()).max().unwrap_or(0);
    let (lane, path) = boxes(c, q, &made[q], most);
    s.line(Layer::new(Role::Aux, &lane).named("行 i と列 j"));
    s.line(Layer::new(Role::Result, &path).named(if c.least { "いちばん小さい道" } else { "いちばん強い道" }));
    let all: Vec<usize> = if made.len() <= FRAMES { (0..made.len()).collect() } else { vec![q] };
    let texts: Vec<String> = all.iter().map(|&q| sentence(c, q, &made[q], &r, &t, &cells, shown)).collect();
    if all.len() > 1 {
        let (mut lanes, mut paths) = (Vec::new(), Vec::new());
        for &q in &all {
            let (a, b) = boxes(c, q, &made[q], most);
            lanes.extend(a.into_iter().flatten());
            paths.extend(b.into_iter().flatten());
        }
        let track = |k, data| Track { target: Target::Lines(k), part: Part::All, data };
        s.frames = Some(Frames { name: "マス".into(), times: all.iter().map(|q| *q as f64 + 1.0).collect(), at: q, tracks: vec![track(0, lanes), track(1, paths)], texts });
    } else {
        texts.into_iter().for_each(|t| s.note(t));
    }
    s.note(format!(
        "{}のマス (i, j) は、{}の行 i と{}の列 j を k ごとに組み合わせた値の、いちばん{}もの。太い枠が、その値になる k。マスをたたくか ▶ で替えられます",
        spaced(shown).trim_start(),
        spaced(&titles[0]),
        spaced(&titles[1]),
        if c.least { "小さい" } else { "大きい" }
    ));
    let (cx, cy, half) = (0.5 * w as f64, -0.5 * h as f64 + 0.4, 0.62 * h.max(w) as f64 + 0.8);
    let v = &row.view;
    if v[0] > cx - half || v[1] < cx + half || v[2] > cy - half || v[3] < cy + half || v[1] - v[0] > 5.0 * half {
        s.actions.push(Action { label: "図に合わせて拡大".into(), what: Act::Zoom([cx, cy, 0.0, half]) });
    }
    Ok(())
}

/// 名前の前後の空白（日本語の呼び名には要らない）
fn spaced(name: &str) -> String {
    if name.starts_with(|c: char| c >= '\u{3000}') { name.into() } else { format!(" {name} ") }
}

/// マス q の、行 i・列 j の細い枠と、値を決めた k の太い枠。太い枠は、どのマスでも同じ数にそろえる（足りない分は、同じ所に重ねる）
fn boxes(c: &Composition, q: usize, v: &Joined, most: usize) -> (Vec<P3>, Vec<P3>) {
    let (k, n) = (c.middle, c.cols);
    let (i, j) = (q / n, q % n);
    let lane = [frame(k + 1 + i, 0, 1, k, 0.02), frame(0, k + 1 + j, k, 1, 0.02)].concat();
    let mut path = frame(k + 1 + i, k + 1 + j, 1, 1, 0.06).to_vec();
    for step in 0..most {
        match v.through.get(step).or(v.through.first()) {
            Some(&a) => {
                path.extend(frame(k + 1 + i, a, 1, 1, 0.06));
                path.extend(frame(a, k + 1 + j, 1, 1, 0.06));
            }
            None => (0..2).for_each(|_| path.extend(frame(k + 1 + i, k + 1 + j, 1, 1, 0.06))),
        }
    }
    (lane, path)
}

/// 「(1, 2) のマス: k = 1 は 0.4 と 0.3 で 0.3、k = 2 は 0.9 と 0.8 で 0.8。いちばん大きい 0.8（k = 2）」
fn sentence(c: &Composition, q: usize, v: &Joined, r: &[f64], t: &[f64], cells: &[f64], shown: &str) -> String {
    let (k, n) = (c.middle, c.cols);
    let (i, j) = (q / n, q % n);
    let steps: Vec<String> = (0..k.min(8)).map(|a| format!("k = {} は {} と {} で {}", a + 1, number_text(r[i * k + a]), number_text(t[a * n + j]), number_text(cells[q * k + a]))).collect();
    let more = if k > 8 { "、…" } else { "" };
    let through: Vec<String> = v.through.iter().map(|a| (a + 1).to_string()).collect();
    let end = if v.value.is_nan() { "値の無い k があるので、値なし".to_string() } else { format!("いちばん{}のは {}（k = {}）", if c.least { "小さい" } else { "大きい" }, number_text(v.value), through.join(", ")) };
    format!("{}の ({}, {}): {}{more}。{end}", spaced(shown).trim_start(), i + 1, j + 1, steps.join("、"))
}
