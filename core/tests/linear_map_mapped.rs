//! 線形写像の行でほかの式を写す（文書 14 `docs/plan-linear-maps.md` の LX5）の物差し:
//! 画面は写される式を恒等の座標系 (x, y, z) で頼み、頂点に鍵の行列を掛ける（鍵の道）。今の座標系の道
//! （`(A_(1,1) x + A_(1,2) y, A_(2,1) x + A_(2,2) y, z)` の行き先 `target`）と同じ絵になること、恒等の座標系ではメッシュで作ること。
//! （`core/tests/linear_map.rs` と別のファイルにしたのは、LX3・LX9 と並べて作業するとき、同じファイルの末尾がぶつからないように）

use graph_core::{coord_system, definitions, plot, MeshResult};

/// 作る範囲 `dom`・座標系 `map`（空なら無し）・定義の行 `defs` で描く
fn run(src: &str, map: &str, defs: &str, dom: [f64; 6], flat: bool) -> MeshResult {
    definitions(defs);
    coord_system(map, "");
    plot(
        src, &dom, 60, 40, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0,
        false, flat, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない（座標系 {map}）"))
}

/// 鍵（3×3 を行ごと）を点に掛ける
fn apply(k: &[f64; 9], p: &[f32]) -> [f64; 3] {
    let q = [p[0] as f64, p[1] as f64, p[2] as f64];
    std::array::from_fn(|i| (0..3).map(|j| k[3 * i + j] * q[j]).sum())
}

const DEFS: &str = "A=⟦2,1;1,2⟧";
/// M7 の「この行列を座標系として使う」と同じ形の座標系（行列の成分を A_(i,j) で読む）
const MATRIX_COORD: &str = "(A_(1,1) x + A_(1,2) y, A_(2,1) x + A_(2,2) y, z)";
const IDENTITY: &str = "(x, y, z)";
/// A = (2 1; 1 2) の鍵（2×2 は左上、右下は 1）
const KEY: [f64; 9] = [2.0, 1.0, 0.0, 1.0, 2.0, 0.0, 0.0, 0.0, 1.0];

/// 点 p から線分 ab までの距離
fn seg_dist(p: [f64; 3], a: [f64; 3], b: [f64; 3]) -> f64 {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let l2 = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
    let t = if l2 > 0.0 { (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1] + (p[2] - a[2]) * d[2]) / l2).clamp(0.0, 1.0) } else { 0.0 };
    (0..3).map(|i| (p[i] - a[i] - t * d[i]).powi(2)).sum::<f64>().sqrt()
}

/// 折れ線（NaN で切る）の点の列から、いちばん近い線分までの距離
fn polyline_dist(p: [f64; 3], line: &[[f64; 3]]) -> f64 {
    line.windows(2).filter(|w| w[0][0].is_finite() && w[1][0].is_finite()).map(|w| seg_dist(p, w[0], w[1])).fold(f64::INFINITY, f64::min)
}

/// 三角形の面積の和（3D の向きによらない大きさ）と、xy 平面の符号つきの面積の和
fn areas(p: &[[f64; 3]], idx: &[u32]) -> (f64, f64) {
    let (mut abs, mut signed) = (0.0, 0.0);
    for t in idx.chunks_exact(3) {
        let (a, b, c) = (p[t[0] as usize], p[t[1] as usize], p[t[2] as usize]);
        let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let w = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        abs += 0.5 * (w[0] * w[0] + w[1] * w[1] + w[2] * w[2]).sqrt();
        signed += 0.5 * w[2];
    }
    (abs, signed)
}

fn points(v: &[f32]) -> Vec<[f64; 3]> {
    v.chunks_exact(3).map(|p| [p[0] as f64, p[1] as f64, p[2] as f64]).collect()
}

