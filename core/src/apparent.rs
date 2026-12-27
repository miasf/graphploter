//! 見かけの境界（文書 16 `docs/plan-apparent-contour.md`）。媒介変数 k 個（4 つと、AC6 で 3 つ）の図形 $F: B \to \mathbb R^n$ を、
//! 回転・射影 $P$（遠近法を含む）で 3 次元に写した像 $G(B)$（$G = P \circ F$）の、外側の境界 $\partial G(B)$ を描く。
//!
//! 流れ（指示書の 2.5）:
//! 1. 標本（[`sample`]）: 媒介変数の箱を各辺 N 等分した $(N + 1)^k$ 点で F を計算して覚える（回す前の n 次元の点。
//!    回転が変わっても計算し直さない）。媒介変数 4 つなら、動かしている間（`Quality::fine` でない粗い版）に使う
//!    $N_c = N/2$ の標本も作るときに計算して持つ（AC7。[`coarse_divisions`]。止まったときは N のまま）
//! 2. 塗る（[`splat`]）: 今の回転・射影で標本を 3 次元へ移し、媒介変数の箱を小箱に分けて、小箱ごとに像を平行多面体
//!    （zonotope。中心 c と k 本の生成ベクトル g）で近似する。3 次元の格子点ごとに、どれかの平行多面体に入るかと、
//!    その深さ φ（中が負）を残す
//! 3. 面（[`nets`]）: φ の Surface Nets（`mesh::nets_on_grid`）。どの角度でも閉じた 1 枚の面になる（多重描画が無い）
//! 4. 帯を直す（[`band`]。止まったとき = `Quality::fine`。AC2）: 面の通る目の角の格子点から、像のいちばん近い点
//!    （[`Fitter::nearest`]。2.3）を探す。距離 0 なら中、正なら外で、外の点には (いちばん近い点 q, 外向きの法線 n) を残す
//! 5. 頂点を置く（[`place`]。AC2）: 頂点の目の角の (q, n) の接平面から QEF（`crease::qef`）。向きが 1 つ（なめらかな所）なら
//!    もう一度いちばん近い点で式の上へ、2 つ以上（辺・角）なら QEF の点
//!
//! 計画との違い（0 章に書いた）:
//! - 小箱は標本の 1 目（セル）に固定せず、媒介変数の箱を半分ずつに分けていき、中の標本が全部 1 つの平行多面体（の 1 次式）
//!   から 0.1 目以内に収まった所で止める（[`ACCEPT`]）。線形の写像（正八胞体）なら箱全体が 1 つの平行多面体になる
//! - 1 目のセルには、2 階差分のふくらみ（弧と弦の差 $|\Delta^2|/8$）を向きごとに足して広げる（曲がった像を覆いきるため）
//! - 格子点の外側の値は、塗る段ではなく、中の点のとなりだけで後から求める（[`Painter::outside`]）
//! - 周りまで全部中になった区画（[`Tiles`]）にしか写らない小箱は塗らない（4 次元の小箱は同じ所に何十回も写る）
//! - 値が飛ぶセルの目安は、角どうしの距離ではなく、生成ベクトルがとなりのセルの辺の 4 倍を超えること（[`Painter::jumps`]）
//!
//! 断面（AC4。[`Mode::Section`]）: 標本を回した 4 次元の点 $(q_x, q_y, q_z, q_w)$ にし（遠近法は使わない。D8）、小箱の像を
//! 4 次元の平行多面体 $c + A\lambda$（$\lambda \in [-\frac12, \frac12]^4$）で近似する。超平面 $q_w = c$ で切った切り口は
//! $\lambda = A^{-1}((y, c) - c_4)$ の 4 つの成分の帯の共通部分（3 次元の 4 つの帯。[`section_cut`]）なので、外側の境界と同じ
//! [`Zono`]（帯ごとのずれ `o` を足した）で塗れる。帯・頂点を寄せる段のいちばん近い点は、残差に 4 つ目
//! $\sqrt\omega\,(c - q_w(F(p)))$ を足す（2.3）
//!
//! 媒介変数 3 つ（AC6）: 同じ道を k = 3 で通る（小箱の角 8 個・生成ベクトル 3 本・帯 3 組 = 平行六面体、いちばん近い点の
//! 未知数 3 つ）。折れ返る立体（$(t_1, t_2, t_3^2)$ など）の像の境界は、箱の面の像と、内部のたたみ（$\det DG = 0$）から来る。
//! 断面は立体でなく面なので、塗らずに標本の格子から直に作る（[`sheet`]）。標本の分割 N は [`divisions`]

mod sheet;

use crate::adaptive::HashMap;

use crate::eval::{Program, ProgramSet};
use crate::mesh::{self, Domain, Mesh, View};

/// 媒介変数の数の上限（4 つ。セルの角は 2^k 個、生成ベクトルの組は kC2 個）
const MAXK: usize = 4;
/// 組 (i, j) の数の上限（4C2）
const MAXF: usize = 6;
/// 小箱を 1 つの平行多面体で近似してよい、中の標本のずれの上限（格子の 1 目 h に対して）
const ACCEPT: f64 = 0.1;
/// 格子の 1 辺の目の数の上限（陰関数の細かさは 300 まで選べるが、φ と番号で 1 点 8 バイト。160 で 35 MB）
const MAX_CELLS: usize = 160;
/// 標本の分割 N の範囲（2.6。媒介変数表示の細かさの 1/6 を丸める）
const DIV_RANGE: (usize, usize) = (8, 28);
/// 媒介変数 3 つ（AC6）の N の範囲（細かさの 1/3 を丸める。小箱の番号は u16 なので、上限は小さくてよい）
const DIV_RANGE3: (usize, usize) = (16, 64);
/// 区画（[`Tiles`]）の 1 辺の格子点の数
const TILE: usize = 2;
/// 標本をまとめて計算する点の数
const CHUNK: usize = 8192;
/// 遠近法の隠れた座標の数の上限（超えたら View::apply）
const MAXH: usize = 8;

/// 外側の境界・断面の元。回す前の n 次元の点の標本と、寄せる段（AC2）で使う式
#[derive(Clone)]
pub struct Source {
    /// 媒介変数の数（3 か 4）
    pub k: usize,
    /// 媒介変数の範囲（k 個）
    pub ranges: Vec<(f64, f64)>,
    /// 点の次元 n
    pub dims: usize,
    /// 1 辺の分割 N（点は N + 1 個）
    pub div: usize,
    /// リストの組ごとの式（1 組 = 1 つの図形。組ごとに境界を作ってつなげる）
    pub sets: Vec<Vec<Program>>,
    /// 組ごとに (N+1)^k × n（定義されない点は NaN。番号は t₁ がいちばん速い）
    pub samples: Vec<Vec<f32>>,
    /// 動かしている間（`Quality::fine` でない粗い版。AC7）だけに使う、間引いた標本 (分割 $N_c$, 組ごとの $(N_c+1)^k \times n$)。
    /// [`coarse_divisions`] が決める（媒介変数 4 つで $N_c < N$ のときだけ。ほかは None で `samples` を使う）。
    /// 作るときに一様な $N_c$ の格子でもう 1 度計算して持つ（$N = 25$ は奇数で、1 つおきに取ると最後の目だけ幅が半分になり、
    /// 線形の写像でも添字の 2 階差分が 0 でなくなる。ふくらみ・値の飛びの判定は添字の一様な格子を前提にしている）
    pub coarse: Option<(usize, Vec<Vec<f32>>)>,
}

impl Source {
    /// 描く細かさで使う (分割, 組ごとの標本)。止まったとき（`fine`）はいつも `samples`
    fn level(&self, fine: bool) -> (usize, &[Vec<f32>]) {
        match &self.coarse {
            Some((div, samples)) if !fine => (*div, samples),
            _ => (self.div, &self.samples),
        }
    }
}

impl std::fmt::Debug for Source {
    // 標本（数十万個）は並べない
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Source")
            .field("k", &self.k)
            .field("ranges", &self.ranges)
            .field("dims", &self.dims)
            .field("div", &self.div)
            .field("coarse", &self.coarse.as_ref().map(|c| c.0))
            .field("sets", &self.sets.len())
            .finish()
    }
}

/// 何を描くか
#[derive(Clone, Debug)]
pub enum Mode {
    /// 像の外側の境界
    Outline,
    /// 断面（AC4）: 回した後の隠れた座標 $q_w$（`row`。回す前の点の 1 次式）を `value` に固定した切り口の立体の境界。
    /// `name` は隠れた座標の名前（説明に使う。次元 4 なら w）
    Section { row: crate::mesh::ViewRow, value: f64, name: String },
}

/// 断面の重み ω（2.3。座標の単位で $10^6$）の平方根。いちばん近い点の残差の 4 つ目は $\sqrt\omega\,(c - q_w)$
const SQRT_OMEGA: f64 = 1e3;

/// 細かさ。`cells` = 格子の 1 辺の目の数 M（長い辺）。`fine` で 2.5 の 4・5（寄せる段。AC2）もする
#[derive(Clone, Copy, Debug)]
pub struct Quality {
    pub fine: bool,
    pub cells: usize,
}

/// 作った結果の付けたし
#[derive(Clone, Debug, Default)]
pub struct Report {
    pub triangles: usize,
    /// 像に厚みが無い（格子点が 1 つも像に入らなかった。D9: 標本の面で描く）
    pub flat: bool,
    /// リストの組のうち、像に厚みが無い組の番号（ほかの組に厚みがあっても、その組は標本の面で描く）
    pub flat_sets: Vec<usize>,
    /// 断面が空（AC4）
    pub empty: bool,
    /// 隠れた座標の最小・最大（AC4 の断面の説明）
    pub hidden: Option<(f64, f64)>,
    /// 表示範囲で切れていない（閉じた面）
    pub closed: bool,
    /// 断面が面にならない（媒介変数 3 つ。触れるだけの点・線）
    pub touch: Option<sheet::Touch>,
    /// 断面に立体の所がある（媒介変数 3 つ）。true なら、図形が全部入る
    pub solid: Option<bool>,
}

/// [`mesh::NdShape::apparent`] の中身: 標本・描き方・細かさと、像に厚みが無いときの標本の面の (中の面の分割, 細かさ)
/// （媒介変数 3 つなら今の立体で描き、中の面の分割は使わない）
#[derive(Clone, Debug)]
pub struct Apparent {
    pub source: Source,
    pub mode: Mode,
    pub quality: Quality,
    pub sheets: (usize, usize),
}

/// 媒介変数表示の細かさから、標本の 1 辺の分割 N を決める（2.6）。媒介変数 4 つは 1/6 を 8〜28 に丸める（既定の 150 なら 25。
/// 標本 $26^4$ 点）。3 つ（AC6）は 1/3 を 16〜64 に丸める（既定なら 50。標本 $51^3$ 点で 4 つのときの 1/3 ほど）
pub fn divisions(resolution: usize, k: usize) -> usize {
    let (part, (lo, hi)) = if k <= 3 { (3.0, DIV_RANGE3) } else { (6.0, DIV_RANGE) };
    ((resolution as f64 / part).round() as usize).clamp(lo, hi)
}

/// 動かしている間の標本の分割 $N_c$（AC7。2026-12-10 に利用者が決めた）: 媒介変数 4 つのとき $N/2$（下限 8。既定の $N = 25$ なら
/// 12 で、1 目のセルは $26^4 \to 13^4$ の約 1/16）。$N_c < N$ でなければ None（間引かない）。媒介変数 3 つ（AC6）は今の $N$ で
/// 30 ms に収まっているので間引かない
pub fn coarse_divisions(div: usize, k: usize) -> Option<usize> {
    let c = (div / 2).max(DIV_RANGE.0);
    (k == 4 && c < div).then_some(c)
}

/// 2.5 の 1: 組ごとに $(N+1)^k$ 点で式を計算して覚える（[`mesh::parametric_sheets_nd`] と同じく、変数の列を渡してまとめて計算）。
/// 動かしている間の間引いた標本（[`coarse_divisions`]）も、ここで計算して持つ
pub fn sample(sets: &[Vec<Program>], ranges: &[(f64, f64)], div: usize) -> Source {
    let k = ranges.len();
    assert!((1..=MAXK).contains(&k), "媒介変数は 1〜{MAXK} 個");
    let div = div.max(1);
    let dims = sets.first().map_or(0, |p| p.len());
    let sets_c: Vec<ProgramSet> = sets.iter().map(|progs| ProgramSet::new(progs)).collect();
    let samples = sample_grid(&sets_c, ranges, div, dims);
    let coarse = coarse_divisions(div, k).map(|c| (c, sample_grid(&sets_c, ranges, c, dims)));
    Source { k, ranges: ranges.to_vec(), dims, div, sets: sets.to_vec(), samples, coarse }
}

/// 媒介変数の箱を各辺 `div` 等分した格子の点で、組ごとに式を計算する（番号は t₁ がいちばん速い。端の点を含む）
fn sample_grid(sets_c: &[ProgramSet], ranges: &[(f64, f64)], div: usize, dims: usize) -> Vec<Vec<f32>> {
    let k = ranges.len();
    let n1 = div + 1;
    let count = n1.pow(k as u32);
    // 変数ごとの n1 個の値。点は CHUNK 個ずつ、変数の列を作って計算する（大きな作業領域を作らない）
    let vals: Vec<Vec<f64>> = ranges.iter().map(|&(a, b)| (0..n1).map(|i| a + (b - a) * i as f64 / div as f64).collect()).collect();
    let mut samples: Vec<Vec<f32>> = sets_c.iter().map(|_| Vec::with_capacity(count * dims)).collect();
    let mut cols = vec![vec![0.0; CHUNK]; k];
    let mut out = Vec::with_capacity(CHUNK * dims);
    // 点の番号の、変数ごとの位置（t₁ がいちばん速い）
    let mut idx = [0usize; MAXK];
    let mut start = 0;
    while start < count {
        let len = CHUNK.min(count - start);
        for p in 0..len {
            for c in 0..k {
                cols[c][p] = vals[c][idx[c]];
            }
            let mut c = 0;
            while c < k {
                idx[c] += 1;
                if idx[c] < n1 {
                    break;
                }
                idx[c] = 0;
                c += 1;
            }
        }
        let inputs: Vec<&[f64]> = cols.iter().map(|c| &c[..len]).collect();
        for (set, dst) in sets_c.iter().zip(samples.iter_mut()) {
            out.clear();
            set.eval_points(&inputs, len, &mut out);
            dst.extend(out.iter().map(|&v| v as f32));
        }
        start += len;
    }
    samples
}

/// 外側の境界・断面を作る（組ごとに作ってつなげる）。`q.fine` なら縁を式の上へ寄せる（2.5 の 4・5）
pub fn boundary(src: &Source, mode: &Mode, view: &View, dom: Domain, q: Quality) -> (Mesh, Report) {
    match mode {
        Mode::Outline => outline(src, view, dom, q),
        Mode::Section { row, value, .. } => section(src, row, *value, view, dom, q),
    }
}

/// 断面（AC4）。`report.flat` は「どの組の断面も空（か厚みが無い）」、`report.hidden` は標本の隠れた座標の最小・最大
fn section(src: &Source, row: &crate::mesh::ViewRow, value: f64, view: &View, dom: Domain, q: Quality) -> (Mesh, Report) {
    // 断面は遠近法を使わない（D8: 超平面の中の図形）
    let flat_view = View { rows: view.rows.clone(), center: view.center, ..Default::default() };
    let mut report = Report { flat: true, closed: true, ..Default::default() };
    let mut empty = 0;
    let mut meshes = Vec::new();
    let mut pts = PROJECTED4.with(|b| std::mem::take(&mut *b.borrow_mut()));
    // 動かしている間は間引いた標本（AC7）
    let (div, level) = src.level(q.fine);
    for (set, (samples, progs)) in level.iter().zip(&src.sets).enumerate() {
        project_section_into(samples, src.dims, &flat_view, row, &mut pts);
        let painter = Painter::new(&pts, src.k, div, dom).cut(value);
        if let Some((lo, hi)) = painter.hidden_range() {
            report.hidden = Some(report.hidden.map_or((lo, hi), |(a, b)| (a.min(lo), b.max(hi))));
        }
        // 媒介変数 3 つの断面は面
        if src.k == 3 {
            let cut = sheet::section(src, progs, &pts, row, value, &flat_view, dom);
            report.closed &= cut.closed;
            if cut.solid {
                report.solid = Some(cut.whole && report.solid != Some(false));
            }
            if cut.mesh.indices.is_empty() {
                report.flat_sets.push(set);
                empty += usize::from(cut.empty);
                report.touch = report.touch.or(cut.touch);
            } else {
                report.flat = false;
            }
            meshes.push(cut.mesh);
            continue;
        }
        // 平行多面体の切り口は 4 本の生成ベクトルが要る（媒介変数 4 つのときだけ）
        let made = if src.k == 4 { splat(&painter, dom, q.cells, q.fine) } else { Splat::Flat };
        match made {
            Splat::Grid(mut g) => {
                report.flat = false;
                report.closed &= g.closed;
                if q.fine {
                    let fit = Fitter { set: ProgramSet::new(progs), k: src.k, ranges: &src.ranges, view: &flat_view, cut: Some((row, value)) };
                    let herm = band(&mut g, &painter, &fit, dom);
                    let (mut m, at) = nets(&g, dom);
                    place(&mut m, &at, &g, &herm, &fit, src.div);
                    meshes.push(m);
                } else {
                    meshes.push(nets(&g, dom).0);
                }
            }
            Splat::Outside => report.flat = false,
            Splat::Flat => report.flat_sets.push(set),
        }
    }
    // 間引いた標本で空なら、説明の隠れた座標の範囲は全部の標本から求め直す（動かしている間と止まったときで数を変えない。
    // 空のときは塗らないので、射影し直しの分だけ）
    if report.flat && div != src.div {
        report.hidden = None;
        for samples in &src.samples {
            project_section_into(samples, src.dims, &flat_view, row, &mut pts);
            if let Some((lo, hi)) = Painter::new(&pts, src.k, src.div, dom).hidden_range() {
                report.hidden = Some(report.hidden.map_or((lo, hi), |(a, b)| (a.min(lo), b.max(hi))));
            }
        }
    }
    PROJECTED4.with(|b| *b.borrow_mut() = pts);
    report.empty = report.flat && (src.k != 3 || empty == src.sets.len());
    let mesh = mesh::merge(meshes, false);
    report.triangles = mesh.indices.len() / 3;
    (mesh, report)
}

/// 外側の境界
fn outline(src: &Source, view: &View, dom: Domain, q: Quality) -> (Mesh, Report) {
    let mut report = Report { flat: true, closed: true, ..Default::default() };
    let mut meshes = Vec::new();
    // 射影した標本の置き場は使い回す（▶ の毎コマで 10 MB ほどを取り直すと、ネイティブではページを OS からもらい直す
    // 時間が 1〜2 ms 掛かる）
    let mut pts = PROJECTED.with(|b| std::mem::take(&mut *b.borrow_mut()));
    // 動かしている間は間引いた標本（AC7。縁が間引いた 1 目ほど外へ出る）
    let (div, level) = src.level(q.fine);
    for (set, (samples, progs)) in level.iter().zip(&src.sets).enumerate() {
        project_into(samples, src.dims, view, &mut pts);
        let painter = Painter::new(&pts, src.k, div, dom);
        match splat(&painter, dom, q.cells, q.fine) {
            Splat::Grid(mut g) => {
                report.flat = false;
                report.closed &= g.closed;
                if q.fine {
                    let fit = Fitter { set: ProgramSet::new(progs), k: src.k, ranges: &src.ranges, view, cut: None };
                    let herm = band(&mut g, &painter, &fit, dom);
                    let (mut m, at) = nets(&g, dom);
                    place(&mut m, &at, &g, &herm, &fit, src.div);
                    meshes.push(m);
                } else {
                    meshes.push(nets(&g, dom).0);
                }
            }
            // 表示範囲の外（何も描かない。厚みが無いのではない）
            Splat::Outside => report.flat = false,
            Splat::Flat => report.flat_sets.push(set),
        }
    }
    PROJECTED.with(|b| *b.borrow_mut() = pts);
    let mesh = mesh::merge(meshes, false);
    report.triangles = mesh.indices.len() / 3;
    (mesh, report)
}

