//! 描いた図が式と合っているか（検算 qa8）。`core/scripts/figure_check.py` が見つけた間違いの根ごとのテスト。
//! 答えは手計算。正しい図と、少しだけ違う式（端の開閉・係数・1 だけずれた数）を対にする

#[path = "common/sets.rs"]
mod sets;

use sets::{Sets, Shape};

fn points(row: &str) -> Vec<(f64, f64)> {
    let g = Sets::new().shape(row);
    assert_eq!(g.solid, 0.0, "{row}: 線がある");
    g.points.iter().map(|p| (p[0], p[1])).collect()
}

/// 連立の点が、順によらず `want` と同じか
#[track_caller]
fn at(row: &str, want: &[(f64, f64)]) {
    let got = points(row);
    let near = |a: &(f64, f64), b: &(f64, f64)| (a.0 - b.0).hypot(a.1 - b.1) < 1e-4;
    assert!(got.len() == want.len() && want.iter().all(|w| got.iter().any(|g| near(g, w))), "{row}: {got:?}、手計算は {want:?}");
}

#[track_caller]
fn close(what: &str, got: f64, want: f64, rate: f64) {
    assert!((got - want).abs() <= rate * want.abs().max(1.0), "{what}: {got}、手計算は {want}");
}

/// 横の範囲 [a, b] に入る、折れ線の線分（`y` の跳びをつなぐ斜めの線を探す）
fn steepest(row: &str) -> f64 {
    let m = Sets::new().mesh(row);
    let p = m.positions();
    p.chunks_exact(3).zip(p.chunks_exact(3).skip(1)).map(|(a, b)| f64::from((b[1] - a[1]).abs())).filter(|d| d.is_finite()).fold(0.0, f64::max)
}

// ---- 場合分けの跳び ----

/// 切れ目の両側で傾きの符号が違うと、右の側の点が左の線に差し込まれ、跳びが斜めの線でつながっていた
#[test]
fn pieces_are_not_joined_across_a_jump() {
    for row in [
        "y=@cases(x*sin(2*x),x<-1;x^3/8,x>=-1)",
        "y=@cases(x*sin(2*x),x<=-1;x^3/8,x>-1)",
        "y=@cases(x+3,x<1;2-x,x>=1)",
        "y=@cases(-x,x<0;x-2,x>=0)",
        "y=@cases(1/(x-3),x<-1;x^2,x>=-1)",
        "y=@cases(cosh(x/2),x<-1;x/2,x>=-1)",
    ] {
        assert!(steepest(row) < 0.3, "{row}: 跳びをつなぐ線分がある（高さの差 {}）", steepest(row));
    }
    // つながっている折れ目（跳びでない）は、つながったまま
    let g = Sets::new().shape("y=@cases(-x,x<0;x,x>=0)");
    assert_eq!((g.holes.len(), g.ends.len()), (0, 2));
    close("|x| の長さ", g.solid, 10.0 * 2f64.sqrt(), 1e-4);
    // 細い山は、今までどおり足す
    let g = Sets::new().shape("y=1/(1+10^20*(x-0.234567)^2)");
    assert!(g.solid > 11.9, "細い山が無い: {}", g.solid);
}

// ---- 連立: 同じ曲線・一部だけ同じ曲線 ----

#[test]
fn different_curves_are_not_the_same() {
    // 分母 x + y の零点が格子に乗ると、別の曲線を「同じ曲線」と言っていた
    let two = Sets::new().shape("x^2-2*y^2=1,(x^2-y)/(x+y)=1");
    assert!(!two.kind.contains("同じ曲線") && two.solid == 0.0 && two.points.len() == 2, "{two:?}");
    let one = points("x*y=-2,(x^2-y)/(x+y)=3.5");
    assert_eq!(one.len(), 1);
    assert!((one[0].0 * one[0].1 + 2.0).abs() < 1e-3);
    // 本当に同じ曲線
    for row in ["x^2+y^2=4,2*x^2+2*y^2=8", "x/(x^2+y^2)=1,x^2+y^2=x", "x^2=y^2,x+y=0"] {
        assert!(Sets::new().shape(row).kind.contains("2 本の式が同じ曲線"), "{row}");
    }
}

