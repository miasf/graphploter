//! 線形写像の行の 3D（3×3）と正方でない行列（3×2・2×3）（文書 14 `docs/plan-linear-maps.md` の LX6）の物差し:
//! 3D 表示で床の格子・単位立方体・単位球の円・基底 3 本を返し、鍵を掛けると A を掛けた値になる。階数が落ちると核と像。
//! 2D 表示では図形なしで説明だけ。（`core/tests/linear_map.rs` と別のファイルにしたのは、LX2・LX7 と並べて作業するとき、同じファイルの末尾がぶつからないように）

use graph_core::eval::Params;
use graph_core::linear_map::{analyze, from_expr, texts};
use graph_core::parser::parse;

/// 表示範囲 [−3, 3]³ で線形写像の行を描く（3D 表示なら flat = false。格子の間隔 1）
fn draw(src: &str, flat: bool) -> graph_core::MeshResult {
    graph_core::definitions("");
    graph_core::linear_style(1.0, false);
    graph_core::plot(
        src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10],
        &[0.0; 5], 0.0, 0, false, flat, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("描けない: {src}"))
}

/// 部品（役, 形, 動かさないか, 点）
fn drawn_parts(m: &mut graph_core::MeshResult) -> Vec<(u32, u32, bool, Vec<[f64; 3]>)> {
    let index = m.linear_part_index();
    let pts = m.take_linear_points();
    index
        .chunks_exact(5)
        .map(|p| {
            let (start, n) = (p[3] as usize, p[4] as usize);
            let v = (start..start + n).map(|k| [pts[3 * k] as f64, pts[3 * k + 1] as f64, pts[3 * k + 2] as f64]).collect();
            (p[0], p[1], p[2] != 0, v)
        })
        .collect()
}

fn apply(k: &[f64], q: &[f64; 3]) -> [f64; 3] {
    std::array::from_fn(|i| (0..3).map(|j| k[i * 3 + j] * q[j]).sum())
}

/// 移行 s = 1 の鍵（段は 1 つ）
fn last_key(m: &graph_core::MeshResult) -> Vec<f64> {
    let keys = m.linear_keys();
    assert_eq!(keys.len(), 11, "段は 1 つ: {keys:?}");
    keys[2..11].to_vec()
}

/// 止まった文（種類／行列式と階数／固有値／特異値）
fn lines(m: &graph_core::MeshResult) -> Vec<String> {
    m.linear_texts().split('\n').map(str::to_string).collect()
}

/// 動かす部品の全部の点（NaN の切れ目は除く）
fn moving_points(parts: &[(u32, u32, bool, Vec<[f64; 3]>)]) -> Vec<[f64; 3]> {
    parts.iter().filter(|p| !p.2).flat_map(|p| p.3.iter().copied()).filter(|p| p.iter().all(|v| v.is_finite())).collect()
}

/// 役の番号（linear_map::Role）と形（Shape）
const GRID_U: u32 = 0;
const GRID_V: u32 = 1;
const SQUARE: u32 = 2;
const CIRCLE: u32 = 3;
const BASIS3: u32 = 6;
const MARK: u32 = 7;
const EIGEN: u32 = 8;
const KERNEL: u32 = 10;
const IMAGE: u32 = 11;
const CUBE: u32 = 12;
const SPHERE: u32 = 13;
const PLANES: u32 = 14;
const LINES: u32 = 0;

fn parallel(v: &[f64; 3], want: &[f64; 3], tol: f64) -> bool {
    let len = v.iter().map(|x| x * x).sum::<f64>().sqrt();
    let wl = want.iter().map(|x| x * x).sum::<f64>().sqrt();
    let c = v.iter().zip(want).map(|(a, b)| a * b).sum::<f64>() / (len * wl);
    (c.abs() - 1.0).abs() <= tol
}

