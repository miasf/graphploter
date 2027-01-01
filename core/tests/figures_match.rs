//! 図が式と合っているか（点検の道具 `examples/figure_check.rs` で見つけた形）。答えは手計算か、図と別の求め方で。
//! 正しい形と、少し変えて図が無い・違うはずの形を対にする

use graph_core::{definitions, mesh, plot};

type P = [f64; 3];

struct Figure {
    /// 線分（点は両端が同じ）
    lines: Vec<[P; 2]>,
    triangles: Vec<[P; 3]>,
}

fn draw(src: &str, half: f64, flat: bool) -> Figure {
    mesh::set_fixed_timing(true);
    definitions(src);
    let view = [-half, half, -half, half, -half, half];
    let m = plot(
        src, &view, 150, 80, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, flat, 1, false, 0,
    );
    let mut m = m.ok().expect("描けない");
    let o = m.origin();
    let list = |v: Vec<f32>| -> Vec<P> { v.chunks_exact(3).map(|p| [0, 1, 2].map(|k| f64::from(p[k]) + o[k])).collect() };
    let (pos, idx) = (list(m.positions()), m.indices());
    let triangles: Vec<[P; 3]> = idx.chunks_exact(3).map(|t| [0, 1, 2].map(|k| pos[t[k] as usize])).collect();
    let mut lines = Vec::new();
    let shown = if triangles.is_empty() { pos } else { Vec::new() };
    for run in [shown, list(m.take_extra())].iter().flat_map(|l| l.split(|p| p[0].is_nan())) {
        lines.extend(run.windows(2).map(|w| [w[0], w[1]]));
    }
    Figure { lines, triangles }
}

impl Figure {
    /// 点から線までの距離
    fn distance(&self, x: f64, y: f64) -> f64 {
        let to = |[a, b]: &[P; 2]| {
            let d = [b[0] - a[0], b[1] - a[1]];
            let l = d[0] * d[0] + d[1] * d[1];
            let s = if l > 0.0 { (((x - a[0]) * d[0] + (y - a[1]) * d[1]) / l).clamp(0.0, 1.0) } else { 0.0 };
            (x - a[0] - s * d[0]).hypot(y - a[1] - s * d[1])
        };
        self.lines.iter().map(to).fold(f64::INFINITY, f64::min)
    }

    /// 塗りの面積
    fn area(&self) -> f64 {
        self.triangles.iter().map(|[a, b, c]| 0.5 * ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])).abs()).sum()
    }

    /// 点だけの図の、点の並び（横の座標の順）
    fn points(&self) -> Vec<[f64; 2]> {
        assert!(self.lines.iter().all(|[a, b]| a == b), "点でない線がある");
        let mut out: Vec<[f64; 2]> = self.lines.iter().map(|l| [l[0][0], l[0][1]]).collect();
        out.sort_by(|a, b| a[0].total_cmp(&b[0]));
        out
    }
}

fn near(got: f64, want: f64, tol: f64, what: &str) {
    assert!((got - want).abs() <= tol, "{what}: {got} ≠ {want}");
}

/// 場合分けの跳びの両側は、線でつながない
#[test]
fn jumps_of_piecewise_functions_are_not_joined() {
    // (式, 表示範囲の半分, 跳びの所の x・y（値の無い真ん中）, 左の端, 右の端)
    for (src, half, gap, left, right) in [
        ("y= @cases(x^(2), x<1; 3-x)", 5.0, [1.0, 1.5], [1.0, 1.0], [1.0, 2.0]),
        ("y= @cases( abs(x), x<1; 4-x^(2))", 5.0, [1.0, 2.0], [1.0, 1.0], [1.0, 3.0]),
        ("y= @cases(x^(2), x<1; 3-x, x<2; x-4)", 5.0, [2.0, -0.5], [2.0, 1.0], [2.0, -2.0]),
        ("y= @cases( sin x, x< pi/2; cos x)", 5.0, [1.570796, 0.5], [1.570796, 1.0], [1.570796, 0.0]),
        ("x= @cases(y^(2), y<1; 3-y)", 5.0, [1.5, 1.0], [1.0, 1.0], [2.0, 1.0]),
        ("y= @cases(x^(2), x<1; 3-x), x>0", 5.0, [1.0, 1.5], [1.0, 1.0], [1.0, 2.0]),
        // 高さが表示範囲の 1/100 しかない、となり合う跳び
        ("y= @cases(1, 4<=x<=5; 0)", 50.0, [5.0, 0.5], [5.0, 1.0], [5.0, 0.0]),
        ("y=x- floor(x)", 40.0, [3.0, 0.5], [3.0, 1.0], [3.0, 0.0]),
    ] {
        let f = draw(src, half, true);
        let d = f.distance(gap[0], gap[1]);
        assert!(d > 0.2, "{src}: 跳びの真ん中 {gap:?} から線まで {d}");
        for end in [left, right] {
            assert!(f.distance(end[0], end[1]) < 2e-3 * half, "{src}: 端 {end:?} に届いていない");
        }
    }
}

