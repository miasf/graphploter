//! 集合の表記（文書 26 の 2.5）のテストの道具。`#[path = "common/sets.rs"] mod sets;` で読む。式は計算エンジンの文（latexToText の出力）。
//!
//! ```ignore
//! let s = Sets::new();                                             // 箱 ±5・2D・陰関数の細かさ 80
//! s.member("⦃x∣x^2<4⦄", &[0.0, 1.9], &[2.0]);                     // 入る点・入らない点（数か、組 (x, y)）
//! s.same("⦃x∣@exists(t,0,2) x=t^2⦄", "⦃x∣0<=x<=4⦄");              // 描いた形が同じ（点・線の端・○●・長さ・面積）
//! s.same_at("A∩B", "⦃x∣1<=x<=2⦄", &[0.0, 1.0, 1.5, 3.0]);         // 点ごとの所属が同じ
//! s.names("⦃($,$^2)∣0<=$<=1⦄", &["t", "s", "k"]);                 // $ の名前を替えてもビットまで同じ
//! s.steady("⦃x∣x^2=2⦄");                                          // 細かさ 6 通りで、点・線・○ の数が同じ
//! let g = s.shape("⦃x∣0<x<=1⦄");                                  // 中を見る: g.points・g.ends・g.holes・g.solid …
//! Sets::new().def("A=⦃x∣x>0⦄").slider("a", 2.0).half(12.0)        // 定義の行・スライダー・箱 ±12
//! ```
//! 端の開閉の 4 通りは `for (range, lo_open, hi_open) in openings("0", "1") { … }`（`range` は `(0,1]` など）
#![allow(dead_code)]

use graph_core::equation::{Plot, Space};
use graph_core::eval::Params;
use graph_core::scene::{Role, Scene};
use graph_core::{definitions, mesh, plot, MeshResult};

pub type P3 = [f64; 3];

/// 所属を調べる点: 数 1 つ・組・式の文字列（`"1/3"`・`"(1,2^(1/2))"`）
pub trait At {
    fn text(&self) -> String;
}

impl At for f64 {
    fn text(&self) -> String {
        format!("{self}")
    }
}

impl At for (f64, f64) {
    fn text(&self) -> String {
        format!("({},{})", self.0, self.1)
    }
}

impl At for (f64, f64, f64) {
    fn text(&self) -> String {
        format!("({},{},{})", self.0, self.1, self.2)
    }
}

impl At for &str {
    fn text(&self) -> String {
        self.to_string()
    }
}

/// 描いた形
#[derive(Debug, Clone, PartialEq)]
pub struct Shape {
    /// 種類の文（注記つき）
    pub kind: String,
    /// 孤立した点（重なりは 1 つにして、座標の順）
    pub points: Vec<P3>,
    /// 線の端（つながる線はつないだ後。閉じた線には無い。箱の縁で切れた端も入る）
    pub ends: Vec<P3>,
    /// ○（集合に入らない点の印）と ●（縁の線の種類が変わる所などの、入る点の印）
    pub holes: Vec<P3>,
    pub marks: Vec<P3>,
    /// 実線（曲線・数直線の線・領域の縁）と破線の長さ
    pub solid: f64,
    pub dashed: f64,
    pub triangles: usize,
    pub area: f64,
    /// 座標のビットまでのハッシュ（ビットまで同じ、を見るとき）
    pub bits: u64,
}

/// 描く設定と、ほかの行
#[derive(Clone)]
pub struct Sets {
    defs: Vec<String>,
    params: Vec<(String, f64)>,
    view: [f64; 6],
    flat: bool,
    fineness: u32,
    settings: String,
}

impl Sets {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Sets {
        Sets { defs: Vec::new(), params: Vec::new(), view: [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], flat: true, fineness: 80, settings: String::new() }
    }

    /// 定義の行を足す
    pub fn def(mut self, row: &str) -> Sets {
        self.defs.push(row.into());
        self
    }

