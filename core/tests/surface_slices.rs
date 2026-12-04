//! 座標系の座標面で切る（文書 10 の SL12）。「座標面 = 位置で切ると、この形になるはず」という答えの表のテスト。
//!
//! `run` は、`flat_surface(写像, 名前, 並び)`・`flat_position(c)` を呼んでから、画面と同じ入口の `plot`（`flat`・`flat_slice`）を呼ぶ。
//! 表示範囲は座標系の座標の範囲（横, 奥, 位置 c）、設定の箱（`home_box`）は直交座標の箱。
//! 表の後ろに、GLSL が位置・回転によらないこと（道 1）、写像の区間が画素の答えを保つこと、時間、`flat_surface` を呼ばなければ今と同じことを確かめる。

use graph_core::eval::Program;
use graph_core::{coord_system, definitions, equation, flat_position, flat_surface, gpu2d, home_box, plot, MeshResult};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_3, FRAC_PI_6, PI, TAU};

const HOME: [f64; 6] = [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0];
const SPHERE: &str = "(r sin(theta) cos(phi), r sin(theta) sin(phi), r cos(theta))";
const SPHERE_NAMES: &str = "r,theta,phi";
const CYLINDER: &str = "(r cos(theta), r sin(theta), z)";
const CYLINDER_NAMES: &str = "r,theta,z";
/// 「曲面を書く…」の型のトーラス（文書 10 の SL12 のやること 11）
const TORUS: &str = "((2+a cos(v)) cos(u), (2+a cos(v)) sin(u), a sin(v))";
const TORUS_NAMES: &str = "a,u,v";

#[derive(Clone)]
struct S {
    map: &'static str,
    names: &'static str,
    order: [u32; 3],
    /// 表示範囲（横, 奥, 位置の範囲）
    dom: [f64; 6],
    pos: f64,
    dims: u32,
    slice: Vec<f64>,
    rot: Option<(usize, f64)>,
    /// 同じ座標系の式（座標の名前だけを送る）
    coord: &'static str,
    resolution: u32,
}

/// 球座標の r = c。並び [2, 1, 0] は横 φ・奥 θ
fn sphere(order: [u32; 3], pos: f64) -> S {
    let dom = match order {
        [2, 1, 0] => [0.0, TAU, 0.0, PI, 0.0, 5.0],
        _ => [0.0, PI, 0.0, TAU, 0.0, 5.0],
    };
    S { map: SPHERE, names: SPHERE_NAMES, order, dom, pos, dims: 3, slice: vec![0.0; 3], rot: None, coord: "", resolution: 80 }
}

fn run(src: &str, s: &S) -> Result<MeshResult, String> {
    definitions("");
    let n = s.dims as usize;
    let rd = equation::rot_dims(n);
    let mut rotation = vec![0.0; rd * (rd - 1) / 2];
    if let Some((k, a)) = s.rot {
        rotation[k] = a;
    }
    home_box(&HOME);
    flat_position(s.pos);
    if !s.map.is_empty() {
        flat_surface(s.map, s.names, &s.order);
    }
    if !s.coord.is_empty() {
        coord_system("", s.coord);
    }
    plot(
        src,
        &s.dom,
        150,
        s.resolution,
        "",
        &[],
        "",
        &[],
        "",
        s.dims,
        &[0, 1, 2],
        &s.slice,
        &vec![f64::NAN; 2 * n],
        "",
        &[],
        16,
        &rotation,
        &vec![0.0; rd],
        0.0,
        0,
        false,
        true,
        1,
        true,
        0,
    )
    .map_err(|_| format!("{src}: 誤り"))
}

/// 曲線・領域の頂点（横, 奥）。三角形の面積の和も返す
fn vertices(m: &mut MeshResult) -> (Vec<[f64; 2]>, f64) {
    let pos = m.positions();
    let mut pts: Vec<[f64; 2]> = pos.chunks_exact(3).filter(|p| p.iter().all(|v| v.is_finite())).map(|p| [p[0] as f64, p[1] as f64]).collect();
    let idx = m.indices();
    let mut area = 0.0;
    for t in idx.chunks_exact(3) {
        let q = |i: u32| [pos[i as usize * 3] as f64, pos[i as usize * 3 + 1] as f64];
        let (a, b, c) = (q(t[0]), q(t[1]), q(t[2]));
        area += 0.5 * ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])).abs();
    }
    for seg in [m.take_outline(), m.take_outline_dashed()] {
        pts.extend(seg.chunks_exact(3).filter(|p| p.iter().all(|v| v.is_finite())).map(|p| [p[0] as f64, p[1] as f64]));
    }
    (pts, area)
}

