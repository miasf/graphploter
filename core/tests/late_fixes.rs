//! 残っていた誤りと遅い行のまとめ直し（2026-12-25。`docs/debug-log.md` の終わり）: 積分の取り除ける穴・0 で割る番号の項・
//! 名前だけで書いた場の積・複素数の中身の面積分・重い条件と有限集合・等比の形の無限積・使ったスライダー

use graph_core::equation::Space;
use graph_core::eval::Params;
use graph_core::{definitions, mesh, plot, MeshResult};
use num_complex::Complex64 as C;

const VIEW: [f64; 6] = [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0];

/// 画面と同じ入口で描く
fn drawn(src: &str, defs: &str, ps: &[(&str, f64)], view: [f64; 6]) -> MeshResult {
    mesh::set_fixed_timing(true);
    let tau = std::f64::consts::TAU;
    let names: Vec<&str> = ps.iter().map(|p| p.0).collect();
    let values: Vec<f64> = ps.iter().flat_map(|p| [p.1, 0.0]).collect();
    definitions(defs);
    let r = plot(
        src, &view, 100, 60, "t,u,v", &[0.0, tau, 0.0, tau, 0.0, tau], &names.join(","), &values, "", 3, &[0, 1, 2], &[0.0; 3],
        &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
    );
    r.unwrap_or_else(|_| panic!("{src}"))
}

/// 行の種類の文か、誤りの文
fn kind(src: &str, defs: &str, ps: &[(&str, f64)]) -> Result<String, String> {
    mesh::set_fixed_timing(true);
    let params: Params = ps.iter().map(|(n, v)| (n.to_string(), C::new(*v, 0.0))).collect();
    let mut rows = [src.to_string()];
    let _defs = graph_core::generic::install(defs, &mut rows, &params)?;
    graph_core::views::look(&rows[0], &params, &Space::standard(), VIEW, true, "").map(|l| l.kind)
}

/// 式 1 つの値
fn value(src: &str, defs: &str, ps: &[(&str, f64)]) -> C {
    let params: Params = ps.iter().map(|(n, v)| (n.to_string(), C::new(*v, 0.0))).collect();
    let mut rows = [src.to_string()];
    let _defs = graph_core::generic::install(defs, &mut rows, &params).unwrap();
    let e = graph_core::expand::expand(&graph_core::parser::parse_with(&rows[0], &graph_core::expand::names()).unwrap(), &params).unwrap_or_else(|e| panic!("{src}: {e}"));
    let p = graph_core::eval::Program::compile_with(&e, &[], &params).unwrap();
    let mut out = [C::new(0.0, 0.0)];
    p.eval_batch(&[], &mut out);
    out[0]
}

/// 曲線の、横が x にいちばん近い頂点の高さ
fn height(m: &MeshResult, x: f64) -> f64 {
    let ps = m.positions();
    let p = ps.chunks_exact(3).filter(|p| p[0].is_finite()).min_by(|a, b| (f64::from(a[0]) - x).abs().total_cmp(&(f64::from(b[0]) - x).abs())).unwrap();
    assert!((f64::from(p[0]) - x).abs() < 0.05, "x = {x} のそばに点が無い");
    f64::from(p[1])
}

// ---------------------------------------------------------------- 1. 積分の取り除ける穴

#[test]
fn integrals_over_a_removable_point_have_no_hole() {
    // (式, 点と値の組)
    let rows: [(&str, [(f64, f64); 2]); 8] = [
        ("y=@int(t,0,x)((sin t)/(t))", [(0.0, 0.0), (5.0, 1.549_931)]),
        ("y=@int(t,0,x)((1-cos t)/(t^(2)))", [(0.0, 0.0), (0.05, 0.024_999)]),
        // (t²−1)/(t−1) = t + 1
        ("y=@int(t,1,x)((t^(2)-1)/(t-1))", [(1.0, 0.0), (3.0, 6.0)]),
        ("y=@int(t,0,x)((e^(t)-1)/(t))", [(0.0, 0.0), (1.0, 1.317_902)]),
        // 穴の外から始まる積分（和の点が穴に重なる x ごとに白丸が出ていた）
        ("y=@int(t,-2,x)((sin t)/(t))", [(-2.0, 0.0), (0.0, 1.605_413)]),
        ("y=@int(t,x,0)((sin(3t))/(2t))", [(0.0, 0.0), (1.0, -0.924_326)]),
        // 端で中身が大きくなるが、積分できる: x ln x − x・2√x
        ("y=@int(t,0,x)(ln t)", [(0.0, 0.0), (1.0, -1.0)]),
        ("y=@int(t,0,x)(1/sqrt(t))", [(0.0, 0.0), (4.0, 4.0)]),
    ];
    for (src, points) in rows {
        let mut m = drawn(src, "", &[], VIEW);
        assert_eq!(m.take_holes().len(), 0, "{src}: 白丸");
        for (x, y) in points {
            let got = height(&m, x);
            // 横のずれ（±0.05 まで）の分も許す
            let ps = m.positions();
            let near = ps.chunks_exact(3).filter(|p| (f64::from(p[0]) - x).abs() < 0.06).map(|p| f64::from(p[1]));
            let (lo, hi) = near.fold((got, got), |(a, b), v| (a.min(v), b.max(v)));
            assert!(lo - 1e-3 <= y && y <= hi + 1e-3, "{src}: x = {x} で {got}（要る {y}）");
        }
    }
}

