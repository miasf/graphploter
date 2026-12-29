//! 11 本から 100 本の軸を持つ空間（`core/src/many_axes.rs`）。期待値は手計算。
//! 図は画面と同じ入口（`plot`）で作り、10 次元までの道と同じ答えになることも見る

use graph_core::equation::{set_world, Space, World};
use graph_core::many_axes::{quadratic, rotation_fits, shadow, turns, Quadratic, Shadow};
use graph_core::mesh::{self, project, Domain, NdShape};
use graph_core::parser::Rel;
use graph_core::{definitions, nd_placed, nd_world_rows, plot, view_settings};

const FAR: Domain = Domain { lo: [-1e6; 3], hi: [1e6; 3] };

fn space(dims: usize, axes: [usize; 3], rotation: &[(usize, usize, f64)]) -> Space {
    let flat = rotation.iter().flat_map(|&(i, j, a)| [i as f64, j as f64, a.to_radians()]).collect();
    Space { rotation: flat, ..Space::basic(dims, axes, vec![0.0; dims]) }
}
fn point(n: usize, at: &[(usize, f64)]) -> Vec<f64> {
    let mut p = vec![0.0; n];
    at.iter().for_each(|&(k, v)| p[k] = v);
    p
}
fn unit(n: usize, k: usize) -> Vec<f64> {
    point(n, &[(k, 1.0)])
}
/// 世界の見方（回す行だけを書く）で写した点
fn image(s: &Space, rows: &[(usize, Vec<f64>)], depth: usize, dist: f64, p: &[f64]) -> [f64; 3] {
    let mut turn = vec![Vec::new(); s.dims];
    rows.iter().for_each(|(k, r)| turn[*k] = r.clone());
    set_world(Some(World { turn, depth, dist, ..Default::default() }));
    let m = project(&NdShape { dims: s.dims, points: p.to_vec(), ..Default::default() }, &s.view(0.0), FAR);
    set_world(None);
    // 視点の手前の点は切り落とす（点が無い）
    [0, 1, 2].map(|k| m.positions.get(k).map_or(f64::NAN, |v| f64::from(*v)))
}
fn near(what: &str, got: &[f64], want: &[f64], tol: f64) {
    assert!(got.len() == want.len() && got.iter().zip(want).all(|(a, b)| (a - b).abs() <= tol * (1.0 + b.abs())), "{what}: {got:?} ≠ {want:?}");
}

/// 100 番目の座標だけを奥行きにした倍率 1 / (1 − x₁₀₀ / D)。強さ 40%・半幅 3 の D = 9.375 で、x₁₀₀ = ±3 は 25/17 と 25/33
#[test]
fn only_the_hundredth_coordinate_scales() {
    let s = space(100, [0, 1, 2], &[]);
    let at = |h: f64, other: f64| image(&s, &[], 99, 9.375, &point(100, &[(0, 1.0), (1, 2.0), (2, -1.0), (57, other), (99, h)]));
    near("手前", &at(3.0, 0.0), &[25.0 / 17.0, 50.0 / 17.0, -25.0 / 17.0], 1e-6);
    near("奥", &at(-3.0, 0.0), &[25.0 / 33.0, 50.0 / 33.0, -25.0 / 33.0], 1e-6);
    near("ほかの座標は変えない", &at(3.0, 1e3), &at(3.0, 0.0), 0.0);
    assert!(at(9.375, 0.0)[0].is_nan(), "視点の所の点は描かない");
}

/// 行の回転の中心がずれていて、画面の 3 本が x, y, z でないとき: y = W(c + R(p − c))
#[test]
fn rows_turn_about_their_own_centre() {
    // 画面は x₁₀₀・x₅・x₁₂。行の回転は x₁₂x₁₀₀ を 90°（中心は x₁₂ = 1）
    let mut s = space(100, [99, 4, 11], &[(11, 99, 90.0)]);
    s.center[11] = 1.0;
    // p の x₁₂ = 3, x₅ = 2: (x₁₂, x₁₀₀) は中心から (2, 0) → (0, 2) で (1, 2)
    let p = point(100, &[(11, 3.0), (4, 2.0)]);
    near("行の回転", &image(&s, &[], 0, 0.0, &p), &[2.0, 2.0, 1.0], 1e-6);
    // 世界の x₅x₁₀₀ を 90°（x₅ ← −x₁₀₀、x₁₀₀ ← x₅）
    let rows = [(99, unit(100, 4)), (4, point(100, &[(99, -1.0)]))];
    near("その後に世界の回転", &image(&s, &rows, 0, 0.0, &p), &[2.0, -2.0, 1.0], 1e-6);
}

