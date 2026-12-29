//! 5 次元以上の 2 段の透視（[`graph_core::equation::World::second`]）。1 段目 u・距離 D₁ で写した後の w' = w/(1 − u/D₁) を、
//! 距離 D₂ でもう一度写す。全体の倍率は 1/(1 − u/D₁ − w/D₂)。期待値は手計算か、段を 1 つずつ計算したもの

use graph_core::equation::{compile_with, rot_dims, set_second, set_world, Plot, Space, World};
use graph_core::eval::Params;
use graph_core::many_axes::{shadow, Quadratic, Shadow};
use graph_core::mesh::{project, Domain, NdShape, View, NEAR};
use graph_core::nd_fiber::{fiber, in_front, json, origins, How};
use graph_core::parser::Rel;
use graph_core::pick::Setting;

const FAR: Domain = Domain { lo: [-1e6; 3], hi: [1e6; 3] };
type Turn = ((usize, usize), f64);

fn turn(n: usize, turns: &[Turn]) -> Vec<Vec<f64>> {
    let mut m: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| (i == j) as u8 as f64).collect()).collect();
    for &((i, j), deg) in turns {
        let (s, c) = deg.to_radians().sin_cos();
        let (a, b) = (m[i].clone(), m[j].clone());
        for k in 0..n {
            m[i][k] = c * a[k] - s * b[k];
            m[j][k] = s * a[k] + c * b[k];
        }
    }
    m
}
/// 1 段目 w・2 段目 w₂ の見方
fn two(n: usize, d1: f64, d2: f64) -> World {
    World { turn: turn(rot_dims(n), &[]), depth: 3, dist: d1, second: Some((4, d2)), ..Default::default() }
}
fn view(s: &Space, w: World) -> View {
    set_world(Some(w));
    let v = s.view(0.0);
    set_world(None);
    v
}
fn space(n: usize) -> Space {
    Space::basic(n, [0, 1, 2], vec![0.0; n])
}
/// 点の像（描かない点は NaN）
fn image(v: &View, points: &[&[f64]]) -> Vec<[f64; 3]> {
    let shape = NdShape { dims: points[0].len(), points: points.concat(), ..Default::default() };
    // 切る平面を外し、1 点ずつの判定だけを見る
    project(&shape, &View { clip: Vec::new(), ..v.clone() }, FAR).positions.chunks_exact(3).map(|p| [p[0] as f64, p[1] as f64, p[2] as f64]).collect()
}
fn near(got: [f64; 3], want: [f64; 3]) {
    assert!(got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-5 * (1.0 + b.abs())), "{got:?} ≠ {want:?}");
}
fn gone(p: [f64; 3]) -> bool {
    p.iter().all(|v| v.is_nan())
}

// ---- 点 ----

/// (2, 0, 0, 1, 1)、D₁ = 3・D₂ = 4: 1 段目は 3/2 倍で (3, 0, 0, 1.5)、2 段目は 1/(1 − 1.5/4) = 8/5 倍で 4.8。
/// 元の w₂ = 1 のまま求めた 4/3 倍との積（4）ではない
#[test]
fn the_second_stage_takes_the_first_image() {
    let x = image(&view(&space(5), two(5, 3.0, 4.0)), &[&[2.0, 0.0, 0.0, 1.0, 1.0]])[0];
    near(x, [4.8, 0.0, 0.0]);
    assert!((x[0] - 4.0).abs() > 0.5);
    // 2 段目の無い今までの見方は 3
    near(image(&view(&space(5), World { second: None, ..two(5, 3.0, 4.0) }), &[&[2.0, 0.0, 0.0, 1.0, 1.0]])[0], [3.0, 0.0, 0.0]);
}

/// どちらかの奥行きが 0 なら、その段は何もしない。両方 0 の点は動かない
#[test]
fn a_stage_without_depth_does_nothing() {
    let v = view(&space(5), two(5, 3.0, 4.0));
    let got = image(&v, &[&[1.0, 2.0, -1.0, 0.0, 0.0], &[1.0, 2.0, -1.0, 1.0, 0.0], &[1.0, 2.0, -1.0, 0.0, 1.0], &[1.0, 2.0, -1.0, -3.0, 4.0]]);
    near(got[0], [1.0, 2.0, -1.0]);
    near(got[1], [1.5, 3.0, -1.5]);
    near(got[2], [4.0 / 3.0, 8.0 / 3.0, -4.0 / 3.0]);
    // 1 段目で 1/2 倍になり、w₂' = 2 は 2 段目で 2 倍: 元の大きさ
    near(got[3], [1.0, 2.0, -1.0]);
}

