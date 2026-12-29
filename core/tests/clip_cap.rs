//! 切り口のふた（`clip_cap.rs`）の基準値。期待値は手計算（面積・体積は積分の閉じた式）。

use graph_core::clip_cap::{region_cap_of, RegionCap};
use graph_core::clip_region::{read_region, set_region};
use graph_core::mesh::{Domain, Field};
use graph_core::{eval::Program, parser::parse};
use std::f64::consts::PI;

const BOX: Domain = Domain { lo: [-5.0; 3], hi: [5.0; 3] };

/// 立体 G_1 ≤ 0, … の、範囲 `region` でのふた
fn cap(solid: &[&str], region: &str, cut: Option<(usize, f64, bool)>) -> RegionCap {
    cap_at(solid, region, cut, BOX)
}
fn cap_at(solid: &[&str], region: &str, cut: Option<(usize, f64, bool)>, dom: Domain) -> RegionCap {
    let cuts: Vec<Program> = solid.iter().map(|s| Program::compile(&parse(s).unwrap(), &["x", "y", "z"]).unwrap()).collect();
    read_region(region, "", "", &[]).unwrap_or_else(|e| panic!("{region}: {e}"));
    let out = region_cap_of(&[Field::region(&cuts)], [0, 1, 2], &[0.0; 3], dom, cut);
    set_region(None);
    out
}
struct Shape {
    p: Vec<[f64; 3]>,
    n: Vec<[f64; 3]>,
    t: Vec<[usize; 3]>,
    edges: Vec<f32>,
}
fn shape(mut c: RegionCap) -> Shape {
    let three = |v: Vec<f32>| v.chunks_exact(3).map(|p| [p[0] as f64, p[1] as f64, p[2] as f64]).collect();
    Shape { p: three(c.take_positions()), n: three(c.take_normals()), t: c.take_indices().chunks_exact(3).map(|t| [t[0] as usize, t[1] as usize, t[2] as usize]).collect(), edges: c.take_edges() }
}
impl Shape {
    fn each(&self) -> impl Iterator<Item = ([[f64; 3]; 3], [f64; 3])> + '_ {
        self.t.iter().map(|t| {
            let [a, b, c] = t.map(|k| self.p[k]);
            let (u, v) = ([0, 1, 2].map(|k| b[k] - a[k]), [0, 1, 2].map(|k| c[k] - a[k]));
            ([a, b, c], [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]].map(|x| 0.5 * x))
        })
    }
    fn area(&self) -> f64 {
        self.each().map(|(_, n)| n.iter().map(|x| x * x).sum::<f64>().sqrt()).sum()
    }
    /// 発散定理の、この面の分の ∬ (x, y, z)·n dS / 3
    fn flux(&self) -> f64 {
        self.each().map(|(p, n)| (0..3).map(|k| (p[0][k] + p[1][k] + p[2][k]) / 3.0 * n[k]).sum::<f64>() / 3.0).sum()
    }
    /// 全部の頂点で、条件（負が内側）が誤差 `e` の中で成り立つ
    fn all(&self, e: f64, f: impl Fn([f64; 3]) -> f64) {
        let worst = self.p.iter().map(|p| f(*p)).fold(f64::NEG_INFINITY, f64::max);
        assert!(worst <= e, "{worst}");
    }
    fn edge_length(&self) -> f64 {
        let p: Vec<_> = self.edges.chunks_exact(3).collect();
        p.windows(2).filter(|w| w.iter().all(|p| !p[0].is_nan())).map(|w| (0..3).map(|k| (w[0][k] as f64 - w[1][k] as f64).powi(2)).sum::<f64>().sqrt()).sum()
    }
}
#[track_caller]
fn near(a: f64, b: f64, rel: f64) {
    assert!((a - b).abs() <= rel * b.abs().max(1e-9), "{a} ではなく {b} のはず");
}

const BALL: &str = "x^2+y^2+z^2-4";