    /// 読む行の ⚙ の値（新しい行の印は `set("line=true")`。文書 26 の D1）
    pub fn set(mut self, line: &str) -> Sets {
        self.settings = format!("{}{line}\n", self.settings);
        self
    }

    /// スライダーを足す（同じ名前なら値を変える）
    pub fn slider(mut self, name: &str, value: f64) -> Sets {
        self.params.retain(|p| p.0 != name);
        self.params.push((name.into(), value));
        self
    }

    /// 箱を ±r にする
    pub fn half(mut self, r: f64) -> Sets {
        self.view = [-r, r, -r, r, -r, r];
        self
    }

    /// 3D 表示にする
    pub fn solid(mut self) -> Sets {
        self.flat = false;
        self
    }

    /// 陰関数の細かさ
    pub fn fineness(mut self, n: u32) -> Sets {
        self.fineness = n;
        self
    }

    /// 行を読んだ種類の文（注記つき）か、誤りの文
    pub fn read(&self, row: &str) -> Result<String, String> {
        mesh::set_fixed_timing(true);
        self.look(row).map(|l| l.kind)
    }

    /// 行の図形の種類
    pub fn plot(&self, row: &str) -> Result<Plot, String> {
        self.look(row).map(|l| l.plot)
    }

    /// 機能が、今までの道の絵に重ねた絵（知らせとボタンも）
    pub fn over(&self, row: &str) -> Option<Scene> {
        self.look(row).ok().and_then(|l| l.over)
    }

    /// 行が使った定義の名前
    pub fn used(&self, row: &str) -> Result<Vec<String>, String> {
        self.look(row).map(|l| l.used)
    }

    /// 行が使ったスライダーの名前（変わったら、画面が計算し直す）
    pub fn used_sliders(&self, row: &str) -> Result<Vec<String>, String> {
        self.look(row).map(|l| l.used_params)
    }

    fn look(&self, row: &str) -> Result<graph_core::views::Look, String> {
        let params: Params = self.params.iter().map(|(n, v)| (n.clone(), num_complex::Complex64::new(*v, 0.0))).collect();
        // 定義の行の族の座標の数は、表示の次元で決まる（SN10。画面の `plot` も、定義より先に入れる）
        graph_core::equation::set_flat_view(self.flat);
        let mut rows = [row.to_string()];
        let _defs = graph_core::generic::install(&self.defs.join("\n"), &mut rows, &params)?;
        graph_core::views::look(&rows[0], &params, &Space::standard(), self.view, self.flat, &self.settings)
    }

    /// 誤りの文（誤りにならなければ落ちる）
    pub fn error(&self, row: &str) -> String {
        match self.read(row) {
            Ok(kind) => panic!("{row} は誤りになるはず: {kind}"),
            Err(e) => e,
        }
    }

    /// 画面と同じ入口で描いた結果
    pub fn mesh(&self, row: &str) -> MeshResult {
        // 誤りの行は、描く入口だと文が読めずに止まるので、先に読む
        if let Err(e) = self.read(row) {
            panic!("{row} が誤り: {e}");
        }
        mesh::set_fixed_timing(true);
        definitions(&self.defs.join("\n"));
        graph_core::view_settings(&self.settings);
        let names: Vec<&str> = self.params.iter().map(|p| p.0.as_str()).collect();
        let values: Vec<f64> = self.params.iter().flat_map(|p| [p.1, 0.0]).collect();
        plot(
            row, &self.view, 150, self.fineness, "t", &[0.0, 5.0], &names.join(","), &values, "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16,
            &[0.0; 10], &[0.0; 5], 0.0, 0, false, self.flat, 1, false, 0,
        )
        .unwrap_or_else(|_| panic!("{row} が描けない"))
    }

    /// 描いた形（番号で並べる族などの、機能の絵（`Scene`）の点・線・塗りも入る）
    pub fn shape(&self, row: &str) -> Shape {
        let m = self.mesh(row);
        match self.look(row).map(|l| l.plot) {
            Ok(Plot::Scene(s)) => scene_shape(m, &s),
            _ => shape_of(m),
        }
    }