/// 使う角だけの回転は、10 次元までの全部の角の回転と同じ
#[test]
fn sparse_turns_equal_the_dense_ones() {
    let list = [(0, 3, 40.0), (1, 7, -25.0), (3, 7, 70.0), (4, 5, 12.0)];
    let wide = space(12, [3, 0, 7], &list);
    let mut dense = Space::basic(10, [3, 0, 7], vec![0.0; 10]);
    let pairs: Vec<_> = (0..10).flat_map(|i| (i + 1..10).map(move |j| (i, j))).collect();
    list.iter().for_each(|&(i, j, a): &(usize, usize, f64)| dense.rotation[pairs.iter().position(|p| *p == (i, j)).unwrap()] = a.to_radians());
    for s in [&wide, &dense] {
        assert_eq!(turns(s).iter().map(|t| (t.0, t.1)).collect::<Vec<_>>(), list.iter().map(|t| (t.0, t.1)).collect::<Vec<_>>());
    }
    let (a, b) = (wide.rotation_matrix().unwrap(), dense.rotation_matrix().unwrap());
    (0..10).for_each(|k| near("行列の行", &a[k][..10], &b[k], 1e-14));
    let p: Vec<f64> = (0..10).map(|k| 0.3 * k as f64 - 1.0).collect();
    let long: Vec<f64> = p.iter().copied().chain([5.0, -4.0]).collect();
    near("像", &image(&wide, &[], 1, 8.0, &long), &image(&dense, &[], 1, 8.0, &p), 1e-6);
}

#[test]
fn rotation_lists_are_checked() {
    assert!(rotation_fits(3, &[0.0; 10]) && rotation_fits(10, &[0.0; 45]) && !rotation_fits(10, &[0.0; 3]));
    assert!(rotation_fits(100, &[]) && rotation_fits(100, &[0.0, 99.0, 1.0]) && Space::basic(100, [0, 1, 2], vec![0.0; 100]).rotation.is_empty());
    for bad in [&[0.0, 1.0][..], &[0.0, 100.0, 1.0], &[3.0, 1.0, 1.0], &[0.5, 1.0, 1.0], &[0.0, 1.0, f64::NAN], &[-1.0, 1.0, 1.0]] {
        assert!(!rotation_fits(100, bad), "{bad:?}");
    }
}

// ---- 2 次式の図形の射影 ----

fn sum_of_squares(n: usize, a: impl Fn(usize) -> f64) -> Quadratic {
    Quadratic { square: (0..n).map(|k| ((k, k), a(k))).collect(), constant: -1.0, ..Default::default() }
}
fn world(s: &Space, rows: &[(usize, Vec<f64>)], depth: usize, dist: f64) -> mesh::View {
    let mut turn = vec![Vec::new(); s.dims];
    rows.iter().for_each(|(k, r)| turn[*k] = r.clone());
    set_world(Some(World { turn, depth, dist, ..Default::default() }));
    let v = s.view(0.0);
    set_world(None);
    v
}
/// 影の境目の、原点から向き d への距離
fn reach(s: &Shadow, d: [f64; 3]) -> f64 {
    let (Shadow::Region(c) | Shadow::Ellipsoid(c)) = s else { panic!("{s:?}") };
    let q = |t: f64| {
        let y = [d[0] * t, d[1] * t, d[2] * t, 1.0];
        (0..4).flat_map(|i| (0..4).map(move |j| (i, j))).map(|(i, j)| c[i][j] * y[i] * y[j]).sum::<f64>()
    };
    assert!(q(0.0) < 0.0, "原点が影の外: {c:?}");
    let (mut lo, mut hi) = (0.0, 100.0);
    for _ in 0..80 {
        let m = (lo + hi) / 2.0;
        if q(m) <= 0.0 { lo = m } else { hi = m }
    }
    lo
}
const X: [f64; 3] = [1.0, 0.0, 0.0];
const Z: [f64; 3] = [0.0, 0.0, 1.0];

