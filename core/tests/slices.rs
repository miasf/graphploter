//! 断面の物差し（文書 10 の SL0）。「平面 = 位置で切ると、この形になるはず」という答えの表を先にテストにする。
//! 今通る行は普通のテスト。通らない行は `#[ignore = "SL1: …"]` のように、通すステップと理由を付ける。
//! 通らない行の一覧: `cargo test --release --test slices -- --ignored`
//!
//! SL1 の前の `run`: 位置 0 は今の `plot`（`flat`・`flat_slice`）。位置 ≠ 0 は、4 次元にして縦の座標を隠し、
//! 断面の値にその位置を入れる回り道（文書 10 の 1.2）。
//! SL1 の後は `graph_core::flat_position(pos)` を呼んでから `plot` する形に直し、回り道の分岐を消す（`DETOUR` を false にして `flat_position` を呼ぶ）。

use graph_core::{definitions, equation, plot};
use std::f64::consts::{PI, TAU};

const DOM: f64 = 3.0;
/// 媒介変数 v の範囲の始まり。0 だと平面 z = 0 が格子の継ぎ目と頂点の上に重なり、外側の円（v = 0）が切れない
/// （SL0 で見つけた今の動き。0 章）。閉じた曲面なので、始まりをずらしても同じ形
const V0: f64 = 0.3;
/// メッシュから出す円（媒介変数の曲面）の許し。格子の弦の分だけ半径が縮む
const MESH_TOL: f64 = 3e-3;

/// 断面の平面。画面の（横, 奥, 縦）= yz なら (y, z, x)、zx なら (z, x, y)、xy なら (x, y, z)（文書 10 の 2.4 の巡回）
#[derive(Clone, Copy)]
enum Plane {
    Yz,
    Zx,
    Xy,
}

impl Plane {
    /// 巡回させた `axes`（3 次元のとき）
    fn axes3(self) -> [u32; 3] {
        match self {
            Plane::Yz => [1, 2, 0],
            Plane::Zx => [2, 0, 1],
            Plane::Xy => [0, 1, 2],
        }
    }
    /// 縦（切る平面に垂直）の座標の番号
    fn vertical(self) -> usize {
        match self {
            Plane::Yz => 0,
            Plane::Zx => 1,
            Plane::Xy => 2,
        }
    }
    /// 回り道（4 次元）の `axes`: 縦の座標を隠し、4 番目の座標 w（値 0）を縦にする
    fn axes4(self) -> [u32; 3] {
        let a = self.axes3();
        [a[0], a[1], 3]
    }
}

