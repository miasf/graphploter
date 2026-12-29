//! テンソルの成分の格子・断面・縮約の内訳。軸の数はいくつでもよい。
//!
//! 受け取るのは「形 `&[usize]`」と「行優先に並べた成分」（後ろの添字がいちばん速く動く。添字は 1 始まり）だけで、成分の出どころは知らない。
//! 軸ごとの役を ⚙ で選ぶ: **縦**・**横**（自由な軸）・**固定**（番号のスライダーで断面を動かす）・**足す**（縮約。重み $w$ を付けられる）。
//!
//! - 番号は整数。成分どうしを線でつながない。固定した番号が軸の範囲の外なら、別の番号にすり替えずに、そう言って何も描かない
//! - 塗りの色は値（テンソル全体の最小〜最大。断面を替えても目盛りは同じ）、中の形の大きさは絶対値、形は符号（正は四角・負はひし形）。
//!   複素数は、形の大きさが絶対値、色が偏角（色の輪）。0 には偏角が無いので、色も形も付けない
//! - 決めていない成分は「未定」（0 と書かない）。未定の成分を足した和も未定
//! - 足す軸があれば、足す番号ごとの断面を横に並べ、右の端に和を置く。選んだ成分の、足している項を棒で描く。和は同じ項を足したもの

use crate::equation::format_number;
use crate::eval::Params;
use crate::exact::num::Rat;
use crate::parser::Expr;
use crate::raster::{Raster, RasterKind};
use crate::scene::{Cells, CellStyle, Knob, Label, Layer, Palette, Role, Scene, BREAK, P3};
use crate::views::Row;
use num_complex::Complex64;

/// 選んだ成分（図の座標）の鍵
const PICK: [&str; 2] = ["tcx", "tcy"];
/// 棒の部分の高さ
const BARS: f64 = 1.6;

/// 成分 1 つの値。`exact` は、実部と虚部が有理数で分かったときだけ
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Value {
    pub z: Complex64,
    pub exact: Option<[Rat; 2]>,
}

impl Value {
    /// 決めていない成分。足しても掛けても未定のまま
    fn undecided() -> Value {
        Value { z: Complex64::new(f64::NAN, 0.0), exact: None }
    }

    fn is_undecided(&self) -> bool {
        self.z.re.is_nan() || self.z.im.is_nan()
    }

    fn zero() -> Value {
        Value { z: Complex64::new(0.0, 0.0), exact: Some([Rat::ZERO, Rat::ZERO]) }
    }

    #[cfg(test)]
    fn rational(q: Rat) -> Value {
        Value::gaussian([q, Rat::ZERO])
    }

    /// 実部と虚部から
    fn gaussian(q: [Rat; 2]) -> Value {
        Value { z: Complex64::new(q[0].to_f64().value(), q[1].to_f64().value()), exact: Some(q) }
    }

    /// 式の値（スライダーは今の値）。数と決まらなければ `None`
    pub(crate) fn of(e: &Expr, params: &Params) -> Option<Value> {
        crate::views::measure::note_sliders(e, params);
        // 虚数単位の多項式と読み、i² = −1 で実部と虚部に分ける
        let unit = "imaginary";
        let marked = e.rewrite(&|e| matches!(e, Expr::Const(crate::parser::Constant::I)).then(|| Expr::Var(unit.into())));
        if let Some(p) = super::zeros::polynomial(&marked, &[unit.into()], params) {
            let mut q = [Rat::ZERO, Rat::ZERO];
            for (k, c) in &p.t {
                let k = k.first().copied().unwrap_or(0) as usize;
                let c = if k % 4 > 1 { -c.clone() } else { c.clone() };
                q[k % 2] = q[k % 2].clone() + c;
            }
            return Some(Value::gaussian(q));
        }
        let p = crate::eval::Program::compile_with(e, &[], params).ok()?;
        crate::expand::note_params(p.used_params());
        let mut o = [Complex64::new(0.0, 0.0)];
        p.eval_batch(&[], &mut o);
        (o[0].re.is_finite() && o[0].im.is_finite()).then_some(Value { z: o[0], exact: None })
    }

