//! 時間と周波数の図・尺度の図・自己相関（文書 30 の DF8）。
//!
//! 自分の行は持たない。関数 $y = f(x)$・媒介変数の曲線・数の並び・数列・番号の付いた乱数の行の ⚙ で入れると、その行の絵に重ねる:
//! `views/mod.rs` の `row` が、行の形が決まった後に [`wanted`] を見て [`attach`] を呼ぶ（呼ばれるのは ⚙ で入れた行だけなので、ほかの行は前のまま）。
//!
//! - 信号は [`read`] が読む: 関数は好きな時刻の値、並び・数列・乱数は番号ごとの値。相互相関の相手の行も同じ道で読む
//! - 時間と周波数の図（`tfMap=stft`）: 横は時刻、縦は周波数。縦の 1 が周波数 `tfUnit`
//! - 尺度の図（`tfMap=cwt`）: 縦は $\log_2(\text{尺度})$。だいたいの周波数は札で並べる
//! - どちらも、窓が信号の端からはみ出す所は 2 つ目のチャンネルを 0 にして、画面が薄く塗る（[`crate::scene::CellStyle`]）
//! - 自己相関（`tfAcf`）・相互相関（`tfWith`）は式の下の小さなグラフ。`tfDraw` で図にも重ねる
//! - ⚙ の鍵: `tfMap`・`tfWindow`（`hann`・`rect`・`gauss`）・`tfWidth`（窓の幅）・`tfScale`（`db`・`linear`）・`tfZero`（0 dB: `max`・`one`）・
//!   `tfFloor`（dB の下の端）・`tfUnit`・`tfWave`（`morlet`・`mexican`）・`tfCycles`（モルレーの ω₀）・`tfT`・`tfF`・`tfS`（選んだ点。図の座標）・
//!   `tfPart`（曲線の `y`・`x`・`xy`）・`tfFrom`・`tfTo`（関数を調べる区間）・`tfN`（項の数）・`tfAcf`・`tfWith`・`tfLag`・`tfDivide`（`n`・`overlap`）・`tfDraw`
//! - 計算の芯は `core/fieldnum/src/timefreq.rs`。テストは `core/tests/view_time_frequency.rs`

use std::rc::Rc;

use fieldnum::timefreq::{correlation, correlation_beyond, white_band, Cwt, Signal, Stft, Wavelet, Window};
use num_complex::Complex64 as C;

use super::signal::{num, num_short};
use super::{Row, Shaped, CONTEXT, DEPTH, PASSED};
use crate::equation::Plot;
use crate::eval::{as_real, Program};
use crate::expand::{current_defs, Expander, Val};
use crate::parser::Expr;
use crate::raster::{Raster, RasterKind};
use crate::scene::{Act, Action, CellStyle, Cells, Follow, InputPoint, Label, Layer, MiniSeries, Role, Scene, Series, Write, BREAK, P3};
use crate::timing;

/// 色の図の横と縦のマスの数（動かしている間は粗く）
const COLUMNS: usize = 240;
const ROWS: usize = 240;
/// 1 枚の図のために取る標本の数の目安の上限（これより細かく要る所は描かずに、そう書く）
const MOST: f64 = 524_288.0;
/// 標本の間隔を細かくしながら比べるのをやめる標本の数
const SETTLE: usize = 1 << 18;
/// 数列・乱数で、表示範囲が狭くても使う項の数
const TERMS: i64 = 256;
/// 小さなグラフの点の数
const GRAPH: usize = 600;

/// ⚙ で、どれかを入れた行か（絵の要らない頼み・写す元を作る間は出さない）
pub(super) fn wanted(row: &Row) -> bool {
    let s = row.settings;
    row.draw && DEPTH.with(|d| d.get()) == 0 && (map_of(row).is_some() || s.on("tfAcf", false) || partner(row).is_some())
}

/// 出す色の図
#[derive(Debug, Clone, Copy, PartialEq)]
enum Map {
    Stft,
    Cwt,
}

fn map_of(row: &Row) -> Option<Map> {
    match row.settings.text("tfMap") {
        Some("stft") => Some(Map::Stft),
        Some("cwt") => Some(Map::Cwt),
        _ => None,
    }
}

/// 相互相関の相手の名前
fn partner(row: &Row) -> Option<String> {
    row.settings.text("tfWith").map(str::trim).filter(|t| !t.is_empty()).map(String::from)
}

/// 行の形 `shaped` に、図を重ねる。読めない・描けないわけは注に書く（行そのものは、前のとおり描く）
pub(super) fn attach(row: &Row, shaped: Shaped) -> Shaped {
    let text = match &shaped {
        Shaped::Rewrite(t) | Shaped::Recast(t, _) => t.clone(),
        Shaped::Each(_) => return shaped,
        _ => row.source.to_string(),
    };
    let mut mine = Scene::default();
    let own = Reader { row, text: &text, name: None };
    let map = map_of(row);
    if let Some(map) = map {
        if let Err(e) = own.picture(map, &mut mine) {
            mine.note(format!("{}: {e}", if map == Map::Stft { "時間と周波数" } else { "尺度の図" }));
        }
    }
    if row.settings.on("tfAcf", false) {
        if let Err(e) = own.correlate(None, &mut mine) {
            mine.note(format!("自己相関: {e}"));
        }
    }
    if let Some(name) = partner(row) {
        if let Err(e) = own.correlate(Some(&name), &mut mine) {
            mine.note(format!("相互相関: {e}"));
        }
    }
    // 分布の行（X_k ∼ …）の棒は横が値なので、横が番号の図とは重ねない
    let instead = map.is_some() && mine.cells.is_some() && text.contains('∼');
    match shaped {
        Shaped::No => Shaped::Over(mine),
        Shaped::Scene(s) => {
            // 三角形の層は、中身だけ空にして残す（⚙ の「面の濃さ」の欄が消えて、下の項目が動かないように）
            let fills = s.fills.iter().map(|_| Layer::default()).collect();
            let s = if instead { Scene { fills, kind: s.kind, feature: s.feature, notes: s.notes, actions: s.actions, keep: s.keep, ..Default::default() } } else { s };
            Shaped::Scene(merged(s, mine))
        }
        Shaped::Over(s) => Shaped::Over(merged(s, mine)),
        Shaped::Rewrite(t) => Shaped::Recast(t, mine),
        Shaped::Recast(t, s) => Shaped::Recast(t, merged(s, mine)),
        Shaped::Each(t) => Shaped::Each(t),
    }
}

pub(super) fn merged(mut base: Scene, mine: Scene) -> Scene {
    base.lines.extend(mine.lines);
    base.points.extend(mine.points);
    base.labels.extend(mine.labels);
    base.handles.extend(mine.handles);
    base.graphs.extend(mine.graphs);
    base.actions.extend(mine.actions);
    base.images.extend(mine.images);
    base.keep.extend(mine.keep);
    base.notes.extend(mine.notes);
    if mine.cells.is_some() {
        if base.cells.is_some() {
            base.note("この行の塗りの代わりに、⚙ で選んだ色の図を出しています");
            if let Some(f) = &mut base.frames {
                f.tracks.retain(|t| t.target != crate::scene::Target::Cells);
            }
        }
        base.cells = mine.cells;
        base.cell_style = mine.cell_style;
    }
    base
}

// ---------------------------------------------------------------------------
// 信号を読む
// ---------------------------------------------------------------------------

/// 信号
enum Input {
    /// 好きな時刻で計算できる関数。成分ごとの式（1 つは実数、2 つは複素数 $x + iy$）と、変数の数・変数の番号
    Function { parts: Vec<Program>, vars: usize, slot: usize, key: String },
    /// 番号ごとの値（番号の小さい順。抜けは無い）
    Terms { first: i64, values: Vec<[f64; 2]> },
}

impl Input {
    fn eval(&self, ts: &[f64]) -> Vec<[f64; 2]> {
        let Input::Function { parts, vars, slot, .. } = self else { return Vec::new() };
        let zeros = vec![0.0; ts.len()];
        let inputs: Vec<&[f64]> = (0..*vars).map(|k| if k == *slot { ts } else { &zeros[..] }).collect();
        let mut out = vec![[0.0; 2]; ts.len()];
        let mut column = vec![0.0; ts.len()];
        for (j, p) in parts.iter().enumerate() {
            p.eval_batch_real(&inputs, &mut column);
            out.iter_mut().zip(&column).for_each(|(o, v)| o[j] = *v);
        }
        out
    }
}