fn points(src: &str, s: &S) -> Vec<[f64; 2]> {
    let mut m = run(src, s).unwrap_or_else(|e| panic!("{e}"));
    vertices(&mut m).0
}

/// どの頂点も `want` のどれかの値に近く（座標 `a` が）、どの値にも頂点がある
fn on_lines(label: &str, v: &[[f64; 2]], a: usize, want: &[f64], tol: f64) {
    assert!(v.len() > 10, "{label}: 頂点 {} 個", v.len());
    for p in v {
        assert!(want.iter().any(|w| (p[a] - w).abs() < tol), "{label}: {p:?} が {want:?} の線の上にない");
    }
    for w in want {
        assert!(v.iter().any(|p| (p[a] - w).abs() < tol), "{label}: {w} の線が無い");
    }
}

/// もう一方の座標（`1 − a`）が範囲 [lo, hi] を `tol` まで覆う
fn covers(label: &str, v: &[[f64; 2]], a: usize, lo: f64, hi: f64, tol: f64) {
    let b = 1 - a;
    let min = v.iter().map(|p| p[b]).fold(f64::INFINITY, f64::min);
    let max = v.iter().map(|p| p[b]).fold(f64::NEG_INFINITY, f64::max);
    assert!(min <= lo + tol && max >= hi - tol, "{label}: [{min}, {max}] が [{lo}, {hi}] を覆わない");
}

/// 1: 球 r = 2（横 φ・奥 θ）を z = 1 で切ると、θ = π/3 の線（φ は 0〜2π の全部）
#[test]
fn sphere_cut_by_horizontal_plane() {
    let v = points("z=1", &sphere([2, 1, 0], 2.0));
    on_lines("z=1 [2,1,0]", &v, 1, &[FRAC_PI_3], 1e-4);
    covers("z=1 [2,1,0]", &v, 1, 0.0, TAU, 0.01);
}

/// 2: 横と奥を入れ替えても（⇄。並び [1, 2, 0]）、同じ線が入れ替わって出る
#[test]
fn swapped_axes_give_the_same_line() {
    let a = points("z=1", &sphere([2, 1, 0], 2.0));
    let b = points("z=1", &sphere([1, 2, 0], 2.0));
    on_lines("z=1 [1,2,0]", &b, 0, &[FRAC_PI_3], 1e-4);
    covers("z=1 [1,2,0]", &b, 0, 0.0, TAU, 0.01);
    // 線の位置（θ）は、入れ替える前と 1e-6 まで同じ
    let mean = |v: &[[f64; 2]], k: usize| v.iter().map(|p| p[k]).sum::<f64>() / v.len() as f64;
    assert!((mean(&a, 1) - mean(&b, 0)).abs() < 1e-6, "{} と {}", mean(&a, 1), mean(&b, 0));
}

/// 3: 円柱 ρ = 1（横 θ・奥 z）を z = x で切ると、z = cos θ の曲線
#[test]
fn cylinder_cut_by_oblique_plane() {
    let s = S { map: CYLINDER, names: CYLINDER_NAMES, order: [1, 2, 0], dom: [0.0, TAU, -3.0, 3.0, 0.0, 5.0], pos: 1.0, ..sphere([1, 2, 0], 1.0) };
    let v = points("z=x", &s);
    assert!(v.len() > 20, "頂点 {} 個", v.len());
    for p in &v {
        assert!((p[1] - p[0].cos()).abs() < 1e-4, "{p:?} が z = cos θ の上にない");
    }
    covers("z=x", &v, 1, 0.0, TAU, 0.01);
}