#[test]
fn points_that_are_really_undefined_stay_undefined() {
    for src in ["y=@int(t,0,x)(1/t)", "y=@int(t,0,x)((cos t)/(t))", "y=@int(t,1,x)(1/(t-1))", "y=@int(t,0,x)((sin t)/(t^(2)))", "y=@int(t,1,x)((t^(2)+1)/(t-1))"] {
        assert!(kind(src, "", &[]).is_err_and(|e| e.contains("発散")), "{src}");
    }
    // 積分しない関数の穴・端の式の穴は、そのまま
    for src in ["y=(sin x)/(x)", "y=(x^(2)-1)/(x-1)", "y=@int(t,0,(x^(2)-1)/(x-1))(t)"] {
        assert_eq!(drawn(src, "", &[], VIEW).take_holes().len(), 3, "{src}");
    }
}

/// 名前を付けた関数・スライダーの入った中身でも。微分は中身そのもの
#[test]
fn a_named_sine_integral_can_be_used() {
    let defs = "S(x)=@int(t,0,x)((sin(a t))/(t))";
    let mut m = drawn("y=S(x)", defs, &[("a", 2.0)], VIEW);
    assert_eq!(m.take_holes().len(), 0);
    assert!(m.used_params().split(',').any(|p| p == "a"));
    assert_eq!(value("S(0)", defs, &[("a", 2.0)]).re, 0.0);
    assert!((value("S(1)", defs, &[("a", 2.0)]).re - 1.605_412_976_8).abs() < 1e-9);
}

// ---------------------------------------------------------------- 4. 0 で割る番号の項

#[test]
fn terms_that_divide_by_zero_are_not_drawn() {
    // (式, 決まらない番号)
    for (src, gone) in [("a_(m)=(1+1/m)^(m)", 0.0f32), ("a_(n)=(1-2/n)^(n)", 0.0), ("b_(k)=1/(k-3)", 3.0), ("c_(k)=e^(-1/(k-2))", 2.0), ("d_(n)=1/(1+1/n)", 0.0)] {
        let m = drawn(src, src, &[], VIEW);
        let ps = m.positions();
        let drawn_at = |x: f32| ps.chunks_exact(3).any(|p| p[0].is_finite() && (p[0] - x).abs() < 0.02);
        assert!(!drawn_at(gone), "{src}: {gone} の点がある");
        assert!(drawn_at(5.0), "{src}: 5 の点が無い");
        let k = m.kind();
        assert!(k.contains(&format!("{gone} の項は、0 で割る式になって決まらない")), "{src}: {k}");
    }
    // 決まる項は、0 でも今までどおり
    for src in ["a_(n)=(1+n)^(n)", "a_(n)=1/(n+1)", "a_(n)=n/(n+2)", "a_(n)=@cases(1,n=0;1/n)", "a_(n)=0^(n)"] {
        let m = drawn(src, src, &[], VIEW);
        assert!(m.positions().chunks_exact(3).any(|p| p[0].abs() < 0.02), "{src}: 0 の点が無い");
        assert!(!m.kind().contains("決まらない"), "{src}: {}", m.kind());
    }
}

// ---------------------------------------------------------------- 5. 名前だけの場