/// 行の文を信号として読む道具
struct Reader<'a> {
    row: &'a Row<'a>,
    text: &'a str,
    /// ほかの行の名前（自分の行なら `None`）
    name: Option<&'a str>,
}

/// 並びの項の値
fn numbers(row: &Row, items: &[Expr]) -> Result<Vec<[f64; 2]>, String> {
    items
        .iter()
        .map(|e| {
            let p = row.compile(e, &[])?;
            let mut out = [C::new(0.0, 0.0)];
            p.eval_batch(&[], &mut out);
            Ok([as_real(out[0]), 0.0])
        })
        .collect()
}

/// 今読んでいる行の ⚙ の値を、名前 `name` の行の値としても引けるようにして `f` を行う（乱数の種は、名前から引くため）
fn as_named<T>(name: &str, f: impl FnOnce() -> T) -> T {
    let before = CONTEXT.with(|c| {
        c.borrow_mut().as_mut().map(|c| {
            let before = c.settings.clone();
            let own = c.settings.own.clone();
            c.settings.others.extend(own.into_iter().map(|(k, v)| (name.to_string(), k, v)));
            before
        })
    });
    let out = f();
    CONTEXT.with(|c| {
        if let (Some(c), Some(b)) = (c.borrow_mut().as_mut(), before) {
            c.settings = b;
        }
    });
    out
}