/// 跳ばない所は、つないだまま（折れ目・急な坂・細い山）
#[test]
fn continuous_functions_stay_joined() {
    for (src, x, y) in [
        ("y= @cases(x^(2), x<1; 2x-1)", 1.0, 1.0),
        ("y= @cases(x^(2), x<1; 2-x)", 1.0, 1.0),
        ("y= abs(x-1)", 1.0, 0.0),
        // 幅 10⁻⁴ の坂の途中
        ("y= arctan (10000x)", 0.0, 0.0),
        // 幅 10⁻¹⁰ の高さ 1 の山（標本には乗らない）
        ("y=((1)/(1+10^(20)(x-0.234567)^(2)))", 0.234567, 1.0),
    ] {
        let d = draw(src, 5.0, true).distance(x, y);
        assert!(d < 1e-2, "{src}: ({x}, {y}) から線まで {d}");
    }
}

/// 指数関数・高い累乗の入った厳密な不等式。値の大きさが場所で何桁も違っても、小さい側を塗り落とさない
#[test]
fn strict_regions_keep_the_side_with_small_values() {
    let pi = std::f64::consts::PI;
    for (src, half, want) in [
        // 3^x = t とすると (t − 1)(t − 3) > 0、つまり x < 0 か x > 1
        ("9^(x)-4*3^(x)+3>0", 5.0, 90.0),
        ("9^(x)-4*3^(x)+3<0", 5.0, 10.0),
        ("9^(x)-4*3^(x)+3>=0", 5.0, 90.0),
        // x < 0 か x > 1 は ±50 でも同じ
        ("9^(x)-4*3^(x)+3>0", 50.0, 9900.0),
        // 半径 √(ln 5) の円板
        ("e^(x^(2)+y^(2))<5", 5.0, pi * 5f64.ln()),
        ("e^(x^(2)+y^(2))>5", 5.0, 100.0 - pi * 5f64.ln()),
        // 5^x < y（−5 ≤ x ≤ 1）: 30 − ∫ 5^x dx
        ("5^(x)<y", 5.0, 5.0 * 6.0 - (5.0 - 5f64.powi(-5)) / 5f64.ln()),
        // y < 10^x を ±50 で: 下半分 + ∫ 10^x dx（x < log₁₀ 50）+ 残りの帯
        ("10^(x)>y", 50.0, 5000.0 + 50.0 / 10f64.ln() + 50.0 * (50.0 - 50f64.log10())),
        // 比べる式（前から正しい）
        ("x^(2)+y^(2)<4", 5.0, 4.0 * pi),
        ("x>0", 5.0, 50.0),
    ] {
        let got = draw(src, half, true).area();
        near(got, want, 0.01 * want, src);
    }
}

