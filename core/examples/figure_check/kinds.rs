//! 図の点検のうち、点を 1 本の式に入れ直せない種類: 微分方程式の解曲線・傾きの場・ベクトル場の矢印・点の列・像集合・
//! 範囲で重ねた領域・投影・4 次元以上の媒介変数表示・複素数の色。どれも、描く道と別の方法で正しい値を出して比べる。
//!
//! 行の 8 つ目の欄（`␞` 区切りの `鍵=値`）で、描くときの設定と、手で出した正しい形を渡せる:
//!
//! - 設定: `range=t;下;上`・`init=式␟式`（初期値の欄）・`start=式`（初期時刻）・`stack=文字;下;上`（範囲で重ねる）・`turn=組の番号;度`・
//!   `at=座標の番号;値`（断面）・`mode=1〜5`（複素数の見方）・`cut`（2D の切り口）
//! - 正しい形: `line=下;上;X(t);Y(t);Z(t)`・`face=下;上;下;上;X(u,v);Y;Z`・`dots=x;y;z`・`in=G(x,y,z)`（G ≤ 0 が塗り）・
//!   `slope=f(x,y)`・`field=P;Q;R`・`value=f(x,y)`（複素数の値）・`empty`（何も描かない）。同じ鍵をいくつも書くと、その和

use super::*;
use graph_core::equation::{compile_vars, rot_dims, Ode};
use graph_core::logic::Op;
use graph_core::parser::{Formula, SetE};
use graph_core::views::Look;

// ───────── 行の設定 ─────────

#[derive(Default)]
pub struct More {
    /// 媒介変数の範囲（名前・下と上の式）
    ranges: Vec<[String; 3]>,
    pub init: String,
    pub start: String,
    pub stacks: Vec<(String, f64, f64)>,
    turns: Vec<(usize, f64)>,
    at: Vec<(usize, f64)>,
    pub mode: u32,
    pub cut: bool,
    /// 座標系（極座標・球座標など）: 座標系の式・座標の名前・作る範囲
    pub coord: Option<Coord>,
    /// 注目する点も求める（`poi=…` のある行）
    pub marks: bool,
    /// 交点の相手の行
    pub partners: Vec<String>,
    pub truth: Vec<(String, Vec<String>)>,
}

pub struct Coord {
    pub map: String,
    pub names: String,
    pub ranges: [f64; 6],
}

impl More {
    pub fn read(text: &str) -> More {
        let mut m = More::default();
        for item in text.split('␞').filter(|s| !s.is_empty()) {
            let (key, value) = item.split_once('=').unwrap_or((item, ""));
            let cells: Vec<String> = value.split(';').map(|s| s.trim().to_string()).collect();
            let num = |k: usize| cells.get(k).and_then(|v| v.parse::<f64>().ok()).unwrap_or(f64::NAN);
            match key {
                "range" if cells.len() == 3 => m.ranges.push([cells[0].clone(), cells[1].clone(), cells[2].clone()]),
                "init" => m.init = value.replace('␟', "\n"),
                "start" => m.start = value.into(),
                "stack" => m.stacks.push((cells[0].clone(), num(1), num(2))),
                "turn" => m.turns.push((num(0) as usize, num(1).to_radians())),
                "at" => m.at.push((num(0) as usize, num(1))),
                "mode" => m.mode = num(0) as u32,
                "cut" => m.cut = true,
                "partner" => {
                    m.marks = true;
                    m.partners.push(value.into());
                }
                "coord" if cells.len() == 8 => m.coord = Some(Coord { map: cells[0].clone(), names: cells[1].clone(), ranges: std::array::from_fn(|k| num(k + 2)) }),
                _ => {
                    m.marks |= key == "poi" || key == "nopoi";
                    m.truth.push((key.into(), cells));
                }
            }
        }
        m
    }

    pub fn range(&self, var: &str, names: &[String], values: &[f64]) -> Option<(f64, f64)> {
        let [_, a, b] = self.ranges.iter().find(|r| r[0] == var)?;
        Some((number(a, names, values)?, number(b, names, values)?))
    }

    pub fn slices(&self, n: usize) -> Vec<f64> {
        (0..n).map(|k| self.at.iter().find(|a| a.0 == k).map_or(0.0, |a| a.1)).collect()
    }

    pub fn coord_ranges(&self, n: usize) -> Vec<f64> {
        (0..n).flat_map(|k| self.stacks.iter().find(|s| graph_core::equation::coord_index(&s.0) == Some(k)).map_or([f64::NAN; 2], |s| [s.1, s.2])).collect()
    }

    pub fn rotation(&self, n: usize) -> Vec<f64> {
        let m = rot_dims(n);
        (0..m * (m - 1) / 2).map(|k| self.turns.iter().filter(|t| t.0 == k).map(|t| t.1).sum()).collect()
    }

    /// 次の `plot` だけに効く設定
    pub fn install(&self) {
        graph_core::ode_init(&self.init);
        graph_core::ode_start(&self.start, false);
    }

    pub fn space(&self, r: &Row) -> Space {
        let mut s = Space::basic(r.dims, [0, 1, 2], self.slices(r.dims));
        s.rotation = self.rotation(r.dims);
        s.ranges = self.coord_ranges(r.dims).chunks(2).map(|c| c[0].is_finite().then_some((c[0], c[1]))).collect();
        s.param_ranges = self.stacks.iter().filter(|s| graph_core::equation::coord_index(&s.0).is_none()).cloned().collect();
        s.flat_slice = r.flat && self.cut;
        s.coord_names = self.coord.as_ref().and_then(|c| <[String; 3]>::try_from(c.names.split(',').map(String::from).collect::<Vec<_>>()).ok());
        use graph_core::functions::Func;
        s.complex_height = [None, Some(Func::Abs), Some(Func::Re), Some(Func::Im), Some(Func::Arg), None][self.mode.min(5) as usize];
        s.lift_param = self.mode == 5;
        s
    }
}

pub fn params(names: &[String], values: &[f64]) -> Params {
    names.iter().zip(values.chunks_exact(2)).map(|(n, v)| (n.clone(), Complex64::new(v[0], v[1]))).collect()
}

pub fn number(src: &str, names: &[String], values: &[f64]) -> Option<f64> {
    let p = compile_vars(src, &[], &params(names, values)).ok()?;
    Some(real(&p, &[])[0]).filter(|v| !v.is_nan())
}

/// 点の列（変数ごとの列）での値
pub fn real(p: &Program, cols: &[Vec<f64>]) -> Vec<f64> {
    let n = cols.first().map_or(1, Vec::len);
    let refs: Vec<&[f64]> = cols.iter().take(p.vars().len()).map(Vec::as_slice).collect();
    let mut out = vec![0.0; n];
    p.eval_batch_real(&refs, &mut out);
    out
}

// ───────── 見る向き（描く側の射影とは別に、行列を作り直す） ─────────

/// 元の座標の点 → 表示範囲の幅を 1 とした画面の点
struct Turn {
    rows: [Vec<f64>; 3],
    frame: Frame,
}

impl Turn {
    fn new(n: usize, angles: &[f64], frame: Frame) -> Turn {
        let d = rot_dims(n);
        let mut m: Vec<Vec<f64>> = (0..d).map(|i| (0..d).map(|j| f64::from(u8::from(i == j))).collect()).collect();
        let mut k = 0;
        for i in 0..d {
            for j in i + 1..d {
                let (s, c) = angles.get(k).copied().unwrap_or(0.0).sin_cos();
                k += 1;
                for col in 0..d {
                    let (a, b) = (m[i][col], m[j][col]);
                    (m[i][col], m[j][col]) = (c * a - s * b, s * a + c * b);
                }
            }
        }
        Turn { rows: [0, 1, 2].map(|a| m[a][..n].to_vec()), frame }
    }

    fn place(&self, p: &[f64]) -> P3 {
        let q: P3 = std::array::from_fn(|a| self.rows[a].iter().zip(p).filter(|(c, _)| **c != 0.0).map(|(c, v)| c * v).sum());
        if q.iter().all(|v| v.is_finite()) { self.frame.unit(q) } else { [f64::NAN; 3] }
    }
}

// ───────── 描いた図 ─────────

pub struct Drawn {
    /// 矢印（根元・先。表示範囲の幅を 1 とした座標）・札・色の範囲・線形写像の鍵・注目する点（marks.rs）
    pub arrows: Vec<[P3; 2]>,
    pub labels: Vec<(P3, String)>,
    pub layers: Vec<(String, Vec<P3>)>,
    pub range: Vec<f64>,
    /// 格子線用の座標（2D の値の塗りでは、3 つ目が値）
    pub grid: Vec<f32>,
    pub keys: Vec<f64>,
    pub poi: Vec<f64>,
    /// 線（NaN で切った並び）
    pub runs: Vec<Vec<P3>>,
    pub dots: Vec<P3>,
    pub tris: Vec<[P3; 3]>,
    /// 頂点（表示範囲の座標のまま）と、頂点ごとの色の値
    pub raw: Vec<P3>,
    pub complex: Vec<f32>,
    /// 塗りの境目・流線
    pub outline: Vec<Vec<P3>>,
    pub kind: String,
    pub ms: u128,
    flat: bool,
}

