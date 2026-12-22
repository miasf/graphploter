//! `pde2.rs` のテスト。正解は、解の公式・保存則・格子の固有値（手で計算したもの）
use super::*;
use std::f64::consts::PI;

/// 式の代わりの関数
type Rule = Box<dyn Fn(Fun, f64, f64, f64, &[f64]) -> f64>;
struct Toy(Rule);

impl Model for Toy {
    fn eval(&self, f: Fun, t: f64, x: &[f64], y: &[f64], cols: &[Vec<f64>], out: &mut [f64]) {
        let mut row = vec![0.0; cols.len()];
        for (i, o) in out.iter_mut().enumerate() {
            row.iter_mut().zip(cols).for_each(|(r, c)| *r = c[i]);
            *o = (self.0)(f, t, x[i], y[i], &row);
        }
    }
}

fn toy(f: impl Fn(Fun, f64, f64, f64, &[f64]) -> f64 + 'static) -> Toy {
    Toy(Box::new(f))
}

fn grid(span: [[f64; 2]; 2], n: usize) -> Grid {
    Grid { span, n: [n, n], periodic: [false; 2] }
}

fn spec(grid: Grid, states: usize, end: End) -> Spec {
    Spec {
        grid,
        states,
        ends: vec![[[end; 2]; 2]; states],
        edges: false,
        moving_edges: false,
        lin: Vec::new(),
        rest: vec![false; states],
        fluxes: Vec::new(),
        speeds: Vec::new(),
        spreads: Vec::new(),
        waves: Vec::new(),
        cols: Vec::new(),
        fourth: false,
    }
}

/// 係数 k の Δ（式 eq の中の状態 of）
fn laplacian(eq: usize, of: usize, k: f64) -> [Lin; 2] {
    [[2, 0], [0, 2]].map(|orders| Lin { eq, of, orders, coef: k })
}

fn field(g: &Grid, f: impl Fn(f64, f64) -> f64) -> Vec<f64> {
    let [x, y] = g.points();
    x.iter().zip(&y).map(|(x, y)| f(*x, *y)).collect()
}

fn run(s: &Spec, m: &dyn Model, y: Fields, frames: usize, span: f64) -> (State, Outcome) {
    let mut state = State::new(y);
    let mut solver = Solver::new(s, m);
    for k in 0..frames {
        let o = solver.advance(&mut state, k as f64 * span, span, &|| false);
        if o != Outcome::Reached {
            return (state, o);
        }
    }
    (state, Outcome::Reached)
}

fn gap(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).fold(0.0, |m, (a, b)| f64::max(m, (a - b).abs()))
}

const BOX: [[f64; 2]; 2] = [[0.0, PI], [0.0, PI]];

/// 格子の上での −∂² の固有値（波の数 k・マスの幅 h）
fn grid_eigen(k: f64, h: f64) -> f64 {
    (2.0 / h * (0.5 * k * h).sin()).powi(2)
}

#[test]
fn a_cooling_square_is_exact_on_the_grid() {
    // sin 2x sin y は、格子の上の固有値の速さでちょうど減る（連続の 4 + 1 = 5 との差は h² の大きさ）
    let g = grid(BOX, 32);
    let mut s = spec(g, 1, End::Fixed);
    s.lin.extend(laplacian(0, 0, 0.7));
    let m = toy(|_, _, _, _, _| 0.0);
    let first = field(&g, |x, y| (2.0 * x).sin() * y.sin());
    let (state, _) = run(&s, &m, vec![first.clone()], 10, 0.05);
    let rate = 0.7 * (grid_eigen(2.0, g.h(0)) + grid_eigen(1.0, g.h(1)));
    let want: Vec<f64> = first.iter().map(|v| v * (-0.5 * rate).exp()).collect();
    assert!(gap(&state.y[0], &want) < 1e-14);
    assert_eq!(state.steps, 10, "1 コマ 1 歩");
    // 4 次の精度なら、連続の解に近い
    s.fourth = true;
    let (state, _) = run(&s, &m, vec![first.clone()], 10, 0.05);
    let want: Vec<f64> = first.iter().map(|v| v * (-0.5f64 * 0.7 * 5.0).exp()).collect();
    assert!(gap(&state.y[0], &want) < 1e-5, "{}", gap(&state.y[0], &want));
}

