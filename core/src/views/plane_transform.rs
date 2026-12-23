//! 2 変数のフーリエ変換とラドン変換（文書 30 の DF9）。
//!
//! 自分の行は持たない。平面の上の値を決める行（$z=f(x,y)$・関数の定義 $f(x,y)=\dots$）と、平面の集合の行（1 と 0 の関数とみる）の ⚙ で入れると、
//! その行の絵に重ねる: `views/mod.rs` の `row` が、行の形が決まった後に [`wanted`] を見て [`attach`] を呼ぶ。⚙ が切ってあれば何も見ない。
//!
//! - 調べるのは正方形（真ん中 `pfX`・`pfY`、半分の幅 `pfH`）の中だけ。決めていなければ、見えている範囲と、その中の図の広がりから決めて覚えさせる（[`Scene::keep`]）
//! - **周波数の図**（`pfMode=fourier`）: 小窓の絵（[`Scene::images`]）に大きさ `size`（dB。0 dB はいちばん強い所）と位相 `phase`、本体に、通した周波数だけで
//!   戻した図。通す所は `pfPass`（`low`・`high`・`ring`・`strip`・`spot`。無ければ全部）
//! - **直線の積分の図**（`pfMode=radon`）: 本体に直線（角度 `pfT` 度・正方形の真ん中からの距離 `pfS`）、小窓に角度と距離の図 `radon`、
//!   式の下にその角度の投影のグラフ。`pfBack`（`plain`・`ramp`・`hann`）で、投影を足し戻した図を角度の数ごとのコマにする
//! - ほかの ⚙ の鍵: `pfN`（1 辺のマスの数）・`pfWindow`（`hann`・`gauss`）・`pfR`（円・輪の外の半径）・`pfQ`（輪の内の半径）・
//!   `pfA`（帯の向き。度）・`pfW`（帯の半分の幅）・`pfU`・`pfV`・`pfP`（1 点と、そのまわりの半径）・`pfSoft`（縁をなだらかに）・`pfSwap`（通す所と止める所を入れかえる）・
//!   `pfF`（小窓に見せる周波数の端。0 は自動）
//! - 計算の芯は `core/fieldnum/src/plane_transform.rs`。テストは `core/tests/view_plane_transform.rs`

use std::rc::Rc;

use fieldnum::plane_transform::{backward, chord, difference, edge_jumps, forward, line_integral, reach, share, Filter, Pass, Region, Sinogram, Square, Taper};

use super::signal::{num, num_short};
use super::time_frequency::{merged, nice};
use super::{Row, Shaped, DEPTH, PASSED};
use crate::boundary::SetScene;
use crate::equation::Plot;
use crate::raster::{Raster, RasterKind};
use crate::scene::{CellStyle, Cells, Follow, Frames, Image, InputPoint, Layer, MiniSeries, Part, Role, Scene, Series, Target, Track, Write, BREAK, P3};
use crate::timing;

/// 1 辺のマスの数の既定と、動かしている間・途中の粗い図の数
const CELLS: f64 = 256.0;
const COARSE: usize = 64;
/// 小窓に見せる下の端 [dB]
const FLOOR: f64 = -80.0;
/// 小窓の図の 1 辺の、おおよその画素の数の上限（これより細かければ、かたまりのいちばん強い所を見せる）
const PANE: usize = 257;
/// 角度と距離の図の角度の数（1° ごと）と、距離のマスの数
const ANGLES: usize = 180;
const BINS: usize = 256;
/// 足し戻した図の 1 辺のマスの数
const BACK: usize = 128;
/// 端の食い違い（図の中の値の広がりとの割合）がこれを超えたら知らせる
const JUMP: f64 = 0.02;
/// 画面が 2D で頼む範囲は、見えている範囲の 1.5 倍（`web/src/lib/flatView.ts`）
const WIDER: f64 = 1.5;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Mode {
    Fourier,
    Radon,
}

fn mode_of(row: &Row) -> Option<Mode> {
    match row.settings.text("pfMode") {
        Some("fourier") => Some(Mode::Fourier),
        Some("radon") => Some(Mode::Radon),
        _ => None,
    }
}

/// ⚙ で、どちらかを入れた行か（絵の要らない頼み・写す元を作る間は出さない）
pub(super) fn wanted(row: &Row) -> bool {
    row.draw && mode_of(row).is_some() && DEPTH.with(|d| d.get()) == 0
}

/// 行の形 `shaped` に図を重ねる。読めない・描けないわけは注に書く（行そのものは、前のとおり描く）
pub(super) fn attach(row: &Row, shaped: Shaped) -> Shaped {
    let Some(mode) = mode_of(row) else { return shaped };
    let mut mine = Scene::default();
    let made = with_source(row, &shaped, |source| {
        let (square, keep) = square(row, source);
        mine.keep = keep;
        match mode {
            Mode::Fourier => fourier(row, source, square, &mut mine),
            Mode::Radon => radon(row, source, square, &mut mine),
        }
    });
    if let Err(e) = made {
        mine.note(format!("{}: {e}", if mode == Mode::Fourier { "周波数の図" } else { "直線の積分の図" }));
    }
    match shaped {
        Shaped::No => Shaped::Over(mine),
        Shaped::Scene(mut s) => {
            // 色の図に替えるときは、塗りの中身だけを空にする（⚙ の「面の濃さ」の欄が消えて、下の項目が動かないように）
            if mine.cells.is_some() {
                s.fills.iter_mut().for_each(|l| *l = Layer::default());
            }
            Shaped::Scene(merged(s, mine))
        }
        Shaped::Over(s) => Shaped::Over(merged(s, mine)),
        Shaped::Rewrite(t) => Shaped::Recast(t, mine),
        Shaped::Recast(t, s) => Shaped::Recast(t, merged(s, mine)),
        Shaped::Each(t) => Shaped::Each(t),
    }
}

