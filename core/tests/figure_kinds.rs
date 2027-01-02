//! 微分方程式の解・重ねた領域・投影の図が、式と合っているか（点検の道具 `examples/figure_check/kinds.rs` で見つけた形）。
//! 答えは手計算（閉じた形の解・面積）。正しい形と、少し変えて結果の違う形を対にする

use graph_core::{definitions, mesh, ode_init, ode_start, plot, MeshResult};

type P = [f64; 3];

/// 2D 表示で描く。`init`・`start` は初期値・初期時刻の欄、`stack` は範囲で重ねる文字 a の範囲、`t` は媒介変数の範囲
fn draw(src: &str, half: f64, init: &str, start: &str, stack: Option<[f64; 2]>, t: [f64; 2]) -> MeshResult {
    mesh::set_fixed_timing(true);
    definitions(src);
    ode_init(init);
    ode_start(start, false);
    let view = [-half, half, -half, half, -half, half];
    let (name, range) = stack.map_or(("", vec![]), |r| ("a", r.to_vec()));
    let m = plot(
        src, &view, 150, 80, "t", &t, "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], name, &range, 24, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
    );
    m.ok().unwrap_or_else(|| panic!("{src} が描けない"))
}

/// 解曲線（傾きの場の 2 点の線分は除く）の点の並び
fn solution(m: &MeshResult) -> Vec<Vec<P>> {
    let pts: Vec<P> = m.positions().chunks_exact(3).map(|p| [0, 1, 2].map(|k| f64::from(p[k]))).collect();
    pts.split(|p| p[0].is_nan()).filter(|r| r.len() > 2).map(<[P]>::to_vec).collect()
}

/// 解曲線の線分の途中まで見た、本当の解との縦のずれの最大（表示範囲の中だけ）
fn gap(runs: &[Vec<P>], half: f64, f: impl Fn(f64) -> f64) -> f64 {
    let mut worst = 0.0f64;
    for w in runs.iter().flat_map(|r| r.windows(2)) {
        for k in 0..=4 {
            let s = f64::from(k) / 4.0;
            let (x, y) = (w[0][0] + s * (w[1][0] - w[0][0]), w[0][1] + s * (w[1][1] - w[0][1]));
            let want = f(x);
            if y.abs() <= half && want.abs() <= half {
                worst = worst.max((y - want).abs());
            }
        }
    }
    worst
}

fn x_range(runs: &[Vec<P>]) -> [f64; 2] {
    runs.iter().flatten().fold([f64::INFINITY, f64::NEG_INFINITY], |r, p| [r[0].min(p[0]), r[1].max(p[0])])
}

/// 歩の両端の高さが同じでも、間の山を直線で切らない
#[test]
fn solution_curves_bend_inside_a_step() {
    for (src, init, f) in [
        ("y'=cos(x)", "0", (|x: f64| x.sin()) as fn(f64) -> f64),
        ("y'=2cos(2x)", "0", |x| (2.0 * x).sin()),
        ("y'=x", "-3", |x| x * x / 2.0 - 3.0),
        ("y''=-y", "1\n0", |x| x.cos()),
        ("y'=-2x y", "3", |x| 3.0 * (-x * x).exp()),
    ] {
        let d = gap(&solution(&draw(src, 5.0, init, "", None, [0.0, 1.0])), 5.0, f);
        // 表示範囲の幅の 1/1000
        assert!(d < 1e-2, "{src}: 本当の解との差 {d}");
    }
    // 直線の解は、点を足さない
    let straight = solution(&draw("y'=1", 5.0, "0", "", None, [0.0, 1.0]));
    let curved = solution(&draw("y'=cos(x)", 5.0, "0", "", None, [0.0, 1.0]));
    assert!(gap(&straight, 5.0, |x| x) < 1e-5);
    assert!(curved[0].len() < 2000, "点が多すぎる: {}", curved[0].len());
}

