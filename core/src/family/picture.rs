//! 行列族の絵: 成分の値を色で塗ったマス目。行は上から、列は左から。
//!
//! - 大きさの文字がスライダーなら、その大きさ。無ければ ▶ で 1 次から大きくなる
//! - マスを押すと、その成分の式と値（⚙ の値 `famcol`・`famrow`）
//! - 行が 1 次従属なら（$\det=0$）、足して 0 になる行を囲み、係数を右に書く

use super::*;
use crate::scene::{CellIndex, CellStyle, Cells, Frames, Label, Layer, Part, Role, Scene, Target, Track, BREAK, P3};
use crate::raster::{Raster, RasterKind};

/// ▶ で動かす大きさの終わり
const GROWN: i64 = 12;
/// 行どうしの関係を調べる大きさの終わり
const RELATED: i64 = 40;
/// 数を書く大きさの終わり
const LEGIBLE: usize = 14;

/// 絵にする行列族
#[derive(Debug, Clone)]
pub(crate) struct Drawn {
    pub entry: T,
    /// 大きさ（行, 列。正方なら 1 つ。決まっていなければ None）
    pub sizes: Vec<Option<i64>>,
    pub letters: Vec<String>,
    /// 成分の式が成り立つ大きさ（端の行の別扱いが重ならない所から）
    pub from: i64,
}

/// 成分の値（文字は、スライダーがあればその値）
fn value(t: &T, at: &Env, params: &Params) -> Option<f64> {
    if let Some(r) = t.exact(at) {
        return Some(r.value());
    }
    let s = super::read::text(t, at)?;
    let e = crate::parser::parse_with(&s, &crate::expand::names()).ok()?;
    let e = crate::expand::isolated(|| crate::expand::expand(&e, params)).ok()?;
    let p = crate::eval::Program::compile_with(&e, &[], params).ok()?;
    let mut out = [num_complex::Complex64::new(0.0, 0.0)];
    p.eval_batch(&[], &mut out);
    (out[0].im.abs() < 1e-12 && out[0].re.is_finite()).then_some(out[0].re)
}

fn short(v: f64) -> String {
    let t = crate::equation::format_number(v);
    if t.chars().count() > 5 { format!("{v:.2}").replace('-', "−") } else { t }
}

/// 足して 0 になる行の係数（整数。初めの行から順に、従属になった所まで）
fn relation(rows: &[Vec<Rat>]) -> Option<Vec<i128>> {
    // 行を足していき、前の行たちで消えた所で止める
    let mut kept: Vec<(usize, Vec<Rat>, Vec<Rat>)> = Vec::new();
    for (k, row) in rows.iter().enumerate() {
        let mut r = row.clone();
        let mut c = vec![Rat::ZERO; rows.len()];
        c[k] = Rat::ONE;
        for (p, own, how) in &kept {
            let f = r[*p].mul(own[*p].inv()?)?.neg();
            for (x, y) in r.iter_mut().zip(own) {
                *x = x.add(f.mul(*y)?)?;
            }
            for (x, y) in c.iter_mut().zip(how) {
                *x = x.add(f.mul(*y)?)?;
            }
        }
        match r.iter().position(|x| !x.is_zero()) {
            Some(p) => kept.push((p, r, c)),
            None => {
                let gcd = |mut a: i128, mut b: i128| {
                    while b != 0 {
                        (a, b) = (b, a % b);
                    }
                    a.abs()
                };
                let low = c.iter().try_fold(1i128, |l, x| (l / gcd(l, x.d)).checked_mul(x.d))?;
                let v: Vec<i128> = c.iter().map(|x| x.n * (low / x.d)).collect();
                let g = v.iter().fold(0, |g, x| gcd(g, *x)).max(1) * v.iter().find(|x| **x != 0)?.signum();
                return Some(v.into_iter().map(|x| x / g).collect());
            }
        }
    }
    None
}