impl Reader<'_> {
    /// 信号を読む。番号のあるものは、番号 `lo` 〜 `hi` の項（`most` があれば、初めから数えて `most` 個）
    fn read(&self, lo: i64, hi: i64, most: Option<i64>) -> Result<Input, String> {
        let row = self.row;
        let defs = current_defs();
        // 番号の付いた乱数の宣言 X_k ∼ N(0, 1)
        if self.text.contains('∼') {
            let claim = defs.views.iter().find(|c| c.line == self.text).cloned();
            let Some(name) = claim.filter(|_| self.text.split('∼').next().is_some_and(|l| l.contains("_("))).map(|c| c.name().to_string()) else {
                return Err("番号の付いた乱数（X_k ∼ N(0, 1) のような行）にすると、番号の順に並べた値を調べられます".into());
            };
            crate::expand::note_used(&name);
            let (from, to) = most.map_or((lo.max(1), hi.max(1)), |n| (1, n));
            let index = "#n".to_string();
            let e = Expr::Index { name: name.clone(), index: Box::new(Expr::Var(index.clone())) };
            let program = || -> Result<Program, String> {
                match row.expanded(&e)?.as_slice() {
                    [e] => row.compile(e, &[&index]),
                    _ => Err("番号 1 つの、数の乱数だけ調べられます".into()),
                }
            };
            let program = if self.name.is_none() { as_named(&name, program) } else { program() }?;
            let ks: Vec<f64> = (from..=to).map(|k| k as f64).collect();
            let mut out = vec![0.0; ks.len()];
            program.eval_batch_real(&[&ks], &mut out);
            return Ok(Input::Terms { first: from, values: out.into_iter().map(|v| [v, 0.0]).collect() });
        }
        // 数の並び L = [1, 2, 4]・[1, 2, 4]
        let list = match self.text.split_once('=') {
            Some((left, right)) if right.trim_start().starts_with('[') => {
                let name = super::unwritten(left);
                crate::expand::is_number_list(&defs, &name, row.params).then_some(Expr::Var(name))
            }
            None if self.text.starts_with('[') => crate::parser::parse_with(self.text, &crate::expand::names()).ok(),
            _ => None,
        };
        if let Some(e) = list {
            let Val::S(Expr::List(items, ..)) = Expander::new(&defs, row.params).val(&e)? else { return Err("数の並びではありません".into()) };
            let mut values = numbers(row, &items)?;
            if let Some(n) = most {
                values.truncate(n as usize);
            }
            return Ok(Input::Terms { first: 1, values });
        }
        // ほかの行: 今までの道で読んだ形から
        let (from, to) = most.map_or((lo as f64, hi as f64), |n| (0.0, n as f64 + 16.0));
        let view = crate::expand::view_x();
        let passed = PASSED.with(|p| p.replace(true));
        crate::expand::set_view_x(from, to);
        let read = crate::expand::isolated(|| crate::with_plot(self.text, row, |plot, _| self.shape(plot, most)));
        crate::expand::set_view_x(view.0, view.1);
        PASSED.with(|p| p.set(passed));
        read
    }

    /// 今までの道で読んだ形 → 信号
    fn shape(&self, plot: &Plot, most: Option<i64>) -> Result<Input, String> {
        let row = self.row;
        let defs = current_defs();
        const WHICH: &str = "1 変数の関数・媒介変数の曲線・数の並び・数列・番号の付いた乱数の行で使えます";
        let key = |parts: &[Program]| {
            let views: Vec<_> = parts.iter().map(Program::view).collect();
            timing::digest(&[&self.text, &views, &row.params, &defs])
        };
        match plot {
            Plot::Explicit { axis: 1, prog, rotated: false, .. } if !prog.uses_var_index(1) => {
                let key = key(std::slice::from_ref(prog));
                Ok(Input::Function { parts: vec![prog.clone()], vars: 2, slot: 0, key })
            }
            Plot::Curve { sets, vars } if sets.len() == 1 && vars.len() == 1 && sets[0].len() >= 2 => {
                let c = &sets[0];
                let parts = match row.settings.text("tfPart").filter(|_| self.name.is_none()) {
                    Some("x") => vec![c[0].clone()],
                    Some("xy") => c[..2].to_vec(),
                    _ => vec![c[1].clone()],
                };
                let key = key(&parts);
                Ok(Input::Function { parts, vars: 1, slot: 0, key })
            }
            Plot::Points { sequence: Some(s), .. } => {
                let table = s.table(row.params);
                let mut terms: Vec<(i64, [f64; 2])> = table.chunks_exact(4).map(|t| (t[0] as i64, [t[1], t[2]])).collect();
                terms.dedup_by_key(|t| t.0);
                if let Some(n) = most {
                    terms.truncate(n as usize);
                }
                let first = terms.first().ok_or("この範囲に項がありません")?.0;
                let last = terms.last().map_or(first, |t| t.0);
                let mut values = vec![[f64::NAN; 2]; (last - first + 1) as usize];
                for (k, [a, b]) in terms {
                    // 計算の誤差だけの虚部は 0 に
                    values[(k - first) as usize] = [a, if b.abs() <= 1e-12 * a.abs().max(1.0) { 0.0 } else { b }];
                }
                Ok(Input::Terms { first, values })
            }
            _ => Err(WHICH.into()),
        }
    }

    /// 番号のある信号を読む範囲（`pad` は、表示範囲の外へ広げる長さ）
    fn reach(&self, pad: f64) -> (i64, i64, Option<i64>) {
        let (a, b) = (self.row.view[0], self.row.view[1]);
        let pad = pad.min(3.0 * (b - a)).max(0.0);
        let lo = ((a - pad).floor().clamp(-1e15, 1e15) as i64).max(0);
        let hi = ((b + pad).ceil().clamp(-1e15, 1e15) as i64).max(lo + TERMS - 1);
        let n = self.row.settings.number("tfN", 0.0).floor();
        (lo, hi, (n >= 1.0).then_some(n.min(1e15) as i64))
    }

    /// 関数を調べる区間（⚙ で決めていなければ `None`: 見えている範囲で、外も使う）
    fn interval(&self) -> Option<(f64, f64)> {
        let s = self.row.settings;
        let (a, b) = (s.number("tfFrom", 0.0), s.number("tfTo", 0.0));
        (a < b).then_some((a, b))
    }

    /// 途中まで取った標本を覚えながら、標本を取る。1 回の頼みで終わらなければ `None`（知らせてある）。
    /// `same` があれば、間隔を 11/8 倍に細かくしても変わらなくなるまで、半分にしていく
    #[allow(clippy::type_complexity)]
    fn sample(&self, input: &Input, lo: f64, hi: f64, dt: f64, same: Option<(String, &dyn Fn(&Signal, &Signal) -> bool)>) -> Result<Option<Rc<Taken>>, String> {
        let Input::Function { key, .. } = input else { return Err("内部エラー: 関数でない信号".into()) };
        let key = timing::digest(&[&"tf-samples", key, &lo, &hi, &dt, &same.as_ref().map(|s| &s.0)]);
        let mut go = match timing::resume::<Rc<Taken>>(&key) {
            timing::Resumed::Done(t) => {
                timing::save(&key, t.clone(), true);
                return Ok(Some(t));
            }
            timing::Resumed::Paused(t) => {
                timing::save(&key, t.clone(), false);
                timing::note_unfinished("標本の途中まで");
                return Ok(None);
            }
            timing::Resumed::Continue(t) => t.unwrap_or_else(|| Rc::new(Taken::new(lo, hi, dt))),
        };
        let job = timing::job();
        let t = Rc::make_mut(&mut go);
        loop {
            let fine = t.now.values.len() == t.count;
            let (part, n) = if fine { (&mut t.next, t.finer) } else { (&mut t.now, t.count) };
            if part.values.len() < n && (!fine || same.is_some()) {
                let have = part.values.len();
                let len = t.batch.min(n - have);
                let began = timing::now_ms();
                part.values.try_reserve(len).map_err(|_| "標本が多くて、覚えておく場所が足りません（範囲を狭くしてください）")?;
                let ts: Vec<f64> = (have..have + len).map(|k| part.t0 + k as f64 * part.dt).collect();
                part.values.extend(input.eval(&ts));
                if timing::now_ms() - began < 5.0 {
                    t.batch *= 2;
                }
            } else {
                let good = match &same {
                    None => true,
                    Some((_, same)) => same(&t.now, &t.next),
                };
                t.settled = good;
                if good || 2 * t.count > SETTLE {
                    break;
                }
                let batch = t.batch;
                *t = Taken { batch, ..Taken::new(lo, hi, t.now.dt / 2.0) };
            }
            if job.out_of_time() {
                timing::note_unfinished("標本の途中まで");
                timing::save(&key, go, false);
                return Ok(None);
            }
        }
        t.next.values = Vec::new();
        t.tidy(matches!(input, Input::Function { parts, .. } if parts.len() == 1));
        timing::save(&key, go.clone(), true);
        Ok(Some(go))
    }

    // -----------------------------------------------------------------------
    // 色の図
    // -----------------------------------------------------------------------

    fn picture(&self, map: Map, scene: &mut Scene) -> Result<(), String> {
        let row = self.row;
        if !row.flat {
            return Err("2D 表示にすると出ます".into());
        }
        if crate::log_axes::now() != [false; 2] {
            return Err("対数の軸では出せません（ふつうの目盛りに戻すと出ます）".into());
        }
        let (a, b) = (row.view[0], row.view[1]);
        let wavelet = self.wavelet()?;
        // 窓の外へはみ出す長さ（図の端の列でも、窓の全部に値があるように）
        let asked = row.settings.number("tfWidth", 0.0);
        let whole = b - a;
        let guess = |least: f64| nice(whole / 10.0).max(least);
        let far = |s: f64| (5.0 * s).min(1.5 * whole);
        let top_scale = 2f64.powf(row.view[3].clamp(-40.0, 40.0));
        let pad = if map == Map::Cwt { far(top_scale) } else if asked > 0.0 { 0.5 * asked } else { guess(16.0) };
        let (lo, hi, most) = self.reach(pad);
        let input = self.read(lo, hi, most)?;
        let terms = matches!(input, Input::Terms { .. });
        let width = if asked > 0.0 { asked } else { guess(if terms { 16.0 } else { 0.0 }) };
        let real = match &input {
            Input::Function { parts, .. } => parts.len() == 1,
            Input::Terms { values, .. } => values.iter().all(|v| v[1] == 0.0 || v[1].is_nan()),
        };
        // 横の範囲
        let limits = match &input {
            Input::Terms { first, values } => Some((*first as f64 - 0.5, *first as f64 + values.len() as f64 - 0.5)),
            Input::Function { .. } => self.interval(),
        };
        let (x0, x1) = limits.map_or((a, b), |(p, q)| (a.max(p), b.min(q)));
        // 番号ごとの値は、1 つの列の真ん中が番号になるように
        let (x0, x1) = if terms && x0 < x1 { ((x0 + 0.5).floor() - 0.5, (x1 - 0.5).ceil() + 0.5) } else { (x0, x1) };
        if !(x0 < x1) {
            return Err(format!("この表示範囲には信号がありません（信号は横の {} 〜 {}）", limits.map_or(String::new(), |l| num_short(l.0)), limits.map_or(String::new(), |l| num_short(l.1))));
        }
        // 縦の範囲: 図の座標 y と、標本の間隔（関数は、見せる周波数の 4 倍の細かさから）
        let unit = if map == Map::Stft { self.unit(terms, scene) } else { 1.0 };
        let (mut y0, mut y1) = (row.view[2], row.view[3]);
        let long = |p: f64| limits.filter(|_| !terms).map_or(x1 - x0 + 2.0 * p, |(p, q)| q - p);
        let mut clipped = None;
        if map == Map::Stft {
            if real {
                y0 = y0.max(0.0);
            }
            let most = if terms { 0.5 } else { MOST / (4.0 * long(0.5 * width)) };
            if y1 * unit > most && !terms {
                clipped = Some(format!("周波数 {} より上は、標本が多すぎるので描いていません（横を狭くすると描けます）", num_short(most)));
            }
            (y0, y1) = (y0.max(-most / unit), y1.min(most / unit));
            if !(y0 < y1) {
                return Err(format!("この表示範囲には周波数がありません（周波数は縦の 0{}）", if terms { format!(" 〜 {}", num_short(0.5 / unit)) } else { " から上".into() }));
            }
        } else {
            let reach = wavelet.band()[1] / std::f64::consts::TAU;
            // 数列は、周波数 1/2 より速い波が無い
            let least = if terms { wavelet.peak() / std::f64::consts::PI } else { reach * 4.0 * long(far(2f64.powf(y1.min(40.0)))) / MOST };
            if y0 < least.log2() && !terms {
                clipped = Some(format!("尺度 {} より小さい所は、標本が多すぎるので描いていません（横を狭くすると描けます）", num_short(least)));
            }
            (y0, y1) = (y0.max(least.log2()), y1.min(40.0));
            if !(y0 < y1) {
                return Err(format!("この表示範囲には尺度がありません（縦は log₂(尺度) で、{} から上です）", num_short(least.log2())));
            }
        }
        let highest = match map {
            Map::Stft => y1.abs().max(y0.abs()) * unit,
            Map::Cwt => wavelet.band()[1] / std::f64::consts::TAU / 2f64.powf(y0),
        };
        let mut unsettled = false;
        let signal = match &input {
            Input::Terms { first, values } => Rc::new(Taken::given(*first, values, real)),
            Input::Function { .. } => {
                let margin = if map == Map::Stft { 0.5 * width } else { far(2f64.powf(y1)) };
                let (lo, hi) = limits.unwrap_or((x0 - margin, x1 + margin));
                let dt = (0.25 / highest).min(if map == Map::Stft { width / 32.0 } else { f64::INFINITY }).min((hi - lo) / 64.0);
                // 尺度の図では、いちばん細かい所だけを短い窓で比べる
                let narrow = if map == Map::Stft { width } else { (1024.0 * dt).min((hi - lo) / 6.0) };
                // 図の見えている範囲だけで比べる（細かくしても変わらなければ、高い波が低い周波数に化けていない）
                let (f0, f1) = if map == Map::Stft { (y0 * unit, y1 * unit) } else { (0.0, highest) };
                let same = move |s: &Signal, t: &Signal| agree(s, t, narrow, (x0, x1), (f0, f1));
                let how = (!row.coarse).then(|| (timing::digest(&[&narrow, &x0, &x1, &f0, &f1]), &same as &dyn Fn(&Signal, &Signal) -> bool));
                let Some(t) = self.sample(&input, lo, hi, dt, how)? else { return Ok(()) };
                unsettled = !t.settled && !row.coarse;
                t
            }
        };
        if signal.missing == signal.now.values.len() {
            return Err("この範囲に、信号の値がありません".into());
        }
        let columns = if terms { (x1 - x0).round().clamp(1.0, COLUMNS as f64) as usize } else { COLUMNS };
        let (columns, rows) = if row.coarse { (columns.min(COLUMNS / 3), ROWS / 2) } else { (columns, ROWS) };
        let mut raster = Raster::new(RasterKind::Value, [x0, x1, y0, y1], columns, rows, 2);
        let times: Vec<f64> = (0..columns).map(|i| raster.center(i, 0).0).collect();
        let ys: Vec<f64> = (0..rows).map(|j| raster.center(0, j).1).collect();
        let key = timing::digest(&[&"tf-map", &(map as u8), &signal.print(), &window_of(row), &width, &wavelet, &unit, &x0, &x1, &y0, &y1, &columns, &rows]);
        let finest = (y1 - y0) * unit / rows as f64;
        let total = if map == Map::Stft { columns } else { rows };
        let mut stft = Stft::new(&signal.now, window_of(row), width, finest);
        // 尺度の図の道具（信号を粗くした列を覚えている）は、続きの頼みでも使い回す
        let tool = timing::digest(&[&"tf-cwt", &signal.print(), &y1]);
        let cwt = (map == Map::Cwt).then(|| match timing::resume::<Rc<Cwt>>(&tool) {
            timing::Resumed::Done(c) | timing::Resumed::Paused(c) => c,
            timing::Resumed::Continue(c) => c.unwrap_or_else(|| Rc::new(Cwt::new(&signal.now, 2f64.powf(y1).min(signal.now.values.len() as f64 * signal.now.dt)))),
        });
        // 1 マスより短い出来事・細い線も消えないように、マスが受け持つ時刻と周波数の中のいちばん強い所を取る
        let wide = (x1 - x0) / columns as f64;
        let inside = |t: f64, least: f64| {
            let n = (wide / least).ceil().max(1.0) as usize;
            (0..n).map(move |i| t + ((i as f64 + 0.5) / n as f64 - 0.5) * wide)
        };
        let (data, ready) = lines(&key, total, |k| match map {
            Map::Stft => {
                let mut best = vec![0.0f32; rows];
                for t in inside(times[k], 0.5 * width) {
                    stft.look(&signal.now, t);
                    best.iter_mut().zip(&ys).for_each(|(b, y)| *b = b.max(stft.strongest(y * unit, finest) as f32));
                }
                best
            }
            Map::Cwt => {
                let s = 2f64.powf(ys[k]);
                let all: Vec<f64> = times.iter().flat_map(|t| inside(*t, s)).collect();
                let found = cwt.as_ref().map(|c| c.row(wavelet, s, &all)).unwrap_or_default();
                found.chunks((all.len() / columns).max(1)).map(|c| c.iter().fold(0.0f64, |m, v| m.max(*v)) as f32).collect()
            }
        });
        if let Some(c) = &cwt {
            timing::save(&tool, c.clone(), true);
        }
        if ready < total {
            timing::note_unfinished(&format!("色の図 {ready} / {total}"));
        }
        // 端の影響: 窓が、信号の始まりか終わりからはみ出す所
        let (start, stop) = signal.ends(terms);
        let edge = |t: f64, y: f64| {
            let room = if map == Map::Stft { 0.5 * width } else { Wavelet::EDGE * 2f64.powf(y) };
            t - room < start - 1e-9 * room || t + room > stop + 1e-9 * room
        };
        let peak = data.iter().fold(0.0f32, |m, v| m.max(*v)) as f64;
        let scale = Colors::read(row, peak);
        let mut faded = false;
        for (i, t) in times.iter().enumerate() {
            for (j, y) in ys.iter().enumerate() {
                let at = if map == Map::Stft { i * rows + j } else { j * columns + i };
                let Some(v) = data.get(at) else { continue };
                let out = edge(*t, *y);
                faded |= out;
                raster.data[2 * (j * columns + i)] = scale.of(f64::from(*v)) as f32;
                raster.data[2 * (j * columns + i) + 1] = f32::from(u8::from(!out));
            }
        }
        scene.cells = Some(Cells { raster, numbers: false, texts: Vec::new(), index: None });
        let vertical = if map == Map::Stft { "tfF" } else { "tfS" };
        scene.cell_style = CellStyle { range: Some(scale.range), pick: Some(["tfT".into(), vertical.into()]), unit: if scale.zero.is_some() { " dB" } else { "" }, over: false };
        if terms && matches!(input, Input::Terms { .. }) && !self.drawn() {
            let dots: Vec<P3> = signal.now.values.iter().enumerate().map(|(k, v)| row.place(&[signal.now.t0 + k as f64, v[0], 0.0])).filter(|p| p[0] >= a - 1.0 && p[0] <= b + 1.0).collect();
            scene.point(Layer::new(Role::Main, &dots).named("番号ごとの値"));
        }

        // 選んだ点と、窓 1 つ分の四角
        let middle = 0.5 * (x0 + x1);
        let t = row.settings.number("tfT", middle).clamp(x0, x1);
        // 番号ごとの値では、いちばん近い番号に
        let t = if terms { t.round().clamp((x0 + 0.5).ceil(), (x1 - 0.5).floor()) } else { t };
        let strongest = |values: &dyn Fn(usize) -> f64| (0..rows).max_by(|&p, &q| values(p).total_cmp(&values(q))).map_or(0.5 * (y0 + y1), |j| ys[j]);
        let column = ((t - x0) / (x1 - x0) * columns as f64).floor().clamp(0.0, columns as f64 - 1.0) as usize;
        let at = |j: usize| data.get(if map == Map::Stft { column * rows + j } else { j * columns + column }).map_or(-1.0, |v| f64::from(*v));
        let y = match row.settings.text(vertical) {
            Some(_) => row.settings.number(vertical, 0.0).clamp(y0, y1),
            None => strongest(&at),
        };
        let (wide, [low, high], size) = match map {
            Map::Stft => {
                let w = window_of(row);
                let (p, q) = (w.time_share() * width, w.frequency_share() / width);
                (p, [y - 0.5 * q / unit, y + 0.5 * q / unit], format!("横 {}（時間）× 縦 {}（周波数）", num_short(p), num_short(q)))
            }
            Map::Cwt => {
                let s = 2f64.powf(y);
                let (p, [w0, w1]) = wavelet.tile();
                let f = |w: f64| w / (std::f64::consts::TAU * s);
                // 尺度 s′ がいちばん強く応える周波数が、その端になる高さ
                let to = |w: f64| (wavelet.peak() / (std::f64::consts::TAU * f(w))).log2();
                (p * s, [to(w1), to(w0)], format!("横 {}（時間）× 縦 {}（周波数 {} 〜 {}）", num_short(p * s), num_short(f(w1) - f(w0)), num_short(f(w0)), num_short(f(w1))))
            }
        };
        let (l, r) = (t - 0.5 * wide, t + 0.5 * wide);
        let tile: Vec<P3> = [[l, low], [r, low], [r, high], [l, high], [l, low]].iter().map(|p| row.place(&[p[0], p[1], 0.0])).collect();
        scene.line(Layer::new(Role::Result, &tile).named("窓 1 つ分"));
        scene.handles.push(InputPoint { at: row.place(&[t, y, 0.0]), write: [Write::Setting("tfT".into()), Write::Setting(vertical.into()), Write::None], within: None });
        if faded {
            self.edges(map, width, (start, stop), [x0, x1, y0, y1], scene);
        }

        // 縦の目盛りの札。計算する範囲は画面より広いので（どれだけ広いかは分からない）、2 つの列のどちらかが見える所に置く
        let mut label = |y: f64, text: String| {
            for share in [0.22, 0.62] {
                let x = a + share * (b - a);
                if x >= x0 && x <= x1 {
                    scene.labels.push(Label { at: row.place(&[x, y, 0.0]), text: text.clone(), role: Role::Aux });
                }
            }
        };
        if map == Map::Cwt {
            for k in ticks(y0, y1, 12, 1.0) {
                let s = 2f64.powf(k);
                let name = if k < 0.0 && k >= -10.0 { format!("1/{}", num(1.0 / s)) } else { num_short(s) };
                label(k, format!("尺度 {name}（周波数 {}）", num_short(wavelet.frequency(s))));
            }
        } else if unit != 1.0 {
            for f in ticks(y0 * unit, y1 * unit, 8, 0.0) {
                label(f / unit, num_short(f));
            }
        }

        // 説明
        let word = if terms { "番号" } else { "時刻" };
        match map {
            Map::Stft => {
                scene.keep.push(("tfWidth".into(), width.to_string()));
                let w = window_of(row);
                let up = if unit == 1.0 { "周波数".to_string() } else { format!("周波数（縦の 1 が周波数 {}）", num(unit)) };
                scene.note(format!("横は{word}、縦は{up}。{}・幅 {} で切り取った所ごとのスペクトル", window_name(w), num(width)));
                scene.note(format!("四角は窓 1 つ分の細かさ: {size}。幅を広げると縦が細かく横が粗くなり、狭くすると逆（面積はいつも {}）", num_short(w.time_share() * w.frequency_share())));
            }
            Map::Cwt => {
                let name = match wavelet {
                    Wavelet::Morlet(w0) => format!("モルレー（中の波の速さ ω₀ = {}）", num(w0)),
                    Wavelet::Mexican => "メキシカンハット（実数の波なので、山と谷の間で大きさが 0 になる）".into(),
                };
                scene.note(format!("横は{word}、縦の y は log₂(尺度)。上ほど長い波。{name}。だいたいの周波数は {} ÷ 尺度", num_short(wavelet.frequency(1.0))));
                scene.note(format!("四角は波 1 つ分の細かさ: {size}。尺度の小さい所は時間が、大きい所は周波数が細かい"));
            }
        }
        scene.note(scale.text(peak));
        if faded {
            let why = if map == Map::Stft { "窓が信号の端からはみ出しています".to_string() } else { "端から尺度の √2 倍までです".into() };
            let outside = if limits.is_none() && signal.missing == 0 { "ここでは、計算した範囲の端のことです。範囲の外" } else { "信号の外" };
            scene.note(format!("薄い所は、{why}（{outside}は 0 として計算するので、値を当てにできません）"));
        }
        if signal.missing > 0 {
            scene.note(format!("値の無い標本 {} 個は 0 として計算しました", timing::count_text(signal.missing as f64)));
        }
        scene.notes.extend(clipped);
        if unsettled {
            scene.note("標本を細かくしても図が変わり続けます（もっと高い周波数が、低い周波数に化けて見えているかもしれません）");
        }
        if map == Map::Stft && !terms && ready == total && !row.coarse {
            self.outside(&input, &signal, peak, highest, (x0, x1), scene)?;
        }

        // 選んだ時刻の、窓を掛けた信号とスペクトル
        if ready == total {
            self.moment(cwt.as_deref(), &input, &signal, (t, y), (width, wavelet, unit), (y0, y1), scene);
        }
        Ok(())
    }

    /// 行の絵に、番号ごとの値がもう描いてあるか（数列は点が出る。並び・乱数の宣言は出ない）
    fn drawn(&self) -> bool {
        !(self.text.contains('∼') || self.text.contains('['))
    }

    fn wavelet(&self) -> Result<Wavelet, String> {
        if self.row.settings.text("tfWave") == Some("mexican") {
            return Ok(Wavelet::Mexican);
        }
        let w0 = self.row.settings.number("tfCycles", 6.0);
        if (4.0..=200.0).contains(&w0) {
            Ok(Wavelet::Morlet(w0))
        } else {
            Err("モルレーの波の速さ ω₀ は 4 〜 200 にしてください（小さいと波の形にならず、尺度と周波数が対応しません）".into())
        }
    }

    /// 縦の 1 が表す周波数。並び・数列は周波数が 0〜1/2 しか無いので、決めていなければ画面の高さに合わせて、そのまま覚える
    fn unit(&self, terms: bool, scene: &mut Scene) -> f64 {
        let own = self.row.settings.number("tfUnit", 0.0);
        if own > 0.0 {
            return own;
        }
        let top = self.row.view[3];
        if !terms || !(top > 0.0) {
            return 1.0;
        }
        let unit = roomy(0.5, top);
        scene.keep.push(("tfUnit".into(), unit.to_string()));
        unit
    }

    /// 端の影響のある所の境の線
    fn edges(&self, map: Map, width: f64, (start, stop): (f64, f64), [x0, x1, y0, y1]: [f64; 4], scene: &mut Scene) {
        let mut line: Vec<P3> = Vec::new();
        for side in [1.0, -1.0] {
            let from = if side > 0.0 { start } else { stop };
            let points = (0..=480).map(|k| y0 + (y1 - y0) * f64::from(k) / 480.0).map(|y| {
                let room = if map == Map::Stft { 0.5 * width } else { Wavelet::EDGE * 2f64.powf(y) };
                [from + side * room, y]
            });
            line.extend(points.map(|p| if p[0] >= x0 && p[0] <= x1 { self.row.place(&[p[0], p[1], 0.0]) } else { BREAK }));
            line.push(BREAK);
        }
        scene.line(Layer::new(Role::Aux, &line).named("端の影響のある所の境"));
    }

    /// 図の外に、もっと強い波があれば知らせて、縦の目盛りを合わせるボタンを付ける
    fn outside(&self, input: &Input, signal: &Taken, peak: f64, highest: f64, (x0, x1): (f64, f64), scene: &mut Scene) -> Result<(), String> {
        let n = signal.now.values.len() as f64;
        let mean = signal.now.values.iter().fold([0.0; 2], |s, v| [s[0] + v[0] / n, s[1] + v[1] / n]);
        let rms = (signal.now.values.iter().map(|v| (v[0] - mean[0]).powi(2) + (v[1] - mean[1]).powi(2)).sum::<f64>() / n).sqrt();
        if peak > 0.25 * rms || rms == 0.0 {
            return Ok(());
        }
        // 標本を細かくしながら、いちばん強い周波数が 2 回続けて同じになる所を探す
        let long = (x1 - x0).min(4096.0 / highest);
        let mid = 0.5 * (x0 + x1);
        let find = |m: usize| -> Result<Option<f64>, String> {
            let Some(s) = self.sample(input, mid - 0.5 * long, mid + 0.5 * long, long / m as f64, None)? else { return Ok(None) };
            let mut st = Stft::new(&s.now, Window::Hann, long, 1.0 / long);
            st.look(&s.now, mid);
            Ok((2..m / 2).map(|k| (k as f64 / long, st.amplitude(k as f64 / long))).max_by(|p, q| p.1.total_cmp(&q.1)).map(|p| p.0))
        };
        let mut m = 1 << 12;
        while m <= 1 << 16 {
            // 途中で時間が来たら、続きの頼みで
            let (Some(p), Some(q)) = (find(m)?, find(m * 11 / 8)?) else { return Ok(()) };
            if p > highest && (p - q).abs() <= 1.5 / long {
                let unit = roomy(p, self.row.view[3]);
                scene.note(format!("いちばん強い波は、図の外の周波数 {} あたりにあります", num_short(p)));
                scene.actions.push(Action { label: format!("縦の 1 を周波数 {} にする", num_short(unit)), what: Act::Set("tfUnit".into(), unit.to_string()) });
                return Ok(());
            }
            m *= 2;
        }
        Ok(())
    }

    /// 選んだ時刻の小さなグラフ 2 つ: 窓を掛けた信号（尺度の図では、当てている波）と、その時刻のスペクトル
    #[allow(clippy::too_many_arguments)]
    fn moment(&self, cwt: Option<&Cwt>, input: &Input, signal: &Taken, (t, y): (f64, f64), (width, wavelet, unit): (f64, Wavelet, f64), (y0, y1): (f64, f64), scene: &mut Scene) {
        let row = self.row;
        let map = if cwt.is_some() { Map::Cwt } else { Map::Stft };
        let s = &signal.now;
        let scale = 2f64.powf(y);
        let half = if map == Map::Stft { 0.6 * width } else { 4.0 * scale };
        let xs: Vec<f64> = match input {
            Input::Function { .. } => (0..=GRAPH).map(|k| t - half + 2.0 * half * k as f64 / GRAPH as f64).collect(),
            Input::Terms { .. } => {
                let (p, q) = (((t - half - s.t0) / s.dt).ceil().max(0.0) as usize, ((t + half - s.t0) / s.dt).floor().max(0.0) as usize);
                let every = (q.saturating_sub(p) / GRAPH).max(1);
                (p..=q.min(s.values.len().saturating_sub(1))).step_by(every).map(|k| s.t0 + k as f64 * s.dt).collect()
            }
        };
        let limits = signal.ends(matches!(input, Input::Terms { .. }));
        let raw: Vec<f64> = match input {
            Input::Function { .. } => input.eval(&xs).iter().zip(&xs).map(|(v, x)| if *x < limits.0 || *x > limits.1 { f64::NAN } else { v[0] }).collect(),
            Input::Terms { .. } => xs.iter().map(|x| s.values[((x - s.t0) / s.dt).round() as usize][0]).collect(),
        };
        let window = window_of(row);
        let big = raw.iter().filter(|v| v.is_finite()).fold(0.0f64, |m, v| m.max(v.abs()));
        let (name, over): (&str, Vec<f64>) = match map {
            Map::Stft => ("窓を掛けた後", xs.iter().zip(&raw).map(|(x, v)| v * window.weight((x - t) / width)).collect()),
            Map::Cwt => ("当てている波", xs.iter().map(|x| big * wavelet.value((x - t) / scale)).collect()),
        };
        let what = if s.real { "信号" } else { "信号の実部" };
        let at = if matches!(input, Input::Terms { .. }) { "番号" } else { "時刻" };
        scene.graphs.push(MiniSeries {
            title: format!("{at} {} のまわり", num_short(t)),
            xs,
            series: vec![Series { name: what.into(), ys: raw }, Series { name: name.into(), ys: over }],
            log: [false, false],
            follow: Follow::At(t),
        });
        let steps = |a: f64, b: f64| (0..=GRAPH / 2).map(move |k| a + (b - a) * k as f64 / (GRAPH / 2) as f64);
        if let Some(c) = cwt {
            let xs: Vec<f64> = steps(y0, y1).step_by(2).map(|y| 2f64.powf(y)).collect();
            let ys = xs.iter().map(|q| c.row(wavelet, *q, &[t])[0]).collect();
            scene.graphs.push(MiniSeries { title: "その時の応え（横は尺度）".into(), xs, series: vec![Series { name: "大きさ".into(), ys }], log: [true, false], follow: Follow::At(scale) });
        } else {
            let xs: Vec<f64> = steps(y0 * unit, y1 * unit).collect();
            let mut st = Stft::new(s, window, width, (y1 - y0) * unit / GRAPH as f64);
            st.look(s, t);
            let step = xs[1] - xs[0];
            let ys = xs.iter().map(|f| st.strongest(*f, step)).collect();
            scene.graphs.push(MiniSeries { title: "その時のスペクトル（横は周波数）".into(), xs, series: vec![Series { name: "大きさ".into(), ys }], log: [false, false], follow: Follow::At(y * unit) });
        }
    }

    // -----------------------------------------------------------------------
    // 自己相関・相互相関
    // -----------------------------------------------------------------------

    fn correlate(&self, with: Option<&str>, scene: &mut Scene) -> Result<(), String> {
        let row = self.row;
        let (lo, hi, most) = self.reach(0.0);
        let input = self.read(lo, hi, most)?;
        let line = with.map(line_of).transpose()?;
        let shown = with.map(|w| super::choice::greek(&super::unwritten(w))).unwrap_or_default();
        let other = match (&line, with) {
            (Some(text), Some(name)) => Some(Reader { row, text, name: Some(name) }.read(lo, hi, most).map_err(|e| format!("{shown} の行を読めません（{e}）"))?),
            _ => None,
        };
        // 区間を決めていない関数は、ずらした先の値も使う（端で目減りしない）
        let divide = row.settings.text("tfDivide").filter(|d| ["n", "overlap"].contains(d));
        let beyond = matches!(input, Input::Function { .. }) && self.interval().is_none() && divide.is_none();
        let limit = row.settings.number("tfLag", 0.0);
        let mut ready: Option<(Vec<f64>, usize)> = None;
        let (dt, x, y, about) = match (&input, &other) {
            (Input::Terms { first, values }, other) => {
                let real = |v: &[f64; 2]| if v[1] == 0.0 { v[0] } else { f64::NAN };
                let own = |k: i64| usize::try_from(k - first).ok().and_then(|k| values.get(k)).map_or(f64::NAN, real);
                let (from, to) = match other {
                    Some(Input::Terms { first: g, values: w }) => ((*first).max(*g), (first + values.len() as i64).min(g + w.len() as i64) - 1),
                    Some(Input::Function { .. }) => return Err(format!("{shown} は関数で、この行は番号ごとの値なので、比べられません（どちらも関数か、どちらも番号ごとの値にしてください）")),
                    None => (*first, first + values.len() as i64 - 1),
                };
                let x: Vec<f64> = (from..=to).map(own).collect();
                let y: Vec<f64> = match other {
                    Some(Input::Terms { first: g, values: w }) => (from..=to).map(|k| real(&w[(k - g) as usize])).collect(),
                    _ => x.clone(),
                };
                (1.0, x, y, format!("番号 {from} 〜 {to}"))
            }
            (Input::Function { parts, .. }, other) => {
                if parts.len() > 1 {
                    return Err("x + iy の相関は出せません（⚙ で x か y のどちらかを選んでください）".into());
                }
                if matches!(other, Some(Input::Terms { .. })) {
                    return Err(format!("{shown} は番号ごとの値で、この行は関数なので、比べられません（どちらも関数か、どちらも番号ごとの値にしてください）"));
                }
                let (a, b) = self.interval().unwrap_or((row.view[0], row.view[1]));
                let dt = (b - a) / if row.coarse { 1024.0 } else { 8192.0 };
                let same = |s: &Signal, t: &Signal| alike(s, t);
                let how = || (!row.coarse).then(|| ("acf".to_string(), &same as &dyn Fn(&Signal, &Signal) -> bool));
                let Some(x) = self.sample(&input, a, b, dt, how())? else { return Ok(()) };
                if beyond {
                    let steps = x.now.values.len() - 1;
                    let most = if limit > 0.0 { (limit / x.now.dt).round().max(1.0) as usize } else { steps / 2 };
                    let pad = most as f64 * x.now.dt;
                    let far = match (&other, &line) {
                        (Some(o), Some(text)) => Reader { row, text, name: with }.sample(o, a - pad, b + pad, x.now.dt, None)?,
                        _ => self.sample(&input, a - pad, b + pad, x.now.dt, None)?,
                    };
                    let Some(far) = far else { return Ok(()) };
                    let values = |t: &Taken| t.now.values.iter().zip(&t.gaps).map(|(v, gap)| if *gap { f64::NAN } else { v[0] }).collect::<Vec<_>>();
                    ready = Some((correlation_beyond(&values(&x), &values(&far), most).ok_or(STILL)?, most));
                }
                let mut y = x.clone();
                if let (Some(o), Some(text)) = (&other, &line) {
                    let Some(t) = Reader { row, text, name: with }.sample(o, a, b, x.now.dt, None)? else { return Ok(()) };
                    y = t;
                }
                let values = |t: &Taken| t.now.values.iter().zip(&t.gaps).map(|(v, gap)| if *gap { f64::NAN } else { v[0] }).collect::<Vec<_>>();
                (x.now.dt, values(&x), values(&y), format!("横の {} 〜 {}", num_short(a), num_short(b)))
            }
        };
        let terms = matches!(input, Input::Terms { .. });
        let n = x.iter().zip(&y).filter(|(a, b)| a.is_finite() && b.is_finite()).count();
        if n < 3 {
            return Err(format!("値が {n} 個しかありません"));
        }
        let most = if limit > 0.0 { (limit / dt).round() as usize } else if terms { (x.len() / 4).max(10) } else { x.len() / 2 }.clamp(1, x.len() - 1);
        let overlap = divide == Some("overlap");
        let (r, most) = match ready {
            Some(r) => r,
            None => (correlation(&x, &y, most, overlap).ok_or(STILL)?, most),
        };
        let from = if with.is_some() { 0 } else { most };
        let lag = |j: usize| (j as f64 - most as f64) * dt;
        let every = ((r.len() - from) / (2 * GRAPH)).max(1);
        let js: Vec<usize> = (from..r.len()).step_by(every).collect();
        let xs: Vec<f64> = js.iter().map(|&j| lag(j)).collect();
        let ys: Vec<f64> = js.iter().map(|&j| r[j]).collect();
        let title = if with.is_some() { format!("{shown} との相互相関（横はずらす長さ）") } else { "自己相関（横はずらす長さ）".into() };
        let band = white_band(n);
        let mut series = vec![Series { name: "相関".into(), ys: ys.clone() }];
        if terms {
            series.push(Series { name: format!("±2/√N = ±{}", num_short(band)), ys: vec![band; xs.len()] });
            series.push(Series { name: String::new(), ys: vec![-band; xs.len()] });
        }
        if row.settings.on("tfDraw", false) {
            self.overlay(&xs, &ys, terms.then_some(band), if with.is_some() { "相互相関" } else { "自己相関" }, 3 + u8::from(with.is_some()), scene);
        }
        scene.graphs.push(MiniSeries { title, xs, series, log: [false, false], follow: Follow::None });
        let count = if terms { format!("{about} の {} 個", timing::count_text(n as f64)) } else { about };
        let how = if beyond { "区間の外の値も使っています" } else if overlap { "重なる組の数で割っています" } else { "全部の個数で割っているので、大きくずらすほど小さめに出ます" };
        match with {
            None => {
                scene.note(format!("自己相関は、{count}{}を k だけずらした自分とどれだけ似ているか（平均を引いて、ずらさないときを 1 に。{how}）", if terms { "" } else { " " }));
                if terms {
                    let out = (1..=most).filter(|k| r[most + k].abs() > band).count();
                    let judge = if out == 0 {
                        ""
                    } else if out as f64 > 0.05 * most as f64 + 2.0 * (0.05 * most as f64).sqrt() + 1.0 {
                        "で、関係の無い乱数にしては多すぎます"
                    } else {
                        "（関係の無い乱数でも、これくらいは外に出ます）"
                    };
                    scene.note(format!(
                        "線 ±2/√N = ±{} は、項どうしに関係の無い乱数なら 20 個に 19 個ほどが中に入る幅。k = 1〜{most} のうち外は {out} 個{judge}",
                        num_short(band),
                    ));
                } else if let Some((at, v)) = second_peak(&r[most..]) {
                    scene.note(format!("はじめの谷の後でいちばん高い山は、ずらし {}（相関 {}）。くり返しがあるときの周期の目安です", num_short(at as f64 * dt), num_short(v)));
                }
            }
            Some(_) => {
                let best = (0..r.len()).filter(|&j| r[j].is_finite()).max_by(|&p, &q| r[p].abs().total_cmp(&r[q].abs()).then(lag(q).abs().total_cmp(&lag(p).abs()))).unwrap_or(most);
                let (d, v) = (lag(best), r[best]);
                let late = if d > 0.0 {
                    format!("{shown} は、この行より {} だけ遅れて動いています", num_short(d))
                } else if d < 0.0 {
                    format!("{shown} は、この行より {} だけ先に動いています", num_short(-d))
                } else {
                    "ずれはありません".into()
                };
                let weak = terms && v.abs() <= band;
                let turned = if v < 0.0 { "（上下が逆の動き）" } else { "" };
                scene.note(format!("相互相関は、{shown} を右へ k だけ先まで見たときに、この行とどれだけ似ているか（{count}。{how}）"));
                scene.note(if weak {
                    format!("どのずらしでも ±2/√N = ±{} の中なので、関係があるとは言えません", num_short(band))
                } else {
                    format!("いちばん似ているのは、ずらし {}（相関 {}{turned}）: {late}", num_short(d), num_short(v))
                });
            }
        }
        Ok(())
    }

    /// 相関を図にも重ねる（横がずらす長さ、縦が相関）
    fn overlay(&self, xs: &[f64], ys: &[f64], band: Option<f64>, name: &str, tone: u8, scene: &mut Scene) {
        let row = self.row;
        let at = |x: f64, y: f64| row.place(&[x, y, 0.0]);
        let ends = (xs[0], xs[xs.len() - 1]);
        if let Some(b) = band {
            let stems: Vec<P3> = xs.iter().zip(ys).flat_map(|(x, y)| [at(*x, 0.0), at(*x, *y), BREAK]).collect();
            scene.line(Layer::new(Role::Main, &stems).tone(tone).named(name));
            scene.point(Layer::new(Role::Main, &xs.iter().zip(ys).map(|(x, y)| at(*x, *y)).collect::<Vec<_>>()).tone(tone));
            scene.line(Layer::new(Role::Aux, &[at(ends.0, b), at(ends.1, b), BREAK, at(ends.0, -b), at(ends.1, -b)]).tone(tone).named("±2/√N"));
        } else {
            scene.line(Layer::new(Role::Main, &xs.iter().zip(ys).map(|(x, y)| at(*x, *y)).collect::<Vec<_>>()).tone(tone).named(name));
        }
    }
}