/// 視点の後ろは段ごとに見る。全体の分母が正でも、1 段目の視点の後ろの点は描かない
#[test]
fn each_stage_has_its_own_eye() {
    let v = view(&space(5), two(5, 3.0, 4.0));
    let p = |u: f64, w: f64| image(&v, &[&[1.0, 0.0, 0.0, u, w]])[0];
    // 1 − 4/3 + 8/4 = 5/3 > 0 だが、u = 4 は視点（3）の後ろ
    assert!(gone(p(4.0, -8.0)) && !gone(p(2.0, -8.0)));
    assert!(gone(p(0.0, 5.0)) && !gone(p(0.0, 3.0)));
    // 1 段目で 1/20 に縮む: w₂ = 76.8 は w₂' = 3.84 で、1 − 3.84/4 = 0.04 は手前すぎる。72 なら 0.1
    assert!(gone(p(-57.0, 76.8)) && !gone(p(-57.0, 72.0)));
    // 段を 1 つずつ見ればどちらも手前だが、写した後の w₂' = 9 は後ろ
    assert!(gone(p(2.0, 3.0)));
}

/// 1 段のときは、2 段目の口を足しても 1 ビットも変わらない（距離 0・1 段目と同じ座標は、選んでいないのと同じ）
#[test]
fn one_stage_is_the_same_to_the_bit() {
    let s = Space { center: vec![0.3, -0.2, 0.0, 0.1, 0.0], rotation: (0..10).map(|k| 0.1 * k as f64).collect(), ..space(5) };
    let plain = World { turn: turn(5, &[((0, 3), 31.0), ((1, 4), -17.0)]), depth: 3, dist: 6.25, at: vec![0.1, 0.0, 0.2, -0.3, 0.4], range: vec![(-2.0, 2.0); 5], second: None };
    let want = format!("{:?}", view(&s, plain.clone()));
    for second in [Some((4, 0.0)), Some((3, 5.0))] {
        assert_eq!(format!("{:?}", view(&s, World { second, ..plain.clone() })), want);
    }
    assert_ne!(format!("{:?}", view(&s, World { second: Some((4, 5.0)), ..plain })), want);
}

/// 1 段目の強さが 0 なら、2 段目だけの透視
#[test]
fn the_second_stage_alone() {
    let v = view(&space(5), two(5, 0.0, 4.0));
    near(image(&v, &[&[1.0, 0.0, 0.0, 2.0, 2.0]])[0], [2.0, 0.0, 0.0]);
    assert!(gone(image(&v, &[&[1.0, 0.0, 0.0, 0.0, 4.0]])[0]));
}

/// 画面から足す口（wasm の nd_second）。世界の見方が無ければ何もしない
#[test]
fn the_second_stage_is_added_to_the_current_world() {
    set_second(4, 4.0);
    assert!(space(5).view(0.0).own.is_none());
    set_world(Some(World { second: None, ..two(5, 3.0, 4.0) }));
    set_second(4, 4.0);
    let v = space(5).view(0.0);
    // 次の依頼は、前の 2 段目を引き継がない
    set_world(Some(World { second: None, ..two(5, 3.0, 4.0) }));
    let next = space(5).view(0.0);
    set_world(None);
    near(image(&v, &[&[2.0, 0.0, 0.0, 1.0, 1.0]])[0], [4.8, 0.0, 0.0]);
    near(image(&next, &[&[2.0, 0.0, 0.0, 1.0, 1.0]])[0], [3.0, 0.0, 0.0]);
}