    /// 点ごとに、集合に入るか（所属の行 `点∈集合` の答え）
    pub fn inside<P: At>(&self, set: &str, points: &[P]) -> Vec<bool> {
        points
            .iter()
            .map(|p| {
                let row = format!("{}∈{set}", p.text());
                match self.read(&row) {
                    // 「調べた 100 個の値では成り立つ」は、番号に終わりの無い条件を途中まで調べた答え
                    Ok(k) if k.contains("成り立つ（真）") || k.contains("個の値では成り立つ") => true,
                    Ok(k) if k.contains("成り立たない（偽）") || k.contains("個の値では成り立たない") => false,
                    Ok(k) => panic!("{row} の真偽が決まらない: {k}"),
                    Err(e) => panic!("{row} が誤り: {e}"),
                }
            })
            .collect()
    }

    /// `yes` の点が全部入り、`no` の点が全部入らない
    #[track_caller]
    pub fn member<P: At>(&self, set: &str, yes: &[P], no: &[P]) {
        let wrong = |points: &[P], want: bool| -> Vec<String> { self.inside(set, points).iter().zip(points).filter(|(got, _)| **got != want).map(|(_, p)| p.text()).collect() };
        let (missing, extra) = (wrong(yes, true), wrong(no, false));
        assert!(missing.is_empty() && extra.is_empty(), "{set}: 入るはずの点が入らない {missing:?}・入らないはずの点が入る {extra:?}");
    }

    /// 2 つの書き方の、描いた形が同じ（位置は 1e-4、長さと面積は 0.1 %・1 % まで。三角形の数・種類の文は見ない）
    #[track_caller]
    pub fn same(&self, a: &str, b: &str) {
        let (p, q) = (self.shape(a), self.shape(b));
        if let Some(what) = p.differs(&q) {
            panic!("{what}が違う\n  {a}: {p:?}\n  {b}: {q:?}");
        }
    }

    /// 2 つの書き方の、点ごとの所属が同じ
    #[track_caller]
    pub fn same_at<P: At>(&self, a: &str, b: &str, points: &[P]) {
        let (p, q) = (self.inside(a, points), self.inside(b, points));
        let wrong: Vec<String> = points.iter().zip(p.iter().zip(&q)).filter(|(_, (x, y))| x != y).map(|(p, (x, _))| format!("{}（左は {x}）", p.text())).collect();
        assert!(wrong.is_empty(), "{a} と {b} の所属が違う: {wrong:?}");
    }

    /// `row` の中の `$` をそれぞれの名前に替えても、描いた形がビットまで同じ
    #[track_caller]
    pub fn names(&self, row: &str, names: &[&str]) {
        let shape = |n: &str| Shape { kind: String::new(), ..self.shape(&row.replace('$', n)) };
        let first = shape(names[0]);
        for n in &names[1..] {
            let other = shape(n);
            assert!(first == other, "{row}: 名前 {} と {n} で図が違う\n  {first:?}\n  {other:?}", names[0]);
        }
    }

    /// 細かさ 60・80・100・128・160・200 で、点・線の端・○・● の数が変わらない
    #[track_caller]
    pub fn steady(&self, row: &str) {
        let count = |n: u32| {
            let g = self.clone().fineness(n).shape(row);
            [g.points.len(), g.ends.len(), g.holes.len(), g.marks.len()]
        };
        let first = count(60);
        for n in [80, 100, 128, 160, 200] {
            assert_eq!(first, count(n), "{row}: 細かさ 60 と {n} で [点, 線の端, ○, ●] の数が違う");
        }
    }
}

/// 文書 26 の 2.5 の `points_of`: 終わりの行を、ほかの行を定義として、箱 ±`half` に描いた形
pub fn points_of(rows: &[&str], half: f64) -> Shape {
    let (row, defs) = rows.split_last().expect("行が無い");
    defs.iter().fold(Sets::new().half(half), |s, d| s.def(d)).shape(row)
}