#[test]
fn cube_and_sphere_of_a_3x3_matrix() {
    let mut m = draw("@linear(⟦2,0,0;0,1,1;0,0,1⟧)", false);
    assert_eq!(m.kind(), "線形写像 x ↦ A x（3×3）");
    assert_eq!(m.linear_size(), vec![3, 3]);
    let k = last_key(&m);
    assert_eq!(k, vec![2.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0], "3×3 の鍵は行列そのもの");
    let t = lines(&m);
    assert!(t[1].starts_with("det A = 2 · 体積 2 倍 · 階数 3（単射・全射。逆行列がある）"), "{}", t[1]);
    let parts = drawn_parts(&mut m);
    let total: usize = parts.iter().map(|p| p.3.len()).sum();
    assert!(total <= 6000, "点の合計 {total}");
    // 立方体の 12 本の辺の角に鍵を掛けると A を掛けた値（角 (1, 1, 1) は (2, 2, 1)）
    let cube = parts.iter().find(|p| p.0 == CUBE).expect("立方体");
    assert_eq!((cube.1, cube.3.len()), (LINES, 24));
    let a = |q: &[f64; 3]| [2.0 * q[0], q[1] + q[2], q[2]];
    for q in &cube.3 {
        let (got, want) = (apply(&k, q), a(q));
        assert!(got.iter().zip(&want).all(|(x, y)| (x - y).abs() <= 1e-6), "{q:?}: {got:?}");
    }
    assert!(cube.3.iter().any(|q| *q == [1.0, 1.0, 1.0]));
    assert_eq!(apply(&k, &[1.0, 1.0, 1.0]), [2.0, 2.0, 1.0]);
    // 球の円の点を A⁻¹ で戻すと単位球から 10⁻⁶ 以内（3 つの大円と緯線 4 本）
    let sphere = parts.iter().find(|p| p.0 == SPHERE).expect("球");
    let rings = sphere.3.split(|p| p[0].is_nan()).count();
    assert_eq!(rings, 7);
    let inv = [0.5, 0.0, 0.0, 0.0, 1.0, -1.0, 0.0, 0.0, 1.0];
    let worst = sphere.3.iter().filter(|p| p[0].is_finite()).map(|q| {
        let p = apply(&inv, &apply(&k, q));
        (p.iter().map(|v| v * v).sum::<f64>().sqrt() - 1.0).abs()
    });
    let worst = worst.fold(0.0, f64::max);
    assert!(worst <= 1e-6, "単位球からのずれ {worst:e}");
    // 床の格子（z = 0）・座標平面の格子・基底 3 本
    for role in [GRID_U, GRID_V] {
        let g = parts.iter().find(|p| p.0 == role).expect("床の格子");
        // 範囲は、表示範囲の箱の角を K(s)⁻¹ で戻した点が入る倍率（D6。2026-12-15 の区切りの直しで、前の 1/σ_min ≈ 1.62 から）:
        // K(s)⁻¹ の y は q_y − s q_z なので s = 1 の角 (·, 3, −3) で 6 → f = 2、族ごとに −6 〜 6 の 13 本
        assert!(g.3.iter().all(|p| p[2] == 0.0) && g.3.len() == 26, "族 {role}: {}", g.3.len());
    }
    let planes = parts.iter().find(|p| p.0 == PLANES).expect("座標平面の格子");
    assert!(planes.3.chunks_exact(2).all(|s| (s[0][0] == 0.0 && s[1][0] == 0.0) || (s[0][1] == 0.0 && s[1][1] == 0.0)), "x = 0 か y = 0 の平面の線");
    let e3 = parts.iter().find(|p| p.0 == BASIS3 && p.1 == 3).expect("e₃ の先");
    assert_eq!(apply(&k, &e3.3[0]), [0.0, 1.0, 1.0]);
    // 階数が落ちていないので核と像は無い
    assert!(!parts.iter().any(|p| p.0 == KERNEL || p.0 == IMAGE));
    // F の字（LX2）は平面の図だけ（3D の部品には無い）
    assert!(!parts.iter().any(|p| p.0 == MARK));
}