// ---------------------------------------------------------------------------
// 行を、平面の上の値として読む
// ---------------------------------------------------------------------------

/// 平面の上の値
struct Source<'a> {
    /// 点ごとの値（値が無ければ NaN。集合は 1 と 0）
    at: &'a dyn Fn(&[f64], &[f64]) -> Vec<f64>,
    set: bool,
    /// 中身を表す鍵
    key: String,
}

const WHICH: &str = "2 変数の関数（z = f(x, y)）と、平面の集合（x² + y² ≤ 1 など）の行で使えます";

fn with_source<T>(row: &Row, shaped: &Shaped, f: impl FnOnce(&Source) -> Result<T, String>) -> Result<T, String> {
    let defs = crate::expand::current_defs();
    let key = |what: &str| timing::digest(&[&"plane", &what, &row.params, &defs]);
    let text = match shaped {
        // 機能が描いた図形（凸包・写したものなど）: 本体の三角形の中
        Shaped::Scene(s) => {
            let tiles = Tiles::new(s.fills.iter().filter(|l| l.role == Role::Main && l.grid.is_none()).flat_map(|l| l.points.chunks_exact(9)));
            if tiles.list.is_empty() {
                return Err(WHICH.into());
            }
            return f(&Source { at: &|xs, ys| tiles.at(xs, ys), set: true, key: timing::digest(&[&key(row.source), &row.view]) });
        }
        Shaped::Rewrite(t) | Shaped::Recast(t, _) => t.as_str(),
        Shaped::Each(_) => return Err(WHICH.into()),
        Shaped::No | Shaped::Over(_) => row.source,
    };
    let height = row.space.slice.get(2).copied().unwrap_or(0.0);
    let passed = PASSED.with(|p| p.replace(true));
    let out = crate::expand::isolated(|| {
        crate::with_plot(text, row, |plot, space| match plot {
            Plot::Explicit { axis: 2, prog, rotated: false, .. } => {
                let at = |xs: &[f64], ys: &[f64]| {
                    let mut out = vec![0.0; xs.len()];
                    prog.eval_batch_real(&[xs, ys], &mut out);
                    out
                };
                f(&Source { at: &at, set: false, key: key(text) })
            }
            Plot::System { base: None, eqs, cuts, strict, scene, .. } if eqs.is_empty() => {
                let made;
                let scene = match scene {
                    Some(s) => &**s,
                    None => {
                        made = SetScene::from_cuts(cuts, strict);
                        &made
                    }
                };
                let at = |xs: &[f64], ys: &[f64]| {
                    let inside = scene.member_cols(&[xs.to_vec(), ys.to_vec(), vec![height; xs.len()]]);
                    inside.into_iter().map(|b| if b { 1.0 } else { 0.0 }).collect()
                };
                f(&Source { at: &at, set: true, key: timing::digest(&[&key(text), &height]) })
            }
            // 条件の付いた関数 z = f(x, y), x > 0: 条件の外は 0
            Plot::System { base: Some(base), eqs, cuts, strict, .. } if eqs.len() == 1 => match &**base {
                Plot::Explicit { axis: 2, prog, rotated: false, .. } => {
                    let scene = SetScene::from_cuts(cuts, strict);
                    let at = |xs: &[f64], ys: &[f64]| {
                        let mut out = vec![0.0; xs.len()];
                        prog.eval_batch_real(&[xs, ys], &mut out);
                        let inside = scene.member_cols(&[xs.to_vec(), ys.to_vec(), out.clone()]);
                        out.iter_mut().zip(inside).filter(|(_, b)| !b).for_each(|(v, _)| *v = 0.0);
                        out
                    };
                    f(&Source { at: &at, set: false, key: key(text) })
                }
                _ => Err(WHICH.into()),
            },
            // 式で中と外を決められない集合（像）: 描いた三角形の中
            Plot::SetImage(_) | Plot::Scene(_) => {
                let turn = (0.0, std::f64::consts::TAU);
                let figure = crate::figure_built(plot, row, space, &row.view, &[turn; 3])?;
                let tiles = Tiles::new(figure.fills.chunks_exact(9));
                if tiles.list.is_empty() {
                    return Err(WHICH.into());
                }
                f(&Source { at: &|xs, ys| tiles.at(xs, ys), set: true, key: timing::digest(&[&key(text), &row.view]) })
            }
            // 面積の無い図形・平面の点ごとの値が無い行
            _ => Err(WHICH.into()),
        })
    });
    PASSED.with(|p| p.set(passed));
    out
}

/// 三角形の集まり（どれかに入れば 1）。縦に分けた帯ごとに、掛かる三角形を並べておく
struct Tiles {
    list: Vec<[[f64; 2]; 3]>,
    low: f64,
    high: f64,
    bands: Vec<Vec<u32>>,
}