/// 文書 26 の 2.5 の `inside`: 点ごとに、集合に入るか
pub fn inside<P: At>(set: &str, points: &[P]) -> Vec<bool> {
    Sets::new().inside(set, points)
}

/// 答えを手で決めた文の表 `table`（番号・分野・行・答え（真・偽）・理由）と、その行を計算エンジンの文に直した `converted`（同じ順。` ; ` でつなぎ、
/// 終わりが調べる文）の答え合わせ。「決められない」も落とす
pub fn check_table(table: &str, converted: &str) {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let want: Vec<Vec<&str>> = table.lines().filter(|l| !l.starts_with('#') && !l.is_empty()).map(|l| l.split('\t').collect()).collect();
    let rows: Vec<&str> = converted.lines().filter(|l| !l.is_empty()).collect();
    assert_eq!(want.len(), rows.len(), "表と、直した行の数が違う");
    // 名前の表はスレッドごとなので、文ごとに読み直せば並べて流せる
    let next = AtomicUsize::new(0);
    let wrong = std::sync::Mutex::new(Vec::new());
    let threads = std::thread::available_parallelism().map_or(2, |n| (n.get() / 2).clamp(1, 8));
    std::thread::scope(|s| {
        for _ in 0..threads {
            std::thread::Builder::new()
                .stack_size(64 << 20)
                .spawn_scoped(s, || loop {
                    let k = next.fetch_add(1, Ordering::SeqCst);
                    let (Some(line), Some(w)) = (rows.get(k), want.get(k)) else { break };
                    let mut parts: Vec<&str> = line.split(" ; ").collect();
                    let row = parts.pop().unwrap();
                    let mut ctx = Sets::new().set("line=true");
                    for p in parts {
                        // 「d=0.2」はスライダー（`P(x):⇔x=1`・`F(x)=5`・`a_(n)=4` は定義）
                        ctx = match p.split_once('=').filter(|(n, _)| !n.contains(['⇔', '('])).and_then(|(n, v)| Some((n.trim(), v.trim().parse::<f64>().ok()?))) {
                            // 数列の初項 F_0 のスライダーの名前は、画面と同じ F0
                            Some((n, v)) if n.contains('_') => ctx.slider(&n.replace(['_', '{', '}', ' '], ""), v),
                            Some((n, v)) => ctx.slider(n, v),
                            None => ctx.def(p),
                        };
                    }
                    let got = format!("{:?}", ctx.read(row));
                    // 「真?」: 正しくは真だが、まだ証明できない行。反対の答えを言わないことだけを見る
                    let fine = match w[3].strip_suffix('?') {
                        Some(t) => got.starts_with("Ok") && !got.contains(if t == "真" { "（偽）" } else { "（真）" }),
                        None => got.contains(&format!("（{}）", w[3])),
                    };
                    if !fine {
                        wrong.lock().unwrap().push(format!("{} 番 {}\n    答え {}（{}）、判定 {got}", w[0], w[2], w[3], w[4]));
                    }
                })
                .unwrap();
        }
    });
    let wrong = wrong.into_inner().unwrap();
    assert!(wrong.is_empty(), "{} 個が違う:\n{}", wrong.len(), wrong.join("\n"));
}

/// 端の開閉の 4 通り: (範囲の文, 下の端が開いているか, 上の端が開いているか)
pub fn openings(lo: &str, hi: &str) -> [(String, bool, bool); 4] {
    [(false, false), (false, true), (true, false), (true, true)].map(|(a, b)| (format!("{}{lo},{hi}{}", if a { '(' } else { '[' }, if b { ')' } else { ']' }), a, b))
}

const NEAR: f64 = 1e-4;

fn near(a: &P3, b: &P3) -> bool {
    (0..3).all(|k| (a[k] - b[k]).abs() <= NEAR)
}

/// 点の並びが（順によらず）同じか
pub fn same_points(a: &[P3], b: &[P3]) -> bool {
    a.len() == b.len() && a.iter().all(|p| b.iter().any(|q| near(p, q))) && b.iter().all(|q| a.iter().any(|p| near(p, q)))
}