#[test]
fn partly_shared_curves() {
    let r2 = 2f64.sqrt();
    let part = |row: &str| -> Shape {
        let g = Sets::new().shape(row);
        assert!(g.kind.contains("一部で同じ曲線"), "{row}: {}", g.kind);
        g
    };
    close("|x| = x", part("y=abs(x),y=x").solid, 5.0 * r2, 1e-3);
    close("√(x²) = −x", part("y=sqrt(x^2),y=-x").solid, 5.0 * r2, 1e-3);
    close("⌊x⌋ = 1", part("y=floor(x),y=1").solid, 1.0, 1e-3);
    close("max(x, 1) = 1", part("y=max(x,1),y=1").solid, 6.0, 1e-3);
    close("|x − 1| + |x + 1| = 2", part("y=abs(x-1)+abs(x+1),y=2").solid, 2.0, 1e-3);
    close("場合分け", part("y=@cases(x,x<0;0,x>=0),y=0").solid, 5.0, 1e-3);
    close("ひし形の辺", part("abs(x)+abs(y)=1,x+y=1").solid, r2, 1e-3);
    close("積の共通の因数", part("(x-y)(x^2+y^2-1)=0,(x-y)(x+y-1)=0").solid, 10.0 * r2, 1e-3);
    // 重なる所のほかに、離れた点も
    assert_eq!(Sets::new().shape("(x-y)(x^2+y^2-1)=0,(x-y)(x+y-1)=0").points.len(), 2);
    // 少しずらすと、点だけ・何も無い
    at("y=abs(x),y=x+1", &[(-0.5, 0.5)]);
    at("y=floor(x),y=1.5", &[]);
    at("y=max(x,1),y=0.5", &[]);
    at("y=abs(x-1)+abs(x+1),y=4", &[(-2.0, 4.0), (2.0, 4.0)]);
    // 高い次数で接するだけの所は、重なりではない
    at("y=x^20,y=0", &[(0.0, 0.0)]);
    at("y=x^10,y=0", &[(0.0, 0.0)]);
    // 集合で書いても同じ
    close("集合", Sets::new().shape("⦃(x,y)∣y=abs(x)∧y=x⦄").solid / (5.0 * r2), 1.0, 0.05);
    // 条件で切る（等号の有無は長さに出ない）
    close("切り取り", Sets::new().shape("y=abs(x),y=x,x<=2").solid, 2.0 * r2, 1e-3);
}

// ---- 連立の点: 値を取らない点・定義域の端の点 ----

/// 積の等式の 2 つ目以降の因数との交点（線をつなぐ区切りが 1 つ多く、線分の読みがずれて、種が全部捨てられていた）
#[test]
fn points_on_every_factor() {
    let e = std::f64::consts::E;
    at("(x-1)(y-e^x)=0,y=2", &[(1.0, 2.0), (2f64.ln(), 2.0)]);
    at("(y-e^x)(x-1)=0,y=2", &[(1.0, 2.0), (2f64.ln(), 2.0)]);
    at("(x-1)(y-e^x)=0,y=e", &[(1.0, e)]);
    at("(x-1)(x+2)(y-e^x)=0,y=2", &[(1.0, 2.0), (-2.0, 2.0), (2f64.ln(), 2.0)]);
    at("(x-1)(y-e^x)=0,y=-1", &[(1.0, -1.0)]);
    // ほかの因数の段差・極のそば
    at("(x-4)(floor(x)+y-2.5)=0,x y=1", &[(4.0, 0.25), (0.4, 2.5), (2.0, 0.5)]);
    at("(x-2)(1/y+3)=0,y=x^2-4+1/100", &[(2.0, 0.01), ((4.0f64 - 0.01 - 1.0 / 3.0).sqrt(), -1.0 / 3.0), (-(4.0f64 - 0.01 - 1.0 / 3.0).sqrt(), -1.0 / 3.0)]);
}