impl Drawn {
    pub fn new(mut m: MeshResult, frame: Frame, ms: u128) -> Drawn {
        let o = m.origin();
        let list = |v: &[f32]| -> Vec<P3> { v.chunks_exact(3).map(|p| if p[0].is_nan() { [f64::NAN; 3] } else { [0, 1, 2].map(|k| p[k] as f64 + o[k]) }).collect() };
        let split = |v: &[P3]| -> Vec<Vec<P3>> { v.split(|p| p[0].is_nan()).filter(|r| !r.is_empty()).map(|r| r.iter().map(|p| frame.unit(*p)).collect()).collect() };
        // 座標系の行は、移した先の点
        let or = |target: Vec<f32>, own: Vec<f32>| if target.is_empty() { own } else { target };
        let (raw, idx) = (list(&or(m.take_target(), m.positions())), m.indices());
        let extra = list(&or(m.take_extra_target(), m.take_extra()));
        let mut runs = if idx.is_empty() { split(&raw) } else { Vec::new() };
        runs.extend(split(&extra));
        let outline: Vec<Vec<P3>> = [list(&or(m.take_outline_target(), m.take_outline())), list(&or(m.take_outline_dashed_target(), m.take_outline_dashed()))].iter().flat_map(|l| split(l)).collect();
        let marks = or(m.take_marks_target(), m.take_marks());
        let mut dots: Vec<P3> = list(&marks).into_iter().filter(|p| !p[0].is_nan()).map(|p| frame.unit(p)).collect();
        // 長さの無い線は点
        runs.retain(|r| {
            let point = r.iter().all(|p| *p == r[0]);
            // 1 つだけの頂点は、画面に出ない（点は同じ点 2 つ）
            if point && r.len() > 1 {
                dots.push(r[0]);
            }
            !point
        });
        let tris: Vec<[P3; 3]> = idx.chunks_exact(3).map(|t| [0, 1, 2].map(|k| raw[t[k] as usize])).filter(|t| t.iter().all(|p| !p[0].is_nan())).map(|t| t.map(|p| frame.unit(p))).collect();
        let arrows = if m.vector_arrows() { marks::vectors(&outline, &tris, frame.flat) } else { Vec::new() };
        Drawn { arrows, labels: Vec::new(), layers: Vec::new(), range: m.value_range(), grid: m.grid_coords(), keys: m.linear_keys(), poi: graph_core::last_poi(), runs, dots, tris, complex: m.complex_values(), raw, outline, kind: m.kind().replace(['\t', '\n', '\r'], " "), ms, flat: frame.flat }
    }

    pub fn segments(&self) -> Vec<[P3; 3]> {
        self.runs.iter().flat_map(|r| r.windows(2).map(|w| [w[0], w[1], w[1]])).collect()
    }

    pub fn points(&self) -> Vec<[P3; 3]> {
        self.dots.iter().map(|p| [*p; 3]).collect()
    }
}

// ───────── 点の雲（像の標本）と、逆に戻す探し ─────────

/// 条件つきの写像 t ↦ 点。`ok` は標本・探しの点が条件を満たすか
struct Map<'a> {
    at: Box<dyn Fn(&[Vec<f64>]) -> Vec<P3> + 'a>,
    dims: usize,
    /// 探しで動かす幅（変数ごと。0 なら動かさない）
    step: Vec<f64>,
    seeds: Vec<(Vec<f64>, P3)>,
}

struct Cloud {
    cell: f64,
    bins: HashMap<[i32; 3], Vec<u32>>,
}

impl Cloud {
    fn new(points: &[(Vec<f64>, P3)], flat: bool) -> Cloud {
        let cell = if flat { 1.0 / 300.0 } else { 1.0 / 80.0 };
        let mut bins: HashMap<[i32; 3], Vec<u32>> = HashMap::new();
        for (k, (_, p)) in points.iter().enumerate().filter(|(_, p)| p.1.iter().all(|v| (-0.1..=1.1).contains(v))) {
            // 1 つの升に集まった標本は、ばらばらの 60 個まで（短い曲線・つぶれた像では、何万個も重なる）
            let bin = bins.entry(p.map(|v| (v / cell).floor() as i32)).or_default();
            if bin.len() < 200 && bin.iter().all(|j| dist(&points[*j as usize].1, p) > cell / 12.0) {
                bin.push(k as u32);
            }
        }
        Cloud { cell, bins }
    }

    /// 近い標本を、近い順にいくつか（`far` まで）
    fn near(&self, points: &[(Vec<f64>, P3)], q: &P3, far: f64, most: usize) -> Vec<(f64, usize)> {
        let c = q.map(|v| (v / self.cell).floor() as i32);
        let rings = (far / self.cell).ceil() as i32 + 1;
        let mut out: Vec<(f64, usize)> = Vec::new();
        for ring in 0..=rings {
            for x in -ring..=ring {
                for y in -ring..=ring {
                    for z in -ring..=ring {
                        if x.abs().max(y.abs()).max(z.abs()) == ring {
                            out.extend(self.bins.get(&[c[0] + x, c[1] + y, c[2] + z]).into_iter().flatten().map(|&k| (dist(q, &points[k as usize].1), k as usize)));
                        }
                    }
                }
            }
            if out.len() >= most && ring > 0 {
                break;
            }
        }
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        out.truncate(most);
        out
    }
}

impl Map<'_> {
    /// 点 q から像までの距離（近い標本から、変数を動かす幅を縮めながら詰める）
    fn closest(&self, cloud: &Cloud, q: &P3, good: f64) -> f64 {
        let mut best = f64::INFINITY;
        for (d, k) in cloud.near(&self.seeds, q, 0.15, 5) {
            let (mut here, mut t) = (d, self.seeds[k].0.clone());
            let mut h = self.step.clone();
            let mut round = 0u64;
            while here > good && round < 90 {
                round += 1;
                // 座標の向きと、ばらばらの向き
                let tries: Vec<Vec<f64>> = (0..8 * self.dims as u64)
                    .map(|j| (0..self.dims).map(|c| t[c] + h[c] * if j < 2 * self.dims as u64 { if j / 2 == c as u64 { (j % 2) as f64 * 2.0 - 1.0 } else { 0.0 } } else { 2.0 * hash(round * 977 + j * 31 + c as u64) - 1.0 }).collect())
                    .collect();
                let cols: Vec<Vec<f64>> = (0..self.dims).map(|c| tries.iter().map(|t| t[c]).collect()).collect();
                let got = (self.at)(&cols).iter().map(|p| dist(p, q)).enumerate().filter(|(_, d)| d.is_finite()).min_by(|a, b| a.1.total_cmp(&b.1));
                match got {
                    Some((j, d)) if d < here => {
                        (here, t) = (d, tries[j].clone());
                        h.iter_mut().for_each(|h| *h *= 1.5);
                    }
                    _ => h.iter_mut().for_each(|h| *h *= 0.6),
                }
            }
            best = best.min(here);
            if best <= good {
                break;
            }
        }
        best
    }
}

