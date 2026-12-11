//! 双曲幾何とアポロニウスのガスケット（`docs/plan-fractal-hyperbolic.md` の Y2。Y0・Y1 のテストもここに足す）

use graph_core::apollonius::{gap, gasket, start};
use graph_core::{definitions, plot};

/// 深さ 1 で増える円の曲率は {3, 6, 6, 15}
#[test]
fn first_level_curvatures() {
    let (circles, levels) = gasket(-1.0, 2.0, 2.0, 1, 0.0).unwrap();
    let mut ks: Vec<f64> = circles[levels[1].clone()].iter().map(|c| c.k).collect();
    ks.sort_by(f64::total_cmp);
    assert_eq!(ks, vec![3.0, 6.0, 6.0, 15.0]);
    let first: Vec<f64> = circles[levels[0].clone()].iter().map(|c| c.k).collect();
    assert_eq!(first, vec![-1.0, 2.0, 2.0, 3.0]);
}

/// 深さ 6 まで: 曲率は全部整数、円の数は 2 + 2·3ⁿ、どの新しい円も、隙間を囲む 3 つの円に接する
#[test]
fn integral_gasket_to_depth_six() {
    for n in 0..=6 {
        let (circles, _) = gasket(-1.0, 2.0, 2.0, n, 0.0).unwrap();
        assert_eq!(circles.len(), 2 + 2 * 3usize.pow(n as u32), "深さ {n}");
    }
    let (circles, _) = gasket(-1.0, 2.0, 2.0, 6, 0.0).unwrap();
    for c in &circles {
        assert!((c.k - c.k.round()).abs() < 1e-9, "整数でない曲率 {}", c.k);
    }
    // 接しているかは、全部の組のうち「ほぼ接している」組で見る代わりに、各円が外の円の中にあり、
    // 円どうしが重ならない（中心の距離 ≥ 半径の和 − 1e-9）ことと、接している組の数で確かめる
    let mut tangent = 0usize;
    for (i, a) in circles.iter().enumerate() {
        for b in &circles[i + 1..] {
            let g = gap(a, b);
            if g < 1e-9 {
                tangent += 1;
            } else if a.k > 0.0 && b.k > 0.0 {
                assert!((a.z - b.z).norm() > a.radius() + b.radius() - 1e-9, "重なっている {a:?} {b:?}");
            }
        }
    }
    // 初めの 4 つで 6 組、新しい円ごとに 3 組
    assert_eq!(tangent, 6 + 3 * (circles.len() - 4), "接している組の数");
}

/// 曲率が整数でない例（−2, 3, 6）と、間違った入力
#[test]
fn other_curvatures_and_errors() {
    let first = start(-2.0, 3.0, 6.0).unwrap();
    for (i, a) in first.iter().enumerate() {
        for b in &first[i + 1..] {
            assert!(gap(a, b) < 1e-9, "{a:?} {b:?}");
        }
    }
    let (circles, _) = gasket(-2.0, 3.0, 6.0, 4, 0.0).unwrap();
    assert_eq!(circles.len(), 2 + 2 * 81);
    assert!(start(1.0, 2.0, 2.0).is_err());
    assert!(start(-1.0, 0.5, 2.0).is_err());
}

/// 画面と同じ入口: 1 行の @apollonius(n) が円の線になる
#[test]
fn line_draws_circles() {
    definitions("");
    let m = plot(
        "@apollonius(3)", &[-1.5, 1.5, -1.5, 1.5, -1.5, 1.5], 40, 24, "t", &[0.0, 1.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3],
        &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, false, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("描けない"));
    assert!(m.kind().contains("円 56 個"), "{}", m.kind());
    let pos = m.positions();
    // 点は全部、外の円（半径 1）の中か上
    assert!(pos.chunks(3).filter(|p| p[0].is_finite()).all(|p| p[0].hypot(p[1]) <= 1.0 + 1e-5));
    assert_eq!(pos.chunks(3).filter(|p| p[0].is_nan()).count(), 55, "円の区切り");
}

// ---- Y0: 双曲幾何の道具（測地線・線分・多角形・円・距離・角） ----

use graph_core::hyperbolic::{
    angle, automorphism, circle, dist, from_upper_half, geodesic, line_points, polygon_info, segment_points, set_model, to_upper_half, Geodesic, STEP,
};
use num_complex::Complex64 as C;
use std::f64::consts::PI;

/// 決まった種の乱数（xorshift）
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    /// 円板の |z| < r の一様な点
    fn disc(&mut self, r: f64) -> C {
        C::from_polar(r * self.next().sqrt(), 2.0 * PI * self.next())
    }
}

/// 2D 表示の plot（パラメータは複素数のスライダー）
fn plot2d(src: &str, params: &[(&str, C)]) -> graph_core::MeshResult {
    definitions("");
    let names: Vec<&str> = params.iter().map(|(n, _)| *n).collect();
    let values: Vec<f64> = params.iter().flat_map(|(_, v)| [v.re, v.im]).collect();
    let names = names.join(",");
    plot(
        src, &[-1.5, 1.5, -1.5, 1.5, -1.5, 1.5], 40, 24, "t", &[0.0, 1.0], &names, &values, &names, 3, &[0, 1, 2], &[0.0; 3],
        &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("描けない: {src}"))
}

/// 値の行の値（実部）
fn value(src: &str, params: &[(&str, C)]) -> f64 {
    let m = plot2d(src, params);
    // 値はいつも実数なので、i・複素数のスライダーを使っても複素平面の点にしない
    assert!(!m.kind().starts_with("複素平面の点"), "{src}: {}", m.kind());
    let v = m.values();
    assert!(v.len() >= 7 && v[0] == 1.0, "値にならない {src}: {v:?}");
    assert!(v[6].abs() < 1e-12, "虚部が残る {src}: {v:?}");
    v[5]
}

/// 行をコンパイルした結果（誤りの文か、説明）
fn compile(line: &str) -> Result<String, String> {
    let p = graph_core::eval::Params::new();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &p));
    graph_core::equation::compile_with(line, &p, &graph_core::equation::Space::standard())?;
    Ok(graph_core::expand::kind_label().unwrap_or_default())
}

/// 描いた点（2D の平面の座標。NaN の区切りを除く）
fn drawn(m: &graph_core::MeshResult) -> Vec<C> {
    m.positions().chunks(3).filter(|p| p[0].is_finite()).map(|p| C::new(p[0] as f64, p[1] as f64)).collect()
}