#[test]
fn rank_two_collapses_onto_a_plane() {
    let mut m = draw("@linear(⟦1,0,0;0,1,0;1,1,0⟧)", false);
    let k = last_key(&m);
    let t = lines(&m);
    assert!(t[0].contains("平面に潰れる"), "{}", t[0]);
    assert!(t[1].contains("階数 2: 空間が平面 Im A = span{") && t[1].contains("ker A = span{(0, 0, 1)} の向き（直線）が 1 点に潰れる"), "{}", t[1]);
    let parts = drawn_parts(&mut m);
    let total: usize = parts.iter().map(|p| p.3.len()).sum();
    assert!(total <= 6000, "点の合計 {total}");
    // s = 1 で、動かす部品の全部の点が平面 x + y − z = 0 から 10⁻⁶ 以内
    let r3 = 3f64.sqrt();
    let pts = moving_points(&parts);
    let worst = pts.iter().map(|q| {
        let p = apply(&k, q);
        (p[0] + p[1] - p[2]).abs() / r3
    });
    let worst = worst.fold(0.0, f64::max);
    assert!(worst <= 1e-6, "平面からのずれ {worst:e}");
    // 核は z 軸（原点を通る線が先）。平行な線は 1 本ずつ 1 点に潰れる
    let kernel: Vec<_> = parts.iter().filter(|p| p.0 == KERNEL).collect();
    assert_eq!(kernel.len(), 2);
    let main = &kernel[0].3;
    assert!(main.iter().all(|p| p[0] == 0.0 && p[1] == 0.0) && main.len() == 2, "{main:?}");
    for seg in kernel[1].3.chunks_exact(2) {
        let (a, b) = (apply(&k, &seg[0]), apply(&k, &seg[1]));
        assert!(a.iter().zip(&b).all(|(x, y)| (x - y).abs() <= 1e-6), "{seg:?}");
    }
    // 像は平面 x + y − z = 0 の多角形の縁と中の線（動かさない）
    let image: Vec<_> = parts.iter().filter(|p| p.0 == IMAGE).collect();
    assert_eq!(image.len(), 2);
    assert!(image.iter().all(|p| p.2), "像は動かさない");
    assert_eq!(image[1].3.len(), 20, "中の線 5 本ずつ");
    for p in image.iter().flat_map(|p| p.3.iter()) {
        assert!((p[0] + p[1] - p[2]).abs() <= 1e-5 && p.iter().all(|v| v.abs() <= 3.0 + 1e-5), "{p:?}");
    }
}

#[test]
fn rank_one_kernel_plane() {
    let mut m = draw("@linear(⟦1,1,1;1,1,1;1,1,1⟧)", false);
    let k = last_key(&m);
    let t = lines(&m);
    assert!(t[1].contains("階数 1: 空間が直線 Im A = span{(1, 1, 1)} に潰れる") && t[1].contains("の平面が 1 点に潰れる"), "{}", t[1]);
    let parts = drawn_parts(&mut m);
    let total: usize = parts.iter().map(|p| p.3.len()).sum();
    assert!(total <= 6000, "点の合計 {total}");
    // 核の平面（x + y + z = 0）の格子は、全部が原点へ潰れる
    let kernel: Vec<_> = parts.iter().filter(|p| p.0 == KERNEL).collect();
    assert_eq!(kernel.len(), 2);
    for p in kernel.iter().flat_map(|p| p.3.iter()) {
        assert!((p[0] + p[1] + p[2]).abs() <= 1e-5, "核の平面の外 {p:?}");
        assert!(apply(&k, p).iter().all(|v| v.abs() <= 1e-4), "{p:?}");
    }
    // 像は直線 (1, 1, 1)
    let image = parts.iter().find(|p| p.0 == IMAGE).expect("像");
    assert!(image.2 && parallel(&image.3[1], &[1.0, 1.0, 1.0], 1e-6), "{:?}", image.3);
}