const STILL: &str = "値がどれも同じなので、相関が決まりません（揺れがありません）";

/// 名前を決めた行の文（相互相関の相手）
fn line_of(name: &str) -> Result<String, String> {
    let defs = current_defs();
    let plain: String = name.chars().map(|c| if c == '−' { '-' } else { c }).collect();
    let mut plain = plain.trim().to_string();
    // g(x)・b_n・b_(n) と書いても、名前だけ
    for tail in ["_n", "_k", "_{n}", "_{k}"] {
        plain = plain.strip_suffix(tail).unwrap_or(&plain).to_string();
    }
    let mut plain = super::unwritten(plain.split('(').next().unwrap_or("").trim_end_matches('_').trim_start_matches('\\'));
    // 画面の字（ε）で書いた名前
    if let Some(known) = defs.views.iter().map(|c| c.name().to_string()).find(|n| super::choice::greek(n) == plain) {
        plain = known;
    }
    let written = super::written(&plain);
    crate::expand::note_used(&plain);
    if let Some(c) = defs.views.get(&plain) {
        return Ok(c.line.clone());
    }
    match crate::expand::function_sides(&plain) {
        Some((1, 1)) => return Ok(format!("y={written}(x)")),
        Some((1, _)) => return Ok(format!("{written}(t)")),
        Some(_) => return Err(format!("{name} は 1 変数の関数ではありません")),
        None => {}
    }
    let lines = defs.views.lines();
    let squeezed = |l: &str| l.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    lines
        .iter()
        .find(|l| {
            let l = squeezed(l);
            l.strip_prefix(&written).is_some_and(|rest| rest.starts_with("_(") || rest.starts_with("=["))
        })
        .map(|l| l.to_string())
        .ok_or_else(|| format!("{name} の行がありません（g(x) = …・b_n = …・L = [1, 2, 4] のような行の名前を書いてください）"))
}