/// 完了の条件: hdist(0, 0.5) = 2 artanh 0.5 = ln 3（誤差 1e-14）。関数・値の行・組の点のどれでも
#[test]
fn distance_zero_half_is_ln3() {
    assert!((dist(C::new(0.0, 0.0), C::new(0.5, 0.0)) - 3f64.ln()).abs() < 1e-14);
    assert!((dist(C::new(0.5, 0.0), C::new(0.0, 0.0)) - 3f64.ln()).abs() < 1e-14);
    assert!((value("@hdist(0, 0.5)", &[]) - 3f64.ln()).abs() < 1e-14);
    assert!((value("@hdist((0, 0), (0.5, 0))", &[]) - 3f64.ln()).abs() < 1e-14);
    // 複素数のスライダーの点（|p| = 0.5 の別の向き）
    assert!((value("@hdist(p, 0)", &[("p", C::from_polar(0.5, 1.0))]) - 3f64.ln()).abs() < 1e-14);
    // 同じ点は 0、縁の近くでも桁が落ちない（1 − |p| = 1e-12 で 2 artanh(1 − 1e-12) = ln((2 − 1e-12)/1e-12)）
    assert_eq!(dist(C::new(0.3, 0.4), C::new(0.3, 0.4)), 0.0);
    let edge = 1.0 - 1e-12;
    let want = ((2.0 - 1e-12) / 1e-12f64).ln();
    assert!((dist(C::new(0.0, 0.0), C::new(edge, 0.0)) - want).abs() < 1e-3, "{}", dist(C::new(0.0, 0.0), C::new(edge, 0.0)));
}

/// 完了の条件: 自己同型 φ(z) = e^{iθ}(z − a)/(1 − āz) で写した 2 点の距離が変わらない（乱数の 1,000 組で 1e-10）。
/// 線分の点も、写した先の 2 点を通る測地線の上にある（測地線は測地線に写る）
#[test]
fn automorphisms_keep_distance() {
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    for k in 0..1000 {
        let (p, q, a) = (rng.disc(0.95), rng.disc(0.95), rng.disc(0.9));
        let th = 2.0 * PI * rng.next();
        let (fp, fq) = (automorphism(a, th, p), automorphism(a, th, q));
        let (d0, d1) = (dist(p, q), dist(fp, fq));
        assert!((d0 - d1).abs() < 1e-10, "{k}: {p} {q} a = {a}: {d0} → {d1}");
        if k < 50 {
            let g = geodesic(fp, fq);
            for z in segment_points(p, q, 0.1) {
                let w = automorphism(a, th, z);
                let off = match g {
                    Geodesic::Diameter { dir } => (w.re * dir.im - w.im * dir.re).abs(),
                    Geodesic::Arc { center, radius } => ((w - center).norm() - radius).abs() / radius.max(1.0),
                };
                assert!(off < 1e-9, "{k}: 写した線分の点 {w} が測地線から {off} 離れる");
            }
        }
    }
    // 値の行でも: 関数で定義した自己同型を点に当てる（README の例）
    let (p, q, a) = (C::new(0.2, 0.5), C::new(-0.6, 0.1), C::new(0.3, -0.4));
    let before = value("@hdist(p, q)", &[("p", p), ("q", q)]);
    definitions("f(z) = (z - a)/(1 - conj(a) z)");
    let m = plot(
        "@hdist(f(p), f(q))", &[-1.5, 1.5, -1.5, 1.5, -1.5, 1.5], 40, 24, "t", &[0.0, 1.0], "p,q,a", &[p.re, p.im, q.re, q.im, a.re, a.im], "p,q,a", 3,
        &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("描けない"));
    let after = m.values()[5];
    definitions("");
    assert!((before - dist(p, q)).abs() < 1e-14 && (before - after).abs() < 1e-12, "{before} {after}");
}

/// 完了の条件: 測地線の円が単位円と直角に交わる（|中心|² = 1 + 半径²。1e-12）。2 点が円の上にある。
/// p・q・0 が一直線なら直径。測地線全体の点は縁の近くまで届く
#[test]
fn geodesics_meet_the_rim_at_right_angles() {
    let mut rng = Rng(12345);
    let mut arcs = 0;
    for _ in 0..1000 {
        let (p, q) = (rng.disc(0.98), rng.disc(0.98));
        match geodesic(p, q) {
            Geodesic::Arc { center, radius } => {
                arcs += 1;
                let scale = center.norm_sqr().max(1.0);
                assert!((center.norm_sqr() - 1.0 - radius * radius).abs() < 1e-12 * scale, "{p} {q}: {center} {radius}");
                for z in [p, q] {
                    assert!(((z - center).norm() - radius).abs() < 1e-12 * radius.max(1.0), "{z} が円の上に無い");
                }
            }
            Geodesic::Diameter { .. } => panic!("乱数の点で直径になった {p} {q}"),
        }
    }
    assert_eq!(arcs, 1000);
    // 直径: p = 0、p・q・0 が一直線
    for (p, q) in [(C::new(0.0, 0.0), C::new(0.3, 0.4)), (C::new(0.3, 0.0), C::new(-0.6, 0.0)), (C::new(0.0, 0.2), C::new(0.0, 0.7))] {
        let Geodesic::Diameter { dir } = geodesic(p, q) else { panic!("{p} {q} が直径にならない") };
        assert!((dir.norm() - 1.0).abs() < 1e-15);
        for z in line_points(p, q, STEP) {
            assert!((z.re * dir.im - z.im * dir.re).abs() < 1e-12, "{z}");
        }
    }
    // 測地線全体: どの点も円の上・円板の中、両端は縁の近く（1 − |z| < 1e-4）、p から q の向き
    let (p, q) = (C::new(0.3, 0.2), C::new(0.0, -0.5));
    let Geodesic::Arc { center, radius } = geodesic(p, q) else { panic!() };
    let pts = line_points(p, q, STEP);
    for z in &pts {
        assert!(z.norm() < 1.0 && ((z - center).norm() - radius).abs() < 1e-10, "{z}");
    }
    let (first, last) = (pts[0], pts[pts.len() - 1]);
    assert!(1.0 - first.norm() < 1e-4 && 1.0 - last.norm() < 1e-4, "{first} {last}");
    assert!((first - p).norm() < (first - q).norm(), "向きが逆");
    // 隣の点の間は弧の 1° 以下
    for w in pts.windows(2) {
        assert!((w[1] - w[0]).norm() <= radius * STEP * 1.0001, "{} {}", w[0], w[1]);
    }
}