/// 行の回転・世界の回転・視点の移動を入れて、段を 1 つずつ計算した像と同じ（5・7 次元、画面の軸も替える）
#[test]
fn agrees_with_the_stages_one_by_one() {
    let mut seed = 0.37;
    let mut next = || {
        seed = (seed * 9.17 + 0.137) % 1.0;
        2.0 * seed - 1.0
    };
    for (n, axes, u, w) in [(5, [0, 1, 2], 3, 4), (5, [4, 1, 3], 2, 0), (7, [0, 1, 2], 6, 3)] {
        let m = rot_dims(n);
        let t = turn(m, &[((0, 3), 70.0 * next()), ((1, 4), 70.0 * next()), ((2, 3), 50.0 * next())]);
        let own = turn(m, &[((0, 4), 40.0)]);
        let mut s = Space { axes, ..space(n) };
        let pairs: Vec<(usize, usize)> = (0..m).flat_map(|i| (i + 1..m).map(move |j| (i, j))).collect();
        s.rotation = pairs.iter().map(|p| if *p == (0, 4) { 40f64.to_radians() } else { 0.0 }).collect();
        s.center = (0..m).map(|_| next()).collect();
        let at: Vec<f64> = (0..m).map(|_| 0.3 * next()).collect();
        let v = view(&s, World { turn: t.clone(), depth: u, dist: 4.0, second: Some((w, 5.0)), at: at.clone(), range: Vec::new() });
        for _ in 0..40 {
            let p: Vec<f64> = (0..n).map(|_| 3.0 * next()).collect();
            let r: Vec<f64> = (0..m).map(|i| s.center[i] + (0..m).map(|j| own[i][j] * (p[j] - s.center[j])).sum::<f64>()).collect();
            let q: Vec<f64> = (0..m).map(|i| (0..m).map(|j| t[i][j] * (r[j] - at[j])).sum()).collect();
            let got = image(&v, &[&p])[0];
            let one = 1.0 - q[u] / 4.0;
            let second = 1.0 - q[w] / one / 5.0;
            if one >= NEAR && second >= NEAR && one * second >= NEAR {
                near(got, axes.map(|a| q[a] / one / second));
            } else {
                assert!(gone(got), "{p:?} → {got:?}");
            }
        }
    }
}

// ---- 線・面の切り方 ----

/// 線分は、先に来た境目で止まる: (1, 0, 0, 0, 0) → (1, 0, 0, 4, −8) は 1 段目の境目 u = 2.85（全体の分母は 1.475）
#[test]
fn lines_stop_at_the_nearer_eye() {
    let end = |to: [f64; 5]| {
        let shape = NdShape { dims: 5, points: [[1.0, 0.0, 0.0, 0.0, 0.0], to].concat(), ..Default::default() };
        let p = project(&shape, &view(&space(5), two(5, 3.0, 4.0)), FAR).positions;
        assert!(p.iter().all(|v| v.is_finite()), "{p:?}");
        p.iter().step_by(3).fold(0.0f64, |m, x| m.max(*x as f64) + 0.0 * m) .max(0.0)
    };
    let p = {
        let shape = NdShape { dims: 5, points: vec![1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 4.0, -8.0], ..Default::default() };
        project(&shape, &view(&space(5), two(5, 3.0, 4.0)), FAR).positions
    };
    let last = p.chunks_exact(3).filter(|p| p[0].is_finite()).next_back().unwrap()[0] as f64;
    assert!((last - 1.0 / 1.475).abs() < 1e-3, "{last}");
    // 手前の線分は切らない: 端は 1/(1 − 1/3 − 1/4) = 2.4
    assert!((end([1.0, 0.0, 0.0, 1.0, 1.0]) - 2.4).abs() < 1e-5);
}

/// 世界と一緒に回る箱は、写す前の座標で切る（2 段でも同じ）: w₂ を −3 〜 3 に動く線分は ±2 で切れる
#[test]
fn the_box_cuts_before_the_two_stages() {
    let shape = NdShape { dims: 5, points: vec![1.0, 0.0, 0.0, 0.0, -3.0, 1.0, 0.0, 0.0, 0.0, 3.0], ..Default::default() };
    let w = World { range: vec![(-2.0, 2.0); 5], ..two(5, 3.0, 4.0) };
    let p = project(&shape, &view(&space(5), w), FAR).positions;
    let xs: Vec<f64> = p.chunks_exact(3).map(|p| p[0] as f64).filter(|x| x.is_finite()).collect();
    let (lo, hi) = xs.iter().fold((9.0f64, 0.0f64), |(a, b), x| (a.min(*x), b.max(*x)));
    assert!((lo - 1.0 / 1.5).abs() < 1e-4 && (hi - 2.0).abs() < 1e-4, "{xs:?}");
}