/// 決まった乱数（0〜1）
pub fn hash(k: u64) -> f64 {
    let mut t = k.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x1234_5678_9abc_def1;
    t = (t ^ (t >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    t = (t ^ (t >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    ((t ^ (t >> 31)) >> 11) as f64 / (1u64 << 53) as f64
}

/// 像（いくつかの写像の和）と、描いた図を両側から比べる
fn image(maps: &[Map], d: &Drawn, frame: Frame, out: &mut Found) {
    let faces = !d.tris.is_empty();
    let levels = if faces && !frame.flat { FACE } else { LINE };
    let clouds: Vec<Cloud> = maps.iter().map(|m| Cloud::new(&m.seeds, frame.flat)).collect();
    let mut lines = d.segments();
    lines.extend(d.points());
    if frame.flat {
        lines.extend(d.outline.iter().flat_map(|r| r.windows(2).map(|w| [w[0], w[1], w[1]])));
    }
    // 描いた点 → 像
    let mut qs = if faces { over(&d.tris, frame) } else { Vec::new() };
    let fill = (faces && frame.flat).then(|| Near::new(d.tris.clone(), 1.0 / 8.0));
    if let Some(fill) = &fill {
        let n = 101;
        qs = (0..n * n).map(|k| [((k % n) as f64 + 0.377) / n as f64, ((k / n) as f64 + 0.411) / n as f64, 0.0]).filter(|q| fill.covers(q)).collect();
    }
    qs = thin(qs, 2500);
    qs.extend(thin(along(&lines, frame), 2500));
    out.drawn += qs.len();
    let mut hard = 0;
    for q in &qs {
        let good = levels[0];
        // はじめは標本との距離だけ。遠ければ詰める
        let mut best = f64::INFINITY;
        for (m, c) in maps.iter().zip(&clouds) {
            best = best.min(c.near(&m.seeds, q, good, 1).first().map_or(f64::INFINITY, |v| v.0));
        }
        if best > good && hard < 800 {
            hard += 1;
            for (m, c) in maps.iter().zip(&clouds).filter(|(m, _)| m.step.iter().any(|h| *h > 0.0)) {
                best = best.min(m.closest(c, q, good));
            }
        } else if best > good {
            out.drawn -= 1;
            continue;
        }
        for (k, l) in levels.into_iter().enumerate() {
            if best > l {
                out.off[k] += 1;
                let p = frame.world(*q);
                out.remark(k, || format!("像でない ({:.5}, {:.5}, {:.5})", p[0], p[1], p[2]));
            }
        }
    }
    // 像 → 描いた点
    let near = Near::new([lines, d.tris.clone()].concat(), levels[2] * 2.0);
    for m in maps {
        let inside: Vec<P3> = m.seeds.iter().map(|s| s.1).filter(|p| frame.inside(p, 2e-3)).collect();
        for q in thin(inside, 6000) {
            out.solutions += 1;
            if fill.as_ref().is_some_and(|f| f.covers(&q)) {
                continue;
            }
            let far = near.distance(&q);
            for (k, l) in levels.into_iter().enumerate() {
                if far > l {
                    out.lost[k] += 1;
                    let p = frame.world(q);
                    out.remark(k, || format!("図が無い ({:.5}, {:.5}, {:.5})", p[0], p[1], p[2]));
                }
            }
        }
    }
}

/// 媒介変数の箱からの写像（`sets` は元の座標の成分）
fn box_map<'a>(set: &'a [Program], ranges: &[(f64, f64)], turn: &'a Turn) -> Map<'a> {
    let dims = ranges.len();
    let clamp: Vec<(f64, f64)> = ranges.to_vec();
    let at = move |cols: &[Vec<f64>]| -> Vec<P3> {
        let cols: Vec<Vec<f64>> = cols.iter().zip(&clamp).map(|(c, r)| c.iter().map(|t| t.clamp(r.0.min(r.1), r.1.max(r.0))).collect()).collect();
        let comps: Vec<Vec<f64>> = set.iter().map(|p| real(p, &cols)).collect();
        (0..cols[0].len()).map(|k| turn.place(&comps.iter().map(|c| c[k]).collect::<Vec<_>>())).collect()
    };
    let n: usize = if dims == 1 { 60_000 } else { 200_000 };
    let side = (n as f64).powf(1.0 / dims as f64).floor() as usize;
    let ts: Vec<Vec<f64>> = (0..side.pow(dims as u32))
        .map(|k| {
            let mut k = k;
            (0..dims).map(|c| { let i = k % side; k /= side; ranges[c].0 + (ranges[c].1 - ranges[c].0) * i as f64 / (side - 1) as f64 }).collect()
        })
        .collect();
    let cols: Vec<Vec<f64>> = (0..dims).map(|c| ts.iter().map(|t| t[c]).collect()).collect();
    let got = at(&cols);
    let seeds = ts.into_iter().zip(got).filter(|(_, p)| !p[0].is_nan()).collect();
    Map { at: Box::new(at), dims, step: ranges.iter().map(|r| (r.1 - r.0).abs() / side as f64).collect(), seeds }
}

// ───────── 像集合: 条件を満たす乱数の点を写す ─────────

struct Clause {
    zero: Vec<Program>,
    /// 左 − 右 ≤ 0 と、厳密か
    below: Vec<(Program, bool)>,
    /// 左 − 右 ≠ 0
    apart: Vec<Program>,
}

/// 行の集合を、描く道とは別に読んで、標本の点の並びにする
fn set_maps<'a>(src: &str, defs: &str, ps: &Params, turn: &'a Turn) -> Option<Vec<Map<'a>>> {
    // ほかの行の定義（関数・集合の名前）を、読む間だけ入れる
    let mut rows = [src.to_string()];
    let _defs = graph_core::generic::install(defs, &mut rows, ps).ok()?;
    let src = &rows[0];
    let set = graph_core::parser::parse_set(src, &graph_core::expand::names()).ok()?;
    let mut sets = vec![set];
    let mut out = Vec::new();
    let mut steps = 0;
    while let Some(s) = sets.pop() {
        steps += 1;
        if steps > 40 {
            return None;
        }
        match s {
            SetE::Named(n) => sets.push(graph_core::expand::set_def(&n)?),
            SetE::Union(a, b) => sets.extend([*a, *b]),
            SetE::Builder { point, cond } => out.extend(builder(&point, &cond, ps, turn)?),
            _ => return None,
        }
    }
    Some(out)
}

/// 「または」で分けた条件ごとに 1 つの写像
fn builder<'a>(point: &graph_core::parser::Expr, cond: &Formula, ps: &Params, turn: &'a Turn) -> Option<Vec<Map<'a>>> {
    use graph_core::parser::{BinOp, Expr};
    let point = graph_core::expand::expand(point, ps).ok()?;
    let items = if let Expr::Tuple(v) = point { v } else { vec![point] };
    let cond = graph_core::expand::expand_big(cond, ps).ok()?;
    let coords = ["x", "y", "z"].map(String::from);
    let lits = graph_core::logic::clauses(&cond, &coords, &graph_core::expand::set_def).ok()?;
    let mut names = Vec::new();
    items.iter().chain(lits.iter().flatten().flat_map(|l| [&l.l, &l.r])).for_each(|e| e.collect_vars(&mut names));
    names.retain(|n| !ps.contains_key(n));
    names.dedup();
    let mut vars: Vec<&str> = Vec::new();
    names.iter().for_each(|n| if !vars.contains(&n.as_str()) { vars.push(n) });
    if vars.is_empty() || vars.len() > 4 || items.len() > 3 {
        return None;
    }
    if lits.len() > 300 {
        return None;
    }
    let mut out = Vec::new();
    for c in &lits {
        let comps: Vec<Program> = items.iter().map(|e| Program::compile_with(e, &vars, ps).ok()).collect::<Option<_>>()?;
        let mut k = Clause { zero: vec![], below: vec![], apart: vec![] };
        for l in c {
            let d = Expr::Bin(BinOp::Sub, Box::new(graph_core::expand::expand(&l.l, ps).ok()?), Box::new(graph_core::expand::expand(&l.r, ps).ok()?));
            let p = Program::compile_with(&d, &vars, ps).ok()?;
            match l.op {
                Op::Eq => k.zero.push(p),
                Op::Ne => k.apart.push(p),
                _ => k.below.push((p, l.op == Op::Lt)),
            }
        }
        out.push(clause_map(comps, k, vars.len(), turn, if lits.len() > 20 { 2_000 } else { 40_000 }));
    }
    Some(out)
}

/// 変数 1 つが整数という条件（sin(πx) = 0）なら、その変数
fn whole(p: &Program, dims: usize) -> Option<usize> {
    let used: Vec<usize> = (0..dims).filter(|&k| p.uses_var_index(k)).collect();
    let [k] = used[..] else { return None };
    let at = |v: f64| {
        let mut cols = vec![vec![0.0]; dims];
        cols[k] = vec![v];
        real(p, &cols)[0].abs()
    };
    ((-3..=40).all(|n| at(n as f64) < 1e-9) && at(0.5) > 0.1 && at(1.3) > 0.1).then_some(k)
}