/// 頂点 a を原点に移した三角形の面積を、極座標で細かく分けて 4 dA/(1 − |z|²)² を足して求める（角の計算とは別の道）。
/// 辺 b'c' は単位円に直角な円 |z − C|² = r²（|C|² = 1 + r²）なので、向き θ の半直線との交点は ρ² − 2ρβ + 1 = 0 の小さい方の根（β = Re(C̄ e^{iθ})）
fn area_by_sum(a: C, b: C, c: C) -> f64 {
    let t = |z: C| (z - a) / (C::new(1.0, 0.0) - a.conj() * z);
    let (b, c) = (t(b), t(c));
    // b・c を通る、単位円に直角な円の中心（Re(C̄ z) = (1 + |z|²)/2 の 2 元の連立方程式）
    let det = b.re * c.im - b.im * c.re;
    let (rb, rc) = ((1.0 + b.norm_sqr()) / 2.0, (1.0 + c.norm_sqr()) / 2.0);
    let center = C::new((rb * c.im - rc * b.im) / det, (b.re * rc - c.re * rb) / det);
    let (th0, delta) = (b.arg(), (c / b).arg());
    // ガウス・ルジャンドルの 5 点
    let gx = [-0.906_179_845_938_664, -0.538_469_310_105_683, 0.0, 0.538_469_310_105_683, 0.906_179_845_938_664];
    let gw = [0.236_926_885_056_189, 0.478_628_670_499_366, 0.568_888_888_888_889, 0.478_628_670_499_366, 0.236_926_885_056_189];
    let (panels_t, panels_r) = (200, 20);
    let mut sum = 0.0;
    for i in 0..panels_t {
        for (x, w) in gx.iter().zip(gw) {
            let s = (i as f64 + (x + 1.0) / 2.0) / panels_t as f64;
            let th = th0 + delta * s;
            let beta = center.re * th.cos() + center.im * th.sin();
            let r_max = beta - (beta * beta - 1.0).sqrt();
            let mut inner = 0.0;
            for j in 0..panels_r {
                for (y, v) in gx.iter().zip(gw) {
                    let rho = r_max * (j as f64 + (y + 1.0) / 2.0) / panels_r as f64;
                    inner += v / 2.0 * r_max / panels_r as f64 * 4.0 * rho / (1.0 - rho * rho).powi(2);
                }
            }
            sum += w / 2.0 / panels_t as f64 * inner;
        }
    }
    sum * delta.abs()
}

/// 角を、円の弧の接線（中心からの半径に垂直）で別に求める
fn angle_by_tangents(a: C, b: C, c: C) -> f64 {
    let tangent = |to: C| -> C {
        match geodesic(b, to) {
            Geodesic::Diameter { .. } => (to - b) / (to - b).norm(),
            Geodesic::Arc { center, .. } => {
                let n = b - center;
                let t = C::new(-n.im, n.re) / n.norm();
                // 弧に沿って to の側へ向く接線
                if (t.conj() * (to - b)).re >= 0.0 { t } else { -t }
            }
        }
    };
    (tangent(c) / tangent(a)).arg().abs()
}

/// 完了の条件: 三角形の角の和が π より小さく、π − (角の和) = 面積を、細かく分けて足した面積で確かめる（1e-4）
#[test]
fn triangle_angle_defect_is_area() {
    let mut rng = Rng(777);
    for k in 0..30 {
        let (a, b, c) = (rng.disc(0.9), rng.disc(0.9), rng.disc(0.9));
        let angles = [angle(c, a, b), angle(a, b, c), angle(b, c, a)];
        for (got, want) in angles.iter().zip([angle_by_tangents(c, a, b), angle_by_tangents(a, b, c), angle_by_tangents(b, c, a)]) {
            assert!((got - want).abs() < 1e-9, "{k}: 角 {got} と接線の角 {want}");
        }
        let sum: f64 = angles.iter().sum();
        assert!(sum < PI, "{k}: 角の和 {sum}");
        let area = area_by_sum(a, b, c);
        assert!((PI - sum - area).abs() < 1e-4, "{k}: π − 角の和 = {} と面積 {area}", PI - sum);
        // 多角形の道（向きを逆にしても同じ）
        for pts in [[a, b, c], [c, b, a]] {
            let info = polygon_info(&pts);
            assert!(info.simple);
            assert!((info.area.unwrap() - (PI - sum)).abs() < 1e-9, "{k}: {info:?}");
        }
    }
    // 直角: hangle(0.5, 0, 0.5i) = π/2（値の行）
    assert!((value("@hangle(0.5, 0, 0.5 i)", &[]) - PI / 2.0).abs() < 1e-14);
    // 正方形の頂点 ±0.5, ±0.5i を回る四角形: 内角はどれも等しく π/2 より小さい
    let sq = [C::new(0.5, 0.0), C::new(0.0, 0.5), C::new(-0.5, 0.0), C::new(0.0, -0.5)];
    let info = polygon_info(&sq);
    assert!(info.simple && info.angles.iter().all(|t| (t - info.angles[0]).abs() < 1e-12 && *t < PI / 2.0), "{info:?}");
    // 辺が交わる四角形（蝶ネクタイ）は面積を出さない
    let bow = [C::new(0.5, 0.5), C::new(-0.5, -0.5), C::new(0.5, -0.5), C::new(-0.5, 0.5)];
    let info = polygon_info(&bow);
    assert!(!info.simple && info.area.is_none());
}

/// 円: 描いた 360 点が全部、中心から双曲的な距離 r（1e-9）。円板と上半平面の両方
#[test]
fn circles_are_at_hyperbolic_radius() {
    let (c, r) = (C::new(0.4, -0.3), 1.3);
    let (center, radius) = circle(c, r);
    for k in 0..360 {
        let z = center + C::from_polar(radius, k as f64 * PI / 180.0);
        assert!((dist(c, z) - r).abs() < 1e-9, "{z}");
    }
    let m = plot2d("@hcircle(c, 1.3)", &[("c", c)]);
    assert!(m.kind().starts_with("双曲円（半径 1.3・周 "), "{}", m.kind());
    let pts = drawn(&m);
    assert_eq!(pts.len(), 361);
    for z in &pts {
        assert!((dist(c, *z) - r).abs() < 1e-5, "{z}");
    }
    graph_core::hyperbolic_style(1);
    let w0 = C::new(0.5, 2.0);
    let m = plot2d("@hcircle(c, 1.3)", &[("c", w0)]);
    for w in drawn(&m) {
        assert!(w.im > 0.0 && (dist(from_upper_half(w0), from_upper_half(w)) - r).abs() < 1e-5, "{w}");
    }
}

