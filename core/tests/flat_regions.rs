//! 1 次の不等式だけの領域（`graph_core::polytope`）を、画面と同じ入口（`plot`）で作り、体積・頂点・三角形の数を手計算の値と比べる。
//! 前は格子で作っていて、4 次元の立方体の断面に 25 万個の三角形を使っていた

use graph_core::equation::rot_dims;
use graph_core::{definitions, mesh, plot};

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