pub(super) fn draw(row: &crate::views::Row, d: &Drawn, s: &mut Scene) {
    let square = d.sizes.len() == 1;
    // 決まっていない文字に値が無いと、色が付けられない
    let mut free = Vec::new();
    d.entry.letters(&mut free);
    free.retain(|v| ![I, J, S, super::read::ROWS, super::read::COLS].contains(&v.as_str()) && !d.letters.contains(v) && v != "pi" && v != "e");
    let own: Vec<String> = free.iter().filter(|v| crate::expand::is_slider(v)).cloned().collect();
    crate::expand::note_params(&own);
    crate::expand::note_params(&d.letters.iter().flat_map(|l| Scan::new(l).map(|s| s.names()).unwrap_or_default()).collect::<Vec<_>>());
    let missing: Vec<String> = free.iter().filter(|v| !own.contains(v)).map(|v| screen_name(v)).collect();
    if !missing.is_empty() {
        s.note(format!("{} のスライダーを足すと、成分を色で描きます", missing.join("・")));
        return;
    }
    if d.sizes.iter().flatten().any(|n| *n < 1) {
        s.note(format!("{} は 1 以上にしてください", d.letters.join("・")));
        return;
    }
    let fixed = d.sizes.iter().all(Option::is_some);
    let grown = if fixed { d.sizes[0].unwrap_or(1) } else { GROWN };
    let (rows, cols) = if square { (grown, grown) } else { (d.sizes[0].unwrap_or(4), d.sizes[1].unwrap_or(5)) };
    if !row.draw || rows > 400 || cols > 400 {
        return;
    }
    let env = |n: i64| {
        let mut at = if square { Env::new(&[(S, n)]) } else { Env::new(&[]) };
        if !square {
            at = at.with(super::read::ROWS, rows).with(super::read::COLS, cols);
        }
        at
    };
    let side = 10.0 / rows.max(cols) as f64;
    // 下の行から。大きさ n の外は塗らない
    let table = |n: i64| -> Vec<f32> {
        let at = env(n);
        (1..=rows)
            .rev()
            .flat_map(|i| (1..=cols).map(move |j| (i, j)))
            .map(|(i, j)| if square && i.max(j) > n { f32::NAN } else { value(&d.entry, &at.clone().with(I, i).with(J, j), row.params).map_or(f32::NAN, |v| v as f32) })
            .collect()
    };
    let data = table(rows);
    if data.iter().all(|v| v.is_nan()) {
        s.note("成分に、実数の値がありません");
        return;
    }
    let top = 10.0;
    let rect = [0.0, cols as f64 * side, top - rows as f64 * side, top];
    let (lo, hi) = data.iter().filter(|v| v.is_finite()).fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
    let write = rows.max(cols) as usize <= LEGIBLE;
    let texts = if write { data.iter().map(|v| if v.is_nan() { String::new() } else { short(*v as f64) }).collect() } else { Vec::new() };
    let raster = Raster { data, ..Raster::new(RasterKind::Value, rect, cols as usize, rows as usize, 1) };
    s.cells = Some(Cells { raster, numbers: write, texts, index: Some(CellIndex { first: [rows, 1], right: [0, 1], up: [-1, 0] }) });
    s.cell_style = CellStyle { range: Some((lo as f64, if hi > lo { hi as f64 } else { lo as f64 + 1.0 })), pick: Some(["famcol".into(), "famrow".into()]), ..Default::default() };
    let corner = |i: i64, j: i64| row.place(&[(j - 1) as f64 * side, top - (i - 1) as f64 * side]);
    let frame = |i: i64, j: i64, h: i64, w: i64| -> Vec<P3> { vec![corner(i, j), corner(i, j + w), corner(i + h, j + w), corner(i + h, j), corner(i, j)] };
    // 押したマス
    let at = |key: &str| row.settings.text(key).and_then(|v| v.trim().parse::<f64>().ok());
    if let (Some(x), Some(y)) = (at("famcol"), at("famrow")) {
        let (i, j) = (((top - y) / side).floor() as i64 + 1, (x / side).floor() as i64 + 1);
        if (1..=rows).contains(&i) && (1..=cols).contains(&j) {
            s.line(Layer::new(Role::Result, &frame(i, j, 1, 1)));
            let own = env(rows).with(I, i).with(J, j);
            let text = super::read::text(&d.entry, &own).unwrap_or_default();
            let v = value(&d.entry, &own, row.params).map(crate::equation::format_number).unwrap_or_else(|| "値なし".into());
            // 決まった値しか無い成分は、式と値が同じになる
            s.note(if text == v || text.parse::<f64>().is_ok() || text.starts_with('(') && !text.contains(|c: char| c.is_alphabetic()) { format!("押した成分: {i} 行 {j} 列は {v}") } else { format!("押した成分: {i} 行 {j} 列は {v}（文字のままなら {text}）") });
        } else {
            s.note("押した所は、今の大きさの外です");
        }
    } else {
        s.note("マスを押すと、その成分の番号と値を書きます");
    }
    if !square {
        return;
    }
    // 行の関係: 初めの何行かだけで足して 0 になるとき。大きさのスライダーで下の行が動かないように、いつも 1 行の説明を出す
    if fixed && free.is_empty() {
        let whole = (rows <= RELATED).then(|| core::entries(&d.entry, rows, cols, rows)).flatten();
        let found = whole.as_ref().and_then(|m| relation(m));
        s.note(match (&whole, &found) {
            (None, _) => format!("行どうしの関係は、{RELATED} 次まで調べます"),
            (_, None) => "1 次従属な行はありません（行列式 ≠ 0）".into(),
            _ => "囲んだ行 × 右の数の和は 0（行列式 = 0）".into(),
        });
        if let Some(c) = found.filter(|c| c.iter().all(|x| x.abs() < 1000)) {
            let mut lines: Vec<P3> = Vec::new();
            for (k, x) in c.iter().enumerate().filter(|x| *x.1 != 0) {
                lines.extend(frame(k as i64 + 1, 1, 1, cols));
                lines.push(BREAK);
                let at = row.place(&[cols as f64 * side + 0.5, top - (k as f64 + 0.5) * side]);
                if rows as usize > 2 * LEGIBLE {
                    continue;
                }
                s.labels.push(Label { at, text: format!("×{x}").replace('-', "−"), role: Role::Result });
            }
            s.line(Layer::new(Role::Result, &lines));
        }
        return;
    }
    if fixed {
        return;
    }
    // ▶: 1 次から大きくなる
    let sizes: Vec<i64> = (d.from.min(GROWN)..=GROWN).collect();
    let mut tracks = vec![Track { target: Target::Cells, part: Part::Values, data: sizes.iter().flat_map(|n| table(*n)).map(f64::from).collect() }];
    let edge = s.line(Layer::new(Role::Aux, &frame(1, 1, GROWN, GROWN)));
    tracks.push(Track { target: Target::Lines(edge), part: Part::All, data: sizes.iter().flat_map(|n| frame(1, 1, *n, *n)).flatten().collect() });
    let n = &d.letters[0];
    let dets: Vec<String> = sizes
        .iter()
        .map(|k| {
            let v = core::entries(&d.entry, *k, *k, *k).and_then(det::rational);
            let v = v.map(|r| if r.d == 1 { r.n.to_string() } else { format!("{}/{}", r.n, r.d) }.replace('-', "−"));
            v.map_or_else(|| format!("{n} = {k}"), |v| format!("{n} = {k}: 行列式 {v}"))
        })
        .collect();
    // 大きさで成分が変わる行列は、数を書いたままだと違う大きさの値が残る
    if d.entry.uses(S) {
        if let Some(c) = &mut s.cells {
            c.numbers = false;
            c.texts.clear();
        }
    }
    s.frames = Some(Frames { name: "大きさ".into(), times: sizes.iter().map(|k| *k as f64).collect(), at: sizes.len() - 1, tracks, texts: dets });
}