// ---------------------------------------------------------------------------
// 標本
// ---------------------------------------------------------------------------

/// 取った標本（と、間隔が十分細かいかを比べる、少し細かい標本）
#[derive(Debug, Clone)]
struct Taken {
    now: Signal,
    next: Signal,
    /// それぞれの標本の数
    count: usize,
    finer: usize,
    batch: usize,
    /// 細かくしても変わらなくなったか
    settled: bool,
    /// 値の無い所（`now` では 0 にしてある）と、その数
    gaps: Vec<bool>,
    missing: usize,
}

impl Taken {
    fn new(lo: f64, hi: f64, dt: f64) -> Taken {
        let count = ((hi - lo) / dt).round().max(4.0) as usize + 1;
        let dt = (hi - lo) / (count - 1) as f64;
        let finer = (count - 1) * 11 / 8 + 1;
        let empty = |n: usize| Signal { t0: lo, dt: (hi - lo) / (n - 1) as f64, values: Vec::new(), real: true };
        Taken { now: Signal { dt, ..empty(count) }, next: empty(finer), count, finer, batch: 64, settled: true, gaps: Vec::new(), missing: 0 }
    }

    /// 番号ごとの値
    fn given(first: i64, values: &[[f64; 2]], real: bool) -> Taken {
        let now = Signal { t0: first as f64, dt: 1.0, values: values.to_vec(), real };
        let mut t = Taken { count: values.len(), finer: 0, batch: 0, settled: true, gaps: Vec::new(), missing: 0, next: Signal::default(), now };
        t.tidy(real);
        t
    }