/// 媒介変数の面: 三角形は視点の手前だけで、頂点はどれも有限
#[test]
fn surfaces_are_cut_at_each_eye() {
    let m = 21;
    let at = |k: usize| -4.0 + 8.0 * k as f64 / (m - 1) as f64;
    // (1, u, 0, u, −2u): 1 段目の境目は u = 2.85。全体の分母 1 − u/3 + u/2 はいつも正に近い
    let points: Vec<f64> = (0..m * m).flat_map(|k| { let (u, v) = (at(k / m), at(k % m)); [1.0, u, v, u, -2.0 * u] }).collect();
    let grid: Vec<f32> = (0..m * m).flat_map(|k| [at(k / m) as f32, at(k % m) as f32]).collect();
    let shape = NdShape { dims: 5, points, grid: Some((m, grid)), ..Default::default() };
    let mesh = project(&shape, &view(&space(5), two(5, 3.0, 4.0)), FAR);
    assert!(!mesh.indices.is_empty());
    // 残った面の u = y/x は 2.85 まで（u = 4 まであった）
    let us: Vec<f64> = mesh.indices.iter().map(|&i| mesh.positions[3 * i as usize + 1] as f64 / mesh.positions[3 * i as usize] as f64).collect();
    let top = us.iter().fold(-9.0f64, |a, b| a.max(*b));
    assert!((top - 2.85).abs() < 1e-3, "{top}");
}

// ---- 元の点 ----

fn setting<R>(s: &Space, w: World, f: impl FnOnce(&Setting) -> R) -> R {
    let params = Params::new();
    set_world(Some(w));
    let out = f(&Setting { params: &params, space: s, view: s.view(0.0), flat: false, size: 10.0, range: &|_| (0.0, std::f64::consts::TAU) });
    set_world(None);
    out
}

/// P = (1, 1, 1/2, 1, −√2) と Q = (−1, 1, 1/2, −1, √2) は、xw を 45° 回すと奥行きが ±√2。D₁ = D₂ なら
/// 2 段の倍率はどちらも 1 で、どちらも (0, 1, 1/2) に重なる。1 段だけ・別の角度では離れる
#[test]
fn two_points_overlap_only_at_45_degrees() {
    let src = "[(1,1,1/2,1,-sqrt(2)),(-1,1,1/2,-1,sqrt(2))]";
    let found = |deg: f64, second, y: [f64; 3]| {
        let w = World { turn: turn(5, &[((0, 3), deg)]), second, ..two(5, 6.0, 6.0) };
        setting(&space(5), w, |s| origins(src, s, y, 0.03).map(|o| (o.how, o.found.len())))
    };
    assert_eq!(found(45.0, Some((4, 6.0)), [0.0, 1.0, 0.5]), Ok((How::Points, 2)));
    assert!(found(45.0, None, [0.0, 1.0, 0.5]).is_err(), "1 段では、ここに点は無い");
    let one = 1.0 / (1.0 - 2f64.sqrt() / 6.0);
    assert_eq!(found(45.0, None, [0.0, one, 0.5 * one]), Ok((How::Points, 1)));
    // 30°: P は x = cos30° − sin30°、u = cos30° + sin30°
    let (s, c) = 30f64.to_radians().sin_cos();
    let f = 1.0 / (1.0 - (s + c) / 6.0 + 2f64.sqrt() / 6.0);
    assert_eq!(found(30.0, Some((4, 6.0)), [(c - s) * f, f, 0.5 * f]), Ok((How::Points, 1)));
}