#[test]
fn mixed_sizes_and_ends() {
    // 横は 傾き 0 と値 0（cos(x/2)）、縦はくり返し（sin 3y）。マスの数も幅も違い、2 の累乗でない
    let g = Grid { span: [[0.0, PI], [-PI, PI]], n: [30, 45], periodic: [false, true] };
    let mut s = spec(g, 1, End::Slope);
    s.ends[0][0] = [End::Slope, End::Fixed];
    s.lin.extend(laplacian(0, 0, 1.0));
    let first = field(&g, |x, y| (0.5 * x).cos() * (3.0 * y).sin());
    let (state, _) = run(&s, &toy(|_, _, _, _, _| 0.0), vec![first.clone()], 3, 0.1);
    let rate = grid_eigen(0.5, g.h(0)) + grid_eigen(3.0, g.h(1));
    let want: Vec<f64> = first.iter().map(|v| v * (-0.3 * rate).exp()).collect();
    assert!(gap(&state.y[0], &want) < 1e-13);
}

#[test]
fn a_membrane_keeps_its_energy_and_beat() {
    // u = cos(ωt) sin 2x sin 3y、ω は格子の固有値の平方根。長く進めても、大きさは減らない
    let g = grid(BOX, 32);
    let mut s = spec(g, 2, End::Fixed);
    s.lin.extend(laplacian(1, 0, 1.0));
    s.waves.push((0, 1));
    let first = field(&g, |x, y| (2.0 * x).sin() * (3.0 * y).sin());
    let (state, _) = run(&s, &toy(|_, _, _, _, _| 0.0), vec![first.clone(), vec![0.0; g.cells()]], 400, 0.25);
    let w = (grid_eigen(2.0, g.h(0)) + grid_eigen(3.0, g.h(1))).sqrt();
    let want: Vec<f64> = first.iter().map(|v| v * (100.0 * w).cos()).collect();
    assert!(gap(&state.y[0], &want) < 1e-10, "{}", gap(&state.y[0], &want));
    let speed: Vec<f64> = first.iter().map(|v| -v * w * (100.0 * w).sin()).collect();
    assert!(gap(&state.y[1], &speed) < 1e-9);
}

#[test]
fn heat_that_cannot_leave_is_kept() {
    // 傾き 0 の端・くり返しの端: 和が丸めの桁で変わらない。拡散の係数が場所で変わっても（流れの形なら）
    for periodic in [false, true] {
        let mut g = grid([[-3.0, 3.0], [-3.0, 3.0]], 32);
        g.periodic = [periodic; 2];
        let mut s = spec(g, 1, End::Slope);
        s.cols = vec![[0, 0, 0], [0, 1, 0], [0, 0, 1]];
        s.fluxes = vec![Flux { eq: 0, dir: 0, advective: false }, Flux { eq: 0, dir: 1, advective: false }];
        s.spreads = vec![(0, 0), (0, 1)];
        let m = toy(|f, _, x, _, c| {
            let a = 1.0 + 0.8 * x.cos();
            match f {
                Fun::Flux(d) => a * c[1 + d],
                Fun::Spread(_) => a,
                _ => 0.0,
            }
        });
        let first = field(&g, |x, y| (-(x - 1.0).powi(2) - 2.0 * y * y).exp());
        let total: f64 = first.iter().sum();
        let (state, end) = run(&s, &m, vec![first], 10, 0.1);
        assert_eq!(end, Outcome::Reached);
        assert!((state.y[0].iter().sum::<f64>() - total).abs() < 1e-10 * total);
        // 陽に解くなら 1 歩は h²/4a = 0.005 まで（200 歩）。それより少ない
        assert!(state.steps < 120, "{}", state.steps);
    }
}

#[test]
fn a_steady_source_settles_exactly() {
    // u_t = Δu + 5 sin x sin 2y（端 0）→ sin x sin 2y に落ち着く（格子の固有値で割った数）
    let g = grid(BOX, 32);
    let mut s = spec(g, 1, End::Fixed);
    s.lin.extend(laplacian(0, 0, 1.0));
    s.rest[0] = true;
    let m = toy(|f, _, x, y, _| if f == Fun::Rest(0) { 5.0 * x.sin() * (2.0 * y).sin() } else { 0.0 });
    let (state, _) = run(&s, &m, vec![vec![0.0; g.cells()]], 10, 1.0);
    let c = 5.0 / (grid_eigen(1.0, g.h(0)) + grid_eigen(2.0, g.h(1)));
    let want = field(&g, |x, y| c * x.sin() * (2.0 * y).sin());
    assert!(gap(&state.y[0], &want) < 1e-12);
    assert_eq!(state.steps, 10, "時刻によらない源も 1 コマ 1 歩");
}