thread_local! {
    /// [`boundary`] の、射影した標本の置き場（最後に描いた組の大きさのまま残る。N = 25・媒介変数 4 つで約 11 MB）
    static PROJECTED: std::cell::RefCell<Vec<[f64; 3]>> = const { std::cell::RefCell::new(Vec::new()) };
    /// 断面の、回した 4 次元の標本の置き場（約 15 MB。断面を描いたことがあるときだけ）
    static PROJECTED4: std::cell::RefCell<Vec<[f64; 4]>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// [`mesh::project`] から呼ぶ: 外側の境界のメッシュ。説明に足す文を `note` に入れる。
/// 像に厚みが無ければ、標本の面で描く（D9）
pub fn project(a: &Apparent, view: &View, dom: Domain) -> Mesh {
    project_closed(a, view, dom).0
}

/// [`project`] と同じで、閉じた面か（表示範囲で切れていない・標本の面を混ぜていない）も返す（AC3。結果の `solid` に使う）
pub fn project_closed(a: &Apparent, view: &View, dom: Domain) -> (Mesh, bool) {
    crate::clip_region::note_missed();
    let (m, report) = boundary(&a.source, &a.mode, view, dom, a.quality);
    if let Mode::Section { value, name, .. } = &a.mode {
        // 断面: 空なら何も描かず、説明に w の範囲（D9）。厚みの無い組は描かない（標本の面に戻さない）
        let mut m = m;
        let c = number(*value);
        if report.flat {
            m.note = match report.hidden {
                // 端は標本の格子から取った値なので、少しだけ外でも空とは言わない（w = 1 で 1 点に触れる球面）
                _ if report.touch.is_some() => {
                    let place = |p: &[f64; 3]| format!("({}, {}, {})", number(p[0]), number(p[1]), number(p[2]));
                    let what = match report.touch.as_ref().expect("触れる所") {
                        _ if a.source.sets.len() > 1 => "点か線だけ".to_string(),
                        sheet::Touch::Point(p) => format!(" 1 点 {} だけ", place(p)),
                        sheet::Touch::Segment(p, q) => format!("線分 {}–{} だけ", place(p), place(q)),
                        sheet::Touch::Lines => "線だけ".to_string(),
                        sheet::Touch::Dots(n) => format!("点か線だけ（見つけた点は {n} 個）"),
                    };
                    match report.hidden {
                        Some((lo, hi)) if lo < hi => format!("（{name} = {c} の断面は{what}。この図形の {name} は {}〜{}）", number(lo), number(hi)),
                        _ => format!("（{name} = {c} の断面は{what}）"),
                    }
                }
                Some((lo, hi)) if a.source.k == 3 && !report.empty && (value - value.clamp(lo, hi)).abs() <= 5e-3 * (hi - lo) => {
                    format!("（{name} = {c} の断面は、表示範囲の外です。この図形の {name} は {}〜{}）", number(lo), number(hi))
                }
                Some((lo, hi)) if a.source.k != 3 && lo <= *value && *value <= hi => {
                    format!("（{name} = {c} の断面に厚みがありません。この図形の {name} は {}〜{}）", number(lo), number(hi))
                }
                Some((lo, hi)) => format!("（{name} = {c} の断面は空です。この図形の {name} は {}〜{}）", number(lo), number(hi)),
                None => format!("（{name} = {c} の断面は空です）"),
            };
            return (m, false);
        }
        let solid = match report.solid {
            Some(true) => "・図形が全部入る",
            Some(false) => "・厚みのある所を含む",
            None => "",
        };
        m.note = format!("（{name} = {c}{solid}・三角形 {} 個）", report.triangles);
        return (m, report.closed && report.triangles > 0 && report.flat_sets.is_empty());
    }
    let (layers, resolution) = a.sheets;
    // 像に厚みが無い組の描き方: 媒介変数 4 つは標本の面、3 つ（AC6）は今の立体（範囲の直方体の 6 つの面の像。`build` の
    // `P::Volume` と同じ細かさ）
    let r = &a.source.ranges;
    let sheets = |sets: &[Vec<Program>]| {
        let shape = if a.source.k == 3 {
            mesh::parametric_solid_nd(sets, [r[0], r[1], r[2]], (resolution * 2 / 3).max(2))
        } else {
            mesh::parametric_sheets_nd(sets, r, layers, resolution)
        };
        mesh::project(&shape, view, dom)
    };
    if report.flat {
        let mut m = sheets(&a.source.sets);
        m.note = "（像に厚みがないので、標本の面で描いています）".into();
        return (m, false);
    }
    if report.flat_sets.is_empty() {
        let mut m = m;
        m.note = format!("（三角形 {} 個）", report.triangles);
        let closed = report.closed && report.triangles > 0;
        return (m, closed);
    }
    // 厚みの無い組だけ標本の面で描き、ほかの組の境界とつなげる
    let flat: Vec<Vec<Program>> = report.flat_sets.iter().map(|&i| a.source.sets[i].clone()).collect();
    let mut m = mesh::merge(vec![m, sheets(&flat)], false);
    m.note = format!("（三角形 {} 個。像に厚みがない {} 組は標本の面で描いています）", report.triangles, report.flat_sets.len());
    (m, false)
}

/// 標本を今の回転・射影で 3 次元へ（視点の後ろ・定義されない点は NaN）。値は `View::apply` と同じ（同じ順に足す）
#[cfg(test)]
fn project_samples(samples: &[f32], dims: usize, view: &View) -> Vec<[f64; 3]> {
    let mut out = Vec::new();
    project_into(samples, dims, view, &mut out);
    out
}

/// [`project_samples`] を `out` に（中身は入れ替える）
fn project_into(samples: &[f32], dims: usize, view: &View, out: &mut Vec<[f64; 3]>) {
    out.clear();
    let dims = dims.max(1);
    let slow = |out: &mut Vec<[f64; 3]>| {
        let mut p = vec![0.0; dims];
        out.extend(samples.chunks_exact(dims).map(|s| {
            for (d, &v) in p.iter_mut().zip(s) {
                *d = f64::from(v);
            }
            view.apply(&p)
        }));
    };
    if view.hidden.len() > MAXH {
        return slow(out);
    }
    match dims {
        1 => project_fixed::<1>(samples, view, out),
        2 => project_fixed::<2>(samples, view, out),
        3 => project_fixed::<3>(samples, view, out),
        4 => project_fixed::<4>(samples, view, out),
        5 => project_fixed::<5>(samples, view, out),
        6 => project_fixed::<6>(samples, view, out),
        7 => project_fixed::<7>(samples, view, out),
        8 => project_fixed::<8>(samples, view, out),
        _ => slow(out),
    }
}

/// [`project_samples`] の、点の次元が D のとき（行を固定の大きさの表にして、`View::apply` と同じ式で）
fn project_fixed<const D: usize>(samples: &[f32], view: &View, out: &mut Vec<[f64; 3]>) {
    let fixed = |(c0, cs): &crate::mesh::ViewRow| {
        let mut r = [0.0; D];
        for (d, &c) in r.iter_mut().zip(cs) {
            *d = c;
        }
        (*c0, r)
    };
    let row = |(c0, cs): &(f64, [f64; D]), p: &[f64; D]| c0 + (0..D).map(|k| cs[k] * p[k]).sum::<f64>();
    let rows = view.rows.each_ref().map(fixed);
    // 遠近法: 隠れた座標の行とその中心の値
    let mut hidden = [((0.0, [0.0; D]), 0.0); MAXH];
    for (h, (r, c)) in hidden.iter_mut().zip(&view.hidden) {
        *h = (fixed(r), *c);
    }
    let hidden = &hidden[..view.hidden.len()];
    let (dist, center) = (view.dist, view.center);
    out.extend(samples.chunks_exact(D).map(|s| {
        let p: [f64; D] = std::array::from_fn(|d| f64::from(s[d]));
        let q = rows.each_ref().map(|r| row(r, &p));
        if hidden.is_empty() {
            return q;
        }
        let mut scale = 1.0;
        for (r, c) in hidden {
            let depth = dist - (row(r, &p) - c);
            if depth < dist * 0.05 {
                return [f64::NAN; 3];
            }
            scale *= dist / depth;
        }
        [0, 1, 2].map(|a| center[a] + (q[a] - center[a]) * scale)
    }));
}

/// 断面の標本: 回した 4 次元の点 (q_x, q_y, q_z, q_w)（`view` は遠近法なし。q_w は `row`）。値は [`Fitter::eval`] と同じ式
fn project_section_into(samples: &[f32], dims: usize, view: &View, row: &crate::mesh::ViewRow, out: &mut Vec<[f64; 4]>) {
    out.clear();
    let dims = dims.max(1);
    if dims == 4 {
        let fixed = |(c0, cs): &crate::mesh::ViewRow| {
            let mut r = [0.0; 4];
            for (d, &c) in r.iter_mut().zip(cs) {
                *d = c;
            }
            (*c0, r)
        };
        let rows = [fixed(&view.rows[0]), fixed(&view.rows[1]), fixed(&view.rows[2]), fixed(row)];
        out.extend(samples.chunks_exact(4).map(|s| {
            let p: [f64; 4] = std::array::from_fn(|d| f64::from(s[d]));
            rows.each_ref().map(|(c0, cs)| c0 + (0..4).map(|k| cs[k] * p[k]).sum::<f64>())
        }));
        return;
    }
    let mut p = vec![0.0; dims];
    out.extend(samples.chunks_exact(dims).map(|s| {
        for (d, &v) in p.iter_mut().zip(s) {
            *d = f64::from(v);
        }
        let q = view.apply(&p);
        [q[0], q[1], q[2], row_at(row, &p)]
    }));
}

/// 1 次式の行の値（`View::apply` と同じ順に足す）
fn row_at((c0, cs): &crate::mesh::ViewRow, p: &[f64]) -> f64 {
    c0 + cs.iter().zip(p).map(|(c, x)| c * x).sum::<f64>()
}

/// 説明に書く数（小数 3 桁まで。末尾の 0 は書かない。負は −）
fn number(v: f64) -> String {
    let s = format!("{:.3}", v);
    let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s };
    match s.as_str() {
        "-0" => "0".into(),
        _ => s.replace('-', "−"),
    }
}

// ---------------------------------------------------------------------------------------------
// 平行多面体（zonotope）

/// 中心 c と生成ベクトル g₁…g_k の平行多面体 $\{c + \sum_l \lambda_l g_l \mid \lambda \in [-\frac12, \frac12]^k\}$ を、
/// 向き $\hat n_{ij} = g_i \times g_j / |g_i \times g_j|$ の帯 $|\hat n \cdot (y - c)| \le b$ の共通部分で表したもの。
/// $b = \frac12\sum_l |\hat n \cdot g_l|$（その向きの支持関数）に、曲がり e と丸めの余裕を足して広げてある。
/// 帯の幅が支持関数なので、どの向きの帯も平行多面体を含む（ほぼ平行な組の向きが誤差で揺れても、削りはしない）
#[derive(Clone, Copy, Debug)]
struct Zono {
    c: [f64; 3],
    n: [[f64; 3]; MAXF],
    b: [f64; MAXF],
    /// 帯の中心のずれ（帯は $|\hat n \cdot (y - c) - o| \le b$。外側の境界は 0。断面の切り口は 4 つの帯の中心が 1 点に集まらない）
    o: [f64; MAXF],
    nf: usize,
    /// 外接箱の半分の幅（広げた分を含む）
    ext: [f64; 3],
}

impl Zono {
    /// `e` は広げる量（向きによらない）、`more(n̂)` は向きごとに足す量（曲がりのふくらみ）。
    /// 生成ベクトルが 3 次元を張らない（像が平ら）なら None
    fn new(c: [f64; 3], g: &[[f64; 3]], e: f64, more: impl Fn([f64; 3]) -> f64) -> Option<Zono> {
        let ext = Zono::extent(g, e, &more);
        Zono::with_extent(c, g, e, &more, ext)
    }

    /// 外接箱の半分の幅（広げた分を含む）。帯の向きを求める前に、塗る範囲を見るため
    fn extent(g: &[[f64; 3]], e: f64, more: &impl Fn([f64; 3]) -> f64) -> [f64; 3] {
        std::array::from_fn(|a| {
            let w = 0.5 * g.iter().map(|q| q[a].abs()).sum::<f64>();
            let mut axis = [0.0; 3];
            axis[a] = 1.0;
            w + e + more(axis)
        })
    }

    /// [`Zono::new`] の、外接箱の半分の幅 `ext`（[`Zono::extent`]）を求めてあるとき
    fn with_extent(c: [f64; 3], g: &[[f64; 3]], e: f64, more: &impl Fn([f64; 3]) -> f64, ext: [f64; 3]) -> Option<Zono> {
        let len = |v: [f64; 3]| dot(v, v).sqrt();
        // 生成ベクトルの長さ（組ごとに計算し直さない）
        let mut lg = [0.0; MAXK];
        for (l, &v) in lg.iter_mut().zip(g) {
            *l = len(v);
        }
        let gmax = lg[..g.len()].iter().fold(0.0, |a: f64, &b| a.max(b));
        if !(gmax > 0.0) {
            return None;
        }
        let mut z = Zono { c, n: [[0.0; 3]; MAXF], b: [0.0; MAXF], o: [0.0; MAXF], nf: 0, ext };
        // 帯の幅の最小（e を足す前）。0 に近ければ平ら
        let mut thin = f64::INFINITY;
        for i in 0..g.len() {
            for j in i + 1..g.len() {
                let v = cross(g[i], g[j]);
                let l = len(v);
                if !(l > 1e-12 * lg[i] * lg[j]) {
                    continue;
                }
                let n = v.map(|x| x / l);
                let w = 0.5 * g.iter().map(|&q| dot(n, q).abs()).sum::<f64>();
                thin = thin.min(w);
                z.n[z.nf] = n;
                z.b[z.nf] = w + e + more(n);
                z.nf += 1;
            }
        }
        if z.nf == 0 || !(thin > 1e-6 * gmax) {
            return None;
        }
        Some(z)
    }

    /// 帯ごとの余り $b - |\hat n \cdot (y - c)|$ の最小。正なら中で、値は平行多面体（広げたもの）の面までの距離
    fn slack(&self, y: [f64; 3]) -> f64 {
        let d = sub(y, self.c);
        (0..self.nf).map(|k| self.b[k] - (dot(self.n[k], d) - self.o[k]).abs()).fold(f64::INFINITY, f64::min)
    }

    /// 外接箱の余り（外接箱の外なら負）
    fn box_slack(&self, y: [f64; 3]) -> f64 {
        (0..3).map(|a| self.ext[a] - (y[a] - self.c[a]).abs()).fold(f64::INFINITY, f64::min)
    }
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn finite3(p: [f64; 3]) -> bool {
    p[0].is_finite() && p[1].is_finite() && p[2].is_finite()
}

/// [`dot`] の D 次元（D = 3 なら同じ順に足す）
fn dotn<const D: usize>(a: [f64; D], b: [f64; D]) -> f64 {
    let mut s = a[0] * b[0];
    for i in 1..D {
        s += a[i] * b[i];
    }
    s
}

fn subn<const D: usize>(a: [f64; D], b: [f64; D]) -> [f64; D] {
    std::array::from_fn(|i| a[i] - b[i])
}

fn finiten<const D: usize>(p: [f64; D]) -> bool {
    p.iter().all(|v| v.is_finite())
}

/// 先頭の 3 成分（表示する 3 つの座標）
fn xyz<const D: usize>(p: [f64; D]) -> [f64; 3] {
    [p[0], p[1], p[2]]
}

/// D 次元の点を E 次元に（足りない成分は 0）
fn widen<const D: usize, const E: usize>(p: [f64; D]) -> [f64; E] {
    std::array::from_fn(|a| if a < D { p[a] } else { 0.0 })
}

/// 4 × 4 の逆行列と行列式（部分ピボットのガウスの消去法。特異なら None）
fn invert4(a: [[f64; 4]; 4]) -> Option<([[f64; 4]; 4], f64)> {
    let mut m = a;
    let mut inv = [[0.0; 4]; 4];
    for (i, row) in inv.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    let mut det = 1.0;
    for col in 0..4 {
        let piv = (col..4).max_by(|&i, &j| m[i][col].abs().total_cmp(&m[j][col].abs()))?;
        if !(m[piv][col].abs() > 0.0) {
            return None;
        }
        if piv != col {
            m.swap(col, piv);
            inv.swap(col, piv);
            det = -det;
        }
        let p = m[col][col];
        det *= p;
        for c in 0..4 {
            m[col][c] /= p;
            inv[col][c] /= p;
        }
        for r in 0..4 {
            if r == col {
                continue;
            }
            let f = m[r][col];
            if f == 0.0 {
                continue;
            }
            for c in 0..4 {
                m[r][c] -= f * m[col][c];
                inv[r][c] -= f * inv[col][c];
            }
        }
    }
    inv.iter().flatten().all(|v| v.is_finite()).then_some((inv, det))
}

/// 断面（AC4）の 1 つの小箱の切り口: 4 次元の平行多面体 $\{c + A\lambda \mid |\lambda_i| \le H_i\}$（A の列は生成ベクトル g、
/// $H_i = \frac12 + \varepsilon_i \lVert B_i\rVert$ は帯 i を 4 次元の距離 $\varepsilon_i = e + \sum_l |\hat N_i \cdot \beta_l|$ だけ広げたもの。
/// $B = A^{-1}$、$\hat N_i = B_i / \lVert B_i\rVert$、β はふくらみ）を超平面 $q_w = v$ で切ったもの。
/// $\lambda = B((y, v) - c)$ の成分は y の 1 次式なので、切り口は 3 次元の 4 つの帯の共通部分で、[`Zono`]（帯ごとのずれ o 付き）になる。
/// 外接箱は、超平面と平行多面体の辺（32 本）の交わり（切り口の頂点）から求め、`clamp`（角の外接箱を広げたもの）に収める。
/// 行列が特異に近い小箱（極座標の中心など。$|\det A| < 10^{-12} \prod_l |g_l|$）・切り口が空なら None。
/// 返す数は、帯を広げた分の 3 次元の幅の最大の 2 倍（[`Models::trust`] と同じ意味。帯の値がこれより深ければ確かに中）
fn section_cut(c: [f64; 4], g: &[[f64; 4]; MAXK], e: f64, bulge: &[[f64; 4]; MAXK], v: f64, clamp: ([f64; 3], [f64; 3])) -> Option<(Zono, f64)> {
    let mut a = [[0.0; 4]; 4];
    for (r, row) in a.iter_mut().enumerate() {
        for (l, x) in row.iter_mut().enumerate() {
            *x = g[l][r];
        }
    }
    let scale: f64 = g.iter().map(|q| dotn(*q, *q).sqrt()).product();
    let (inv, det) = invert4(a)?;
    if !(det.abs() > 1e-12 * scale) {
        return None;
    }
    let mut half = [0.0; 4];
    let mut norm = [0.0; 4];
    for i in 0..4 {
        let bi = inv[i];
        let nb = dotn(bi, bi).sqrt();
        let unit = bi.map(|x| x / nb);
        let grow = e + bulge.iter().map(|q| dotn(unit, *q).abs()).sum::<f64>();
        half[i] = 0.5 + grow * nb;
        norm[i] = nb;
    }
    let dw = v - c[3];
    // 超平面が広げた平行多面体の w の範囲に入らなければ空（安い判定を先に）
    if !(dw.abs() <= (0..4).map(|l| a[3][l].abs() * half[l]).sum::<f64>()) {
        return None;
    }
    // 切り口の頂点: 辺（成分 i だけ動かし、ほかは ±H）と超平面の交わり
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for i in 0..4 {
        if a[3][i] == 0.0 {
            continue;
        }
        for signs in 0..8u32 {
            let mut lam = [0.0; 4];
            let mut rest = dw;
            let mut bit = 0;
            for j in 0..4 {
                if j == i {
                    continue;
                }
                lam[j] = if signs >> bit & 1 == 1 { half[j] } else { -half[j] };
                bit += 1;
                rest -= a[3][j] * lam[j];
            }
            let li = rest / a[3][i];
            if !(li.abs() <= half[i]) {
                continue;
            }
            lam[i] = li;
            for r in 0..3 {
                let p = c[r] + (0..4).map(|l| a[r][l] * lam[l]).sum::<f64>();
                lo[r] = lo[r].min(p);
                hi[r] = hi[r].max(p);
            }
        }
    }
    for r in 0..3 {
        lo[r] = lo[r].max(clamp.0[r]);
        hi[r] = hi[r].min(clamp.1[r]);
        if !(lo[r] <= hi[r]) {
            return None;
        }
    }
    let center: [f64; 3] = std::array::from_fn(|r| 0.5 * (lo[r] + hi[r]));
    let ext: [f64; 3] = std::array::from_fn(|r| 0.5 * (hi[r] - lo[r]));
    let mut z = Zono { c: center, n: [[0.0; 3]; MAXF], b: [0.0; MAXF], o: [0.0; MAXF], nf: 0, ext };
    let shift = sub(center, xyz(c));
    let mut trust: f64 = 0.0;
    for i in 0..4 {
        // λ_i = a_i · (y − center) + κ_i
        let ai = xyz(inv[i]);
        let kappa = inv[i][3] * dw + dot(ai, shift);
        let la = dot(ai, ai).sqrt();
        if !(la > 1e-9 * norm[i]) {
            // 帯の向きがほとんど w だけ: 切り口の中で λ_i はほぼ一定
            if kappa.abs() > half[i] {
                return None;
            }
            continue;
        }
        z.n[z.nf] = ai.map(|x| x / la);
        z.o[z.nf] = -kappa / la;
        z.b[z.nf] = half[i] / la;
        trust = trust.max((half[i] - 0.5) / la);
        z.nf += 1;
    }
    (z.nf > 0).then_some((z, 2.0 * trust))
}

// ---------------------------------------------------------------------------------------------
// 2.5 の 2: 塗る

/// 媒介変数の小箱（標本の番号で lo〜hi。使わない向きは lo = hi = 0）
#[derive(Clone, Copy, Debug)]
struct Block {
    lo: [u16; MAXK],
    hi: [u16; MAXK],
    /// 中の標本の、平行多面体（の 1 次式）からのずれの最大
    e: f64,
}

/// 像の格子。φ は中が負（陰関数の F < 0 と同じ向き）で、中の点は平行多面体の面までの距離、外の点は
/// （中の点のとなりなら）いちばん近い平行多面体の面からはみ出した量。どれにも近くない点は +2h
pub(crate) struct Grid {
    /// 各向きの目の数（格子点は m + 1 個）
    m: [usize; 3],
    /// 格子の原点（格子点 0 の位置）と 1 目の大きさ
    lo: [f64; 3],
    h: f64,
    phi: Vec<f32>,
    /// いちばん深く入った小箱の番号（`blocks` の添字。無ければ u32::MAX）。AC2 のいちばん近い点の出発点に使う。
    /// 周りまで全部中の点（[`Tiles`] の決まった区画）では、いちばん深いとは限らない（その点を覆う小箱ではある）
    cell: Vec<u32>,
    blocks: Vec<Block>,
    /// 表示範囲で切れていない
    closed: bool,
}

impl Grid {
    fn at(&self, i: usize, j: usize, l: usize) -> usize {
        i + (self.m[0] + 1) * (j + (self.m[1] + 1) * l)
    }

    /// 格子点の番号から (i, j, l)
    fn coords(&self, at: usize) -> [usize; 3] {
        let (sx, sy) = (self.m[0] + 1, self.m[1] + 1);
        [at % sx, at / sx % sy, at / (sx * sy)]
    }

    /// 格子の座標（目の単位。小数も可）から空間の座標
    fn world(&self, p: [f64; 3]) -> [f64; 3] {
        std::array::from_fn(|a| self.lo[a] + p[a] * self.h)
    }

    /// 格子点の空間の座標
    fn point(&self, at: usize) -> [f64; 3] {
        self.world(self.coords(at).map(|v| v as f64))
    }

    /// 平行多面体の外接箱の中の格子点の番号の範囲（両端を含む。[`paint_inside`] が塗りうる点の全部。無ければ None）
    fn span(&self, z: &Zono) -> Option<([usize; 3], [usize; 3])> {
        self.span_of(z.c, z.ext)
    }

    /// 中心 c・半分の幅 ext の箱の中の格子点の番号の範囲（[`Grid::span`]）
    fn span_of(&self, c: [f64; 3], ext: [f64; 3]) -> Option<([usize; 3], [usize; 3])> {
        let mut ilo = [0usize; 3];
        let mut ihi = [0usize; 3];
        for a in 0..3 {
            let l = ((c[a] - ext[a] - self.lo[a]) / self.h).ceil().max(0.0);
            let u = ((c[a] + ext[a] - self.lo[a]) / self.h).floor().min(self.m[a] as f64);
            if !(l <= u) {
                return None;
            }
            ilo[a] = l as usize;
            ihi[a] = u as usize;
        }
        Some((ilo, ihi))
    }
}

enum Splat {
    Grid(Grid),
    /// 像（厚みのある所）が表示範囲の外
    Outside,
    /// 像に厚みが無い（定義される点が無いときも）
    Flat,
}

/// 格子点を TILE × TILE × TILE ずつにまとめた区画。区画の点が全部中なら「中の区画」、区画の点の 6 方向のとなりも全部中
/// なら「決まった」区画。決まった区画の点は、どの「符号の変わる辺」の端にもならない（中は増えるだけなので、この後もならない）。
/// Surface Nets が値を使うのはその端の点だけ（交わる位置の補間と、あいまいな面の鞍点。どちらも符号の変わる辺の端）なので、
/// 値がどうなっても面は変わらない。そこだけに写る小箱は塗らずに飛ばし、塗る小箱でも決まった区画の点は塗らない
/// （4 次元の小箱は、像の同じ所に何十回も重なって写るため）。
/// TILE = 2 なので、区画の点のとなりは、区画の 8 点と、面でとなり合う 6 区画の、こちらに面した層の 4 点ずつ（合わせて 32 点）
struct Tiles {
    n: [usize; 3],
    /// 区画の点の数と、そのうち中の点の数
    need: Vec<u16>,
    have: Vec<u16>,
    /// 区画の状態（[`FULL`]・[`SETTLED`]。点が中になるにつれて上がるだけ）
    state: Vec<u8>,
    /// 区画の点と、面でとなり合う区画のこちらに面した層の点のうち、中の点の数（[`AROUND`] になったら決まった区画）
    around: Vec<u8>,
}

/// 区画の点が全部中
const FULL: u8 = 1;
/// 区画の点と、その 6 方向のとなりが全部中
const SETTLED: u8 = 2;
/// 決まった区画の、区画の点と、面でとなり合う区画のこちらに面した層の点の数（2³ + 6 × 2²）
const AROUND: u8 = 32;
const _: () = assert!(TILE == 2, "Tiles::add と AROUND は TILE = 2 のときの数え方");

impl Tiles {
    fn new(m: [usize; 3]) -> Tiles {
        let pts = m.map(|v| v + 1);
        let n = pts.map(|p| p.div_ceil(TILE));
        let size = |a: usize, t: usize| (pts[a] - t * TILE).min(TILE);
        let mut need = Vec::with_capacity(n[0] * n[1] * n[2]);
        for tl in 0..n[2] {
            for tj in 0..n[1] {
                for ti in 0..n[0] {
                    need.push((size(0, ti) * size(1, tj) * size(2, tl)) as u16);
                }
            }
        }
        let count = need.len();
        // 格子の端の点を含む区画は決まらない（端の点はとなりが 6 つそろわない。端は像の外の余白）。数え始めを下げて、
        // AROUND に届かないようにする
        let mut around = vec![0u8; count];
        for tl in 0..n[2] {
            for tj in 0..n[1] {
                for ti in 0..n[0] {
                    let t = [ti, tj, tl];
                    if (0..3).any(|a| t[a] == 0 || (t[a] + 1) * TILE >= pts[a]) {
                        around[ti + n[0] * (tj + n[1] * tl)] = u8::MAX - AROUND;
                    }
                }
            }
        }
        Tiles { n, need, have: vec![0; count], state: vec![0; count], around }
    }