#[test]
fn rotation_axis_in_space() {
    let mut m = draw("@linear(⟦0,-1,0;1,0,0;0,0,1⟧)", false);
    let t = lines(&m);
    assert!(t[0].starts_with("回転 90°") && t[0].contains("軸 (0, 0, 1)"), "{}", t[0]);
    assert!(t[2].contains("固有値 1: (0, 0, 1) の向き（回る軸）"), "{}", t[2]);
    let parts = drawn_parts(&mut m);
    let eigen = parts.iter().find(|p| p.0 == EIGEN && p.1 == LINES).expect("固有の直線");
    assert_eq!(eigen.3.len(), 2, "z 軸の 1 本");
    assert!(eigen.3.iter().all(|p| p[0] == 0.0 && p[1] == 0.0));
    // 固有空間が平面: その平面の中の直交する 2 本と「平面の中のどの向きも固有ベクトル」
    let map = from_expr(&parse("⟦2,0,0;0,2,0;0,0,3⟧").unwrap(), &Params::new(), false).unwrap();
    let a = analyze(&map.factors[0]);
    let e = texts(&map, &a).eigen;
    assert!(e.contains("固有値 2（2 重）: ") && e.contains("の張る平面（平面の中のどの向きも固有ベクトル）"), "{e}");
    let lines_ = graph_core::linear_map::eigen_parts(&a, 5.0);
    assert_eq!(lines_[0].points.len(), 3 * 2 * 3, "固有の直線は 3 本（平面の 2 本と z 軸）");
    // 特異値の軸は 3 本（楕円体の半軸）
    let map = from_expr(&parse("⟦2,0,0;0,1,1;0,0,1⟧").unwrap(), &Params::new(), false).unwrap();
    let a = analyze(&map.factors[0]);
    assert_eq!(graph_core::linear_map::singular_parts(&a)[1].points.len(), 9);
    assert!(texts(&map, &a).singular.contains("単位球 → 半軸") && texts(&map, &a).singular.contains("の楕円体"));
}

#[test]
fn three_by_two_puts_the_plane_into_space() {
    let mut m = draw("@linear(⟦1,0;0,1;1,1⟧)", false);
    assert_eq!(m.kind(), "線形写像 x ↦ A x（3×2）");
    assert_eq!(m.linear_size(), vec![3, 2]);
    let k = last_key(&m);
    assert_eq!(k, vec![1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0], "3 列目が 0");
    let t = lines(&m);
    assert_eq!(t[0], "平面を空間の中へ写す（床の図が空間の中の平面へ動く）");
    assert!(t[1].starts_with("面積 1.73205 倍") && t[1].contains("階数 2（単射。全射でない）"), "{}", t[1]);
    let parts = drawn_parts(&mut m);
    // 部品は平面の図（格子・単位正方形・単位円・基底 2 本）
    for role in [GRID_U, GRID_V, SQUARE, CIRCLE] {
        assert!(parts.iter().any(|p| p.0 == role), "役 {role}");
    }
    assert!(!parts.iter().any(|p| p.0 == CUBE || p.0 == SPHERE || p.0 == BASIS3));
    assert!(parts.iter().any(|p| p.0 == MARK), "平面の図なので F の字もある");
    assert!(!parts.iter().any(|p| p.0 == KERNEL || p.0 == IMAGE), "単射なので核と像は無い");
    // s = 1 で全部の点が平面 x + y − z = 0 の上
    let pts = moving_points(&parts);
    let worst = pts.iter().map(|q| {
        let p = apply(&k, q);
        (p[0] + p[1] - p[2]).abs()
    });
    assert!(worst.fold(0.0, f64::max) <= 1e-6);
    // 回転として動かす道は無い（正方でない）
    assert!(m.linear_turns().iter().all(|&v| v == 0.0));
}