/// 値があふれる遠く（e^{x²} は |x| > 26.6 で ∞）も、比べた結果は決まっている
#[test]
fn overflowing_values_are_still_compared() {
    // y < e^{x²}: 塗らないのは |x| < √(ln 50) で e^{x²} より上だけ
    let top = 50f64.ln().sqrt();
    let n = 2000;
    let simpson: f64 = (0..=n)
        .map(|k| {
            let x = top * f64::from(k) / f64::from(n);
            (50.0 - (x * x).exp()) * if k == 0 || k == n { 1.0 } else if k % 2 == 1 { 4.0 } else { 2.0 }
        })
        .sum::<f64>()
        * top
        / f64::from(n)
        / 3.0;
    near(draw("y<e^(x^(2))", 50.0, true).area(), 10_000.0 - 2.0 * simpson, 60.0, "y < e^{x²}");
    near(draw("y>e^(x^(2))", 50.0, true).area(), 2.0 * simpson, 60.0, "y > e^{x²}");
    // 極（1/x の x = 0）は、あふれではない
    near(draw("1/x>1", 5.0, true).area(), 10.0, 0.4, "1/x > 1");
}

/// 両側から折れて接する線（max の等式）
#[test]
fn creases_touching_zero_are_drawn() {
    let along = |src: &str, half: f64, at: &dyn Fn(f64) -> [f64; 2]| {
        let f = draw(src, half, true);
        let far = (0..=200).map(|k| at(f64::from(k) / 200.0)).map(|p| f.distance(p[0], p[1])).fold(0.0, f64::max);
        assert!(far < 0.01 * half, "{src}: 線の上の点から図まで {far}");
    };
    along("max (x-y,y-x)=0", 5.0, &|s| [9.0 * s - 4.5, 9.0 * s - 4.5]);
    along("min (x-y,y-x)=0", 5.0, &|s| [9.0 * s - 4.5, 9.0 * s - 4.5]);
    along("max (x-2y,2y-x)=0", 5.0, &|s| [9.0 * s - 4.5, 4.5 * s - 2.25]);
    along("max (x^(2)+y^(2)-4,4-x^(2)-y^(2))=0", 5.0, &|s| [2.0 * (6.283 * s).cos(), 2.0 * (6.283 * s).sin()]);
    // 3 本の半直線のうち、右上へ伸びる 1 本だけが接する（y = x, x ≥ 1）
    along("max (0,x,y,x+y-1)= max (2x-1,2y-1)", 3.0, &|s| [1.0 + 1.9 * s, 1.0 + 1.9 * s]);
    // 接していなければ、何も無い・2 本に分かれる
    assert!(draw("max (x-y,y-x)+0.01=0", 5.0, true).lines.is_empty());
    let two = draw("max (x-y,y-x)=0.5", 5.0, true);
    assert!(two.distance(1.0, 1.0) > 0.3 && two.distance(1.0, 1.5) < 0.01 && two.distance(1.5, 1.0) < 0.01);
}

/// 3D の同じ形（平面 x = y・x + y + z = 0）
#[test]
fn creased_planes_are_drawn_in_3d() {
    for (src, off) in [("max (x-y,y-x)=0", (|p: &P| p[0] - p[1]) as fn(&P) -> f64), ("max (x+y+z,-x-y-z)=0", |p: &P| p[0] + p[1] + p[2])] {
        let f = draw(src, 5.0, false);
        assert!(f.triangles.len() > 1000, "{src}: 三角形 {}", f.triangles.len());
        assert!(f.triangles.iter().flatten().all(|p| off(p).abs() < 0.02), "{src}: 平面から外れた頂点がある");
    }
    assert!(draw("max (x-y,y-x)+0.1=0", 5.0, false).triangles.is_empty());
}