#[test]
fn ends_with_values_pull_the_plate() {
    // 左 1・右 3・上下は傾き 0 → 1 + 2x/π に落ち着く。時刻で動く端 u = t でも、中は端に付いていく
    let g = grid(BOX, 16);
    let mut s = spec(g, 1, End::Slope);
    s.ends[0][0] = [End::Fixed; 2];
    s.edges = true;
    s.lin.extend(laplacian(0, 0, 1.0));
    let m = toy(|f, _, _, _, _| match f {
        Fun::End(0, 0, 0) => 1.0,
        Fun::End(0, 0, 1) => 3.0,
        _ => 0.0,
    });
    let (state, _) = run(&s, &m, vec![vec![0.0; g.cells()]], 10, 4.0);
    assert!(gap(&state.y[0], &field(&g, |x, _| 1.0 + 2.0 * x / PI)) < 1e-12);
    // 傾きを決めた端: 左の傾き 2・右の値 0 → 2(x − π)
    s.ends[0][0] = [End::Slope, End::Fixed];
    let m = toy(|f, _, _, _, _| if f == Fun::End(0, 0, 0) { 2.0 } else { 0.0 });
    let (state, _) = run(&s, &m, vec![vec![0.0; g.cells()]], 10, 16.0);
    assert!(gap(&state.y[0], &field(&g, |x, _| 2.0 * (x - PI))) < 1e-10);
    // u = t + x²/2 は u_t = u_xx の解: 左の傾き 0・右の値 t + π²/2
    s.moving_edges = true;
    let m = toy(|f, t, _, _, _| if f == Fun::End(0, 0, 1) { t + 0.5 * PI * PI } else { 0.0 });
    let (state, _) = run(&s, &m, vec![field(&g, |x, _| 0.5 * x * x)], 4, 0.5);
    let h = g.h(0);
    assert!(gap(&state.y[0], &field(&g, |x, _| 2.0 + 0.5 * x * x)) < h * h, "{}", gap(&state.y[0], &field(&g, |x, _| 2.0 + 0.5 * x * x)));
}

#[test]
fn a_moving_end_with_a_changing_coefficient() {
    // u = x² e^(2t) は u_t = x² u_xx + u_yy の解（1 ≤ x ≤ 2 の両端で値を決める）
    for n in [16, 32, 64] {
        let g = grid([[1.0, 2.0], [0.0, 1.0]], n);
        let mut s = spec(g, 1, End::Slope);
        s.ends[0][0] = [End::Fixed; 2];
        s.edges = true;
        s.moving_edges = true;
        s.lin.push(Lin { eq: 0, of: 0, orders: [0, 2], coef: 1.0 });
        s.rest[0] = true;
        s.cols = vec![[0, 2, 0]];
        s.spreads = vec![(0, 0)];
        let m = toy(|f, t, x, _, c| match f {
            Fun::End(0, 0, _) => x * x * (2.0 * t).exp(),
            Fun::Rest(0) => x * x * c[0],
            Fun::Spread(0) => x * x,
            _ => 0.0,
        });
        let (state, _) = run(&s, &m, vec![field(&g, |x, _| x * x)], 48, 1.0 / 48.0);
        let want = field(&g, |x, _| x * x * 2f64.exp());
        let e = gap(&state.y[0], &want);
        // マスを半分にすると、差は 1/4 に
        assert!(e < 2.0 / (n * n) as f64, "{n}: {e}（{} 歩）", state.steps);
    }
}