impl Shape {
    /// 違う所の名前（同じなら None）
    pub fn differs(&self, other: &Shape) -> Option<&'static str> {
        let size = |a: f64, b: f64, rate: f64| (a - b).abs() > NEAR + rate * a.abs().max(b.abs());
        if !same_points(&self.points, &other.points) {
            Some("点")
        } else if !same_points(&self.ends, &other.ends) {
            Some("線の端")
        } else if !same_points(&self.holes, &other.holes) {
            Some("○")
        } else if !same_points(&self.marks, &other.marks) {
            Some("●")
        } else if size(self.solid, other.solid, 1e-3) {
            Some("実線の長さ")
        } else if size(self.dashed, other.dashed, 1e-3) {
            Some("破線の長さ")
        } else if size(self.area, other.area, 1e-2) {
            Some("面積")
        } else {
            None
        }
    }

    /// 点の横の座標（数直線の集合の点）
    pub fn xs(&self) -> Vec<f64> {
        self.points.iter().map(|p| p[0]).collect()
    }

    /// 何も描かれていない
    pub fn is_empty(&self) -> bool {
        self.points.is_empty() && self.ends.is_empty() && self.marks.is_empty() && self.solid == 0.0 && self.dashed == 0.0 && self.triangles == 0
    }
}

fn triples(v: &[f32]) -> impl Iterator<Item = P3> + '_ {
    v.chunks_exact(3).map(|c| [c[0] as f64, c[1] as f64, c[2] as f64])
}

fn distance(a: &P3, b: &P3) -> f64 {
    (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt()
}

fn sorted(mut v: Vec<P3>) -> Vec<P3> {
    v.retain(|p| p.iter().all(|c| c.is_finite()));
    v.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])).then(a[2].total_cmp(&b[2])));
    let mut out: Vec<P3> = Vec::new();
    for p in v {
        // 重なる点は、並びの隣とは限らない（横の座標が丸めだけ違う）
        if !out.iter().rev().take_while(|q| p[0] - q[0] <= NEAR).any(|q| near(q, &p)) {
            out.push(p);
        }
    }
    out
}

/// NaN の組で区切った折れ線の並びを、長さのあるものと点とに分ける。返すのは長さの和
fn split_lines(v: &[f32], points: &mut Vec<P3>, ends: &mut Vec<P3>) -> f64 {
    let mut total = 0.0;
    let all: Vec<P3> = triples(v).collect();
    for run in all.split(|p| p.iter().any(|c| !c.is_finite())).filter(|r| !r.is_empty()) {
        let len: f64 = run.windows(2).map(|w| distance(&w[0], &w[1])).sum();
        if len == 0.0 {
            points.push(run[0]);
        } else {
            total += len;
            ends.extend([run[0], run[run.len() - 1]]);
        }
    }
    total
}

/// 奇数本の線の端になっている点だけを残す（2 本の線がつながる所は端でない）
fn odd_ends(ends: Vec<P3>) -> Vec<P3> {
    let key = |p: &P3| p.map(|c| (c / NEAR).round() as i64);
    let mut cells: std::collections::HashMap<[i64; 3], Vec<usize>> = Default::default();
    let mut found: Vec<(P3, usize)> = Vec::new();
    for p in ends {
        let k = key(&p);
        // 升目の境目にまたがる点のために、隣の升目も見る
        let hit = (0..27).find_map(|c| {
            let cell = [k[0] + c % 3 - 1, k[1] + c / 3 % 3 - 1, k[2] + c / 9 - 1];
            cells.get(&cell).and_then(|v| v.iter().copied().find(|&i| near(&found[i].0, &p)))
        });
        match hit {
            Some(i) => found[i].1 += 1,
            None => {
                cells.entry(k).or_default().push(found.len());
                found.push((p, 1));
            }
        }
    }
    found.into_iter().filter(|(_, n)| n % 2 == 1).map(|(p, _)| p).collect()
}

fn shape_of(m: MeshResult) -> Shape {
    let (pos, idx) = (m.positions(), m.indices());
    measure(m, pos, idx)
}