    /// 値の無い所を 0 にして、数える
    fn tidy(&mut self, real: bool) {
        self.now.real = real;
        self.gaps = self.now.values.iter().map(|v| !(v[0].is_finite() && v[1].is_finite())).collect();
        self.missing = self.gaps.iter().filter(|g| **g).count();
        for (v, gap) in self.now.values.iter_mut().zip(&self.gaps) {
            if *gap {
                *v = [0.0; 2];
            }
        }
    }

    /// 値のある所の始まりと終わり（番号ごとの値は、1 つが幅 1 を受け持つ）
    fn ends(&self, terms: bool) -> (f64, f64) {
        let first = self.gaps.iter().position(|g| !g).unwrap_or(0);
        let last = self.gaps.iter().rposition(|g| !g).unwrap_or(0);
        let half = if terms { 0.5 } else { 0.0 };
        (self.now.t0 + first as f64 * self.now.dt - half, self.now.t0 + last as f64 * self.now.dt + half)
    }

    /// 中身の印（図を覚える鍵に使う）
    fn print(&self) -> (usize, u64, u64, u64) {
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        for v in &self.now.values {
            for b in [v[0].to_bits(), v[1].to_bits()] {
                h = (h ^ b).wrapping_mul(0x0100_0000_01b3).rotate_left(17);
            }
        }
        (self.now.values.len(), h, self.now.t0.to_bits(), self.now.dt.to_bits())
    }
}