#[test]
fn a_reaction_with_diffusion_has_the_right_order() {
    // u_t = Δu − u³ + 源、正解 u = e^(−t) cos x cos y（傾き 0 の端）。源 = 2u − u + u³ … 格子の固有値で書くと、時間の誤差だけになる
    let g = grid(BOX, 16);
    let mut s = spec(g, 1, End::Slope);
    s.lin.extend(laplacian(0, 0, 1.0));
    s.rest[0] = true;
    s.cols = vec![[0, 0, 0]];
    let e = grid_eigen(1.0, g.h(0)) + grid_eigen(1.0, g.h(1));
    let m = toy(move |f, t, x, y, c| {
        let u = (-t).exp() * x.cos() * y.cos();
        if f == Fun::Rest(0) { (e - 1.0) * u + u.powi(3) - c[0].powi(3) } else { 0.0 }
    });
    let (state, _) = run(&s, &m, vec![field(&g, |x, y| x.cos() * y.cos())], 10, 0.1);
    let want = field(&g, |x, y| (-1f64).exp() * x.cos() * y.cos());
    assert!(gap(&state.y[0], &want) < 1e-6, "{}", gap(&state.y[0], &want));
    assert!(state.steps <= 40, "{}", state.steps);
}

#[test]
fn a_carried_step_stays_between_its_values() {
    // u_t + u_x + u_y/2 = 0: 四角い段が斜めに運ばれる。0〜1 から出ず、和は（くり返しの端で）変わらない
    let mut g = grid([[0.0, 4.0], [0.0, 4.0]], 64);
    g.periodic = [true; 2];
    let mut s = spec(g, 1, End::Slope);
    s.cols = vec![[0, 0, 0]];
    s.fluxes = vec![Flux { eq: 0, dir: 0, advective: true }, Flux { eq: 0, dir: 1, advective: true }];
    s.speeds = vec![(0, 0, 0), (0, 0, 1)];
    let m = toy(|f, _, _, _, c| match f {
        Fun::Flux(0) => -c[0],
        Fun::Flux(1) => -0.5 * c[0],
        Fun::Speed(k) => [-1.0, -0.5][k],
        _ => 0.0,
    });
    let square = |x: f64, y: f64| if (x - 1.0).abs() < 0.5 && (y - 1.0).abs() < 0.5 { 1.0 } else { 0.0 };
    let first = field(&g, square);
    let total: f64 = first.iter().sum();
    let (state, _) = run(&s, &m, vec![first], 20, 0.1);
    let u = &state.y[0];
    assert!((u.iter().sum::<f64>() - total).abs() < 1e-10 * total);
    assert!(u.iter().all(|v| (-1e-9..=1.0 + 1e-9).contains(v)));
    // 重心は (1, 1) → (3, 2)
    let [x, y] = g.points();
    let middle = |p: &[f64]| p.iter().zip(u).map(|(p, u)| p * u).sum::<f64>() / total;
    assert!((middle(&x) - 3.0).abs() < 1e-3 && (middle(&y) - 2.0).abs() < 1e-3, "{} {}", middle(&x), middle(&y));
}

#[test]
fn growth_without_end_stops() {
    // u_t = Δu + u²、u = 1 から（傾き 0 の端で一様）: 1/(1 − t) は t = 1 で発散
    let g = grid(BOX, 8);
    let mut s = spec(g, 1, End::Slope);
    s.lin.extend(laplacian(0, 0, 1.0));
    s.rest[0] = true;
    s.cols = vec![[0, 0, 0]];
    let m = toy(|f, _, _, _, c| if f == Fun::Rest(0) { c[0] * c[0] } else { 0.0 });
    let (_, end) = run(&s, &m, vec![vec![1.0; g.cells()]], 20, 0.1);
    let Outcome::Blown(t) = end else { panic!("{end:?}") };
    assert!((t - 1.0).abs() < 1e-4, "{t}");
    // √(1 − 2t) は t = 1/2 で実数でなくなる
    let m = toy(|f, t, _, _, _| if f == Fun::Rest(0) { (1.0 - 2.0 * t).sqrt() } else { 0.0 });
    let (_, end) = run(&s, &m, vec![vec![1.0; g.cells()]], 20, 0.1);
    let Outcome::Undefined(t) = end else { panic!("{end:?}") };
    assert!((t - 0.5).abs() < 1e-3, "{t}");
}

#[test]
fn empty_places_do_not_grow_from_rounding() {
    // u_t = Δu + u(1 − u)、遠くの角の山だけ。e^30 ≒ 10¹³ 倍に育っても、まだ届いていない所が負にならない
    let g = grid([[0.0, 100.0], [0.0, 100.0]], 32);
    let mut s = spec(g, 1, End::Slope);
    s.lin.extend(laplacian(0, 0, 0.1));
    s.rest[0] = true;
    s.cols = vec![[0, 0, 0]];
    let m = toy(|f, _, _, _, c| if f == Fun::Rest(0) { c[0] * (1.0 - c[0]) } else { 0.0 });
    let first = field(&g, |x, y| if x + y < 20.0 { 1.0 } else { 0.0 });
    let (state, end) = run(&s, &m, vec![first], 60, 1.0);
    assert_eq!(end, Outcome::Reached);
    assert!(state.y[0].iter().all(|v| (-1e-6..=1.0 + 1e-6).contains(v)));
}