#[test]
fn a_ball_and_a_half_space() {
    // 半径 2 の球を z ≤ 1 で切る: 半径 √3 の円
    let s = shape(cap(&[BALL], "z<=1", None));
    near(s.area(), 3.0 * PI, 1e-3);
    near(s.edge_length(), 2.0 * PI * 3f64.sqrt(), 1e-3);
    s.all(1e-6, |p| (p[2] - 1.0).abs());
    s.all(1e-6, |p| p[0] * p[0] + p[1] * p[1] - 3.0);
    // 向きは、切り落とした側（+z）
    assert!(s.n.iter().all(|n| n[2] > 0.999));
    assert!(s.each().all(|(_, n)| n[2] > -1e-12));
    // 逆の側
    let s = shape(cap(&[BALL], "z>=1", None));
    near(s.area(), 3.0 * PI, 1e-3);
    assert!(s.n.iter().all(|n| n[2] < -0.999));
    // 当たらない平面（z ≤ 3）・外（z ≤ −3）には、ふたが無い
    assert_eq!(shape(cap(&[BALL], "z<=3", None)).t.len(), 0);
    assert_eq!(shape(cap(&[BALL], "z<=-3", None)).t.len(), 0);
}

#[test]
fn slanted_planes_and_corners() {
    // x + y + z ≤ 0 は中心を通る: 半径 2 の円
    near(shape(cap(&[BALL], "x+y+z<=0", None)).area(), 4.0 * PI, 1e-3);
    // 1/8 の角 x ≤ 0, y ≤ 0, z ≤ 0: 半径 2 の 1/4 の円が 3 枚
    let s = shape(cap(&[BALL], "x<=0 ∧ y<=0 ∧ z<=0", None));
    near(s.area(), 3.0 * PI, 1e-3);
    s.all(1e-6, |p| p[0].max(p[1]).max(p[2]));
}

#[test]
fn a_union_has_no_inner_walls() {
    // x ≤ 0 または y ≤ 0: 1/4 をくり抜いた球。切り口は、半径 2 の半円（面積 2π）が 2 枚
    let s = shape(cap(&[BALL], "x<=0 ∨ y<=0", None));
    near(s.area(), 4.0 * PI, 1e-3);
    s.all(1e-6, |p| -p[0].min(p[1]));
    // x ≤ 0 または x ≥ 0 は全部: 間の x = 0 に壁を作らない
    assert_eq!(shape(cap(&[BALL], "x<=0 ∨ x>=0", None)).t.len(), 0);
    // 同じ面 z = 1 が 2 つのかたまりにある: 1 枚だけ
    near(shape(cap(&[BALL], "(x<=0 ∨ y<=0) ∧ z<=1", None)).each().filter(|(p, n)| p.iter().all(|q| (q[2] - 1.0).abs() < 1e-6) && n[2] > 0.0).map(|(_, n)| n[2]).sum::<f64>(), 0.75 * 3.0 * PI, 1e-3);
    // 同じ条件を 2 回書いても、面は 1 枚
    near(shape(cap(&[BALL], "z<=1 ∧ z<=1", None)).area(), 3.0 * PI, 1e-3);
    near(shape(cap(&[BALL], "z<=1 ∧ 2z<=2", None)).area(), 3.0 * PI, 1e-3);
}

#[test]
fn a_cylinder_cut_by_a_cylinder() {
    // x² + y² ≤ 1 と x² + z² ≤ 1 の共通部分（体積 16/3・表面積 16）。ふたは範囲の円柱の側の面で、面積 8
    let s = shape(cap(&["x^2+y^2-1"], "x^2+z^2<=1", None));
    near(s.area(), 8.0, 2e-3);
    s.all(1e-6, |p| (p[0] * p[0] + p[2] * p[2] - 1.0).abs());
    s.all(1e-6, |p| p[0] * p[0] + p[1] * p[1] - 1.0);
    // 発散定理: 立体の側の面と役目を入れ替えたもの（合同）の分も、同じ 1/2
    near(s.flux(), 8.0 / 3.0, 2e-3);
}

#[test]
fn half_a_torus() {
    // 芯の円の半径 3・管の半径 1 のトーラスを y ≤ 0 で切る: 半径 1 の円が 2 枚
    let s = shape(cap(&["(sqrt(x^2+y^2)-3)^2+z^2-1"], "y<=0", None));
    near(s.area(), 2.0 * PI, 1e-3);
    s.all(1e-6, |p| (p[0].abs() - 3.0).powi(2) + p[2] * p[2] - 1.0);
    // z ≤ 0: 輪の形 π(4² − 2²)
    near(shape(cap(&["(sqrt(x^2+y^2)-3)^2+z^2-1"], "z<=0", None)).area(), 12.0 * PI, 1e-3);
    // 範囲がトーラス: 平たい板 |z| ≤ 1/2 のふたは、トーラスの面の |z| ≤ 1/2 の所。4π·3·2·asin(1/2) = 4π²
    let s = shape(cap(&["z-1/2", "-z-1/2"], "(sqrt(x^2+y^2)-3)^2+z^2<=1", None));
    near(s.area(), 4.0 * PI * PI, 2e-3);
}