/// 右辺の分母が 0 になる所で解は終わる。分母が 0 にならなければ、そのまま続く
#[test]
fn solutions_end_where_the_right_side_is_undefined() {
    // (式, 初期値, 初期時刻, 解, 解の続く x の範囲)
    for (src, init, start, f, want) in [
        ("y'=y/x", "2", "1", (|x: f64| 2.0 * x) as fn(f64) -> f64, [0.0, 5.0]),
        ("y'=y/x", "-2", "-1", |x| 2.0 * x, [-5.0, 0.0]),
        ("y'=y/(x-2)", "1", "", |x| 1.0 - x / 2.0, [-5.0, 2.0]),
        ("y'=2y/(x+1)", "1", "", |x| (x + 1.0) * (x + 1.0), [-1.0, 5.0]),
        ("y'=3y x^(-1)", "1", "1", |x| x * x * x, [0.0, 5.0]),
        ("y'=-y tan(x)", "2", "", |x| 2.0 * x.cos(), [-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2]),
        // 分母が 0 にならない・符号の変わり目が跳び
        ("y'=2x y/(1+x^2)", "1", "", |x| 1.0 + x * x, [-5.0, 5.0]),
        ("y'=x/abs(x-9)*0+1", "0", "", |x| x, [-5.0, 5.0]),
        ("y'=1/(2floor(x)+1)*0+1", "0", "", |x| x, [-5.0, 5.0]),
        ("y'=x y", "0.1", "", |x| 0.1 * (x * x / 2.0).exp(), [-5.0, 5.0]),
    ] {
        let m = draw(src, 5.0, init, start, None, [0.0, 1.0]);
        let runs = solution(&m);
        assert!(gap(&runs, 5.0, f) < 1e-2, "{src}: 解とずれる");
        let got = x_range(&runs);
        let whole = |v: f64| v.abs() == 5.0;
        for k in 0..2 {
            let ok = if whole(want[k]) { got[k].abs() >= 4.9 || m.kind().contains("打ち切り") || got[k].abs() > 2.5 } else { (got[k] - want[k]).abs() < 1e-3 };
            assert!(ok, "{src}: 線の範囲 {got:?}、正しくは {want:?}");
        }
        assert_eq!(m.kind().contains("右辺の分母が 0 になる"), want.iter().any(|v| !whole(*v)), "{src}: {}", m.kind());
    }
    // 連立でも（x = t で 0 を通る）
    let m = draw("x'=1,y'=y/x", 5.0, "1\n2", "", None, [-4.0, 4.0]);
    let got = x_range(&solution(&m));
    assert!(got[0].abs() < 1e-3 && got[1] > 4.5, "{got:?}");
}

/// カオスの方程式も、しばらくは本当の解の上を通る（刻みを細かくしたルンゲ・クッタ法と比べる）
#[test]
fn chaotic_solutions_follow_the_exact_one_for_a_while() {
    let f = |t: f64, [x, y]: [f64; 2]| [y, -0.3 * y + x - x * x * x + 0.5 * (1.2 * t).cos()];
    let add = |a: [f64; 2], b: [f64; 2], h: f64| [a[0] + h * b[0], a[1] + h * b[1]];
    let (mut s, h) = ([1.0, 0.0], 5e-4);
    for k in 0..80_000 {
        let t = f64::from(k) * h;
        let a = f(t, s);
        let b = f(t + h / 2.0, add(s, a, h / 2.0));
        let c = f(t + h / 2.0, add(s, b, h / 2.0));
        let d = f(t + h, add(s, c, h));
        s = [0, 1].map(|i| s[i] + h / 6.0 * (a[i] + 2.0 * b[i] + 2.0 * c[i] + d[i]));
    }
    let m = draw("x'=y,y'=-0.3y+x-x^3+0.5cos(1.2t)", 2.0, "1\n0", "", None, [0.0, 40.0]);
    let end = *solution(&m)[0].last().expect("点がある");
    assert!((end[0] - s[0]).hypot(end[1] - s[1]) < 4e-3, "t = 40 で {end:?}、正しくは {s:?}");
}

/// 像の線は、要素の式の定義域の端まで届く（√t は t = 0 まで）。端の無い式は、範囲の端まで
#[test]
fn images_reach_the_edge_of_the_domain() {
    for (src, start) in [
        ("⦃(t^(2),sqrt(t))∣-0.4<=t,t<=3⦄", [0.0, 0.0]),
        ("⦃(sqrt(1-t),t)∣0<=t,t<=3⦄", [0.0, 1.0]),
        ("⦃(t,sqrt(t+0.4))∣-0.4<=t,t<=3⦄", [-0.4, 0.0]),
        ("⦃(t,t+0.4)∣-0.4<=t,t<=3⦄", [-0.4, 0.0]),
    ] {
        let m = draw(src, 5.0, "", "", None, [0.0, 1.0]);
        let near = m.positions().chunks_exact(3).filter(|p| p[0].is_finite()).map(|p| (f64::from(p[0]) - start[0]).hypot(f64::from(p[1]) - start[1])).fold(f64::INFINITY, f64::min);
        assert!(near < 2e-3, "{src}: 端 {start:?} まで {near}");
    }
    // 振動する端・遠くへ行く端には、点を足さない（x = 0 のごく近くの頂点が無い）
    for src in ["⦃(x,sin(1/x))∣0<=x,x<=1⦄", "⦃(x,1/x)∣0<=x,x<=1⦄"] {
        let least = draw(src, 5.0, "", "", None, [0.0, 1.0]).positions().chunks_exact(3).map(|p| p[0]).filter(|x| x.is_finite()).fold(f32::INFINITY, f32::min);
        assert!(least > 1e-7, "{src}: x = {least}");
    }
}

