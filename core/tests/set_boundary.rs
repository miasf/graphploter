//! 集合の境界の物差し（文書 11 の BD0）。答えの表を先にテストにする。
//! 今通る行は普通のテスト。通らない行は `#[ignore = "BD2"]` のように、通すステップの名前を付ける。
//! 通らない行の一覧: `cargo test --release --test set_boundary -- --ignored`

use graph_core::{definitions, plot, MeshResult};
use std::f64::consts::PI;

const DOM: [f64; 6] = [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0];

/// 画面と同じ入口（`sets_and_slices.rs` の `draw` と同じ引数）。表示範囲は ±3
fn draw(src: &str, defs: &str, flat: bool) -> MeshResult {
    definitions(defs);
    plot(src, &DOM, 150, 80, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, flat, 1, false, 0)
        .unwrap_or_else(|_| panic!("{src} が描けない"))
}

/// 線の長さ。`take_outline`・`take_outline_dashed` は (x, y, z) の 3 つ組を並べ、NaN の組で折れ線を区切る
fn length(segs: &[f32]) -> f64 {
    let mut total = 0.0;
    let mut prev: Option<[f64; 3]> = None;
    for c in segs.chunks_exact(3) {
        if !c.iter().all(|v| v.is_finite()) {
            prev = None;
            continue;
        }
        let p = [c[0] as f64, c[1] as f64, c[2] as f64];
        if let Some(q) = prev {
            total += ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt();
        }
        prev = Some(p);
    }
    total
}