/// 4: 球 r = c と x² + y² + z² = 4: c = 1・1.9 では何も無く、c = 2 では座標面の全体（恒等式）
#[test]
fn sphere_meets_itself_only_at_its_radius() {
    for c in [1.0, 1.9] {
        let mut m = run("x^2+y^2+z^2=4", &sphere([1, 2, 0], c)).unwrap();
        let (v, _) = vertices(&mut m);
        assert!(v.is_empty(), "c = {c}: 頂点 {} 個（{}）", v.len(), m.kind());
    }
    let mut m = run("x^2+y^2+z^2=4", &sphere([1, 2, 0], 2.0)).unwrap();
    assert!(m.kind().contains("恒等式"), "{}", m.kind());
    let (_, area) = vertices(&mut m);
    assert!((area - PI * TAU).abs() < 1e-3 * PI * TAU, "面積 {area}（範囲の全体 {}）", PI * TAU);
    // 画素ごとの描き方（道 1）は使わない（F ≈ 0 の誤差の模様になる。領域の塗りのまま）
    assert!(!m.gpu2d_glsl().contains("G_MAPPED"), "恒等式なのに座標面の GLSL");
}

/// 5: 球 x² + y² + (z − 2)² = 1 を r = 2 で切ると、θ = arccos(7/8)
#[test]
fn offset_sphere() {
    let v = points("x^2+y^2+(z-2)^2=1", &sphere([1, 2, 0], 2.0));
    on_lines("x²+y²+(z−2)²=1", &v, 0, &[(7.0f64 / 8.0).acos()], 1e-4);
    assert!(((7.0f64 / 8.0).acos() - 0.5053605).abs() < 1e-7);
}

/// 6: 球 r = 1（横 θ・奥 φ）を x = 0 で切ると、φ = π/2・3π/2 の線。極（θ = 0, π の縁）には線を引かない
#[test]
fn meridian_plane_has_no_pole_edges() {
    let v = points("x=0", &sphere([1, 2, 0], 1.0));
    on_lines("x=0", &v, 1, &[FRAC_PI_2, 3.0 * FRAC_PI_2], 1e-4);
}

/// 7: (y, z) の 90° の回転で z = 1 を切ると、回さない y = −1 と同じ（どちらの頂点も、もう一方の式を満たす）
#[test]
fn rotation_is_composed() {
    let rotated = S { rot: Some((4, FRAC_PI_2)), ..sphere([1, 2, 0], 2.0) };
    let a = points("z=1", &rotated);
    let b = points("y=-1", &sphere([1, 2, 0], 2.0));
    assert!(a.len() > 20 && b.len() > 20, "{} {}", a.len(), b.len());
    // 画面の y = 2 sin θ sin φ
    for p in a.iter().chain(&b) {
        assert!((2.0 * p[0].sin() * p[1].sin() + 1.0).abs() < 1e-4, "{p:?} が y = −1 の上にない");
    }
    let near = |p: &[f64; 2], q: &[[f64; 2]]| q.iter().map(|r| (r[0] - p[0]).hypot(r[1] - p[1])).fold(f64::INFINITY, f64::min);
    for p in &a {
        assert!(near(p, &b) < 0.05, "{p:?}");
    }
    for p in &b {
        assert!(near(p, &a) < 0.05, "{p:?}");
    }
}

/// 8: 4 次元で w を断面 0.5 に隠すと、z + w = 1 は球 r = 2 の上で θ = arccos(1/4)
#[test]
fn hidden_coordinate_is_composed() {
    let s = S { dims: 4, slice: vec![0.0, 0.0, 0.0, 0.5], ..sphere([1, 2, 0], 2.0) };
    let v = points("z+w=1", &s);
    on_lines("z+w=1", &v, 0, &[0.25f64.acos()], 1e-4);
    assert!((0.25f64.acos() - 1.3181161).abs() < 1e-7);
}

/// 9: 自分で書いたトーラス（名前 a, u, v）の a = 0.5 を z = 0.25 で切ると、v = π/6・5π/6
#[test]
fn custom_torus() {
    let s = S { map: TORUS, names: TORUS_NAMES, order: [1, 2, 0], dom: [0.0, TAU, 0.0, TAU, 0.2, 1.5], pos: 0.5, ..sphere([1, 2, 0], 0.5) };
    let v = points("z=0.25", &s);
    on_lines("z=0.25", &v, 1, &[FRAC_PI_6, 5.0 * FRAC_PI_6], 1e-4);
    covers("z=0.25", &v, 1, 0.0, TAU, 0.01);
}