/// 画面と同じ入口: 4 つの描く行と説明。模型を上半平面にすると、点を上半平面の点として読み、写してから描く
#[test]
fn lines_draw_in_both_models() {
    let m = plot2d("@hline(0.3 + 0.2 i, -0.5 i)", &[]);
    assert_eq!(m.kind(), "測地線（ポアンカレ円板）");
    let Geodesic::Arc { center, radius } = geodesic(C::new(0.3, 0.2), C::new(0.0, -0.5)) else { panic!() };
    let pts = drawn(&m);
    assert!(pts.len() > 1000);
    assert!(pts.iter().all(|z| ((z - center).norm() - radius).abs() < 1e-5));
    let m = plot2d("@hseg(0, 0.5)", &[]);
    assert_eq!(m.kind(), "双曲線分（長さ 1.0986）");
    let m = plot2d("@hpolygon(0, 0.5, 0.5 i)", &[]);
    assert!(m.kind().starts_with("双曲多角形（3 角形・角の和 "), "{}", m.kind());
    let pts = drawn(&m);
    assert!((pts[0] - pts[pts.len() - 1]).norm() < 1e-6, "閉じていない");
    // 上半平面: i と 2i の測地線は虚軸（縦の線）、距離は ln 2
    graph_core::hyperbolic_style(1);
    let m = plot2d("@hline(i, 2 i)", &[]);
    assert_eq!(m.kind(), "測地線（上半平面）");
    let pts = drawn(&m);
    assert!(pts.iter().all(|w| w.re.abs() < 1e-3 && w.im > 0.0), "縦の線にならない");
    assert!(pts.iter().any(|w| w.im > 1e3) && pts.iter().any(|w| w.im < 1e-3), "縁（実軸と無限遠）まで届かない");
    graph_core::hyperbolic_style(1);
    assert!((value("@hdist(i, 2 i)", &[]) - 2f64.ln()).abs() < 1e-14);
    // 上半平面の角は、円板に移した点の角と同じ
    let (a, b, c) = (C::new(0.3, 1.0), C::new(-0.5, 0.4), C::new(1.2, 2.0));
    graph_core::hyperbolic_style(1);
    let got = value("@hangle(a, b, c)", &[("a", a), ("b", b), ("c", c)]);
    assert!((got - angle(from_upper_half(a), from_upper_half(b), from_upper_half(c))).abs() < 1e-12);
    // 上半平面の線分の点は、円板の線分の点を写したもの
    graph_core::hyperbolic_style(1);
    let m = plot2d("@hseg(a, c)", &[("a", a), ("c", c)]);
    let want: Vec<C> = segment_points(from_upper_half(a), from_upper_half(c), STEP).into_iter().map(to_upper_half).collect();
    let got = drawn(&m);
    assert_eq!(got.len(), want.len());
    assert!(got.iter().zip(&want).all(|(g, w)| (g - w).norm() < 1e-5));
    // 模型はその 1 回だけ: 次の plot は円板
    assert_eq!(plot2d("@hline(0, 0.5)", &[]).kind(), "測地線（ポアンカレ円板）");
}

/// 座標を含む式でも使える: 2D の hdist(0, x + iy) = 1 は半径 tanh(1/2) の円
#[test]
fn distance_level_set_is_a_circle() {
    let m = plot2d("@hdist(0, x + i y) = 1", &[]);
    let pts = drawn(&m);
    assert!(pts.len() > 20, "描けない: {}", m.kind());
    let want = 0.5f64.tanh();
    assert!(pts.iter().all(|z| (z.norm() - want).abs() < 1e-3), "{:?}", pts.iter().map(|z| z.norm()).fold(0.0, f64::max));
}

/// 誤り: 円板の外の点、同じ 2 点、半径、点の数、式の中の描く行
#[test]
fn errors() {
    set_model(0);
    let e = compile("@hline(1.2, 0)").unwrap_err();
    assert!(e.starts_with("双曲平面の点は |p| < 1 にしてください"), "{e}");
    let e = compile("@hdist(0, 1)").unwrap_err();
    assert!(e.starts_with("双曲平面の点は |p| < 1 にしてください"), "{e}");
    let e = compile("@hpolygon(0, 0.5, (0.9, 0.9))").unwrap_err();
    assert!(e.starts_with("双曲平面の点は |p| < 1 にしてください"), "{e}");
    assert!(compile("@hseg(0.5, 0.5)").unwrap_err().contains("2 点が同じです"));
    assert!(compile("@hcircle(0, 0)").unwrap_err().contains("正の数"));
    assert!(compile("@hcircle(0, -1)").unwrap_err().contains("正の数"));
    assert!(compile("@hpolygon(0, 0.5)").unwrap_err().contains("3 個以上"));
    assert!(compile("@hline(0)").unwrap_err().contains("2 個"));
    assert!(compile("@hangle(0, 0.5)").unwrap_err().contains("3 個"));
    assert!(compile("@hline(0, 0.5) + 1").unwrap_err().contains("1 行にそれだけ"), "{:?}", compile("@hline(0, 0.5) + 1"));
    set_model(1);
    let e = compile("@hline(i, -1)").unwrap_err();
    assert!(e.starts_with("上半平面の模型の点は Im w > 0 にしてください"), "{e}");
    set_model(0);
}

// ---- Y1: 敷き詰め {p, q} ----

use graph_core::hyperbolic::{tiling_polygons, Curvature, Tiling, FOLD_LIMIT};

/// 完了の条件で使う双曲の敷き詰め
const HYPERBOLIC_TILINGS: [(u64, u64); 4] = [(7, 3), (4, 5), (5, 4), (8, 8)];

/// 3D 表示の plot（敷き詰めの辺の線）
fn plot3d(src: &str) -> graph_core::MeshResult {
    definitions("");
    plot(
        src, &[-1.5, 1.5, -1.5, 1.5, -1.5, 1.5], 40, 24, "t", &[0.0, 1.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3],
        &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, false, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("描けない: {src}"))
}

/// 完了の条件: 幅優先で作った全部の辺の双曲的な長さ ℓ が cosh(ℓ/2) = cos(π/p)/sin(π/q)（10⁻⁹。Y0 の dist で測る）
#[test]
fn tiling_edges_have_the_regular_length() {
    for (p, q) in HYPERBOLIC_TILINGS {
        let t = Tiling::new(p, q).unwrap();
        assert_eq!(t.curvature, Curvature::Hyperbolic);
        let want = (PI / p as f64).cos() / (PI / q as f64).sin();
        let polys = tiling_polygons(&t, 5.0, 2000);
        let mut edges = 0;
        for poly in &polys {
            assert_eq!(poly.vertices.len(), p as usize);
            for i in 0..p as usize {
                let l = dist(poly.vertices[i], poly.vertices[(i + 1) % p as usize]);
                assert!(((l / 2.0).cosh() - want).abs() < 1e-9, "{{{p}, {q}}} の辺 {l}");
                edges += 1;
            }
        }
        assert!((t.edge_length() / 2.0).cosh() - want < 1e-12);
        assert!(polys.len() > 30 || (p, q) == (8, 8), "{{{p}, {q}}} の多角形が少ない（{}）", polys.len());
        eprintln!("{{{p}, {q}}}: 多角形 {} 枚・辺 {edges} 本（重なりを含む）", polys.len());
    }
}