    fn id(&self, t: [usize; 3]) -> usize {
        t[0] + self.n[0] * (t[1] + self.n[1] * t[2])
    }

    /// 格子点の行 (j, l) の、区画 0 の番号（区画 ti は、これに ti を足したもの）
    fn row(&self, j: usize, l: usize) -> usize {
        self.id([0, j / TILE, l / TILE])
    }

    /// 格子点 (i, j, l) が中になった
    fn add(&mut self, i: usize, j: usize, l: usize) {
        let p = [i, j, l];
        let t = p.map(|v| v / TILE);
        let id = self.id(t);
        self.have[id] += 1;
        if self.have[id] == self.need[id] {
            self.state[id] = self.state[id].max(FULL);
        }
        // 自分の区画と、点が面している 3 つのとなりの区画（向きごとに、区画の下の層の点なら下の区画、上の層なら上の区画）
        // の数を足す（格子の端の区画は決まらないので、格子の外の区画は無い）
        let mut bump = |nb: usize| {
            self.around[nb] = self.around[nb].saturating_add(1);
            if self.around[nb] == AROUND {
                self.state[nb] = SETTLED;
            }
        };
        bump(id);
        let step = [1, self.n[0], self.n[0] * self.n[1]];
        for a in 0..3 {
            if p[a] % TILE == 0 {
                if t[a] > 0 {
                    bump(id - step[a]);
                }
            } else if t[a] + 1 < self.n[a] {
                bump(id + step[a]);
            }
        }
    }

    /// 格子点の番号の範囲 lo〜hi（両端を含む）を塗らずに飛ばしてよいか: `full_only` なら全部中の区画の中、
    /// そうでなければ全部決まった区画の中
    fn skip(&self, lo: [usize; 3], hi: [usize; 3], full_only: bool) -> bool {
        let want = if full_only { FULL } else { SETTLED };
        let (tlo, thi) = (lo.map(|v| v / TILE), hi.map(|v| v / TILE));
        for tl in tlo[2]..=thi[2] {
            for tj in tlo[1]..=thi[1] {
                let row = self.id([0, tj, tl]);
                if self.state[row + tlo[0]..=row + thi[0]].iter().any(|&s| s < want) {
                    return false;
                }
            }
        }
        true
    }
}

/// 小箱の 2^k 個の角（D 次元の点）
type Corners<const D: usize> = [[f64; D]; 1 << MAXK];

/// 標本の並び（t₁ がいちばん速い）と、小箱の角・平行多面体を作る道具。点は D 次元（外側の境界は射影した 3 次元、
/// 断面は回した 4 次元 (q_x, q_y, q_z, q_w)）
struct Painter<'a, const D: usize> {
    pts: &'a [[f64; D]],
    k: usize,
    div: usize,
    stride: [usize; MAXK],
    /// 1 目のセルの 2^k 個の角の、番号のずれ（角の番号 mask のビット i が向き i の上の端）
    corner_off: [usize; 1 << MAXK],
    /// 値が飛ぶ所の目安（表示範囲の対角線の 2 %。`param_jumps` と同じ）
    jump: f64,
    /// 断面の値（D = 4 のとき。超平面 q_w = cut で切る）
    cut: f64,
}

impl<'a, const D: usize> Painter<'a, D> {
    fn new(pts: &'a [[f64; D]], k: usize, div: usize, dom: Domain) -> Painter<'a, D> {
        let n1 = div + 1;
        let diag = (0..3).map(|a| (dom.hi[a] - dom.lo[a]).powi(2)).sum::<f64>().sqrt();
        let stride: [usize; MAXK] = std::array::from_fn(|i| if i < k { n1.pow(i as u32) } else { 0 });
        let corner_off = std::array::from_fn(|mask| (0..k).filter(|&i| mask >> i & 1 == 1).map(|i| stride[i]).sum());
        Painter { pts, k, div, stride, corner_off, jump: 0.02 * diag, cut: f64::NAN }
    }

    /// 断面の値を決める（D = 4）
    fn cut(self, v: f64) -> Painter<'a, D> {
        Painter { cut: v, ..self }
    }
}

impl<const D: usize> Painter<'_, D> {
    /// 断面か（点が 4 次元で、4 つ目が隠れた座標 q_w）
    const SECTION: bool = D == 4;

    fn index(&self, s: [usize; MAXK]) -> usize {
        (0..self.k).map(|i| s[i] * self.stride[i]).sum()
    }

    fn point(&self, s: [usize; MAXK]) -> [f64; D] {
        self.pts[self.index(s)]
    }

    fn is_leaf(&self, b: &Block) -> bool {
        (0..self.k).all(|i| b.hi[i] - b.lo[i] <= 1)
    }

    /// 小箱の 2^k 個の角（NaN があれば None）
    fn corners(&self, b: &Block) -> Option<Corners<D>> {
        let nc = 1usize << self.k;
        let mut out = [[0.0; D]; 1 << MAXK];
        if self.is_leaf(b) {
            let base = self.index(b.lo.map(usize::from));
            for (slot, off) in out.iter_mut().zip(&self.corner_off).take(nc) {
                let p = self.pts[base + off];
                if !finiten(p) {
                    return None;
                }
                *slot = p;
            }
            return Some(out);
        }
        for (mask, slot) in out.iter_mut().enumerate().take(nc) {
            let s: [usize; MAXK] = std::array::from_fn(|i| usize::from(if i < self.k && mask >> i & 1 == 1 { b.hi[i] } else { b.lo[i] }));
            let p = self.point(s);
            if !finiten(p) {
                return None;
            }
            *slot = p;
        }
        Some(out)
    }

    /// 角から、中心（角の平均）と生成ベクトル（向きごとに、その向きの辺 2^(k−1) 本の平均）
    fn fit(&self, corner: &Corners<D>) -> ([f64; D], [[f64; D]; MAXK]) {
        match self.k {
            1 => fit_k::<1, D>(corner),
            2 => fit_k::<2, D>(corner),
            3 => fit_k::<3, D>(corner),
            _ => fit_k::<4, D>(corner),
        }
    }

    /// 角の、1 次式 $c + \sum_i (\pm\frac12) g_i$ からのずれの最大（1 目のセル）
    fn corner_deviation(&self, corner: &Corners<D>, c: [f64; D], g: &[[f64; D]; MAXK]) -> f64 {
        match self.k {
            1 => corner_deviation_k::<1, D>(corner, c, g),
            2 => corner_deviation_k::<2, D>(corner, c, g),
            3 => corner_deviation_k::<3, D>(corner, c, g),
            _ => corner_deviation_k::<4, D>(corner, c, g),
        }
    }

    /// 標本の隠れた座標 q_w（D = 4）の最小・最大（断面が空のときの説明。D9）。標本の最大・最小の点で、向きごとに
    /// となりの 2 点と放物線を合わせて、標本の間の山・谷を足す（デュオシリンダーの w = t₄ sin t₂ の 1 は標本の間にある）
    fn hidden_range(&self) -> Option<(f64, f64)> {
        if !Self::SECTION {
            return None;
        }
        let w = |at: usize| self.pts[at][D - 1];
        let (mut lo, mut hi) = ((usize::MAX, f64::INFINITY), (usize::MAX, f64::NEG_INFINITY));
        for at in 0..self.pts.len() {
            let v = w(at);
            if v.is_finite() {
                if v < lo.1 {
                    lo = (at, v);
                }
                if v > hi.1 {
                    hi = (at, v);
                }
            }
        }
        if lo.0 == usize::MAX {
            return None;
        }
        let n1 = self.div + 1;
        // 頂点の値（上に凸なら山、下に凸なら谷の高さ）を足す
        let refine = |(at, b): (usize, f64), up: bool| {
            let mut out = b;
            for i in 0..self.k {
                let s = at / self.stride[i] % n1;
                if s == 0 || s == self.div {
                    continue;
                }
                let (a, c) = (w(at - self.stride[i]), w(at + self.stride[i]));
                let curve = a - 2.0 * b + c;
                if !(a.is_finite() && c.is_finite()) || (up && !(curve < 0.0)) || (!up && !(curve > 0.0)) {
                    continue;
                }
                out -= (c - a).powi(2) / (8.0 * curve);
            }
            out
        };
        Some((refine(lo, false), refine(hi, true)))
    }

    /// 断面（D = 4）で塗る格子の箱: 隠れた座標が断面の値に近い標本（小箱をまたぐ 1 目の差 × (k + 1) 以内）の、
    /// 表示する 3 つの座標の外接箱。超平面と交わる 1 目のセルの角は、どれも値から k 目分の差の中にある
    fn section_box(&self) -> Option<([f64; 3], [f64; 3])> {
        let (pts, k, n1) = (self.pts, self.k, self.div + 1);
        let mut step: f64 = 0.0;
        for i in 0..k {
            let st = self.stride[i];
            let outer = pts.len() / (st * n1);
            for o in 0..outer {
                for s in 0..self.div {
                    let base = o * st * n1 + s * st;
                    for at in base..base + st {
                        let d = (pts[at + st][D - 1] - pts[at][D - 1]).abs();
                        if d.is_finite() {
                            step = step.max(d);
                        }
                    }
                }
            }
        }
        let reach = (k + 1) as f64 * step;
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for p in pts {
            if (p[D - 1] - self.cut).abs() <= reach && finiten(*p) {
                for a in 0..3 {
                    lo[a] = lo[a].min(p[a]);
                    hi[a] = hi[a].max(p[a]);
                }
            }
        }
        (lo[0] <= hi[0]).then_some((lo, hi))
    }

    /// 小箱の中の全部の標本の、1 次式 $c + \sum_i \lambda_i g_i$（$\lambda_i \in [-\frac12, \frac12]$）からのずれの最大。
    /// `limit` を超えた・NaN があれば None（途中でやめる）
    fn deviation(&self, b: &Block, c: [f64; D], g: &[[f64; D]; MAXK], limit: f64) -> Option<f64> {
        let k = self.k;
        let span: [f64; MAXK] = std::array::from_fn(|i| if i < k { f64::from(b.hi[i] - b.lo[i]).max(1.0) } else { 1.0 });
        let lim2 = limit * limit;
        let mut worst2: f64 = 0.0;
        // 0 番目の向きの λ g₀（どの行も同じなので先に。行が長ければ、その場で）
        let n0 = usize::from(b.hi[0] - b.lo[0]);
        const ROW: usize = 64;
        let mut along = [[0.0; D]; ROW];
        for (t, v) in along.iter_mut().enumerate().take((n0 + 1).min(ROW)) {
            let lam = t as f64 / span[0] - 0.5;
            *v = g[0].map(|x| lam * x);
        }
        // 0 番目より後ろの向きの位置（lo からのずれ）を数え上げる
        let mut off = [0usize; MAXK];
        loop {
            let mut base = c;
            let mut s = [0usize; MAXK];
            for i in 1..k {
                s[i] = usize::from(b.lo[i]) + off[i];
                let lam = off[i] as f64 / span[i] - 0.5;
                for a in 0..D {
                    base[a] += lam * g[i][a];
                }
            }
            s[0] = usize::from(b.lo[0]);
            let start = self.index(s);
            for (t, p) in self.pts[start..=start + n0].iter().enumerate() {
                let l = if t < ROW {
                    along[t]
                } else {
                    let lam = t as f64 / span[0] - 0.5;
                    g[0].map(|x| lam * x)
                };
                let d: [f64; D] = std::array::from_fn(|a| p[a] - base[a] - l[a]);
                let d2 = dotn(d, d);
                // NaN も「超えた」にする
                if !(d2 <= lim2) {
                    return None;
                }
                worst2 = worst2.max(d2);
            }
            let mut i = 1;
            while i < k {
                off[i] += 1;
                if off[i] <= usize::from(b.hi[i] - b.lo[i]) {
                    break;
                }
                off[i] = 0;
                i += 1;
            }
            if i >= k {
                break;
            }
        }
        Some(worst2.sqrt())
    }

    /// 小箱の中の全部の標本の外接箱と、標本の間のふくらみの見積もり（向きごとの 1 目の辺の長さの最大の和の 1/4）。
    /// 定義されない点があれば None
    fn sample_box(&self, b: &Block) -> Option<([f64; D], [f64; D], f64)> {
        let k = self.k;
        let mut lo = [f64::INFINITY; D];
        let mut hi = [f64::NEG_INFINITY; D];
        let mut step = [0.0f64; MAXK];
        // 0 番目の向き（標本が続いて並ぶ向き）の行ごとに。行の位置は、ほかの向きの lo からのずれ
        let n0 = usize::from(b.hi[0] - b.lo[0]);
        let mut off = [0usize; MAXK];
        loop {
            let mut s = b.lo.map(usize::from);
            for i in 1..k {
                s[i] += off[i];
            }
            let start = self.index(s);
            // この行で、上のとなりも小箱の中にある向き
            let up: [bool; MAXK] = std::array::from_fn(|i| i >= 1 && i < k && s[i] < usize::from(b.hi[i]));
            for t in 0..=n0 {
                let at = start + t;
                let p = self.pts[at];
                if !finiten(p) {
                    return None;
                }
                for a in 0..D {
                    lo[a] = lo[a].min(p[a]);
                    hi[a] = hi[a].max(p[a]);
                }
                if t < n0 {
                    let d = subn(self.pts[at + 1], p);
                    step[0] = step[0].max(dotn(d, d));
                }
                for i in 1..k {
                    if up[i] {
                        let d = subn(self.pts[at + self.stride[i]], p);
                        step[i] = step[i].max(dotn(d, d));
                    }
                }
            }
            let mut i = 1;
            while i < k {
                off[i] += 1;
                if off[i] <= usize::from(b.hi[i] - b.lo[i]) {
                    break;
                }
                off[i] = 0;
                i += 1;
            }
            if i >= k {
                break;
            }
        }
        // NaN の辺（となりが定義されない）は上で None になっている
        Some((lo, hi, step.iter().take(k).map(|v| v.sqrt()).sum::<f64>() / 4.0))
    }

    /// 標本の 1 目のセルで、向き i の 2 階差分（角 `s` で。端なら内側へずらす）。そのセルの辺のふくらみの元
    fn second_diff(&self, s: [usize; MAXK], i: usize) -> Option<[f64; D]> {
        if self.div < 2 {
            return None;
        }
        let mut m = s;
        m[i] = s[i].clamp(1, self.div - 1);
        let at = self.index(m);
        let st = self.stride[i];
        let (pa, pm, pb) = (self.pts[at - st], self.pts[at], self.pts[at + st]);
        let d: [f64; D] = std::array::from_fn(|a| pa[a] - 2.0 * pm[a] + pb[a]);
        finiten(d).then_some(d)
    }

    /// 標本の 1 目のセル（角の番号 lo）の、向き i の辺 2^(k−1) 本の平均（[`Painter::fit`] の生成ベクトルと同じ。
    /// 定義されない点があれば None）
    fn cell_edge(&self, lo: [usize; MAXK], i: usize) -> Option<[f64; D]> {
        let base = self.index(lo);
        let st = self.stride[i];
        let mut sum = [0.0; D];
        for (mask, off) in self.corner_off.iter().enumerate().take(1 << self.k) {
            if mask >> i & 1 == 1 {
                continue;
            }
            let d = subn(self.pts[base + off + st], self.pts[base + off]);
            if !finiten(d) {
                return None;
            }
            for a in 0..D {
                sum[a] += d[a];
            }
        }
        let n = (1usize << (self.k - 1)) as f64;
        Some(sum.map(|v| v / n))
    }

    /// 小箱の長さ 1 の向き（1 目のセルなら全部の向き）が値の飛び（`floor` の段差・`tan` の極）をまたぐか: 生成ベクトルが
    /// 表示範囲の対角線の 2 % より長く、同じ向きのとなりのセルの生成ベクトル（辺 2^(k−1) 本の平均。角を通る 1 本の辺では、
    /// 極座標の中心のように 1 本だけ 0 の辺と比べてしまう）と比べて、(a) どちらよりも 4 倍より長い（段差）、または
    /// (b) 両どなりと逆を向き、短いほうのとなりの 1.5 倍より長い（1/x 型の極。極がセルの α の所にあると、となりとの長さの比は
    /// (1+α)/(1−α) と (2−α)/α で、両方 4 を超えることはないが、極をまたぐ辺だけ逆を向く。ふつうのたたみでは両どなりが互いに
    /// 逆を向くので (b) にならない）
    fn jumps(&self, b: &Block, g: &[[f64; D]; MAXK]) -> bool {
        let lo: [usize; MAXK] = b.lo.map(usize::from);
        (0..self.k).any(|i| {
            if b.hi[i] - b.lo[i] != 1 {
                return false;
            }
            let len = dotn(g[i], g[i]).sqrt();
            if len <= self.jump {
                return false;
            }
            let before = (lo[i] >= 1).then(|| {
                let mut a = lo;
                a[i] -= 1;
                self.cell_edge(a, i)
            });
            let after = (lo[i] + 2 <= self.div).then(|| {
                let mut a = lo;
                a[i] += 1;
                self.cell_edge(a, i)
            });
            let near = [before.flatten(), after.flatten()];
            let lens = near.map(|v| v.map(|v| dotn(v, v).sqrt()));
            // (a) 段差
            let seen = lens.iter().flatten().count();
            if seen > 0 && lens.iter().flatten().all(|&l| len > 4.0 * l) {
                return true;
            }
            // (b) 1/x 型の極
            match (near, lens) {
                ([Some(p), Some(q)], [Some(lp), Some(lq)]) => dotn(g[i], p) < 0.0 && dotn(g[i], q) < 0.0 && len > 1.5 * lp.min(lq),
                _ => false,
            }
        })
    }

    /// 小箱の平行多面体（広げたもの）。標本の 1 目のセルなら、2 階差分のふくらみ（弧と弦の差 |Δ²|/8）を向きごとに足す。
    /// 断面（D = 4）は、その切り口（[`Painter::section_zono`]）
    fn zono(&self, b: &Block, corner: &Corners<D>, c: [f64; D], g: &[[f64; D]; MAXK], eps: f64) -> Option<Zono> {
        if Self::SECTION {
            return self.section_zono(b, corner, c, g, eps).map(|z| z.0);
        }
        let k = self.k;
        let bulge = self.bulges(b, g).map(xyz);
        let g3 = g.map(xyz);
        let more = |n: [f64; 3]| bulge.iter().take(k).map(|a| dot(n, *a).abs()).sum::<f64>();
        Zono::new(xyz(c), &g3[..k], b.e + eps, more)
    }

    /// 塗る範囲の見積もりに足す量: 小箱の像（広げた平行多面体）は、角の外接箱をこれだけ広げた中にある
    /// （1 目のセルのふくらみは |Δ²| ≤ |g| の向きだけ使うので、向きごとに |g|/8 まで）
    fn pad(&self, b: &Block, g: &[[f64; D]; MAXK], eps: f64) -> f64 {
        2.0 * b.e + eps + if self.is_leaf(b) { (0..self.k).map(|i| dotn(g[i], g[i]).sqrt()).sum::<f64>() / 8.0 } else { 0.0 }
    }

    /// 断面（D = 4）の小箱の切り口と、帯を広げた分の深さの見積もり（[`section_cut`]）。外接箱は角の外接箱を
    /// [`Painter::pad`] だけ広げた中に収める（区画で飛ばす判定と同じ範囲）
    fn section_zono(&self, b: &Block, corner: &Corners<D>, c: [f64; D], g: &[[f64; D]; MAXK], eps: f64) -> Option<(Zono, f64)> {
        if self.k != 4 {
            return None;
        }
        let bulge = self.bulges(b, g).map(widen::<D, 4>);
        let pad = self.pad(b, g, eps);
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for p in &corner[..1 << self.k] {
            for a in 0..3 {
                lo[a] = lo[a].min(p[a] - pad);
                hi[a] = hi[a].max(p[a] + pad);
            }
        }
        section_cut(widen(c), &g.map(widen::<D, 4>), b.e + eps, &bulge, self.cut, (lo, hi))
    }

    /// 断面（D = 4）で、小箱の像の隠れた座標の範囲（角の範囲を [`Painter::pad`] だけ広げたもの）が断面の値を含まない
    fn misses_cut(&self, corner: &Corners<D>, pad: f64) -> bool {
        if !Self::SECTION {
            return false;
        }
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for p in &corner[..1 << self.k] {
            lo = lo.min(p[D - 1]);
            hi = hi.max(p[D - 1]);
        }
        !(lo - pad <= self.cut && self.cut <= hi + pad)
    }

    /// 1 目のセルの曲がりのふくらみ: 向き i ごとに、セルの 2 つの角（lo と hi）での Δ²/8 の大きいほう（無ければ 0。
    /// 大きい小箱は 0。曲がりはずれ e に入っている）
    fn bulges(&self, b: &Block, g: &[[f64; D]; MAXK]) -> [[f64; D]; MAXK] {
        let k = self.k;
        let mut bulge = [[0.0; D]; MAXK];
        if self.is_leaf(b) {
            let lo: [usize; MAXK] = b.lo.map(usize::from);
            let hi: [usize; MAXK] = b.hi.map(usize::from);
            for (i, out) in bulge.iter_mut().enumerate().take(k) {
                let g2 = dotn(g[i], g[i]);
                let mut best = 0.0;
                for s in [lo, hi] {
                    // 2 階差分が 1 階より大きい所はなめらかでない（飛びのとなり）ので使わない
                    if let Some(d) = self.second_diff(s, i) {
                        let d2 = dotn(d, d);
                        if d2 <= g2 && d2 > best {
                            best = d2;
                            // 辺の向きの成分は、辺の上を速さを変えて進むだけ（|Δ²| ≤ |g| なら辺の端を行き過ぎない）なので除く
                            // （tan の極のとなりのように、まっすぐだが速さの大きく変わる辺で、像を両側へ大きく広げていた）
                            let along = dotn(d, g[i]) / g2;
                            *out = std::array::from_fn(|a| (d[a] - along * g[i][a]) / 8.0);
                        }
                    }
                }
            }
        }
        bulge
    }
}

impl<const D: usize> Painter<'_, D> {
    /// 1 次式から外れた（[`Painter::deviation`] が `limit` を超えた）小箱で、分ける向き（ビット i が向き i）: 向き i の辺 2^(k−1) 本の
    /// 真ん中の標本の、弦の中点からのずれ $|\frac12(P_{lo} + P_{hi}) - P_{mid}|$ の最大が、いちばん大きい向きの 1/4 以上の向き。
    /// どの向きも `limit` の 1/4 以下なら（ねじれ $t_1 t_2$ のように、辺はまっすぐで中だけ曲がる）全部の向き。
    /// 分け方は速さだけを変える（どの小箱も、中の標本が全部 1 次式から `limit` 以内になるまで分けるのは同じ）。
    /// $(t_1, t_2, t_3^2)$ は t₃ だけが曲がっているので、t₁・t₂ を分けずに済む（全部の向きを分けると小箱が 1.8 万個）
    fn curved(&self, b: &Block, limit: f64) -> u8 {
        let k = self.k;
        let mut bend = [0.0f64; MAXK];
        for (i, out) in bend.iter_mut().enumerate().take(k) {
            let (lo, hi) = (usize::from(b.lo[i]), usize::from(b.hi[i]));
            if hi - lo < 2 {
                continue;
            }
            let mid = (lo + hi) / 2;
            let t = (mid - lo) as f64 / (hi - lo) as f64;
            for mask in 0..1usize << k {
                if mask >> i & 1 == 1 {
                    continue;
                }
                let mut s: [usize; MAXK] = std::array::from_fn(|j| usize::from(if j < k && mask >> j & 1 == 1 { b.hi[j] } else { b.lo[j] }));
                s[i] = lo;
                let p0 = self.point(s);
                s[i] = hi;
                let p1 = self.point(s);
                s[i] = mid;
                let pm = self.point(s);
                let d: [f64; D] = std::array::from_fn(|a| p0[a] + t * (p1[a] - p0[a]) - pm[a]);
                let v = dotn(d, d).sqrt();
                // NaN（定義されない点）は曲がっているとみなす
                *out = if v.is_nan() { f64::INFINITY } else { out.max(v) };
            }
        }
        let top = bend.iter().take(k).cloned().fold(0.0, f64::max);
        if !(top > 0.25 * limit) {
            return u8::MAX;
        }
        (0..k).filter(|&i| bend[i] >= 0.25 * top).fold(0u8, |m, i| m | 1 << i)
    }
}

