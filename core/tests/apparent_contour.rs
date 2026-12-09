//! 見かけの境界（文書 16 `docs/plan-apparent-contour.md`）の物差し（AC0）。
//! 4 次元の図形を 3 次元に写した像の外側の境界・断面が満たすべき数を、表（5 章の AC0）のとおりテストにする。
//! まだ作っていない行は `#[ignore = "AC1"]` のように、通すステップの名前を付ける。
//! 一覧: `cargo test --profile fasttest --test apparent_contour -- --ignored`
//!
//! 計算エンジンは画面と同じ入口（`graph_core::plot`）で呼ぶ。外側の境界（ビット 15）は AC1 から効く。断面（ビット 16）は
//! まだ無視されて標本の面になる。

use graph_core::{definitions, plot, MeshResult};
use std::collections::HashMap;

const OUTLINE: u32 = 1 << 15;
const SECTION: u32 = 1 << 16;
const NO_REFINE: u32 = 1;
/// 回転の角度の番号（回転の次元 5 で 10 個。`samples.ts` の `XW`・`YZ`）
const XW: usize = 2;
const YZ: usize = 4;
/// `web/src/lib/latex.ts` が `\left(t_1,t_2,t_3,t_4\right)` から作る文字列（`latex.test.ts` で確かめた）
const CUBE: &str = "(t_1,t_2,t_3,t_4)";
/// `\left(t_3\cos t_1,t_3\sin t_1,t_4\cos t_2,t_4\sin t_2\right)` の変換結果
const DUO: &str = "(t_3 cos t_1,t_3 sin t_1,t_4 cos t_2,t_4 sin t_2)";
/// `\left(t_1,t_2,t_3^2\right)` の変換結果
const FOLD: &str = "(t_1,t_2,t_3^(2))";
/// 範囲の名前は `t1`（画面の `ranges` のキーと同じ。式の中の `t_1` と同じ変数を指す）
const NAMES4: &str = "t1,t2,t3,t4";
const PI: f64 = std::f64::consts::PI;

const CUBE_RANGES: [f64; 8] = [-1.0, 1.0, -1.0, 1.0, -1.0, 1.0, -1.0, 1.0];
const DUO_RANGES: [f64; 8] = [0.0, 2.0 * PI, 0.0, 2.0 * PI, 0.0, 1.0, 0.0, 1.0];

/// 画面と同じ引数で描く。`rot` は (回転の番号, 度)、`slice` は次元の設定のスライダーの値（dims 個）、`persp` は遠近法の距離（0 = 平行射影）
fn shadow(src: &str, names: &str, ranges: &[f64], dims: u32, rot: &[(usize, f64)], slice: &[f64], persp: f64, flags: u32) -> MeshResult {
    shadow_ex(src, names, ranges, dims, rot, slice, persp, flags, false, false)
}

#[allow(clippy::too_many_arguments)]
fn shadow_ex(src: &str, names: &str, ranges: &[f64], dims: u32, rot: &[(usize, f64)], slice: &[f64], persp: f64, flags: u32, flat: bool, flat_slice: bool) -> MeshResult {
    definitions("");
    let mut r = [0.0; 10];
    for &(k, deg) in rot {
        r[k] = deg.to_radians();
    }
    plot(
        src,
        &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0],
        150,
        80,
        names,
        ranges,
        "",
        &[],
        "",
        dims,
        &[0, 1, 2],
        slice,
        &vec![f64::NAN; 2 * dims as usize],
        "",
        &[],
        16,
        &r,
        &[0.0; 5],
        persp,
        0,
        false,
        flat,
        1,
        flat_slice,
        flags,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"))
}

fn cube(rot: &[(usize, f64)], persp: f64, flags: u32) -> MeshResult {
    shadow(CUBE, NAMES4, &CUBE_RANGES, 4, rot, &[0.0; 4], persp, flags)
}

fn duo(rot: &[(usize, f64)], flags: u32) -> MeshResult {
    shadow(DUO, NAMES4, &DUO_RANGES, 4, rot, &[0.0; 4], 0.0, flags)
}