#[test]
fn two_by_three_flattens_space() {
    let mut m = draw("@linear(⟦1,0,0;0,1,0⟧)", false);
    assert_eq!(m.kind(), "線形写像 x ↦ A x（2×3）");
    let k = last_key(&m);
    assert_eq!(k, vec![1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0], "3 行目が 0");
    let t = lines(&m);
    assert_eq!(t[0], "空間を平面へ写す（床へ影を落とすように）");
    assert!(t[1].contains("全射。単射でない") && t[1].contains("ker A = span{(0, 0, 1)}"), "{}", t[1]);
    let parts = drawn_parts(&mut m);
    for role in [CUBE, SPHERE, BASIS3] {
        assert!(parts.iter().any(|p| p.0 == role), "役 {role}");
    }
    // s = 1 で全部の点の z が 0
    assert!(moving_points(&parts).iter().all(|q| apply(&k, q)[2] == 0.0));
    // 核は z 軸
    let kernel = parts.iter().find(|p| p.0 == KERNEL).expect("核");
    assert!(kernel.3.iter().all(|p| p[0] == 0.0 && p[1] == 0.0));
    // 像は床（z = 0）
    assert!(parts.iter().filter(|p| p.0 == IMAGE).flat_map(|p| p.3.iter()).all(|p| p[2] == 0.0));
    // 単位球は床へ潰れて円の内側を埋める（3×3 の階数 2 も同じ）
    assert_eq!(t[3], "特異値 1, 1（単位球 → 半径 1 の円の内側）");
    let map = from_expr(&parse("⟦1,0,0;0,2,0;1,2,0⟧").unwrap(), &Params::new(), false).unwrap();
    let s = texts(&map, &analyze(&map.factors[0])).singular;
    assert!(s.ends_with("の楕円の内側）") && s.contains(", 0（"), "{s}");
}

#[test]
fn two_dimensional_view_explains() {
    for (src, size) in [("@linear(⟦2,0,0;0,1,1;0,0,1⟧)", "3×3"), ("@linear(⟦1,0;0,1;1,1⟧)", "3×2"), ("@linear(⟦1,0,0;0,1,0⟧)", "2×3")] {
        let m = draw(src, true);
        assert_eq!(m.kind(), format!("線形写像 x ↦ A x（{size}）（{size} の線形写像は 3D 表示で描きます）"));
        assert!(m.linear_keys().is_empty(), "図形なし");
    }
    // 2×2 は今までどおり（3D 表示では縦 0 の平面）
    let m = draw("@linear(⟦2,1;1,2⟧)", false);
    assert_eq!(m.kind(), "線形写像 x ↦ A x（2×2）（縦 0 の平面）");
    assert_eq!(m.linear_size(), vec![2, 2]);
}

#[test]
fn volume_wording() {
    let det_rank = |src: &str| {
        let map = from_expr(&parse(src).unwrap(), &Params::new(), false).unwrap();
        texts(&map, &analyze(&map.factors[0])).det_rank
    };
    // 裏返りの文は LX2 の 1 つだけ（二重にしない）
    assert_eq!(det_rank("⟦1,0,0;0,1,0;0,0,-2⟧"), "det A = −2 · 体積 2 倍 · 裏返す（鏡に映した形になる。裏返る前に 1 度潰れる） · 階数 3（単射・全射。逆行列がある）");
    assert!(det_rank("⟦1,0,0;0,1,0;0,0,0⟧").starts_with("det A = 0 · 階数 2: "));
    // 3×2 の階数 1 は面積 0
    assert!(det_rank("⟦1,2;2,4;3,6⟧").starts_with("面積 0 倍"), "{}", det_rank("⟦1,2;2,4;3,6⟧"));
}

/// 時間: plot 1 回が 2 ms 以内（3×3。ネイティブ）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "timing")]
fn linear_plot_3d_is_fast() {
    let _ = draw("@linear(⟦1,0,0;0,1,0;1,1,0⟧)", false);
    let n = 100;
    let t = std::time::Instant::now();
    for _ in 0..n {
        std::hint::black_box(draw("@linear(⟦1,0,0;0,1,0;1,1,0⟧)", false));
    }
    let per = t.elapsed().as_secs_f64() * 1e3 / n as f64;
    assert!(per <= 2.0, "{per} ms");
}