#[test]
fn shadows_of_quadrics() {
    let s = space(100, [0, 1, 2], &[]);
    let still = world(&s, &[], 99, 0.0);
    let ball = shadow(&sum_of_squares(100, |_| 1.0), Rel::Eq, &still, 100).unwrap();
    near("単位球", &[reach(&ball, X), reach(&ball, Z)], &[1.0, 1.0], 1e-9);
    // Σ i xᵢ² = 1 の半軸は 1/√i
    let long = sum_of_squares(100, |k| (k + 1) as f64);
    let e = shadow(&long, Rel::Eq, &still, 100).unwrap();
    near("半軸", &[reach(&e, X), reach(&e, [0.0, 1.0, 0.0]), reach(&e, Z)], &[1.0, 0.5f64.sqrt(), (1.0 / 3.0f64).sqrt()], 1e-9);
    // 画面が x₁₀₀・x₂₅・x₄
    let other = world(&space(100, [99, 24, 3], &[]), &[], 0, 0.0);
    let e = shadow(&long, Rel::Eq, &other, 100).unwrap();
    near("別の軸", &[reach(&e, X), reach(&e, [0.0, 1.0, 0.0]), reach(&e, Z)], &[0.1, 0.2, 0.5], 1e-9);
    // 世界の x₁x₁₀₀ を θ 回すと、横の半幅は √(cos²θ + sin²θ/100)
    let t = 60f64.to_radians();
    let turned = world(&s, &[(0, point(100, &[(0, t.cos()), (99, -t.sin())]))], 99, 0.0);
    let e = shadow(&long, Rel::Eq, &turned, 100).unwrap();
    near("回した影", &[reach(&e, X)], &[(0.25f64 + 0.75 / 100.0).sqrt()], 1e-9);
    // 奥行き x₁₀₀ の透視（距離 D）: 単位球の見える半径は D/√(D² − 1)
    let e = shadow(&sum_of_squares(100, |_| 1.0), Rel::Eq, &world(&s, &[], 99, 2.0), 100).unwrap();
    near("透視", &[reach(&e, X)], &[2.0 / 3f64.sqrt()], 1e-9);
    assert!(shadow(&sum_of_squares(100, |_| 1.0), Rel::Eq, &world(&s, &[], 99, 1.0), 100).is_err(), "視点にかかる");
}

#[test]
fn shadows_that_are_not_ellipsoids() {
    let s = space(12, [0, 1, 2], &[]);
    let v = world(&s, &[], 3, 0.0);
    // x₁² + x₁₂² = 1 の影は、筒でなく板 |x₁| ≤ 1
    let slab = Quadratic { square: [((0, 0), 1.0), ((11, 11), 1.0)].into(), constant: -1.0, ..Default::default() };
    let e = shadow(&slab, Rel::Eq, &v, 12).unwrap();
    near("板", &[reach(&e, X), reach(&e, Z)], &[1.0, 100.0], 1e-9);
    // x₁² + x₂² − x₁₂² = 1（一葉）: 影は x₁² + x₂² ≥ 1（原点は外）
    let one = Quadratic { square: [((0, 0), 1.0), ((1, 1), 1.0), ((11, 11), -1.0)].into(), constant: -1.0, ..Default::default() };
    let Shadow::Region(c) = shadow(&one, Rel::Eq, &v, 12).unwrap() else { panic!() };
    assert!(c[3][3] > 0.0 && c[0][0] + c[3][3] <= 1e-12 && c[0][0] < 0.0, "{c:?}");
    // 隠れた座標だけで符号が両方ある: どの点も入る
    let both = Quadratic { square: [((0, 0), 1.0), ((10, 10), 1.0), ((11, 11), -1.0)].into(), constant: -1.0, ..Default::default() };
    assert_eq!(shadow(&both, Rel::Eq, &v, 12), Ok(Shadow::Whole));
    // Σ xᵢ² = −1 は空
    let none = Quadratic { constant: 1.0, ..sum_of_squares(12, |_| 1.0) };
    assert_eq!(shadow(&none, Rel::Eq, &v, 12), Ok(Shadow::Empty));
    // −1 倍しても同じ影
    let minus = Quadratic { constant: 1.0, ..sum_of_squares(12, |_| -1.0) };
    near("符号", &[reach(&shadow(&minus, Rel::Eq, &v, 12).unwrap(), X)], &[1.0], 1e-9);
    // 放物面 x₁₂ = x₁² の影は決めない（断面を描くと言う）
    let bowl = Quadratic { square: [((0, 0), 1.0)].into(), linear: [(11, -1.0)].into(), constant: 0.0 };
    assert!(shadow(&bowl, Rel::Eq, &v, 12).is_err());
    // 1 次の項: (x₁ − 2)² + x₁₂² = 1 の影は 1 ≤ x₁ ≤ 3
    let moved = Quadratic { square: [((0, 0), 1.0), ((11, 11), 1.0)].into(), linear: [(0, -4.0)].into(), constant: 3.0 };
    let Shadow::Region(c) = shadow(&moved, Rel::Eq, &v, 12).unwrap() else { panic!() };
    let q = |x: f64| c[0][0] * x * x + 2.0 * c[0][3] * x + c[3][3];
    near("端", &[q(1.0), q(3.0)], &[0.0, 0.0], 1e-12);
    assert!(q(2.0) < 0.0 && q(0.0) > 0.0);
}