#[test]
fn volumes_by_the_divergence_theorem() {
    // 半空間 x + z ≤ 1/2 を球で切ったもの: 球の側のふたの flux + 平面の分 = 球冠を除いた体積
    let r = 2.0;
    let d = 0.5 / 2f64.sqrt(); // 中心から平面まで
    let s = shape(cap(&["x+z-1/2"], "x^2+y^2+z^2<=4", None));
    let plane = d * PI * (r * r - d * d) / 3.0;
    let h: f64 = r - d;
    let volume = 4.0 / 3.0 * PI * r * r * r - PI * h * h * (3.0 * r - h) / 3.0;
    near(s.flux() + plane, volume, 1e-3);
    // 球面の面積 2πr(r + d)
    near(s.area(), 2.0 * PI * r * (r + d), 1e-3);
}

#[test]
fn the_box_and_the_cut() {
    // 円柱 x² + y² ≤ 1 は箱の上下に届く: 円が 2 枚。範囲 x ≥ 0 でどちらも半円になり、範囲の面は 2 × 10 の長方形
    let s = shape(cap(&["x^2+y^2-1"], "x>=0", None));
    near(s.area(), PI + 20.0, 1e-3);
    // 切り口 z = 1 で下を残す: 長方形は 2 × 6
    let s = shape(cap(&["x^2+y^2-1"], "x>=0", Some((2, 1.0, true))));
    near(s.area(), PI + 12.0, 1e-3);
    s.all(1e-6, |p| p[2] - 1.0);
    // 切り口と同じ平面の範囲: 1 枚だけ
    let s = shape(cap(&["x^2+y^2-1"], "z<=1", Some((2, 1.0, true))));
    near(s.area(), 2.0 * PI, 1e-3);
}

#[test]
fn the_same_surface_twice() {
    // 立体の面と範囲の面が重なる所には、ふたを作らない（立体の面がもうある）
    assert_eq!(shape(cap(&[BALL], "x^2+y^2+z^2<=4", None)).t.len(), 0);
    assert_eq!(shape(cap(&["x^2+y^2-1"], "x^2+y^2<=1 ∧ abs(z)<=5", None)).t.len() > 0, true); // 上下の円だけ
    near(shape(cap(&["x^2+y^2-1"], "x^2+y^2<=1", None)).area(), 2.0 * PI, 1e-3);
    // 内側で接する球は、接点だけ
    assert!(shape(cap(&["(x-1)^2+y^2+z^2-1"], "x^2+y^2+z^2<=4", None)).area() < 1e-2);
}

#[test]
fn creases_in_one_inequality() {
    // |x| + |y| ≤ 1 の柱で、板 0 ≤ z ≤ 1 を切る: 側面 4 枚で 4√2
    let s = shape(cap(&["-z", "z-1"], "abs(x)+abs(y)<=1", None));
    near(s.area(), 4.0 * 2f64.sqrt(), 2e-3);
    s.all(1e-5, |p| (p[0].abs() + p[1].abs() - 1.0).abs());
}

#[test]
fn a_moved_and_scaled_copy_is_the_same() {
    for (k, c) in [(0.01, 0.0), (100.0, 0.0), (1.0, 2.5)] {
        let dom = Domain { lo: [-5.0 * k + c; 3], hi: [5.0 * k + c; 3] };
        let solid = format!("((x-{c})^2+(y-{c})^2+(z-{c})^2)-{}", 4.0 * k * k);
        let s = shape(cap_at(&[&solid], &format!("z<={}", k + c), None, dom));
        near(s.area(), 3.0 * PI * k * k, 1e-3);
    }
}