#[test]
fn points_at_jumps_and_holes() {
    // ⌊x⌋ = 1 の枝の右の端 (2, 2) は、極限だけ（⌊2⌋ + 2 = 4）
    at("floor(x)+y=3,x^2+(y-1/2)^2=25/4", &[(0.0, 3.0), (6f64.sqrt(), 1.0)]);
    at("y=floor(x),y=3-x", &[]);
    at("y=floor(x),y=2-x", &[(1.0, 1.0)]);
    at("y=ceil(x),y=3-x", &[]);
    at("y=ceil(x),y=2-x", &[(1.0, 1.0)]);
    at("y=sign(x),y=x+1", &[(-2.0, -1.0)]);
    at("y=sign(x),y=x", &[(-1.0, -1.0), (0.0, 0.0), (1.0, 1.0)]);
    at("y=@cases(x,x<=1;3,x>1),y=2-x", &[(1.0, 1.0)]);
    at("y=@cases(x,x<1;3,x>=1),y=2-x", &[]);
    // 段差の線 y = −3（−2 ≤ x < −1）の上で、もう 1 本が y にもよる
    at("3*floor(x)-y=floor(y),x+y=-4.2", &[(-1.2, -3.0)]);
    at("3*floor(x)-y=floor(y),x=-1.02", &[(-1.02, -3.0)]);
    at("3*floor(x)-y=floor(y),x=-0.98", &[]);
    at("y+floor(y)=2,y=x^2", &[(-1.0, 1.0), (1.0, 1.0)]);
    at("y+floor(y)=3,y=x^2", &[]);
    // 0/0 の点
    at("x*y/(x^2+y^2)=0,y=x^2", &[]);
    at("x*y/(x^2+y^2)=0,y=x^2-1", &[(-1.0, 0.0), (0.0, -1.0), (1.0, 0.0)]);
    at("y=sin(x)/x,y=1-x^2", &[]);
    at("y=abs(x)/x,x^2+y^2=1", &[]);
    at("y=abs(x)/x,x^2+y^2=2", &[(-1.0, -1.0), (1.0, 1.0)]);
}

/// 分数の式の零点が、極のすぐそばにあるとき（3y = x² − 2x の、x + y = −0.013 の点）
#[test]
fn points_next_to_a_pole() {
    let got = points("(x^2-y)/(x+y)=2,y=0.945");
    // 3y = x² − 2x、y = 0.945 → x = 1 ± √(1 + 2.835)
    let r = 3.835f64.sqrt();
    assert!(got.len() == 2 && got.iter().all(|p| [1.0 - r, 1.0 + r].iter().any(|x| (p.0 - x).abs() < 1e-4)), "{got:?}");
    // y = 1 では、x = −1 は 0/0
    at("(x^2-y)/(x+y)=2,y=1", &[(3.0, 1.0)]);
    at("tan(x)=y,y=x/2+10", &points("sin(x)=y cos(x),y=x/2+10"));
}

/// 期待: (0, 0)。実際: 無い。見込み: 葉形線が自分と交わる点で、段差の線の閉じた端。どちらの式の勾配からも寄せられない
#[test]
#[ignore = "自分と交わる点が、段差の線の端に乗る連立"]
fn a_double_point_on_the_end_of_a_step() {
    at("x^3+y^3=x*y,2*floor(x)-y=floor(y)", &[(0.0, 0.0)]);
}

#[test]
fn points_at_the_edge_of_the_domain() {
    at("y=sqrt(x),y=x", &[(0.0, 0.0), (1.0, 1.0)]);
    at("y=sqrt(x),y=x^2", &[(0.0, 0.0), (1.0, 1.0)]);
    at("y=sqrt(x),y=x+1", &[]);
    at("y=x^(1/2),y=2x", &[(0.0, 0.0), (0.25, 0.5)]);
    at("y=sqrt(x-1),y=x-1", &[(1.0, 0.0), (2.0, 1.0)]);
    at("y=sqrt(4-x^2),y=0", &[(-2.0, 0.0), (2.0, 0.0)]);
    at("y=sqrt(4-x^2),y=x-2", &[(2.0, 0.0)]);
    at("y=sqrt(4-x^2),y=x-3", &[]);
    at("y=sqrt(4-x^2),y=(x+2)/2", &[(-2.0, 0.0), (1.2, 1.6)]);
    at("sqrt(1-x^2-y^2)=0,y=x", &[(-0.5f64.sqrt(), -0.5f64.sqrt()), (0.5f64.sqrt(), 0.5f64.sqrt())]);
    let q = std::f64::consts::FRAC_PI_2;
    at("y=arcsin(x),y=pi x/2", &[(-1.0, -q), (0.0, 0.0), (1.0, q)]);
    at("y=@cases(x+1,x>=0),y=1-x", &[(0.0, 1.0)]);
    at("y=@cases(x+1,x>0),y=1-x", &[]);
    // ln の端には値が無い
    at("y=x ln(x),y=0", &[(1.0, 0.0)]);
    // 名前を替えた集合でも同じ
    at("⦃(a,b)∣b=sqrt(a)∧b=a⦄", &[(0.0, 0.0), (1.0, 1.0)]);
    // 3 本の空間の点
    let g = Sets::new().solid().shape("z=sqrt(x),y=x,z=x");
    assert_eq!(g.points.len(), 2, "{:?}", g.points);
}

// ---- 陰関数の曲線 ----

