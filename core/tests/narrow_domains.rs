//! 格子の間に収まってしまう狭い図形（細い半円・小さい円板・細長い楕円体）を、見落とさずに描く。
//! 区間演算で「この箱には無い」と示せた箱を捨てていき、残った箱の中を探す
use graph_core::{definitions, plot, MeshResult};

struct Look {
    flat: bool,
    turn: f64,
}

fn run(src: &str, look: Look) -> MeshResult {
    graph_core::mesh::set_fixed_timing(true);
    definitions("");
    let mut turns = [0.0; 10];
    turns[1] = look.turn;
    plot(
        src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 150, 80, "t", &[-3.0, 3.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3],
        &[f64::NAN; 6], "", &[], 16, &turns, &[0.0; 5], 0.0, 0, false, look.flat, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"))
}

fn finite(m: &mut MeshResult) -> Vec<[f64; 3]> {
    m.take_positions().chunks_exact(3).map(|p| [p[0] as f64, p[1] as f64, p[2] as f64]).filter(|p| p.iter().all(|v| v.is_finite())).collect()
}

fn span(pts: &[[f64; 3]], a: usize) -> (f64, f64) {
    pts.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), p| (l.min(p[a]), h.max(p[a])))
}

/// 幅 0.006 の半円は、点の間隔 0.015 のどこにあっても、端から頂上まで描く
#[test]
fn narrow_arcs_are_found_wherever_they_sit() {
    for k in 0..31 {
        let a = 0.1 + 0.0031 * k as f64;
        let mut m = run(&format!("y=sqrt(1-((x-{a})/0.003)^2)"), Look { flat: true, turn: 0.0 });
        let pts = finite(&mut m);
        assert!(!pts.is_empty(), "a = {a} で何も描いていない");
        let ((x0, x1), (y0, y1)) = (span(&pts, 0), span(&pts, 1));
        assert!((x0 - (a - 0.003)).abs() < 1e-5 && (x1 - (a + 0.003)).abs() < 1e-5, "a = {a}: {x0} {x1}");
        assert!(y1 > 0.999 && y0 < 0.1, "a = {a}: {y0} {y1}");
    }
    // 島が 2 つ
    let mut m = run("y=sqrt(0.000004-((x-1.001)^2-0.00003)^2*1000000)", Look { flat: true, turn: 0.0 });
    let pts = finite(&mut m);
    assert!(pts.iter().any(|p| p[0] < 1.0) && pts.iter().any(|p| p[0] > 1.002), "{pts:?}");
    // どこにも値の無い式には、何も描かない
    assert!(finite(&mut run("y=sqrt(-1-x^2)", Look { flat: true, turn: 0.0 })).is_empty());
}

/// 媒介変数の曲線でも同じ
#[test]
fn narrow_parameter_ranges_are_found() {
    let pts = finite(&mut run("(t,sqrt(1-((t-0.1247)/0.003)^2))", Look { flat: true, turn: 0.0 }));
    assert!(span(&pts, 1).1 > 0.999, "{:?}", span(&pts, 1));
}

/// 格子の 1 マスより小さい円板 z = 0, (x − a)² + (y − a)² ≤ 0.014² も、回しても、面積まで合う
#[test]
fn small_discs_survive_every_turn() {
    for turn in [0.0, 0.5, 0.785, 1.4] {
        let mut m = run("⦃(x,y,z)∣z=0,(x-0.14)^2+(y-0.14)^2<=0.014^2⦄", Look { flat: false, turn });
        let (p, t) = (m.take_positions(), m.take_indices());
        let at = |k: u32| [0, 1, 2].map(|c| p[3 * k as usize + c] as f64);
        let area: f64 = t.chunks_exact(3).map(|t| {
            let [a, b, c] = [at(t[0]), at(t[1]), at(t[2])];
            let (u, v) = ([0, 1, 2].map(|i| b[i] - a[i]), [0, 1, 2].map(|i| c[i] - a[i]));
            0.5 * (0..3).map(|i| (u[(i + 1) % 3] * v[(i + 2) % 3] - u[(i + 2) % 3] * v[(i + 1) % 3]).powi(2)).sum::<f64>().sqrt()
        }).sum();
        let want = std::f64::consts::PI * 0.014 * 0.014;
        assert!((area / want - 1.0).abs() < 0.02, "角 {turn}: 面積 {area}（正しくは {want}）");
    }
}

/// 太さ 0.04 の縦長の半楕円体: 角度によらず、根元から先まで届く
#[test]
fn thin_half_ellipsoids_reach_their_tips_at_every_turn() {
    for deg in [0.0f64, 15.0, 30.0, 44.99, 45.0, 60.0, 90.0, 135.0] {
        let turn = deg.to_radians();
        let pts = finite(&mut run("⦃(x,y,z)∣((x-0.123)/0.02)^2+((y-0.137)/0.02)^2+z^2=1,z>=0⦄", Look { flat: false, turn }));
        // 軸に沿う長さ: 中心 (0.123, 0.137, 0) からの距離の最大が 1
        let (s, c) = turn.sin_cos();
        let best = [1.0, -1.0].map(|sg| {
            let o = [c * 0.123, 0.137, sg * s * 0.123];
            pts.iter().map(|p| (0..3).map(|i| (p[i] - o[i]).powi(2)).sum::<f64>().sqrt()).fold(0.0, f64::max)
        });
        assert!(best.iter().any(|b| (b - 1.0).abs() < 0.02), "{deg}°: {best:?}（点 {} 個）", pts.len());
    }
}

/// 定義域が格子の 1 マスより狭い曲面 z = f(x, y)
#[test]
fn narrow_caps_are_found() {
    for k in 0..9 {
        let a = 0.1 + 0.0047 * k as f64;
        for turn in [0.0, 0.6] {
            let pts = finite(&mut run(&format!("z=sqrt(1-((x-{a})/0.005)^2-((y-0.137)/0.005)^2)"), Look { flat: false, turn }));
            assert!(!pts.is_empty(), "a = {a}, 角 {turn}");
            if turn == 0.0 {
                assert!(span(&pts, 2).1 > 0.99, "a = {a}: {:?}", span(&pts, 2));
            }
        }
    }
}