    fn times(&self, o: &Value) -> Value {
        match (&self.exact, &o.exact) {
            (Some([a, b]), Some([c, d])) => Value::gaussian([a.clone() * c - b.clone() * d, a.clone() * d + b.clone() * c]),
            _ => Value { z: self.z * o.z, exact: None },
        }
    }

    fn plus(&self, o: &Value) -> Value {
        match (&self.exact, &o.exact) {
            (Some([a, b]), Some([c, d])) => Value::gaussian([a.clone() + c, b.clone() + d]),
            _ => Value { z: self.z + o.z, exact: None },
        }
    }

    /// 文が値そのものか（丸めていないか）
    fn plain(&self) -> bool {
        self.exact.as_ref().is_some_and(|q| q.iter().all(super::zeros::plain))
    }

    fn text(&self) -> String {
        if self.is_undecided() {
            return "未定".into();
        }
        let short = |v: f64| format_number(format!("{v:.3}").parse().unwrap_or(v));
        let [re, im] = match &self.exact {
            Some([a, b]) => [super::zeros::number(a), super::zeros::number(b)],
            None => [short(self.z.re), short(self.z.im)],
        };
        // 虚部の大きさが 1 なら i だけ、分数なら (1/3)i
        let unit = |b: &str| match b {
            "1" => "i".into(),
            b if b.contains('/') => format!("({b})i"),
            b => format!("{b}i"),
        };
        let size = im.trim_start_matches('−');
        match (self.z.re, self.z.im) {
            (_, 0.0) => re,
            (0.0, b) => format!("{}{}", if b < 0.0 { "−" } else { "" }, unit(size)),
            (_, b) => format!("{re}{}{}", if b < 0.0 { "−" } else { "+" }, unit(size)),
        }
    }
}

/// 軸の役
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Part {
    /// 縦（下へ 1, 2, 3, …）
    Down,
    /// 横
    Across,
    /// 番号を 1 つに固定（1 始まり。範囲の外かもしれない）
    Fixed(i64),
    /// 足す
    Sum,
}

/// 軸の役を ⚙ から決める。選んでいない軸は、後ろの `summed` 本が足す、ほかは 1 つ目の空きが縦、2 つ目が横、残りは 1 番に固定
pub(crate) fn parts(row: &Row, axes: usize, summed: usize) -> Result<Vec<Part>, String> {
    let chosen: Vec<Option<&str>> = (1..=axes).map(|k| row.settings.text(&format!("tax{k}"))).collect();
    let taken = |what: &str| chosen.iter().filter(|c| **c == Some(what)).count();
    for (what, name) in [("down", "縦"), ("across", "横")] {
        if taken(what) > 1 {
            return Err(format!("{name}にする軸は 1 つだけです"));
        }
    }
    let (mut down, mut across) = (taken("down") == 0, taken("across") == 0);
    (0..axes)
        .map(|k| {
            Ok(match chosen[k] {
                Some("down") => Part::Down,
                Some("across") => Part::Across,
                Some("sum") => Part::Sum,
                None if k + summed >= axes => Part::Sum,
                None if down => {
                    down = false;
                    Part::Down
                }
                None if across => {
                    across = false;
                    Part::Across
                }
                _ => {
                    let v = row.settings.number(&format!("tat{}", k + 1), 1.0);
                    if v.fract() != 0.0 || !v.is_finite() {
                        return Err(format!("{} 番目の軸の番号 {} は整数ではありません（番号は整数だけです）", k + 1, format_number(v)));
                    }
                    Part::Fixed(v as i64)
                }
            })
        })
        .collect()
}

/// 行優先の位置（添字は 0 始まり）
fn offset(shape: &[usize], index: &[usize]) -> usize {
    shape.iter().zip(index).fold(0, |p, (n, i)| p * n + i)
}