fn clause_map<'a>(comps: Vec<Program>, clause: Clause, dims: usize, turn: &'a Turn, n: usize) -> Map<'a> {
    let integer: Vec<bool> = (0..dims).map(|k| clause.zero.iter().any(|p| whole(p, dims) == Some(k))).collect();
    let fixed: Vec<Program> = clause.zero.iter().filter(|p| whole(p, dims).is_none()).cloned().collect();
    let clauses = vec![clause];
    let holds = move |cols: &[Vec<f64>]| -> Vec<bool> {
        let n = cols[0].len();
        let mut any = vec![false; n];
        for c in &clauses {
            let mut ok = vec![true; n];
            for p in &c.zero {
                ok.iter_mut().zip(real(p, cols)).for_each(|(o, v)| *o &= v.abs() < 1e-7);
            }
            for (p, strict) in &c.below {
                ok.iter_mut().zip(real(p, cols)).for_each(|(o, v)| *o &= if *strict { v < 0.0 } else { v <= 1e-12 });
            }
            for p in &c.apart {
                ok.iter_mut().zip(real(p, cols)).for_each(|(o, v)| *o &= v != 0.0);
            }
            any.iter_mut().zip(ok).for_each(|(a, o)| *a |= o);
        }
        any
    };
    let at = move |cols: &[Vec<f64>]| -> Vec<P3> {
        let ok = holds(cols);
        let v: Vec<Vec<f64>> = comps.iter().map(|p| real(p, cols)).collect();
        (0..ok.len()).map(|k| if ok[k] { turn.place(&v.iter().map(|c| c[k]).collect::<Vec<_>>()) } else { [f64::NAN; 3] }).collect()
    };
    let mut seeds: Vec<(Vec<f64>, P3)> = Vec::new();
    let mut counter = 0u64;
    let mut rand = || { counter += 1; hash(counter) };
    for round in 0..12 {
        // 前半は広さを変えた箱から、後半は見つかった点のまわりから
        let ts: Vec<Vec<f64>> = (0..n)
            .map(|k| {
                let size = [0.5, 1.5, 4.0, 10.0, 30.0][k % 5];
                if round < 6 || seeds.is_empty() {
                    (0..dims).map(|_| size * (2.0 * rand() - 1.0)).collect()
                } else {
                    let s = &seeds[(rand() * seeds.len() as f64) as usize % seeds.len()].0;
                    let size = [0.01, 0.1, 0.5, 1.0, 3.0][k % 5];
                    s.iter().map(|v| v + size * (2.0 * rand() - 1.0)).collect()
                }
            })
            .collect();
        let mut cols: Vec<Vec<f64>> = (0..dims).map(|c| ts.iter().map(|t| t[c]).collect()).collect();
        if !fixed.is_empty() {
            descend(&fixed, &mut cols, &integer);
        }
        // 整数の変数は、いちばん近い整数。全部が整数なら、小さい組から順に全部
        let wholes = integer.iter().filter(|i| **i).count();
        if wholes == dims && fixed.is_empty() {
            let side = [0, n, 201, 35, 13][dims];
            let skip = round * n;
            for (k, c) in cols.iter_mut().enumerate() {
                c.iter_mut().enumerate().for_each(|(i, v)| {
                    let j = if dims == 1 { i + skip } else { (i + skip) / side.pow(k as u32) % side };
                    *v = if j % 2 == 0 { (j / 2) as f64 } else { -((j / 2 + 1) as f64) };
                });
            }
        } else {
            cols.iter_mut().zip(&integer).filter(|(_, i)| **i).flat_map(|(c, _)| c).for_each(|v| *v = v.round());
        }
        let got = at(&cols);
        seeds.extend((0..n).filter(|k| got[*k].iter().all(|v| (-0.05..=1.05).contains(v))).map(|k| (cols.iter().map(|c| c[k]).collect(), got[k])));
    }
    let step = (0..dims).map(|k| if fixed.is_empty() && !integer[k] { 0.05 } else { 0.0 }).collect();
    Map { at: Box::new(at), dims, step, seeds }
}

/// 等式を 1 本ずつ、勾配の向きに詰める（ニュートン法の繰り返し）。整数の条件 sin(πx) = 0 は、いちばん近い整数へ
fn descend(zero: &[Program], cols: &mut [Vec<f64>], integer: &[bool]) {
    let (n, dims) = (cols[0].len(), cols.len());
    for (c, _) in cols.iter_mut().zip(integer).filter(|(_, i)| **i) {
        c.iter_mut().for_each(|v| *v = v.round());
    }
    for _ in 0..40 {
        for p in zero {
            let f = real(p, cols);
            let h = 1e-6;
            let grad: Vec<Vec<f64>> = (0..dims)
                .map(|c| {
                    if integer[c] {
                        return vec![0.0; n];
                    }
                    let moved = |s: f64, cols: &[Vec<f64>]| { let mut m = cols.to_vec(); m[c].iter_mut().for_each(|v| *v += s); real(p, &m) };
                    moved(h, cols).iter().zip(moved(-h, cols)).map(|(a, b)| (a - b) / (2.0 * h)).collect()
                })
                .collect();
            for k in 0..n {
                let s: f64 = grad.iter().map(|g| g[k] * g[k]).sum();
                if s > 1e-20 && f[k].is_finite() {
                    (0..dims).for_each(|c| cols[c][k] -= (f[k] * grad[c][k] / s).clamp(-1.0, 1.0));
                }
            }
        }
    }
    // 整数にごく近い値は、整数に
    cols.iter_mut().flatten().for_each(|v| if (*v - v.round()).abs() < 1e-9 { *v = v.round() });
}

// ───────── 重ねた領域・投影: 動かす文字を総当たりして、解があるか ─────────

/// 点ごとに、動かす文字のどれかの値で F = 0（かつ G ≤ 0）になるか
struct Swept {
    zero: Option<Program>,
    below: Vec<Program>,
    /// 動かす文字の範囲（`prog` の変数の、画面の座標より後ろの分）
    ranges: Vec<(f64, f64)>,
    /// 画面の座標の数（2D の投影では 2 で、縦も動かす）
    shown: usize,
}

impl Swept {
    fn holds(&self, ps: &[P3]) -> Vec<bool> {
        let k = self.ranges.len();
        let n: usize = [0, 1201, 61, 17][k.min(3)];
        let grid: Vec<Vec<f64>> = (0..n.pow(k as u32))
            .map(|i| {
                let mut i = i;
                self.ranges.iter().map(|r| { let j = i % n; i /= n; r.0 + (r.1 - r.0) * j as f64 / (n - 1) as f64 }).collect()
            })
            .collect();
        ps.iter()
            .map(|p| {
                let mut cols: Vec<Vec<f64>> = (0..self.shown).map(|c| vec![p[c]; grid.len()]).collect();
                cols.extend((0..k).map(|c| grid.iter().map(|g| g[c]).collect::<Vec<_>>()));
                let below: Vec<Vec<f64>> = self.below.iter().map(|g| real(g, &cols)).collect();
                let fine = |i: usize| below.iter().all(|b| b[i] <= 0.0);
                let Some(zero) = &self.zero else { return (0..grid.len()).any(fine) };
                let f = real(zero, &cols);
                if k > 1 {
                    let (lo, hi) = f.iter().enumerate().filter(|(i, v)| v.is_finite() && fine(*i)).fold((f64::INFINITY, f64::NEG_INFINITY), |a, (_, v)| (a.0.min(*v), a.1.max(*v)));
                    return lo <= 0.0 && hi >= 0.0;
                }
                let value = |a: f64| real(zero, &[cols[..self.shown].iter().map(|c| vec![c[0]]).collect::<Vec<_>>(), vec![vec![a]]].concat())[0];
                let ok = |a: f64| self.below.iter().all(|g| real(g, &[cols[..self.shown].iter().map(|c| vec![c[0]]).collect::<Vec<_>>(), vec![vec![a]]].concat())[0] <= 1e-9);
                (0..n).any(|i| {
                    if f[i] == 0.0 && ok(grid[i][0]) {
                        return true;
                    }
                    if i + 1 < n && f[i].is_finite() && f[i + 1].is_finite() && (f[i] < 0.0) != (f[i + 1] < 0.0) {
                        let (mut a, mut b, mut fa, mut fb) = (grid[i][0], grid[i + 1][0], f[i], f[i + 1]);
                        for _ in 0..50 {
                            let m = 0.5 * (a + b);
                            let v = value(m);
                            if (v < 0.0) == (fa < 0.0) { (a, fa) = (m, v) } else { (b, fb) = (m, v) }
                        }
                        return fa.abs().max(fb.abs()) <= 1e-2 * f[i].abs().max(f[i + 1].abs()) && ok(a);
                    }
                    // 符号の変わらない谷（接する解）
                    if i > 0 && i + 1 < n && f[i].abs() < f[i - 1].abs() && f[i].abs() <= f[i + 1].abs() {
                        let (mut a, mut b) = (grid[i - 1][0], grid[i + 1][0]);
                        for _ in 0..60 {
                            let (u, v) = (a + 0.381_966 * (b - a), b - 0.381_966 * (b - a));
                            if value(u).abs() < value(v).abs() { b = v } else { a = u }
                        }
                        let m = 0.5 * (a + b);
                        return value(m).abs() <= 1e-10 * f[i - 1].abs().max(f[i + 1].abs()) && ok(m);
                    }
                    false
                })
            })
            .collect()
    }