/// 定義域の縁のそばを通る曲線（マスの角の 1 つに値が無い所）
#[test]
fn curves_beside_the_edge_of_the_domain_are_whole() {
    let on = |src: &str, at: &dyn Fn(f64) -> [f64; 2]| {
        let f = draw(src, 5.0, true);
        let far = (0..=300).map(|k| at(f64::from(k) / 300.0)).filter(|p| p[0].abs() < 4.9 && p[1].abs() < 4.9).map(|p| f.distance(p[0], p[1])).fold(0.0, f64::max);
        assert!(far < 0.02, "{src}: 曲線の上の点から図まで {far}");
        f
    };
    // 1 − r² = 0.01
    on("sqrt(1-x^(2)-y^(2))=0.1", &|s| [0.99f64.sqrt() * (6.283 * s).cos(), 0.99f64.sqrt() * (6.283 * s).sin()]);
    // 4 − r² = e⁻³
    let r = (4.0 - (-3f64).exp()).sqrt();
    on("ln (4-x^(2)-y^(2))=-3", &|s| [r * (6.283 * s).cos(), r * (6.283 * s).sin()]);
    // y = x² + 0.0025
    on("sqrt(y-x^(2))=0.05", &|s| [2.0 * s - 1.0, (2.0 * s - 1.0).powi(2) + 0.0025]);
    // xy = e⁻³
    on("ln x+ ln y=-3", &|s| [0.011 + 4.8 * s, (-3f64).exp() / (0.011 + 4.8 * s)]);
    // y = x − e⁻⁴
    on("ln (x-y)=-4", &|s| [9.0 * s - 4.5, 9.0 * s - 4.5 - (-4f64).exp()]);
    // 値の範囲の外の数には、点が無い
    for src in ["sqrt(1-x^(2)-y^(2))=-0.1", "sqrt(y-x^(2))=-0.05"] {
        assert!(draw(src, 5.0, true).lines.is_empty(), "{src}");
    }
}

/// 高い次数で触れながら横切る交点（3 重の根）は 1 点。余分な点も出さない
#[test]
fn crossings_of_high_contact_are_single_points() {
    for half in [5.0, 3.3, 0.05] {
        for src in ["y= sin x,y=x", "y= sinh x,y=x", "y= arctan x,y=x"] {
            let p = draw(src, half, true).points();
            assert!(p.len() == 1 && p[0][0].abs() < 1e-5 && p[0][1].abs() < 1e-5, "{src} ±{half}: {p:?}");
        }
    }
    // tan x = x の根 0・±4.493409…
    let p = draw("y= tan x,y=x", 5.0, true).points();
    assert!(p.len() == 3 && p[1][0].abs() < 1e-5, "{p:?}");
    near(p[2][0], 4.493_409_457_9, 1e-5, "tan x = x");
    // 原点から外れた 3 重の根
    let p = draw("y=(x-1)^(3)+2x,y=2x", 5.0, true).points();
    assert!(p.len() == 1 && (p[0][0] - 1.0).abs() < 1e-3 && (p[0][1] - 2.0).abs() < 2e-3, "{p:?}");
    // ふつうの交点・偶数の次数で接する点・わずかに離れた 2 本
    assert_eq!(draw("y= sin x,y=x/2", 5.0, true).points().len(), 3);
    assert_eq!(draw("y=x^(2),y=0", 5.0, true).points().len(), 1);
    assert_eq!(draw("y= cos x,y=1", 5.0, true).points().len(), 1);
    assert_eq!(draw("y=x^(2)+0.00001,y=0", 5.0, true).points().len(), 0);
    // x − sin x = −0.001 の根は 1 つ（x³/6 ≈ −0.001、x ≈ −0.1818）
    let p = draw("y= sin x,y=x+0.001", 5.0, true).points();
    assert!(p.len() == 1, "{p:?}");
    near(p[0][0], -0.1818, 2e-3, "sin x = x + 0.001");
}