#[test]
fn reads_quadratics_only() {
    let read = |t: &str| quadratic(&graph_core::parser::parse_with(t, &[]).unwrap(), &|v| (v == "a").then_some(3.0));
    let q = read("(x+2*w_97)^2/2-a*y+1").unwrap();
    assert_eq!(q.square, [((0, 0), 0.5), ((0, 99), 2.0), ((99, 99), 2.0)].into());
    assert_eq!((q.linear, q.constant), ([(1, -3.0)].into(), 1.0));
    assert_eq!(read("(x+1)*(x-1)-x^2").unwrap(), Quadratic { constant: -1.0, ..Default::default() });
    for t in ["x^3", "x*y*z", "sin(x)", "1/x", "x^y", "b*x^2"] {
        assert!(read(t).is_none(), "{t}");
    }
}

// ---- 画面と同じ入口 ----

struct Page<'a> {
    rows: &'a [&'a str],
    dims: usize,
    axes: [u32; 3],
    slice: Vec<(usize, f64)>,
    turn: Vec<f64>,
    settings: &'a str,
    /// 奥行きの座標と距離
    world: Option<(usize, f64)>,
}
struct Seen {
    kind: String,
    points: Vec<[f64; 3]>,
    colors: Vec<f64>,
    range: Vec<f64>,
    placed: bool,
}
impl Seen {
    fn half(&self) -> [f64; 3] {
        self.points.iter().fold([0.0; 3], |m, p| [0, 1, 2].map(|k| f64::max(m[k], p[k].abs())))
    }
}
fn page<'a>(dims: usize, rows: &'a [&'a str]) -> Page<'a> {
    Page { rows, dims, axes: [0, 1, 2], slice: vec![], turn: vec![], settings: "", world: None }
}
impl Page<'_> {
    fn draw(&self) -> Seen {
        mesh::set_fixed_timing(true);
        let n = self.dims;
        definitions(&self.rows.join("\n"));
        view_settings(self.settings);
        match self.world {
            Some((d, dist)) => {
                let rows = [self.axes[0], self.axes[1], self.axes[2], d as u32];
                let turn: Vec<f64> = rows.iter().flat_map(|&k| unit(n, k as usize)).collect();
                nd_world_rows(n as u32, &rows, &turn, d as u32, dist, &[], &[]);
            }
            None => set_world(None),
        }
        let ranges: Vec<f64> = (0..9).flat_map(|_| [0.0, std::f64::consts::TAU]).collect();
        let mut m = plot(
            self.rows[self.rows.len() - 1], &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 60, 60, "t,u,v,t1,t2,t3,t4,t5,t6", &ranges, "", &[], "", n as u32, &self.axes,
            &point(n, &self.slice), &vec![f64::NAN; 2 * n], "", &[], 16, &if n > 10 { self.turn.clone() } else { vec![0.0; n * (n - 1) / 2] }, &vec![0.0; n], 0.0, 0, false, false, 1, false, 0,
        )
        .unwrap_or_else(|_| panic!("描けない: {:?}", self.rows));
        let all = m.positions();
        let points = all.chunks_exact(3).filter(|p| p[0].is_finite()).map(|p| [0, 1, 2].map(|k| f64::from(p[k]))).collect();
        let range = m.value_range();
        let kind = m.kind();
        let colors = m.take_complex_values().chunks_exact(3).zip(all.chunks_exact(3)).filter(|(_, p)| p[0].is_finite()).map(|(c, _)| f64::from(c[0])).collect();
        let placed = nd_placed();
        set_world(None);
        Seen { kind, points, colors, range, placed }
    }
}
const CURVE: &str = "@tupleof(i,1,100)(((cos (i*t))/(i)))";
const FAMILY: &str = "p_(i)=((1)/(i)), 1<=i<=100";