/// [`Painter::fit`] の中身（k = K）
fn fit_k<const K: usize, const D: usize>(corner: &Corners<D>) -> ([f64; D], [[f64; D]; MAXK]) {
    let nc = 1usize << K;
    let mut c = [0.0; D];
    let mut g = [[0.0; D]; MAXK];
    for mask in 0..nc {
        let p = corner[mask];
        for a in 0..D {
            c[a] += p[a];
        }
        for (i, gi) in g.iter_mut().enumerate().take(K) {
            if mask >> i & 1 == 0 {
                let q = corner[mask | 1 << i];
                for a in 0..D {
                    gi[a] += q[a] - p[a];
                }
            }
        }
    }
    let half = (nc / 2) as f64;
    (c.map(|v| v / nc as f64), g.map(|v| v.map(|x| x / half)))
}

/// [`Painter::corner_deviation`] の中身（k = K）
fn corner_deviation_k<const K: usize, const D: usize>(corner: &Corners<D>, c: [f64; D], g: &[[f64; D]; MAXK]) -> f64 {
    let mut worst: f64 = 0.0;
    for (mask, p) in corner.iter().enumerate().take(1 << K) {
        let mut d = subn(*p, c);
        for (i, gi) in g.iter().enumerate().take(K) {
            let s = if mask >> i & 1 == 1 { 0.5 } else { -0.5 };
            for a in 0..D {
                d[a] -= s * gi[a];
            }
        }
        worst = worst.max(dotn(d, d));
    }
    worst.sqrt()
}

/// 2.5 の 2: 標本を塗って像の格子を作る。`m` は長い辺の目の数。
/// `fine`（後で縁を式の上へ寄せる）なら、塗る範囲が全部「中の点だけの区画」に入る小箱は塗らない（中・外が変わらず、
/// 変わるのは深さだけ。深さは帯の点を選ぶのに使うだけで、浅ければその点をいちばん近い点で確かめる）。
/// 粗い版は深さで縁の位置を決めるので、点の 6 方向のとなりまで中の「決まった区画」だけを飛ばす
fn splat<const D: usize>(painter: &Painter<D>, dom: Domain, m: usize, fine: bool) -> Splat {
    splat_with(painter, dom, m, fine, true)
}

/// [`splat`] の中身。`skip` が false なら、区画を見て飛ばす・塗る点を減らすことを全部やめる（同じ面になることを確かめるテスト用）。
/// 断面（D = 4）は、隠れた座標の範囲が断面の値を含まない小箱を飛ばし、塗る形は小箱の切り口（[`Painter::section_zono`]）。
/// 区画で飛ばす工夫・点の範囲の 1 次式は外側の境界と同じ
fn splat_with<const D: usize>(painter: &Painter<D>, dom: Domain, m: usize, fine: bool, skip: bool) -> Splat {
    let (pts, k, div) = (painter.pts, painter.k, painter.div);
    let section = Painter::<D>::SECTION;
    let (lo, hi) = if section {
        match painter.section_box() {
            Some(b) => b,
            None => return Splat::Flat,
        }
    } else {
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for &p in pts {
            let p = xyz(p);
            if finite3(p) {
                for a in 0..3 {
                    lo[a] = lo[a].min(p[a]);
                    hi[a] = hi[a].max(p[a]);
                }
            }
        }
        (lo, hi)
    };
    if !(lo[0] <= hi[0]) {
        return Splat::Flat;
    }
    // 外接箱と表示範囲の共通部分の長い辺を m 目に
    let inner: [f64; 3] = std::array::from_fn(|a| hi[a].min(dom.hi[a]) - lo[a].max(dom.lo[a]));
    if inner.iter().any(|&s| s < 0.0) {
        return Splat::Outside;
    }
    let m = m.clamp(2, MAX_CELLS);
    let h = inner.iter().cloned().fold(0.0, f64::max) / m as f64;
    if !(h > 0.0) {
        return Splat::Flat;
    }
    let glo: [f64; 3] = std::array::from_fn(|a| lo[a].max(dom.lo[a]) - 2.0 * h);
    let ghi: [f64; 3] = std::array::from_fn(|a| hi[a].min(dom.hi[a]) + 2.0 * h);
    let gm: [usize; 3] = std::array::from_fn(|a| ((ghi[a] - glo[a]) / h).ceil().max(1.0) as usize);
    let count = (gm[0] + 1) * (gm[1] + 1) * (gm[2] + 1);
    let closed = (0..3).all(|a| lo[a] >= dom.lo[a] && hi[a] <= dom.hi[a]);
    let mut grid = Grid { m: gm, lo: glo, h, phi: vec![(2.0 * h) as f32; count], cell: vec![u32::MAX; count], blocks: Vec::new(), closed };
    let mut tiles = Tiles::new(gm);

    // 格子点がちょうど 2 つの小箱の境の面に乗ったとき、どちらにも入らないことにならないよう、少しだけ広げる
    let eps = 1e-7 * h;
    let root = Block { lo: [0; MAXK], hi: std::array::from_fn(|i| if i < k { div as u16 } else { 0 }), e: 0.0 };
    // 媒介変数の箱の面に触れる小箱を先に塗り、中の小箱は後にする。像のどの点も、ふつうは箱の面の像に入る
    // （点の逆像の線は箱の面で終わる）ので、先に像のほとんどが中になり、後の中の小箱は決まった区画で飛ばせる
    let mut stack = vec![root];
    let mut deferred = Vec::new();
    let mut later = true;
    // 格子の外に写る、厚みのある小箱を見つけたか。何も塗らなかったとき、像が表示範囲の外なのか（外接箱は表示範囲と
    // 交わっても、値の飛びの間だけが見えているなど）、平らなのかを分ける。見つけるまでは、格子の外の小箱も飛ばさずに調べる
    let mut away = false;
    let on_face = |b: &Block| (0..k).any(|i| b.lo[i] == 0 || usize::from(b.hi[i]) == div);
    loop {
        let Some(mut b) = stack.pop() else {
            if !later || deferred.is_empty() {
                break;
            }
            later = false;
            std::mem::swap(&mut stack, &mut deferred);
            continue;
        };
        if later && !on_face(&b) {
            deferred.push(b);
            continue;
        }
        let leaf = painter.is_leaf(&b);
        let Some(corner) = painter.corners(&b) else {
            if !leaf {
                split(&b, k, &mut stack);
            }
            continue;
        };
        // 大きい小箱: 角の外接箱が決まった区画の中なら、中の標本全部の外接箱を調べ、それも決まった区画の中なら
        // 中の小箱を全部飛ばす（分けてから 1 目ずつ確かめるより速い。決まった区画の中は、どう塗っても面が変わらない）。
        // 断面は、中の標本の隠れた座標の範囲（と標本の間のふくらみ）が断面の値を含まなければ、分けずに飛ばす
        if !leaf {
            let inside = |lo: &[[f64; 3]], pad: f64| corner_box(&grid, lo, pad).map_or(away, |(ilo, ihi)| skip && tiles.skip(ilo, ihi, fine));
            let corner3: [[f64; 3]; 1 << MAXK] = corner.map(xyz);
            if section {
                let sb = painter.sample_box(&b);
                if let Some((lo, hi, pad)) = sb {
                    if !(lo[D - 1] - pad - eps <= painter.cut && painter.cut <= hi[D - 1] + pad + eps) {
                        continue;
                    }
                    if inside(&corner3[..1 << k], eps) && inside(&[xyz(lo), xyz(hi)], pad + eps) {
                        continue;
                    }
                }
            } else if inside(&corner3[..1 << k], eps) {
                if let Some((lo, hi, pad)) = painter.sample_box(&b) {
                    if inside(&[xyz(lo), xyz(hi)], pad + eps) {
                        continue;
                    }
                }
            }
        }
        let (c, g) = painter.fit(&corner);
        let e = if leaf {
            painter.corner_deviation(&corner, c, &g)
        } else {
            match painter.deviation(&b, c, &g, ACCEPT * h) {
                Some(e) => e,
                None => {
                    // 媒介変数 3 つ（AC6）は、曲がっている向きだけを分ける（[`Painter::curved`]）。4 つは全部の向き
                    // （4 つでも速くなるはずだが、k = 4 のメッシュを変えないため。使うかは速さの作業で決める）
                    let dirs = if k == 3 { painter.curved(&b, ACCEPT * h) } else { u8::MAX };
                    split_dirs(&b, k, dirs, &mut stack);
                    continue;
                }
            }
        };
        // 値の飛びをまたぐ: 1 目のセルは描かない。大きい小箱（長さ 1 の向きが飛ぶ。その向きは標本が 2 つしか無いので、
        // 1 次式からのずれでは段差が見えない）は 1 目のセルまで分ける。1 目のセルは、区画で飛ばす判定の後に見る
        // （どちらでも描かないだけなので、順は結果を変えない。飛ばすセルのほうが多い）
        if !leaf && painter.jumps(&b, &g) {
            split(&b, k, &mut stack);
            continue;
        }
        // 塗る範囲が全部決まった区画（`fine` なら中の区画）なら飛ばす。先に、角の外接箱をずれ・ふくらみの上限だけ
        // 広げた範囲（平行多面体の外接箱を含む）で安く見て、次に平行多面体の外接箱の中の格子点（塗る点の全部）で見る
        b.e = e;
        let pad = painter.pad(&b, &g, eps);
        // 断面: 隠れた座標の範囲が断面の値を含まない小箱（ほとんど全部）は、ここで終わり
        if painter.misses_cut(&corner, pad) {
            continue;
        }
        let corner3: [[f64; 3]; 1 << MAXK] = corner.map(xyz);
        let Some((ilo, ihi)) = corner_box(&grid, &corner3[..1 << k], pad) else {
            // 格子の外: 厚みがあるかだけ見る
            away = away || (!(leaf && painter.jumps(&b, &g)) && painter.zono(&b, &corner, c, &g, eps).is_some());
            continue;
        };
        if skip && tiles.skip(ilo, ihi, fine) {
            continue;
        }
        if leaf && painter.jumps(&b, &g) {
            continue;
        }
        let z = if section {
            // 断面: 切り口の外接箱は頂点から求める（帯の向きと同時に出る）
            let Some((z, _)) = painter.section_zono(&b, &corner, c, &g, eps) else { continue };
            let Some((ilo, ihi)) = grid.span(&z) else {
                away = true;
                continue;
            };
            if skip && tiles.skip(ilo, ihi, fine) {
                continue;
            }
            z
        } else {
            // 平行多面体の外接箱（帯の向きより安い）で飛ばすか見てから、帯の向きを求める。平らな（帯の向きが無い）小箱は
            // 今までどおり、格子の外でも厚みのある小箱にしない
            let bulge = painter.bulges(&b, &g).map(xyz);
            let (c, g) = (xyz(c), g.map(xyz));
            let more = |n: [f64; 3]| bulge.iter().take(k).map(|a| dot(n, *a).abs()).sum::<f64>();
            let ext = Zono::extent(&g[..k], b.e + eps, &more);
            let Some((ilo, ihi)) = grid.span_of(c, ext) else {
                away = away || Zono::with_extent(c, &g[..k], b.e + eps, &more, ext).is_some();
                continue;
            };
            if skip && tiles.skip(ilo, ihi, fine) {
                continue;
            }
            let Some(z) = Zono::with_extent(c, &g[..k], b.e + eps, &more, ext) else { continue };
            z
        };
        let id = grid.blocks.len() as u32;
        grid.blocks.push(b);
        // 塗る点を減らす: 決まった区画は面に効かない。`fine` なら中の区画も（深さは帯の点を選ぶのに使うだけ）
        // （区画の状態は SETTLED まで。u8::MAX なら減らさない）
        let trim = if !skip { u8::MAX } else if fine { FULL } else { SETTLED };
        paint_inside(&mut grid, &mut tiles, &z, id, trim);
    }
    if !grid.phi.iter().any(|&v| v < 0.0) {
        return if away { Splat::Outside } else { Splat::Flat };
    }
    painter.outside(&mut grid, eps);
    Splat::Grid(grid)
}

/// 点の外接箱を `pad` だけ広げた範囲の、格子点の番号（格子の外に出たら切る。格子と交わらなければ None）
fn corner_box(grid: &Grid, pts: &[[f64; 3]], pad: f64) -> Option<([usize; 3], [usize; 3])> {
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for p in pts {
        for a in 0..3 {
            lo[a] = lo[a].min(p[a]);
            hi[a] = hi[a].max(p[a]);
        }
    }
    let mut ilo = [0; 3];
    let mut ihi = [0; 3];
    for a in 0..3 {
        let l = ((lo[a] - pad - grid.lo[a]) / grid.h).floor().max(0.0);
        let u = ((hi[a] + pad - grid.lo[a]) / grid.h).ceil().min(grid.m[a] as f64);
        if !(l <= u) {
            return None;
        }
        ilo[a] = l as usize;
        ihi[a] = u as usize;
    }
    Some((ilo, ihi))
}

/// 小箱を、長さ 2 以上の向きごとに半分に分ける
fn split(b: &Block, k: usize, stack: &mut Vec<Block>) {
    split_dirs(b, k, u8::MAX, stack);
}

/// [`split`] の、分ける向きを `dirs`（ビット i が向き i）に限ったもの（長さ 2 以上の向きが 1 つも入らなければ全部の向き）
fn split_dirs(b: &Block, k: usize, dirs: u8, stack: &mut Vec<Block>) {
    let long = |i: usize| b.hi[i] - b.lo[i] >= 2;
    let dirs = if (0..k).any(|i| dirs >> i & 1 == 1 && long(i)) { dirs } else { u8::MAX };
    let first = stack.len();
    stack.push(*b);
    for i in 0..k {
        if !long(i) || dirs >> i & 1 == 0 {
            continue;
        }
        let mid = (b.lo[i] + b.hi[i]) / 2;
        for p in first..stack.len() {
            let mut c = stack[p];
            stack[p].hi[i] = mid;
            c.lo[i] = mid;
            stack.push(c);
        }
    }
}

/// 平行多面体の中の格子点に、深さ（面までの距離）を塗る。格子の面（z = l）ごとに、帯の条件から入る行 j の範囲を求め、
/// 行（x の向き）ごとに入る i の範囲を 1 次式で求める（範囲は少し広げた、塗る点を含む範囲。点ごとの判定は余りで）
fn paint_inside(grid: &mut Grid, tiles: &mut Tiles, z: &Zono, id: u32, trim: u8) {
    let h = grid.h;
    let Some((ilo, ihi)) = grid.span(z) else { return };
    let nf = z.nf;
    // 帯 f の値 n̂·(y − c) = base[f] + i·sx[f] + j·sy[f] + l·sz[f]
    let mut base = [0.0; MAXF];
    let mut sx = [0.0; MAXF];
    let mut sy = [0.0; MAXF];
    let mut sz = [0.0; MAXF];
    for f in 0..nf {
        base[f] = dot(z.n[f], sub(grid.lo, z.c)) - z.o[f];
        sx[f] = z.n[f][0] * h;
        sy[f] = z.n[f][1] * h;
        sz[f] = z.n[f][2] * h;
    }
    let b = z.b;
    // この平行多面体で塗れるいちばん深い値（帯の幅の最小）と、その帯。もうそれより深い点は調べない
    let mut thin = 0;
    for f in 1..nf {
        if b[f] < b[thin] {
            thin = f;
        }
    }
    let deepest = -b[thin] as f32;
    // 行の向き（x）に垂直でない帯（垂直な帯は行の中で値が変わらないので、行の範囲 j だけで決まる）
    let tiny = |v: f64| v.abs() < 1e-300;
    let mut along = [0usize; MAXF];
    let mut nl = 0;
    for f in 0..nf {
        if !tiny(sx[f]) {
            along[nl] = f;
            nl += 1;
        }
    }
    // 範囲を少し広げる量（目の単位。丸めで点を落とさない。点ごとの判定は下で厳密に）
    const SLACK: f64 = 1e-9;
    let (x0, x1) = (ilo[0] as f64, ihi[0] as f64);
    let (y0, y1) = (ilo[1] as f64, ihi[1] as f64);
    // 外接箱の行の範囲 i ∈ [x0, x1] で i·sx[f] がとる値の最小・最大（行の範囲 j を、面ごとに割り算なしで求める）
    let reach: [(f64, f64); MAXF] = std::array::from_fn(|f| {
        let (p, q) = (x0 * sx[f], x1 * sx[f]);
        (p.min(q), p.max(q))
    });
    let inv_y: [f64; MAXF] = std::array::from_fn(|f| if f < nf && !tiny(sy[f]) { 1.0 / sy[f] } else { 0.0 });
    // 行の中の i の範囲: 帯 f（x に垂直でない）で i ∈ [lo_f − (base + l·sz + j·sy)·inv, hi_f − …]（inv = 1/sx。
    // lo_f = −b|inv|、hi_f = b|inv|。inv の符号によらない）
    let inv_x: [f64; MAXF] = std::array::from_fn(|f| if f < nf && !tiny(sx[f]) { 1.0 / sx[f] } else { 0.0 });
    let half: [f64; MAXF] = std::array::from_fn(|f| b[f] * inv_x[f].abs());
    let per_l: [f64; MAXF] = std::array::from_fn(|f| sz[f] * inv_x[f]);
    let per_j: [f64; MAXF] = std::array::from_fn(|f| sy[f] * inv_x[f]);
    let at0: [f64; MAXF] = std::array::from_fn(|f| base[f] * inv_x[f]);
    for l in ilo[2]..=ihi[2] {
        let lf = l as f64;
        // 行の範囲 j: 帯ごとに、x を外接箱の範囲として −b ≤ base + l·sz + i·sx + j·sy ≤ b となる j
        let (mut jf, mut jt) = (y0, y1);
        for f in 0..nf {
            let a = base[f] + lf * sz[f];
            let (p, q) = (-b[f] - reach[f].1 - a, b[f] - reach[f].0 - a);
            if inv_y[f] == 0.0 {
                if !(p <= 0.0 && 0.0 <= q) {
                    jf = f64::INFINITY;
                }
                continue;
            }
            let (t0, t1) = (p * inv_y[f], q * inv_y[f]);
            jf = jf.max(t0.min(t1));
            jt = jt.min(t0.max(t1));
        }
        if !(jf <= jt + 2.0 * SLACK) {
            continue;
        }
        let jfrom = ((jf - SLACK).ceil().max(y0)) as usize;
        let jto = ((jt + SLACK).floor().min(y1)) as usize;
        // この面での、行の範囲の 1 次式の定数
        let c: [f64; MAXF] = std::array::from_fn(|f| -(at0[f] + lf * per_l[f]));
        for j in jfrom..=jto {
            let jf = j as f64;
            let (mut from, mut to) = (x0, x1);
            for &f in &along[..nl] {
                let m = c[f] - jf * per_j[f];
                from = from.max(m - half[f]);
                to = to.min(m + half[f]);
            }
            if !(from <= to + 2.0 * SLACK) {
                continue;
            }
            let trow = tiles.row(j, l);
            // 両端の決まった区画の点は塗らない（区画 0 は格子の端なので決まらない。下の引き算は 0 を下回らない）
            let (mut first, mut last) = (((from - SLACK).ceil().max(x0)) as usize, ((to + SLACK).floor().min(x1)) as usize);
            while first <= last && tiles.state[trow + first / TILE] >= trim {
                first = (first / TILE + 1) * TILE;
            }
            while first <= last && tiles.state[trow + last / TILE] >= trim {
                last = last / TILE * TILE - 1;
            }
            if first > last {
                continue;
            }
            let row = grid.at(0, j, l);
            // 点の判定の帯の値は、塗る順によらず同じになるよう (base + j·sy) + l·sz の順に足す
            let a0: [f64; MAXF] = std::array::from_fn(|f| base[f] + jf * sy[f] + lf * sz[f]);
            let (a0f, sf, bf) = (a0[thin], sx[thin], b[thin]);
            for i in first..=last {
                let old = grid.phi[row + i];
                // いちばん薄い帯だけで見た深さ（本当の深さ以上）より深く塗ってある点は、もう調べない
                // （塗る点の 9 割以上はここで終わる。4 次元の小箱は同じ所に何十回も重なって写るため）
                if old <= deepest || old <= -((bf - (a0f + i as f64 * sf).abs()) as f32) {
                    continue;
                }
                let mut s = f64::INFINITY;
                for f in 0..nf {
                    s = s.min(b[f] - (a0[f] + i as f64 * sx[f]).abs());
                }
                if s > 0.0 {
                    // 中の点は φ < 0 で見分けるので、f32 で 0（−0.0）に丸まる浅さでも負に保つ（区画の数え方と食い違わない）
                    let v = (-s as f32).min(-f32::MIN_POSITIVE);
                    if v < old {
                        if old >= 0.0 {
                            tiles.add(i, j, l);
                        }
                        grid.phi[row + i] = v;
                        grid.cell[row + i] = id;
                    }
                }
            }
        }
    }
}

impl<const D: usize> Painter<'_, D> {
    /// 中の点のとなり（6 方向）にある外の点に、となりの中の点を塗った小箱の平行多面体からはみ出した量を入れる
    /// （Surface Nets の交わる位置は φ の 1 次の補間なので、縁の両側の値が距離に比例していると位置が合う）
    fn outside(&self, grid: &mut Grid, eps: f64) {
        let (mx, my, mz) = (grid.m[0], grid.m[1], grid.m[2]);
        let sy = mx + 1;
        let sz = (mx + 1) * (my + 1);
        let cap = 2.0 * grid.h;
        // 小箱の平行多面体は、となりの点どうしで同じものを何度も使うので、少しだけ覚えておく
        let mut memo: Vec<(u32, Option<Zono>)> = vec![(u32::MAX, None); 64];
        let mut zono_of = |id: u32| -> Option<Zono> {
            let slot = &mut memo[id as usize % 64];
            if slot.0 != id {
                let b = grid.blocks[id as usize];
                let z = self.corners(&b).and_then(|corner| {
                    let (c, g) = self.fit(&corner);
                    self.zono(&b, &corner, c, &g, eps)
                });
                *slot = (id, z);
            }
            slot.1
        };
        // 行（x の向き）ごとの、中の点の最初と最後の i（無ければ None）。中の点のとなりは、その行と上下・前後の 4 行の
        // 範囲を 1 つ広げた所にしかない（範囲の外の点は、となりに中の点が無いので何もしない）
        let rows: Vec<Option<(usize, usize)>> = (0..=mz)
            .flat_map(|l| (0..=my).map(move |j| (j, l)))
            .map(|(j, l)| {
                let row = &grid.phi[sy * j + sz * l..][..=mx];
                let first = row.iter().position(|&v| v < 0.0)?;
                let last = row.iter().rposition(|&v| v < 0.0)?;
                Some((first, last))
            })
            .collect();
        let mut updates = Vec::new();
        for l in 0..=mz {
            for j in 0..=my {
                let mut from = usize::MAX;
                let mut to = 0;
                let mut take = |jj: usize, ll: usize, wide: usize| {
                    if let Some((a, b)) = rows[jj + (my + 1) * ll] {
                        from = from.min(a.saturating_sub(wide));
                        to = to.max((b + wide).min(mx));
                    }
                };
                take(j, l, 1);
                if j > 0 {
                    take(j - 1, l, 0);
                }
                if j < my {
                    take(j + 1, l, 0);
                }
                if l > 0 {
                    take(j, l - 1, 0);
                }
                if l < mz {
                    take(j, l + 1, 0);
                }
                if from > to {
                    continue;
                }
                for i in from..=to {
                    let at = i + sy * j + sz * l;
                    if grid.phi[at] < 0.0 {
                        continue;
                    }
                    let mut ids = [u32::MAX; 6];
                    let mut n = 0;
                    let mut look = |nb: usize| {
                        if grid.phi[nb] < 0.0 {
                            let id = grid.cell[nb];
                            if !ids[..n].contains(&id) {
                                ids[n] = id;
                                n += 1;
                            }
                        }
                    };
                    if i > 0 {
                        look(at - 1);
                    }
                    if i < mx {
                        look(at + 1);
                    }
                    if j > 0 {
                        look(at - sy);
                    }
                    if j < my {
                        look(at + sy);
                    }
                    if l > 0 {
                        look(at - sz);
                    }
                    if l < mz {
                        look(at + sz);
                    }
                    if n == 0 {
                        continue;
                    }
                    let y = [grid.lo[0] + i as f64 * grid.h, grid.lo[1] + j as f64 * grid.h, grid.lo[2] + l as f64 * grid.h];
                    let mut best = f64::NEG_INFINITY;
                    for &id in &ids[..n] {
                        if let Some(z) = zono_of(id) {
                            best = best.max(z.slack(y).min(z.box_slack(y)));
                        }
                    }
                    // 塗る段で中にならなかった点なので best ≤ 0（外）。念のため 0 以上・2h 以下にそろえる
                    let v = (-best).clamp(0.0, cap);
                    updates.push((at, v as f32));
                }
            }
        }
        for (at, v) in updates {
            grid.phi[at] = v;
        }
    }
}