    /// 2D の塗りとの比べ: 際（まわりの点で答えが分かれる所）は見ない
    fn fill(&self, d: &Drawn, frame: Frame, out: &mut Found) {
        let n = 61;
        let fill = Near::new(d.tris.clone(), 1.0 / 8.0);
        let lines = Near::new([d.segments(), d.points()].concat(), 2e-2);
        let tol = LINE[1];
        for k in 0..n * n {
            let q = [((k % n) as f64 + 0.377) / n as f64, ((k / n) as f64 + 0.411) / n as f64, 0.0];
            let ring: Vec<P3> = std::iter::once([0.0; 3]).chain([0, 1, 2, 3].map(|a| [[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]][a]).map(|v| [v[0], v[1], 0.0])).map(|v| frame.world([q[0] + tol * v[0], q[1] + tol * v[1], 0.0])).collect();
            let got = self.holds(&ring);
            let inside = got[0];
            if got.iter().any(|g| *g != inside) {
                continue;
            }
            let c = fill.covers(&q) || lines.distance(&q) < tol;
            *(if inside { &mut out.solutions } else { &mut out.drawn }) += 1;
            if c != inside {
                let p = frame.world(q);
                let list = if inside { &mut out.lost } else { &mut out.off };
                // 塗りの中身の間違いは、粗さでなく 2 段目までに数える
                list[0] += 1;
                list[1] += 1;
                out.remark(1, || format!("{} ({:.5}, {:.5})", if inside { "塗りが無い" } else { "余分な塗り" }, p[0], p[1]));
            }
        }
    }

    /// 3D の面との比べ: 面の点は、解のある所と無い所の境目（か、薄い面）。格子で見つけた境目に面があるか
    fn skin(&self, d: &Drawn, frame: Frame, out: &mut Found) {
        let dirs = directions(3);
        let qs: Vec<P3> = thin(over(&d.tris, frame).into_iter().filter(|q| frame.inside(q, 2e-2)).collect(), 250);
        out.drawn += qs.len();
        for q in &qs {
            for (k, tol) in FACE.into_iter().enumerate() {
                let ring: Vec<P3> = std::iter::once([0.0; 3]).chain(dirs.iter().copied()).map(|v| frame.world(std::array::from_fn(|c| q[c] + tol * v[c]))).collect();
                let got = self.holds(&ring);
                if got.iter().any(|g| *g != got[0]) {
                    break;
                }
                out.off[k] += 1;
                let p = frame.world(*q);
                out.remark(k, || format!("境目でない ({:.4}, {:.4}, {:.4})", p[0], p[1], p[2]));
            }
        }
        let n = 15usize;
        let at = |i: usize, j: usize, k: usize| -> P3 { [(i as f64 + 0.377) / n as f64, (j as f64 + 0.411) / n as f64, (k as f64 + 0.443) / n as f64] };
        let pts: Vec<P3> = (0..n * n * n).map(|m| at(m % n, m / n % n, m / n / n)).collect();
        let v = self.holds(&pts.iter().map(|q| frame.world(*q)).collect::<Vec<_>>());
        let mut pairs: Vec<(P3, P3, bool)> = Vec::new();
        for m in 0..pts.len() {
            for (step, last) in [(1, m % n), (n, m / n % n), (n * n, m / n / n)] {
                if last + 1 < n && v[m] != v[m + step] {
                    pairs.push((pts[m], pts[m + step], v[m]));
                }
            }
        }
        let step = pairs.len().div_ceil(300).max(1);
        let mut pairs: Vec<_> = pairs.into_iter().step_by(step).collect();
        for _ in 0..10 {
            let mid: Vec<P3> = pairs.iter().map(|(a, b, _)| lerp(a, b, 0.5)).collect();
            let got = self.holds(&mid.iter().map(|q| frame.world(*q)).collect::<Vec<_>>());
            pairs.iter_mut().zip(mid).zip(got).for_each(|((p, m), g)| if g == p.2 { p.0 = m } else { p.1 = m });
        }
        let near = Near::new(d.tris.clone(), FACE[2] * 2.0);
        covered(&near, &pairs.iter().map(|p| p.0).collect::<Vec<_>>(), frame, FACE, out);
    }
}

// ───────── 微分方程式 ─────────

/// 4 次のルンゲ・クッタ。1 歩と半分 2 歩の差で刻みを決め、画面で 1/600 より長くは進まない。止まった時刻までの点
fn solve(rhs: &[Program], t0: f64, y0: &[f64], t1: f64, limit: f64, tol: f64, show: &dyn Fn(f64, &[f64]) -> P3) -> Vec<(f64, Vec<f64>)> {
    let f = |t: f64, y: &[f64]| -> Vec<f64> {
        let mut cols: Vec<Vec<f64>> = y.iter().map(|v| vec![*v]).collect();
        cols.push(vec![t]);
        rhs.iter().map(|p| real(p, &cols)[0]).collect()
    };
    let add = |y: &[f64], k: &[f64], h: f64| -> Vec<f64> { y.iter().zip(k).map(|(a, b)| a + h * b).collect() };
    let step = |t: f64, y: &[f64], h: f64| -> Vec<f64> {
        let a = f(t, y);
        let b = f(t + h / 2.0, &add(y, &a, h / 2.0));
        let c = f(t + h / 2.0, &add(y, &b, h / 2.0));
        let d = f(t + h, &add(y, &c, h));
        (0..y.len()).map(|k| y[k] + h / 6.0 * (a[k] + 2.0 * b[k] + 2.0 * c[k] + d[k])).collect()
    };
    let mut out = vec![(t0, y0.to_vec())];
    let whole = t1 - t0;
    let (mut t, mut y, mut h) = (t0, y0.to_vec(), whole / 4000.0);
    for _ in 0..400_000 {
        if (t1 - t) * whole.signum() <= whole.abs() * 1e-13 {
            break;
        }
        if (t + h - t1) * whole.signum() > 0.0 {
            h = t1 - t;
        }
        let one = step(t, &y, h);
        let half = step(t, &y, h / 2.0);
        let two = step(t + h / 2.0, &half, h / 2.0);
        let err = one.iter().zip(&two).zip(&y).map(|((a, b), y)| (a - b).abs() / 15.0 / (1e-2 + y.abs().max(b.abs()))).fold(0.0, |a: f64, v| if v.is_nan() { f64::INFINITY } else { a.max(v) });
        let (p, q) = (show(t, &y), show(t + h, &two));
        let inside = [p, q].iter().any(|p| p.iter().all(|v| (-0.1..=1.1).contains(v)));
        if err <= tol && (!inside || dist(&p, &q) < 1.0 / 600.0) {
            t += h;
            y = two;
            out.push((t, y.clone()));
            if y.iter().any(|v| v.abs() > limit) {
                break;
            }
            h *= if err < tol / 40.0 { 1.6 } else { 1.0 };
            h = h.abs().min(whole.abs() / 1000.0) * whole.signum();
        } else {
            h *= 0.5;
            if h.abs() < 1e-13 * (1.0 + t.abs()) {
                break;
            }
        }
    }
    out
}