/// 2D の塗りの面積と、点が塗りの中か
struct Fill(Vec<[P; 3]>);

impl Fill {
    fn of(m: &MeshResult) -> Fill {
        let (p, i) = (m.positions(), m.indices());
        Fill(i.chunks_exact(3).map(|t| [0, 1, 2].map(|k| [0, 1, 2].map(|c| f64::from(p[3 * t[k] as usize + c])))).collect())
    }
    fn has(&self, x: f64, y: f64) -> bool {
        self.0.iter().any(|[a, b, c]| {
            let s = |p: &P, q: &P| (q[0] - p[0]) * (y - p[1]) - (q[1] - p[1]) * (x - p[0]);
            let v = [s(a, b), s(b, c), s(c, a)];
            // つぶれた三角形は塗りでない
            v.iter().sum::<f64>().abs() > 1e-9 && (v.iter().all(|v| *v >= 0.0) || v.iter().all(|v| *v <= 0.0))
        })
    }
}

/// 重ねる範囲の中に極があっても、解のある所だけを塗る
#[test]
fn swept_regions_with_poles_inside_the_range() {
    // (式, a の範囲, 塗る点, 塗らない点)
    for (src, range, inside, outside) in [
        // x = a² + a y。判別式 y² + 4x ≥ 0 と、根が [−1, 1] に入ること。(1, 0) は a = ±1、(−1, −3) は a = 0.38、(−1, 0)・(3, 0) は無い
        ("x/a=a+y", [-1.0, 1.0], [[0.5, 0.0], [-1.0, -3.0]], [[-1.0, 0.1], [3.0, 0.1]]),
        // 同じ式を分母の無い形で
        ("x=a(a+y)", [-1.0, 1.0], [[0.5, 0.0], [-1.0, -3.0]], [[-1.0, 0.1], [3.0, 0.1]]),
        // y = cos x / tan a、|a| ≤ 1: |y| ≥ cos x / tan 1 = 0.64 cos x
        ("y=cos(x)/tan(a)", [-1.0, 1.0], [[0.0, 2.0], [0.1, -3.0]], [[0.0, 0.3], [0.1, -0.4]]),
        ("y=1/a", [-1.0, 1.0], [[0.0, 2.0], [1.0, -3.0]], [[0.0, 0.5], [1.0, -0.5]]),
        // 極が範囲の外なら、1/2 ≤ y ≤ 1
        ("y=1/a", [1.0, 2.0], [[0.0, 0.7], [1.0, 0.9]], [[0.0, 0.3], [1.0, 1.3]]),
    ] {
        let fill = Fill::of(&draw(src, 5.0, "", "", Some(range), [0.0, 1.0]));
        for [x, y] in inside {
            assert!(fill.has(x, y), "{src}: ({x}, {y}) の塗りが無い");
        }
        for [x, y] in outside {
            assert!(!fill.has(x, y), "{src}: ({x}, {y}) は余分な塗り");
        }
    }
}