// ---------------------------------------------------------------------------------------------
// 2.5 の 3: 面

/// 面の通る目（角の符号がそろわず、表示範囲に掛かる目）。番号は i + m₀ (j + m₁ l)
fn mixed_cells(g: &Grid, dom: Domain) -> Vec<bool> {
    let (m, h, lo) = (g.m, g.h, g.lo);
    // 行ごとに、4 本の角の列の「どれかが中」「全部が中」をまとめてから
    let mut mixed = vec![false; m[0] * m[1] * m[2]];
    let mut any = vec![false; m[0] + 1];
    let mut all = vec![false; m[0] + 1];
    let inside = |a: usize, c: usize| lo[a] + (c + 1) as f64 * h > dom.lo[a] && lo[a] + c as f64 * h < dom.hi[a];
    for l in 0..m[2] {
        for j in 0..m[1] {
            if !inside(1, j) || !inside(2, l) {
                continue;
            }
            let rows = [g.at(0, j, l), g.at(0, j + 1, l), g.at(0, j, l + 1), g.at(0, j + 1, l + 1)];
            for i in 0..=m[0] {
                let n = rows.iter().filter(|&&r| g.phi[r + i] < 0.0).count();
                any[i] = n > 0;
                all[i] = n == 4;
            }
            let row = m[0] * (j + m[1] * l);
            for i in 0..m[0] {
                mixed[row + i] = (any[i] || any[i + 1]) && !(all[i] && all[i + 1]) && inside(0, i);
            }
        }
    }
    mixed
}

/// φ の Surface Nets。交わる位置は φ の 1 次の補間、表示範囲の外の目は使わない。格子線は引かない（D10）。
/// 頂点ごとの格子の座標（目の単位。頂点の目は、その floor）も返す（[`place`] が使う）
fn nets(g: &Grid, dom: Domain) -> (Mesh, Vec<[f64; 3]>) {
    let (m, h, lo) = (g.m, g.h, g.lo);
    let at = |c: [usize; 3]| g.at(c[0], c[1], c[2]);
    // 角の符号がそろわない目だけを見る
    let mixed = mixed_cells(g, dom);
    let cell_ok = |c: [usize; 3]| mixed[c[0] + m[0] * (c[1] + m[1] * c[2])];
    let val = |c: [usize; 3]| g.phi[at(c)];
    let cross = |p: [usize; 3], a: usize| -> Option<(f64, bool)> {
        let mut q = p;
        q[a] += 1;
        let (f0, f1) = (g.phi[at(p)], g.phi[at(q)]);
        if (f0 < 0.0) == (f1 < 0.0) {
            return None;
        }
        Some((f64::from(f0 / (f0 - f1)), f0 < 0.0))
    };
    // nets_on_grid は頂点を作るたびに pos を 1 回呼ぶので、呼ばれた順に格子の座標を覚える
    let grid_pos = std::cell::RefCell::new(Vec::new());
    let pos = |p: [f64; 3]| {
        grid_pos.borrow_mut().push(p);
        [lo[0] + p[0] * h, lo[1] + p[1] * h, lo[2] + p[2] * h]
    };
    let mut mesh = mesh::nets_on_grid(m, cell_ok, val, cross, pos);
    mesh.grid_coords = vec![mesh::NO_GRID; mesh.positions.len()];
    (mesh, grid_pos.into_inner())
}

// ---------------------------------------------------------------------------------------------
// 2.5 の 4・5: 縁を式の上へ（AC2）

/// いちばん近い点の距離がこれ（格子の 1 目 h に対して）以下なら、その点は像の上（中）とみなす（2.5 の 4 の τ）。
/// 計画の 10⁻⁶ h より大きいのは、たたみの近くで反復が 0 に届ききらない点を外と誤らないため（この幅の中・外の違いは
/// 頂点を式の上へ寄せる段で消える）
const TAU: f64 = 1e-4;
/// いちばん近い点の距離がこれ（h に対して）より大きければ局所解とみなして使わない（帯の点から像までは 1 目ほど）
const LOCAL: f64 = 2.0;
/// 断面の [`LOCAL`]。隠れた座標が小箱の中で山・谷になる所では、塗る段が 2 目より外まで塗ることがある
/// （デュオシリンダーの w = 0.99 で 2.4 目）。その点を外と直せるよう広げる
const SECTION_LOCAL: f64 = 6.0;
/// レーベンバーグ・マーカートの反復の上限
const LM_ITERS: usize = 60;
/// ヤコビ行列の前進差分の幅（媒介変数の範囲の幅に対して）
const DELTA: f64 = 1e-7;
/// 止める条件: 動ける向きの下る向き $J^\top r$ が $\lVert J\rVert\,\lVert r\rVert$ のこの割合より小さい
/// （r と像の接空間のなす角が 90° からこれだけ以内。法線の向きの誤差）
const STATIONARY: f64 = 1e-5;
/// 帯の格子点のうち、像からはっきり離れた（外の）点の止める目安。その点のいちばん近い点は、接平面（QEF）と頂点を寄せる
/// 出発点に使うだけで、頂点は [`place`] で改めて寄せるので、粗くてよい
const ROUGH: f64 = 1e-2;
/// 点ごとの出発点の数の上限
const MAX_STARTS: usize = 2;
/// 歩幅がこれ（[0, 1] にそろえた媒介変数で）以下になったら止める（ほとんどガウス・ニュートンの歩幅のとき）
const STEP_DONE: f64 = 1e-6;
/// 「ほとんどガウス・ニュートン」とみなす減衰 μ の上限
const GN_MU: f64 = 1e-3;
/// 減衰 μ の始めの値（$J^\top J$ の対角の平均に対して。出発点は 1 目ほどの所なので小さく）
const MU0: f64 = 1e-4;

/// 断面の帯で、食い違う点の周りを足してやり直す回数の上限（外側の境界は 1 回）
const SECTION_ROUNDS: usize = 16;

/// [`Fitter::nearest`] で、いっしょに進める出発点の数
const BATCH: usize = 2048;

/// [`Fitter::nearest`] の残差の空間: 表示する 3 つの座標と、断面なら 4 つ目 $\sqrt\omega\,q_w$（外側の境界は 0）
type V4 = [f64; 4];

/// いちばん近い点: 媒介変数（[0, 1]^k にそろえた座標）、その像 G(p)（4 つ目は [`V4`]）、距離（残差の長さ。断面は
/// $\sqrt{|y - q|^2 + \omega (c - q_w)^2}$）
#[derive(Clone, Copy, Debug)]
struct Near {
    u: [f64; MAXK],
    g: V4,
    dist: f64,
    /// g でのヤコビ行列（列 c は ∂G/∂u_c）
    jac: [V4; MAXK],
}

impl Near {
    /// 表示する 3 つの座標の像 q
    fn q(&self) -> [f64; 3] {
        xyz(self.g)
    }
}

/// 外の格子点のいちばん近い点 q と外向きの法線 n（Dual Contouring のヘルミートデータ）。u は q の媒介変数（次の出発点に使う）
#[derive(Clone, Copy, Debug)]
struct Herm {
    q: [f64; 3],
    n: [f64; 3],
    u: [f64; MAXK],
    /// q の像（4 つ目まで）とヤコビ行列（頂点を寄せるときの出発点に、計算し直さずに使う）
    g: V4,
    jac: [V4; MAXK],
}

/// 式 G = P∘F を、媒介変数の箱を [0, 1]^k にそろえた座標 u で計算する道具
struct Fitter<'a> {
    set: ProgramSet,
    k: usize,
    ranges: &'a [(f64, f64)],
    view: &'a View,
    /// 断面（AC4）: 隠れた座標の行と断面の値。残差に 4 つ目 $\sqrt\omega\,(c - q_w(F(p)))$ を足す
    cut: Option<(&'a crate::mesh::ViewRow, f64)>,
}

impl Fitter<'_> {
    /// いちばん近い点の距離がこれ（h に対して）より大きければ局所解とみなす（[`LOCAL`]。断面は [`SECTION_LOCAL`]）
    fn local(&self) -> f64 {
        if self.cut.is_some() { SECTION_LOCAL } else { LOCAL }
    }

    /// 格子点 y を残差の空間へ（断面なら 4 つ目は $\sqrt\omega\,c$）
    fn target(&self, y: [f64; 3]) -> V4 {
        [y[0], y[1], y[2], self.cut.map_or(0.0, |(_, v)| SQRT_OMEGA * v)]
    }

    /// u の列の G（表示する 3 つの座標と、断面なら $\sqrt\omega\,q_w$。定義されない点・視点の後ろは NaN）を `out` に入れる
    fn eval(&self, us: &[[f64; MAXK]], out: &mut Vec<V4>) {
        out.clear();
        let dims = self.set.len().max(1);
        let mut cols: Vec<Vec<f64>> = vec![Vec::with_capacity(CHUNK); self.k];
        let mut vals = Vec::with_capacity(CHUNK * dims);
        for chunk in us.chunks(CHUNK) {
            for (c, col) in cols.iter_mut().enumerate() {
                let (a, b) = self.ranges[c];
                col.clear();
                col.extend(chunk.iter().map(|u| a + (b - a) * u[c]));
            }
            let inputs: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
            vals.clear();
            self.set.eval_points(&inputs, chunk.len(), &mut vals);
            out.extend(vals.chunks_exact(dims).map(|p| {
                let q = self.view.apply(p);
                [q[0], q[1], q[2], self.cut.map_or(0.0, |(row, _)| SQRT_OMEGA * row_at(row, p))]
            }));
        }
    }

    /// 2.3 の最小化 $\min_{u \in [0,1]^k} \frac12\lVert G(u) - y\rVert^2$ を、点ごとの出発点から、点を全部まとめて進める
    /// （レーベンバーグ・マーカート。ヤコビ行列は前進差分）。1 回の反復は 2 段で、(A) 次の点だけをまとめて計算して採るか
    /// 決め、(B) 採って続ける点のヤコビ行列を、k 個ずらした点をまとめて計算して求める（退けた点・止めた点のヤコビ行列は
    /// 計算しない）。出発点のうち距離がいちばん小さい答え（出発点が無い・どれも計算できなければ None）。
    /// 距離が `tol` 以下になったら止める
    fn nearest(&self, ys: &[[f64; 3]], seeds: &[&[Seed]], tol: f64, rough: f64) -> Vec<Option<Near>> {
        let k = self.k;
        // 距離 rough より遠い点の止める目安
        let stat = |cost: f64| if cost > rough * rough { ROUGH } else { STATIONARY };
        let mut runs: Vec<Run> = Vec::new();
        for (y, list) in seeds.iter().enumerate() {
            for seed in list.iter() {
                let u = seed.u.map(|v| v.clamp(0.0, 1.0));
                let mut r = Run { y, u, g: [f64::NAN; 4], cost: f64::INFINITY, jac: [[0.0; 4]; MAXK], trial: u, pred: 0.0, mu: MU0, nu: 2.0, second: [[0.0; MAXK]; MAXK], back: None, live: true };
                if let Some((g, jac)) = seed.known {
                    // 計算済みの出発点: 1 回目の計算を省いて、すぐ 1 歩目を決める
                    let yt = self.target(ys[y]);
                    let res = subn(yt, g);
                    r.g = g;
                    r.cost = dotn(res, res);
                    r.jac = jac;
                    r.live = r.cost.is_finite() && !(r.cost <= tol * tol || stationary(&jac, res, &u, k, stat(r.cost))) && r.advance(yt, k);
                }
                runs.push(r);
            }
        }
        // 前進差分の向き（上の端なら内側へ）
        let step = |t: f64| if t + DELTA <= 1.0 { DELTA } else { -DELTA };
        let mut us = Vec::new();
        let mut vals = Vec::new();
        let mut live: Vec<usize> = Vec::new();
        let mut need: Vec<usize> = Vec::new();
        // 出発点を BATCH 本ずつ、最後まで進める（反復ごとに全部の出発点をめぐると、出発点の状態がキャッシュに
        // 収まらない。出発点どうしは独立で、式の値も点ごとなので、答えは同じ）
        for first in (0..runs.len()).step_by(BATCH) {
            live.clear();
            live.extend(first..(first + BATCH).min(runs.len()));
            for _ in 0..=LM_ITERS {
                live.retain(|&i| runs[i].live);
                if live.is_empty() {
                    break;
                }
                // (A) 次の点
                us.clear();
                us.extend(live.iter().map(|&i| runs[i].trial));
                self.eval(&us, &mut vals);
                need.clear();
                for (slot, &i) in live.iter().enumerate() {
                    let r = &mut runs[i];
                    let g = vals[slot];
                    let y = self.target(ys[r.y]);
                    let res = subn(y, g);
                    let cost = dotn(res, res);
                    let first = r.cost == f64::INFINITY;
                    if cost < r.cost {
                        // 採る（NaN は採らない）。μ は、見込みどおりに減ったか（比 ρ）で決める（Nielsen）
                        let mut newton = false;
                        if !first {
                            let rho = if r.pred > 0.0 { (r.cost - cost) / r.pred } else { 0.0 };
                            newton = r.mu <= GN_MU && rho >= 0.25;
                            r.mu = (r.mu * (1.0 / 3.0f64).max(1.0 - (2.0 * rho - 1.0).powi(3))).max(1e-15);
                            r.nu = 2.0;
                        }
                        let moved = (0..k).map(|c| (r.trial[c] - r.u[c]).abs()).fold(0.0, f64::max);
                        // 断面: 小さい歩幅で止めるのは、距離がもう縮まないとき（たたみ・面の上）だけ。切り口の中の点は残差が
                        // 2 乗の速さで 0 へ向かうが、4 つ目の残差の分だけ歩幅が小さく、距離 τ に届く前に止まっていた
                        let settled = self.cut.is_none() || cost > 0.25 * r.cost;
                        // 断面は、遠い点（[`ROUGH`]）でも歩幅の目安をゆるめない: 4 つ目の残差の曲がり（ω 倍）で、超平面に沿って
                        // 進む歩幅は小さく刻まれる（デュオシリンダーの w = 0.999 で、w の山の向こう側の答えへ 0.001 ずつ進む）
                        let done = if self.cut.is_some() { STEP_DONE } else { STEP_DONE * stat(cost) / STATIONARY };
                        // 前の点のヤコビ行列が有れば（1 回目の計算でなければ）、2 階の項の更新に使う
                        r.back = (!first).then_some((r.u, r.cost));
                        r.u = r.trial;
                        r.g = g;
                        r.cost = cost;
                        // ほとんどガウス・ニュートンの歩幅が見込みどおりに十分小さくなったら、その先は調べない
                        // （止まった点の $J^\top r$ は 2 階の項 × 歩幅ほどで、[`STATIONARY`] の目安より小さい）
                        if cost <= tol * tol || (!first && moved < 1e-12) || (newton && settled && moved <= done) {
                            r.live = false;
                            continue;
                        }
                        need.push(i);
                    } else {
                        // 出発点そのものが計算できない・μ が大きくなりすぎた（もう動けない）
                        r.mu *= r.nu;
                        r.nu *= 2.0;
                        if first || r.mu > 1e10 {
                            r.live = false;
                            continue;
                        }
                        r.live = r.advance(y, k);
                    }
                }
                if need.is_empty() {
                    continue;
                }
                // (B) 採った点のヤコビ行列
                us.clear();
                for &i in &need {
                    let t = runs[i].u;
                    for c in 0..k {
                        let mut v = t;
                        v[c] += step(t[c]);
                        us.push(v);
                    }
                }
                self.eval(&us, &mut vals);
                for (slot, &i) in need.iter().enumerate() {
                    let r = &mut runs[i];
                    let g = r.g;
                    let old = r.jac;
                    for c in 0..k {
                        let d = step(r.u[c]);
                        let gc = vals[slot * k + c];
                        let v = [(gc[0] - g[0]) / d, (gc[1] - g[1]) / d, (gc[2] - g[2]) / d, (gc[3] - g[3]) / d];
                        // となりが計算できない向きには動かない
                        r.jac[c] = if finiten(v) { v } else { [0.0; 4] };
                    }
                    let y = self.target(ys[r.y]);
                    if let Some((back, cost)) = r.back {
                        r.secant(back, cost, &old, subn(y, r.g), k);
                    }
                    if stationary(&r.jac, subn(y, r.g), &r.u, k, stat(r.cost)) {
                        r.live = false;
                        continue;
                    }
                    r.live = r.advance(y, k);
                }
            }
        }
        let mut out: Vec<Option<Near>> = vec![None; ys.len()];
        for r in &runs {
            if !r.cost.is_finite() {
                continue;
            }
            let dist = r.cost.sqrt();
            if out[r.y].is_none_or(|n| dist < n.dist) {
                out[r.y] = Some(Near { u: r.u, g: r.g, dist, jac: r.jac });
            }
        }
        out
    }
}

impl Fitter<'_> {
    /// [`Fitter::nearest`] を、まず点ごとに最初の出発点だけで進め、答えが `enough` を満たさない点だけ残りの出発点で
    /// 進め直す（距離のいちばん小さい答えを取る）。出発点を全部いっぺんに進めるより、式の計算が少ない
    fn nearest_first(&self, ys: &[[f64; 3]], seeds: &[&[Seed]], tol: f64, rough: f64, enough: impl Fn(usize, &Near) -> bool) -> Vec<Option<Near>> {
        let first: Vec<&[Seed]> = seeds.iter().map(|s| &s[..s.len().min(1)]).collect();
        let mut out = self.nearest(ys, &first, tol, rough);
        let again: Vec<usize> = (0..ys.len()).filter(|&i| seeds[i].len() > 1 && !out[i].is_some_and(|nr| enough(i, &nr))).collect();
        if again.is_empty() {
            return out;
        }
        let ys2: Vec<[f64; 3]> = again.iter().map(|&i| ys[i]).collect();
        let rest: Vec<&[Seed]> = again.iter().map(|&i| &seeds[i][1..]).collect();
        for (&i, nr) in again.iter().zip(self.nearest(&ys2, &rest, tol, rough)) {
            if let Some(nr) = nr {
                if out[i].is_none_or(|o| nr.dist < o.dist) {
                    out[i] = Some(nr);
                }
            }
        }
        out
    }
}

/// [`Fitter::nearest`] の出発点。`known` は、その点の像とヤコビ行列が計算済みなら (G, J)
#[derive(Clone, Copy, Debug)]
struct Seed {
    u: [f64; MAXK],
    known: Option<(V4, [V4; MAXK])>,
}

impl Seed {
    fn at(u: [f64; MAXK]) -> Seed {
        Seed { u, known: None }
    }
}

/// [`Fitter::nearest`] の 1 本の反復
struct Run {
    y: usize,
    /// 採った点・その像・距離の 2 乗・ヤコビ行列（列 c は ∂G/∂u_c）
    u: [f64; MAXK],
    g: V4,
    cost: f64,
    jac: [V4; MAXK],
    /// 次に計算する点と、1 次式で見込んだ距離の 2 乗の減り
    trial: [f64; MAXK],
    pred: f64,
    /// 減衰 μ と、続けて退けたときに掛ける数 ν（Nielsen の決め方）
    mu: f64,
    nu: f64,
    /// 2 階の項 $A = -\sum_i r_i \nabla^2 G_i$ の見積もり（割線の対称ランク 1 更新。NL2SOL と同じ考え）。
    /// たたみ（像が折り返す所）の上の点は r が 0 にならず、この項が無いとガウス・ニュートンの歩幅が行き過ぎる
    second: [[f64; MAXK]; MAXK],
    /// 1 つ前に採った点と、そこの距離の 2 乗（そこのヤコビ行列は、次のヤコビ行列を求めるまで `jac` に残っている）
    back: Option<([f64; MAXK], f64)>,
    live: bool,
}

impl Run {
    /// 2 階の項の見積もりを、前の点 `back`（距離の 2 乗 `cost`、ヤコビ行列 `old`）から今の点への歩みで更新する
    /// （対称ランク 1）。割線の条件 $A s = -(J - J_{\text{old}})^\top r$（s は歩み、r は今の点の残差）。
    /// A は r に比例するので、先に残差の減った割合を掛けておく（像の上の点のように r が 0 へ向かうとき、前の大きな r で
    /// 見積もった A が残って歩幅を縮めない）。
    /// 断面の 4 つ目の行（$\sqrt\omega\,q_w$）は入れない: 残差の 4 つ目は切り口の中の点で 0 へ向かうが、途中の大きな残差 ×
    /// $\sqrt\omega$ で見積もった項が残って歩幅をゆがめ、切り口の中の点が距離 τ に届かずに止まっていた（デュオシリンダーの
    /// w = −0.75 の z ≈ 0。w が t₂ の向きに山になる所）
    fn secant(&mut self, back: [f64; MAXK], cost: f64, old: &[V4; MAXK], res: V4, k: usize) {
        let shrink = (self.cost / cost).sqrt();
        if shrink < 1.0 {
            for row in self.second.iter_mut().take(k) {
                for v in row.iter_mut().take(k) {
                    *v *= shrink;
                }
            }
        }
        let s: [f64; MAXK] = std::array::from_fn(|c| if c < k { self.u[c] - back[c] } else { 0.0 });
        let ss = (0..k).map(|c| s[c] * s[c]).sum::<f64>();
        if !(ss > 1e-20) {
            return;
        }
        let v: [f64; MAXK] = std::array::from_fn(|c| if c < k { -dot(sub(xyz(self.jac[c]), xyz(old[c])), xyz(res)) - (0..k).map(|j| self.second[c][j] * s[j]).sum::<f64>() } else { 0.0 });
        let vs = (0..k).map(|c| v[c] * s[c]).sum::<f64>();
        let vv = (0..k).map(|c| v[c] * v[c]).sum::<f64>();
        // 分母が小さいと更新が暴れる（対称ランク 1 のふつうの守り）
        if !(vs.abs() > 1e-8 * (vv * ss).sqrt()) {
            return;
        }
        for i in 0..k {
            for j in 0..k {
                self.second[i][j] += v[i] * v[j] / vs;
            }
        }
    }