/// 媒介変数の立体 (x, y, z)(r, s, t) を、範囲で切ったふた
fn solid_cap(f: [&str; 3], ranges: [(f64, f64); 3], region: &str, cut: Option<(i32, f64, bool)>) -> Shape {
    let progs: Vec<Program> = f.iter().map(|s| Program::compile(&parse(s).unwrap(), &["r", "s", "t"]).unwrap()).collect();
    let made = graph_core::mesh::parametric_solid_nd(&[progs], ranges, 97);
    read_region(region, "", "", &[]).unwrap_or_else(|e| panic!("{region}: {e}"));
    let space = graph_core::equation::Space::basic(3, [0, 1, 2], vec![0.0; 3]);
    graph_core::mesh::project(&made, &space.view(0.0), BOX);
    let source = graph_core::take_region_solids(&[-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], &[0.0; 3]);
    let (axis, pos, below) = cut.unwrap_or((-1, 0.0, false));
    let out = source.map(|s| s.region_caps(axis, pos, below, &[0, 1, 2], &[0.0; 3], true));
    set_region(None);
    shape(out.unwrap_or_default())
}

#[test]
fn a_parametric_solid() {
    // 球 r ≤ 2 を z ≤ 1 で切った円 3π（不等式の球と同じ）。面は多角形なので 1 % まで
    let ball = ["r*sin(s)*cos(t)", "r*sin(s)*sin(t)", "r*cos(s)"];
    let whole = [(0.0, 2.0), (0.0, PI), (0.0, 2.0 * PI)];
    near(solid_cap(ball, whole, "z<=1", None).area(), 3.0 * PI, 1e-2);
    // 切り口 x = 0 で x ≤ 0 を残す: 円の半分と、範囲の面の上の弓形を除いた切り口（半径 2 の円の y² + z² ≤ 4, z ≤ 1）
    let segment = 4.0 * (0.5f64).acos() - 1.0 * 3f64.sqrt(); // 弦 z = 1 の上の弓形
    near(solid_cap(ball, whole, "z<=1", Some((0, 0.0, true))).area(), 1.5 * PI + 4.0 * PI - segment, 1e-2);
    // 球の殻 1 ≤ r ≤ 2: 輪 π(4 − 1)
    near(solid_cap(ball, [(1.0, 2.0), (0.0, PI), (0.0, 2.0 * PI)], "z<=0", None).area(), 3.0 * PI, 1e-2);
    // 箱 [−1, 1]³ を円柱 x² + y² ≤ 1 で切る: 側面 4π（箱の面に触れる線は 0）
    near(solid_cap(["r", "s", "t"], [(-1.0, 1.0); 3], "x^2+y^2<=1", None).area(), 4.0 * PI, 1.5e-2);
    // 面が範囲の面と重なる立体・全部が内側の立体には、ふたが無い
    assert!(solid_cap(["r", "s", "t"], [(-1.0, 1.0); 3], "z<=1", None).area() < 1e-9);
    assert_eq!(solid_cap(ball, whole, "z<=3", None).t.len(), 0);
}

#[test]
fn a_surface_has_no_cap() {
    // 面だけの図形（どちらが中身か決まっていない陰関数）は、切り口の平面のふただけ（今までどおり）
    let p = Program::compile(&parse("x^2+y^2+z^2-4").unwrap(), &["x", "y", "z"]).unwrap();
    let field = [Field::new(&p, &[], 0, BOX)];
    read_region("z<=1", "", "", &[]).unwrap();
    let none = shape(region_cap_of(&field, [0, 1, 2], &[0.0; 3], BOX, None));
    let cut = shape(region_cap_of(&field, [0, 1, 2], &[0.0; 3], BOX, Some((0, 0.0, true))));
    set_region(None);
    assert_eq!(none.t.len(), 0);
    let segment = 4.0 * (0.5f64).acos() - 3f64.sqrt();
    near(cut.area(), 4.0 * PI - segment, 1e-3);
}