/// 通分した分母が高い累乗の式（球面反転）。分母の小さい、原点の近くの面も残る
#[test]
fn surfaces_near_a_high_power_of_the_denominator_are_kept() {
    // トーラス（中心 (1, 0, 0)、半径 2 と 1/2）の反転: 反転すると元のトーラスに戻る点だけでできている
    let p = "((x)/(x^(2)+y^(2)+z^(2)))-1";
    let (q, r) = ("((y)/(x^(2)+y^(2)+z^(2)))", "((z)/(x^(2)+y^(2)+z^(2)))");
    let f = draw(&format!("(({p})^(2)+{q}^(2)+{r}^(2)+((15)/(4)))^(2)=16(({p})^(2)+{q}^(2))"), 2.0, false);
    let all: Vec<&P> = f.triangles.iter().flatten().collect();
    for v in &all {
        let s = v.iter().map(|c| c * c).sum::<f64>();
        let w = [v[0] / s - 1.0, v[1] / s, v[2] / s];
        let tube = (w[0].hypot(w[1]) - 2.0).hypot(w[2]);
        assert!((tube - 0.5).abs() < 0.15, "{v:?}: 管の半径 {tube}");
    }
    // 元のトーラスの x = 3.5 の点の行き先 (2/7, 0, 0) と、x = 2.5 の行き先 (2/5, 0, 0)
    for x in [2.0 / 7.0, 0.4] {
        let d = all.iter().map(|v| (v[0] - x).hypot(v[1]).hypot(v[2])).fold(f64::INFINITY, f64::min);
        assert!(d < 0.03, "({x}, 0, 0) から面まで {d}");
    }
    // 球面 (x − 3)² + y² + z² = 1 の反転は、球面 |p − 3/8| = 1/8。ほかの所には面が無い
    let f = draw(&format!("(({p})-2)^(2)+{q}^(2)+{r}^(2)=1"), 1.0, false);
    assert!(!f.triangles.is_empty());
    for v in f.triangles.iter().flatten() {
        near((v[0] - 0.375).hypot(v[1]).hypot(v[2]), 0.125, 4e-3, "反転した球面の半径");
    }
}

/// 範囲の端で値が何桁も大きくなる 2 本の曲線を、「同じ曲線」と言わない
#[test]
fn different_curves_are_not_called_the_same() {
    // e^x = x² の根は 1 つ（x ≈ −0.703467）。e^x = 3x − 1 には根が無い（e^x − 3x の最小は 3 − 3 ln 3 ≈ −0.296 > −1）
    for half in [5.0, 50.0, 200.0] {
        let p = draw("y=e^(x),y=x^(2)", half, true).points();
        assert!(p.len() == 1, "±{half}: {p:?}");
        near(p[0][0], -0.703_467, 1e-4, "e^x = x²");
        assert_eq!(draw("y=e^(x),y=3x-1", half, true).points().len(), 0, "±{half}");
        // e^x = 3x の根は 2 つ
        let p = draw("y=e^(x),y=3x", half, true).points();
        assert!(p.len() == 2, "±{half}: {p:?}");
        near(p[0][0], 0.619_061, 1e-4, "e^x = 3x");
        near(p[1][0], 1.512_135, 1e-4, "e^x = 3x");
    }
    // 本当に同じ曲線
    for src in ["y=e^(x),2y=2e^(x)", "x^(2)+y^(2)=4,3x^(2)+3y^(2)=12", "y=e^(x), ln y=x"] {
        let f = draw(src, 3.0, true);
        assert!(f.lines.len() > 50, "{src}: 線分 {}", f.lines.len());
    }
}

/// 極のある曲線との交点。極のすぐそばの交点も抜けない
#[test]
fn crossings_beside_poles_are_found() {
    // tan x = ln x（0 < x < 50）: 1 周期に 1 つずつ、x ≈ 4.0955 から 48.4425 まで 15 個
    let p = draw("y= tan x,y= ln x", 50.0, true).points();
    assert!(p.len() == 15, "{} 個: {p:?}", p.len());
    assert!(p.iter().all(|q| (q[0].tan() - q[0].ln()).abs() < 1e-2), "{p:?}");
    // 小さい円と、原点を通る直線（y = 2.7x）: (±√(0.5/8.29), ±2.7√(0.5/8.29))
    let p = draw("x^(2)+y^(2)=0.5,y/x=2.7", 50.0, true).points();
    let x = (0.5f64 / 8.29).sqrt();
    assert!(p.len() == 2, "{p:?}");
    near(p[1][0], x, 1e-4, "円と直線");
    near(p[1][1], 2.7 * x, 1e-4, "円と直線");
}