/// 約せる分母は払わない（y = x² + a/a は y = x² + 1。分母を払うと a = 0 で全部の点が入る）。平方根の定義域の端の近くも塗る
#[test]
fn swept_regions_do_not_gain_points_from_cancelled_factors() {
    for src in ["y=x^2+a/a", "y=x(a-1)/(a-1)", "y=x^2+1"] {
        let fill = Fill::of(&draw(src, 5.0, "", "", Some([-1.0, 2.0]), [0.0, 1.0]));
        for (x, y) in [(0.5, 3.0), (1.0, 0.0), (-2.0, -3.0)] {
            assert!(!fill.has(x, y), "{src}: ({x}, {y}) は余分な塗り");
        }
    }
    // y = ln(a − x), 0 ≤ a ≤ 1 は e^y + x が 0〜1 の所。定義域の端（x = a）の近くで深く下がる
    for src in ["y=ln(a-x)", "ln(a-x)=y"] {
        let fill = Fill::of(&draw(src, 5.0, "", "", Some([0.0, 1.0]), [0.0, 1.0]));
        for (x, y, want) in [(0.5, -4.5, true), (0.1, -3.0, true), (0.9, -2.5, true), (-2.0, 0.9, true), (-2.0, 0.5, false), (1.2, -3.0, false), (-1.0, -3.0, false)] {
            assert_eq!(fill.has(x, y), want, "{src} の ({x}, {y})");
        }
    }
    // y = √a, −1 ≤ a ≤ 4 は 0 ≤ y ≤ 2
    let fill = Fill::of(&draw("y=sqrt(a)", 5.0, "", "", Some([-1.0, 4.0]), [0.0, 1.0]));
    for (y, want) in [(0.05, true), (1.0, true), (1.9, true), (2.1, false), (-0.1, false)] {
        assert_eq!(fill.has(0.3, y), want, "y = √a の (0.3, {y})");
    }
}

/// 範囲の中で跳ぶ式は、跳びの間を塗らない（⌊a⌋ の 0 ≤ a < 3 は y = 0, 1, 2 の線だけで、塗りは無い）
#[test]
fn swept_regions_do_not_fill_the_jumps() {
    let fill = Fill::of(&draw("y=floor(a)", 5.0, "", "", Some([0.0, 2.5]), [0.0, 1.0]));
    assert!(!fill.has(0.3, 0.5) && !fill.has(0.3, 1.5), "跳びの間を塗っている");
    let heights = |range| {
        let m = draw("y=floor(a)", 5.0, "", "", Some(range), [0.0, 1.0]);
        let mut ys: Vec<i64> = m.positions().chunks_exact(3).filter(|p| p[0].is_finite()).map(|p| (f64::from(p[1]) * 1000.0).round() as i64).collect();
        ys.sort_unstable();
        ys.dedup();
        ys
    };
    assert_eq!(heights([0.0, 2.5]), [0, 1000, 2000]);
    assert_eq!(heights([0.0, 3.0]), [0, 1000, 2000, 3000]);
    // y = a + ⌊a⌋ は 0〜1 と 2〜3 と 4〜4.5
    let fill = Fill::of(&draw("y=a+floor(a)", 5.0, "", "", Some([0.0, 2.5]), [0.0, 1.0]));
    for (y, want) in [(0.5, true), (1.5, false), (2.5, true), (3.5, false), (4.2, true), (4.8, false)] {
        assert_eq!(fill.has(0.3, y), want, "y = a + ⌊a⌋ の (0.3, {y})");
    }
    // 段の無い同じ範囲は、全部つながる
    let fill = Fill::of(&draw("y=2a", 5.0, "", "", Some([0.0, 2.25]), [0.0, 1.0]));
    for (y, want) in [(0.5, true), (1.5, true), (3.5, true), (4.8, false)] {
        assert_eq!(fill.has(0.3, y), want, "y = 2a の (0.3, {y})");
    }
}

/// 座標の分母のすぐそばも塗る（y = a/x, 0 ≤ a ≤ 1 の x = 0.01・y = 3）
#[test]
fn swept_regions_reach_the_pole_of_a_coordinate() {
    let fill = Fill::of(&draw("y=a/x", 5.0, "", "", Some([0.0, 1.0]), [0.0, 1.0]));
    for (x, y, want) in [(0.01, 3.0, true), (-0.01, -3.0, true), (0.3, 3.0, true), (0.01, -3.0, false), (0.5, 3.0, false)] {
        assert_eq!(fill.has(x, y), want, "({x}, {y})");
    }
}

/// 投影は、縦の表示範囲の中の面だけ（x + y + z = 0, |z| ≤ 3 の影は |x + y| ≤ 3）
#[test]
fn projections_stop_at_the_vertical_range() {
    for (src, edge) in [("x+y+z=0", 3.0), ("x+y+2z=0", 6.0), ("x+y+z=1", 4.0)] {
        let fill = Fill::of(&draw(src, 3.0, "", "", None, [0.0, 1.0]));
        let most = fill.0.iter().flatten().map(|p| p[0] + p[1]).fold(f64::NEG_INFINITY, f64::max);
        assert!((most - f64::min(edge, 6.0)).abs() < 0.1 && most < edge + 1e-3, "{src}: x + y の最大 {most}、正しくは {edge}");
    }
}