/// 縮約の答えの成分 1 つと、足した項
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Entry {
    /// 足す番号（1 始まり）と、元の成分・重みを掛けた項
    pub terms: Vec<(Vec<usize>, Value, Value)>,
    pub sum: Value,
}

/// 役の決まったテンソル
pub(crate) struct Table<'a> {
    shape: &'a [usize],
    cells: &'a [Value],
    parts: &'a [Part],
    /// 足す軸ごとの重み（軸の番号の順。無ければ 1）
    weights: &'a [Option<Vec<Value>>],
    pub rows: usize,
    pub cols: usize,
}

impl<'a> Table<'a> {
    pub(crate) fn new(shape: &'a [usize], cells: &'a [Value], parts: &'a [Part], weights: &'a [Option<Vec<Value>>]) -> Result<Table<'a>, String> {
        if shape.iter().product::<usize>() != cells.len() || parts.len() != shape.len() || weights.len() != shape.len() {
            return Err("内部エラー: テンソルの成分の数が、形と合いません".into());
        }
        for (k, (p, n)) in parts.iter().zip(shape).enumerate() {
            if let Part::Fixed(v) = p {
                if *v < 1 || *v > *n as i64 {
                    return Err(format!("{} 番目の軸の番号 {} は範囲の外です（1〜{n}）", k + 1, format_number(*v as f64)));
                }
            }
            if let Some(w) = &weights[k] {
                if *p == Part::Sum && w.len() != *n {
                    return Err(format!("{} 番目の軸の重みは {n} 個にしてください（今は {} 個）", k + 1, w.len()));
                }
            }
        }
        let size = |what: Part| parts.iter().zip(shape).find(|(p, _)| **p == what).map_or(1, |(_, n)| *n);
        Ok(Table { shape, cells, parts, weights, rows: size(Part::Down), cols: size(Part::Across) })
    }

    /// 足す軸の番号の組の全部（足す軸が無ければ、空の組 1 つ）
    pub(crate) fn sums(&self) -> Vec<Vec<usize>> {
        let sizes: Vec<usize> = self.parts.iter().zip(self.shape).filter(|(p, _)| **p == Part::Sum).map(|(_, n)| *n).collect();
        sizes.iter().fold(vec![Vec::new()], |all, n| all.iter().flat_map(|v| (0..*n).map(move |i| [v.as_slice(), &[i]].concat())).collect())
    }

    /// 縦 i・横 j・足す番号 s（0 始まり）の、元の成分
    pub(crate) fn at(&self, i: usize, j: usize, s: &[usize]) -> &Value {
        let mut next = s.iter();
        let index: Vec<usize> = self
            .parts
            .iter()
            .map(|p| match p {
                Part::Down => i,
                Part::Across => j,
                Part::Fixed(v) => *v as usize - 1,
                Part::Sum => *next.next().unwrap_or(&0),
            })
            .collect();
        &self.cells[offset(self.shape, &index)]
    }

    fn weight(&self, s: &[usize]) -> Option<Value> {
        let axes = self.parts.iter().zip(self.weights).filter(|(p, _)| **p == Part::Sum).map(|(_, w)| w);
        let mut out: Option<Value> = None;
        for (w, i) in axes.zip(s) {
            if let Some(w) = w {
                out = Some(out.map_or_else(|| w[*i].clone(), |o| o.times(&w[*i])));
            }
        }
        out
    }

    /// 答えの成分 (i, j) の内訳。和は、項をそのまま足したもの
    pub(crate) fn entry(&self, i: usize, j: usize) -> Entry {
        let terms: Vec<(Vec<usize>, Value, Value)> = self
            .sums()
            .into_iter()
            .map(|s| {
                let v = self.at(i, j, &s).clone();
                let t = self.weight(&s).map_or_else(|| v.clone(), |w| v.times(&w));
                (s.iter().map(|k| k + 1).collect(), v, t)
            })
            .collect();
        let sum = terms.iter().fold(Value::zero(), |a, t| a.plus(&t.2));
        Entry { terms, sum }
    }
}