fn ode(o: &Ode, r: &Row, d: &Drawn, frame: Frame, t_range: (f64, f64), truth: &[(String, Vec<String>)], ps: &Params, out: &mut Found) {
    let turn = Turn::new(r.dims, &r.more.rotation(r.dims), frame);
    let show = |t: f64, y: &[f64]| -> P3 {
        let mut p = r.more.slices(r.dims);
        if let Some((x, _)) = o.one {
            p[x] = t;
        }
        o.coords.iter().zip(y).for_each(|(c, v)| if let Some(c) = c { p[*c] = *v });
        turn.place(&p)
    };
    let mut runs: Vec<Vec<P3>> = d.runs.clone();
    // 傾きの場: 終わりの、2 点だけの線分
    if let (Some(_), 1) = (o.one, o.rhs.len()) {
        let m = 20;
        let first = runs.iter().rposition(|r| r.len() != 2).map_or(0, |k| k + 1).max(runs.len().saturating_sub(m * m));
        let slopes = runs.split_off(first);
        let other = truth.iter().find(|t| t.0 == "slope").and_then(|t| compile_vars(&t.1[0], &["x", "y"], ps).ok());
        let f = |p: &P3| -> f64 {
            match &other {
                Some(g) => real(g, &[vec![p[0]], vec![p[1]]])[0],
                None => { let (x, u) = o.one.unwrap(); real(&o.rhs[0], &[vec![p[u]], vec![p[x]]])[0] }
            }
        };
        let mut seen = std::collections::HashSet::new();
        for s in &slopes {
            let (a, b) = (frame.world(s[0]), frame.world(s[1]));
            let c = lerp(&a, &b, 0.5);
            seen.insert([0, 1].map(|k| ((c[k] - frame.lo[k]) / frame.size[k] * m as f64).floor() as i64));
            let (x, u) = o.one.unwrap();
            out.drawn += 1;
            let want = f(&c);
            let (dx, du) = (b[x] - a[x], b[u] - a[u]);
            let off = ((du - want * dx) / (dx.hypot(du) * (1.0 + want * want).sqrt())).abs();
            for (k, l) in [1e-3, 1e-2, 5e-2].into_iter().enumerate() {
                if !(off <= l) && want.is_finite() {
                    out.off[k] += 1;
                    out.remark(k, || format!("傾きが違う ({:.4}, {:.4}): {} でなく {want}", c[0], c[1], du / dx));
                }
            }
        }
        if o.span.is_none() {
            for i in 0..m {
                for j in 0..m {
                    let p = frame.world([(i as f64 + 0.5) / m as f64, (j as f64 + 0.5) / m as f64, 0.0]);
                    if f(&p).is_finite() {
                        out.solutions += 1;
                        if !seen.contains(&[i as i64, j as i64]) {
                            out.lost = out.lost.map(|v| v + 1);
                            out.remark(2, || format!("傾きの線が無い ({:.4}, {:.4})", p[0], p[1]));
                        }
                    }
                }
            }
        }
    }
    let lines: Vec<[P3; 3]> = runs.iter().flat_map(|r| r.windows(2).map(|w| [w[0], w[1], w[1]])).chain(d.points()).collect();
    let near = Near::new(lines.clone(), LINE[2] * 2.0);
    // 手で出した解があれば、それと。無ければ独立に解いたもの
    let own: Vec<Vec<P3>> = truth
        .iter()
        .filter(|t| t.0 == "line")
        .filter_map(|t| curve(&t.1, ps, frame))
        .collect();
    let (mut whole, mut all) = (true, Vec::new());
    if !own.is_empty() {
        all = own;
    } else {
        let (lo, hi) = if o.one.is_some() { (frame.lo[0], frame.lo[0] + frame.size[0]) } else { t_range };
        let (lo, hi) = o.span.map_or((lo, hi), |(a, b)| (lo.max(a), hi.min(b)));
        let t0 = o.t0.unwrap_or(o.span.filter(|(a, b)| !(*a <= 0.0 && 0.0 <= *b)).map_or(0.0, |(a, b)| if a.is_finite() { a } else { b }));
        let reach = (0..3).map(|k| frame.lo[k].abs().max((frame.lo[k] + frame.size[k]).abs())).fold(1.0, f64::max);
        for init in &o.inits {
            if lo > hi {
                break;
            }
            let mut line = Vec::new();
            for t1 in [lo, hi] {
                let go = |tol: f64| solve(&o.rhs, t0, init, t1, 8.0 * reach, tol, &show);
                let (a, b) = if t1 == t0 { (vec![(t0, init.clone())], vec![(t0, init.clone())]) } else { (go(1e-12), go(1e-10)) };
                // 2 つの刻みで答えの分かれる所（カオス・不安定）から先は、どちらが正しいか言えない
                let mut k = 0;
                let agree = a.iter().take_while(|(t, y)| {
                    while k + 1 < b.len() && (b[k + 1].0 - t0).abs() <= (t - t0).abs() { k += 1; }
                    let p = show(*t, y);
                    !p.iter().all(|v| (-0.5..=1.5).contains(v)) || b[k.saturating_sub(1)..(k + 2).min(b.len())].windows(2).any(|w| to_segment(&p, &show(w[0].0, &w[0].1), &show(w[1].0, &w[1].1)) < 1e-4)
                }).count();
                whole &= agree + 2 >= a.len();
                let part: Vec<P3> = a[..agree].iter().filter(|(t, _)| *t >= lo - 1e-12 && *t <= hi + 1e-12).map(|(t, y)| show(*t, y)).collect();
                if t1 == lo { line = part.into_iter().rev().collect() } else { line.extend(part.into_iter().skip(usize::from(t0 >= lo && t0 <= hi))) }
            }
            if line.iter().all(|p| !p[0].is_nan()) && init.iter().all(|v| v.is_finite()) {
                all.push(line);
            }
        }
    }
    let reference: Vec<[P3; 3]> = all.iter().flat_map(|l| l.windows(2).map(|w| [w[0], w[1], w[1]])).collect();
    for l in &all {
        covered(&near, &thin(l.clone(), 6000), frame, LINE, out);
    }
    if whole && o.section.is_none() && o.boundary.is_none() {
        off_lines(&along(&lines, frame), &Near::new(reference, LINE[2] * 2.0), frame, out);
    }
}

pub fn off_lines(qs: &[P3], near: &Near, frame: Frame, out: &mut Found) {
    out.drawn += qs.len();
    for q in qs {
        let far = near.distance(q);
        for (k, l) in LINE.into_iter().enumerate() {
            if far > l {
                out.off[k] += 1;
                let p = frame.world(*q);
                out.remark(k, || format!("解でない ({:.5}, {:.5}, {:.5})", p[0], p[1], p[2]));
            }
        }
    }
}

/// `line=下;上;X;Y;Z` の点の並び
pub fn curve(c: &[String], ps: &Params, frame: Frame) -> Option<Vec<P3>> {
    let at = |k: usize| compile_vars(&c[k], &[], ps).ok().map(|p| real(&p, &[])[0]);
    let (a, b) = (at(0)?, at(1)?);
    let n = 20_000;
    let ts: Vec<f64> = (0..=n).map(|k| a + (b - a) * k as f64 / n as f64).collect();
    let comps: Vec<Vec<f64>> = c[2..].iter().map(|s| compile_vars(s, &["t"], ps).ok().map(|p| real(&p, &[ts.clone()]))).collect::<Option<_>>()?;
    Some((0..=n).map(|k| frame.unit([0, 1, 2].map(|i| comps.get(i).map_or(0.0, |c| c[k])))).filter(|p| p.iter().all(|v| v.is_finite())).collect())
}

// ───────── 矢印 ─────────

fn arrows(progs: &[Program], d: &Drawn, frame: Frame, truth: &[(String, Vec<String>)], ps: &Params, out: &mut Found) {
    let digits = |s: &str| s.split("本の矢印").next().and_then(|s| s.rsplit('·').next()).and_then(|s| s.trim().parse::<usize>().ok()).unwrap_or(0);
    let count = digits(&d.kind);
    let own: Option<Vec<Program>> = truth.iter().find(|t| t.0 == "field").and_then(|t| t.1.iter().map(|s| compile_vars(s, &["x", "y", "z"], ps).ok()).collect());
    let progs: &[Program] = own.as_deref().unwrap_or(progs);
    let f = |p: P3| -> P3 {
        let cols: Vec<Vec<f64>> = p.iter().map(|v| vec![*v]).collect();
        let v: P3 = std::array::from_fn(|k| progs.get(k).map_or(0.0, |g| real(g, &cols)[0]));
        if frame.flat { [v[0], v[1], 0.0] } else { v }
    };
    let (per, sides) = if frame.flat { (8, 0) } else if count > 4000 { (8 * 6 / 2 + 3 * 4, 6) } else { (4 * 8 + 3 * 6, 8) };
    if count == 0 || d.raw.len() < per * count {
        out.remark(0, || format!("矢印 {count} 本・頂点 {}", d.raw.len()));
        return;
    }
    let mut list = Vec::new();
    for i in 0..count {
        let v = &d.raw[i * per..(i + 1) * per];
        let (tail, tip) = if frame.flat { (lerp(&v[0], &v[1], 0.5), v[4]) } else {
            let m = sides * 3 / 4;
            let t = v[per - m..].iter().fold([0.0; 3], |a: P3, p| std::array::from_fn(|k| a[k] + p[k] / m as f64));
            (t, v[sides])
        };
        let c = lerp(&tail, &tip, 0.5);
        list.push((c, std::array::from_fn::<f64, 3, _>(|k| tip[k] - tail[k])));
    }
    let size = |v: &P3| v.iter().map(|x| x * x).sum::<f64>().sqrt();
    let most = list.iter().map(|a| size(&f(a.0))).fold(0.0, f64::max);
    let longest = list.iter().map(|a| size(&a.1)).fold(0.0, f64::max);
    for (c, v) in &list {
        let want = f(*c);
        let (m, l) = (size(&want), size(v));
        // 向き
        let turn = (0..3).map(|k| (v[k] / l - want[k] / m).powi(2)).sum::<f64>().sqrt();
        // 長さ: いちばん大きい所の 0.9 に対して 0.3 + 0.6 |F| / 最大
        let long = (l / longest - (0.3 + 0.6 * m / most) / 0.9).abs();
        out.drawn += 1;
        for (k, lim) in [2e-3, 2e-2, 1e-1].into_iter().enumerate() {
            if !(turn.max(long) <= lim) {
                out.off[k] += 1;
                out.remark(k, || format!("矢印 ({:.4}, {:.4}, {:.4}) 向き {turn:.4} 長さ {long:.4}", c[0], c[1], c[2]));
            }
        }
    }
    // 値のある所に矢印があるか（2D は矢印の間隔の格子、3D は 9 等分）
    let gap = list.iter().flat_map(|a| list.iter().take(200).map(move |b| size(&std::array::from_fn(|k| a.0[k] - b.0[k])))).filter(|d| *d > 1e-6 * frame.size[0]).fold(f64::INFINITY, f64::min);
    if gap.is_finite() && frame.flat && list.len() < 3000 {
        let near = |p: &P3| list.iter().any(|a| size(&std::array::from_fn(|k| a.0[k] - p[k])) < 0.75 * gap);
        for k in 0..900 {
            let p = frame.world([0.03 + 0.94 * hash(2 * k + 1), 0.03 + 0.94 * hash(2 * k + 2), 0.0]);
            // まわりがずっと値を持つ所だけ
            let ring = (0..8).map(|a| (a as f64 * TAU / 8.0).sin_cos()).map(|(s, c)| [p[0] + 0.8 * gap * c, p[1] + 0.8 * gap * s, 0.0]);
            if std::iter::once(p).chain(ring).all(|q| size(&f(q)).is_finite() && size(&f(q)) > 1e-6 * most) {
                out.solutions += 1;
                if !near(&p) {
                    out.lost = out.lost.map(|v| v + 1);
                    out.remark(2, || format!("矢印が無い ({:.4}, {:.4})", p[0], p[1]));
                }
            }
        }
    }
    // 流線: 途中の向きが場と同じか
    for w in d.outline.iter().flat_map(|r| r.windows(2)).step_by(7) {
        let (a, b) = (frame.world(w[0]), frame.world(w[1]));
        let want = f(lerp(&a, &b, 0.5));
        let v: P3 = std::array::from_fn(|k| b[k] - a[k]);
        let (m, l) = (size(&want), size(&v));
        if l < 1e-4 * frame.size[0] || !(m > 1e-9 * most) {
            continue;
        }
        let turn = (0..3).map(|k| (v[k] / l - want[k] / m).powi(2)).sum::<f64>().sqrt();
        out.drawn += 1;
        if turn.min(2.0 - turn) > 0.15 {
            out.off[0] += 1;
            out.remark(0, || format!("流線の向き ({:.4}, {:.4}, {:.4}) {turn:.3}", a[0], a[1], a[2]));
        }
    }
}