#[test]
fn curves_through_removable_points() {
    // 0/0 の点 (0, 0)・(−1, 1) のマスで、線が 1 マスずつ切れていた。通分した曲線と同じ長さ
    let len = |row: &str| Sets::new().shape(row).solid;
    let parabola = len("y=(x^2-x)/2");
    // 陽関数の長さは窓の外の分も入るので、同じ陰関数で比べる
    let same = len("x^2-y=x+y");
    assert!(parabola > same);
    close("(x² − y)/(x + y) = 1", len("(x^2-y)/(x+y)=1"), same, 1e-3);
    close("移項", len("(x^2-y)/(x+y)-1=0"), same, 1e-3);
    close("x/(x² + y²) = 1/4", len("x/(x^2+y^2)=1/4"), 4.0 * std::f64::consts::PI, 1e-3);
    close("y/x = 1", len("y/x=1"), 10.0 * 2f64.sqrt(), 1e-3);
    // 分母が 0 になる直線は、解ではない
    close("(x² − y²)/(x − y) = 2", len("(x^2-y^2)/(x-y)=2"), 8.0 * 2f64.sqrt(), 0.02);
    // 接する直線は、点の並びでなく線
    let g = Sets::new().shape("sin(x)^2+sin(y)^2=2 sin(x) sin(y)");
    assert!(g.points.len() < 4 && g.solid > 40.0, "点 {} 個・長さ {}", g.points.len(), g.solid);
}

#[test]
fn curves_on_the_edge_of_the_domain() {
    // √x = x は、直線 x = 0 と x = 1
    close("√x = x", Sets::new().shape("sqrt(x)=x").solid, 20.0, 1e-3);
    // 接する: x = 1/4 だけ
    assert!(Sets::new().shape("sqrt(x)=x+1/4").ends.iter().all(|p| (p[0] - 0.25).abs() < 1e-3));
    assert!(Sets::new().shape("sqrt(x)=x+1").is_empty());
    // 根号の中が 0 になるだけで端でない所（|x|^(1/3) の x = 0・√((x−1)²+y²) の (1, 0)）に、線や点を足さない
    let g = Sets::new().shape("abs(x)^(1/3)+abs(y)^(1/3)=1");
    close("星の形の長さ（12∫√(t⁴ + (1 − t)⁴) dt）", g.solid, 7.2080, 1e-3);
    assert!(g.points.is_empty(), "{:?}", g.points);
    assert!(Sets::new().shape("sqrt((x-1)^2+y^2)+2 sqrt((x+1)^2+y^2)=4").points.is_empty());
    // 空間の線も端まで: z = √x, y = x は原点から
    let g = Sets::new().solid().shape("z=sqrt(x),y=x");
    assert!(g.ends.iter().any(|p| p.iter().all(|c| c.abs() < 1e-3)), "原点まで届かない: {:?}", g.ends);
    let g = Sets::new().solid().shape("z=sqrt(4-x^2-y^2),y=x");
    close("半円", g.solid, 2.0 * std::f64::consts::PI, 2e-3);
}

/// 段差の線の上だけの解は、段差の飛ぶ所まで続く（前は半マス足りなかった）
#[test]
fn steps_reach_the_next_jump() {
    // y = 3k/2 が整数になる k = −2, 0, 2 の、長さ 1 の線分 3 本
    let g = Sets::new().shape("3*floor(x)-y=floor(y)");
    let right = g.ends.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max);
    close("右の端", right, 3.0, 1e-4);
    assert_eq!(g.ends.len(), 6, "{:?}", g.ends);
}

// ---- 領域の塗り ----

#[test]
fn fills_next_to_poles_and_steps() {
    let area = |row: &str| Sets::new().shape(row).area;
    // 1/x + 1/y < 0 は、xy と x + y の符号が違う所: 第 2・第 4 象限の半分ずつ（25）と、第 3 象限（25）
    close("1/x + 1/y < 0", area("1/x+1/y<0"), 50.0, 2e-3);
    // 2 本目の条件にしても、極の所の境目は同じ（前は 1 マスほどずれた）
    close("2 本目の極", area("x<0,1/x+1/y<0"), 37.5, 2e-3);
    close("2 本目の極（順を入れ替え）", area("1/x+1/y<0,x<0"), 37.5, 2e-3);
    close("2 本目の段差", area("y>-4,floor(x)+y>-3.5"), 72.0, 2e-3);
    // y → 0⁻ で境目の値が 0 に近づいてから飛ぶ段差
    close("⌊x⌋ − y > ⌊y⌋", area("floor(x)-y>floor(y)"), 50.0, 1e-3);
    close("⌊x⌋ − y < ⌊y⌋", area("floor(x)-y<floor(y)"), 50.0, 1e-3);
}