/// 色の輪の中の位置（0〜1）。0 には無い
fn phase(z: Complex64) -> Option<f32> {
    (z.norm() > 0.0).then(|| (z.arg() / std::f64::consts::TAU).rem_euclid(1.0) as f32)
}

/// 中心・半分の幅の、四角（`diamond` ならひし形）の 4 隅
fn corners(x: f64, y: f64, h: f64, diamond: bool) -> [[f64; 2]; 4] {
    if diamond {
        [[x - h, y], [x, y - h], [x + h, y], [x, y + h]]
    } else {
        [[x - h, y - h], [x + h, y - h], [x + h, y + h], [x - h, y + h]]
    }
}

/// 軸の名前（1 番目から i, j, k, l, m, n, p, q。9 番目からは番号）
fn letter(k: usize) -> String {
    ["i", "j", "k", "l", "m", "n", "p", "q"].get(k).map_or_else(|| format!("n{}", k + 1), |s| s.to_string())
}

/// 足す軸の重みを ⚙（`tw3` = `1,−1,2`・`w`）から
fn weights(row: &Row, parts: &[Part]) -> Result<Vec<Option<Vec<Value>>>, String> {
    parts
        .iter()
        .enumerate()
        .map(|(k, p)| {
            let text = row.settings.text(&format!("tw{}", k + 1)).unwrap_or("").trim();
            if *p != Part::Sum || text.is_empty() {
                return Ok(None);
            }
            let text = if crate::views::split_args(text).is_some_and(|v| v.len() > 1) { format!("({text})") } else { text.into() };
            let e = row.exprs(&text).map_err(|e| format!("{} 番目の軸の重み: {e}", k + 1))?;
            let e = match e.as_slice() {
                [Expr::Matrix { items, .. }] => items.clone(),
                [Expr::List(items, ..)] => items.clone(),
                _ => e,
            };
            e.iter().map(|e| Value::of(e, row.params)).collect::<Option<Vec<_>>>().map(Some).ok_or_else(|| format!("{} 番目の軸の重みは、数を並べてください", k + 1))
        })
        .collect()
}

/// 図。`summed` は、和の行の足す番号の本数（後ろの軸。無ければ 0）。`name` は呼び名、`letters` は軸の文字（無ければ i, j, k, …）、`cells` は行優先の成分の式（決めていない成分は `None`）
pub(crate) fn picture(row: &Row, name: &str, letters: Option<&[String]>, shape: &[usize], cells: &[Option<Expr>], summed: usize) -> Result<Scene, String> {
    let size = shape.iter().map(usize::to_string).collect::<Vec<_>>().join("×");
    let mut out = Scene::new(if summed > 0 { format!("{name}足し算の内訳（足す前の項 {size}）") } else { format!("{name} の成分の格子（{} 軸、{size}）", shape.len()) });
    let Some(values) = cells.iter().map(|e| e.as_ref().map_or_else(|| Some(Value::undecided()), |e| Value::of(e, row.params))).collect::<Option<Vec<_>>>() else {
        return Err(format!("{name} の成分に、数と決まらないものがあります（文字はスライダーか定義にしてください）"));
    };
    let parts = parts(row, shape.len(), summed);
    // ⚙ に渡す軸の役（誤りのときも、直せるように出す）
    if let Ok(p) = &parts {
        for (p, n) in p.iter().zip(shape) {
            let (what, at) = match p {
                Part::Down => ("down", 1),
                Part::Across => ("across", 1),
                Part::Sum => ("sum", 1),
                Part::Fixed(v) => ("fix", *v),
            };
            out.knobs.push(Knob { key: "taxis", name: what.into(), value: *n as f64, slider: None });
            out.knobs.push(Knob { key: "tindex", name: what.into(), value: at as f64, slider: None });
        }
    }
    let made = parts.and_then(|p| Ok((weights(row, &p)?, p)));
    let (weights, parts) = match made {
        Ok(v) => v,
        Err(e) => {
            out.note(e);
            return Ok(out);
        }
    };
    let table = match Table::new(shape, &values, &parts, &weights) {
        Ok(t) => t,
        Err(e) => {
            out.note(e);
            return Ok(out);
        }
    };
    if row.draw {
        let letters: Vec<String> = letters.map_or_else(|| (0..shape.len()).map(letter).collect(), <[String]>::to_vec);
        draw(row, &mut out, if summed > 0 { "項" } else { name }, &letters, &table);
    }
    Ok(out)
}