impl Tiles {
    fn new<'a>(corners: impl Iterator<Item = &'a [f64]>) -> Tiles {
        let list: Vec<[[f64; 2]; 3]> = corners.filter(|t| t.iter().all(|v| v.is_finite())).map(|t| [[t[0], t[1]], [t[3], t[4]], [t[6], t[7]]]).collect();
        let ends = |t: &[[f64; 2]; 3]| t.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p[1]), b.max(p[1])));
        let (low, high) = list.iter().map(ends).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), (c, d)| (a.min(c), b.max(d)));
        let mut out = Tiles { bands: vec![Vec::new(); 512], list, low, high };
        for (k, t) in out.list.iter().enumerate() {
            let (a, b) = ends(t);
            for band in out.band(a)..=out.band(b) {
                out.bands[band].push(k as u32);
            }
        }
        out
    }

    fn band(&self, y: f64) -> usize {
        let n = self.bands.len() as f64;
        ((y - self.low) / (self.high - self.low).max(f64::MIN_POSITIVE) * n).clamp(0.0, n - 1.0) as usize
    }

    fn at(&self, xs: &[f64], ys: &[f64]) -> Vec<f64> {
        let inside = |t: &[[f64; 2]; 3], x: f64, y: f64| {
            let side = |a: [f64; 2], b: [f64; 2]| (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]);
            let s = [side(t[0], t[1]), side(t[1], t[2]), side(t[2], t[0])];
            s.iter().all(|v| *v >= 0.0) || s.iter().all(|v| *v <= 0.0)
        };
        let one = |(x, y): (&f64, &f64)| {
            let hit = (self.low..=self.high).contains(y) && self.bands[self.band(*y)].iter().any(|k| inside(&self.list[*k as usize], *x, *y));
            if hit { 1.0 } else { 0.0 }
        };
        xs.iter().zip(ys).map(one).collect()
    }
}

// ---------------------------------------------------------------------------
// 調べる正方形と標本
// ---------------------------------------------------------------------------

/// 調べる正方形と、⚙ に覚えさせる値
fn square(row: &Row, source: &Source) -> (Square, Vec<(String, String)>) {
    let s = row.settings;
    let v = row.view.map(|v| if row.flat { v / WIDER } else { v });
    // 広げた範囲は、真ん中のまわりに 1.5 倍
    let mid = [0.5 * (row.view[0] + row.view[1]), 0.5 * (row.view[2] + row.view[3])];
    let half = [0.5 * (v[1] - v[0]), 0.5 * (v[3] - v[2])];
    let least = half[0].min(half[1]);
    // 原点が見えていて、まわりに余裕があれば、原点を真ん中に
    let room = (0..2).map(|k| half[k] - mid[k].abs()).fold(f64::INFINITY, f64::min);
    let (center, half) = if room >= 0.4 * least { ([0.0; 2], room) } else { (mid.map(tidy), least) };
    let half = if half > 0.0 && half.is_finite() { tidy(half) } else { 1.0 };
    let given = s.number("pfH", 0.0);
    let center = [s.number("pfX", center[0]), s.number("pfY", center[1])];
    let half = if given > 0.0 { given } else { snug(source, center, half) };
    let n = s.number("pfN", CELLS).clamp(32.0, 4096.0) as usize;
    let n = n.next_power_of_two();
    let n = if row.coarse { (n / 2).max(COARSE) } else { n };
    let keep = [("pfX", center[0]), ("pfY", center[1]), ("pfH", half)].map(|(k, v)| (k.to_string(), format!("{v}"))).to_vec();
    (Square { center, half, n }, keep)
}

/// 見えている範囲の中の図の広がりに合わせた、半分の幅: 図が真ん中のほうだけにあれば、その 2 倍ほど（まわりに余白を残す）。端まで続いていれば `half` のまま
fn snug(source: &Source, center: [f64; 2], half: f64) -> f64 {
    let sq = Square { center, half, n: 128 };
    let (xs, ys): (Vec<f64>, Vec<f64>) = (0..sq.n * sq.n).map(|k| (sq.at(0, k % sq.n), sq.at(1, k / sq.n))).unzip();
    let f = (source.at)(&xs, &ys);
    let top = f.iter().filter(|v| v.is_finite()).fold(0.0f64, |m, v| m.max(v.abs()));
    let far = |k: usize| (xs[k] - center[0]).abs().max((ys[k] - center[1]).abs()) + sq.step();
    let reach = (0..f.len()).filter(|k| f[*k].is_finite() && f[*k].abs() > 1e-3 * top).map(far).fold(0.0, f64::max);
    if reach > 0.0 && 2.0 * reach < half { tidy(2.0 * reach) } else { half }
}

/// 2 桁に丸めた数
fn tidy(v: f64) -> f64 {
    format!("{v:.1e}").parse().unwrap_or(v)
}

/// 標本（窓を掛ける前）
#[derive(Clone)]
struct Taken {
    square: Square,
    values: Vec<f64>,
    /// 値の無かったマスの数（0 とした）
    missing: usize,
}

impl Taken {
    fn new(square: Square) -> Taken {
        Taken { square, values: Vec::with_capacity(square.n * square.n), missing: 0 }
    }

    fn done(&self) -> bool {
        self.values.len() == self.square.n * self.square.n
    }