    /// 採った点から次に計算する点を決める。もう動けなければ false
    fn advance(&mut self, y: V4, k: usize) -> bool {
        let res = subn(y, self.g);
        let d = lm_step(&self.jac, res, &self.u, (0.0, 1.0), k, self.mu, Some(&self.second));
        let trial: [f64; MAXK] = std::array::from_fn(|c| if c < k { (self.u[c] + d[c]).clamp(0.0, 1.0) } else { 0.0 });
        if (0..k).all(|c| (trial[c] - self.u[c]).abs() < 1e-13) {
            return false;
        }
        // 2 次の模型で見込む減り |r|² − |r − J δ|² − δᵀ A δ（δ は箱に収めた後の歩幅）
        let step: [f64; MAXK] = std::array::from_fn(|c| if c < k { trial[c] - self.u[c] } else { 0.0 });
        let mut jd = [0.0; 4];
        let mut curve = 0.0;
        for c in 0..k {
            for a in 0..4 {
                jd[a] += self.jac[c][a] * step[c];
            }
            for j in 0..k {
                curve += step[c] * self.second[c][j] * step[j];
            }
        }
        let left = subn(res, jd);
        self.pred = self.cost - dotn(left, left) - curve;
        self.trial = trial;
        true
    }
}

/// 端に張り付いて、下る向き（$J^\top r$ の成分 b）が外を向く成分か
fn pinned(u: f64, b: f64, (lo, hi): (f64, f64)) -> bool {
    (u <= lo && b < 0.0) || (u >= hi && b > 0.0)
}

/// 止まった点か: 動ける成分の $J^\top r$ が $\lVert J\rVert_F \lVert r\rVert$ の [`STATIONARY`] 倍以下（KKT の条件）。
/// $\lVert J\rVert$ は表示する 3 つの座標の行だけで測る（断面の 4 つ目の行は $\sqrt\omega$ 倍で大きく、入れると止める目安が
/// 千倍ゆるくなり、法線の向きがずれる）
fn stationary(jac: &[V4; MAXK], r: V4, u: &[f64; MAXK], k: usize, tol: f64) -> bool {
    let mut grad = 0.0;
    let mut norm = 0.0;
    for c in 0..k {
        let b = dotn(jac[c], r);
        let j3 = xyz(jac[c]);
        norm += dot(j3, j3);
        if !pinned(u[c], b, (0.0, 1.0)) {
            grad += b * b;
        }
    }
    grad <= tol * tol * norm * dotn(r, r)
}