/// 3D 表示で、定義の行 defs と「順に写す」staged を付けて描く（LX7 との組み合わせ）
fn draw_staged(src: &str, defs: &str, staged: bool) -> graph_core::MeshResult {
    graph_core::definitions(defs);
    graph_core::linear_style(1.0, staged);
    let m = graph_core::plot(
        src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10],
        &[0.0; 5], 0.0, 0, false, false, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("描けない: {src}（{defs}）"));
    graph_core::definitions("");
    graph_core::linear_style(1.0, false);
    m
}

/// 3×3 の積は段に分けて写す（LX7）。体積の文は因子ごとの行列式の後ろに残り、裏返りの文は 1 つ。
/// 正方でない因子の積（3×2 と 2×3）は段に分けない（因子が同じ大きさの正方行列でないので「順に写す」は出ない）
#[test]
fn staged_products_in_space() {
    // A: z 軸まわりの 90° の回転、B: z を −2 倍（鏡映を含む）
    let defs = "A=⟦0,-1,0;1,0,0;0,0,1⟧\nB=⟦1,0,0;0,1,0;0,0,-2⟧";
    let mut m = draw_staged("@linear(A B)", defs, true);
    assert_eq!(m.linear_stages(), "B\nA");
    let keys = m.linear_keys();
    assert_eq!(keys[..2], [3.0, 2.0], "3 次元で 2 段: {keys:?}");
    assert_eq!(keys[2..11], [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, -2.0], "K_1 = B");
    assert_eq!(keys[11..20], [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, -2.0], "K_2 = AB");
    let t = lines(&m);
    assert!(t[1].starts_with("det(AB) = det A · det B = 1 × (−2) = −2"), "{}", t[1]);
    assert!(t[1].contains(" · 体積 2 倍 · "), "{}", t[1]);
    // 段に分けている間は「裏返す（…）」を出さない（2026-12-15 の区切りの直し。1 段の文には出る: `volume_wording`）
    assert_eq!(t[1].matches("裏返す").count(), 0, "{}", t[1]);
    assert!(t[2].is_empty() && t[3].is_empty(), "段の間は固有値・特異値の文を出さない: {t:?}");
    // 潰れる s は B の段の固有値 −2 から 1/3 だけ（A の段は回転で潰れない）
    let c = m.linear_collapse();
    assert_eq!(c.len(), 1, "{c:?}");
    assert!((c[0] - 1.0 / 3.0).abs() < 1e-12, "{c:?}");
    let roles: Vec<u32> = drawn_parts(&mut m).iter().map(|p| p.0).collect();
    assert!(roles.contains(&12) && roles.contains(&13), "立方体と球は出す: {roles:?}");
    assert!(!roles.iter().any(|r| (8..=11).contains(r)), "固有・特異値・核と像は出さない: {roles:?}");
    // 「順に写す」を外すと 1 段で、名前は残る（⚙ のチェックを出すため）
    let one = draw_staged("@linear(A B)", defs, false);
    assert_eq!(one.linear_keys().len(), 11);
    assert_eq!(one.linear_stages(), "B\nA");
    // 正方でない因子: 3×2 · 2×3 = 3×3、2×3 · 3×2 = 2×2、3×2 · 2×2 = 3×2。どれも分けない
    let defs = "P=⟦1,0;0,1;1,1⟧\nQ=⟦1,0,0;0,1,0⟧\nR=⟦2,0;0,1⟧";
    for (src, size) in [("@linear(P Q)", [3, 3]), ("@linear(Q P)", [2, 2]), ("@linear(P R)", [3, 2])] {
        let m = draw_staged(src, defs, true);
        assert_eq!(m.linear_stages(), "", "{src}");
        assert_eq!(m.linear_keys().len(), 11, "{src}: 1 段");
        assert_eq!(m.linear_size(), size, "{src}");
    }
}

