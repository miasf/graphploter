//! 1 次の不等式だけの領域（`graph_core::polytope`）を、画面と同じ入口（`plot`）で作り、体積・頂点・三角形の数を手計算の値と比べる。
//! 前は格子で作っていて、4 次元の立方体の断面に 25 万個の三角形を使っていた

use graph_core::equation::rot_dims;
use graph_core::{coord_system, definitions, mesh, plot, MeshResult};

/// 4 次元の xw の組の番号
const XW: usize = 2;

struct Seen {
    kind: String,
    /// 三角形の頂点（重なりを除いたもの）
    corners: Vec<[f64; 3]>,
    volume: f64,
    triangles: usize,
    /// 線・点（NaN で切れる）
    extra: Vec<f32>,
}

fn draw(src: &str, dims: usize, w: f64, turn: f64) -> Seen {
    let mut slice = vec![0.0; dims];
    if dims > 3 {
        slice[3] = w;
    }
    let m = rot_dims(dims);
    let mut rotation = vec![0.0; m * (m - 1) / 2];
    if dims > 3 {
        rotation[XW] = turn.to_radians();
    } else if let Some(r) = rotation.first_mut() {
        *r = turn.to_radians();
    }
    mesh::set_fixed_timing(true);
    definitions(src);
    let mut r = plot(
        src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 100, 60, "t", &[-1.0, 1.0], "", &[], "", dims as u32, &[0, 1, 2], &slice, &vec![f64::NAN; 2 * dims], "", &[], 16, &rotation,
        &vec![0.0; m], 0.0, 0, false, false, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"));
    let (pos, idx) = (r.positions(), r.indices());
    let at = |i: u32| -> [f64; 3] { std::array::from_fn(|k| f64::from(pos[3 * i as usize + k])) };
    let mut corners: Vec<[f64; 3]> = Vec::new();
    let mut volume = 0.0;
    for f in idx.chunks_exact(3) {
        let (a, b, c) = (at(f[0]), at(f[1]), at(f[2]));
        volume += (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0;
        for p in [a, b, c] {
            if corners.iter().all(|q| (0..3).any(|k| (q[k] - p[k]).abs() > 1e-5)) {
                corners.push(p);
            }
        }
    }
    Seen { kind: r.kind(), corners, volume, triangles: idx.len() / 3, extra: r.take_extra() }
}

fn near(what: &str, got: f64, want: f64) {
    assert!((got - want).abs() <= 1e-5 * (1.0 + want.abs()), "{what}: {got}（答えは {want}）");
}

#[test]
fn cube_sections_are_boxes() {
    let cube = "abs(x)<=1,abs(y)<=1,abs(z)<=1,abs(w)<=1";
    for (src, w) in [(cube, 0.0), ("-1<=x<=1,-1<=y<=1,-1<=z<=1,-1<=w<=1", 0.6), ("max(abs(x),abs(y),abs(z),abs(w))<=1", -1.0)] {
        let s = draw(src, 4, w, 0.0);
        assert_eq!((s.triangles, s.corners.len()), (12, 8), "{src}: {}", s.kind);
        near(src, s.volume, 8.0);
    }
    // xw で 30° 回すと、w = 0 の断面の x の半幅は 1/cos 30° = 2/√3
    let s = draw(cube, 4, 0.0, 30.0);
    assert_eq!((s.triangles, s.corners.len()), (12, 8), "{}", s.kind);
    s.corners.iter().for_each(|p| near("半幅", p[0].abs(), 2.0 / 3f64.sqrt()));
    near("回した断面", s.volume, 16.0 / 3f64.sqrt());
    // 60° なら、w の壁（|x| sin 60° ≤ 1）がきつい。30° ずらした断面 w = 0.5 では、両方の壁が片側ずつ効く
    near("60°", draw(cube, 4, 0.0, 60.0).volume, 16.0 / 3f64.sqrt());
    // 範囲の外の断面は空
    assert_eq!(draw(cube, 4, 1.5, 0.0).triangles, 0);
}

#[test]
fn simplex_sections_shrink_to_a_point() {
    let simplex = "x>=0,y>=0,z>=0,w>=0,x+y+z+w<=1";
    for w in [0.0, 0.25, 0.9] {
        let s = draw(simplex, 4, w, 0.0);
        assert_eq!((s.triangles, s.corners.len()), (4, 4), "w = {w}: {}", s.kind);
        near("単体の断面", s.volume, (1.0 - w).powi(3) / 6.0);
    }
    let s = draw(simplex, 4, 1.0, 0.0);
    assert!(s.triangles == 0 && s.kind.contains("1 点 (0, 0, 0) だけ") && s.extra.iter().filter(|v| v.is_finite()).all(|v| *v == 0.0) && s.extra.len() == 9, "{} {:?}", s.kind, s.extra);
    // 開いた単体の w = 1 の断面は空
    let s = draw("x>=0,y>=0,z>=0,w>=0,x+y+z+w<1", 4, 1.0, 0.0);
    assert!(s.triangles == 0 && s.extra.is_empty() && s.kind.contains("空"), "{}", s.kind);
}

#[test]
fn three_dimensional_regions_with_flat_faces() {
    // 正八面体 |x| + |y| + |z| ≤ 1: 体積 4/3
    let s = draw("abs(x)+abs(y)+abs(z)<=1", 3, 0.0, 0.0);
    assert_eq!((s.triangles, s.corners.len()), (8, 6), "{}", s.kind);
    near("正八面体", s.volume, 4.0 / 3.0);
    // z 軸のまわりに 30° 回しても体積は同じで、角は (cos 30°, sin 30°, 0) など
    let s = draw("abs(x)+abs(y)+abs(z)<=1", 3, 0.0, 30.0);
    near("回した正八面体", s.volume, 4.0 / 3.0);
    assert!(s.corners.iter().any(|p| (p[0] - 0.75f64.sqrt()).abs() < 1e-6 && (p[1].abs() - 0.5).abs() < 1e-6), "{:?}", s.corners);
    // 線分・平らな面
    let s = draw("x>=0,x<=0,y>=1,y<=1,abs(z)<=2", 3, 0.0, 0.0);
    assert!(s.kind.contains("線分") && s.extra.len() == 9 && s.triangles == 0, "{}", s.kind);
    let s = draw("x>=0,x<=0,abs(y)<=1,abs(z)<=1", 3, 0.0, 0.0);
    assert!(s.kind.contains("平らな面だけ") && s.triangles == 2, "{}", s.kind);
    // 半空間は、表示範囲で切れる 1 枚の多角形
    let s = draw("x+y+z<=0", 3, 0.0, 0.0);
    assert_eq!((s.triangles, s.corners.len()), (4, 6), "{}", s.kind);
}

#[test]
fn curved_regions_still_use_the_grid() {
    assert!(draw("x^2+y^2+z^2<=1", 3, 0.0, 0.0).triangles > 1000);
    assert!(draw("x^2+y^2<=1,abs(z)<=1", 3, 0.0, 0.0).triangles > 1000);
    // 和集合は、かたまりが 2 つ以上なので今までの道
    assert!(draw("abs(x)<=1,abs(y)<=1,z(z-1)<=0", 3, 0.0, 0.0).triangles > 12);
}

// ---- 頂点を写す・頂点ごとに値を求める所（角だけの網のままだと、曲がった像がつぶれ、色が面の途中で合わない） ----

/// 3 次元の行を、定義 `defs`・座標系 `map`・旗 `flags` で描く
fn with(defs: &str, src: &str, map: &str, dom: [f64; 6], flags: u32) -> MeshResult {
    mesh::set_fixed_timing(true);
    definitions(defs);
    coord_system(map, "");
    let r = plot(
        src, &dom, 100, 60, "t", &[-1.0, 1.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, false, 1, false, flags,
    );
    coord_system("", "");
    definitions("");
    r.unwrap_or_else(|_| panic!("{src} が描けない"))
}

/// 三角形で囲んだ体積と、三角形に使う頂点の範囲
fn measure(pos: &[f32], idx: &[u32]) -> (f64, [f64; 3], [f64; 3]) {
    let at = |i: u32| -> [f64; 3] { std::array::from_fn(|k| f64::from(pos[3 * i as usize + k])) };
    let (mut volume, mut lo, mut hi) = (0.0, [f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for f in idx.chunks_exact(3) {
        let (a, b, c) = (at(f[0]), at(f[1]), at(f[2]));
        volume += (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0;
        for p in [a, b, c] {
            (0..3).for_each(|k| (lo[k], hi[k]) = (lo[k].min(p[k]), hi[k].max(p[k])));
        }
    }
    (volume, lo, hi)
}

const VIEW: [f64; 6] = [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0];
const CUBE: &str = "abs(x)<=1,abs(y)<=1,abs(z)<=1";

#[test]
fn bent_images_of_a_cube_are_not_made_from_its_corners() {
    // (x + z², y, z) は体積を変えない。角（z = ±1）だけを写すと、ただ 1 だけ平行に動いた立方体になる
    let say = |what: &str, m: &MeshResult| {
        let (v, lo, hi) = measure(&m.positions(), &m.indices());
        println!("{what}: {} 三角形 {} 体積 {v} {lo:?} {hi:?}", m.kind(), m.indices().len() / 3);
        assert!((v.abs() - 8.0).abs() < 0.05 && (lo[0] + 1.0).abs() < 2e-3 && (hi[0] - 2.0).abs() < 2e-3, "{what}: 体積 {v}, {lo:?}, {hi:?}");
    };
    say("像集合", &with("", &format!("⦃(x+z^2,y,z)∣{CUBE}⦄"), "", VIEW, 0));
    let defs = format!("f(x,y,z)=(x+z^2,y,z)\nA=⦃(x,y,z)∣{CUBE}⦄");
    say("f(A)", &with(&defs, "f(A)", "", VIEW, 0));
    // 逆像 {(x, y, z) | (x − z², y, z) ∈ A} も同じ図形
    say("逆像", &with(&defs.replace("x+z^2", "x-z^2"), "f^(-1)(A)", "", VIEW, 0));
}

#[test]
fn values_are_coloured_all_over_the_faces() {
    // 立方体の面の上の x² + y² + z² は、面の中心の 1 から角の 3 まで。角だけなら 3 だけになる
    for region in [CUBE, "x+y<=1,x+y>=-1,x-y<=1,x-y>=-1,abs(z)<=1"] {
        let m = with("", &format!("⦃(x,y,z,x^2+y^2+z^2)∣{region}⦄"), "", VIEW, 512);
        let values: Vec<f32> = m.complex_values().chunks_exact(3).map(|c| c[0]).collect();
        let (lo, hi) = values.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), v| (a.min(*v), b.max(*v)));
        let want = if region == CUBE { (1.0, 3.0) } else { (0.5, 2.0) };
        println!("{region}: 値 {lo}〜{hi}、{} 点、範囲 {:?}", values.len(), m.value_range());
        assert!(values.len() > 1000 && (lo - want.0).abs() < 0.01 && (hi - want.1).abs() < 0.01, "{region}: {lo}〜{hi}（{} 点）", values.len());
    }
}

#[test]
fn boxes_in_curved_coordinates_are_round() {
    // 円柱座標の箱 0 ≤ r ≤ 2, 0 ≤ θ ≤ π/2, 0 ≤ z ≤ 1 は四分円の柱（体積 π）
    let quarter = std::f64::consts::FRAC_PI_2;
    let mut m = with("", "x<=2,y<=pi/2,z<=1", "(x cos(y), x sin(y), z)", [0.0, 3.0, 0.0, 6.0, 0.0, 3.0], 0);
    let (v, _, hi) = measure(&m.take_target(), &m.indices());
    println!("四分円の柱: {v} {hi:?}");
    // 範囲の端（r = 0・θ = 0・z = 0）の面も図形の面なので、囲んだ体積になる
    assert!((v.abs() - 2.0 * quarter).abs() < 0.02 && (hi[0] - 2.0).abs() < 1e-3 && (hi[1] - 2.0).abs() < 1e-3, "体積 {v}, {hi:?}");
}

/// 像集合の立体の面は、平らな領域でも曲がった領域でも、写像が向きを裏返しても（文字の並び・鏡・折れ返り）外向き
#[test]
fn faces_of_solid_images_look_outward() {
    let ball = 4.0 * std::f64::consts::PI / 3.0;
    let regions = [(CUBE, 8.0), ("x^2+y^2+z^2<=1", ball)];
    let maps = ["(x,y,z)", "(x+z^2,y,z)", "(y,x,z)", "(-x,y,z)", "(x,z,y+x^2)", "(-x,-y,-z)"];
    let mut cases: Vec<(String, f64)> = regions.iter().flat_map(|(r, v)| maps.map(|m| (format!("⦃{m}∣{r}⦄"), *v))).collect();
    // 2 つのかたまり -1 ≤ x ≤ -1/2・1/2 ≤ x ≤ 1 が、違う向きで [1/4, 1] に重なる（体積 3/4 · 4 が 2 つ）
    cases.push(("⦃(x^2,y,z)∣1/2<=abs(x)<=1,abs(y)<=1,abs(z)<=1⦄".into(), 6.0));
    for (row, want) in &cases {
        let m = with("", row, "", VIEW, 0);
        let (pos, idx, normals) = (m.positions(), m.indices(), m.normals());
        let (v, ..) = measure(&pos, &idx);
        assert!((v - want).abs() < 0.02 * want, "{row}: 向き付きの体積 {v}（答えは {want}）");
        // 陰影に使う頂点の法線も、面の表の向き
        let at = |v: &[f32], i: u32| -> [f64; 3] { std::array::from_fn(|k| f64::from(v[3 * i as usize + k])) };
        let back = idx
            .chunks_exact(3)
            .filter(|t| {
                let [a, b, c] = [0, 1, 2].map(|k| at(&pos, t[k]));
                let (u, w): ([f64; 3], [f64; 3]) = (std::array::from_fn(|k| b[k] - a[k]), std::array::from_fn(|k| c[k] - a[k]));
                let n = [u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0]];
                let mean = at(&normals, t[0]);
                (0..3).map(|k| n[k] * mean[k]).sum::<f64>() < -1e-12
            })
            .count();
        assert_eq!(back, 0, "{row}: 法線が裏向きの三角形");
    }
}

/// 不等式 1 本の領域は、比べるほかの不等式が無いので、等式の面と同じくらいの計算で済む（断面を動かすときの速さ）
#[test]
fn one_inequality_costs_as_much_as_its_surface() {
    let cost = |row: &str| {
        let m = with("", row, "", VIEW, 0);
        (m.indices().len() / 3, m.stats()[3])
    };
    let ((n, surface), (k, solid)) = (cost("x^2+2y^2+z^2=1"), cost("x^2+2y^2+z^2<=1"));
    println!("計算した点: 等式 {surface}・不等式 {solid}（三角形 {n}・{k}）");
    assert_eq!(n, k);
    assert!(solid < 1.5 * surface, "等式 {surface}・不等式 {solid}");
}