/// レーベンバーグ・マーカートの 1 歩: $(J^\top J + A + \mu s I)\,\delta = J^\top r$（A は 2 階の項の見積もり `second`、
/// s は $J^\top J$ の対角の平均。たたみの近くで $J$ の列が 0 に近づいても、その向きの歩幅が暴れないよう、対角ではなく
/// 一様に足す）。箱 [lo, hi] の端に張り付いて外を向く成分は 0 に、端を越える成分は端までに固定して、残りを解き直す。
/// s は表示する 3 つの座標の行だけで測る（断面の 4 つ目の行 $\sqrt\omega\,\partial q_w$ は大きく、入れると超平面に沿う向きの
/// 減衰が大きすぎて進まない。超平面を離れる向きは 4 つ目の行が強く押さえる）
fn lm_step(jac: &[V4; MAXK], r: V4, u: &[f64; MAXK], bounds: (f64, f64), k: usize, mu: f64, second: Option<&[[f64; MAXK]; MAXK]>) -> [f64; MAXK] {
    let (lo, hi) = bounds;
    let mut a = [[0.0; MAXK]; MAXK];
    let mut b = [0.0; MAXK];
    for i in 0..k {
        b[i] = dotn(jac[i], r);
        for j in 0..k {
            a[i][j] = dotn(jac[i], jac[j]);
        }
    }
    let s = (0..k).map(|i| dot(xyz(jac[i]), xyz(jac[i]))).sum::<f64>() / k as f64;
    let damp = mu * s + 1e-12 * s.max(1e-300);
    if let Some(m) = second {
        for i in 0..k {
            for j in 0..k {
                a[i][j] += m[i][j];
            }
        }
    }
    // 固定した成分の歩幅: 端に張り付いて下る向きが外を向く成分は 0、解いた歩幅が箱の端を越える成分は端まで
    // （越えた分を後で切り捨てると、端のすぐ手前の成分に頼った歩幅がほとんど消えて、ほかの向きが動かない）
    let mut fixed: [Option<f64>; MAXK] = std::array::from_fn(|i| (i < k && pinned(u[i], b[i], bounds)).then_some(0.0));
    let mut d = [0.0; MAXK];
    for _ in 0..=k {
        let mut idx = [0usize; MAXK];
        let mut n = 0;
        for i in (0..k).filter(|&i| fixed[i].is_none()) {
            idx[n] = i;
            n += 1;
        }
        let mut ra = [[0.0; MAXK]; MAXK];
        let mut rb = [0.0; MAXK];
        for p in 0..n {
            rb[p] = b[idx[p]] - (0..k).filter_map(|j| fixed[j].map(|f| a[idx[p]][j] * f)).sum::<f64>();
            for q in 0..n {
                ra[p][q] = a[idx[p]][idx[q]];
            }
            ra[p][p] += damp;
        }
        d = std::array::from_fn(|i| fixed[i].unwrap_or(0.0));
        if let Some(x) = solve_small(ra, rb, n) {
            for p in 0..n {
                d[idx[p]] = x[p];
            }
        }
        let mut changed = false;
        for &i in &idx[..n] {
            if u[i] + d[i] > hi {
                fixed[i] = Some(hi - u[i]);
                changed = true;
            } else if u[i] + d[i] < lo {
                fixed[i] = Some(lo - u[i]);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    d
}

/// 小さな連立 1 次方程式 a x = b（n ≤ 4。部分ピボットのガウスの消去法）。解けなければ None
fn solve_small(mut a: [[f64; MAXK]; MAXK], mut b: [f64; MAXK], n: usize) -> Option<[f64; MAXK]> {
    for col in 0..n {
        let piv = (col..n).max_by(|&i, &j| a[i][col].abs().total_cmp(&a[j][col].abs()))?;
        if !(a[piv][col].abs() > 0.0) {
            return None;
        }
        a.swap(col, piv);
        b.swap(col, piv);
        for r in col + 1..n {
            let f = a[r][col] / a[col][col];
            for c in col..n {
                a[r][c] -= f * a[col][c];
            }
            b[r] -= f * b[col];
        }
    }
    let mut x = [0.0; MAXK];
    for r in (0..n).rev() {
        let s = b[r] - (r + 1..n).map(|c| a[r][c] * x[c]).sum::<f64>();
        x[r] = s / a[r][r];
    }
    x.iter().all(|v| v.is_finite()).then_some(x)
}

/// 出発点を並べて、ほぼ同じ所（どの向きも標本の 1 目の半分以内）の出発点を除き、先頭から `max` 個
fn distinct_starts(cand: impl IntoIterator<Item = [f64; MAXK]>, k: usize, div: usize, max: usize) -> Vec<[f64; MAXK]> {
    let near = 0.5 / div.max(1) as f64;
    let mut out: Vec<[f64; MAXK]> = Vec::with_capacity(max);
    for u in cand {
        if out.len() >= max {
            break;
        }
        if !out.iter().any(|v| (0..k).all(|c| (u[c] - v[c]).abs() <= near)) {
            out.push(u);
        }
    }
    out
}

/// 出発点を作るための、小箱の 1 次式（平行多面体の中心と生成ベクトル）。小箱の番号ごとに 1 回だけ作る
struct Models<'a, const D: usize> {
    painter: &'a Painter<'a, D>,
    blocks: &'a [Block],
    /// 小箱の番号ごとの 1 次式（まだ作っていなければ None、角が計算できない小箱は Some(None)）
    memo: Vec<Option<Option<([f64; D], [[f64; D]; MAXK])>>>,
    /// 小箱の番号ごとの [`Models::trust`]（まだなら NaN）
    trusts: Vec<f32>,
}

impl<'a, const D: usize> Models<'a, D> {
    fn new(painter: &'a Painter<'a, D>, blocks: &'a [Block]) -> Models<'a, D> {
        Models { painter, blocks, memo: vec![None; blocks.len()], trusts: vec![f32::NAN; blocks.len()] }
    }

    /// この小箱が塗った深さ（平行多面体の面まで）がこれより深ければ、その点は像の中と言える: $2(e + \sum_i |\beta_i|)$
    /// （β はふくらみ）。平行多面体は 1 次式の平行多面体を、向きごとに $e + \sum_i |\hat n \cdot \beta_i|$ だけ広げたもので、
    /// 像は 1 次式の平行多面体からその量より離れないので、像からのはみ出しはその 2 倍まで
    /// （細かさ N が小さく 1 目のセルの曲がりが大きいと、像の外の点を 0.5h より深く塗ることがある）。
    /// 断面は、切り口の帯を広げた 3 次元の幅の最大の 2 倍（[`section_cut`]）
    fn trust(&mut self, id: u32) -> f32 {
        let t = self.trusts[id as usize];
        if !t.is_nan() {
            return t;
        }
        let b = self.blocks[id as usize];
        let t = if Painter::<D>::SECTION {
            let painter = self.painter;
            let eps = 0.0;
            painter.corners(&b).and_then(|corner| {
                let (c, g) = painter.fit(&corner);
                painter.section_zono(&b, &corner, c, &g, eps)
            })
            .map_or(f32::INFINITY, |(_, t)| t as f32)
        } else {
            match self.model(id) {
                Some((_, g)) => {
                    let bulge = self.painter.bulges(&b, &g);
                    (2.0 * (b.e + bulge.iter().take(self.painter.k).map(|v| dotn(*v, *v).sqrt()).sum::<f64>())) as f32
                }
                None => f32::INFINITY,
            }
        };
        self.trusts[id as usize] = t;
        t
    }

    /// 小箱の 1 次式（中心 c と生成ベクトル g。角が計算できない小箱は None）
    fn model(&mut self, id: u32) -> Option<([f64; D], [[f64; D]; MAXK])> {
        let (painter, blocks) = (self.painter, self.blocks);
        *self.memo[id as usize].get_or_insert_with(|| {
            let b = blocks[id as usize];
            painter.corners(&b).map(|corner| painter.fit(&corner))
        })
    }

    /// 小箱の 1 次式 $c + \sum_l \lambda_l g_l$（$\lambda \in [-\frac12, \frac12]^k$）で y にいちばん近い点を、
    /// 媒介変数（[0, 1]^k）に直したものと、1 次式での距離。断面は [`Fitter::nearest`] と同じく、4 つ目の残差
    /// $\sqrt\omega\,(c - q_w)$ も入れる（切り口の上の点を出発点にする）
    fn start(&mut self, id: u32, y: [f64; 3]) -> Option<([f64; MAXK], f64)> {
        let (c, g) = self.model(id)?;
        let (painter, blocks) = (self.painter, self.blocks);
        let k = painter.k;
        // 残差の空間（[`V4`]）での 1 次式とヤコビ行列
        let to4 = |p: [f64; D]| -> V4 { [p[0], p[1], p[2], if Painter::<D>::SECTION { SQRT_OMEGA * p[D - 1] } else { 0.0 }] };
        let (c4, g4) = (to4(c), g.map(to4));
        let y4: V4 = [y[0], y[1], y[2], if Painter::<D>::SECTION { SQRT_OMEGA * painter.cut } else { 0.0 }];
        let model = |lam: &[f64; MAXK]| {
            let mut p = c4;
            for (l, gl) in g4.iter().enumerate().take(k) {
                for a in 0..4 {
                    p[a] += lam[l] * gl[a];
                }
            }
            p
        };
        // 凸な問題なので、端を固定しながらのガウス・ニュートンを数回
        let mut lam = [0.0; MAXK];
        for _ in 0..3 {
            let d = lm_step(&g4, subn(y4, model(&lam)), &lam, (-0.5, 0.5), k, 1e-3, None);
            let next: [f64; MAXK] = std::array::from_fn(|l| if l < k { (lam[l] + d[l]).clamp(-0.5, 0.5) } else { 0.0 });
            let moved = (0..k).map(|l| (next[l] - lam[l]).abs()).fold(0.0, f64::max);
            lam = next;
            // 出発点なので、細かく解ききらなくてよい（続きはいちばん近い点の反復がする。1 次式のずれ（2 階の項）は
            // 1 目の 1/1000 の誤差よりずっと大きい）
            if moved < 1e-3 {
                break;
            }
        }
        let p = model(&lam);
        let dist = dotn(subn(y4, p), subn(y4, p)).sqrt();
        let b = blocks[id as usize];
        let div = painter.div as f64;
        let u = std::array::from_fn(|l| {
            if l < k {
                (f64::from(b.lo[l]) + (lam[l] + 0.5) * f64::from(b.hi[l] - b.lo[l])) / div
            } else {
                0.0
            }
        });
        dist.is_finite().then_some((u, dist))
    }

    /// 格子点の出発点を `out` に足す: その点ととなり（6 方向。無ければ周りの 26 点）を塗った小箱のうち、中心が y に近い
    /// [`MAX_STARTS`] 個の 1 次式で、y に近いものから（ほぼ同じ所の出発点は 1 つにまとめる）
    fn starts_at(&mut self, g: &Grid, at: usize, out: &mut Vec<Seed>) {
        let y = g.point(at);
        let p = g.coords(at);
        let mut ids = [u32::MAX; 27];
        let mut n = 0;
        let take = |ids: &mut [u32; 27], n: &mut usize, q: [usize; 3]| {
            let id = g.cell[g.at(q[0], q[1], q[2])];
            if id != u32::MAX && !ids[..*n].contains(&id) {
                ids[*n] = id;
                *n += 1;
            }
        };
        take(&mut ids, &mut n, p);
        for a in 0..3 {
            if p[a] > 0 {
                let mut q = p;
                q[a] -= 1;
                take(&mut ids, &mut n, q);
            }
            if p[a] < g.m[a] {
                let mut q = p;
                q[a] += 1;
                take(&mut ids, &mut n, q);
            }
        }
        if n == 0 {
            for q in around(g, p) {
                take(&mut ids, &mut n, q);
            }
        }
        // 中心の近い小箱だけ 1 次式を解く
        let mut near: [(u32, f64); 27] = [(u32::MAX, f64::INFINITY); 27];
        for (slot, &id) in near.iter_mut().zip(&ids[..n]) {
            // 断面は、中心の隠れた座標と断面の値の差も足す
            let gap = |c: [f64; D]| if Painter::<D>::SECTION { (c[D - 1] - self.painter.cut).powi(2) } else { 0.0 };
            *slot = (id, self.model(id).map_or(f64::INFINITY, |(c, _)| dot(sub(y, xyz(c)), sub(y, xyz(c))) + gap(c)));
        }
        near[..n].sort_unstable_by(|a, b| a.1.total_cmp(&b.1));
        let mut cand = [([0.0; MAXK], f64::INFINITY); MAX_STARTS];
        let mut m = 0;
        for &(id, _) in near[..n].iter().take(MAX_STARTS) {
            if let Some(c) = self.start(id, y) {
                cand[m] = c;
                m += 1;
            }
        }
        cand[..m].sort_unstable_by(|a, b| a.1.total_cmp(&b.1));
        let (k, div) = (self.painter.k, self.painter.div);
        out.extend(distinct_starts(cand[..m].iter().map(|c| c.0), k, div, MAX_STARTS).into_iter().map(Seed::at));
    }
}

/// 格子点 p の周り（3 × 3 × 3。格子の中だけ。p 自身も含む）
fn around(g: &Grid, p: [usize; 3]) -> impl Iterator<Item = [usize; 3]> + '_ {
    let range = move |a: usize| p[a].saturating_sub(1)..=(p[a] + 1).min(g.m[a]);
    range(2).flat_map(move |l| range(1).flat_map(move |j| range(0).map(move |i| [i, j, l])))
}

/// 格子点 p の 6 方向のとなり（格子の中だけ）
fn neighbors6(g: &Grid, at: usize) -> impl Iterator<Item = usize> + '_ {
    let p = g.coords(at);
    (0..6).filter_map(move |s| {
        let (a, up) = (s / 2, s % 2 == 1);
        let mut q = p;
        if up {
            if q[a] == g.m[a] {
                return None;
            }
            q[a] += 1;
        } else {
            if q[a] == 0 {
                return None;
            }
            q[a] -= 1;
        }
        Some(g.at(q[0], q[1], q[2]))
    })
}

/// いちばん近い点で決めた中・外（Some(true) = 像の上、Some(false) = 外、None = 局所解・計算できない。塗る段のまま）
fn verdict(nr: &Near, h: f64, local: f64) -> Option<bool> {
    if nr.dist <= TAU * h {
        Some(true)
    } else if nr.dist <= local * h {
        Some(false)
    } else {
        None
    }
}

/// 帯の格子点ごとの値。格子点の番号から値の位置への表（無ければ u32::MAX）と、(格子点の番号, 値) の列
struct PointMap<T> {
    slot: Vec<u32>,
    vals: Vec<(usize, T)>,
}

impl<T> PointMap<T> {
    fn new(points: usize) -> PointMap<T> {
        PointMap { slot: vec![u32::MAX; points], vals: Vec::new() }
    }

    fn get(&self, at: usize) -> Option<&T> {
        let s = self.slot[at];
        (s != u32::MAX).then(|| &self.vals[s as usize].1)
    }

    fn insert(&mut self, at: usize, v: T) {
        match self.slot[at] {
            u32::MAX => {
                self.slot[at] = self.vals.len() as u32;
                self.vals.push((at, v));
            }
            s => self.vals[s as usize].1 = v,
        }
    }
}

/// 2.5 の 4: 帯（面の通る目の角）の格子点を、いちばん近い点で確かめる。中で φ < −h/2 の点は確かなので見ない。
/// 距離が τ 以下なら中、より大きければ外で、外の点には [`Herm`] を残し、φ を距離にする。
/// 塗る段と中・外が食い違う点があれば、その周りの目の角を帯に足して 1 回だけやり直す。
/// 食い違いは、塗る段の外（中）から 6 方向にたどれるものだけを受け入れる（像の中に孤立した外の点 = 泡を作らない）
fn band<const D: usize>(g: &mut Grid, painter: &Painter<D>, fit: &Fitter, dom: Domain) -> PointMap<Herm> {
    let h = g.h;
    let deep = (-0.5 * h) as f32;
    let blocks = std::mem::take(&mut g.blocks);
    let mut models = Models::new(painter, &blocks);
    // 確かめなくてよい点: 0.5h より深く、塗った小箱のはみ出しの見積もりよりも深い
    let sure = |g: &Grid, models: &mut Models<D>, at: usize| g.phi[at] < deep && g.cell[at] != u32::MAX && -g.phi[at] > models.trust(g.cell[at]);
    let mut seen = vec![false; g.phi.len()];
    let mut todo = Vec::new();
    let mixed = mixed_cells(g, dom);
    let m = g.m;
    for l in 0..m[2] {
        for j in 0..m[1] {
            for i in 0..m[0] {
                if !mixed[i + m[0] * (j + m[1] * l)] {
                    continue;
                }
                for mask in 0..8 {
                    let at = g.at(i + (mask & 1), j + (mask >> 1 & 1), l + (mask >> 2));
                    if !seen[at] {
                        seen[at] = true;
                        if !sure(g, &mut models, at) {
                            todo.push(at);
                        }
                    }
                }
            }
        }
    }
    let mut found: PointMap<Near> = PointMap::new(g.phi.len());
    probe(g, &mut models, fit, &todo, &mut found);
    // 食い違う点の周りを足して 1 回だけやり直す。断面は、食い違いが無くなるまで繰り返す（[`SECTION_ROUNDS`] 回まで）:
    // 隠れた座標が小箱の中で山・谷になる所（デュオシリンダーの w = 0.99 の t₂ = π/2 の近く）では、超平面が平行多面体の
    // 面とほとんど平行に交わり、切り口の帯を広げた分が 3 次元で何目にもなる（塗る段が 2〜4 目はみ出す）
    let rounds = if fit.cut.is_some() { SECTION_ROUNDS } else { 1 };
    let mut last = todo;
    for _ in 0..rounds {
        let mut more = Vec::new();
        for &at in &last {
            let Some(v) = found.get(at).and_then(|nr| verdict(nr, h, fit.local())) else { continue };
            if v != (g.phi[at] < 0.0) {
                for q in around(g, g.coords(at)) {
                    let b = g.at(q[0], q[1], q[2]);
                    if !seen[b] {
                        seen[b] = true;
                        if !sure(g, &mut models, b) {
                            more.push(b);
                        }
                    }
                }
            }
        }
        if more.is_empty() {
            break;
        }
        probe(g, &mut models, fit, &more, &mut found);
        last = more;
    }
    drop(models);
    g.blocks = blocks;
    retry(g, fit, &mut found);
    decide(g, &found, fit.local())
}

/// 塗る段で中なのに、いちばん近い点が離れていた点（外へ変える候補）のうち、答えが媒介変数の箱の面に止まり、
/// 反対の面の同じ所が同じ点に写る（角度の継ぎ目。$t_2 = 2\pi$ と $0$ など）ものを、反対の面から探し直す。
/// 継ぎ目の手前の局所解は、面の上や中の点を外としてしまう（局所解は外の証拠として弱い）。像の外の点の答えは、ふつう
/// 継ぎ目に止まらないので、探し直す点は少ない
fn retry(g: &Grid, fit: &Fitter, found: &mut PointMap<Near>) {
    let h = g.h;
    let tau = TAU * h;
    let k = fit.k;
    // (候補の格子点, 止まった向きを反対の面にした点)
    let mut flips: Vec<(usize, [f64; MAXK])> = Vec::new();
    for &(at, ref nr) in &found.vals {
        if !(g.phi[at] < 0.0 && verdict(nr, h, fit.local()) == Some(false)) {
            continue;
        }
        for c in 0..k {
            if nr.u[c] <= 0.0 || nr.u[c] >= 1.0 {
                let mut u = nr.u;
                u[c] = 1.0 - u[c];
                flips.push((at, u));
            }
        }
    }
    if flips.is_empty() {
        return;
    }
    // 反対の面の像が同じ点（距離 τ 以内）のものだけ出発点にする
    let us: Vec<[f64; MAXK]> = flips.iter().map(|f| f.1).collect();
    let mut vals = Vec::new();
    fit.eval(&us, &mut vals);
    let mut ats: Vec<usize> = Vec::new();
    let mut flat: Vec<Seed> = Vec::new();
    let mut ends: Vec<usize> = Vec::new();
    for (&(at, u), q) in flips.iter().zip(&vals) {
        let Some(nr) = found.get(at) else { continue };
        let d = subn(*q, nr.g);
        if !(dotn(d, d) <= tau * tau) {
            continue;
        }
        // flips は格子点ごとに並んでいる
        if ats.last() != Some(&at) {
            ats.push(at);
            ends.push(flat.len());
        }
        flat.push(Seed { u, known: None });
        *ends.last_mut().expect("今足した") = flat.len();
    }
    if ats.is_empty() {
        return;
    }
    let ys: Vec<[f64; 3]> = ats.iter().map(|&at| g.point(at)).collect();
    let seeds: Vec<&[Seed]> = ends.iter().enumerate().map(|(i, &e)| &flat[if i == 0 { 0 } else { ends[i - 1] }..e]).collect();
    let again = fit.nearest_first(&ys, &seeds, tau, 0.25 * h, |_, nr| nr.dist <= tau);
    for (&at, nr) in ats.iter().zip(again) {
        if let Some(nr) = nr {
            if found.get(at).is_none_or(|old| nr.dist < old.dist) {
                found.insert(at, nr);
            }
        }
    }
}

/// 格子点ごとにいちばん近い点を求めて `found` に入れる。像からはっきり（h/4 より）離れた点は粗く止める（[`ROUGH`]）
fn probe<const D: usize>(g: &Grid, models: &mut Models<D>, fit: &Fitter, pts: &[usize], found: &mut PointMap<Near>) {
    if pts.is_empty() {
        return;
    }
    let ys: Vec<[f64; 3]> = pts.iter().map(|&at| g.point(at)).collect();
    let mut flat: Vec<Seed> = Vec::with_capacity(pts.len() * MAX_STARTS);
    let mut ends: Vec<usize> = Vec::with_capacity(pts.len());
    for &at in pts {
        models.starts_at(g, at, &mut flat);
        ends.push(flat.len());
    }
    let seeds: Vec<&[Seed]> = ends.iter().enumerate().map(|(i, &e)| &flat[if i == 0 { 0 } else { ends[i - 1] }..e]).collect();
    // 像の上（距離 τ 以下）と分かった点は、ほかの出発点を試さなくてよい
    let tau = TAU * g.h;
    let near = fit.nearest_first(&ys, &seeds, tau, 0.25 * g.h, |_, nr| nr.dist <= tau);
    for (&at, nr) in pts.iter().zip(near) {
        if let Some(nr) = nr {
            found.insert(at, nr);
        }
    }
}

/// 帯の点 `pts` のうち印 `cand` の付いた点で、`seed`（点の番号と印）を満たす点から 6 方向に（`cand` の点だけを通って）
/// たどれるものに、印 `mark` を付ける
fn reachable(g: &Grid, flag: &mut [u8], pts: &[(usize, Near)], cand: u8, mark: u8, seed: impl Fn(usize, u8) -> bool) {
    let mut queue: Vec<usize> = Vec::new();
    for &(at, _) in pts {
        if flag[at] & cand != 0 && neighbors6(g, at).any(|b| seed(b, flag[b])) {
            queue.push(at);
        }
    }
    for &at in &queue {
        flag[at] |= mark;
    }
    while let Some(at) = queue.pop() {
        for b in neighbors6(g, at) {
            if flag[b] & cand != 0 && flag[b] & mark == 0 {
                flag[b] |= mark;
                queue.push(b);
            }
        }
    }
}

/// 確かめた結果から φ を直し、外の点の [`Herm`] を作る
fn decide(g: &mut Grid, found: &PointMap<Near>, local: f64) -> PointMap<Herm> {
    const TO_OUT: u8 = 1;
    const TO_IN: u8 = 2;
    const OUT: u8 = 4;
    const IN: u8 = 8;
    let h = g.h;
    let mut flag = vec![0u8; g.phi.len()];
    for &(at, ref nr) in &found.vals {
        let inside = g.phi[at] < 0.0;
        match verdict(nr, h, local) {
            Some(false) if inside => flag[at] |= TO_OUT,
            Some(true) if !inside => flag[at] |= TO_IN,
            _ => {}
        }
    }
    // 中→外は、外のまま残る点からたどれるものだけ。外→中は、中のまま残る点からたどれるものだけ
    let phi = &g.phi;
    reachable(g, &mut flag, &found.vals, TO_OUT, OUT, |b, f| !(phi[b] < 0.0) && f & TO_IN == 0);
    reachable(g, &mut flag, &found.vals, TO_IN, IN, |b, f| phi[b] < 0.0 && f & OUT == 0);
    let mut herm = PointMap::new(g.phi.len());
    for &(at, ref nr) in &found.vals {
        let inside = g.phi[at] < 0.0;
        let outside = if inside { flag[at] & OUT != 0 } else { flag[at] & IN == 0 };
        if flag[at] & IN != 0 {
            g.phi[at] = (-TAU * h) as f32;
        } else if outside && verdict(nr, h, local) == Some(false) {
            // 法線は表示する 3 つの座標の差の向き（外側の境界では |d| = 距離。断面の距離は 4 つ目の残差も含む）
            let d = sub(g.point(at), nr.q());
            let len = dot(d, d).sqrt();
            herm.insert(at, Herm { q: nr.q(), n: d.map(|v| v / len), u: nr.u, g: nr.g, jac: nr.jac });
            g.phi[at] = nr.dist as f32;
        }
    }
    herm
}

/// 2.5 の 5: 頂点を置く。頂点の目の 8 つの角のうち、外で [`Herm`] のある角の接平面から QEF。
/// 向きが 2・3 つ（辺・角）なら QEF の点、1 つ（なめらかな所）なら頂点を平面に下ろした点を、外へ h/2 ずらして
/// いちばん近い点で式の上へ（辺・角も、曲がった辺では QEF の点が少し外れるので、同じく寄せる。辺・角の法線の扇の中から
/// 寄せるので、行き先は辺・角のまま）。目を 0.5 目広げた箱から出たら元の位置のまま。
/// 2 つの頂点が同じ位置になったら（角の点を 2 つの目が取り合ったとき）、点を含む目の頂点だけを動かす（重なった頂点は、
/// 三角形がつぶれて面が閉じなくなるため）
fn place(mesh: &mut Mesh, at: &[[f64; 3]], g: &Grid, herm: &PointMap<Herm>, fit: &Fitter, div: usize) {
    let h = g.h;
    let k = fit.k;
    let count = at.len();
    // 頂点ごとの目
    let cells: Vec<[usize; 3]> = at.iter().map(|p| std::array::from_fn(|a| (p[a].floor().max(0.0) as usize).min(g.m[a] - 1))).collect();
    let near_cell = |x: [f64; 3], c: [usize; 3], margin: f64| {
        (0..3).all(|a| {
            let t = (x[a] - g.lo[a]) / h - c[a] as f64;
            t >= -margin && t <= 1.0 + margin
        })
    };
    // いちばん近い点をまとめて探す（頂点の番号・外へずらした点・出発点）
    let mut which: Vec<usize> = Vec::new();
    let mut ys = Vec::new();
    let mut flat: Vec<Seed> = Vec::with_capacity(count * MAX_STARTS);
    let mut ends: Vec<usize> = Vec::with_capacity(count);
    let near = 0.5 / div.max(1) as f64;
    for v in 0..count {
        let c = cells[v];
        let mut planes = [([0.0; 3], [0.0; 3]); 8];
        let mut us: [Option<&Herm>; 8] = [None; 8];
        let mut np = 0;
        for mask in 0..8 {
            let corner = g.at(c[0] + (mask & 1), c[1] + (mask >> 1 & 1), c[2] + (mask >> 2));
            if g.phi[corner] < 0.0 {
                continue;
            }
            if let Some(hm) = herm.get(corner) {
                planes[np] = (hm.q, hm.n);
                us[np] = Some(hm);
                np += 1;
            }
        }
        if np == 0 {
            continue;
        }
        let planes = &planes[..np];
        let mut n = [0.0; 3];
        let mut mass = [0.0; 3];
        for (q, pn) in planes {
            for a in 0..3 {
                n[a] += pn[a];
                mass[a] += q[a] / np as f64;
            }
        }
        let len = dot(n, n).sqrt();
        if !(len > 0.0) {
            continue;
        }
        let n = n.map(|v| v / len);
        let (x, rank) = mesh::crease::qef(planes);
        let base = if rank >= 2 && near_cell(x, c, 0.5) {
            x
        } else {
            // なめらかな所（と、QEF の点が目から離れた辺・角）: 頂点を、角のいちばん近い点の重心を通る平面に下ろす
            let p = g.world(at[v]);
            let off = dot(n, sub(p, mass));
            std::array::from_fn(|a| p[a] - n[a] * off)
        };
        let y: [f64; 3] = std::array::from_fn(|a| base[a] + n[a] * 0.5 * h);
        // 出発点: 角のいちばん近い点（像とヤコビ行列は計算済み）のうち、置きたい点に近いもの
        let us = &mut us[..np];
        let d2 = |hm: &Option<&Herm>| hm.map_or(f64::INFINITY, |hm| dot(sub(hm.q, base), sub(hm.q, base)));
        us.sort_unstable_by(|a, b| d2(a).total_cmp(&d2(b)));
        let from = flat.len();
        for hm in us.iter().flatten() {
            if flat.len() - from >= MAX_STARTS {
                break;
            }
            if !flat[from..].iter().any(|s| (0..k).all(|c| (hm.u[c] - s.u[c]).abs() <= near)) {
                flat.push(Seed { u: hm.u, known: Some((hm.g, hm.jac)) });
            }
        }
        which.push(v);
        ys.push(y);
        ends.push(flat.len());
    }
    let seeds: Vec<&[Seed]> = ends.iter().enumerate().map(|(i, &e)| &flat[if i == 0 { 0 } else { ends[i - 1] }..e]).collect();
    let mut target: Vec<Option<[f64; 3]>> = vec![None; count];
    // 最初の出発点の答えが、ずらした量の 1.5 倍以内で目の近くなら、ほかの出発点は試さない
    let enough = |s: usize, nr: &Near| nr.dist > TAU * h && nr.dist <= 0.75 * h && near_cell(nr.q(), cells[which[s]], 0.5);
    for (&v, nr) in which.iter().zip(fit.nearest_first(&ys, &seeds, 0.0, f64::INFINITY, enough)) {
        // ずらした点が像の中だった（へこんだ所）・遠すぎる答え・目から離れた答えは使わない
        if let Some(nr) = nr.filter(|nr| nr.dist > TAU * h && nr.dist <= LOCAL * h && near_cell(nr.q(), cells[v], 0.5)) {
            target[v] = Some(nr.q());
        }
    }
    // 同じ位置（f32 でビットまで同じ）に置く頂点が 2 つ以上あれば、点を含む目の頂点（無ければ最初の頂点）だけを動かす
    let key = |p: [f64; 3]| p.map(|v| (v as f32).to_bits());
    let mut owner: HashMap<[u32; 3], usize> = HashMap::default();
    owner.reserve(count);
    for v in 0..count {
        let Some(x) = target[v] else { continue };
        match owner.get(&key(x)) {
            None => {
                owner.insert(key(x), v);
            }
            Some(&w) => {
                if near_cell(x, cells[v], 0.0) && !near_cell(x, cells[w], 0.0) {
                    target[w] = None;
                    owner.insert(key(x), v);
                } else {
                    target[v] = None;
                }
            }
        }
    }
    for (v, t) in target.iter().enumerate() {
        if let Some(x) = t {
            for a in 0..3 {
                mesh.positions[3 * v + a] = crate::origin::pos32(x[a], a);
            }
        }
    }
    mesh::compute_normals(mesh);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 乱数（xorshift）
    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> f64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 >> 11) as f64 / (1u64 << 53) as f64
        }
        fn range(&mut self, a: f64, b: f64) -> f64 {
            a + (b - a) * self.next()
        }
    }

    fn det3(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> f64 {
        dot(a, cross(b, c))
    }

    /// 素朴な判定（線形計画）: $G\lambda = y - c$、$\lambda \in [-\frac12, \frac12]^4$ を満たす λ があるか。
    /// G（3 × 4、階数 3）の解は直線 $\lambda_0 + t v$（v は G の核）なので、各成分の条件から t の区間の共通部分を求める
    fn naive_inside(c: [f64; 3], g: &[[f64; 3]; 4], y: [f64; 3]) -> bool {
        let d = sub(y, c);
        // 核: v_i = (−1)^i det(i 番目の列を除いた 3 本)
        let v = [det3(g[1], g[2], g[3]), -det3(g[0], g[2], g[3]), det3(g[0], g[1], g[3]), -det3(g[0], g[1], g[2])];
        // 特解 λ₀ = Gᵀ w、(G Gᵀ) w = d
        let mut a = [[0.0; 3]; 3];
        for r in 0..3 {
            for s in 0..3 {
                a[r][s] = (0..4).map(|l| g[l][r] * g[l][s]).sum();
            }
        }
        let det = det3(a[0], a[1], a[2]);
        let col = |r: usize| [a[0][r], a[1][r], a[2][r]];
        let w = [det3(d, col(1), col(2)) / det, det3(col(0), d, col(2)) / det, det3(col(0), col(1), d) / det];
        let lam0: [f64; 4] = std::array::from_fn(|l| dot(g[l], w));
        let (mut from, mut to) = (f64::NEG_INFINITY, f64::INFINITY);
        for l in 0..4 {
            if v[l].abs() < 1e-300 {
                if lam0[l].abs() > 0.5 {
                    return false;
                }
                continue;
            }
            let (t0, t1) = ((-0.5 - lam0[l]) / v[l], (0.5 - lam0[l]) / v[l]);
            from = from.max(t0.min(t1));
            to = to.min(t0.max(t1));
        }
        from <= to
    }

    /// 平行多面体の判定（帯の共通部分）を、乱数の 4 本の生成ベクトルと 1,000 点で、線形計画の素朴な判定と比べる
    /// （境から 10⁻⁹ 以内の点は除く）
    #[test]
    fn zonotope_matches_linear_programming() {
        let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
        let mut checked = 0;
        for _ in 0..20 {
            let g: [[f64; 3]; 4] = std::array::from_fn(|_| std::array::from_fn(|_| rng.range(-1.0, 1.0)));
            let c: [f64; 3] = std::array::from_fn(|_| rng.range(-0.5, 0.5));
            let z = Zono::new(c, &g, 0.0, |_| 0.0).expect("乱数の 4 本は 3 次元を張る");
            assert_eq!(z.nf, 6);
            let ext: [f64; 3] = std::array::from_fn(|a| 0.5 * g.iter().map(|q| q[a].abs()).sum::<f64>());
            let (mut inside, mut outside) = (0, 0);
            for p in 0..1000 {
                // 半分は外接箱の中から、半分は c + Σ λ g（λ ∈ [−0.7, 0.7]。境の近くの中と外）から
                let y: [f64; 3] = if p % 2 == 0 {
                    std::array::from_fn(|a| c[a] + rng.range(-1.1, 1.1) * ext[a])
                } else {
                    let lam: [f64; 4] = std::array::from_fn(|_| rng.range(-0.7, 0.7));
                    std::array::from_fn(|a| c[a] + (0..4).map(|l| lam[l] * g[l][a]).sum::<f64>())
                };
                let s = z.slack(y);
                if s.abs() <= 1e-9 {
                    continue;
                }
                let want = naive_inside(c, &g, y);
                assert_eq!(s > 0.0, want, "g = {g:?}, c = {c:?}, y = {y:?}, 余り {s}");
                checked += 1;
                if want {
                    inside += 1;
                } else {
                    outside += 1;
                }
            }
            // 中と外の両方を見ている
            assert!(inside > 100 && outside > 100, "中 {inside}・外 {outside}");
        }
        assert!(checked > 19_000);
    }

    /// 素朴な判定（AC6。媒介変数 3 つ）: $G\lambda = y - c$（G は 3 × 3）をクラメルの公式で解き、$\lambda \in [-\frac12, \frac12]^3$ か
    fn naive_inside3(c: [f64; 3], g: &[[f64; 3]; 3], y: [f64; 3]) -> bool {
        let d = sub(y, c);
        let det = det3(g[0], g[1], g[2]);
        let lam = [det3(d, g[1], g[2]) / det, det3(g[0], d, g[2]) / det, det3(g[0], g[1], d) / det];
        lam.iter().all(|l| l.abs() <= 0.5)
    }

    /// AC6: 媒介変数 3 つの小箱の平行多面体（平行六面体。帯は 3 組）の判定を、乱数の 3 本の生成ベクトルと 1,000 点で、
    /// 1 次方程式を解く素朴な判定と比べる（[`zonotope_matches_linear_programming`] と同じ形。境から 10⁻⁹ 以内の点は除く）
    #[test]
    fn parallelepiped_matches_solving() {
        let mut rng = Rng(0x2545_f491_4f6c_dd1d);
        let mut checked = 0;
        for _ in 0..20 {
            let g: [[f64; 3]; 3] = std::array::from_fn(|_| std::array::from_fn(|_| rng.range(-1.0, 1.0)));
            let c: [f64; 3] = std::array::from_fn(|_| rng.range(-0.5, 0.5));
            let z = Zono::new(c, &g, 0.0, |_| 0.0).expect("乱数の 3 本は 3 次元を張る");
            assert_eq!(z.nf, 3);
            let ext: [f64; 3] = std::array::from_fn(|a| 0.5 * g.iter().map(|q| q[a].abs()).sum::<f64>());
            assert!((0..3).all(|a| (z.ext[a] - ext[a]).abs() <= 1e-12), "外接箱 {:?} / {ext:?}", z.ext);
            let (mut inside, mut outside) = (0, 0);
            for p in 0..1000 {
                let y: [f64; 3] = if p % 2 == 0 {
                    std::array::from_fn(|a| c[a] + rng.range(-1.1, 1.1) * ext[a])
                } else {
                    let lam: [f64; 3] = std::array::from_fn(|_| rng.range(-0.7, 0.7));
                    std::array::from_fn(|a| c[a] + (0..3).map(|l| lam[l] * g[l][a]).sum::<f64>())
                };
                let s = z.slack(y);
                if s.abs() <= 1e-9 {
                    continue;
                }
                let want = naive_inside3(c, &g, y);
                assert_eq!(s > 0.0, want, "g = {g:?}, c = {c:?}, y = {y:?}, 余り {s}");
                checked += 1;
                if want {
                    inside += 1;
                } else {
                    outside += 1;
                }
            }
            assert!(inside > 100 && outside > 100, "中 {inside}・外 {outside}");
        }
        assert!(checked > 19_000);
        // 平面の中だけの 3 本は平ら
        assert!(Zono::new([0.0; 3], &[[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 1.0, 0.0]], 0.0, |_| 0.0).is_none());
    }

    fn programs(srcs: &[&str]) -> Vec<Program> {
        programs_in(srcs, 4)
    }

    /// 媒介変数 k 個（t1〜tk）の式
    fn programs_in(srcs: &[&str], k: usize) -> Vec<Program> {
        let vars = ["t1", "t2", "t3", "t4"];
        srcs.iter().map(|s| Program::compile(&crate::parser::parse(s).unwrap(), &vars[..k]).unwrap()).collect()
    }

    /// いちばん近い点を 1 点だけ探す（出発点は {0.1, 0.5, 0.9}^k の 3^k 個。k は範囲の数）。(q, n, 距離)
    fn nearest_one(progs: &[Program], ranges: &[(f64, f64)], y: [f64; 3]) -> ([f64; 3], [f64; 3], f64) {
        let k = ranges.len();
        let view = View::identity(progs.len());
        let fit = Fitter { set: ProgramSet::new(progs), k, ranges, view: &view, cut: None };
        let grid = [0.1, 0.5, 0.9];
        let starts: Vec<[f64; MAXK]> = (0..3usize.pow(k as u32)).map(|i| std::array::from_fn(|c| if c < k { grid[i / 3usize.pow(c as u32) % 3] } else { 0.0 })).collect();
        let seeds: Vec<Seed> = starts.into_iter().map(Seed::at).collect();
        let nr = fit.nearest(&[y], &[&seeds], 1e-12, f64::INFINITY)[0].expect("いちばん近い点が無い");
        let n = if nr.dist > 0.0 { sub(y, nr.q()).map(|v| v / nr.dist) } else { [0.0; 3] };
        (nr.q(), n, nr.dist)
    }

    fn close3(a: [f64; 3], b: [f64; 3], tol: f64) -> bool {
        (0..3).all(|i| (a[i] - b[i]).abs() <= tol)
    }

    /// 位置・法線の許し（f32 の桁。止める条件 [`STATIONARY`] は法線の向きの誤差で、1e-9 ほどのずれは残る）
    const EPS: f64 = 1e-7;

    /// AC2 の単体のテスト: 正八胞体 xw = 0°（w の向きに写す）のいちばん近い点
    #[test]
    fn nearest_on_the_hypercube() {
        let progs = programs(&["t_1", "t_2", "t_3", "t_4"]);
        let ranges = [(-1.0, 1.0); 4];
        let (q, n, d) = nearest_one(&progs, &ranges, [2.0, 0.0, 0.0]);
        assert!(close3(q, [1.0, 0.0, 0.0], EPS) && close3(n, [1.0, 0.0, 0.0], EPS), "q = {q:?}, n = {n:?}");
        assert!((d - 1.0).abs() < EPS);
        // 像の中の点は距離 0
        let (_, _, d) = nearest_one(&progs, &ranges, [0.5, 0.5, 0.5]);
        assert!(d <= 1e-12, "距離 {d}");
        // 角の外: いちばん近い点は角、法線は対角線の向き
        let (q, n, _) = nearest_one(&progs, &ranges, [2.0, 2.0, 2.0]);
        let s = 1.0 / 3f64.sqrt();
        assert!(close3(q, [1.0; 3], EPS) && close3(n, [s; 3], EPS), "q = {q:?}, n = {n:?}");
    }

    /// AC2 の単体のテスト: デュオシリンダー（w の向きに写すと円柱 r ≤ 1, |z| ≤ 1）のいちばん近い点。
    /// 上の円板は、たたみ（t₂ = 0, 2π。媒介変数の箱の端でもある）と 2 次元の面の重なる所
    #[test]
    fn nearest_on_the_duocylinder() {
        let progs = programs(&["t_3*cos(t_1)", "t_3*sin(t_1)", "t_4*cos(t_2)", "t_4*sin(t_2)"]);
        let tau = 2.0 * std::f64::consts::PI;
        let ranges = [(0.0, tau), (0.0, tau), (0.0, 1.0), (0.0, 1.0)];
        let (q, n, _) = nearest_one(&progs, &ranges, [0.0, 0.0, 1.5]);
        assert!(close3(q, [0.0, 0.0, 1.0], EPS) && close3(n, [0.0, 0.0, 1.0], EPS), "q = {q:?}, n = {n:?}");
        let (q, n, _) = nearest_one(&progs, &ranges, [2.0, 0.0, 0.0]);
        assert!(close3(q, [1.0, 0.0, 0.0], EPS) && close3(n, [1.0, 0.0, 0.0], EPS), "q = {q:?}, n = {n:?}");
        // 下の円板（t₂ = π の、箱の中のたたみ）
        let (q, _, _) = nearest_one(&progs, &ranges, [0.3, 0.2, -1.2]);
        assert!(close3(q, [0.3, 0.2, -1.0], EPS), "q = {q:?}");
        // 中の点は距離 0
        let (_, _, d) = nearest_one(&progs, &ranges, [0.3, -0.4, 0.7]);
        assert!(d <= 1e-12, "距離 {d}");
    }

    /// AC6 の単体のテスト: 媒介変数 3 つの $(t_1, t_2, t_3^2)$（像は $[-1, 1]^2 \times [0, 1]$）。底 z = 0 は箱の中のたたみ
    /// （$t_3 = 0$ で $\det DG = 2t_3 = 0$。残差は 0 にならない）、上 z = 1 は箱の 2 つの面 $t_3 = \pm1$ が重なる所
    #[test]
    fn nearest_on_the_fold() {
        let progs = programs_in(&["t_1", "t_2", "t_3^2"], 3);
        let ranges = [(-1.0, 1.0); 3];
        let (q, n, d) = nearest_one(&progs, &ranges, [0.3, -0.2, -0.5]);
        assert!(close3(q, [0.3, -0.2, 0.0], EPS) && close3(n, [0.0, 0.0, -1.0], EPS), "q = {q:?}, n = {n:?}");
        assert!((d - 0.5).abs() < EPS);
        let (q, n, _) = nearest_one(&progs, &ranges, [0.3, 0.2, 1.5]);
        assert!(close3(q, [0.3, 0.2, 1.0], EPS) && close3(n, [0.0, 0.0, 1.0], EPS), "q = {q:?}, n = {n:?}");
        // 角の外（底の縁）: いちばん近い点は縁 (1, y, 0)
        let (q, _, _) = nearest_one(&progs, &ranges, [1.5, 0.1, -0.5]);
        assert!(close3(q, [1.0, 0.1, 0.0], EPS), "q = {q:?}");
        let (_, _, d) = nearest_one(&progs, &ranges, [0.2, 0.1, 0.4]);
        assert!(d <= 1e-12, "距離 {d}");
    }

    /// 区画を見て飛ばす・塗る点を減らす速さの工夫（決まった区画・中の区画）は、面を変えない: 粗い版は飛ばしても
    /// 飛ばさなくても同じメッシュ。寄せた版は、どちらも格子点の中・外が本当の像と同じ（面から 10⁻⁵ 以内の点は除く。面の上の点は
    /// 中でも外でも面は同じ所を通り、どちらになるかは、いちばん近い点の出発点が塗った小箱で変わる）。
    /// デュオシリンダーと、xw = 30° に回したもの（像は $|y| \le 1$, $|z| \le 1$, $|x| \le c\sqrt{1-y^2} + s\sqrt{1-z^2}$）。
    /// 正八胞体は 1 次式なので小箱 1 つで塗り終わり、飛ばす所が無い。N = 16 と M = 64 は、1 目のセルの曲がりのふくらみが
    /// 0.6h ほどになる組（ふくらみで像の外の点を 0.5h より深く塗っても、帯で確かめ直す: [`Models::trust`]）
    #[test]
    fn skipping_settled_tiles_keeps_the_mesh() {
        let (c, s) = (0.5 * 3f64.sqrt(), 0.5);
        let tau = 2.0 * std::f64::consts::PI;
        let ranges = vec![(0.0, tau), (0.0, tau), (0.0, 1.0), (0.0, 1.0)];
        // 本当の像までの距離のおおよそ（中なら正）。回したものの外の点は、x・y・z のどれか 1 つだけ動かして像に入る量の
        // 最小（円板の縁 |z| = 1 の近くでは縁が $\sqrt{\ }$ の速さで広がるので、x の余りより z の動きのほうがずっと短い）
        let plain = |p: [f64; 3]| 1.0 - (p[0] * p[0] + p[1] * p[1]).sqrt().max(p[2].abs());
        let turned = move |p: [f64; 3]| {
            let (x, y, z) = (p[0].abs(), p[1].abs(), p[2].abs());
            if y > 1.0 || z > 1.0 {
                return (1.0 - y).min(1.0 - z);
            }
            let f = (1.0 - y).min(1.0 - z).min(c * (1.0 - y * y).sqrt() + s * (1.0 - z * z).sqrt() - x);
            if f >= 0.0 {
                return f;
            }
            // 一方の円板の幅を使い切って、もう一方の座標を 0 へ寄せる量
            let shift = |w: f64, a: f64, other: f64| {
                let need = (x - a * (1.0 - other * other).sqrt()) / w;
                if need <= 1.0 { (1.0 - need * need).max(0.0).sqrt() } else { f64::NEG_INFINITY }
            };
            let dz = z - shift(s, c, y);
            let dy = y - shift(c, s, z);
            -(-f).min(dz.max(0.0)).min(dy.max(0.0))
        };
        type Truth<'a> = &'a dyn Fn([f64; 3]) -> f64;
        let cases: [(Vec<String>, Truth); 2] = [
            (vec!["t_3*cos(t_1)".into(), "t_3*sin(t_1)".into(), "t_4*cos(t_2)".into(), "t_4*sin(t_2)".into()], &plain),
            (
                vec![format!("{c}*t_3*cos(t_1)-{s}*t_4*sin(t_2)"), "t_3*sin(t_1)".into(), "t_4*cos(t_2)".into(), format!("{s}*t_3*cos(t_1)+{c}*t_4*sin(t_2)")],
                &turned,
            ),
        ];
        let dom = Domain { lo: [-3.0; 3], hi: [3.0; 3] };
        let view = View::identity(4);
        for (srcs, truth) in &cases {
            let progs = programs(&srcs.iter().map(String::as_str).collect::<Vec<_>>());
            let src = sample(std::slice::from_ref(&progs), &ranges, 16);
            let pts = project_samples(&src.samples[0], src.dims, &view);
            let painter = Painter::new(&pts, src.k, src.div, dom);
            for fine in [false, true] {
                // (メッシュ, 塗った小箱の数, 本当の像と中・外が違う格子点の数)
                let run = |skip: bool| {
                    let Splat::Grid(mut g) = splat_with(&painter, dom, 64, fine, skip) else { panic!("{srcs:?}: 格子ができない") };
                    let painted = g.blocks.len();
                    let m = if fine {
                        let fit = Fitter { set: ProgramSet::new(&progs), k: src.k, ranges: &ranges, view: &view, cut: None };
                        let herm = band(&mut g, &painter, &fit, dom);
                        let (mut m, at) = nets(&g, dom);
                        place(&mut m, &at, &g, &herm, &fit, src.div);
                        m
                    } else {
                        nets(&g, dom).0
                    };
                    let wrong = (0..g.phi.len())
                        .filter(|&at| {
                            // 像から τ 以内の点は中と決めてあるので、面の近く（10⁻⁵ 以内）は除く
                            let f = truth(g.point(at));
                            f.abs() > 1e-5 && (f > 0.0) != (g.phi[at] < 0.0)
                        })
                        .count();
                    (m, painted, wrong, g.phi.iter().map(|&v| v < 0.0).collect::<Vec<bool>>())
                };
                let ((a, fast, wa, sa), (b, slow, wb, sb)) = (run(true), run(false));
                // 飛ばす工夫が実際に効いている
                assert!(fast < slow, "{srcs:?}・{fine}: 塗った小箱 {fast} / {slow}");
                assert!(!a.indices.is_empty());
                if fine {
                    assert_eq!((wa, wb), (0, 0), "{srcs:?}: 本当の像と中・外が違う格子点（飛ばす / 飛ばさない）");
                } else {
                    assert!(sa == sb, "{srcs:?}: 粗い版の中・外が違う");
                    assert!(a.indices == b.indices && a.positions == b.positions, "{srcs:?}: 粗い版のメッシュが違う");
                }
            }
        }
    }

    /// AC4: 区画を見て飛ばす・塗る点を減らす工夫は、断面（4 次元の標本・切り口の帯）でも面を変えない（外側の境界の
    /// [`skipping_settled_tiles_keeps_the_mesh`] と同じ確かめ）。デュオシリンダーの w = 0.6 は円柱 $r \le 1,\ |z| \le 0.8$、
    /// xw = 45° の正八胞体の w = 0.5 は箱 $(\pm(\sqrt2 - 0.5), \pm1, \pm1)$。粗い版はビットまで同じメッシュ、寄せた版は
    /// どちらも格子点の中・外が本当の切り口と同じ（面から 10⁻⁵ 以内は除く）
    #[test]
    fn section_skipping_keeps_the_mesh() {
        let tau = 2.0 * std::f64::consts::PI;
        let s2 = 0.5f64.sqrt();
        let a = 2f64.sqrt() - 0.5;
        let duo_truth = |p: [f64; 3]| 1.0 - (p[0] * p[0] + p[1] * p[1]).sqrt().max(p[2].abs() / 0.8);
        let cube_truth = move |p: [f64; 3]| (a - p[0].abs()).min(1.0 - p[1].abs()).min(1.0 - p[2].abs());
        type Truth<'a> = &'a dyn Fn([f64; 3]) -> f64;
        // (式, 範囲, q_x の行, q_w の行, 断面の値, 本当の切り口)
        let cases: [(Vec<&str>, Vec<(f64, f64)>, crate::mesh::ViewRow, crate::mesh::ViewRow, f64, Truth); 2] = [
            (
                vec!["t_3*cos(t_1)", "t_3*sin(t_1)", "t_4*cos(t_2)", "t_4*sin(t_2)"],
                vec![(0.0, tau), (0.0, tau), (0.0, 1.0), (0.0, 1.0)],
                (0.0, vec![1.0, 0.0, 0.0, 0.0]),
                (0.0, vec![0.0, 0.0, 0.0, 1.0]),
                0.6,
                &duo_truth,
            ),
            (vec!["t_1", "t_2", "t_3", "t_4"], vec![(-1.0, 1.0); 4], (0.0, vec![s2, 0.0, 0.0, -s2]), (0.0, vec![s2, 0.0, 0.0, s2]), 0.5, &cube_truth),
        ];
        let dom = Domain { lo: [-3.0; 3], hi: [3.0; 3] };
        for (srcs, ranges, xrow, wrow, cut, truth) in &cases {
            let mut view = View::identity(4);
            view.rows[0] = xrow.clone();
            let progs = programs(srcs);
            let src = sample(std::slice::from_ref(&progs), ranges, 16);
            let mut pts = Vec::new();
            project_section_into(&src.samples[0], src.dims, &view, wrow, &mut pts);
            let painter = Painter::new(&pts, src.k, src.div, dom).cut(*cut);
            for fine in [false, true] {
                let run = |skip: bool| {
                    let Splat::Grid(mut g) = splat_with(&painter, dom, 64, fine, skip) else { panic!("{srcs:?}: 格子ができない") };
                    let painted = g.blocks.len();
                    let m = if fine {
                        let fit = Fitter { set: ProgramSet::new(&progs), k: src.k, ranges, view: &view, cut: Some((wrow, *cut)) };
                        let herm = band(&mut g, &painter, &fit, dom);
                        let (mut m, at) = nets(&g, dom);
                        place(&mut m, &at, &g, &herm, &fit, src.div);
                        m
                    } else {
                        nets(&g, dom).0
                    };
                    let wrong = (0..g.phi.len())
                        .filter(|&at| {
                            let f = truth(g.point(at));
                            f.abs() > 1e-5 && (f > 0.0) != (g.phi[at] < 0.0)
                        })
                        .count();
                    (m, painted, wrong)
                };
                let ((a, fast, wa), (b, slow, wb)) = (run(true), run(false));
                assert!(!a.indices.is_empty());
                if fine {
                    assert_eq!((wa, wb), (0, 0), "{srcs:?}: 本当の切り口と中・外が違う格子点（飛ばす / 飛ばさない）");
                } else {
                    assert!(fast <= slow, "{srcs:?}: 塗った小箱 {fast} / {slow}");
                    assert!(a.indices == b.indices && a.positions == b.positions, "{srcs:?}: 粗い版のメッシュが違う");
                }
            }
        }
    }

    /// 検査の不具合 7: 極値をまたぐ 1 目のセル（デュオシリンダーの下の円板 z = −1 は t₂ = π のたたみ。N が奇数なら
    /// π はセルの中）では、生成ベクトルが短く 2 階差分のほうが長いので、ふくらみを使わない。粗い版の格子は、像の中の点を
    /// 外のままにする（円板が少しへこむ）。寄せる段の帯がそれを直し、どの格子点の中・外も本当の像（円柱 r ≤ 1, |z| ≤ 1）と
    /// 同じになる（面から 10⁻⁶ 以内の点は除く）
    #[test]
    fn band_fixes_the_dent_at_an_extremum_cell() {
        let tau = 2.0 * std::f64::consts::PI;
        let ranges = [(0.0, tau), (0.0, tau), (0.0, 1.0), (0.0, 1.0)];
        let progs = programs(&["t_3*cos(t_1)", "t_3*sin(t_1)", "t_4*cos(t_2)", "t_4*sin(t_2)"]);
        let dom = Domain { lo: [-3.0; 3], hi: [3.0; 3] };
        let view = View::identity(4);
        let src = sample(std::slice::from_ref(&progs), &ranges, 15);
        let pts = project_samples(&src.samples[0], src.dims, &view);
        let painter = Painter::new(&pts, src.k, src.div, dom);
        // 本当の中・外（面のすぐ近くは None）
        let truth = |p: [f64; 3]| {
            let d = ((p[0] * p[0] + p[1] * p[1]).sqrt() - 1.0).max(p[2].abs() - 1.0);
            (d.abs() > 1e-6).then_some(d < 0.0)
        };
        // M = 128（h ≈ 0.016）: へこみ（N = 15 で 1 − cos(π/15) ≈ 0.022）が z = −1 の次の格子の面に届く
        let Splat::Grid(mut g) = splat(&painter, dom, 128, true) else { panic!("格子ができない") };
        let h = g.h;
        // 粗い版のへこみ: 本当は中なのに外の点が、下の円板の近く（z = −1 の次の格子の面）にある
        let dented = (0..g.phi.len()).filter(|&at| {
            let p = g.point(at);
            !(g.phi[at] < 0.0) && truth(p) == Some(true) && p[2] < -1.0 + 1.5 * h && p[2] > -1.0 + 0.1 * h
        });
        assert!(dented.count() > 0, "へこみが無い（テストが不具合 7 を通っていない）");
        let fit = Fitter { set: ProgramSet::new(&progs), k: src.k, ranges: &ranges, view: &view, cut: None };
        band(&mut g, &painter, &fit, dom);
        let wrong: Vec<[f64; 3]> = (0..g.phi.len()).map(|at| (g.point(at), g.phi[at] < 0.0)).filter(|&(p, inside)| truth(p).is_some_and(|t| t != inside)).map(|(p, _)| p).collect();
        assert!(wrong.is_empty(), "中・外が本当と違う格子点 {} 個: {:?}", wrong.len(), &wrong[..wrong.len().min(6)]);
    }

    /// 段ごとの時間（5 回の最小。ミリ秒）を表にして出す。速さの直しで、どの段が重いかを見るため
    /// （`cargo test --release --features timing --lib apparent::tests::stage_times -- --nocapture --test-threads=1`）。
    /// T3（デュオシリンダー、回転なし）と T1 の 45°（正八胞体）を、`plot` と同じ細かさ（N = 25・M = 80・表示範囲 ±3）で
    #[test]
    #[cfg_attr(not(feature = "timing"), ignore = "timing")]
    fn stage_times() {
        let best = |f: &mut dyn FnMut()| {
            (0..5)
                .map(|_| {
                    let t = std::time::Instant::now();
                    f();
                    t.elapsed().as_secs_f64() * 1e3
                })
                .fold(f64::INFINITY, f64::min)
        };
        let tau = 2.0 * std::f64::consts::PI;
        // 画面と同じ回転・遠近法の射影（回転の番号は samples.ts の XW = 2・YZ = 4）
        let view = |rot: &[(usize, f64)], persp: f64| {
            let mut space = crate::equation::Space::basic(4, [0, 1, 2], vec![0.0; 4]);
            for &(k, deg) in rot {
                space.rotation[k] = deg.to_radians();
            }
            space.view(persp)
        };
        let duo = programs(&["t_3*cos(t_1)", "t_3*sin(t_1)", "t_4*cos(t_2)", "t_4*sin(t_2)"]);
        let cube = programs(&["t_1", "t_2", "t_3", "t_4"]);
        let (duo_r, cube_r) = (vec![(0.0, tau), (0.0, tau), (0.0, 1.0), (0.0, 1.0)], vec![(-1.0, 1.0); 4]);
        // (名前, 式, 範囲, 射影, 表示範囲の半分の幅)。3・4 つ目はサンプル「4次元の立方体の面 24 枚の回転」（xw は ▶ で回す途中の角度）と
        // 「デュオシリンダー」の設定
        // 媒介変数 3 つ（AC6）: T12 の (t₁, t₂, t₃²) と、曲がったたたみ（輪）。N は plot と同じ divisions(150, 3)
        let fold = programs_in(&["t_1", "t_2", "t_3^2"], 3);
        let ring = programs_in(&["(1+t_3^2)*cos(t_1)", "(1+t_3^2)*sin(t_1)", "t_2"], 3);
        let id3 = View::identity(3);
        let n3 = divisions(150, 3);
        let cases = [
            ("T3", duo.clone(), duo_r.clone(), view(&[], 0.0), 3.0, 25),
            ("T1 45°", cube.clone(), cube_r.clone(), view(&[(2, 45.0)], 0.0), 3.0, 25),
            ("遠近法の正八胞体", cube, cube_r, view(&[(2, 45.0), (4, 20.0)], 40.0), 2.5, 25),
            ("遠近法のデュオシリンダー", duo, duo_r, view(&[(2, 30.0), (4, 25.0)], 50.0), 2.0, 25),
            ("T12", fold, vec![(-1.0, 1.0); 3], id3.clone(), 3.0, n3),
            ("輪", ring, vec![(0.0, tau), (0.0, 1.0), (-1.0, 1.0)], id3, 3.0, n3),
        ];
        for (name, progs, ranges, view, half, div) in &cases {
            let dom = Domain { lo: [-half; 3], hi: [*half; 3] };
            let sets = std::slice::from_ref(progs);
            let t_sample = best(&mut || drop(sample(sets, ranges, *div)));
            let src = sample(sets, ranges, *div);
            let t_project = best(&mut || drop(project_samples(&src.samples[0], src.dims, view)));
            let pts = project_samples(&src.samples[0], src.dims, view);
            let painter = Painter::new(&pts, src.k, src.div, dom);
            let grid = |fine: bool| match splat(&painter, dom, 80, fine) {
                Splat::Grid(g) => g,
                _ => panic!("{name}: 格子ができない"),
            };
            let t_coarse = best(&mut || drop(grid(false)));
            let g = grid(false);
            let t_nets = best(&mut || drop(nets(&g, dom)));
            let t_fine = best(&mut || drop(grid(true)));
            let fit = Fitter { set: ProgramSet::new(progs), k: src.k, ranges, view, cut: None };
            // 帯は格子を書き換えるので、塗る段からやり直して、塗る段の分を引く
            let t_band = best(&mut || {
                let mut g = grid(true);
                drop(band(&mut g, &painter, &fit, dom));
            }) - t_fine;
            let mut g = grid(true);
            let herm = band(&mut g, &painter, &fit, dom);
            let t_place = best(&mut || {
                let (mut m, at) = nets(&g, dom);
                place(&mut m, &at, &g, &herm, &fit, src.div);
            });
            // 動かしている間の、間引いた標本（AC7）での塗る段と面
            let (cdiv, csamples) = src.level(false);
            let cpts = project_samples(&csamples[0], src.dims, view);
            let cpainter = Painter::new(&cpts, src.k, cdiv, dom);
            let cgrid = || match splat(&cpainter, dom, 80, false) {
                Splat::Grid(g) => g,
                _ => panic!("{name}: 格子ができない"),
            };
            let t_ccoarse = best(&mut || drop(cgrid()));
            let cg = cgrid();
            let t_cnets = best(&mut || drop(nets(&cg, dom)));
            eprintln!("{name}: 間引いた標本で 塗る {t_ccoarse:.1} / 面 {t_cnets:.1} ms（小箱 {}）", cg.blocks.len());
            let t_all_coarse = best(&mut || drop(boundary(&src, &Mode::Outline, view, dom, Quality { fine: false, cells: 80 })));
            let t_all_fine = best(&mut || drop(boundary(&src, &Mode::Outline, view, dom, Quality { fine: true, cells: 80 })));
            eprintln!(
                "{name}: 標本 {t_sample:.1} / 射影 {t_project:.1} / 塗る（粗い）{t_coarse:.1} / 面 {t_nets:.1} / 塗る（寄せる前）{t_fine:.1} / 帯 {t_band:.1} / 面と頂点 {t_place:.1} ms。\
                 boundary: 粗い（間引いた標本 N = {:?}）{t_all_coarse:.1}・寄せた {t_all_fine:.1} ms（小箱 {}・格子 {:?}）",
                src.coarse.as_ref().map(|c| c.0),
                g.blocks.len(),
                g.m
            );
        }
    }

    /// AC7: 間引いた標本（`Source::coarse`）は粗い版だけが使う。止まったとき（寄せる段まで）のメッシュは、間引いた標本を
    /// 持たない Source とビットまで同じ（外側の境界・断面）。粗い版は間引いた標本で描く（持たないときと三角形が違う）。
    /// 間引いた標本は、一様な $N_c$ の格子で計算し直したもの（端の点を含む）
    #[test]
    fn coarse_samples_leave_the_resting_mesh() {
        crate::mesh::set_fixed_timing(true);
        let tau = 2.0 * std::f64::consts::PI;
        let duo = programs(&["t_3*cos(t_1)", "t_3*sin(t_1)", "t_4*cos(t_2)", "t_4*sin(t_2)"]);
        let ranges = [(0.0, tau), (0.0, tau), (0.0, 1.0), (0.0, 1.0)];
        let src = sample(std::slice::from_ref(&duo), &ranges, 25);
        let (cdiv, coarse) = src.coarse.as_ref().expect("間引いた標本が無い");
        assert_eq!(*cdiv, 12);
        let want = sample(std::slice::from_ref(&duo), &ranges, 12);
        assert!(coarse[0].iter().zip(&want.samples[0]).all(|(a, b)| a.to_bits() == b.to_bits()), "間引いた標本が N = 12 の標本と違う");
        assert!(want.coarse.is_some_and(|c| c.0 == 8), "N = 12 の間引きは下限 8");
        let plain = Source { coarse: None, ..src.clone() };
        let mut space = crate::equation::Space::basic(4, [0, 1, 2], vec![0.0; 4]);
        space.rotation[2] = 30f64.to_radians();
        let view = space.view(0.0);
        let dom = Domain { lo: [-3.0; 3], hi: [3.0; 3] };
        let (_, row) = space.hidden_row().expect("隠れた座標");
        let same = |a: &Mesh, b: &Mesh| {
            a.indices == b.indices && a.positions.len() == b.positions.len() && a.positions.iter().zip(&b.positions).all(|(p, q)| p.to_bits() == q.to_bits())
        };
        for mode in [Mode::Outline, Mode::Section { row, value: 0.6, name: "w".into() }] {
            let fine = Quality { fine: true, cells: 80 };
            let (a, b) = (boundary(&src, &mode, &view, dom, fine).0, boundary(&plain, &mode, &view, dom, fine).0);
            assert!(!a.indices.is_empty() && same(&a, &b), "{mode:?}: 止まったときのメッシュが変わった");
            let coarse = Quality { fine: false, cells: 80 };
            let (a, b) = (boundary(&src, &mode, &view, dom, coarse).0, boundary(&plain, &mode, &view, dom, coarse).0);
            assert!(!a.indices.is_empty() && !same(&a, &b), "{mode:?}: 粗い版が間引いた標本を使っていない");
        }
        // 断面が空なら、説明の w の範囲は間引く前の標本から（動かしている間と止まったときで同じ数）
        let empty = Mode::Section { row: space.hidden_row().unwrap().1, value: 1.5, name: "w".into() };
        let hidden = |s: &Source, fine: bool| boundary(s, &empty, &view, dom, Quality { fine, cells: 80 }).1.hidden;
        assert_eq!(hidden(&src, false), hidden(&src, true));
        assert_eq!(hidden(&src, false), hidden(&plain, false));
    }

    /// AC6: 1 次式から外れた小箱で分ける向き（[`Painter::curved`]）。$(t_1, t_2, t_3^2)$ は t₃ だけ、輪 $((1 + t_3^2)\cos t_1, …, t_2)$ は
    /// t₁ と t₃、辺がまっすぐで中だけ曲がるねじれ $(t_1, t_2, t_1 t_2 + t_3)$ は全部の向き
    #[test]
    fn curved_directions() {
        let tau = 2.0 * std::f64::consts::PI;
        let dom = Domain { lo: [-3.0; 3], hi: [3.0; 3] };
        let cases: [(&[&str], [(f64, f64); 3], u8); 3] = [
            (&["t_1", "t_2", "t_3^2"], [(-1.0, 1.0); 3], 0b100),
            (&["(1+t_3^2)*cos(t_1)", "(1+t_3^2)*sin(t_1)", "t_2"], [(0.0, tau), (0.0, 1.0), (-1.0, 1.0)], 0b101),
            (&["t_1", "t_2", "t_1*t_2+t_3"], [(-1.0, 1.0); 3], u8::MAX),
        ];
        for (srcs, ranges, want) in cases {
            let progs = programs_in(srcs, 3);
            let src = sample(std::slice::from_ref(&progs), &ranges, 16);
            let pts = project_samples(&src.samples[0], src.dims, &View::identity(3));
            let painter = Painter::new(&pts, 3, 16, dom);
            let root = Block { lo: [0; MAXK], hi: [16, 16, 16, 0], e: 0.0 };
            assert_eq!(painter.curved(&root, 1e-3), want, "{srcs:?}");
        }
    }

    #[test]
    fn zonotope_box_and_flat() {
        // 軸に沿った 3 本と、平行な 4 本目: 箱 [−1, 1] × [−½, ½] × [−¼, ¼]（x は 1 + 1 = 2 の幅）
        let g = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 0.5], [1.0, 0.0, 0.0]];
        let z = Zono::new([0.0; 3], &g, 0.0, |_| 0.0).unwrap();
        assert!(z.slack([0.99, 0.0, 0.0]) > 0.0 && z.slack([1.01, 0.0, 0.0]) < 0.0);
        assert!(z.slack([0.0, 0.49, 0.24]) > 0.0 && z.slack([0.0, 0.0, 0.26]) < 0.0);
        assert!((z.slack([0.0; 3]) - 0.25).abs() < 1e-12);
        // 平面の中だけの 4 本は平ら
        let flat = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 1.0, 0.0], [2.0, -1.0, 0.0]];
        assert!(Zono::new([0.0; 3], &flat, 0.0, |_| 0.0).is_none());
    }
}