/// 値の無い所を 0 とみた標本
fn filled(s: &Signal) -> Signal {
    Signal { values: s.values.iter().map(|v| if v[0].is_finite() && v[1].is_finite() { *v } else { [0.0; 2] }).collect(), ..s.clone() }
}

/// 間隔の違う 2 つの標本が、図の見える範囲で同じスペクトルになるか（いくつかの時刻で比べる）
fn agree(s: &Signal, t: &Signal, width: f64, (x0, x1): (f64, f64), (f0, f1): (f64, f64)) -> bool {
    let (s, t) = (filled(s), filled(t));
    let finest = (f1 - f0) / 96.0;
    let (mut a, mut b) = (Stft::new(&s, Window::Hann, width, finest), Stft::new(&t, Window::Hann, width, finest));
    // 見えている大きさが信号の揺れに比べて無いも同じなら（波が図の外にある）、裾の細かい違いは見ない
    let power = s.values.iter().map(|v| v[0] * v[0] + v[1] * v[1]).sum::<f64>() / s.values.len().max(1) as f64;
    let (mut top, mut off) = (1e-3 * power.sqrt(), 0.0f64);
    for k in 0..5 {
        let at = x0 + (x1 - x0) * (f64::from(k) + 0.5) / 5.0;
        a.look(&s, at);
        b.look(&t, at);
        for j in 0..=96 {
            let f = f0 + (f1 - f0) * f64::from(j) / 96.0;
            // 片方の線が、もう片方では同じ所の近くに無いか（刻みの違いで、境の線がどちらに入るかの差は見ない）
            let (p, q) = (a.strongest(f, finest), b.strongest(f, finest));
            let near = finest + 0.5 / width;
            let (near_p, near_q) = (a.strongest(f, near), b.strongest(f, near));
            top = top.max(p).max(q);
            off = off.max(p - near_q).max(q - near_p);
        }
    }
    off <= 0.02 * top
}