/// 10: 密度 1 − (x² + y² + z²)/4 を r = 1 で切ると、値はどこでも 0.75。色の範囲は c によらず、平面で切ったときと同じ
#[test]
fn density_on_sphere() {
    let src = "1-(x^2+y^2+z^2)/4";
    let values = |m: &MeshResult| m.complex_values().chunks_exact(3).map(|c| c[0] as f64).collect::<Vec<_>>();
    let m = run(src, &sphere([1, 2, 0], 1.0)).unwrap();
    assert!(m.value_paint(), "{}", m.kind());
    let v = values(&m);
    assert!(v.len() > 100, "値 {} 個", v.len());
    for x in &v {
        assert!((x - 0.75).abs() < 1e-6, "値 {x}");
    }
    let r1 = m.value_range();
    let r2 = run(src, &sphere([1, 2, 0], 2.5)).unwrap().value_range();
    let plane = run(src, &S { map: "", ..sphere([1, 2, 0], 0.0) }).unwrap().value_range();
    assert_eq!(r1, r2, "色の範囲が c で変わった");
    assert_eq!(r1, plane, "色の範囲が平面の切り口と違う");
}

/// 10 の続き: 値の誤差は 1e-9 まで（メッシュの値は f32 なので、式の値を直接比べる）
#[test]
fn density_values_are_exact() {
    let mut space = equation::Space::basic(3, [0, 1, 2], vec![0.0; 3]);
    space.flat_slice = true;
    space.flat_pos = 1.0;
    let map = equation::compile_surface_map(SPHERE, SPHERE_NAMES, &[1, 2, 0], &Default::default()).unwrap();
    space.surface = Some(std::rc::Rc::new(map));
    let plot = equation::compile_with("1-(x^2+y^2+z^2)/4", &Default::default(), &space).unwrap();
    let done = equation::take_surface();
    assert_eq!(done.count, 1);
    let equation::Plot::Scalar { prog, .. } = plot else { panic!("3 変数の関数でない") };
    for (t, p) in [(0.3, 1.0), (1.2, 4.0), (2.9, 0.1)] {
        let mut out = [num_complex::Complex64::new(0.0, 0.0)];
        prog.eval_batch(&[&[t], &[p], &[1.0]], &mut out);
        let v = out[0].re;
        assert!((v - 0.75).abs() < 1e-9, "({t}, {p}): {v}");
    }
}

/// 11: z/(x² + y² + z²)^{3/2} を r = 1（横 φ・奥 θ）で切ると、値は cos θ
#[test]
fn field_on_unit_sphere() {
    let m = run("z/(x^2+y^2+z^2)^(3/2)", &sphere([2, 1, 0], 1.0)).unwrap();
    assert!(m.value_paint(), "{}", m.kind());
    let pos = m.positions();
    let vals = m.complex_values();
    let mut n = 0;
    for (p, c) in pos.chunks_exact(3).zip(vals.chunks_exact(3)) {
        if !p[1].is_finite() || !c[0].is_finite() {
            continue;
        }
        n += 1;
        assert!((c[0] as f64 - (p[1] as f64).cos()).abs() < 1e-6, "θ = {}: {}", p[1], c[0]);
    }
    assert!(n > 100, "値 {n} 個");
}

/// 12: 同じ座標系の式（座標の名前の式）は代入しない: θ = φ/4 は（横 φ・奥 θ の平面の）直線
#[test]
fn same_coordinate_system_is_not_composed() {
    let s = S { coord: SPHERE_NAMES, ..sphere([2, 1, 0], 1.0) };
    let v = points("theta=phi/4", &s);
    assert!(v.len() > 10, "頂点 {} 個", v.len());
    for p in &v {
        assert!((p[1] - p[0] / 4.0).abs() < 1e-4, "{p:?} が θ = φ/4 の上にない");
    }
}