/// 格子点が極にほぼ乗る窓（縦が 0〜2π の 2/cos θ）で、「<」の領域が全部消えていた。極座標の r < 2/cos θ も同じ
#[test]
fn a_grid_point_on_a_pole_does_not_empty_the_region() {
    use graph_core::{coord_system, definitions, mesh, plot};
    let tau = std::f64::consts::TAU;
    let area = |row: &str, polar: bool| {
        mesh::set_fixed_timing(true);
        definitions("");
        if polar {
            coord_system("(x cos(y), x sin(y), z)", "r,theta,z");
        }
        let m = plot(
            row, &[0.0, 7.2, 0.0, tau, -5.0, 5.0], 150, 80, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false,
            true, 1, false, 0,
        )
        .unwrap_or_else(|_| panic!("{row} が描けない"));
        let (mut m, idx) = (m, Vec::<u32>::new());
        let idx = if idx.is_empty() { m.indices() } else { idx };
        let p = if polar { m.take_target() } else { m.positions() };
        let at = |i: u32| [f64::from(p[3 * i as usize]), f64::from(p[3 * i as usize + 1])];
        idx.chunks_exact(3).map(|t| (at(t[0]), at(t[1]), at(t[2]))).map(|(a, b, c)| 0.5 * ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])).abs()).sum::<f64>()
    };
    // cos y > 0 の幅 π の帯で、x は 0 から min(7.2, 2/cos y) まで: 2∫min(7.2, 2 sec y) dy（y = 0〜π/2）
    let c = (2.0f64 / 7.2).acos();
    let want = 2.0 * (2.0 * (1.0 / c.cos() + c.tan()).ln() + 7.2 * (tau / 4.0 - c));
    close("x < 2/cos y", area("x<2/cos(y)", false), want, 3e-3);
    close("x ≤ 2/cos y", area("x<=2/cos(y)", false), want, 3e-3);
    close("x > 2/cos y", area("x>2/cos(y)", false), 7.2 * tau - want, 3e-3);
    // 円板 r < 7.2 の、0 < x < 2 の部分
    let half = 2.0 * (0.5 * 2.0 * (7.2f64 * 7.2 - 4.0).sqrt() + 0.5 * 7.2 * 7.2 * (2.0f64 / 7.2).asin());
    close("r < 2/cos θ", area("r<2/cos(theta)", true), half, 3e-3);
}

// ---- まだ直せていないもの ----

/// 期待: 原点から（s = 0）まで続く線。実際: s は z = s²/4 を解いた ±2√z の 2 本になり、z < 0.053 の所が欠ける（格子の 1 マスで s が 0.7 動く）。
/// 見込み: 3 つの座標が全部 s の式で書けているときは、s を消さずに媒介変数の曲線として読めばよい（logic.rs の `exists_clause` の代入の前）
#[test]
#[ignore = "∃s で書いた空間曲線の、z = s² の頂点のそばが欠ける"]
fn a_space_curve_written_with_exists_reaches_its_turning_point() {
    let g = Sets::new().solid().shape("⦃(x,y,z)∣@exists(s,-2,0) (x=sin(2*s)∧y=sin(s)∧z=s^2/4)⦄");
    assert!(g.ends.iter().any(|p| p.iter().all(|c| c.abs() < 1e-2)), "{:?}", g.ends);
}

/// 期待: 半平面 x = z ≥ 0。実際: 直線 x = z = 0 だけ。見込み: 3D の連立は、2D の `attained::overlaps` にあたる「一部だけ同じ面」を調べていない
#[test]
#[ignore = "空間の 2 本の等式が、一部だけ同じ面になる連立"]
fn partly_shared_surfaces() {
    let g = Sets::new().solid().shape("z=abs(x),z=x");
    close("半平面", g.area, 5.0 * 2f64.sqrt() * 10.0, 1e-2);
}

/// 期待: 円柱と曲面の線が (±2, 0, 0) を通ってつながる。実際: z < 0.05 が欠ける。見込み: 端 4 − x² = 0 と円柱が接していて、`attained::tails` の
/// ニュートン法が決まらない
#[test]
#[ignore = "定義域の端と面が接する所で終わる空間の線"]
fn a_space_curve_tangent_to_the_edge_of_the_domain() {
    let g = Sets::new().solid().shape("x^2+y^2=4,z=sqrt(4-x^2)");
    assert!(g.ends.is_empty(), "{:?}", g.ends);
}