/// 定義域の端の値が、丸めの許しに入ったすぐ外の点とつながらない
#[test]
fn closed_ends_of_the_domain_have_no_stray_line() {
    // x = 0 では −2。⌊x⌋ は x < 0 で −1 なので、外へ出ると −3 に跳ぶ
    let f = draw("y= sqrt(x)-2-(floor(x))^(2)", 5.0, true);
    assert!(f.distance(0.0, -2.0) < 1e-2 && f.distance(0.0, -2.5) > 0.3, "{}", f.distance(0.0, -2.5));
    // ln x は、どこまでも下へ伸びる
    assert!(draw("y= ln x", 50.0, true).distance(0.0, -45.0) < 0.05);
}

/// 一部だけ重なる 2 本の曲線は、重なる部分を線で描く
#[test]
fn partly_shared_curves_are_drawn_as_lines() {
    for (src, on, off) in [
        ("y= abs(x),y=x", [[0.0, 0.0], [1.0, 1.0], [4.5, 4.5]], [[-1.0, 1.0], [-1.0, -1.0]]),
        ("y= min (2.7,x),y= max (x,2)", [[2.0, 2.0], [2.3, 2.3], [2.7, 2.7]], [[1.5, 1.75], [3.5, 3.2]]),
        ("y= abs(x-1)+ abs(x+1),y=2", [[-1.0, 2.0], [0.0, 2.0], [1.0, 2.0]], [[-1.5, 2.3], [1.5, 2.3]]),
        ("x(y-1)=0,x(y+1)=0", [[0.0, -4.0], [0.0, 0.0], [0.0, 4.0]], [[2.0, 1.0], [2.0, -1.0]]),
    ] {
        let f = draw(src, 5.0, true);
        for p in on {
            assert!(f.distance(p[0], p[1]) < 0.01, "{src}: {p:?} に線が無い（{}）", f.distance(p[0], p[1]));
        }
        for p in off {
            assert!(f.distance(p[0], p[1]) > 0.2, "{src}: {p:?} に余分な線");
        }
    }
    // 重なりと、離れた交点: y = |x| と、x ≤ 1 で x・x > 1 で 2 − x
    let f = draw("y= abs(x),y= min (x,2-x)", 5.0, true);
    assert!(f.distance(0.5, 0.5) < 0.01 && f.distance(1.5, 1.5) > 0.3 && f.distance(1.5, 0.5) > 0.3);
    // 近づくだけ・触れるだけの 2 本は、点のまま
    for (src, n) in [("y= abs(x),y=x+0.001", 1), ("y= cos x,y=1-x^(2)/2", 1), ("y= abs(x),y=x^(2)", 3), ("y=x^(4),y=0", 1)] {
        assert_eq!(draw(src, 5.0, true).points().len(), n, "{src}");
    }
}

/// 因数に分かれる式（2 本以上の曲線の和）との交点は、全部の因数から出る
#[test]
fn crossings_come_from_every_factor() {
    // 多項式でない式（代数で解く道に入らない）で: y = sin x か y = −x と、y = 1/2
    let p = draw("(y- sin x)(y+x)=0,y=0.5", 5.0, true).points();
    let pi = std::f64::consts::PI;
    let want = [5.0 * pi / 6.0 - 2.0 * pi, -0.5, pi / 6.0, 5.0 * pi / 6.0];
    assert_eq!(p.len(), want.len(), "{p:?}");
    for (q, x) in p.iter().zip(want) {
        near(q[0], x, 1e-4, "y = 1/2 との交点");
    }
    // 順番を入れ替えても、因数の順を変えても同じ
    for src in ["y=0.5,(y- sin x)(y+x)=0", "(y+x)(y- sin x)=0,y=0.5"] {
        assert_eq!(draw(src, 5.0, true).points().len(), p.len(), "{src}");
    }
    // 3 つの因数と円（x = 0 は接しない 2 点、y = e^x・y = −e^x は 2 点ずつ）
    let p = draw("x(y-e^(x))(y+e^(x))=0,x^(2)+y^(2)=4", 5.0, true).points();
    assert_eq!(p.len(), 6, "{p:?}");
}