/// 完了の条件: どの頂点にも q 枚が集まり、角の和が 2π（10⁻⁹。Y0 の polygon_info の内角で）。
/// 周りが全部そろっている頂点（中心が原点から 5 − 2R 以内の多角形の頂点。R は外接円の半径）で数える
#[test]
fn tiling_vertices_gather_q_polygons() {
    for (p, q) in HYPERBOLIC_TILINGS {
        let t = Tiling::new(p, q).unwrap();
        let polys = tiling_polygons(&t, 5.0, 2000);
        let big_r = dist(C::new(0.0, 0.0), t.v);
        let infos: Vec<Vec<f64>> = polys.iter().map(|poly| polygon_info(&poly.vertices).angles).collect();
        let mut checked = 0;
        for poly in polys.iter().filter(|poly| dist(C::new(0.0, 0.0), poly.center) <= 5.0 - 2.0 * big_r + 1e-9) {
            for &vtx in &poly.vertices {
                let mut count = 0;
                let mut sum = 0.0;
                for (other, angles) in polys.iter().zip(&infos) {
                    for (k, &w) in other.vertices.iter().enumerate() {
                        if (w - vtx).norm() < 1e-9 {
                            count += 1;
                            sum += angles[k];
                        }
                    }
                }
                assert_eq!(count, q as usize, "{{{p}, {q}}} の頂点 {vtx} に集まる枚数");
                assert!((sum - 2.0 * PI).abs() < 1e-9, "{{{p}, {q}}} の頂点 {vtx} の角の和 {sum}");
                checked += 1;
            }
        }
        assert!(checked >= p as usize, "{{{p}, {q}}}: 調べた頂点 {checked}");
    }
}

/// 完了の条件: 乱数の 1 万点（|z| < 0.99）が上限の回数の中で全部、基本の三角形に入る。
/// 入った点は扇 0 ≤ arg ≤ π/p と 3 本目の鏡の内側にあり、多角形の中心の距離は幅優先の多角形のどれかの中心の距離と同じ
#[test]
fn tiling_fold_reaches_the_fundamental_triangle() {
    for (p, q) in HYPERBOLIC_TILINGS {
        let t = Tiling::new(p, q).unwrap();
        let polys = tiling_polygons(&t, 5.0, 2000);
        let mut rng = Rng(0x9e37_79b9_7f4a_7c15 ^ (p * 31 + q));
        let mut most = 0;
        for k in 0..10_000 {
            let z = rng.disc(0.99);
            let f = t.fold(z, FOLD_LIMIT);
            assert!(f.done, "{{{p}, {q}}} の点 {z} が {FOLD_LIMIT} 組で入らない");
            most = most.max(f.steps);
            let a = f.z.arg();
            assert!(a >= -1e-12 && a <= PI / p as f64 + 1e-12, "{{{p}, {q}}}: 扇の外 {}", f.z);
            assert!((f.z - t.c).norm() >= t.r - 1e-9, "{{{p}, {q}}}: 鏡の外 {}", f.z);
            // 等長変換なので、元の点と多角形の中心の距離 = 折り返した点と原点の距離
            if k % 50 == 0 && t.dist0(f.center) < 4.0 {
                let d0 = t.dist0(f.center);
                let inner = dist(C::new(0.0, 0.0), f.z);
                let hit = polys.iter().any(|poly| (dist(C::new(0.0, 0.0), poly.center) - d0).abs() < 1e-8 && (dist(z, poly.center) - inner).abs() < 1e-8);
                assert!(hit, "{{{p}, {q}}}: 点 {z} の多角形の中心（距離 {d0}）が幅優先の多角形に無い");
            }
            // 実軸について映した点は偶奇が逆、2π/p 回した点は同じ（中心の距離はどちらも同じ）
            if z.im.abs() > 1e-6 {
                let g = t.fold(z.conj(), FOLD_LIMIT);
                assert_ne!(g.parity, f.parity, "{{{p}, {q}}}: 映した点 {z} の偶奇");
                assert!((t.dist0(g.center) - t.dist0(f.center)).abs() < 1e-7);
            }
            let r = t.fold(z * C::from_polar(1.0, 2.0 * PI / p as f64), FOLD_LIMIT);
            assert_eq!(r.parity, f.parity, "{{{p}, {q}}}: 回した点 {z} の偶奇");
        }
        eprintln!("{{{p}, {q}}}: 折り返しの組の最大 {most}");
    }
}

/// 頂点の数 q が大きくても、頂点の周りを 1 回で折るので組の数は増えない（{7, 200}・{200, 7}）
#[test]
fn tiling_fold_does_not_grow_with_q() {
    for (p, q) in [(7, 200), (200, 7), (3, 1000)] {
        let t = Tiling::new(p, q).unwrap();
        let mut rng = Rng(7 + p + q);
        for _ in 0..2000 {
            let z = rng.disc(0.95);
            let f = t.fold(z, FOLD_LIMIT);
            assert!(f.done && f.steps < 40, "{{{p}, {q}}} の点 {z}: {f:?}");
        }
    }
}

/// 球（立体射影）: 正多面体の面の数・月形・二面体、辺の長さ cos(ℓ/2) = cos(π/p)/sin(π/q)。平面: 辺の長さ 0.5 と頂点の枚数
#[test]
fn tiling_sphere_and_plane() {
    for ((p, q), faces) in [((3, 3), 4), ((3, 4), 8), ((4, 3), 6), ((3, 5), 20), ((5, 3), 12), ((2, 5), 5), ((5, 2), 2)] {
        let t = Tiling::new(p, q).unwrap();
        assert_eq!(t.curvature, Curvature::Spherical);
        let polys = tiling_polygons(&t, 5.0, 2000);
        assert_eq!(polys.len(), faces, "{{{p}, {q}}} の面の数");
        let want = (PI / p as f64).cos() / (PI / q as f64).sin();
        for poly in &polys {
            for i in 0..p as usize {
                let (a, b) = (poly.lifted[i], poly.lifted[(i + 1) % p as usize]);
                let dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
                assert!(((dot.clamp(-1.0, 1.0).acos() / 2.0).cos() - want).abs() < 1e-9, "{{{p}, {q}}} の辺");
            }
        }
        // 球の点もどこでも基本の三角形に入る
        let mut rng = Rng(p * 13 + q);
        for _ in 0..2000 {
            let z = rng.disc(5.0);
            assert!(t.fold(z, FOLD_LIMIT).done, "{{{p}, {q}}} の点 {z}");
        }
    }
    for (p, q) in [(4, 4), (3, 6), (6, 3)] {
        let t = Tiling::new(p, q).unwrap();
        assert_eq!(t.curvature, Curvature::Flat);
        let polys = tiling_polygons(&t, 10.0, 2000);
        assert!(polys.len() > 50);
        for poly in &polys {
            for i in 0..p as usize {
                assert!(((poly.vertices[i] - poly.vertices[(i + 1) % p as usize]).norm() - 0.5).abs() < 1e-9, "{{{p}, {q}}} の辺");
            }
        }
        let inner = polys.iter().filter(|poly| poly.center.norm() < 2.0);
        for poly in inner {
            for &vtx in &poly.vertices {
                let count = polys.iter().map(|o| o.vertices.iter().filter(|w| (*w - vtx).norm() < 1e-9).count()).sum::<usize>();
                assert_eq!(count, q as usize, "{{{p}, {q}}} の頂点 {vtx}");
            }
        }
        // 遠い点も格子で寄せるので、組の数が増えない
        let mut rng = Rng(p * 7 + q);
        for _ in 0..2000 {
            let z = rng.disc(1e4);
            let f = t.fold(z, FOLD_LIMIT);
            assert!(f.done && f.steps < 20, "{{{p}, {q}}} の点 {z}: {f:?}");
        }
    }
}