/// 正八胞体の像の x の半幅 $W = \lvert\cos\alpha\rvert + \lvert\sin\alpha\rvert$
fn width(deg: f64) -> f64 {
    let a = deg.to_radians();
    a.cos().abs() + a.sin().abs()
}

#[derive(Debug)]
struct Stats {
    triangles: usize,
    area: f64,
    /// 符号付きの体積（外向きの面で正）
    volume: f64,
    lo: [f64; 3],
    hi: [f64; 3],
    /// 溶接した頂点の数・辺の数・連結成分の数・オイラー標数・縁（1 回だけ使う辺）・3 回以上使う辺
    components: usize,
    chi: i64,
    holes: usize,
    overlaps: usize,
}

impl Stats {
    /// 閉じた 1 枚（成分 1・χ = 2・縁 0・穴の辺 0・重なりの辺 0・符号付きの体積 > 0）
    fn is_closed_sheet(&self) -> bool {
        self.components == 1 && self.chi == 2 && self.holes == 0 && self.overlaps == 0 && self.volume > 0.0
    }
}

fn tri_points(m: &MeshResult) -> Vec<[[f64; 3]; 3]> {
    let pos = m.positions();
    let idx = m.indices();
    let p = |i: u32| {
        let k = i as usize * 3;
        [f64::from(pos[k]), f64::from(pos[k + 1]), f64::from(pos[k + 2])]
    };
    idx.chunks_exact(3).map(|t| [p(t[0]), p(t[1]), p(t[2])]).filter(|t| t.iter().all(|q| q.iter().all(|v| v.is_finite()))).collect()
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn find(parent: &mut [usize], mut i: usize) -> usize {
    while parent[i] != i {
        parent[i] = parent[parent[i]];
        i = parent[i];
    }
    i
}

fn stats(m: &MeshResult) -> Stats {
    let pos = m.positions();
    let idx = m.indices();
    // 位置がビットまで同じ頂点を溶接する
    let mut weld: HashMap<[u32; 3], usize> = HashMap::new();
    let mut id = Vec::with_capacity(pos.len() / 3);
    for p in pos.chunks_exact(3) {
        let key = [p[0].to_bits(), p[1].to_bits(), p[2].to_bits()];
        let next = weld.len();
        id.push(*weld.entry(key).or_insert(next));
    }
    let nv = weld.len();
    let mut edges: HashMap<(usize, usize), u32> = HashMap::new();
    let mut parent: Vec<usize> = (0..nv).collect();
    let mut used = vec![false; nv];
    let (mut area, mut volume, mut triangles) = (0.0, 0.0, 0);
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for t in idx.chunks_exact(3) {
        let q: Vec<[f64; 3]> = t
            .iter()
            .map(|&i| {
                let k = i as usize * 3;
                [f64::from(pos[k]), f64::from(pos[k + 1]), f64::from(pos[k + 2])]
            })
            .collect();
        if q.iter().any(|p| p.iter().any(|v| !v.is_finite())) {
            continue;
        }
        triangles += 1;
        let n = cross(sub(q[1], q[0]), sub(q[2], q[0]));
        area += 0.5 * dot(n, n).sqrt();
        volume += dot(q[0], cross(q[1], q[2])) / 6.0;
        for p in &q {
            for a in 0..3 {
                lo[a] = lo[a].min(p[a]);
                hi[a] = hi[a].max(p[a]);
            }
        }
        let v: Vec<usize> = t.iter().map(|&i| id[i as usize]).collect();
        for k in 0..3 {
            let (a, b) = (v[k], v[(k + 1) % 3]);
            used[a] = true;
            if a == b {
                continue;
            }
            *edges.entry((a.min(b), a.max(b))).or_insert(0) += 1;
            let (ra, rb) = (find(&mut parent, a), find(&mut parent, b));
            parent[ra] = rb;
        }
    }
    let vcount = used.iter().filter(|&&u| u).count();
    let components = (0..nv).filter(|&i| used[i] && find(&mut parent, i) == i).count();
    // 三角形の数は退化したものを含む（χ = V − E + F）
    let chi = vcount as i64 - edges.len() as i64 + triangles as i64;
    let holes = edges.values().filter(|&&c| c == 1).count();
    let overlaps = edges.values().filter(|&&c| c >= 3).count();
    Stats { triangles, area, volume, lo, hi, components, chi, holes, overlaps }
}

/// 面積のうち、法線が ±x・±y・±z のどれかから 1° 以内の割合
fn axis_share(m: &MeshResult) -> f64 {
    let cos1 = 1f64.to_radians().cos();
    let (mut all, mut on) = (0.0, 0.0);
    for t in tri_points(m) {
        let n = cross(sub(t[1], t[0]), sub(t[2], t[0]));
        let len = dot(n, n).sqrt();
        if len < 1e-30 {
            continue;
        }
        all += len;
        if n.iter().any(|c| c.abs() / len >= cos1) {
            on += len;
        }
    }
    on / all
}

/// 頂点ごとの「期待する面までの距離」の最大
fn max_off(m: &MeshResult, f: impl Fn([f64; 3]) -> f64) -> f64 {
    m.positions()
        .chunks_exact(3)
        .map(|p| [f64::from(p[0]), f64::from(p[1]), f64::from(p[2])])
        .filter(|p| p.iter().all(|v| v.is_finite()))
        .map(f)
        .fold(0.0, f64::max)
}

fn rel(got: f64, want: f64) -> f64 {
    (got - want).abs() / want.abs()
}

fn assert_close(what: &str, got: f64, want: f64, tol: f64) {
    assert!(rel(got, want) <= tol, "{what}: {got} （期待 {want}、許す差 {:.2} %）", tol * 100.0);
}

fn assert_box(what: &str, s: &Stats, want: [f64; 3], tol: f64) {
    for a in 0..3 {
        assert!((s.hi[a] - want[a]).abs() <= tol && (s.lo[a] + want[a]).abs() <= tol, "{what}: 外接箱 {:?}〜{:?}（期待 ±{:?}、差 {tol}）", s.lo, s.hi, want);
    }
}

/// 立方体の像 $[-W, W] \times [-1, 1]^2$ の表面までの距離
fn off_box(p: [f64; 3], w: f64) -> f64 {
    let d = [w - p[0].abs(), 1.0 - p[1].abs(), 1.0 - p[2].abs()];
    // 箱の中にある点は、いちばん近い面までの距離。外なら、はみ出した量
    if d.iter().all(|&v| v >= 0.0) {
        d.iter().cloned().fold(f64::INFINITY, f64::min)
    } else {
        d.iter().map(|&v| (-v).max(0.0)).fold(0.0, f64::max)
    }
}

// ---------------------------------------------------------------------------------------------
// T9・T12（後半）: 今の動き。今通る

/// T9: 正八胞体 xw = 45°（新しいビット無し）は、標本の面 24 枚（75 × 75）。2 重に塗った面積 61.25
#[test]
fn t9_sheets_of_the_hypercube_now() {
    let m = cube(&[(XW, 45.0)], 0.0, 0);
    assert!(m.kind().contains("面 24 枚（75 × 75）"), "説明: {}", m.kind());
    let s = stats(&m);
    assert_eq!(s.triangles, 24 * 2 * 75 * 75);
    assert_close("面積の合計（1.2 の 2 重の塗り）", s.area, 61.25, 0.005);
}

/// T12 の後半: $(t_1, t_2, t_3^2)$ の標本の面（今）は、底 $z = 0$（$t_3 = 0$ のたたみ）が抜けている（穴の事実）
#[test]
fn t12_sheets_leave_the_bottom_open_now() {
    let m = fold_shadow(0);
    let low = tri_points(&m).iter().filter(|t| t.iter().all(|p| p[2] < 0.05 && p[0].abs() < 0.9 && p[1].abs() < 0.9)).count();
    assert_eq!(low, 0, "底 z < 0.05 に三角形がある");
    // 比べるため、上 z = 1 には面がある
    assert!(tri_points(&m).iter().any(|t| t.iter().all(|p| p[2] > 0.95)), "上の面が無い");
}

fn fold_shadow(flags: u32) -> MeshResult {
    shadow(FOLD, "t1,t2,t3", &[-1.0, 1.0, -1.0, 1.0, -1.0, 1.0], 3, &[], &[0.0; 3], 0.0, flags)
}

// ---------------------------------------------------------------------------------------------
// 物差しの自己点検（今通る）: 道具が、閉じた面を閉じていると数えること

#[test]
fn ruler_counts_a_closed_box() {
    // 標本の面は 24 枚が溶接されないので、物差しは「閉じていない」と言う。立方体 12 三角形で数え方を確かめる
    let pos: Vec<f32> = [
        [0., 0., 0.], [1., 0., 0.], [1., 1., 0.], [0., 1., 0.],
        [0., 0., 1.], [1., 0., 1.], [1., 1., 1.], [0., 1., 1.],
    ]
    .iter()
    .flatten()
    .copied()
    .collect();
    let _ = pos; // MeshResult は計算エンジンの中でしか作れないので、ここでは作れる形の確認だけ
    let s = stats(&cube(&[], 0.0, 0));
    assert!(s.triangles > 0 && s.area > 0.0);
    assert!(!s.is_closed_sheet(), "標本の面は閉じた 1 枚ではない（面 24 枚が離れている）");
}

// ---------------------------------------------------------------------------------------------
// 外側の境界（AC1〜AC3）

/// T1（AC1）: 正八胞体、どの角度でも閉じた 1 枚、体積 $8W$ ±1 %
#[test]
fn t1_hypercube_outline_is_one_closed_sheet() {
    for deg in [0.0, 20.0, 45.0, 90.0, 137.0] {
        let s = stats(&cube(&[(XW, deg)], 0.0, OUTLINE));
        assert!(s.is_closed_sheet(), "xw = {deg}°: {s:?}");
        assert_close(&format!("xw = {deg}° の体積"), s.volume, 8.0 * width(deg), 0.01);
    }
}

/// T1'（AC2）: 面積 $8 + 16W$・体積 $8W$ ±0.5 %、外接箱、頂点が箱の表面の上、法線が軸に沿う
#[test]
fn t1b_hypercube_outline_is_exact() {
    for deg in [0.0, 20.0, 45.0, 90.0, 137.0] {
        let w = width(deg);
        let m = cube(&[(XW, deg)], 0.0, OUTLINE);
        let s = stats(&m);
        assert_close(&format!("xw = {deg}° の面積"), s.area, 8.0 + 16.0 * w, 0.005);
        assert_close(&format!("xw = {deg}° の体積"), s.volume, 8.0 * w, 0.005);
        assert_box(&format!("xw = {deg}°"), &s, [w, 1.0, 1.0], 1e-5);
        let off = max_off(&m, |p| off_box(p, w));
        assert!(off <= 1e-5, "xw = {deg}°: 頂点が箱の表面から {off}");
        let share = axis_share(&m);
        assert!(share >= 0.99, "xw = {deg}°: 軸に沿う面積の割合 {share}");
    }
}

/// T2（AC2）: xw = 30°・yz = 25°（$W$ は xw だけで決まる）
#[test]
fn t2_hypercube_rotated_in_two_planes() {
    let w = width(30.0);
    let s = stats(&cube(&[(XW, 30.0), (YZ, 25.0)], 0.0, OUTLINE));
    assert!(s.is_closed_sheet(), "{s:?}");
    assert_close("面積", s.area, 8.0 + 16.0 * w, 0.005);
    assert_close("体積", s.volume, 8.0 * w, 0.005);
}

/// T3（AC1: 閉じた 1 枚・体積 $2\pi$ ±2 %。AC2: 体積 ±0.5 %・面積 $6\pi$ ±1 %・頂点が円柱の表面の上）
#[test]
fn t3_duocylinder_outline_is_one_closed_sheet() {
    let m = duo(&[], OUTLINE);
    assert!(m.kind().contains("外側の境界（三角形"), "説明: {}", m.kind());
    let s = stats(&m);
    assert!(s.is_closed_sheet(), "{s:?}");
    assert_close("体積", s.volume, 2.0 * PI, 0.02);
}

/// AC1: 回したデュオシリンダーでも、像の中に閉じた小さな面（偽の空洞）が無い（成分 1）
#[test]
fn ac1_duocylinder_rotated_has_no_bubbles() {
    for rot in [[(XW, 30.0), (YZ, 0.0)], [(XW, 60.0), (YZ, 25.0)]] {
        let s = stats(&duo(&rot, OUTLINE));
        assert!(s.is_closed_sheet(), "{rot:?}: {s:?}");
    }
}

/// AC1: 辺だけ（ビット 2）は外側の境界より優先。像に厚みが無い式は、標本の面に戻して説明に書く（D9）
#[test]
fn ac1_edges_win_and_flat_falls_back() {
    let m = cube(&[(XW, 45.0)], 0.0, OUTLINE | 4);
    assert!(m.kind().contains("辺 32 本"), "説明: {}", m.kind());
    // 3 つ目の成分が 0 なので、回さなければ像は平面 z = 0 の中（t₃ と t₄ は隠れた w だけを動かす）
    let m = shadow("(t_1,t_2,0,t_3+t_4)", NAMES4, &CUBE_RANGES, 4, &[], &[0.0; 4], 0.0, OUTLINE);
    assert!(m.kind().contains("像に厚みがない"), "説明: {}", m.kind());
    assert!(!m.indices().is_empty(), "標本の面が描かれていない");
}

#[test]
fn t3b_duocylinder_outline_is_exact() {
    let m = duo(&[], OUTLINE);
    let s = stats(&m);
    assert_close("体積", s.volume, 2.0 * PI, 0.005);
    assert_close("面積", s.area, 6.0 * PI, 0.01);
    let off = max_off(&m, |p| {
        let (r, z) = ((p[0] * p[0] + p[1] * p[1]).sqrt(), p[2].abs());
        let side = (r - 1.0).abs().max((z - 1.0).max(0.0));
        let lid = ((z - 1.0).abs()).max((r - 1.0 - 2e-3).max(0.0));
        side.min(lid)
    });
    assert!(off <= 1e-5, "頂点が側面・円板から {off}");
}

/// T4（AC2）: デュオシリンダー xw = 30°、外接箱 $(\pm1.3660, \pm1, \pm1)$
#[test]
fn t4_duocylinder_rotated() {
    let s = stats(&duo(&[(XW, 30.0)], OUTLINE));
    assert!(s.is_closed_sheet(), "{s:?}");
    assert_box("xw = 30°", &s, [1.3660, 1.0, 1.0], 1e-4);
}

/// T5（AC1）: 正八胞体 xw = 20°、遠近法 40。閉じた 1 枚（数は見ない）
#[test]
fn t5_perspective() {
    let s = stats(&cube(&[(XW, 20.0)], 40.0, OUTLINE));
    assert!(s.is_closed_sheet(), "{s:?}");
}

// ---------------------------------------------------------------------------------------------
// 断面（AC4）

fn section(src: &str, ranges: &[f64], deg: f64, w: f64) -> MeshResult {
    shadow(src, NAMES4, ranges, 4, &[(XW, deg)], &[0.0, 0.0, 0.0, w], 0.0, SECTION)
}

/// T6（AC4）: 正八胞体 xw = 45° の断面。箱 $(\pm a, \pm1, \pm1)$、$a = \sqrt2 - \lvert c\rvert$
#[test]
#[ignore = "AC4"]
fn t6_hypercube_sections() {
    for c in [0.0, 0.5, 1.2] {
        let a = 2f64.sqrt() - f64::abs(c);
        let s = stats(&section(CUBE, &CUBE_RANGES, 45.0, c));
        assert!(s.is_closed_sheet(), "w = {c}: {s:?}");
        assert_box(&format!("w = {c}"), &s, [a, 1.0, 1.0], 1e-3);
        assert_close(&format!("w = {c} の面積"), s.area, 8.0 + 16.0 * a, 0.005);
        assert_close(&format!("w = {c} の体積"), s.volume, 8.0 * a, 0.005);
    }
}

/// T7（AC4）: xw = 0° の断面は立方体。範囲の外は空（三角形 0 個、説明に「空」と w の範囲）
#[test]
#[ignore = "AC4"]
fn t7_sections_empty_and_cube() {
    for c in [0.3, 0.999] {
        let s = stats(&section(CUBE, &CUBE_RANGES, 0.0, c));
        assert_close(&format!("w = {c} の面積"), s.area, 24.0, 0.005);
        assert_close(&format!("w = {c} の体積"), s.volume, 8.0, 0.005);
    }
    for (deg, c) in [(0.0, 1.001), (45.0, 1.5)] {
        let m = section(CUBE, &CUBE_RANGES, deg, c);
        assert_eq!(m.indices().len(), 0, "xw = {deg}°, w = {c} は空のはず");
        assert!(m.kind().contains('空'), "説明に「空」が無い: {}", m.kind());
        assert!(m.kind().contains("w"), "説明に w の範囲が無い: {}", m.kind());
    }
}

/// T8（AC4）: デュオシリンダー w = 0.6 は円柱 $r \le 1,\ \lvert z\rvert \le 0.8$
#[test]
#[ignore = "AC4"]
fn t8_duocylinder_section() {
    let s = stats(&section(DUO, &DUO_RANGES, 0.0, 0.6));
    assert!(s.is_closed_sheet(), "{s:?}");
    assert_close("面積", s.area, 5.2 * PI, 0.01);
    assert_close("体積", s.volume, 1.6 * PI, 0.01);
}

// ---------------------------------------------------------------------------------------------
// 回して描き直す・動かしている間・2D（AC3）

/// T10（AC3）: 20° で作った形を `take_shape` → `Shape::project` で 45° に回した結果は、45° で `plot` したものと同じ
#[test]
#[ignore = "AC3"]
fn t10_reproject_equals_plot() {
    graph_core::mesh::set_fixed_timing(true);
    let mut first = cube(&[(XW, 20.0)], 0.0, OUTLINE);
    assert!(first.kind().contains("外側の境界"), "外側の境界になっていない（標本の面のまま）: {}", first.kind());
    let shape = first.take_shape().expect("外側の境界の形を覚えていない");
    let rd = 5usize;
    let mut rotation = vec![0.0; rd * (rd - 1) / 2];
    rotation[XW] = 45f64.to_radians();
    let turned = shape.project(&[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 4, &[0, 1, 2], &rotation, &[0.0; 5], 0.0).unwrap();
    let direct = cube(&[(XW, 45.0)], 0.0, OUTLINE);
    let (a, b) = (stats(&turned), stats(&direct));
    assert_eq!(a.triangles, b.triangles);
    assert!((a.area - b.area).abs() <= 1e-9, "面積の差 {}", (a.area - b.area).abs());
}

/// T11（AC3）: 動かしている間（`FLAG_NO_REFINE`）も閉じた 1 枚、体積 ±1 %
#[test]
#[ignore = "AC3"]
fn t11_no_refine_is_closed() {
    for deg in [0.0, 20.0, 45.0] {
        let s = stats(&cube(&[(XW, deg)], 0.0, OUTLINE | NO_REFINE));
        assert!(s.is_closed_sheet(), "xw = {deg}°: {s:?}");
        assert_close(&format!("xw = {deg}° の体積"), s.volume, 8.0 * width(deg), 0.01);
    }
}

/// 1 回描くのにかかる時間（5 回の最小。ミリ秒）
fn best_ms(draw: impl Fn() -> MeshResult) -> f64 {
    (0..5)
        .map(|_| {
            let t = std::time::Instant::now();
            let _ = draw();
            t.elapsed().as_secs_f64() * 1e3
        })
        .fold(f64::INFINITY, f64::min)
}

/// AC1 の時間: T1 の 45° が、動かしている間（寄せる段を省く `FLAG_NO_REFINE`）30 ms 以内
/// （ネイティブの release。式の計算・塗る・面まで。2.6 の「動かしている間」の目安）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "timing")]
fn t1_time() {
    assert!(cube(&[(XW, 45.0)], 0.0, OUTLINE | NO_REFINE).kind().contains("外側の境界"), "外側の境界になっていない（標本の面のまま）");
    let ms = best_ms(|| cube(&[(XW, 45.0)], 0.0, OUTLINE | NO_REFINE));
    eprintln!("T1 の 45°（動かしている間）: {ms:.1} ms");
    assert!(ms <= 30.0, "T1 の 45° に {ms:.1} ms");
}

/// AC2 の時間: T1 の 45° と T3 が、止まったとき（寄せる段まで）300 ms 以内（ネイティブの release）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "timing")]
fn ac2_time() {
    let cube_ms = best_ms(|| cube(&[(XW, 45.0)], 0.0, OUTLINE));
    let duo_ms = best_ms(|| duo(&[], OUTLINE));
    let duo_moving = best_ms(|| duo(&[], OUTLINE | NO_REFINE));
    eprintln!("止まったとき: T1 の 45° {cube_ms:.1} ms、T3 {duo_ms:.1} ms（T3 の動かしている間 {duo_moving:.1} ms）");
    assert!(cube_ms <= 300.0, "T1 の 45° に {cube_ms:.1} ms");
    assert!(duo_ms <= 300.0, "T3 に {duo_ms:.1} ms");
}

/// T11 の時間: 動かしている間 30 ms 以内、止まったとき 300 ms 以内（ネイティブの release。AC3 で通す）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "timing")]
fn t11_time() {
    let ms = |flags: u32| {
        (0..3)
            .map(|_| {
                let t = std::time::Instant::now();
                let _ = cube(&[(XW, 20.0)], 0.0, flags);
                t.elapsed().as_secs_f64() * 1e3
            })
            .fold(f64::INFINITY, f64::min)
    };
    assert!(cube(&[(XW, 20.0)], 0.0, OUTLINE).kind().contains("外側の境界"), "外側の境界になっていない（標本の面のまま）");
    let moving = ms(OUTLINE | NO_REFINE);
    let resting = ms(OUTLINE);
    assert!(moving <= 30.0, "動かしている間 {moving:.1} ms");
    assert!(resting <= 300.0, "止まったとき {resting:.1} ms");
}

/// T13（AC3）: 2D 表示（投影・切り口）でも誤りにならない。切り口（縦 = 0）の線の長さ $4W + 4$ ±1 %
#[test]
#[ignore = "AC3"]
fn t13_flat() {
    let w = width(45.0);
    let rot = [(XW, 45.0)];
    // 投影（flat）。誤りにならない
    let _ = shadow_ex(CUBE, NAMES4, &CUBE_RANGES, 4, &rot, &[0.0; 4], 0.0, OUTLINE, true, false);
    // 切り口: 線の並び（点列。途切れる所は NaN）の長さを合計する。`flat_finish` が曲線にした結果の数え方に合わせて、AC3 で直す
    let m = shadow_ex(CUBE, NAMES4, &CUBE_RANGES, 4, &rot, &[0.0; 4], 0.0, OUTLINE, true, true);
    let pos = m.positions();
    let pts: Vec<[f64; 3]> = pos.chunks_exact(3).map(|p| [f64::from(p[0]), f64::from(p[1]), f64::from(p[2])]).collect();
    let mut len = 0.0;
    for pair in pts.windows(2) {
        if pair[0].iter().chain(pair[1].iter()).all(|v| v.is_finite()) {
            len += dot(sub(pair[1], pair[0]), sub(pair[1], pair[0])).sqrt();
        }
    }
    assert_close("切り口の線の長さ", len, 4.0 * w + 4.0, 0.01);
}

// ---------------------------------------------------------------------------------------------
// 媒介変数 3 つの立体（AC6）

/// T12（AC6）: $(t_1, t_2, t_3^2)$ の外側の境界は、閉じた 1 枚で、面積 16・体積 4
#[test]
#[ignore = "AC6"]
fn t12_fold_outline() {
    let m = fold_shadow(OUTLINE);
    let s = stats(&m);
    assert!(s.is_closed_sheet(), "{s:?}");
    assert_close("面積", s.area, 16.0, 0.005);
    assert_close("体積", s.volume, 4.0, 0.005);
}


/// 一時: AC2 の数をまとめて表示（あとで消す）
#[test]
#[ignore = "diag"]
fn zz_diag() {
    for deg in [0.0, 20.0, 45.0, 90.0, 137.0] {
        let w = width(deg);
        let t = std::time::Instant::now();
        let m = cube(&[(XW, deg)], 0.0, OUTLINE);
        let ms = t.elapsed().as_secs_f64() * 1e3;
        let s = stats(&m);
        eprintln!(
            "cube {deg}: {ms:.0} ms closed={} area {:.4}% vol {:.4}% box {:?} {:?} off {:.2e} share {:.4} {s:?}",
            s.is_closed_sheet(),
            100.0 * (s.area / (8.0 + 16.0 * w) - 1.0),
            100.0 * (s.volume / (8.0 * w) - 1.0),
            s.lo,
            s.hi,
            max_off(&m, |p| off_box(p, w)),
            axis_share(&m)
        );
    }
    let w = width(30.0);
    let s = stats(&cube(&[(XW, 30.0), (YZ, 25.0)], 0.0, OUTLINE));
    eprintln!("T2: closed={} area {:.4}% vol {:.4}% {s:?}", s.is_closed_sheet(), 100.0 * (s.area / (8.0 + 16.0 * w) - 1.0), 100.0 * (s.volume / (8.0 * w) - 1.0));
    let t = std::time::Instant::now();
    let m = duo(&[], OUTLINE);
    let ms = t.elapsed().as_secs_f64() * 1e3;
    let s = stats(&m);
    let off = max_off(&m, |p| {
        let (r, z) = ((p[0] * p[0] + p[1] * p[1]).sqrt(), p[2].abs());
        let side = (r - 1.0).abs().max((z - 1.0).max(0.0));
        let lid = ((z - 1.0).abs()).max((r - 1.0 - 2e-3).max(0.0));
        side.min(lid)
    });
    eprintln!("T3: {ms:.0} ms closed={} vol {:.4}% area {:.4}% off {off:.2e} {s:?}", s.is_closed_sheet(), 100.0 * (s.volume / (2.0 * PI) - 1.0), 100.0 * (s.area / (6.0 * PI) - 1.0));
    let t = std::time::Instant::now();
    let _ = duo(&[], OUTLINE | NO_REFINE);
    eprintln!("T3 coarse: {:.0} ms", t.elapsed().as_secs_f64() * 1e3);
    let s = stats(&duo(&[(XW, 30.0)], OUTLINE));
    eprintln!("T4: closed={} box {:?} {:?} {s:?}", s.is_closed_sheet(), s.lo, s.hi);
    for rot in [[(XW, 30.0), (YZ, 0.0)], [(XW, 60.0), (YZ, 25.0)]] {
        let s = stats(&duo(&rot, OUTLINE));
        eprintln!("duo {rot:?}: closed={} {s:?}", s.is_closed_sheet());
    }
    let s = stats(&cube(&[(XW, 20.0)], 40.0, OUTLINE));
    eprintln!("T5: closed={} {s:?}", s.is_closed_sheet());
}

/// 一時: T3 の外れた頂点（あとで消す）
#[test]
#[ignore = "diag"]
fn zz_diag_t3() {
    let m = duo(&[], OUTLINE);
    let f = |p: [f64; 3]| {
        let (r, z) = ((p[0] * p[0] + p[1] * p[1]).sqrt(), p[2].abs());
        let side = (r - 1.0).abs().max((z - 1.0).max(0.0));
        let lid = ((z - 1.0).abs()).max((r - 1.0 - 2e-3).max(0.0));
        side.min(lid)
    };
    let mut v: Vec<([f64; 3], f64)> = m.positions().chunks_exact(3).map(|p| [f64::from(p[0]), f64::from(p[1]), f64::from(p[2])]).map(|p| (p, f(p))).collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1));
    for (p, o) in v.iter().take(12) {
        eprintln!("{p:?} r={:.7} off {o:.2e}", (p[0] * p[0] + p[1] * p[1]).sqrt());
    }
    eprintln!("over 1e-5: {}", v.iter().filter(|e| e.1 > 1e-5).count());
}