/// (a) 今の座標系の道（行き先 target）と、(b) 恒等の座標系で描いた位置に鍵を掛けたものを比べる。
/// 座標系の道は写した先で長い辺を元の座標で細かく分ける（`coords::refine_mapped`。足した頂点は元の線分・三角形の上）ので、
/// 頂点の数は 2 つの道で違いうる。比べるのは、(1) 写す前の位置が同じ頂点ごとに行き先の差、
/// (2) 曲線は、片方の頂点がもう片方の折れ線の上にあること（両方の向き）、面は面積の和（と 2D の符号つきの面積）。
/// 返すのは（同じ頂点の数, 頂点ごとの差の最大, 絵の差の最大）
fn compare(src: &str, dom: [f64; 6], flat: bool) -> (usize, f64, f64) {
    let mut a = run(src, MATRIX_COORD, DEFS, dom, flat);
    let mut b = run(src, IDENTITY, DEFS, dom, flat);
    let target = a.take_target();
    let (qa, qb) = (a.positions(), b.positions());
    assert_eq!(target.len(), qa.len(), "{src}: 座標系の道は行き先を返す");
    let ta = points(&target);
    let kb: Vec<[f64; 3]> = qb.chunks_exact(3).map(|q| if q[0].is_finite() { apply(&KEY, q) } else { [f64::NAN; 3] }).collect();
    // (1) 写す前の位置が同じ頂点
    let mut at = std::collections::HashMap::new();
    for (i, q) in qa.chunks_exact(3).enumerate() {
        if q[0].is_finite() {
            at.insert([q[0].to_bits(), q[1].to_bits(), q[2].to_bits()], i);
        }
    }
    let (mut same, mut worst) = (0, 0.0f64);
    for (j, q) in qb.chunks_exact(3).enumerate() {
        let Some(&i) = at.get(&[q[0].to_bits(), q[1].to_bits(), q[2].to_bits()]) else { continue };
        if !ta[i][0].is_finite() {
            continue;
        }
        same += 1;
        worst = worst.max((0..3).map(|c| (kb[j][c] - ta[i][c]).abs()).fold(0.0, f64::max));
    }
    // (2) 絵
    let picture = if a.curve() {
        let d1 = kb.iter().filter(|p| p[0].is_finite()).map(|&p| polyline_dist(p, &ta)).fold(0.0, f64::max);
        let d2 = ta.iter().filter(|p| p[0].is_finite()).map(|&p| polyline_dist(p, &kb)).fold(0.0, f64::max);
        d1.max(d2)
    } else {
        let (ia, ib) = (a.take_indices(), b.take_indices());
        assert!(!ia.is_empty() && !ib.is_empty(), "{src}: 面が無い");
        let ((aa, sa), (ab, sb)) = (areas(&ta, &ia), areas(&kb, &ib));
        let rel = (aa - ab).abs() / aa;
        if flat { rel.max((sa - sb).abs() / sa.abs()) } else { rel }
    };
    (same, worst, picture)
}

#[test]
fn two_paths_draw_the_same_picture() {
    let dom = [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0];
    // 完了の条件: x² + y² = 1（2D）が頂点ごとに 10⁻⁵ 以内（絵も 10⁻⁵ 以内）
    for (src, flat) in [("x^2+y^2=1", true), ("y=sin(x)", true), ("x^2+y^2<1", true), ("z=x^2+y^2", false)] {
        let (same, worst, picture) = compare(src, dom, flat);
        eprintln!("{src}: 同じ頂点 {same}・頂点ごとの差 {worst:e}・絵の差 {picture:e}");
        assert!(same > 100, "{src}: 同じ頂点 {same}");
        assert!(worst <= 1e-5, "{src}: 頂点ごとの差 {worst:e}");
        assert!(picture <= 1e-5, "{src}: 絵の差 {picture:e}");
    }
    // 2D の領域の符号つきの面積は det A = 3 倍（鍵の道でも）
    let mut b = run("x^2+y^2<1", IDENTITY, "", dom, true);
    let (q, idx) = (points(&b.positions()), b.take_indices());
    let k: Vec<[f64; 3]> = b.positions().chunks_exact(3).map(|p| apply(&KEY, p)).collect();
    let ratio = areas(&k, &idx).1 / areas(&q, &idx).1;
    assert!((ratio - 3.0).abs() <= 1e-9, "面積の倍率 {ratio}");
}

#[test]
fn identity_coord_is_meshed() {
    let dom = [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0];
    // 比べる相手: 直交座標のままなら、2D の領域は画素ごとの描き方（GPU）の式を返す
    let plain = run("x^2+y^2<1", "", "", dom, true);
    assert!(!plain.gpu2d_glsl().is_empty(), "直交座標では GPU の式を返す（この物差しの前提）");
    // 恒等の座標系で頼むと、GPU の式を返さずメッシュで作る（画面が頂点に鍵を掛けられる）
    let m = run("x^2+y^2<1", IDENTITY, "", dom, true);
    assert!(m.gpu2d_glsl().is_empty(), "恒等の座標系で GPU の式を返した");
    assert!(m.positions().len() > 300, "メッシュで作っていない");
    // 行き先は位置と同じ（画面は送らない）
    let mut m = run("x^2+y^2<1", IDENTITY, "", dom, true);
    let t = m.take_target();
    assert_eq!(t, m.positions(), "恒等の座標系の行き先は位置と同じ");
    // 3D の曲面も、GPU の式を返さない・立体の印を立てない
    let m = run("x^2+y^2+z^2<1", IDENTITY, "", dom, false);
    assert!(m.gpu3d_glsl().is_empty(), "3D で GPU の式を返した");
    assert!(!m.solid(), "立体の印を立てた");
}