/// 相関のための標本が十分細かいか: 隣との差の大きさ（2 乗の平均）が、値の揺れに比べて小さいか、細かくしても比べる値が変わらないか
fn alike(s: &Signal, t: &Signal) -> bool {
    let spread = |s: &Signal| {
        let v: Vec<f64> = s.values.iter().map(|v| v[0]).filter(|v| v.is_finite()).collect();
        let n = v.len().max(1) as f64;
        let mean = v.iter().sum::<f64>() / n;
        (v.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n, v.windows(2).map(|w| (w[1] - w[0]).powi(2)).sum::<f64>() / n)
    };
    let ((a, da), (b, _)) = (spread(s), spread(t));
    a == 0.0 || (da <= 0.1 * a && (a - b).abs() <= 0.02 * a)
}

/// `count` 本の列（行）を、時間で区切りながら計算して並べる（続きは次の頼みで）。終わった本数も返す
fn lines(key: &str, count: usize, mut each: impl FnMut(usize) -> Vec<f32>) -> (Vec<f32>, usize) {
    type State = (Vec<f32>, usize);
    let (mut state, go) = match timing::resume::<State>(key) {
        timing::Resumed::Done(s) | timing::Resumed::Paused(s) => (s, false),
        timing::Resumed::Continue(s) => (s.unwrap_or_default(), true),
    };
    if go {
        let job = timing::job();
        while state.1 < count {
            let next = each(state.1);
            state.0.extend(next);
            state.1 += 1;
            if job.out_of_time() {
                break;
            }
        }
    }
    timing::save(key, state.clone(), state.1 >= count);
    state
}

/// 0 を通った後の、いちばん高い山（番号, 高さ）。同じくらい高い山が並んでいれば（周期 2 つ分・3 つ分のずらし）、初めの山
fn second_peak(r: &[f64]) -> Option<(usize, f64)> {
    let below = r.iter().position(|v| *v < 0.0)?;
    let up = below + r[below..].iter().position(|v| *v > 0.0)?;
    // 端に向けて上がり続けているだけの所は、山ではない
    let hills = || (up.max(1)..r.len().saturating_sub(1)).filter(|&k| r[k] >= r[k - 1] && r[k] > r[k + 1]);
    let best = hills().map(|k| r[k]).fold(f64::NEG_INFINITY, f64::max);
    let from = hills().find(|&k| r[k] >= 0.95 * best)?;
    // 細かい揺れのある山では、その山のいちばん高い所まで
    let k = (from..r.len()).take_while(|&k| r[k] > 0.0).max_by(|&a, &b| r[a].total_cmp(&r[b]))?;
    (best > 0.1).then_some((k, r[k]))
}

// ---------------------------------------------------------------------------
// ⚙ の値と、文
// ---------------------------------------------------------------------------

fn window_of(row: &Row) -> Window {
    match row.settings.text("tfWindow") {
        Some("rect") => Window::Rect,
        Some("gauss") => Window::Gauss,
        _ => Window::Hann,
    }
}

fn window_name(w: Window) -> &'static str {
    match w {
        Window::Rect => "四角の窓",
        Window::Hann => "ハン窓",
        Window::Gauss => "ガウスの窓（幅は標準偏差の 6 倍）",
    }
}

/// 色の目盛り
struct Colors {
    /// 0 dB にする大きさ（そのままの大きさなら `None`）
    zero: Option<f64>,
    floor: f64,
    range: (f64, f64),
}

impl Colors {
    fn read(row: &Row, peak: f64) -> Colors {
        let peak_or_one = if peak > 0.0 { peak } else { 1.0 };
        if row.settings.text("tfScale") == Some("linear") {
            return Colors { zero: None, floor: 0.0, range: (0.0, peak_or_one) };
        }
        let zero = if row.settings.text("tfZero") == Some("one") { 1.0 } else { peak_or_one };
        let top = 20.0 * (peak_or_one / zero).log10();
        let floor = row.settings.number("tfFloor", 60.0).abs().max(1.0);
        Colors { zero: Some(zero), floor, range: (top - floor, top) }
    }

    fn of(&self, v: f64) -> f64 {
        match self.zero {
            None => v,
            Some(zero) => (20.0 * (v / zero).log10()).max(self.range.0),
        }
    }

    fn text(&self, peak: f64) -> String {
        if !(peak > 0.0) {
            return "この範囲の信号は 0 です".into();
        }
        match self.zero {
            None => format!("色はそのままの大きさ: 暗い所が 0、いちばん明るい所が {}（A sin(2πνt) の所が A）", num_short(peak)),
            Some(zero) => {
                let what = if zero == peak { format!("図の中でいちばん強い所（大きさ {}）", num_short(peak)) } else { format!("大きさ 1（A sin(2πνt) の所が A。いちばん強い所は {} dB）", num_short(self.range.1)) };
                format!("色は dB（10 倍で 20 dB）: 0 dB は{what}。いちばん暗い色は、そこから {} dB 下より弱い所", num_short(self.floor))
            }
        }
    }
}

/// 近い、きりのよい数（1・2・5 × 10 の累乗）
pub(super) fn nice(v: f64) -> f64 {
    if !(v > 0.0 && v.is_finite()) {
        return 1.0;
    }
    let p = 10f64.powf(v.log10().floor());
    let m = v / p;
    let m = if m < 1.5 { 1.0 } else if m < 3.5 { 2.0 } else if m < 7.5 { 5.0 } else { 10.0 };
    // 0.1 × 3 のような端数を残さない
    format!("{:e}", m * p).parse::<f64>().map_or(m * p, |v| (v * 1e12).round() / 1e12).max(f64::MIN_POSITIVE)
}

/// 周波数 `f` が画面に収まる、きりのよい縦の目盛り。計算する範囲の上の端 `top` は画面の上の端の 1.5 倍ほどなので、その 6 割までに
fn roomy(f: f64, top: f64) -> f64 {
    let v = f / (0.6 * top.max(1e-300));
    let unit = nice(v);
    if unit >= v * (1.0 - 1e-9) { unit } else { nice(1.8 * unit) }
}

/// 範囲の中の、きりのよい目盛り（`most` 個ほどまで。間隔は `least` 以上）
fn ticks(lo: f64, hi: f64, most: usize, least: f64) -> Vec<f64> {
    let step = nice((hi - lo) / most as f64).max(least);
    let first = (lo / step - 1e-9).ceil() as i64;
    (first..).map(|k| k as f64 * step).take_while(|v| *v <= hi + 1e-9 * step).take(4 * most).collect()
}