    /// 次の何行か
    fn advance(&mut self, source: &Source) {
        const ROWS: usize = 16;
        let (n, sq) = (self.square.n, self.square);
        let first = self.values.len() / n;
        let rows = first..(first + ROWS).min(n);
        if !source.set {
            let (xs, ys): (Vec<f64>, Vec<f64>) = rows.flat_map(|j| (0..n).map(move |i| (sq.at(0, i), sq.at(1, j)))).unzip();
            for v in (source.at)(&xs, &ys) {
                self.missing += usize::from(!v.is_finite());
                self.values.push(if v.is_finite() { v } else { 0.0 });
            }
            return;
        }
        // 集合: マスを 2 × 2 に分けた点を（まわりの 1 列も）見て、中と外が混ざるマスだけ 8 × 8 の点で割合を求める
        let quarter = 0.25 * sq.step();
        let (w, h) = (2 * n + 2, 2 * rows.len() + 2);
        let low = [sq.at(0, 0) - 3.0 * quarter, sq.at(1, rows.start) - 3.0 * quarter];
        let (xs, ys): (Vec<f64>, Vec<f64>) = (0..h).flat_map(|j| (0..w).map(move |i| (low[0] + 2.0 * quarter * i as f64, low[1] + 2.0 * quarter * j as f64))).unzip();
        let see = (source.at)(&xs, &ys);
        let start = self.values.len();
        let (mut xs, mut ys, mut mixed) = (Vec::new(), Vec::new(), Vec::new());
        for (r, j) in rows.clone().enumerate() {
            for i in 0..n {
                let own = see[(2 * r + 1) * w + 2 * i + 1];
                let same = (0..4).all(|b| (0..4).all(|a| see[(2 * r + b) * w + 2 * i + a] == own));
                self.values.push(own);
                if !same {
                    mixed.push(start + r * n + i);
                    for k in 0..64 {
                        let off = |k: usize| ((k as f64 + 0.5) / 8.0 - 0.5) * sq.step();
                        xs.push(sq.at(0, i) + off(k % 8));
                        ys.push(sq.at(1, j) + off(k / 8));
                    }
                }
            }
        }
        for (k, part) in mixed.into_iter().zip((source.at)(&xs, &ys).chunks_exact(64)) {
            self.values[k] = part.iter().sum::<f64>() / 64.0;
        }
    }

    /// 標本を取る。持ち時間が足りなければ、粗い標本を返し、続きは次の頼みで（知らせてある）
    fn of(source: &Source, square: Square) -> Rc<Taken> {
        let whole = |square: Square| {
            let mut t = Taken::new(square);
            while !t.done() {
                t.advance(source);
            }
            t
        };
        let key = timing::digest(&[&"plane-samples", &source.key, &square]);
        let rough = |have: &Rc<Taken>| {
            timing::note_unfinished(&format!("標本の {}% まで（粗い図）", 100 * have.values.len() / (square.n * square.n)));
            Rc::new(whole(Square { n: COARSE, ..square }))
        };
        let mut go = match timing::resume::<Rc<Taken>>(&key) {
            timing::Resumed::Done(t) => {
                timing::save(&key, t.clone(), true);
                return t;
            }
            timing::Resumed::Paused(t) => {
                let out = rough(&t);
                timing::save(&key, t, false);
                return out;
            }
            timing::Resumed::Continue(t) => t.unwrap_or_else(|| Rc::new(Taken::new(square))),
        };
        let job = timing::job();
        while !go.done() {
            Rc::make_mut(&mut go).advance(source);
            if !go.done() && job.out_of_time() {
                let out = rough(&go);
                timing::save(&key, go, false);
                return out;
            }
        }
        timing::save(&key, go.clone(), true);
        go
    }
}

/// 1 度作ったものを覚えて使い回す
fn once<T: 'static>(key: &str, make: impl FnOnce() -> T) -> Rc<T> {
    let out = match timing::resume::<Rc<T>>(key) {
        timing::Resumed::Done(t) => t,
        _ => Rc::new(make()),
    };
    timing::save(key, out.clone(), true);
    out
}

fn ends(f: &[f64]) -> (f64, f64) {
    f.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(*v), b.max(*v)))
}

/// 色の範囲（全部同じ値なら、少し広げる）
fn colors((lo, hi): (f64, f64)) -> (f64, f64) {
    if hi - lo > 1e-12 * lo.abs().max(hi.abs()) { (lo, hi) } else { (lo - 0.5, hi + 0.5) }
}

/// 調べた範囲の文
fn range_text(sq: &Square, source: &Source, taken: &Taken) -> String {
    let side = |k: usize, name: &str| format!("{} ≤ {name} ≤ {}", num(sq.center[k] - sq.half), num(sq.center[k] + sq.half));
    let how = if source.set { "集合の中を 1・外を 0 とし、" } else { "" };
    let missing = if taken.missing > 0 { format!("。値の無い {} マスは 0 とした", timing::count_text(taken.missing as f64)) } else { String::new() };
    format!("{how}{}, {} を {n} × {n} のマス（刻み {}）で調べ、その外は 0 とみなす{missing}", side(0, "x"), side(1, "y"), num_short(sq.step()), n = sq.n)
}

/// 調べる範囲の四角
fn frame(sq: &Square) -> Layer {
    let [a, b] = [-1.0, 1.0];
    let at = |(p, q): (f64, f64)| [sq.center[0] + p * sq.half, sq.center[1] + q * sq.half, 0.0];
    Layer::new(Role::Aux, &[(a, a), (b, a), (b, b), (a, b), (a, a)].map(at))
}