/// 元の点の全体は 2 次元の平面。同じ画面の点に写る (2, 0, 0, 1, 1) と (4.8, 0, 0, 0, 0) の両方を含む
#[test]
fn the_fiber_holds_every_point_of_the_same_image() {
    let v = view(&space(5), two(5, 3.0, 4.0));
    let f = fiber(&v, 5, &[0, 1, 2], [4.8, 0.0, 0.0], 1e-9).unwrap();
    assert_eq!(f.free, vec![3, 4]);
    let on = |t: [f64; 2], want: [f64; 5]| f.at(&t).iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-9);
    assert!(on([1.0, 1.0], [2.0, 0.0, 0.0, 1.0, 1.0]) && on([0.0, 0.0], [4.8, 0.0, 0.0, 0.0, 0.0]));
    // 積の倍率なら x = 4.8·(2/3)·(3/4) = 2.4 になるはずの点
    assert!(!on([1.0, 1.0], [2.4, 0.0, 0.0, 1.0, 1.0]));
    assert!(in_front(&v, &f.at(&[1.0, 1.0])) && !in_front(&v, &f.at(&[4.0, -8.0])) && !in_front(&v, &f.at(&[0.0, 4.0])));
}

/// 等式: 6 次元でなく 5 次元の球面 |p|² = 6 の、断面 w = w₂ = 1 の点 (2, 0, 0, 1, 1) を画面 (4.8, 0, 0) から戻す。
/// 答えに添える段ごとの 1 次式も、視点の手前と同じ
#[test]
fn a_pressed_equation_goes_back_through_both_stages() {
    let s = Space { slice: vec![0.0, 0.0, 0.0, 1.0, 1.0], ..space(5) };
    let text = setting(&s, two(5, 3.0, 4.0), |set| {
        let o = origins("x^2+y^2+z^2+w^2+w_2^2=6", set, [4.8, 0.0, 0.0], 0.03).unwrap();
        assert_eq!(o.how, How::Search { op: "=" });
        assert!((o.y[0] - 4.8).abs() < 1e-9 && o.fiber.at(&[1.0, 1.0]).iter().zip([2.0, 0.0, 0.0, 1.0, 1.0]).all(|(a, b)| (a - b).abs() < 1e-9));
        json(&o, set)
    });
    let part = |name: &str| -> usize {
        let from = text.find(&format!("\"{name}\":[[")).unwrap_or_else(|| panic!("{name} が無い: {text}")) + name.len() + 4;
        text[from..from + text[from..].find("]]").unwrap()].matches('[').count()
    };
    assert_eq!((part("stages"), part("turned")), (2, 5));
    let one = setting(&s, World { second: None, ..two(5, 3.0, 4.0) }, |set| json(&origins("x^2+y^2+z^2+w^2+w_2^2=6", set, [3.0, 0.0, 0.0], 0.03).unwrap(), set));
    assert!(one.contains("\"stages\":[]"), "{one}");
}

// ---- 通過範囲（射影） ----

/// 影の x 半幅（外から内へ探して 2 等分）
fn half_width(src: &str, s: &Space, w: World, range: &dyn Fn(usize) -> (f64, f64)) -> f64 {
    set_world(Some(w));
    let shaded = s.shaded(range).expect("影の空間");
    set_world(None);
    let Ok(Plot::Solid { bounds: Some(b), .. }) = compile_with(src, &Default::default(), &shaded) else { panic!("{src}: 影にならない") };
    let inside = |r: f64| {
        b.progs.iter().all(|p| {
            let mut out = [0.0];
            p.eval_batch_real(&[&[r], &[0.0], &[0.0]], &mut out);
            out[0] <= 0.0
        })
    };
    let mut r = 12.0;
    while r > 0.0 && !inside(r) {
        r -= 0.01;
    }
    let (mut a, mut b) = (r, r + 0.01);
    for _ in 0..40 {
        let m = 0.5 * (a + b);
        if inside(m) { a = m } else { b = m }
    }
    a
}
/// 球（半径 r）の、距離 d の視点からの縁
fn rim(r: f64, d: f64) -> f64 {
    r * d / (d * d - r * r).sqrt()
}