enum Want {
    /// 中心が原点、半径 r の円
    Circle { r: f64 },
    /// 中心が原点の円がいくつか（半径の組。どの頂点もどれかの上、どの半径にも頂点がある）
    Circles(&'static [f64]),
    /// 中心 $(h_0, d_0)$ の円がいくつか
    CirclesAt(&'static [(f64, f64, f64)]),
    /// 軸が横・奥にそろった中心が原点の楕円（横の最大 a・奥の最大 b）
    Ellipse { a: f64, b: f64 },
    /// 原点 1 点
    Point,
    /// 何も無い（頂点 0）
    Empty,
    /// 三角形の面積の和
    Area(f64),
    /// 横 = 奥² + 1 のような関係（横の座標が奥の座標の関数）
    Curve(fn(f64) -> f64),
}

struct Case {
    src: &'static str,
    plane: Plane,
    pos: f64,
    /// 回転（`rotation` の添字 → 角度）。(0, 2) の組 = 添字 1
    rot: Option<(usize, f64)>,
    want: Want,
}

/// SL1 の前は、位置 ≠ 0 を 4 次元の回り道で渡す。SL1 の後は false にして `flat_position` を使う
const DETOUR: bool = true;

/// 画面と同じ入口で 2D の切り口を出し、頂点（x, y）と三角形の索引を返す。誤りになったら Err
fn run(c: &Case) -> Result<(Vec<[f64; 2]>, Vec<[f64; 2]>, usize, f32), String> {
    definitions("");
    let detour = DETOUR && c.pos != 0.0;
    let (dims, axes, slice) = if detour {
        let mut s = vec![0.0; 4];
        s[c.plane.vertical()] = c.pos;
        (4u32, c.plane.axes4(), s)
    } else {
        (3, c.plane.axes3(), vec![0.0; 3])
    };
    let rd = equation::rot_dims(dims as usize);
    let mut rotation = vec![0.0; rd * (rd - 1) / 2];
    if let Some((k, a)) = c.rot {
        rotation[k] = a;
    }
    let src = c.src;
    let m = std::panic::catch_unwind(|| {
        plot(
            src,
            &[-DOM, DOM, -DOM, DOM, -DOM, DOM],
            150,
            80,
            "u,v",
            &[0.0, TAU, V0, V0 + TAU],
            "",
            &[],
            "",
            dims,
            &axes,
            &slice,
            &vec![f64::NAN; 2 * dims as usize],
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
    })
    .map_err(|_| format!("{src}: panic"))?
    .map_err(|_| format!("{src}: 誤り"))?;
    let pos = m.positions();
    let mut pts: Vec<[f64; 2]> = vec![];
    for p in pos.chunks_exact(3) {
        if p.iter().all(|v| v.is_finite()) {
            pts.push([p[0] as f64, p[1] as f64]);
        }
    }
    // 三角形（領域）の面積の和
    let idx = m.indices();
    let mut tri = 0.0;
    for t in idx.chunks_exact(3) {
        let q = |i: u32| [pos[i as usize * 3] as f64, pos[i as usize * 3 + 1] as f64];
        let (a, b, c) = (q(t[0]), q(t[1]), q(t[2]));
        tri += 0.5 * ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])).abs();
    }
    // 線の図形は outline に入るものもある
    let mut m = m;
    let mut line_pts: Vec<[f64; 2]> = vec![];
    for seg in [m.take_outline(), m.take_outline_dashed()] {
        for p in seg.chunks_exact(3) {
            if p.iter().all(|v| v.is_finite()) {
                line_pts.push([p[0] as f64, p[1] as f64]);
            }
        }
    }
    Ok((pts, line_pts, idx.len() / 3, tri as f32))
}

fn vertices(c: &Case) -> Vec<[f64; 2]> {
    let (mut a, b, _, _) = run(c).unwrap_or_else(|e| panic!("{e}"));
    a.extend(b);
    a
}