#[test]
fn fields_may_be_multiplied_by_name() {
    // f = x² + y、g = xyz + z²、Δg = 2、∇f·∇g = 2xyz + xz
    let defs = "f(x,y,z)=x^(2)+y\ng(x,y,z)=xyz+z^(2)";
    let at = |row: &str, call: &str| value(call, &format!("{defs}\n{row}"), &[]).re;
    assert_eq!(at("h(x,y,z)=f @lap g", "h(1,2,3)"), 6.0);
    assert_eq!(at("h(x,y,z)=f(x,y,z) @lap g(x,y,z)", "h(1,2,3)"), 6.0);
    // Δ(fg) と f Δg は違う
    assert_eq!(at("h(x,y,z)=g @lap f", "h(1,2,3)"), 30.0);
    assert_eq!(at("h(x,y,z)=fg", "h(1,2,3)"), 45.0);
    assert_eq!(at("h(x,y,z)=f+2g", "h(1,2,3)"), 33.0);
    assert_eq!(at("h(x,y,z)=f-2g", "h(1,2,3)"), -27.0);
    // 平面の場
    assert_eq!(value("m(2,3)", "p(x,y)=x y\nq(x,y)=x^(2)+y^(2)\nm(x,y)=p @lap q", &[]).re, 24.0);
    // 関数の値になる式の後ろの組は、引数の当てはめ: (f + 2f)(2, 3) = 3f(2, 3)、(φ∘p)(2, 3) = φ(p(2, 3))
    assert_eq!(value("(p+2p)(2,3)", "p(x,y)=x-y", &[]).re, -3.0);
    assert_eq!(value("m(2,3)", "p(x,y)=x-y\nm(x,y)=(p+2p)(y,x)", &[]).re, 3.0);
    assert_eq!(value("m(2,3)", "h(t)=t^(2)+1\np(x,y)=x-2y\nm(x,y)=(h∘p)(x,y)", &[]).re, 17.0);
    // 引数の順が座標と違うときは、取り違えずに断る
    assert!(kind("m(2,3)", "p(x,y)=x-y\nm(y,x)=2p", &[]).is_err());
}

// ---------------------------------------------------------------- 8. 速さ（答えは変えない）

#[test]
fn a_heavy_condition_on_a_finite_set_is_checked_at_its_points() {
    let perfect = "{Perfect} (n):⇔@sumset(d; d∣n) d=2n";
    let list = |n: i64| (1..=n).map(|k| k.to_string()).collect::<Vec<_>>().join(",");
    let set = |cond: &str, defs: &str, n: i64| kind(&format!("⦃n∣(n∈⦃{}⦄)∧({cond})⦄", list(n)), defs, &[]).unwrap();
    assert!(set("{Perfect} (n)", perfect, 30).contains("2 個: 6, 28"));
    assert!(set("{Perfect} (n)", perfect, 5).contains("空集合"));
    // 過剰数（12, 18, 20, 24, 30）と、2 の累乗（約数の和が 2n − 1）
    assert!(set("@sumset(d; d∣n) d>2n", "", 30).contains("5 個: 12, 18, 20, 24, 30"));
    assert!(set("@sumset(d; d∣n) d=2n-1", "", 20).contains("5 個: 1, 2, 4, 8, 16"));
}

#[test]
fn geometric_products_match_the_series() {
    // 1/(x; x)_∞ = 1 + x + 2x² + 3x³ + 5x⁴ + …（分割数）
    let mut p = [0.0f64; 400];
    p[0] = 1.0;
    for k in 1..400 {
        for n in k..400 {
            p[n] += p[n - k];
        }
    }
    let series = |x: f64| p.iter().rev().fold(0.0, |a, c| a * x + c);
    let rows = [
        ("1/(@qpoch(x,x,∞))", 1.0),
        ("@prod(k,1,∞)(1/(1-x^(k)))", 1.0),
        ("@qpoch(x,x,∞)", -1.0),
        ("@prod(k,1,∞)((1-x^(k))^(2))", -2.0),
    ];
    for (row, power) in rows {
        for x in [-0.8, -0.3, 0.05, 0.5, 0.75] {
            let got = value("F(a)", &format!("F(x)={row}"), &[("a", x)]).re;
            let want = series(x).powf(power);
            assert!((got - want).abs() <= 1e-11 * want.abs(), "{row} x = {x}: {got}（要る {want}）");
        }
    }
    // オイラー: ∏(1 + x^k) = ∏ 1/(1 − x^{2k−1})。はじめの項が 1 から遠い積の符号も: ∏(1 − 5·x^k)
    for x in [-0.6, 0.3, 0.9] {
        let a = value("F(a)", "F(x)=@prod(k,1,∞)(1+x^(k))", &[("a", x)]).re;
        let b = value("F(a)", "F(x)=@prod(k,1,∞)(1/(1-x^(2k-1)))", &[("a", x)]).re;
        assert!((a - b).abs() <= 1e-11 * a.abs(), "{x}: {a}・{b}");
        let direct: f64 = (1..2000).map(|k| 1.0 - 5.0 * x.powi(k)).product();
        let c = value("F(a)", "F(x)=@prod(k,1,∞)(1-5x^(k))", &[("a", x)]).re;
        assert!((c - direct).abs() <= 1e-9 * direct.abs().max(1e-9), "{x}: {c}・{direct}");
    }
}