/// 13: 媒介変数表示・ベクトル場・常微分方程式は描かない（図形なし・説明に「座標面の断面では描きません」・誤りにしない）
#[test]
fn other_kinds_are_skipped() {
    for src in ["(cos(t), sin(t), 0)", "(-y, x, z)", "x'=y, y'=-x"] {
        let mut m = run(src, &sphere([1, 2, 0], 1.0)).unwrap_or_else(|e| panic!("{e}"));
        let (v, _) = vertices(&mut m);
        assert!(v.is_empty(), "{src}: 頂点 {} 個", v.len());
        assert!(m.kind().contains("座標面の断面では描きません"), "{src}: {}", m.kind());
    }
    // ほかの座標系の式も描かない
    let s = S { coord: "rho,theta,z", ..sphere([1, 2, 0], 1.0) };
    let m = run("rho=1", &s).unwrap();
    assert!(m.kind().contains("座標面の断面では描きません"), "{}", m.kind());
    // パラメータの定義・定数の値はそのまま
    let m = run("a=2", &sphere([1, 2, 0], 1.0)).unwrap();
    assert!(!m.kind().contains("描きません"), "{}", m.kind());
}

/// 道 1: 画素ごとの描き方の GLSL は、位置 c・回転によらない（座標系・並び・式だけで決まる）。並びが変われば変わる
#[test]
fn glsl_depends_only_on_the_coordinate_system() {
    let g1 = run("z=1", &sphere([2, 1, 0], 1.0)).unwrap();
    let g2 = run("z=1", &sphere([2, 1, 0], 1.7)).unwrap();
    let glsl = g1.gpu2d_glsl();
    assert!(glsl.contains("#define G_MAPPED 1"), "座標面の GLSL でない: {}", &glsl[..glsl.len().min(300)]);
    assert!(glsl.contains("uPos") && glsl.contains("gT0"), "{glsl}");
    assert_eq!(glsl, g2.gpu2d_glsl(), "位置で GLSL が変わった");
    assert_eq!(g1.gpu2d_affine(), g2.gpu2d_affine());
    let r = run("z=1", &S { rot: Some((4, 0.7)), ..sphere([2, 1, 0], 1.0) }).unwrap();
    assert_eq!(glsl, r.gpu2d_glsl(), "回転で GLSL が変わった");
    assert_ne!(g1.gpu2d_affine(), r.gpu2d_affine(), "回転が 1 次式に入っていない");
    let o = run("z=1", &sphere([1, 2, 0], 1.0)).unwrap();
    assert_ne!(glsl, o.gpu2d_glsl(), "並びを変えても GLSL が同じ");
    // 3 変数の関数も（値の塗りの印つき）
    let d = run("1-(x^2+y^2+z^2)/4", &sphere([1, 2, 0], 1.0)).unwrap();
    assert!(d.gpu2d_glsl().starts_with("#define G_VALUE 1\n#define G_MAPPED 1"), "{}", d.gpu2d_glsl());
    assert_eq!(d.gpu2d_glsl(), run("1-(x^2+y^2+z^2)/4", &sphere([1, 2, 0], 2.2)).unwrap().gpu2d_glsl());
    // 代入すると陽関数の曲線になる式（円柱の r 一定で z = x → z = c cos θ）も、代入する前の式の GLSL
    let cyl = |c: f64| S { map: CYLINDER, names: CYLINDER_NAMES, order: [1, 2, 0], dom: [0.0, TAU, -3.0, 3.0, 0.0, 5.0], pos: c, ..sphere([1, 2, 0], c) };
    let z1 = run("z=x", &cyl(1.0)).unwrap();
    assert!(z1.kind().starts_with("z = f(θ)"), "{}", z1.kind());
    assert!(z1.gpu2d_glsl().contains("#define G_MAPPED 1"), "{}", z1.kind());
    assert_eq!(z1.gpu2d_glsl(), run("z=x", &cyl(2.0)).unwrap().gpu2d_glsl());
}