// ───────── 複素数の色 ─────────

/// 頂点の色の値（cos arg・sin arg・log₂|w|）から w を逆に求めて、f(x, y) と比べる。高さも
fn colors(prog: &Program, r: &Row, d: &Drawn, frame: Frame, out: &mut Found) {
    let c: Vec<&[f32]> = d.complex.chunks_exact(3).collect();
    if c.len() != d.raw.len() {
        out.remark(0, || format!("色の値 {} と頂点 {}", c.len(), d.raw.len()));
        return;
    }
    let keep: Vec<usize> = (0..c.len()).filter(|&k| !d.raw[k][0].is_nan() && c[k][0].is_finite()).collect();
    let cols: Vec<Vec<f64>> = [0, 1].map(|a| keep.iter().map(|&k| d.raw[k][a]).collect()).to_vec();
    let refs: Vec<&[f64]> = cols.iter().take(prog.vars().len()).map(Vec::as_slice).collect();
    let mut w = vec![Complex64::default(); keep.len()];
    prog.eval_batch(&refs, &mut w);
    for (w, &k) in w.iter().zip(&keep) {
        if !w.re.is_finite() || !w.im.is_finite() || w.norm() < 1e-9 {
            continue;
        }
        let (v, p) = (c[k], d.raw[k]);
        // 座標の f32 の丸めだけで値が大きく変わる所（零点・極・枝の切れ目のすぐそば）は見ない
        let rough = [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]].iter().any(|s| {
            let e = 2e-6 * frame.size[0];
            let (x, y) = ([p[0] + e * s[0]], [p[1] + e * s[1]]);
            let mut near = [Complex64::default()];
            prog.eval_batch(&[&x[..], &y[..]][..prog.vars().len()], &mut near);
            !((near[0] - w).norm() < 5e-4 * w.norm())
        });
        if rough {
            continue;
        }
        let arg = ((v[0] as f64 - w.re / w.norm()).powi(2) + (v[1] as f64 - w.im / w.norm()).powi(2)).sqrt();
        let size = (v[2] as f64 - w.norm().log2()).abs() * 0.5;
        let height = match r.more.mode { 1 => w.norm(), 2 => w.re, 3 => w.im, _ => w.arg() };
        let high = if frame.flat || (height - frame.lo[2]) / frame.size[2] > 1.0 || height < frame.lo[2] { 0.0 } else { (p[2] - height).abs() / frame.size[2] };
        // 偏角の高さの切れ目（±π）のそばは、どちらの側の値でもよい
        let high = if r.more.mode == 4 && (height.abs() - std::f64::consts::PI).abs() < 1e-3 { 0.0 } else { high };
        out.drawn += 1;
        for (l, lim) in [2e-3, 2e-2, 1e-1].into_iter().enumerate() {
            if arg.max(size).max(high) > lim {
                out.off[l] += 1;
                out.remark(l, || format!("色の値 ({:.5}, {:.5}) 偏角 {arg:.4} 大きさ {size:.4} 高さ {high:.4}", p[0], p[1]));
            }
        }
    }
}

// ───────── 入口 ─────────

fn told(what: &str, d: &Drawn, out: Found) -> String {
    let three = |v: [usize; 3]| v.map(|x| x.to_string()).join(",");
    let count = d.raw.iter().filter(|p| !p[0].is_nan()).count();
    format!("調べた\t{}{what}\t{count}\t{}\t{}\t{}\t{}\t{}\t{}\t{}", if d.flat { "2D " } else { "3D " }, d.ms, out.drawn, three(out.off), out.solutions, three(out.lost), out.worst.map_or(String::new(), |w| w.1), d.kind)
}