/// 原点の多角形の外接円・内接円の半径が式どおり（双曲 cosh R = cot(π/p) cot(π/q)・cosh ρ = cos(π/q)/sin(π/p)、球は cos、平面は辺の長さ 0.5 から）。
/// 幅優先の多角形も、どの頂点も中心から R（中心と頂点が同じ多角形のもの）
#[test]
fn tiling_polygon_radii() {
    let cot = |x: f64| 1.0 / x.tan();
    for (p, q) in [(7, 3), (4, 5), (8, 8), (3, 3), (3, 4), (4, 3), (3, 5), (5, 3), (2, 5), (5, 2), (4, 4), (3, 6), (6, 3)] {
        let t = Tiling::new(p, q).unwrap();
        let (a, b) = (PI / p as f64, PI / q as f64);
        let (big_r, rho) = match t.curvature {
            Curvature::Hyperbolic => ((cot(a) * cot(b)).acosh(), (b.cos() / a.sin()).acosh()),
            Curvature::Spherical => ((cot(a) * cot(b)).clamp(-1.0, 1.0).acos(), (b.cos() / a.sin()).clamp(-1.0, 1.0).acos()),
            // 計量 λ = 2: 辺の長さ 0.5 の正 p 角形の外接円 0.25/sin a・内接円 0.25/tan a を 2 倍
            Curvature::Flat => (0.5 / a.sin(), 0.5 / a.tan()),
        };
        assert!((t.dist0(t.v) - big_r).abs() < 1e-9, "{{{p}, {q}}} の外接円 {} と {big_r}", t.dist0(t.v));
        assert!((t.inradius() - rho).abs() < 1e-9, "{{{p}, {q}}} の内接円 {} と {rho}", t.inradius());
        let reach = if t.curvature == Curvature::Flat { 10.0 } else { 3.0 };
        for poly in tiling_polygons(&t, reach, 300) {
            let c = poly.center;
            for &w in &poly.vertices {
                let d = match t.curvature {
                    Curvature::Hyperbolic => dist(c, w),
                    Curvature::Flat => 2.0 * (c - w).norm(),
                    // 球: 3 次元の点どうしの角（無限遠の点も扱える）
                    Curvature::Spherical => {
                        let n = |z: C| if z.norm().is_finite() { [2.0 * z.re, 2.0 * z.im, 1.0 - z.norm_sqr()].map(|x| x / (1.0 + z.norm_sqr())) } else { [0.0, 0.0, -1.0] };
                        let (u, v) = (n(c), n(w));
                        (u[0] * v[0] + u[1] * v[1] + u[2] * v[2]).clamp(-1.0, 1.0).acos()
                    }
                };
                assert!((d - big_r).abs() < 1e-7, "{{{p}, {q}}} の多角形 {c} の頂点 {w}: {d} と {big_r}");
            }
        }
    }
}

/// 画面と同じ入口: 2D は画素ごとの図の値、3D は辺の線。模型・動かす点・スライダー
#[test]
fn tiling_line_in_2d_and_3d() {
    let m = plot2d("@tiling(7, 3)", &[]);
    assert!(m.kind().starts_with("敷き詰め {7, 3}（双曲平面・ポアンカレ円板。正 7 角形の辺の長さ "), "{}", m.kind());
    assert!(m.kind().ends_with("面積 1.0472）"), "{}", m.kind());
    let info = m.tiling_info();
    assert_eq!(info.len(), 20);
    assert_eq!((info[0], info[18], info[19]), (-1.0, 7.0, 3.0));
    assert!(m.positions().is_empty(), "2D では線を作らない");
    // スライダーの p・q と動かす点 a
    let m = plot2d("@tiling(p, q, a)", &[("p", C::new(4.0, 0.0)), ("q", C::new(5.0, 0.0)), ("a", C::new(0.3, -0.2))]);
    assert!(m.kind().starts_with("敷き詰め {4, 5}"), "{}", m.kind());
    let info = m.tiling_info();
    assert_eq!((info[9], info[10]), (0.3, -0.2));
    // 平面・球
    assert_eq!(plot2d("@tiling(4, 4)", &[]).kind(), "敷き詰め {4, 4}（平面・正方形）");
    assert_eq!(plot2d("@tiling(3, 5)", &[]).kind(), "敷き詰め {3, 5}（球を立体射影・正二十面体）");
    // 上半平面: 点 a は上半平面の点として読む
    graph_core::hyperbolic_style(1);
    let m = plot2d("@tiling(7, 3, 2 i)", &[]);
    assert!(m.kind().contains("上半平面"), "{}", m.kind());
    let info = m.tiling_info();
    assert_eq!(info[11], 1.0);
    assert!((C::new(info[9], info[10]) - from_upper_half(C::new(0.0, 2.0))).norm() < 1e-15);
    // 3D: 辺の線（全部円板の中、NaN で切る）
    let m = plot3d("@tiling(7, 3)");
    let pos = m.positions();
    let pts: Vec<&[f32]> = pos.chunks(3).filter(|p| p[0].is_finite()).collect();
    assert!(pts.len() > 1000, "辺の線が少ない（{}）", pts.len());
    assert!(pts.iter().all(|p| p[0].hypot(p[1]) < 1.0));
    assert!(pos.chunks(3).filter(|p| p[0].is_nan()).count() > 100);
    // 球は無限遠を通る線を切る（正四面体の頂点の 1 つが無限遠）
    let pos = plot3d("@tiling(3, 3)").positions();
    assert!(pos.chunks(3).filter(|p| p[0].is_finite()).count() > 50);
}

/// 誤り: 整数でない・2 より小さい p・q、円板の外の a、引数の数、式の中の tiling
#[test]
fn tiling_errors() {
    set_model(0);
    assert!(compile("@tiling(7.5, 3)").unwrap_err().contains("p は 2 以上の整数"), "{:?}", compile("@tiling(7.5, 3)"));
    assert!(compile("@tiling(7, 1)").unwrap_err().contains("q は 2 以上の整数"));
    assert!(compile("@tiling(7, 3 + i)").unwrap_err().contains("q は 2 以上の整数"));
    let e = compile("@tiling(7, 3, 1.2)").unwrap_err();
    assert!(e.starts_with("双曲平面の点は |p| < 1 にしてください"), "{e}");
    // 平面・球の a は円板の外でもよい
    assert!(compile("@tiling(4, 4, 3 + 2 i)").is_ok());
    assert!(compile("@tiling(7)").unwrap_err().contains("引数が 1 個"));
    assert!(compile("@tiling(7, 3) + 1").unwrap_err().contains("1 行にそれだけ"));
    // 大きい p・q にも上限は置かない
    assert!(compile("@tiling(100000, 100000)").is_ok());
}