/// 道 1 の参照: 画素の矩形の上で、写像の区間に 1 次式をかけた箱で式を測ると、曲線が通る矩形を「通らない」と言わない
/// （GPU の gFI と同じ組み立てを Rust で。写像の区間・1 次式・式の区間）
#[test]
fn mapped_intervals_keep_the_curve() {
    use graph_core::interval::Interval;
    // 球 r = 2（横 θ・奥 φ）の z = 1（θ = π/3）
    let map = equation::compile_surface_map(SPHERE, SPHERE_NAMES, &[1, 2, 0], &Default::default()).unwrap();
    let progs: Vec<Program> = map.exprs.iter().map(|e| Program::compile(e, &["x", "y", "z"]).unwrap()).collect();
    let f = Program::compile(&graph_core::parser::parse("z-1").unwrap(), &["x", "y", "z"]).unwrap();
    let c = 2.0;
    let n = 64;
    let (w, h) = (PI / n as f64, TAU / n as f64);
    let mut crossing = 0;
    for i in 0..n {
        for j in 0..n {
            let (x0, y0) = (i as f64 * w, j as f64 * h);
            let rect = [Interval { lo: x0, hi: x0 + w }, Interval { lo: y0, hi: y0 + h }, Interval { lo: c, hi: c }];
            let s: Vec<Interval> = progs.iter().map(|p| p.eval_interval_dec(&rect)).map(|d| Interval { lo: d.lo, hi: d.hi }).collect();
            let v = f.eval_interval_dec(&s);
            let truly = x0 <= FRAC_PI_3 && FRAC_PI_3 <= x0 + w;
            if truly {
                crossing += 1;
                assert!(v.lo <= 0.0 && 0.0 <= v.hi, "({x0}, {y0}) の矩形を曲線が通るのに、区間 {v:?} が 0 を含まない");
            }
        }
    }
    assert_eq!(crossing, n);
    // GLSL も同じ組み立て（写像 gT0〜gT2 の区間に 1 次式をかけて、式の区間へ）
    let g = gpu2d::scene_mapped(&equation::SurfaceGpu {
        map: map.exprs.clone().map(|e| Program::compile(&e, &["x", "y", "z"]).unwrap()),
        eqs: vec![Program::compile(&graph_core::parser::parse("z-1").unwrap(), &["x", "y", "z"]).unwrap()],
        cuts: vec![],
        strict: vec![],
        params: vec![],
        dims: 3,
        value: false,
    })
    .unwrap();
    assert!(g.glsl.contains("gs_term(uPA[k].x, s0)"), "{}", g.glsl);
}

/// `flat_surface` を呼ばなければ、今までと同じ（平面の切り口）。呼んだ後の次の呼び出しにも残らない
#[test]
fn without_surface_nothing_changes() {
    graph_core::mesh::set_fixed_timing(true);
    let plain = S { map: "", dom: [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], ..sphere([1, 2, 0], 0.5) };
    for src in ["x^2+y^2+z^2=4", "z=x^2-y^2", "x^2+y^2<=1", "1-(x^2+y^2+z^2)/4", "(cos(t), sin(t), 0)"] {
        let mut a = run(src, &plain).unwrap();
        // 座標面で 1 回切ってから、もう一度平面で
        let _ = run(src, &sphere([1, 2, 0], 1.0));
        let mut b = run(src, &plain).unwrap();
        // NaN（線の区切り）を含むので、ビットで比べる
        let bits = |v: Vec<f32>| v.into_iter().map(f32::to_bits).collect::<Vec<_>>();
        assert_eq!(bits(a.positions()), bits(b.positions()), "{src}: 頂点が変わった");
        assert_eq!(bits(a.take_outline()), bits(b.take_outline()), "{src}: 線が変わった");
        assert_eq!(a.gpu2d_glsl(), b.gpu2d_glsl(), "{src}: GLSL が変わった");
        assert_eq!(a.kind(), b.kind(), "{src}");
    }
}

/// 時間: 球 r = 2 の上のジャイロイド（陰関数の格子 80）は、平面の切り口の 3 倍以内
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn gyroid_on_sphere_is_fast() {
    let src = "sin(x) cos(y) + sin(y) cos(z) + sin(z) cos(x) = 0";
    graph_core::mesh::set_fixed_timing(true);
    let plain = S { map: "", dom: [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], ..sphere([1, 2, 0], 2.0) };
    let time = |s: &S| {
        let _ = run(src, s);
        let mut best = f64::INFINITY;
        for _ in 0..5 {
            let t = std::time::Instant::now();
            let _ = run(src, s);
            best = best.min(t.elapsed().as_secs_f64());
        }
        best
    };
    let p = time(&plain);
    let q = time(&sphere([1, 2, 0], 2.0));
    assert!(q < 3.0 * p.max(1e-3), "座標面 {q:.4} s・平面 {p:.4} s");
}