/// 曲線・面・領域のほかの種類と、真の形を書いた行。見ない行は None（今までの道へ）
pub fn answer(r: &Row, look: &Look, frame: Frame, names: &[String], values: &[f64], defs: &str) -> Option<String> {
    let ps = params(names, values);
    let truth = &r.more.truth;
    let mut out = Found::default();
    let turn = Turn::new(r.dims, &r.more.rotation(r.dims), frame);
    let vars = look.plot.param_vars();
    let span = |v: &str| graph_core::expand::param_range(v).or_else(|| r.more.range(v, names, values)).unwrap_or((0.0, TAU));
    let ranges: Vec<(f64, f64)> = vars.iter().map(|v| span(v)).collect();
    // 図を作ると定義が空になるので、集合は先に読む
    let sets = if truth.is_empty() && matches!(&look.plot, Plot::SetImage(_) | Plot::Multi(_)) { set_maps(r.src, defs, &ps, &turn) } else { None };
    let make = || {
        let t = Instant::now();
        draw(r.src, defs, names, values, &vars, r).map(|m| Drawn::new(m, frame, t.elapsed().as_millis()))
    };
    let failed = || Some("誤り\t描くとき".to_string());
    if let Plot::Ode(o) = &look.plot {
        let Some(d) = make() else { return failed() };
        ode(o, r, &d, frame, span("t"), truth, &ps, &mut out);
        return Some(told("微分方程式", &d, out));
    }
    if let Plot::Field { progs, rot: None, .. } = &look.plot {
        let Some(d) = make() else { return failed() };
        arrows(progs, &d, frame, truth, &ps, &mut out);
        return Some(told("矢印", &d, out));
    }
    if !truth.is_empty() {
        let Some(mut d) = make() else { return failed() };
        // 番号ごとの曲線・点の族は、絵の線と点
        if let Plot::Scene(s) = &look.plot {
            let list = |l: &graph_core::scene::Layer| -> Vec<Vec<P3>> { l.points.chunks_exact(3).map(|p| [p[0] as f64, p[1] as f64, p[2] as f64]).collect::<Vec<_>>().split(|p| p[0].is_nan()).filter(|r| !r.is_empty()).map(|r| r.iter().map(|p| frame.unit(*p)).collect()).collect() };
            d.runs.extend(s.lines.iter().flat_map(list));
            d.dots.extend(s.points.iter().flat_map(list).flatten());
            marks::scene(s, &mut d, frame);
        }
        known(truth, &ps, &d, frame, &mut out);
        marks::finish(truth, &d, frame, &mut out);
        return Some(told("答えの分かる形", &d, out));
    }
    match &look.plot {
        Plot::Explicit { prog, axis: 2, .. } if (1..=4).contains(&r.more.mode) => {
            let Some(d) = make() else { return failed() };
            colors(prog, r, &d, frame, &mut out);
            Some(told("複素数の色", &d, out))
        }
        Plot::SetImage(_) | Plot::Multi(_) if sets.is_some() => {
            let Some(d) = make() else { return failed() };
            let sets = sets.unwrap();
            image(&sets, &d, frame, &mut out);
            if !frame.flat && !d.tris.is_empty() && sets.iter().any(|m| m.dims > 2) {
                // 立体の像は面だけを描く
                (out.solutions, out.lost) = (0, [0; 3]);
            }
            Some(told("像集合", &d, out))
        }
        Plot::Solid { prog, ranges, pair: None, .. } if ranges.iter().all(|r| r.0.is_finite() && r.1.is_finite()) && ranges.len() <= 2 => {
            let Some(d) = make() else { return failed() };
            let s = Swept { zero: Some(prog.clone()), below: vec![], ranges: ranges.clone(), shown: 3 };
            if frame.flat { s.fill(&d, frame, &mut out) } else { s.skin(&d, frame, &mut out) }
            Some(told("重ねた領域", &d, out))
        }
        Plot::Implicit { prog, .. } if frame.flat && !r.more.cut && prog.vars().len() == 3 && prog.uses_var_index(2) => {
            let Some(d) = make() else { return failed() };
            Swept { zero: Some(prog.clone()), below: vec![], ranges: vec![(frame.lo[2], frame.lo[2] + frame.size[2])], shown: 2 }.fill(&d, frame, &mut out);
            Some(told("投影", &d, out))
        }
        Plot::System { eqs, cuts, .. } if frame.flat && !r.more.cut && eqs.len() <= 1 && eqs.iter().chain(cuts).any(|p| p.vars().len() == 3 && p.uses_var_index(2)) => {
            let Some(d) = make() else { return failed() };
            Swept { zero: eqs.first().cloned(), below: cuts.clone(), ranges: vec![(frame.lo[2], frame.lo[2] + frame.size[2])], shown: 2 }.fill(&d, frame, &mut out);
            Some(told("投影", &d, out))
        }
        // 媒介変数表示: 3 次元の 2D・3D の曲線と 3D の面は、今までの道（4 次元以上・回した行・立体・面の投影をここで）
        Plot::Curve { sets, .. } | Plot::Surface { sets, .. } | Plot::Volume { sets, .. } | Plot::Sheets { sets, .. }
            if r.dims > 3 || !r.more.turns.is_empty() || ranges.len() > 2 || (frame.flat && ranges.len() == 2) =>
        {
            if ranges.len() > 4 || ranges.iter().any(|r| !r.0.is_finite() || !r.1.is_finite()) || (frame.flat && r.more.cut) {
                return Some(format!("見ない\t媒介変数 {} 個\t{}", ranges.len(), look.kind));
            }
            let Some(d) = make() else { return failed() };
            let maps: Vec<Map> = sets.iter().take(40).map(|s| box_map(s, &ranges, &turn)).collect();
            image(&maps, &d, frame, &mut out);
            if ranges.len() > 2 && !frame.flat {
                // 立体は面だけを描くので、中の点に図が無いのは正しい
                (out.solutions, out.lost) = (0, [0; 3]);
            }
            Some(told(["", "曲線の射影", "面の射影", "立体の射影", "多変数の射影"][ranges.len()], &d, out))
        }
        _ => None,
    }
}

/// 手で出した形と、両側から比べる
fn known(truth: &[(String, Vec<String>)], ps: &Params, d: &Drawn, frame: Frame, out: &mut Found) {
    let lines: Vec<[P3; 3]> = d.segments().into_iter().chain(if d.tris.is_empty() && frame.flat { d.outline.iter().flat_map(|r| r.windows(2).map(|w| [w[0], w[1], w[1]])).collect() } else { Vec::new() }).collect();
    let near = Near::new([lines.clone(), d.points()].concat(), LINE[2] * 2.0);
    let mut reference: Vec<[P3; 3]> = Vec::new();
    let base = Turn::new(3, &[], frame);
    let faces: Vec<(Vec<Program>, Vec<(f64, f64)>)> = truth
        .iter()
        .filter(|t| t.0 == "face")
        .filter_map(|t| {
            let num = |k: usize| compile_vars(&t.1[k], &[], ps).ok().map(|p| real(&p, &[])[0]);
            let comps = t.1[4..].iter().map(|s| compile_vars(s, &["u", "v"], ps).ok()).collect::<Option<Vec<_>>>()?;
            Some((comps, vec![(num(0)?, num(1)?), (num(2)?, num(3)?)]))
        })
        .collect();
    let maps: Vec<Map> = faces.iter().map(|(c, r)| box_map(c, r, &base)).collect();
    if !maps.is_empty() {
        image(&maps, d, frame, out);
    }
    let mut lined = false;
    for (key, c) in truth {
        match key.as_str() {
            "line" => {
                lined = true;
                let Some(l) = curve(c, ps, frame) else { out.remark(2, || format!("読めない答え {c:?}")); out.off[2] += 1; continue };
                covered(&near, &thin(l.clone(), 6000), frame, LINE, out);
                reference.extend(l.windows(2).map(|w| [w[0], w[1], w[1]]));
            }
            "dots" => {
                lined = true;
                let at: P3 = std::array::from_fn(|k| c.get(k).and_then(|s| compile_vars(s, &[], ps).ok()).map_or(0.0, |p| real(&p, &[])[0]));
                let q = frame.unit(at);
                // 範囲を変えて流したとき（--zoom・--shift）の、外の点は見ない
                if !frame.inside(&q, 0.0) {
                    continue;
                }
                out.solutions += 1;
                // 点は、点として描いてあること
                let far = d.dots.iter().map(|p| dist(p, &q)).fold(f64::INFINITY, f64::min).min(if d.dots.is_empty() { near.distance(&q) } else { f64::INFINITY });
                for (k, l) in LINE.into_iter().enumerate() {
                    if far > l {
                        out.lost[k] += 1;
                        out.remark(k, || format!("点が無い ({:.5}, {:.5}, {:.5})", at[0], at[1], at[2]));
                    }
                }
                reference.push([q; 3]);
            }
            "in" => {
                let Ok(g) = compile_vars(&c[0], &["x", "y", "z"], ps) else { out.remark(2, || format!("読めない答え {c:?}")); out.off[2] += 1; continue };
                Swept { zero: None, below: vec![g], ranges: vec![(0.0, 0.0)], shown: 3 }.fill_known(d, frame, out);
            }
            "value" => {
                let Ok(g) = compile_vars(&c[0], &["x", "y"], ps) else { out.remark(2, || format!("読めない答え {c:?}")); out.off[2] += 1; continue };
                let mut r = Row { name: "", dims: 3, flat: frame.flat, view: [0.0; 6], params: "", defs: "", src: "", more: More::default() };
                r.more.mode = 4;
                colors(&g, &r, d, Frame { flat: true, ..frame }, out);
            }
            "empty" => {
                out.drawn += lines.len() + d.dots.len() + d.tris.len();
                if out.drawn > 0 {
                    out.off = [out.drawn; 3];
                    out.remark(2, || "何も描かないはず".into());
                }
            }
            _ => marks::told(key, c, ps, d, frame, out),
        }
    }
    if lined {
        let qs: Vec<P3> = along(&lines, frame).into_iter().chain(d.dots.iter().copied().filter(|q| frame.inside(q, 0.0))).collect();
        off_lines(&qs, &Near::new(reference, LINE[2] * 2.0), frame, out);
    }
}

impl Swept {
    /// G ≤ 0 の塗り（動かす文字なし）
    fn fill_known(&self, d: &Drawn, frame: Frame, out: &mut Found) {
        let g = Field { prog: self.below[0].clone(), axis: None, frame };
        let n = 101;
        let qs: Vec<P3> = (0..n * n).map(|k| [((k % n) as f64 + 0.377) / n as f64, ((k / n) as f64 + 0.411) / n as f64, 0.0]).collect();
        let fill = Near::new(d.tris.clone(), 1.0 / 8.0);
        for (q, m) in qs.iter().zip(member_ring(&g, &qs, LINE[1])) {
            let Some(inside) = m else { continue };
            *(if inside { &mut out.solutions } else { &mut out.drawn }) += 1;
            if fill.covers(q) != inside {
                let p = frame.world(*q);
                let list = if inside { &mut out.lost } else { &mut out.off };
                list[0] += 1;
                list[1] += 1;
                out.remark(1, || format!("{} ({:.5}, {:.5})", if inside { "塗りが無い" } else { "余分な塗り" }, p[0], p[1]));
            }
        }
    }
}