#[test]
fn a_hidden_coordinate_takes_the_slice_value() {
    // 4 次元の範囲 x² + y² + z² + w² ≤ 4 の、断面 w = 1: 半径 √3 の球。半空間 z ≤ 0 の側のふたは半球面 2π·3
    let solid = [Program::compile(&parse("z").unwrap(), &["x", "y", "z"]).unwrap()];
    read_region("x^2+y^2+z^2+w^2<=4", "", "", &[]).unwrap();
    let s = shape(region_cap_of(&[Field::region(&solid)], [0, 1, 2], &[0.0, 0.0, 0.0, 1.0], BOX, None));
    // 軸を入れ替えた見方（画面の横・奥・縦が w, x, y。断面 z = 0.5）では、立体の条件は画面の縦の座標
    let t = shape(region_cap_of(&[Field::region(&solid)], [3, 0, 1], &[0.0, 0.0, 0.5, 0.0], BOX, None));
    set_region(None);
    near(s.area(), 6.0 * PI, 1e-3);
    near(t.area(), 2.0 * PI * 3.75, 1e-3);
}

/// 同じ範囲の書き方いくつか（短い式・定義のまま・ほかの行の名前）と、数を変えた違う範囲。
/// 欄: 立体・範囲（同じ答えになるもの全部。@ の後ろは定義の行）・ふたの面積・違う範囲
#[test]
fn three_ways_to_write_a_region() {
    let q = |r: f64, d: f64| PI * (r * r - d * d);
    #[allow(clippy::type_complexity)]
    let rows: &[(&str, &[&str], f64, &str)] = &[
        (BALL, &["z<=1", "z-1<=0", "1>=z", "¬(z>1)", "f(z)<=2@f(u)=2*u", "(x,y,z) ∈ H@H=⦃(x,y,z)∣z<=1⦄"], q(2.0, 1.0), "z<=1.1"),
        (BALL, &["x+y<=1", "y<=1-x", "(x,y) ∈ H@H=⦃(x,y)∣x+y<=1⦄"], q(2.0, 0.5f64.sqrt()), "x+y<=1.5"),
        ("x^2+y^2+(z-1)^2-1", &["z<=1", "z<1", "g(z)<=0@g(s)=s-1"], PI, "z<=1.5"),
        ("x^2/4+y^2+z^2-1", &["x<=0", "2*x<=0", "x<=0 ∧ x<=3"], PI, "x<=1"),
        ("x^2/4+y^2+z^2-1", &["z<=0", "-z>=0"], 2.0 * PI, "z<=0.5"),
        ("(sqrt(y^2+z^2)-2)^2+x^2-1/4", &["z<=0", "(x,y,z) ∈ H@H=⦃(x,y,z)∣z<=0⦄"], 0.5 * PI, "z<=1"),
        ("z", &["x^2+y^2+z^2<=4", "sqrt(x^2+y^2+z^2)<=2", "x^2+y^2<=4-z^2", "(x,y,z) ∈ B@B=⦃(x,y,z)∣x^2+y^2+z^2<=4⦄"], 8.0 * PI, "x^2+y^2+z^2<=5"),
        ("z-2", &["x^2+y^2<=1 ∧ z>=0", "0<=z ∧ sqrt(x^2+y^2)<=1", "(x,y) ∈ D ∧ z>=0@D=⦃(x,y)∣x^2+y^2<=1⦄"], 5.0 * PI, "x^2+y^2<=1 ∧ z>=1"),
        ("x^2+y^2-1", &["abs(z)<=1", "-1<=z<=1", "-1<=z ∧ z<=1", "z^2<=1", "max(z,-z)<=1"], 2.0 * PI, "abs(z)<=1 ∧ x<=0"),
        ("x^2+y^2-1", &["z<=x+1", "z-x<=1"], PI * (1.0 + 2f64.sqrt()), "z<=2*x+1"),
        ("x-10", &["max(abs(x),abs(y),abs(z))<=1", "abs(x)<=1 ∧ abs(y)<=1 ∧ abs(z)<=1", "(x,y,z) ∈ C@C=⦃(x,y,z)∣-1<=x<=1,-1<=y<=1,-1<=z<=1⦄"], 24.0, "max(abs(x),abs(y),abs(z))<=1.2"),
    ];
    let measure = |solid: &str, text: &str| -> f64 {
        let (text, defs) = text.split_once('@').unwrap_or((text, ""));
        let g = Program::compile(&parse(solid).unwrap(), &["x", "y", "z"]).unwrap();
        read_region(text, defs, "", &[]).unwrap_or_else(|e| panic!("{text}: {e}"));
        let out = region_cap_of(&[Field::region(&[g])], [0, 1, 2], &[0.0; 3], BOX, None);
        set_region(None);
        shape(out).area()
    };
    let mut bad = Vec::new();
    for &(solid, ways, want, other) in rows {
        for text in ways {
            let got = measure(solid, text);
            if (got - want).abs() > 4e-3 * want {
                bad.push(format!("{solid} | {text}: {got} ≠ {want}"));
            }
        }
        let got = measure(solid, other);
        if (got - want).abs() < 2e-2 * want {
            bad.push(format!("{solid} | {other}: {got} は {want} と違うはず"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// 霧と体積の図・2D・像集合を、画面と同じ入口で切る
fn drawn(src: &str, region: &str, dims: u32, slice: &[f64], flags: u32) -> graph_core::MeshResult {
    read_region(region, "", "", &[]).unwrap_or_else(|e| panic!("{region}: {e}"));
    let n = dims as usize;
    let tau = 2.0 * PI;
    let r = graph_core::plot(
        src, &[-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], 60, 48, "t,u,v", &[0.0, tau, 0.0, tau, 0.0, tau], "", &[], "", dims, &[0, 1, 2], slice, &vec![f64::NAN; 2 * n], "", &[], 16,
        &[0.0; 10], &[0.0; 5], 0.0, 0, false, false, 1, false, flags,
    );
    set_region(None);
    r.unwrap_or_else(|_| panic!("{src}"))
}

#[test]
fn a_volume_is_cut_by_the_region() {
    // w = x + 2y の値の格子: 値のある点の数 × マスの体積 = 半径 2 の球の体積。範囲が無ければすべての点
    let share = |region: &str| {
        let mut r = drawn("x+2y+0z", region, 3, &[0.0; 3], 0);
        let n = r.volume_n() as usize;
        assert!(n > 0, "{}", r.kind());
        let v = r.take_volume();
        let b = r.volume_box();
        let size: f64 = if b.len() == 6 { (0..3).map(|a| b[2 * a + 1] - b[2 * a]).product() } else { 1000.0 };
        (v.iter().filter(|x| x.is_finite()).count() as f64 * size / ((n - 1) as f64).powi(3), r.take_volume_edge().len())
    };
    let (all, edge) = share("");
    assert!((all - 1000.0).abs() < 70.0 && edge == 0);
    let (ball, edge) = share("x^2+y^2+z^2<=9");
    near(ball, 36.0 * PI, 1e-2);
    assert!(edge > 0);
    let (half, _) = share("z<=0 ∧ x<=0");
    near(half, 250.0, 8e-2);
}

#[test]
fn an_image_set_in_four_dimensions() {
    // {(s, p, sp, s + p)} を 4 次元の球で切る: 画面（x, y, z）の点の w は x + y
    let src = "⦃(s,p,s*p,s+p)∣s∈[-2,2],p∈[-2,2]⦄";
    let h = |p: &[f32]| (0..3).map(|k| (p[k] as f64).powi(2)).sum::<f64>() + (p[0] as f64 + p[1] as f64).powi(2);
    let worst = |region: &str| {
        let mut r = drawn(src, region, 4, &[0.0; 4], 0);
        let p = r.take_positions();
        r.take_indices().iter().map(|&k| h(&p[3 * k as usize..][..3])).fold(0.0, f64::max)
    };
    // 範囲が無ければ、角 (2, 2, 4, 4) まで
    near(worst(""), 40.0, 1e-6);
    // 縁の点は、ちょうど球の上（条件の外の点は 1 つも無い）
    near(worst("x^2+y^2+z^2+w^2<=6"), 6.0, 2e-3);
    assert!(worst("x^2+y^2+z^2+w^2<=6") <= 6.0 + 1e-4);
    // 隠れた座標だけの条件 w ≤ 1: x + y ≤ 1
    let mut r = drawn(src, "w<=1", 4, &[0.0; 4], 0);
    let p = r.take_positions();
    let most = r.take_indices().iter().map(|&k| p[3 * k as usize] as f64 + p[3 * k as usize + 1] as f64).fold(f64::NEG_INFINITY, f64::max);
    near(most, 1.0, 1e-4);
    // 範囲の外にある像は空
    assert_eq!(drawn(src, "w>=5", 4, &[0.0; 4], 0).take_indices().len(), 0);
}