/// 区切りの直し（2026-12-15）: 格子の範囲の倍率 f は移行の道の全体で決める（D6）。3×3 は表示範囲の箱の角を K(s)⁻¹ で戻した点が箱に入る倍率、
/// 正方でない行列は道の上の σ_min（切り出した K(s) の特異値）の逆数
#[test]
fn grid_reach_along_the_path_in_space() {
    let (c, s) = (2.6f64.cos(), 2.6f64.sin());
    let src = format!("@linear(⟦{c},{},0;{s},{c},0;0,0,1⟧)", -s);
    let mut m = draw(&src, false);
    let k1 = last_key(&m);
    let parts = drawn_parts(&mut m);
    let total: usize = parts.iter().map(|p| p.3.len()).sum();
    assert!(total <= 6000, "点の合計 {total}");
    // 床の格子の x 一定の線の y の範囲（箱の半分の幅 = 3f）
    let half = parts.iter().filter(|p| p.0 == 0).flat_map(|p| p.3.iter()).fold(0.0f64, |m, p| m.max(p[1].abs()));
    assert!(half > 3.0 * 3.5 && half <= 24.0 + 1e-9, "{half}");
    // まっすぐの道の全部の s で、箱の角を戻した点が格子の箱に入る
    let mut worst = 0.0f64;
    for i in 0..=400 {
        let t = i as f64 / 400.0;
        let k: Vec<f64> = (0..9).map(|j| (1.0 - t) * [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0][j] + t * k1[j]).collect();
        // z は動かないので、xy の 2×2 を解く
        let det = k[0] * k[4] - k[1] * k[3];
        for (qx, qy) in [(-3.0, -3.0), (3.0, -3.0), (-3.0, 3.0), (3.0, 3.0)] {
            worst = worst.max(((k[4] * qx - k[1] * qy) / det).abs()).max(((-k[3] * qx + k[0] * qy) / det).abs());
        }
    }
    assert!(worst <= half + 1e-6, "{worst} > {half}");
    // 3×2: ½ 倍して空間へ（道の上の σ_min は最後の 0.5）→ 2 倍
    let mut m = draw("@linear(⟦0.5,0;0,0.5;0,0⟧)", false);
    let parts = drawn_parts(&mut m);
    let half = parts.iter().filter(|p| p.0 == 0).flat_map(|p| p.3.iter()).fold(0.0f64, |m, p| m.max(p[1].abs()));
    assert_eq!(half, 6.0);
}

// ---- 不具合予想の確かめ（BF0）で再現したもの ----

/// 線形写像の行の文（種類・det と階数・固有値・特異値）
fn lm_texts(src: &str) -> graph_core::linear_map::Texts {
    let map = from_expr(&parse(src).unwrap(), &Params::new(), false).unwrap();
    let a = analyze(&map.factors[0]);
    texts(&map, &a)
}

#[test]
#[ignore = "#355: 3D の回転の角がごく小さいと軸を誤る"]
fn tiny_rotation_axis() {
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &Default::default()));
    // 軸 (1,1,0)/√2 のまわりに 3×10⁻⁷ rad
    let (th, a) = (3e-7f64, [0.5f64.sqrt(), 0.5f64.sqrt(), 0.0]);
    let k = [[0.0, -a[2], a[1]], [a[2], 0.0, -a[0]], [-a[1], a[0], 0.0]];
    let rows: Vec<String> = (0..3)
        .map(|i| (0..3).map(|j| format!("{:.20}", th.cos() * (i == j) as u8 as f64 + th.sin() * k[i][j] + (1.0 - th.cos()) * a[i] * a[j])).collect::<Vec<_>>().join(","))
        .collect();
    let t = lm_texts(&format!("⟦{}⟧", rows.join(";"))).kind;
    assert!(t.contains("軸 (1, 1, 0)"), "{t}");
}