fn picture(sq: &Square, data: Vec<f32>) -> Cells {
    let rect = [sq.center[0] - sq.half, sq.center[0] + sq.half, sq.center[1] - sq.half, sq.center[1] + sq.half];
    Cells { raster: Raster { data, ..Raster::new(RasterKind::Value, rect, sq.n, sq.n, 1) }, numbers: false, texts: Vec::new(), index: None }
}

/// 画面の横と縦が、元の座標の x と y のままか（yz 平面・回転した表示では、本体に何も重ねない）
fn plain(row: &Row) -> bool {
    let at = |p: [f64; 2]| row.place(&p);
    [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]].iter().all(|p| {
        let q = at(*p);
        (q[0] - p[0]).abs() < 1e-9 && (q[1] - p[1]).abs() < 1e-9
    })
}

/// 本体に色の図を重ねられる表示か（重ねられなければ、わけ）
fn covers(row: &Row) -> Option<&'static str> {
    if !plain(row) {
        Some("xy 平面を回さずに表示していると、図の上に出ます")
    } else if !row.flat {
        Some("2D 表示にすると、図の上に大きく出ます")
    } else if crate::log_axes::now() != [false; 2] {
        Some("対数の軸では、図の上には出せません")
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 周波数の図
// ---------------------------------------------------------------------------

/// 標本と、その変換
struct Spectrum {
    square: Square,
    /// 変換する図（窓を掛けたもの）の値の端
    ends: (f64, f64),
    jumps: [f64; 2],
    waves: Vec<[f64; 2]>,
    /// いちばん強い所の番号と大きさ
    top: ([i64; 2], f64),
    /// 原点を除いて、いちばん強い所
    next: Option<([i64; 2], f64)>,
    /// 小窓に見せる周波数の端（自動）
    limit: f64,
}

impl Spectrum {
    fn of(taken: &Taken, taper: Taper) -> Spectrum {
        let sq = taken.square;
        let mut f = taken.values.clone();
        taper.apply(&sq, &mut f);
        let waves = forward(&sq, &f);
        let mut best = [([0, 0], 0.0f64); 2];
        for (l, row) in waves.chunks_exact(sq.n).enumerate() {
            for (k, z) in row.iter().enumerate() {
                let (at, size) = ([sq.wave(k), sq.wave(l)], z[0].hypot(z[1]));
                // 反対側の点とは同じ大きさ（丸めだけ違う）なので、はっきり大きいときだけ替える。上半分・右のほうを先に
                let half = at[1] > 0 || at[1] == 0 && at[0] >= 0;
                for (b, open) in best.iter_mut().zip([true, at != [0, 0]]) {
                    if open && half && size > b.1 * (1.0 + 1e-9) {
                        *b = (at, size);
                    }
                }
            }
        }
        // 平均の分は、どれだけ大きくても原点の 1 マスなので、広がりを測るときは外す
        let mut rest = waves.clone();
        rest[0] = [0.0; 2];
        let wide = reach(&sq, &rest, 0.999).max(4.0 * sq.frequency_step());
        let limit = nice(1.6 * wide).max(1.25 * wide).min(sq.nyquist());
        Spectrum { square: sq, ends: ends(&f), jumps: edge_jumps(&sq, &f), top: best[0], next: Some(best[1]).filter(|b| b.1 > 1e-9 * best[0].1.max(f64::MIN_POSITIVE)), waves, limit }
    }
}

fn fourier(row: &Row, source: &Source, square: Square, out: &mut Scene) -> Result<(), String> {
    let s = row.settings;
    let taper = match s.text("pfWindow") {
        Some("hann") => Taper::Hann,
        Some("gauss") => Taper::Gauss,
        _ => Taper::None,
    };
    let taken = Taken::of(source, square);
    let sq = taken.square;
    let spectrum = once(&timing::digest(&[&"plane-waves", &source.key, &sq, &taper]), || Spectrum::of(&taken, taper));
    if plain(row) {
        out.line(frame(&sq));
    }
    if spectrum.top.1 <= 0.0 {
        return Err(format!("この範囲では、どこも 0 です（{}）", range_text(&sq, source, &taken)));
    }
    let asked = s.number("pfF", 0.0);
    let limit = if asked > 0.0 { asked.min(sq.nyquist()) } else { spectrum.limit };
    panes(&spectrum, limit, out);
    let (pass, told, keep) = pass_of(row, limit);
    out.keep.extend(keep);
    let weight = |u: f64, v: f64| pass.weight(u, v);
    let back = backward(&sq, &spectrum.waves, &weight);
    // 平均を通していれば元の図と同じ色の範囲に（見比べるため）、止めていれば戻した図の範囲に
    let range = colors(if pass.weight(0.0, 0.0) >= 0.5 { spectrum.ends } else { ends(&back) });
    let data: Vec<f32> = back.iter().map(|v| *v as f32).collect();
    let refused = covers(row);
    if refused.is_none() && s.on("pfDraw", true) {
        out.cells = Some(picture(&sq, data));
        out.cell_style = CellStyle { range: Some(range), over: true, ..Default::default() };
    } else {
        let step = (sq.n / BACK).max(1);
        let small = Square { n: sq.n / step, ..sq };
        let rect = picture(&small, vec![0.0; small.n * small.n]).raster.rect;
        let data = (0..small.n * small.n).map(|k| data[(k / small.n * step + step / 2) * sq.n + k % small.n * step + step / 2]).collect();
        out.images.push(Image { name: "back", w: small.n, h: small.n, rect, range, data });
    }
    // 文
    let window = match taper {
        Taper::None => "窓は無し（切り取るだけ）",
        Taper::Hann => "窓はハン（端へ向かって 0 に）",
        Taper::Gauss => "窓はガウス（端へ向かってほぼ 0 に）",
    };
    out.note(format!("{}。{window}", range_text(&sq, source, &taken)));
    let at = |w: [i64; 2]| w.map(|k| num(k as f64 * sq.frequency_step())).join(", ");
    let mut text = format!("大きさは |∬ f(x,y) e^(−2πi(ux+vy)) dx dy|。0 dB はいちばん強い ({}) の {}", at(spectrum.top.0), num(spectrum.top.1));
    if let Some((w, size)) = spectrum.next {
        let long = 1.0 / (w[0] as f64).hypot(w[1] as f64) / sq.frequency_step();
        text += &if spectrum.top.0 == [0, 0] { format!("。原点のほかで強いのは ({}) の {}（波長 {}）", at(w), num(size), num(long)) } else { format!("（波長 {}）", num(long)) };
    }
    out.note(text);
    let cut = match spectrum.jumps.map(|j| j > JUMP) {
        [true, true] => Some("左右の端も上下の端も値が合わないので、縦横の軸に沿った明るい十字"),
        [true, false] => Some("左右の端で値が合わないので、横の軸に沿った明るい筋"),
        [false, true] => Some("上下の端で値が合わないので、縦の軸に沿った明るい筋"),
        _ => None,
    };
    if let Some(cut) = cut {
        out.note(format!("⚠ 範囲の{cut}が混ざります。これは切り取った跡で、図そのものの成分とは限りません（窓を掛けるか、範囲を変えると弱まります）"));
        out.images.push(Image { name: "cut", w: 2, h: 1, rect: [0.0, 1.0, 0.0, 1.0], range: (0.0, 1.0), data: spectrum.jumps.map(|j| if j > JUMP { 1.0 } else { 0.0 }).to_vec() });
    }
    let same = if taper == Taper::None { "元の図" } else { "窓を掛けた図" };
    out.note(match told {
        None => format!("全部の周波数を通しているので、戻すと{same}と同じ"),
        Some(t) => format!("{t}を通して戻した図。{same}のエネルギー（値の 2 乗の合計）の {}% が残る", num_short(100.0 * share(&sq, &spectrum.waves, &weight))),
    });
    if let Some(why) = refused {
        out.note(format!("戻した図は小窓に出しています（{why}）"));
    }
    Ok(())
}

/// 小窓の大きさと位相の図
fn panes(s: &Spectrum, limit: f64, out: &mut Scene) {
    let sq = s.square;
    let df = sq.frequency_step();
    // 原点を真ん中のマスにして、1 マスに奇数個ずつまとめる
    let most = (limit / df).round().max(1.0) as i64;
    let block = (((2 * most + 1) as f64 / PANE as f64).ceil() as i64) | 1;
    let k = (most / block).max(1);
    let side = (2 * k + 1) as usize;
    let edge = (k as f64 + 0.5) * block as f64 * df;
    let rect = [-edge, edge, -edge, edge];
    let (mut size, mut phase) = (Vec::with_capacity(side * side), Vec::with_capacity(side * side));
    let n = sq.n as i64;
    for l in -k..=k {
        for m in -k..=k {
            let mut best = (0.0f64, [0.0; 2]);
            for b in 0..block * block {
                let (u, v) = (m * block + b % block - block / 2, l * block + b / block - block / 2);
                if 2 * u.abs() <= n && 2 * v.abs() <= n {
                    let z = s.waves[sq.slot(v) * sq.n + sq.slot(u)];
                    let e = z[0] * z[0] + z[1] * z[1];
                    if e > best.0 {
                        best = (e, z);
                    }
                }
            }
            let db = 10.0 * (best.0 / (s.top.1 * s.top.1)).log10();
            size.push(db.max(-400.0) as f32);
            // 計算の誤差だけの所の向きは出さない
            phase.push(if db > -240.0 { best.1[1].atan2(best.1[0]) as f32 } else { f32::NAN });
        }
    }
    out.images.push(Image { name: "size", w: side, h: side, rect, range: (FLOOR, 0.0), data: size });
    out.images.push(Image { name: "phase", w: side, h: side, rect, range: (-std::f64::consts::PI, std::f64::consts::PI), data: phase });
}

/// 通す周波数・その文（全部なら `None`）・覚えさせる値
fn pass_of(row: &Row, limit: f64) -> (Pass, Option<String>, Vec<(String, String)>) {
    let s = row.settings;
    let mut keep = Vec::new();
    let mut size = |key: &str, share: f64| {
        let v = s.number(key, -1.0);
        let v = if v >= 0.0 { v } else { tidy(share * limit) };
        keep.push((key.to_string(), format!("{v}")));
        v
    };
    let outside = s.on("pfSwap", false);
    let word = |inside: bool| if inside != outside { "の中" } else { "の外" };
    let (region, high, told) = match s.text("pfPass") {
        Some("low") => {
            let r = size("pfR", 0.3);
            (Region::Disk(r), false, format!("半径 {} の円{}（{}ほうだけ）", num(r), word(true), if outside { "高い" } else { "低い" }))
        }
        Some("high") => {
            let r = size("pfR", 0.3);
            (Region::Disk(r), true, format!("半径 {} の円{}（{}ほうだけ）", num(r), word(false), if outside { "低い" } else { "高い" }))
        }
        Some("ring") => {
            let (b, a) = (size("pfR", 0.5), size("pfQ", 0.25));
            (Region::Ring(a, b), false, format!("半径 {} から {} までの輪{}", num(a.min(b)), num(a.max(b)), word(true)))
        }
        Some("strip") => {
            let (a, w) = (s.number("pfA", 0.0), size("pfW", 0.1));
            (Region::Strip(a.to_radians(), w), false, format!("原点を通る {}° の向きの、半分の幅 {} の帯{}", num(a), num(w), word(true)))
        }
        Some("spot") => {
            let (r, u, v) = (size("pfP", 0.1), size("pfU", 0.4), s.number("pfV", 0.0));
            let u = s.number("pfU", u);
            (Region::Spot([u, v], r), false, format!("({}, {}) と反対側の点の、半径 {} のまわり{}", num(u), num(v), num(r), if outside { "の外" } else { "" }))
        }
        _ => return (Pass::ALL, None, Vec::new()),
    };
    // 負の座標の点も、書いたとおりに覚える
    keep.retain(|(k, _)| s.text(k).is_none());
    let soft = s.on("pfSoft", false);
    let told = if soft { format!("縁をなだらかにした、{told}") } else { told };
    (Pass { region, outside: high != outside, soft }, Some(told), keep)
}

// ---------------------------------------------------------------------------
// 直線の積分の図
// ---------------------------------------------------------------------------

fn radon(row: &Row, source: &Source, square: Square, out: &mut Scene) -> Result<(), String> {
    let s = row.settings;
    let taken = Taken::of(source, square);
    let sq = taken.square;
    let key = |what: &str| timing::digest(&[&what, &source.key, &sq]);
    let gram = once(&key("plane-radon"), || Sinogram::of(&sq, &taken.values, ANGLES, BINS));
    // 直線
    let degrees = s.number("pfT", 30.0);
    let offset = s.number("pfS", tidy(0.25 * sq.half));
    if s.text("pfS").is_none() {
        out.keep.push(("pfS".into(), format!("{offset}")));
    }
    let theta = degrees.to_radians();
    let (sin, cos) = theta.sin_cos();
    let at = |r: f64, t: f64| -> P3 { [sq.center[0] + r * cos - t * sin, sq.center[1] + r * sin + t * cos, 0.0] };
    let piece = chord(&sq, theta, offset);
    // 値の無い点は 0
    let mut value = |xs: &[f64], ys: &[f64]| -> Vec<f64> { (source.at)(xs, ys).into_iter().map(|v| if v.is_finite() { v } else { 0.0 }).collect() };
    let total = line_integral(&sq, theta, offset, &mut value);
    if let Some([a, b]) = piece.filter(|_| plain(row)) {
        out.line(Layer::new(Role::Result, &[at(offset, a), at(offset, b)]));
    }
    // つかめる点 2 つ: 真ん中にいちばん近い所（距離だけ）と、その先（角度だけ）
    let slide = |key: &str, value: f64, slope: P3, range: (f64, f64), around: bool| Write::Slide { key: key.into(), value, slope, range, around };
    let arm = 0.6 * sq.half;
    // 点は直線の上を、真ん中を軸に回る: 角度が dθ 増えると、点は (−s sin θ − t cos θ, s cos θ − t sin θ) dθ だけ動く
    let run = [-offset * sin - arm * cos, offset * cos - arm * sin];
    let long = run[0] * run[0] + run[1] * run[1];
    if plain(row) {
        out.line(frame(&sq));
        out.line(Layer::new(Role::Aux, &[at(0.0, 0.0), at(offset, 0.0), BREAK, at(offset, -100.0 * sq.half), at(offset, 100.0 * sq.half)]));
        out.handles.push(InputPoint { at: at(offset, 0.0), write: [slide("pfS", offset, [cos, sin, 0.0], (-gram.reach, gram.reach), false), Write::None, Write::None], within: None });
        out.handles.push(InputPoint { at: at(offset, arm), write: [slide("pfT", degrees.rem_euclid(360.0), [run[0].to_degrees() / long, run[1].to_degrees() / long, 0.0], (0.0, 360.0), true), Write::None, Write::None], within: None });
    }
    // 小窓: 横が角度（度）、縦が距離
    let tall = ends(&gram.data);
    let data = (0..BINS * ANGLES).map(|k| gram.data[(k % ANGLES) * BINS + k / ANGLES] as f32).collect();
    out.images.push(Image { name: "radon", w: ANGLES, h: BINS, rect: [-0.5, 179.5, -gram.reach, gram.reach], range: colors((tall.0.min(0.0), tall.1.max(0.0))), data });
    // この角度の投影
    let xs: Vec<f64> = (0..BINS).map(|k| gram.offset(k)).collect();
    let ys = gram.project(&sq, &taken.values, theta);
    out.graphs.push(MiniSeries { title: format!("角度 {}° の投影（横は距離、縦は直線の上の積分）", num(degrees)), xs, series: vec![Series { name: String::new(), ys }], log: [false; 2], follow: Follow::At(offset) });
    // 文
    let from = if sq.center == [0.0; 2] { "x cos θ + y sin θ = s".to_string() } else { format!("(x − {}) cos θ + (y − {}) sin θ = s", wrap(sq.center[0]), wrap(sq.center[1])) };
    let nothing = if piece.is_none() { "（直線は範囲の外を通っています）" } else { "" };
    out.note(format!("直線 {from}（θ = {}°、s = {}）の上の積分 = {}{nothing}", num(degrees), num(offset), num(total)));
    out.note(range_text(&sq, source, &taken));
    if edge_values(&sq, &taken.values) > JUMP {
        out.note("⚠ 図は範囲の端で切れています。範囲の外の分は、積分に入っていません");
    }
    back(row, &taken, &gram, &key("plane-back"), out);
    Ok(())
}

/// 引き算の相手の数（負なら括弧を付ける）
fn wrap(v: f64) -> String {
    if v < 0.0 { format!("({})", num(v)) } else { num(v) }
}

/// 端のマスの値の大きさの平均（図のいちばん大きい値との割合）
fn edge_values(sq: &Square, f: &[f64]) -> f64 {
    let n = sq.n;
    let top = f.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    let sum: f64 = (0..n).map(|k| f[k].abs() + f[(n - 1) * n + k].abs() + f[k * n].abs() + f[k * n + n - 1].abs()).sum();
    if top > 0.0 { sum / (4 * n) as f64 / top } else { 0.0 }
}

/// 角度の数ごとの、足し戻した図とずれ
struct Backs {
    square: Square,
    /// 角度の数（少ないほうから）と、その図・元の図とのずれ
    steps: Vec<(usize, Vec<f64>, f64)>,
    ends: (f64, f64),
}

fn back(row: &Row, taken: &Taken, gram: &Sinogram, key: &str, out: &mut Scene) {
    let filter = match row.settings.text("pfBack") {
        Some("plain") => Filter::None,
        Some("ramp") => Filter::Ramp,
        Some("hann") => Filter::Hann,
        _ => return,
    };
    let sq = taken.square;
    let backs = once(&timing::digest(&[&key, &filter]), || {
        let group = (sq.n / BACK).max(1);
        let small = Square { n: sq.n / group, ..sq };
        let mut own = vec![0.0; small.n * small.n];
        for (k, v) in taken.values.iter().enumerate() {
            own[k / sq.n / group * small.n + k % sq.n / group] += v / (group * group) as f64;
        }
        let rows = gram.filtered(filter);
        // 等しい間隔の角度は、180 の約数の本数なら、1° ごとの投影から選ぶだけ
        let steps = (1..=ANGLES).filter(|m| ANGLES % m == 0).map(|m| {
            let f = rows.back(&small, ANGLES / m);
            let off = difference(&f, &own);
            (m, f, off)
        });
        Backs { steps: steps.collect(), square: small, ends: ends(&own) }
    });
    let plain = filter == Filter::None;
    let last = backs.steps.len() - 1;
    let full = &backs.steps[last].1;
    // フィルターありは元の図と同じ色の範囲。なしは値の決まりが違う（1/r でぼけた分だけ大きい）ので、全部の角度の図の範囲
    let range = colors(if plain { let (a, b) = ends(full); (a.min(0.0), b.max(0.0)) } else { backs.ends });
    let sq = backs.square;
    if let Some(why) = covers(row) {
        let rect = picture(&sq, full.iter().map(|v| *v as f32).collect()).raster;
        out.images.push(Image { name: "back", w: sq.n, h: sq.n, rect: rect.rect, range, data: rect.data });
        out.note(format!("足し戻した図は小窓に出しています（{why}。角度の数も ▶ で変えられます）"));
    } else {
        out.cells = Some(picture(&sq, full.iter().map(|v| *v as f32).collect()));
        out.cell_style = CellStyle { range: Some(range), over: true, ..Default::default() };
        let texts = backs.steps.iter().map(|(m, _, off)| {
            if plain { format!("角度 {m} 本の投影を、そのまま足し戻した図") } else { format!("角度 {m} 本・元の図とのずれ {}%", num_short(100.0 * off)) }
        });
        out.frames = Some(Frames {
            name: "角度の数".into(),
            times: backs.steps.iter().map(|s| s.0 as f64).collect(),
            at: last,
            tracks: vec![Track { target: Target::Cells, part: Part::Values, data: backs.steps.iter().flat_map(|s| s.1.iter().copied()).collect() }],
            texts: texts.collect(),
        });
    }
    out.note(match filter {
        Filter::None => "投影を、来た向きへそのまま伸ばして足した図（(π/本数) × 合計）。角度をいくら増やしても、元の図を 1/r でぼかしたものになる",
        Filter::Ramp => "投影ごとに周波数 |σ| を掛けてから足し戻した図。角度を増やすと元の図に近づく（ずれは、二乗平均を値の広がりで割ったもの）",
        Filter::Hann => "|σ| に、細かい波を弱めるハン窓を掛けてから足し戻した図。ざらつきが減る代わりに、少しぼける",
    });
}