#[test]
fn complex_integrands_over_a_region() {
    let disk = "D=⦃(x,y)∣x^(2)+y^(2)<1⦄";
    let half = "D=⦃(x,y)∣x^(2)+y^(2)<1,x>0⦄";
    let pi = std::f64::consts::PI;
    // (中身, 領域, 値)
    for (f, d, want) in [
        ("2i", disk, C::new(0.0, 2.0 * pi)),
        ("3-i", disk, C::new(3.0 * pi, -pi)),
        // ∫(x² − y²) = 0・∫2xy = 0（半円板）、∫x² = π/8
        ("(x+iy)^(2)", half, C::new(0.0, 0.0)),
        ("(x^(2)+i x)", half, C::new(pi / 8.0, 2.0 / 3.0)),
        ("(x^(2)-i x)", half, C::new(pi / 8.0, -2.0 / 3.0)),
        // 打ち消し合う 2 つの部分: ∫(x² − y² + i y) = 0（半円板）
        ("x^(2)-y^(2)+i y", half, C::new(0.0, 0.0)),
        // 極座標の 1/r: ∫ = 2π
        ("i/(sqrt(x^(2)+y^(2)))", disk, C::new(0.0, 2.0 * pi)),
    ] {
        let got = value(&format!("@intset((x,y),(x,y)∈D; {{d_A}})({f})"), d, &[]);
        assert!((got - want).norm() < 1e-8, "{f}: {got}（要る {want}）");
    }
}

// ---------------------------------------------------------------- 7. 使ったスライダー

/// ▶ の途中の値は、丸めで 17 桁になる（−1.1 が −1.0999999999999999）。有理数の根を探す候補が何百万個にもなり、1 行 70 秒かかって、
/// 画面には前の値の点が残っていた
#[test]
fn long_decimals_do_not_stop_a_set_of_roots() {
    let defs = "g(x)=x^(2)+c\nP(f)=⦃x∣f(x)=x⦄";
    for (c, want) in [(-1.0999999999999999, "4 個"), (-1.0499999999999998, "4 個"), (-0.7000000000000001, "2 個"), (-0.75, "2 個"), (0.30000000000000004, "空集合")] {
        let k = kind("P(g∘g)", defs, &[("c", c)]).unwrap();
        assert!(k.contains(want), "c = {c}: {k}");
    }
    // 有理数の根は、桁が多くても正確に見つかる: (x − 1.0999999999999999)(x + 2) = 0
    let k = kind("⦃x∣(x-1.0999999999999999)(x+2)=0⦄", "", &[]).unwrap();
    assert!(k.contains("2 個: −2, "), "{k}");
}

/// 関数を渡した集合の行が、渡した関数の中のスライダーを使ったと言う（言わないと、動かしても描き直されない）
#[test]
fn a_set_made_from_a_passed_function_depends_on_its_slider() {
    let defs = "g(x)=x^(2)+c\nP(f)=⦃x∣f(x)=x⦄";
    for c in [-1.2, -0.8, -0.8, -0.75, -0.7, -1.2, -0.4, 0.1, 0.2, -0.75] {
        for src in ["P(g)", "P(g∘g)"] {
            let m = drawn(src, defs, &[("c", c)], [-2.5, 2.5, -2.5, 2.5, -2.5, 2.5]);
            assert!(m.used_params().split(',').any(|p| p == "c"), "{src} c = {c}: 使ったスライダー {:?}", m.used_params());
            assert!(m.used_defs().split(',').any(|p| p == "g"), "{src} c = {c}: 使った定義 {:?}", m.used_defs());
        }
    }
}