/// 段の端まで線が届き、段の端のそばの交点も抜けない
#[test]
fn steps_reach_their_ends() {
    // tan x = ⌊x⌋ の |x| < 30 の根。区間 [n, n + 1) ごとに、tan x = n の根が入るかを数える
    let mut want: Vec<f64> = Vec::new();
    // （y = −30 は表示範囲の縁なので除く）
    for n in -29..30 {
        let n = f64::from(n);
        for k in -11..=11 {
            let x = n.atan() + f64::from(k) * std::f64::consts::PI;
            if x >= n && x < n + 1.0 {
                want.push(x);
            }
        }
    }
    want.sort_by(f64::total_cmp);
    for src in ["y= tan x,y=floor(x)", "y=floor(x),y= tan x"] {
        let p = draw(src, 30.0, true).points();
        assert_eq!(p.len(), want.len(), "{src}: {p:?}\n{want:?}");
        for (q, x) in p.iter().zip(&want) {
            near(q[0], *x, 1e-3, src);
        }
    }
    // y = ⌊x⌋ を陰関数で書いた線の、段 1 ≤ x < 2 の両端
    let f = draw("floor(x)-y=0", 30.0, true);
    for x in [1.02, 1.5, 1.98] {
        assert!(f.distance(x, 1.0) < 0.03, "x = {x}: {}", f.distance(x, 1.0));
    }
    assert!(f.distance(2.0, 1.5) > 0.4);
}

/// 整数ごとの段と直線 y = x: 表示範囲の縁の整数も落とさない
#[test]
fn every_integer_step_meets_the_diagonal() {
    for src in ["y=x,y=floor(x)", "y=floor(x),y=x", "y=x,y=round(x)"] {
        let p = draw(src, 4.5, true).points();
        assert_eq!(p.len(), 9, "{src}: {p:?}");
        assert!(p.iter().all(|q| (q[0] - q[0].round()).abs() < 1e-5), "{src}: {p:?}");
    }
    assert_eq!(draw("y=x,y=floor(x)", 5.0, true).points().len(), 11);
}

/// 値が跳ぶ式との交点は、跳びの所の値まで見て決める
#[test]
fn crossings_at_jumps_use_the_value_there() {
    for half in [5.0, 10.0, 11.0] {
        for (src, want) in [
            // x/2 − 2 = n, n ≤ x < n + 1 の解は n = −4 だけ。(−2, −3) は段の開いた端、(−3, −3.5) は段の間
            ("y=0.5x-2,y=floor(x)", vec![[-4.0, -4.0]]),
            ("y=floor(x),y=0.5x-2", vec![[-4.0, -4.0]]),
            ("y=0.5x-2.3,y=floor(x)", vec![[-3.4, -4.0]]),
            ("y=floor(x),y=1-x", vec![]),
            ("y= sign (x),y=x/3", vec![[-3.0, -1.0], [0.0, 0.0], [3.0, 1.0]]),
            // x = 1 で 1 から 2 へ跳ぶ（1 では 2）: 高さ 1.5 は右の枝の x = 1.5 と左の枝の −√1.5、高さ 1 は −1 と 2
            ("y= sign (x),y=0", vec![[0.0, 0.0]]),
            // x²/4 = n: x = 2 では ⌊2⌋ = 2 ≠ 1
            ("y=x^(2)/4,y=floor(x)", vec![[0.0, 0.0], [8f64.sqrt(), 2.0], [12f64.sqrt(), 3.0], [4.0, 4.0]]),
            ("y= @cases(x^(2), x<1; 3-x),y=1.5", vec![[-(1.5f64.sqrt()), 1.5], [1.5, 1.5]]),
            ("y= @cases(x^(2), x<1; 3-x),y=1", vec![[-1.0, 1.0], [2.0, 1.0]]),
            ("y= @cases(x^(2), x<1; 3-x),y=2", vec![[-(2f64.sqrt()), 2.0], [1.0, 2.0]]),
        ] {
            let p = draw(src, half, true).points();
            assert_eq!(p.len(), want.len(), "{src} ±{half}: {p:?}");
            for (q, w) in p.iter().zip(&want) {
                assert!((q[0] - w[0]).hypot(q[1] - w[1]) < 1e-3, "{src} ±{half}: {q:?} ≠ {w:?}");
            }
        }
    }
}