#[test]
fn points_of_twelve_and_a_hundred() {
    let p = page(12, &["(1,2,3,4,5,6,7,8,9,10,11,12)"]).draw();
    near("12 成分の点", &p.points[0], &[1.0, 2.0, 3.0], 1e-6);
    let p = Page { axes: [11, 0, 5], ..page(12, &["(1,2,3,4,5,6,7,8,9,10,11,12)"]) }.draw();
    near("画面が x₁₂・x₁・x₆", &p.points[0], &[12.0, 1.0, 6.0], 1e-6);
    // 番号で書いた点 pᵢ = 1/i
    let p = Page { axes: [99, 0, 3], ..page(100, &[FAMILY, "@tupleof(i,1,100)(p_(i))"]) }.draw();
    near("pᵢ = 1/i", &p.points[0], &[0.01, 1.0, 0.25], 1e-6);
    let p = Page { world: Some((99, 0.02)), ..page(100, &[FAMILY, "@tupleof(i,1,100)(p_(i))"]) }.draw();
    near("奥行き 0.01・距離 0.02 → 2 倍", &p.points[0], &[2.0, 1.0, 2.0 / 3.0], 1e-6);
}

#[test]
fn the_curve_of_a_hundred_cosines() {
    let c = Page { axes: [0, 1, 99], ..page(100, &[CURVE]) }.draw();
    near("半幅 1・1/2・1/100", &c.half(), &[1.0, 0.5, 0.01], 1e-3);
    // cos 2t = 2cos²t − 1: 画面の (x₁, x₂) は放物線 x₂ = x₁² − 1/2
    assert!(c.points.len() > 500 && c.points.iter().all(|p| (p[1] - (p[0] * p[0] - 0.5)).abs() < 1e-5));
}

/// x₁₀₀ だけを動かすと、像は同じで、色だけが変わる
#[test]
fn moving_the_hundredth_coordinate_changes_the_colour() {
    let settings = "hiddenColor=true\nhiddenColorAxis=99\nhiddenColorHalf=3";
    let row = |c: &str| ["1", "2"].iter().map(|k| format!("cos({k}*t)")).chain((3..100).map(|_| "0".into())).chain([c.to_string()]).collect::<Vec<String>>().join(",");
    let at = |c: &str| {
        let text = format!("({})", row(c));
        Page { settings, ..page(100, &[&text]) }.draw()
    };
    let (a, b) = (at("0.5"), at("(-2)"));
    assert_eq!(a.points, b.points);
    assert!(!a.colors.is_empty() && a.colors.iter().all(|v| (v - 0.5).abs() < 1e-6) && b.colors.iter().all(|v| (v + 2.0).abs() < 1e-6));
    assert_eq!((a.range, b.range), (vec![-3.0, 3.0], vec![-3.0, 3.0]));
    assert!(a.kind.contains("色は x₁₀₀ の値: 紫 −3 〜 黄 3"), "{}", a.kind);
}