// ---- Y3: サンプル（群「双曲幾何」。web/src/lib/samples.ts） ----

/// サンプル 1 つ: 定義の行（点の定義・関数の定義）、スライダー（名前・値・最小・最大）、描く行と値の行（文・上半平面の模型か）。
/// 文は web の latexToText が作るものと同じ（latex.test.ts で同じ文になることを確かめる）
struct Y3Sample {
    name: &'static str,
    defs: &'static str,
    sliders: &'static [(&'static str, f64, f64, f64)],
    rows: &'static [(&'static str, bool)],
}

const DISK: (f64, f64) = (-0.69, 0.69);
const ANGLES: &str = "@hangle ((b_1,b_2),(a_1,a_2),(c_1,c_2))+ @hangle ((a_1,a_2),(b_1,b_2),(c_1,c_2))+ @hangle ((a_1,a_2),(c_1,c_2),(b_1,b_2))";
const UPPER_ANGLES: &str = "@hangle ((l_1,l_2),(k_1,k_2),(m_1,m_2))+ @hangle ((k_1,k_2),(l_1,l_2),(m_1,m_2))+ @hangle ((k_1,k_2),(m_1,m_2),(l_1,l_2))";

const Y3_SAMPLES: &[Y3Sample] = &[
    Y3Sample {
        name: "円板の中の三角形",
        defs: "",
        sliders: &[("a_1", 0.5, DISK.0, DISK.1), ("a_2", 0.1, DISK.0, DISK.1), ("b_1", -0.4, DISK.0, DISK.1), ("b_2", 0.45, DISK.0, DISK.1), ("c_1", -0.1, DISK.0, DISK.1), ("c_2", -0.6, DISK.0, DISK.1)],
        rows: &[
            ("@hpolygon ((a_1,a_2),(b_1,b_2),(c_1,c_2))", false),
            (ANGLES, false),
            ("pi -( @hangle ((b_1,b_2),(a_1,a_2),(c_1,c_2))+ @hangle ((a_1,a_2),(b_1,b_2),(c_1,c_2))+ @hangle ((a_1,a_2),(c_1,c_2),(b_1,b_2)))", false),
        ],
    },
    Y3Sample {
        name: "自己同型で動かす",
        defs: "T(z)=((z+s_1+s_2i)/(1+(s_1-s_2i)z))\nS(t)=((t+0.5i)/(1+0.5ti))",
        sliders: &[("s_1", 0.3, DISK.0, DISK.1), ("s_2", 0.2, DISK.0, DISK.1)],
        rows: &[
            ("@hline (T(0),T(S(0)))", false),
            ("@hline (T(0.4),T(S(0.4)))", false),
            ("@hline (T(-0.4),T(S(-0.4)))", false),
            ("@hline (T(0.4i),T(iS(0.4)))", false),
            ("@hline (T(-0.4i),T(iS(-0.4)))", false),
        ],
    },
    Y3Sample { name: "{7, 3}", defs: "", sliders: &[("s_1", 0.0, DISK.0, DISK.1), ("s_2", 0.0, DISK.0, DISK.1)], rows: &[("@tiling (7,3,s_1+s_2i)", false)] },
    Y3Sample { name: "{4, 5}", defs: "", sliders: &[("s_1", 0.0, DISK.0, DISK.1), ("s_2", 0.0, DISK.0, DISK.1)], rows: &[("@tiling (4,5,s_1+s_2i)", false)] },
    Y3Sample { name: "{6, 4}", defs: "", sliders: &[("s_1", 0.0, DISK.0, DISK.1), ("s_2", 0.0, DISK.0, DISK.1)], rows: &[("@tiling (6,4,s_1+s_2i)", false)] },
    Y3Sample { name: "平面 {4, 4}", defs: "", sliders: &[("s_1", 0.0, -1.0, 1.0), ("s_2", 0.0, -1.0, 1.0)], rows: &[("@tiling (4,4,s_1+s_2i)", false)] },
    Y3Sample { name: "球 {3, 5}", defs: "", sliders: &[("s_1", 0.0, -2.0, 2.0), ("s_2", 0.0, -2.0, 2.0)], rows: &[("@tiling (3,5,s_1+s_2i)", false)] },
    Y3Sample {
        name: "{8, 8} と基本の八角形",
        defs: "{omega} (k)=2^(-((1)/(4)))e^((((2k+1) pi i)/(8)))",
        sliders: &[],
        rows: &[("@tiling (8,8)", false), ("@hpolygon ( {omega} (0), {omega} (1), {omega} (2), {omega} (3), {omega} (4), {omega} (5), {omega} (6), {omega} (7))", false)],
    },
    Y3Sample {
        name: "上半平面の三角形",
        defs: "",
        sliders: &[("k_1", 0.5, -1.0, 3.0), ("k_2", 1.8, 0.1, 2.5), ("l_1", 2.2, -1.0, 3.0), ("l_2", 0.6, 0.1, 2.5), ("m_1", 0.4, -1.0, 3.0), ("m_2", 0.5, 0.1, 2.5)],
        rows: &[
            ("@hline ((k_1,k_2),(l_1,l_2))", true),
            ("@hpolygon ((k_1,k_2),(l_1,l_2),(m_1,m_2))", true),
            (UPPER_ANGLES, true),
            ("pi -( @hangle ((l_1,l_2),(k_1,k_2),(m_1,m_2))+ @hangle ((k_1,k_2),(l_1,l_2),(m_1,m_2))+ @hangle ((k_1,k_2),(m_1,m_2),(l_1,l_2)))", true),
        ],
    },
    Y3Sample { name: "上半平面の {7, 3}", defs: "", sliders: &[], rows: &[("@tiling (7,3)", true)] },
    Y3Sample { name: "{p, q}", defs: "", sliders: &[("p", 5.0, 3.0, 12.0), ("q", 4.0, 3.0, 12.0)], rows: &[("@tiling (p,q)", false)] },
    Y3Sample { name: "アポロニウス", defs: "", sliders: &[("n", 5.0, 0.0, 8.0)], rows: &[("@apollonius (n)", false)] },
];