fn check(c: &Case) {
    let label = format!("{} pos={}", c.src, c.pos);
    let v = vertices(c);
    match &c.want {
        Want::Circle { r } => {
            assert!(v.len() > 20, "{label}: 頂点 {} 個", v.len());
            for p in &v {
                assert!((p[0].hypot(p[1]) - r).abs() < 1e-4, "{label}: {p:?} の半径が {r} でない");
            }
        }
        Want::Circles(rs) => {
            assert!(v.len() > 20, "{label}: 頂点 {} 個", v.len());
            for p in &v {
                let rr = p[0].hypot(p[1]);
                assert!(rs.iter().any(|r| (rr - r).abs() < MESH_TOL), "{label}: {p:?} の半径 {rr} が {rs:?} のどれでもない");
            }
            for r in rs.iter() {
                assert!(v.iter().any(|p| (p[0].hypot(p[1]) - r).abs() < MESH_TOL), "{label}: 半径 {r} の頂点が無い");
            }
        }
        Want::CirclesAt(cs) => {
            assert!(v.len() > 20, "{label}: 頂点 {} 個", v.len());
            for p in &v {
                assert!(cs.iter().any(|&(h, d, r)| ((p[0] - h).hypot(p[1] - d) - r).abs() < MESH_TOL), "{label}: {p:?} がどの円の上にもない");
            }
            for &(h, d, r) in cs.iter() {
                assert!(v.iter().any(|p| ((p[0] - h).hypot(p[1] - d) - r).abs() < MESH_TOL), "{label}: 円 ({h}, {d}, {r}) の頂点が無い");
            }
        }
        Want::Ellipse { a, b } => {
            assert!(v.len() > 20, "{label}: 頂点 {} 個", v.len());
            for p in &v {
                let e = (p[0] / a).powi(2) + (p[1] / b).powi(2);
                assert!((e - 1.0).abs() < 1e-3, "{label}: {p:?} が楕円の上にない（{e}）");
            }
            let (mh, md) = v.iter().fold((0.0f64, 0.0f64), |(h, d), p| (h.max(p[0].abs()), d.max(p[1].abs())));
            assert!((mh - a).abs() < 1e-3 && (md - b).abs() < 1e-3, "{label}: 最大 ({mh}, {md}) が ({a}, {b}) でない");
        }
        Want::Point => {
            assert!(!v.is_empty(), "{label}: 1 点も無い");
            for p in &v {
                assert!(p[0].hypot(p[1]) < 1e-3, "{label}: {p:?} が原点でない");
            }
        }
        Want::Empty => assert!(v.is_empty(), "{label}: 何も無いはずが頂点 {} 個（先頭 {:?}）", v.len(), v.first()),
        Want::Area(a) => {
            let (_, _, _, tri) = run(c).unwrap();
            assert!((tri as f64 - a).abs() < 0.01 * a, "{label}: 面積 {tri} が {a} の 1 % 以内でない");
        }
        Want::Curve(f) => {
            assert!(v.len() > 20, "{label}: 頂点 {} 個", v.len());
            for p in &v {
                assert!((p[0] - f(p[1])).abs() < 1e-3, "{label}: {p:?} が曲線の上にない（{}）", f(p[1]));
            }
            let (lo, hi) = v.iter().fold((f64::MAX, f64::MIN), |(l, h), p| (l.min(p[1]), h.max(p[1])));
            assert!(hi - lo > 1.0, "{label}: 奥の幅 {} が狭い", hi - lo);
        }
    }
}

fn case(src: &'static str, plane: Plane, pos: f64, want: Want) -> Case {
    Case { src, plane, pos, rot: None, want }
}

const SPHERE: &str = "x^2+y^2+z^2=4";
const ELLIPSOID: &str = "x^2+y^2/4+z^2/9=1";
const PARABOLOID: &str = "z=x^2+y^2";
const BALL: &str = "x^2+y^2+z^2<=4";
const TORUS: &str = "((2+0.5cos(v))cos(u),(2+0.5cos(v))sin(u),0.5sin(v))";

// ---------------------------------------------------------------- 1. 球

#[test]
fn r1_sphere_xy_c0() {
    check(&case(SPHERE, Plane::Xy, 0.0, Want::Circle { r: 2.0 }));
}
#[test]
fn r1_sphere_xy_c1() {
    check(&case(SPHERE, Plane::Xy, 1.0, Want::Circle { r: 3f64.sqrt() }));
}
#[test]
fn r1_sphere_xy_c19() {
    check(&case(SPHERE, Plane::Xy, 1.9, Want::Circle { r: (4.0f64 - 1.9 * 1.9).sqrt() }));
}

// ---------------------------------------------------------------- 2. 球の外

#[test]
fn r2_sphere_xy_outside() {
    check(&case(SPHERE, Plane::Xy, 2.5, Want::Empty));
}

// ---------------------------------------------------------------- 3. 楕円体を yz で

#[test]
fn r3_ellipsoid_yz_c05() {
    let s = 0.75f64.sqrt();
    check(&case(ELLIPSOID, Plane::Yz, 0.5, Want::Ellipse { a: 2.0 * s, b: 3.0 * s }));
}
/// 位置 0 の同じ式（巡回した軸だけを確かめる。今の `plot` で通る）
#[test]
fn r3_ellipsoid_yz_c0() {
    check(&case(ELLIPSOID, Plane::Yz, 0.0, Want::Ellipse { a: 2.0, b: 3.0 }));
}

// ---------------------------------------------------------------- 4. 放物面（縦 = 式）