/// 半径 2 の球面。w₂ = c に止めると、半径 √(4 − c²) の球の距離 D₁(1 − c/D₂) からの影を 1/(1 − c/D₂) 倍したもの。
/// w₂ も動かすと、分母の傾き √(1/36 + 1/64) = 1/4.8 なので、距離 4.8 からの影
#[test]
fn the_shadow_through_two_stages() {
    let ball = "x^2+y^2+z^2+w^2+w_2^2=4";
    let fixed = |c: f64| Space { slice: vec![0.0, 0.0, 0.0, 0.0, c], ..space(5) };
    let only = |k: usize| if k == 3 { (-5.0, 5.0) } else { (0.0, 0.0) };
    let k = 1.0 - 1.0 / 8.0;
    let got = half_width(ball, &fixed(1.0), two(5, 6.0, 8.0), &only);
    assert!((got - rim(3f64.sqrt(), 6.0 * k) / k).abs() < 1e-6, "{got}");
    // 1 段なら rim(√3, 6)
    let one = half_width(ball, &fixed(1.0), World { second: None, ..two(5, 6.0, 8.0) }, &only);
    assert!((one - rim(3f64.sqrt(), 6.0)).abs() < 1e-9 && (one - got).abs() > 0.1, "{one}");
    let both = |k: usize| if k >= 3 { (-2.5, 2.5) } else { (0.0, 0.0) };
    let got = half_width(ball, &fixed(0.0), two(5, 6.0, 8.0), &both);
    assert!((got - rim(2.0, 4.8)).abs() < 1e-3, "{got} ≠ {}", rim(2.0, 4.8));
}

/// 動かす範囲が視点の後ろまで続いていても、後ろの組は数えない。断面の値が 2 段目の視点の後ろなら、影は作れない
#[test]
fn the_shadow_leaves_out_what_is_behind_an_eye() {
    let ball = "x^2+y^2+z^2+w^2+w_2^2=1";
    let wide = |k: usize| if k >= 3 { (-5.0, 5.0) } else { (0.0, 0.0) };
    // D₁ = D₂ = 2 の分母の傾きは 1/√2
    let got = half_width(ball, &space(5), two(5, 2.0, 2.0), &wide);
    assert!((got - rim(1.0, 2f64.sqrt())).abs() < 1e-3, "{got}");
    let only = |k: usize| if k == 3 { (-5.0, 5.0) } else { (0.0, 0.0) };
    let ends = |c: f64| {
        set_world(Some(two(5, 6.0, 4.0)));
        let s = Space { slice: vec![0.0, 0.0, 0.0, 0.0, c], ..space(5) }.shaded(&|k| if k == 3 { (0.0, 5.0) } else { only(k) });
        set_world(None);
        s.and_then(|s| s.ranges[3])
    };
    assert_eq!(ends(4.0), None);
    // w₂ = 2 なら 1 − u/6 − 1/2 ≥ 0.05: u ≤ 2.7（段ごとの 1 − 2/(4(1 − u/6)) ≥ 0.05 は u ≤ 2.84…）
    let (lo, hi) = ends(2.0).unwrap();
    assert!(lo == 0.0 && (hi - 2.7).abs() < 1e-9, "{hi}");
}

/// 2 次式の射影（⚙）も同じ半幅。手前にかかる図形は断る
#[test]
fn quadrics_through_two_stages() {
    let ball = |r: f64| Quadratic { square: (0..5).map(|k| ((k, k), 1.0)).collect(), constant: -r * r, ..Default::default() };
    let v = view(&space(5), two(5, 6.0, 8.0));
    let Ok(Shadow::Ellipsoid(c)) = shadow(&ball(2.0), Rel::Eq, &v, 5) else { panic!("楕円体にならない") };
    let q = |x: f64| c[0][0] * x * x + 2.0 * c[0][3] * x + c[3][3];
    let want = rim(2.0, 4.8);
    assert!(q(0.0) < 0.0 && q(want - 1e-6) < 0.0 && q(want + 1e-6) > 0.0, "{c:?}");
    assert!(shadow(&ball(4.7), Rel::Eq, &v, 5).is_err());
    // 1 段目だけなら半径 4.7 は視点（6）の手前
    assert!(shadow(&ball(4.7), Rel::Eq, &view(&space(5), World { second: None, ..two(5, 6.0, 8.0) }), 5).is_ok());
}