/// 「T の (i, j, 2, ·) 成分」の添字の文。`s` は足す番号（無ければ文字のまま）
fn index_text(letters: &[String], parts: &[Part], at: Option<(usize, usize)>, s: Option<&[usize]>) -> String {
    let mut sums = 0;
    let v = parts.iter().enumerate().map(|(k, p)| match p {
        Part::Down => at.map_or_else(|| letters[k].clone(), |a| (a.0 + 1).to_string()),
        Part::Across => at.map_or_else(|| letters[k].clone(), |a| (a.1 + 1).to_string()),
        Part::Fixed(v) => v.to_string(),
        Part::Sum => {
            sums += 1;
            s.and_then(|s| s.get(sums - 1)).map_or_else(|| letters[k].clone(), usize::to_string)
        }
    });
    v.collect::<Vec<_>>().join(", ")
}

fn draw(row: &Row, out: &mut Scene, name: &str, letters: &[String], t: &Table) {
    let sums = t.sums();
    let adding = t.parts.contains(&Part::Sum);
    let (r, c) = (t.rows, t.cols);
    // 足す番号ごとの断面を横に並べ、右の端に和（間は 1 マス）
    let blocks = sums.len() + usize::from(adding);
    let width = blocks * (c + 1) - 1;
    let left = |b: usize| (b * (c + 1)) as f64 + 0.5;
    let total: Vec<Entry> = if adding { (0..r).flat_map(|i| (0..c).map(move |j| (i, j))).map(|(i, j)| t.entry(i, j)).collect() } else { Vec::new() };
    let value = |b: usize, i: usize, j: usize| if b < sums.len() { t.at(i, j, &sums[b]).clone() } else { total[i * c + j].sum.clone() };

    let all: Vec<&Value> = t.cells.iter().chain(total.iter().map(|e| &e.sum)).filter(|v| !v.is_undecided()).collect();
    let complex = all.iter().any(|v| v.z.im != 0.0);
    let far = all.iter().map(|v| v.z.norm()).fold(0.0, f64::max);
    let (lo, hi) = all.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(v.z.re), b.max(v.z.re)));

    let mut raster = Raster::new(RasterKind::Value, [0.5, 0.5 + width as f64, -(r as f64) - 0.5, -0.5], width, r, 1);
    let mut texts = vec![String::new(); width * r];
    let (mut squares, mut diamonds, mut wheel, mut hue) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for b in 0..blocks {
        for i in 0..r {
            for j in 0..c {
                let v = value(b, i, j);
                // 画像は下の行から
                let at = (r - 1 - i) * width + b * (c + 1) + j;
                raster.data[at] = if complex { v.z.norm() } else { v.z.re } as f32;
                texts[at] = v.text();
                let size = if far > 0.0 { 0.46 * (v.z.norm() / far).sqrt() } else { 0.0 };
                if size == 0.0 || v.is_undecided() {
                    continue;
                }
                let q = corners(left(b) + j as f64 + 0.5, -(i as f64) - 1.0, size, !complex && v.z.re < 0.0).map(|p| row.place(&p));
                if let (true, Some(h)) = (complex, phase(v.z)) {
                    wheel.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
                    hue.extend([h; 6]);
                } else {
                    let line = if v.z.re < 0.0 { &mut diamonds } else { &mut squares };
                    line.extend([q[0], q[1], q[2], q[3], q[0], BREAK]);
                }
            }
        }
    }
    out.cells = Some(Cells { raster, numbers: true, texts, index: None });
    let range = if complex || lo > hi { (0.0, far) } else { (lo, hi) };
    out.cell_style = CellStyle { range: Some(if range.0 < range.1 { range } else { (range.0 - 0.5, range.1 + 0.5) }), pick: Some(PICK.map(String::from)), unit: "", over: true };
    // 層の数は、値で変えない
    if complex {
        out.fill(Layer { range: Some((0.0, 1.0)), ..Layer::new(Role::Main, &wheel).colored(hue, Palette::Phase).named("偏角（0 には無し）") });
    } else {
        out.line(Layer::new(Role::Aux, &squares).named("正（四角の大きさが絶対値）"));
        out.line(Layer::new(Role::Aux, &diamonds).tone(3).named("負（ひし形の大きさが絶対値）"));
    }

    // 番号と題
    let vague = (0..blocks).any(|b| (0..r).any(|i| (0..c).any(|j| value(b, i, j).is_undecided())));
    let mut label = |x: f64, y: f64, text: String, role: Role| out.labels.push(Label { at: row.place(&[x, y]), text, role });
    for i in 0..r {
        label(0.2, -(i as f64) - 1.0, (i + 1).to_string(), Role::Aux);
    }
    for b in 0..blocks {
        for j in 0..c {
            label(left(b) + j as f64 + 0.5, -0.3, (j + 1).to_string(), Role::Aux);
        }
        let middle = left(b) + c as f64 / 2.0;
        let title = if b == sums.len() { "和".into() } else { let s: Vec<usize> = sums[b].iter().map(|k| k + 1).collect(); format!("({})", index_text(letters, t.parts, None, Some(&s))) };
        label(middle, 0.3, title, Role::Main);
    }

    if vague {
        out.note("「未定」は、決めた行の無い成分です（0 とは限りません）");
    }

    // 選んだ成分。並びの間・外を押したままなら、近い成分にすり替えずに言う
    let (x, y) = (row.settings.number(PICK[0], left(0) + 0.5), row.settings.number(PICK[1], -1.0));
    let (dx, dy) = ((x - 0.5).floor(), (-y - 0.5).floor());
    let inside = dx >= 0.0 && dy >= 0.0 && (dx as usize) < width && (dy as usize) < r && (dx as usize) % (c + 1) < c;
    if !inside {
        out.note("選んだ成分は、今の格子の外です（成分を押すと選び直せます）");
        out.note(" ");
        return;
    }
    let (i, j) = (dy as usize, dx as usize % (c + 1));
    let frame = |b: usize| {
        let q = corners(left(b) + j as f64 + 0.5, -(i as f64) - 1.0, 0.5, false).map(|p| row.place(&p));
        [q[0], q[1], q[2], q[3], q[0], BREAK]
    };
    if !adding {
        out.line(Layer::new(Role::Result, &frame(0)).named("選んだ成分"));
        out.note(format!("{name} の ({}) 成分 = {}", index_text(letters, t.parts, Some((i, j)), None), value(0, i, j).text()));
        out.note(" ");
        return;
    }
    // 元の成分が全部光る。和の成分も
    out.line(Layer::new(Role::Result, &(0..blocks).flat_map(frame).collect::<Vec<P3>>()).named("足している成分と、和"));
    let e = &total[i * c + j];
    let top = e.terms.iter().map(|t| t.2.z.norm()).fold(e.sum.z.norm(), f64::max);
    let base = -(r as f64) - 1.2 - BARS;
    let scale = if top > 0.0 { BARS / top } else { 0.0 };
    let (mut plus, mut minus, mut hues) = (Vec::new(), Vec::new(), Vec::new());
    for (b, v) in e.terms.iter().map(|t| &t.2).chain([&e.sum]).enumerate() {
        if v.is_undecided() {
            out.labels.push(Label { at: row.place(&[left(b) + j as f64 + 0.5, base + 0.25]), text: v.text(), role: Role::Aux });
            continue;
        }
        let (x, h) = (left(b) + j as f64 + 0.5, scale * if complex { v.z.norm() } else { v.z.re });
        let q = [[x - 0.35, base], [x + 0.35, base], [x + 0.35, base + h], [x - 0.35, base + h]].map(|p| row.place(&p));
        let bar = [q[0], q[1], q[2], q[0], q[2], q[3]];
        if let (true, Some(p)) = (complex, phase(v.z)) {
            plus.extend(bar);
            hues.extend([p; 6]);
        } else if h < 0.0 {
            minus.extend(bar);
        } else if h > 0.0 {
            plus.extend(bar);
        }
        out.labels.push(Label { at: row.place(&[x, base + h + if h < 0.0 { -0.25 } else { 0.25 }]), text: v.text(), role: if b == e.terms.len() { Role::Result } else { Role::Aux } });
    }
    if complex {
        out.fill(Layer { range: Some((0.0, 1.0)), ..Layer::new(Role::Main, &plus).colored(hues, Palette::Phase) });
    } else {
        out.fill(Layer::new(Role::Main, &plus).named("足す項（正）と和"));
        out.fill(Layer::new(Role::Main, &minus).tone(3).named("足す項（負）"));
    }
    out.line(Layer::new(Role::Faint, &[row.place(&[0.5, base]), row.place(&[0.5 + width as f64, base])]));
    let summed = t.parts.iter().zip(letters).filter(|(p, _)| **p == Part::Sum).map(|(_, l)| l.as_str()).collect::<Vec<_>>().join(", ");
    let heavy = t.weights.iter().zip(t.parts).any(|(w, p)| *p == Part::Sum && w.is_some());
    out.note(format!("{summed} について足す: 和の ({}, {}) 成分 {} {}（{} 個の項の和{}）", i + 1, j + 1, if e.sum.plain() || e.sum.is_undecided() { "=" } else { "≈" }, e.sum.text(), e.terms.len(), if heavy { "。項は、成分 × 重み" } else { "" }));
    let shown = e.terms.iter().map(|t| t.2.text()).collect::<Vec<_>>();
    // 項が多いときは、文には初めの 8 つ（棒は全部）
    let list = shown.iter().take(8).map(|t| if t.contains('−') || t.contains('+') { format!("({t})") } else { t.clone() }).collect::<Vec<_>>().join(" + ");
    if e.sum.is_undecided() {
        out.note("足す項に未定の成分があるので、和も未定です");
        return;
    }
    let exact = e.sum.plain() && e.terms.iter().all(|t| t.2.plain());
    out.note(format!("{} {} {list}{}", e.sum.text(), if exact { "=" } else { "≈" }, if shown.len() > 8 { format!(" + …（ほか {} 個）", shown.len() - 8) } else { String::new() }));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbers(v: impl IntoIterator<Item = i64>) -> Vec<Value> {
        v.into_iter().map(|k| Value::rational(Rat::from(k))).collect()
    }

    /// 2×3×2 の T_{ijk} = 100i + 10j + k
    fn sample() -> (Vec<usize>, Vec<Value>) {
        let mut v = Vec::new();
        for i in 1..=2 {
            for j in 1..=3 {
                for k in 1..=2 {
                    v.push(100 * i + 10 * j + k);
                }
            }
        }
        (vec![2, 3, 2], numbers(v))
    }

    #[test]
    fn slices_read_the_written_index() {
        let (shape, cells) = sample();
        let none = vec![None, None, None];
        let parts = [Part::Down, Part::Across, Part::Fixed(2)];
        let t = Table::new(&shape, &cells, &parts, &none).unwrap();
        assert_eq!((t.rows, t.cols), (2, 3));
        assert_eq!(t.at(1, 2, &[]).text(), "232");
        // 1 番目の軸を固定し、縦と横を入れ替える
        let parts = [Part::Fixed(2), Part::Across, Part::Down];
        let t = Table::new(&shape, &cells, &parts, &none).unwrap();
        assert_eq!((t.rows, t.cols), (2, 3));
        assert_eq!(t.at(0, 2, &[]).text(), "231");
        // 範囲の外は、1 や 2 に替えずに断る
        for k in [0, 3, -1] {
            let e = Table::new(&shape, &cells, &[Part::Down, Part::Across, Part::Fixed(k)], &none).err().unwrap();
            assert!(e.contains("3 番目の軸") && e.contains("範囲の外") && e.contains("1〜2"), "{e}");
        }
    }

    #[test]
    fn contractions_add_their_terms() {
        let (shape, cells) = sample();
        let parts = [Part::Down, Part::Across, Part::Sum];
        let plain = vec![None, None, None];
        let e = Table::new(&shape, &cells, &parts, &plain).unwrap().entry(1, 0);
        assert_eq!(e.terms.iter().map(|t| t.2.text()).collect::<Vec<_>>(), ["211", "212"]);
        assert_eq!(e.sum.text(), "423");
        // 重み (3, −1): 3·211 − 212 = 421
        let heavy = vec![None, None, Some(numbers([3, -1]))];
        let e = Table::new(&shape, &cells, &parts, &heavy).unwrap().entry(1, 0);
        assert_eq!(e.terms.iter().map(|t| t.2.text()).collect::<Vec<_>>(), ["633", "−212"]);
        assert_eq!(e.sum.text(), "421");
        // 重みの数が違えば断る
        assert!(Table::new(&shape, &cells, &parts, &[None, None, Some(numbers([1, 2, 3]))]).err().unwrap().contains("2 個"));
        // 2 つの軸で足す: Σ_{j,k} T_{1jk} = Σ (100 + 10j + k) = 600 + 120 + 9
        let parts = [Part::Down, Part::Sum, Part::Sum];
        let e = Table::new(&shape, &cells, &parts, &plain).unwrap().entry(0, 0);
        assert_eq!(e.terms.len(), 6);
        assert_eq!(e.terms[1].0, [1, 2]);
        assert_eq!(e.sum.text(), "729");
    }

    #[test]
    fn five_axes_and_one() {
        // T_{abcde} = 2 進の番号
        let shape = [2; 5];
        let cells = numbers(0..32);
        let none = vec![None; 5];
        let parts = [Part::Fixed(2), Part::Across, Part::Sum, Part::Down, Part::Fixed(1)];
        let t = Table::new(&shape, &cells, &parts, &none).unwrap();
        // a=2, b=2, d=1, e=1: 16 + 8 + (0 か 4) = 24, 28
        assert_eq!(t.entry(0, 1).terms.iter().map(|t| t.1.text()).collect::<Vec<_>>(), ["24", "28"]);
        assert_eq!(t.entry(0, 1).sum.text(), "52");
        let line = numbers([5, 6, 7]);
        let t = Table::new(&[3], &line, &[Part::Sum], &[None]).unwrap();
        assert_eq!((t.rows, t.cols, t.entry(0, 0).sum.text()), (1, 1, "18".into()));
        assert!(Table::new(&[2, 2], &line, &[Part::Down, Part::Across], &[None, None]).is_err());
    }

    #[test]
    fn fractions_and_the_phase() {
        // 未定は、足しても掛けても（0 を掛けても）未定
        let open = Value::undecided();
        assert_eq!((open.plus(&Value::zero()).text(), open.times(&Value::zero()).text()), ("未定".into(), "未定".into()));
        let third = Value::rational(Rat::ONE / Rat::from(3));
        assert_eq!(third.plus(&third).plus(&third).text(), "1");
        // 再生中の値のような長い分数は、丸めて書く（値は分数のまま）
        let long = Value::rational(Rat::from(1i64 << 40) / Rat::from((1i64 << 40) + 1) * Rat::from(2));
        assert_eq!((long.text(), long.plain()), ("2".into(), false));
        assert!(third.plain());
        assert_eq!(phase(Complex64::new(0.0, 0.0)), None);
        assert_eq!(phase(Complex64::new(0.0, -2.0)), Some(0.75));
        assert_eq!(phase(Complex64::new(-1.0, 0.0)), Some(0.5));
        assert_eq!(Value { z: Complex64::new(1.0, -2.0), exact: None }.text(), "1−2i");
    }
}