#[test]
fn sections_of_a_hundred_squares() {
    let ball = "@sum(i,1,100) x_(i)^(2)=1";
    near("0 での断面", &page(100, &[ball]).draw().half(), &[1.0; 3], 5e-3);
    let s = Page { slice: vec![(99, 0.6)], ..page(100, &[ball]) }.draw();
    near("x₁₀₀ = 0.6 → 半径 0.8", &s.half(), &[0.8; 3], 5e-3);
    assert!(s.kind.contains("x₁₀₀ = w₉₇") && !s.placed, "{}", s.kind);
    // Σ i xᵢ² = 1 を x₅₀ = 0.1 で切る: 1 − 50·0.01 = 1/2
    let long = Page { axes: [0, 1, 3], slice: vec![(49, 0.1)], ..page(100, &["@sum(i,1,100) i*x_(i)^(2)=1"]) }.draw();
    near("半軸 √(1/2i)", &long.half(), &[0.5f64.sqrt(), 0.5, 0.125f64.sqrt()], 5e-3);
    // 書いた番号は、その番号の座標（10 次元までは、書いた番号だけを詰めて割り当てる今までの読み）
    let two = Page { axes: [0, 1, 99], ..page(100, &["x_1^(2)+x_100^(2)=1"]) }.draw();
    assert!(two.points.iter().all(|p| (p[0].hypot(p[2]) - 1.0).abs() < 5e-3));
    assert!(page(10, &["x_1^(2)+x_100^(2)=1"]).draw().kind.contains("x₁₀₀ = y"));
    // 行の回転 x₁x₁₀₀ を 90°: 横は x₁₀₀ の半軸 1/10
    let turned = Page { turn: vec![0.0, 99.0, std::f64::consts::FRAC_PI_2], ..page(100, &["@sum(i,1,100) i*x_(i)^(2)=1"]) }.draw();
    near("回した断面", &turned.half(), &[0.1, 0.5f64.sqrt(), (1.0 / 3.0f64).sqrt()], 5e-3);
}

#[test]
fn shadows_are_drawn_as_regions() {
    let ball = "@sum(i,1,100) x_(i)^(2)=1";
    let s = Page { slice: vec![(99, 0.6)], settings: "quadricShadow=true", world: Some((99, 2.0)), ..page(100, &[ball]) }.draw();
    near("断面の値によらない・透視の影", &s.half(), &[2.0 / 3f64.sqrt(); 3], 5e-3);
    assert!(s.placed && s.kind.contains("2 次式の図形の射影"), "{}", s.kind);
    // 2 次式でなければ、断面のままで、そう言う
    let four = Page { settings: "quadricShadow=true", world: Some((99, 0.0)), ..page(100, &["@sum(i,1,100) x_(i)^(4)=1"]) }.draw();
    assert!(!four.placed && four.kind.contains("断面を描いています"), "{}", four.kind);
}

/// 宣言 x ∈ ℝ¹⁰⁰ と、範囲を書かない和
#[test]
fn a_declared_vector_of_a_hundred() {
    let d = page(100, &["x∈ℝ^(100)", "@sumset(i; ⊤) i x_(i)^(2)=1"]).draw();
    near("Σᵢ i xᵢ² = 1", &d.half(), &[1.0, 0.5f64.sqrt(), (1.0 / 3.0f64).sqrt()], 5e-3);
}

/// 座標を少ししか使わない行は、100 次元の空間でも 10 次元と同じ図・同じ文
#[test]
fn other_rows_look_the_same_in_a_hundred() {
    for row in [
        "z=x^2-y^2", "y=sin(x)", "x^2+y^2+z^2+w^2=4", "x^2+y^2<=1", "x+y+z<=1,x>=0,y>=0,z>=0", "(cos(t),sin(t),t/4)", "(u,v,u*v)", "(cos(u),sin(u),cos(v),sin(v))",
        "(1,2,3)", "[(0,0,0),(1,1,1)]", "x*y*z=1,x+y=2", "w_2=x*y+z", "abs(x)+abs(y)+abs(z)=1", "x=2",
    ] {
        let (a, b) = (page(10, &[row]).draw(), page(100, &[row]).draw());
        assert_eq!(a.kind, b.kind, "{row}");
        assert!(a.points == b.points, "{row}: 点が違う");
        assert!(!a.points.is_empty(), "{row}: 図が無い");
    }
}