#[test]
fn r4_paraboloid_xy_c1() {
    check(&case(PARABOLOID, Plane::Xy, 1.0, Want::Circle { r: 1.0 }));
}
#[test]
fn r4_paraboloid_xy_c0() {
    check(&case(PARABOLOID, Plane::Xy, 0.0, Want::Point));
}
#[test]
fn r4_paraboloid_xy_cm1() {
    check(&case(PARABOLOID, Plane::Xy, -1.0, Want::Empty));
}

// ---------------------------------------------------------------- 5. 放物面を zx で（y = 1）

#[test]
fn r5_paraboloid_zx_y1() {
    check(&case(PARABOLOID, Plane::Zx, 1.0, Want::Curve(|d| d * d + 1.0)));
}

// ---------------------------------------------------------------- 6. 球体（領域）

#[test]
fn r6_ball_xy_c1() {
    check(&case(BALL, Plane::Xy, 1.0, Want::Area(3.0 * PI)));
}

// ---------------------------------------------------------------- 7. トーラス（媒介変数）を xy で

#[test]
fn r7_torus_xy_c0() {
    check(&case(TORUS, Plane::Xy, 0.0, Want::Circles(&[1.5, 2.5])));
}
#[test]
#[ignore = "SL1: 媒介変数の曲面は 4 次元の回り道で隠せない。slice_mesh(&m, c) で通る"]
fn r7_torus_xy_c03() {
    check(&case(TORUS, Plane::Xy, 0.3, Want::Circles(&[1.6, 2.4])));
}

// ---------------------------------------------------------------- 8. トーラスを yz で

#[test]
fn r8_torus_yz_c0() {
    check(&case(TORUS, Plane::Yz, 0.0, Want::CirclesAt(&[(2.0, 0.0, 0.5), (-2.0, 0.0, 0.5)])));
}

// ---------------------------------------------------------------- 9. z = 0 の上の円板（#162）

#[test]
fn r9_disk_on_the_plane_c0() {
    check(&case("z=0,x^2+y^2<=1", Plane::Xy, 0.0, Want::Area(PI)));
}
#[test]
#[ignore = "SL1: 回り道では z = 0 が定数の式になり誤りになる。式の縦の座標を c に置き換えると空になる"]
fn r9_disk_on_the_plane_c01() {
    check(&case("z=0,x^2+y^2<=1", Plane::Xy, 0.1, Want::Empty));
}

// ---------------------------------------------------------------- 10. 縦の座標を使わない式

#[test]
fn r10_cylinder_ignores_the_position() {
    let a = case("x^2+y^2=4", Plane::Xy, 0.0, Want::Circle { r: 2.0 });
    let b = case("x^2+y^2=4", Plane::Xy, 1.0, Want::Circle { r: 2.0 });
    check(&a);
    check(&b);
    let (pa, la, ..) = run(&a).unwrap();
    let (pb, lb, ..) = run(&b).unwrap();
    assert_eq!(pa.len(), pb.len());
    assert_eq!(la.len(), lb.len());
    for (p, q) in pa.iter().chain(&la).zip(pb.iter().chain(&lb)) {
        assert_eq!(p[0].to_bits(), q[0].to_bits());
        assert_eq!(p[1].to_bits(), q[1].to_bits());
    }
}

// ---------------------------------------------------------------- 11. 回した球

/// 球 `(x-1)^2+y^2+z^2=1` を、xz の回転 90° で回す（中心は (1, 0, 0) → (0, 0, 1)。`excluded.rs` の回転の向き）。
/// xy で c = 0.5 の円: 半径 $\sqrt{1 - (c - 1)^2} = \sqrt{0.75}$、中心は原点
#[test]
fn r11_rotated_sphere_xy_c05() {
    let c = Case { src: "(x-1)^2+y^2+z^2=1", plane: Plane::Xy, pos: 0.5, rot: Some((1, PI / 2.0)), want: Want::Circle { r: 0.75f64.sqrt() } };
    check(&c);
}