/// 機能の絵を、計算エンジンの頂点の並びの形（点は同じ点 2 つ・線は NaN で切る・塗りは三角形）に直して測る
fn scene_shape(m: MeshResult, s: &Scene) -> Shape {
    let shape = scene_layers(m, s);
    Shape { kind: std::iter::once(shape.kind.as_str()).chain(s.notes.iter().map(String::as_str)).collect::<Vec<_>>().join(" · "), ..shape }
}

fn scene_layers(m: MeshResult, s: &Scene) -> Shape {
    let flat = |v: &[f64]| v.iter().map(|&c| c as f32).collect::<Vec<f32>>();
    let mut lines: Vec<f32> = Vec::new();
    for l in &s.lines {
        lines.extend(flat(&l.points));
        lines.extend([f32::NAN; 3]);
    }
    // 端の印（○・●）は、孤立した点と分けて返す
    let mark = |role: Role| -> Vec<P3> {
        let mut v: Vec<P3> = s.points.iter().filter(|l| l.role == role).flat_map(|l| l.points.chunks_exact(3)).filter(|p| p[0].is_finite()).map(|p| [p[0], p[1], p[2]]).collect();
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        v
    };
    let (holes, marks) = (mark(Role::Open), mark(Role::Closed));
    for p in s.points.iter().filter(|l| !matches!(l.role, Role::Open | Role::Closed)).flat_map(|l| l.points.chunks_exact(3)) {
        lines.extend(flat(p));
        lines.extend(flat(p));
        lines.extend([f32::NAN; 3]);
    }
    let fills: Vec<f32> = s.fills.iter().flat_map(|l| flat(&l.points)).collect();
    if fills.is_empty() {
        return Shape { holes, marks, ..measure(m, lines, Vec::new()) };
    }
    let triangles = (0..fills.len() as u32 / 3).collect();
    let (mut points, mut ends) = (Vec::new(), Vec::new());
    let solid = split_lines(&lines, &mut points, &mut ends);
    Shape { points: sorted(points), ends: sorted(odd_ends(ends)), solid, holes, marks, ..measure(m, fills, triangles) }
}

fn measure(mut m: MeshResult, pos: Vec<f32>, idx: Vec<u32>) -> Shape {
    let (outline, dashed, holes, marks, extra) = (m.take_outline(), m.take_outline_dashed(), m.take_holes(), m.take_marks(), m.take_extra());
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let bits = pos.iter().chain(&outline).chain(&dashed).chain(&holes).chain(&marks).chain(&extra).map(|v| v.to_bits());
    for x in bits.chain(idx.iter().copied()) {
        for b in x.to_le_bytes() {
            h = (h ^ b as u64).wrapping_mul(0x0100_0000_01b3);
        }
    }
    let (mut points, mut ends) = (Vec::new(), Vec::new());
    // 三角形が無ければ、頂点の並びは折れ線（点は同じ点 2 つ）
    let mut solid = if idx.is_empty() { split_lines(&pos, &mut points, &mut ends) } else { 0.0 };
    solid += split_lines(&outline, &mut points, &mut ends);
    solid += split_lines(&extra, &mut points, &mut ends);
    let mut dashed_ends = Vec::new();
    let dashed = split_lines(&dashed, &mut points, &mut dashed_ends);
    let at = |i: u32| {
        let i = i as usize * 3;
        [pos[i] as f64, pos[i + 1] as f64, pos[i + 2] as f64]
    };
    let area = idx
        .chunks_exact(3)
        .map(|t| {
            let (a, b, c) = (at(t[0]), at(t[1]), at(t[2]));
            let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
            let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            0.5 * (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt()
        })
        .sum();
    Shape {
        kind: m.kind(),
        points: sorted(points),
        ends: sorted(odd_ends(ends)),
        holes: sorted(triples(&holes).collect()),
        marks: sorted(triples(&marks).collect()),
        solid,
        dashed,
        triangles: idx.len() / 3,
        area,
        bits: h,
    }
}