/// 三角形の面積の和
fn area(m: &MeshResult) -> f64 {
    let (pos, idx) = (m.positions(), m.indices());
    let p = |i: u32| {
        let i = i as usize * 3;
        [pos[i] as f64, pos[i + 1] as f64, pos[i + 2] as f64]
    };
    idx.chunks_exact(3)
        .map(|t| {
            let (a, b, c) = (p(t[0]), p(t[1]), p(t[2]));
            let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
            let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            0.5 * (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt()
        })
        .sum()
}

// ---------------------------------------------------------------- 1. 2D の線の表

/// 表の 1 行。長さは ±1 %（0 のときは 1e-3 まで）、丸の位置は ±1e-3
struct Row2d {
    src: &'static str,
    defs: &'static str,
    solid: f64,
    dashed: f64,
    holes: Vec<[f64; 2]>,
    marks: Vec<[f64; 2]>,
    /// |x| < 0.01・|y| < 0.9 に線の点が無いこと（左半分だけ開いた円板の x = 0 の偽の線）
    no_line_on_x0: bool,
}

fn row(src: &'static str, defs: &'static str, solid: f64, dashed: f64) -> Row2d {
    Row2d { src, defs, solid, dashed, holes: vec![], marks: vec![], no_line_on_x0: false }
}

fn near_len(got: f64, want: f64) -> bool {
    (got - want).abs() <= 0.01 * want + 1e-3
}

fn has_point(pts: &[f32], q: [f64; 2]) -> bool {
    pts.chunks_exact(3).any(|p| (p[0] as f64 - q[0]).abs() < 1e-3 && (p[1] as f64 - q[1]).abs() < 1e-3)
}

fn check(r: &Row2d) {
    let mut m = draw(r.src, r.defs, true);
    let (solid, dashed) = (m.take_outline(), m.take_outline_dashed());
    let (holes, marks) = (m.take_holes(), m.take_marks());
    let (s, d) = (length(&solid), length(&dashed));
    assert!(near_len(s, r.solid), "{}: 実線 {s}（正解 {}）", r.src, r.solid);
    assert!(near_len(d, r.dashed), "{}: 破線 {d}（正解 {}）", r.src, r.dashed);
    assert_eq!(holes.len() / 3, r.holes.len(), "{}: 白丸 {holes:?}", r.src);
    assert_eq!(marks.len() / 3, r.marks.len(), "{}: 黒丸 {marks:?}", r.src);
    for q in &r.holes {
        assert!(has_point(&holes, *q), "{}: 白丸 {q:?} が無い: {holes:?}", r.src);
    }
    for q in &r.marks {
        assert!(has_point(&marks, *q), "{}: 黒丸 {q:?} が無い: {marks:?}", r.src);
    }
    if r.no_line_on_x0 {
        let bad = solid.chunks_exact(3).chain(dashed.chunks_exact(3)).any(|p| p[0].is_finite() && (p[0] as f64).abs() < 0.01 && (p[1] as f64).abs() < 0.9);
        assert!(!bad, "{}: x = 0 の上に偽の線がある", r.src);
    }
}

macro_rules! rows {
    ($($(#[$a:meta])* $name:ident => $row:expr;)*) => {
        $( $(#[$a])* #[test] fn $name() { check(&$row) } )*
    };
}

const RING_DEFS: &str = "A = ⦃(x,y)∣x^2+y^2<=4⦄\nB = ⦃(x,y)∣x^2+y^2<=1⦄";

/// 曲線 y = √x（0 ≤ x ≤ 3）の長さ
fn sqrt_arc() -> f64 {
    let t = 3f64.sqrt();
    t / 2.0 * 13f64.sqrt() + (2.0 * t).asinh() / 4.0
}

/// 双曲線 y = 1/x の、表示範囲（|y| ≤ 3）の中の長さ（2 つの枝）
fn hyperbola_arc() -> f64 {
    let (a, b, n) = (1.0 / 3.0, 3.0, 200_000);
    let h = (b - a) / n as f64;
    let one: f64 = (0..n).map(|i| (1.0 + (a + (i as f64 + 0.5) * h).powi(-4)).sqrt() * h).sum();
    2.0 * one
}

rows! {
    // 今の動きで正しい行
    open_disk_is_dashed => row("x^2+y^2<1", "", 0.0, 2.0 * PI);
    closed_disk_is_solid => row("x^2+y^2<=1", "", 2.0 * PI, 0.0);
    annulus_inequalities => row("1<x^2+y^2<=4", "", 4.0 * PI, 2.0 * PI);
    thin_circle_is_solid => row("(x^2+y^2-1)^2<=0", "", 2.0 * PI, 0.0);
    #[ignore = "BD2"] open_union_is_dashed => row("x^2+y^2<1∨x^2+y^2>1", "", 0.0, 2.0 * PI);
    hyperbola_and_pole => row("y<=1/x", "", hyperbola_arc(), 6.0);

    // 集合の書き方・名前の集合は、今は像集合の道で線が無い
    #[ignore = "BD2"] open_disk_set_builder => row("⦃(x,y)∣x^2+y^2<1⦄", "", 0.0, 2.0 * PI);
    #[ignore = "BD2"] closed_disk_set_builder => row("⦃(x,y)∣x^2+y^2<=1⦄", "", 2.0 * PI, 0.0);
    #[ignore = "BD2"] annulus_set_builder => row("⦃(x,y)∣1<x^2+y^2<=4⦄", "", 4.0 * PI, 2.0 * PI);
    #[ignore = "BD2"] annulus_difference => row("A∖B", RING_DEFS, 4.0 * PI, 2.0 * PI);
    annulus_membership => row("(x,y)∈A∖B", RING_DEFS, 4.0 * PI, 2.0 * PI);
    // 角を除いた正方形・原点を除いた円板
    #[ignore = "BD2"] square_minus_corner_set => Row2d { holes: vec![[0.0, 0.0]], ..row("⦃(x,y)∣0<=x<=1,0<=y<=1⦄∖⦃(0,0)⦄", "", 4.0, 0.0) };
    #[ignore = "BD2"] square_minus_corner_neq => Row2d { holes: vec![[0.0, 0.0]], ..row("0<=x<=1,0<=y<=1,x^2+y^2≠0", "", 4.0, 0.0) };
    #[ignore = "BD2"] punctured_disk_boundary => Row2d { holes: vec![[0.0, 0.0]], ..row("0<x^2+y^2<=1", "", 2.0 * PI, 0.0) };
    // 境界でない零点・混ざった不等号・かたまりの継ぎ目
    #[ignore = "BD2"] square_everywhere_has_no_boundary => row("y^2>=0", "", 0.0, 0.0);
    #[ignore = "BD2"] half_open_disk => Row2d { no_line_on_x0: true, ..row("(x^2+y^2<=1∧x>=0)∨(x^2+y^2<1∧x<0)", "", PI, PI) };
    #[ignore = "BD2"] union_of_closed_and_open_disks => Row2d { marks: vec![[0.5, 3f64.sqrt() / 2.0], [0.5, -(3f64.sqrt()) / 2.0]], ..row("x^2+y^2<1∨(x-1)^2+y^2<=1", "", 4.0 * PI / 3.0, 4.0 * PI / 3.0) };
    #[ignore = "BD2"] neq_cut_line => row("x≠0", "", 0.0, 6.0);
    #[ignore = "BD2"] sqrt_domain_edge => row("y<=sqrt(x)", "", sqrt_arc() + 3.0, 0.0);
}

/// `0<=x<=1,mod(floor(3x),3)≠1`: `≠` を捨てず、帯 [0,1/3) と [2/3,1] だけを塗る（面積 6 × 2/3 = 4）
#[test]
#[ignore = "BD2"]
fn stripes_with_neq_fill_two_thirds() {
    let m = draw("0<=x<=1,mod(floor(3x),3)≠1", "", true);
    let a = area(&m);
    assert!((a - 4.0).abs() < 0.04, "面積 {a}（正解 4）");
}

/// 折れ線の長さの測り方（NaN で区切る）の確かめ
#[test]
fn length_of_polylines_is_summed() {
    let n = f32::NAN;
    assert!((length(&[0.0, 0.0, 0.0, 3.0, 4.0, 0.0, n, n, n, 1.0, 1.0, 0.0, 1.0, 2.0, 0.0]) - 6.0).abs() < 1e-9);
}

// ---------------------------------------------------------------- 2. 点ごとの型の表

/// 点の型の表: (集合の式, 点, 期待する (V(p−δn), V(p), V(p+δn)) の文字列)。
/// `SetScene`（BD1）がまだ無いので、データだけ置く。呼ぶテスト関数は BD1 で足す。
/// 法線は、点から候補の線への最短の向き（外向き）とする
const TABLE_TYPES: &[(&str, [f64; 2], &str)] = &[
    ("x^2+y^2<=1", [1.0, 0.0], "(1,1,0)"),
    ("x^2+y^2<1", [1.0, 0.0], "(1,0,0)"),
    ("y^2>=0", [1.0, 0.0], "(1,1,1)"),
    ("(x^2+y^2-1)^2<=0", [1.0, 0.0], "(0,1,0)"),
    ("x≠0", [0.0, 1.0], "(1,0,1)"),
];

/// 2.2 の演算の表: (名前, 入力, 演算, 期待)。演算は closure・interior・boundary・exterior
const TABLE_OPS: &[(&str, &str, &str, &str)] = &[
    ("閉じた円板の円", "(1,1,0)", "boundary", "(0,1,0)"),
    ("円の境界の境界", "(0,1,0)", "boundary", "(0,1,0)"),
    ("円の境界の内部", "(0,1,0)", "interior", "(0,0,0)"),
    ("閉じた円板の内部", "(1,1,0)", "interior", "(1,0,0)"),
    ("開いた円板の閉包", "(1,0,0)", "closure", "(1,1,0)"),
    ("はみ出した線分の内部", "(0,1,0)", "interior", "(0,0,0)"),
    ("はみ出した線分の内部の閉包", "(0,0,0)", "closure", "(0,0,0)"),
    ("切れ目の境界", "(1,0,1)", "boundary", "(0,1,0)"),
    ("境界でない点の境界", "(1,1,1)", "boundary", "(0,0,0)"),
    ("閉じた円板の外部", "(1,1,0)", "exterior", "(0,0,1)"),
];

fn triple(s: &str) -> [bool; 3] {
    let v: Vec<bool> = s.trim_matches(|c| c == '(' || c == ')').split(',').map(|t| t.trim() == "1").collect();
    assert_eq!(v.len(), 3, "{s}");
    [v[0], v[1], v[2]]
}

/// 2.2 の表の規則を、そのままタプルの上で書いた参照実装（表のデータの自己検査用。BD1 の `Triple` と比べる）
fn apply(op: &str, [a, b, c]: [bool; 3]) -> [bool; 3] {
    match op {
        "closure" => [a, a || b || c, c],
        "interior" => [a, a && b && c, c],
        "boundary" => [false, (a || b || c) && !(a && b && c), false],
        "exterior" => [!a, !a && !b && !c, !c],
        _ => panic!("{op}"),
    }
}

#[test]
fn type_tables_are_consistent() {
    for (_, _, t) in TABLE_TYPES {
        triple(t);
    }
    for (name, input, op, want) in TABLE_OPS {
        assert_eq!(apply(op, triple(input)), triple(want), "{name}");
    }
    // ∂∂V = ∂V・(∂V)° = ∅ は、どの 3 つ組でも成り立つ
    for bits in 0..8u8 {
        let t = [bits & 1 != 0, bits & 2 != 0, bits & 4 != 0];
        let b = apply("boundary", t);
        assert_eq!(apply("boundary", b), b);
        assert_eq!(apply("interior", b), [false; 3]);
    }
}

// ---------------------------------------------------------------- 3. 3D の表

fn solid(src: &str) -> MeshResult {
    draw(src, "", false)
}

#[test]
fn ball_surface_area() {
    let a = area(&solid("x^2+y^2+z^2<=4"));
    assert!((a - 16.0 * PI).abs() < 0.01 * 16.0 * PI, "{a}");
}

#[test]
fn thin_sphere_is_drawn() {
    let a = area(&solid("(x^2+y^2+z^2-1)^2<=0"));
    assert!((a - 4.0 * PI).abs() < 0.01 * 4.0 * PI, "{a}");
}

#[test]
fn shell_surface_area() {
    let a = area(&solid("1<=x^2+y^2+z^2<=4"));
    assert!((a - 20.0 * PI).abs() < 0.01 * 20.0 * PI, "{a}");
}

#[test]
#[ignore = "BD4"]
fn whole_space_has_no_faces() {
    let m = solid("z^2>=0");
    assert_eq!(m.indices().len(), 0, "三角形 {} 枚", m.indices().len() / 3);
}

#[test]
#[ignore = "BD4"]
fn sqrt_domain_edge_wall_in_3d() {
    let m = solid("z<=sqrt(x)");
    let n = m.positions().chunks_exact(3).filter(|p| (p[0] as f64).abs() < 0.05 && (p[2] as f64) < -0.5).count();
    assert!(n > 0, "x = 0 の壁の頂点が無い");
}

// ---------------------------------------------------------------- 4. 積分の表（BD5・BD6）

/// 境界の上の積分の式の組み立て。`set` は集合の式、`mark`・`body` は `@intset` の印と中身
fn boundary_integral(vars: &str, set: &str, mark: &str, body: &str) -> String {
    format!("@intset(({vars}), ({vars})∈∂{set}; {mark})({body})")
}

fn disk() -> &'static str {
    "⦃(x,y)∣x^2+y^2<=1⦄"
}

fn integral_rows() -> Vec<(String, f64, f64)> {
    let f2 = "(-y,x)";
    let v = "{vec}";
    let mut t = vec![
        (boundary_integral("x,y", disk(), v, f2), 2.0 * PI, 1e-9),
        (boundary_integral("x,y", "⦃(x,y)∣x^2+y^2<1⦄", v, f2), 2.0 * PI, 1e-9),
        (boundary_integral("x,y", "⦃(x,y)∣1<=x^2+y^2<=4⦄", v, f2), 6.0 * PI, 1e-7),
        (boundary_integral("x,y", "(⦃(x,y)∣x^2+y^2<=4⦄∖⦃(x,y)∣x^2+y^2<=1⦄)", v, f2), 6.0 * PI, 1e-7),
        (boundary_integral("x,y", "⦃(x,y)∣0<=x<=1,0<=y<=1⦄", v, f2), 2.0, 1e-10),
        (boundary_integral("x,y", "⦃(x,y)∣abs(x)+abs(y)<=1⦄", v, f2), 4.0, 1e-7),
        (boundary_integral("x,y", "⦃(x,y)∣abs(x)+abs(y)<=1⦄", "{d_s}", "1"), 4.0 * 2f64.sqrt(), 1e-7),
        (boundary_integral("x,y", "⦃(x,y)∣x^2+y^2<=1∧y^2>=0⦄", v, f2), 2.0 * PI, 1e-9),
        (boundary_integral("x,y", "⦃(x,y)∣(x^2+y^2<=1∧x>=0)∨(x^2+y^2<1∧x<0)⦄", v, f2), 2.0 * PI, 1e-9),
        (boundary_integral("x,y", disk(), v, "(-y^3,x^3)"), 1.5 * PI, 1e-8),
    ];
    let f3 = "(x,y,z)";
    t.extend([
        (boundary_integral("x,y,z", "⦃(x,y,z)∣x^2+y^2+z^2<=1⦄", v, f3), 4.0 * PI, 1e-7),
        (boundary_integral("x,y,z", "⦃(x,y,z)∣1<=x^2+y^2+z^2<=4⦄", v, f3), 28.0 * PI, 1e-6),
        (boundary_integral("x,y,z", "⦃(x,y,z)∣abs(x)<=1,abs(y)<=1,abs(z)<=1⦄", v, f3), 24.0, 1e-8),
        (boundary_integral("x,y,z", "⦃(x,y,z)∣x^2+y^2<=1,0<=z<=1⦄", v, f3), 3.0 * PI, 1e-7),
    ]);
    t
}

#[test]
#[ignore = "BD5"]
fn boundary_integrals_of_regions() {
    let mut bad = vec![];
    for (src, want, tol) in integral_rows() {
        match graph_core::equation::eval_constant(&src) {
            Ok(v) if (v - want).abs() <= tol * want.abs().max(1.0) => {}
            r => bad.push(format!("{src} = {r:?}（正解 {want}、許し {tol}）")),
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
#[ignore = "BD5"]
fn unbounded_region_boundary_is_an_error() {
    let src = boundary_integral("x,y", "⦃(x,y)∣y>=x^2⦄", "{vec}", "(-y,x)");
    let e = graph_core::equation::eval_constant(&src).expect_err("限りなく続く集合は誤り");
    assert!(e.contains("不等式で区切"), "{e}");
}

/// 曲面 S の縁の上の積分と面積分（F = (-y, x, 0)、∇×F = (0,0,2)）。(曲面の集合の式, 縁の値, 面積分の値, 許し)
const STOKES_ROWS: &[(&str, f64, f64, f64)] = &[
    ("⦃(x,y,z)∣z=0,x^2+y^2<=1⦄", 2.0 * PI, 2.0 * PI, 1e-9),
    ("⦃(x,y,z)∣0=z,x^2+y^2<=1⦄", 2.0 * PI, 2.0 * PI, 1e-9),
    ("⦃(x,y,z)∣-z=0,x^2+y^2<=1⦄", 2.0 * PI, 2.0 * PI, 1e-9),
    ("⦃(x,y,z)∣z=0,1<=x^2+y^2<=4⦄", 6.0 * PI, 6.0 * PI, 1e-7),
    ("⦃(x,y,z)∣x^2+y^2+z^2=1,z>=0⦄", 2.0 * PI, 2.0 * PI, 1e-7),
    ("⦃(x,y,z)∣z=x^2+y^2,z<=1⦄", 2.0 * PI, 2.0 * PI, 1e-7),
];

#[test]
#[ignore = "BD6"]
fn stokes_both_sides_agree() {
    let mut bad = vec![];
    for (set, edge, surface, tol) in STOKES_ROWS {
        let l = boundary_integral("x,y,z", set, "{vec}", "(-y,x,0)");
        let r = format!("@intset((x,y,z), (x,y,z)∈{set}; {{vec}})((0,0,2))");
        for (src, want) in [(l, edge), (r, surface)] {
            match graph_core::equation::eval_constant(&src) {
                Ok(v) if (v - want).abs() <= tol * want.abs().max(1.0) => {}
                res => bad.push(format!("{src} = {res:?}（正解 {want}）")),
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