/// サンプルの 1 行を描く（誤りなら誤りの文）。説明と、値の行なら値
fn sample_row(defs: &str, src: &str, params: &[(&str, f64)], upper: bool) -> Result<(String, Option<f64>), String> {
    let model = u32::from(upper);
    // パラメータの名前は添字の _ を除いたもの（a_1 は a1。画面の param と同じ）
    let params: Vec<(String, f64)> = params.iter().map(|(n, v)| (n.replace('_', ""), *v)).collect();
    {
        let mut ps = graph_core::eval::Params::new();
        for (n, v) in &params {
            ps.insert(n.clone(), C::new(*v, 0.0));
        }
        let _d = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &ps));
        set_model(model);
        let r = graph_core::equation::compile_with(src, &ps, &graph_core::equation::Space::standard());
        set_model(0);
        r?;
    }
    definitions(defs);
    graph_core::hyperbolic_style(model);
    let names = params.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>().join(",");
    let values: Vec<f64> = params.iter().flat_map(|(_, v)| [*v, 0.0]).collect();
    let m = plot(
        src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "t", &[0.0, 1.0], &names, &values, "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16,
        &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("描けない: {src}"));
    definitions("");
    let v = m.values();
    let value = (v.len() >= 7 && v[0] == 1.0).then(|| v[5]);
    Ok((m.kind(), value))
}

/// 完了の条件（Y3）: 群「双曲幾何」のサンプルが全部描け、スライダーを 1 つずつ端（最小・最大）にしても、
/// 点（2 つのスライダーの組）を範囲の 4 隅に置いても、描く行・値の行が誤りにならない（スライダーの範囲は目安で、
/// 範囲の外へのドラッグは画面の条件の行で止める。四隅は円板の中 |z| ≈ 0.976）
#[test]
fn y3_samples_draw_at_slider_ends() {
    for s in Y3_SAMPLES {
        let base: Vec<(&str, f64)> = s.sliders.iter().map(|&(n, v, _, _)| (n, v)).collect();
        let mut cases = vec![base.clone()];
        for (k, &(_, _, lo, hi)) in s.sliders.iter().enumerate() {
            for end in [lo, hi] {
                let mut c = base.clone();
                c[k].1 = end;
                cases.push(c);
            }
        }
        // 点の組（名前が _1・_2 で終わる 2 つ続きのスライダー）を 4 隅に
        for k in (0..s.sliders.len().saturating_sub(1)).filter(|&k| s.sliders[k].0.ends_with("_1") && s.sliders[k + 1].0.ends_with("_2")) {
            let ((_, _, x0, x1), (_, _, y0, y1)) = (s.sliders[k], s.sliders[k + 1]);
            for (x, y) in [(x0, y0), (x0, y1), (x1, y0), (x1, y1)] {
                let mut c = base.clone();
                c[k].1 = x;
                c[k + 1].1 = y;
                cases.push(c);
            }
        }
        // {p, q} は 4 隅も（{3, 3} は球の正四面体、{12, 12} は頂点が縁に近い双曲）
        if s.sliders.len() == 2 && s.sliders[0].0 == "p" {
            for (p, q) in [(3.0, 3.0), (3.0, 12.0), (12.0, 3.0), (12.0, 12.0)] {
                cases.push(vec![("p", p), ("q", q)]);
            }
        }
        for c in &cases {
            for &(src, upper) in s.rows {
                let (kind, value) = sample_row(s.defs, src, c, upper).unwrap_or_else(|e| panic!("{}: {src} が誤り（{c:?}）: {e}", s.name));
                if src.contains("@hangle") {
                    let v = value.unwrap_or_else(|| panic!("{}: {src} が値にならない（{c:?}）: {kind}", s.name));
                    assert!(v.is_finite() && v > 0.0 && v < PI, "{}: {src} = {v}（{c:?}）", s.name);
                }
            }
        }
    }
    // 値の確かめ: 円板の三角形の角の和 + 面積 = π。描く行も、名前の点（点の定義の行 A = (a_1, a_2)）を読む（hangle と同じく。
    // 前は展開する前の名前のままで組に見えず「点は複素数か組 (x, y) で書いてください」だった）。組を直接書いたものと同じ多角形
    let s = &Y3_SAMPLES[0];
    let base: Vec<(&str, f64)> = s.sliders.iter().map(|&(n, v, _, _)| (n, v)).collect();
    let (_, sum) = sample_row(s.defs, ANGLES, &base, false).unwrap();
    let (_, area) = sample_row(s.defs, s.rows[2].0, &base, false).unwrap();
    assert!((sum.unwrap() + area.unwrap() - PI).abs() < 1e-12);
    let named_defs = "A=(a_1,a_2)\nB=(b_1,b_2)\nC=(c_1,c_2)";
    let (named, _) = sample_row(named_defs, "@hpolygon (A,B,C)", &base, false).unwrap();
    let (named_sum, _) = sample_row(named_defs, "@hangle (B,A,C)+ @hangle (A,B,C)+ @hangle (A,C,B)", &base, false).unwrap();
    assert!(!named_sum.starts_with("複素平面"), "{named_sum}");
    assert_eq!(sample_row(named_defs, "@hline (A,B)", &base, false).unwrap().0, "測地線（ポアンカレ円板）");
    let (direct, _) = sample_row("", "@hpolygon ((0.5, 0.1), (-0.4, 0.45), (-0.1, -0.6))", &[], false).unwrap();
    assert_eq!(named, direct);
    assert!(named.starts_with("双曲多角形（3 角形・角の和 1.724 = 98.78°・面積 1.4175"), "{named}");
    // {8, 8} の原点の八角形: 8 つの角の和が 2π（1 つの頂点に 8 枚）、面積 (8 − 2)π − 2π = 4π = −2πχ（χ = −2、穴 2 個のトーラス）
    let (oct, _) = sample_row(Y3_SAMPLES[7].defs, Y3_SAMPLES[7].rows[1].0, &[], false).unwrap();
    assert_eq!(oct, "双曲多角形（8 角形・角の和 6.2832 = 360°・面積 12.5664）");
    // 上半平面の三角形も角の和 + 面積 = π
    let s = &Y3_SAMPLES[8];
    let base: Vec<(&str, f64)> = s.sliders.iter().map(|&(n, v, _, _)| (n, v)).collect();
    let (_, sum) = sample_row(s.defs, UPPER_ANGLES, &base, true).unwrap();
    let (_, area) = sample_row(s.defs, s.rows[3].0, &base, true).unwrap();
    assert!((sum.unwrap() + area.unwrap() - PI).abs() < 1e-12);
    // 円板の外・実軸の下へ出すと誤り（画面では条件の行で止める）
    let e = sample_row("A=(a_1,a_2)", "@hpolygon (A,0,0.5i)", &[("a_1", 0.8), ("a_2", 0.7)], false).unwrap_err();
    assert!(e.starts_with("双曲平面の点は |p| < 1 にしてください"), "{e}");
    let e = sample_row("K=(k_1,k_2)", "@hline (K,i)", &[("k_1", 0.5), ("k_2", -0.1)], true).unwrap_err();
    assert!(e.starts_with("上半平面の模型の点は Im w > 0 にしてください"), "{e}");
}