#[test]
fn stopping_and_going_on_gives_the_same_numbers() {
    let g = grid(BOX, 16);
    let mut s = spec(g, 1, End::Fixed);
    s.lin.extend(laplacian(0, 0, 1.0));
    s.rest[0] = true;
    s.cols = vec![[0, 0, 0]];
    let m = toy(|f, _, x, _, c| if f == Fun::Rest(0) { (3.0 * x).sin() - 40.0 * c[0].powi(3) } else { 0.0 });
    let first = vec![field(&g, |x, y| x.sin() * y.sin())];
    let (whole, _) = run(&s, &m, first.clone(), 3, 0.5);
    let mut state = State::new(first);
    for k in 0..3 {
        // 1 歩ごとに止め、解く物も作り直す
        while Solver::new(&s, &m).advance(&mut state, 0.5 * k as f64, 0.5, &|| true) == Outcome::Paused {}
    }
    assert!(state.steps > 6 && state.steps == whole.steps);
    assert_eq!(state.y, whole.y);
}

#[test]
fn powers_of_matrices() {
    // z = [[0, 1], [−w², 0]]: e^z = [[cos w, sin w / w], [−w sin w, cos w]]。φ₁ = (e^z − 1) z⁻¹
    let w = 7.3f64;
    let mut p = Phi::new(2);
    p.set(&[0.0, 1.0, -w * w, 0.0]);
    let e = [w.cos(), w.sin() / w, -w * w.sin(), w.cos()];
    assert!(gap(&p.whole[0], &e) < 1e-11);
    // φ₁ z = e^z − 1
    let left = product_of(&p.whole[1], &[0.0, 1.0, -w * w, 0.0], 2);
    assert!(gap(&left, &[e[0] - 1.0, e[1], e[2], e[3] - 1.0]) < 1e-11);
    // 数の φ と、対角の行列の φ
    for z in [-900.0, -3.0, -0.4, 0.0, 0.3, 2.0] {
        p.set(&[z, 0.0, 0.0, 0.5 * z]);
        for k in 0..4 {
            assert!((p.whole[k][0] - scalar_phi(z)[k]).abs() < 1e-12 * scalar_phi(z)[k].max(1.0), "{z} {k}");
            assert!((p.half[k][0] - scalar_phi(0.5 * z)[k]).abs() < 1e-12 * scalar_phi(0.5 * z)[k].max(1.0));
        }
    }
}

/// 128 × 128 を 240 コマ進める時間（`cargo test --release -p fieldnum -- --ignored --nocapture speed`）
#[test]
#[ignore = "時間を測るだけ"]
fn speed() {
    for n in [64, 128, 256] {
        let g = grid([[-10.0, 10.0], [-10.0, 10.0]], n);
        let bell = || field(&g, |x, y| (-x * x - y * y).exp());
        let none = toy(|_, _, _, _, _| 0.0);
        let mut heat = spec(g, 1, End::Slope);
        heat.lin.extend(laplacian(0, 0, 1.0));
        let mut wave = spec(g, 2, End::Fixed);
        wave.lin.extend(laplacian(1, 0, 1.0));
        wave.waves.push((0, 1));
        let mut grow = heat.clone();
        grow.rest[0] = true;
        grow.cols = vec![[0, 0, 0]];
        let logistic = toy(|_, _, _, _, c| c[0] * (1.0 - c[0]));
        for (name, s, m, y) in [("熱", &heat, &none, vec![bell()]), ("波", &wave, &none, vec![bell(), vec![0.0; g.cells()]]), ("増える", &grow, &logistic, vec![bell()])] {
            let start = std::time::Instant::now();
            let (state, _) = run(s, m, y, 240, 5.0 / 240.0);
            println!("{n}² {name}: {:.0} ms（{} 歩）", start.elapsed().as_secs_f64() * 1e3, state.steps);
        }
    }
}
