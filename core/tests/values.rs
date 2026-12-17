//! 定数の式の値（文書 2 `docs/plan-analysis.md` の V0）。頂点の座標（f32）ではなく、エンジンが f64 で返す値
use graph_core::{definitions, plot, MeshResult};

fn run_in(src: &str, defs: &str, flat: bool, rotation: &[f64]) -> Option<MeshResult> {
    definitions(defs);
    let r = std::panic::catch_unwind(|| {
        plot(
            src,
            &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0],
            40,
            24,
            "t",
            &[0.0, 5.0],
            "",
            &[],
            "",
            3,
            &[0, 1, 2],
            &[0.0; 3],
            &[f64::NAN; 6],
            "",
            &[],
            16,
            rotation,
            &[0.0; 5],
            0.0,
            0,
            false,
            flat,
            1,
            false,
            0,
        )
        .ok()
    });
    r.ok().flatten()
}

/// [形, 個数, 長さ, numeric, 全部の個数, (re, im)…]
fn values_in(src: &str, defs: &str, flat: bool, rotation: &[f64]) -> Vec<f64> {
    run_in(src, defs, flat, rotation).unwrap_or_else(|| panic!("{src} が描けない")).values()
}

fn values(src: &str) -> Vec<f64> {
    values_in(src, "", false, &[0.0; 10])
}

/// 1 つの数（実部, 虚部）と numeric
fn scalar(src: &str, defs: &str) -> (f64, f64, bool) {
    let v = values_in(src, defs, false, &[0.0; 10]);
    assert_eq!(&v[..3], &[1.0, 1.0, 1.0], "{src}: 数 1 つではない {v:?}");
    (v[5], v[6], v[3] == 1.0)
}

fn close(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * b.abs().max(1e-300)
}

#[test]
fn exact_arithmetic_is_not_numeric() {
    let (re, im, numeric) = scalar("1+2", "");
    assert_eq!((re, im, numeric), (3.0, 0.0, false));
    let (re, _, numeric) = scalar("sqrt(2)", "");
    assert!((re - std::f64::consts::SQRT_2).abs() <= f64::EPSILON * 2.0, "{re}");
    assert!(!numeric);
}

#[test]
fn values_outside_the_view_and_tiny_values_are_kept() {
    // 頂点は表示範囲の 3 倍（9）で止まり、10⁻⁵⁰ は f32 で 0 になる。値は f64 のまま
    let (v, _, _) = scalar("π 10^(8)", "");
    assert!(close(v, 314159265.35897931, 1e-15), "{v}");
    let (v, _, _) = scalar("10^(50)", "");
    assert!(close(v, 1e50, 1e-15), "{v}");
    // 整数乗は powi（2 乗の繰り返し）なので、10⁻⁵⁰ は相対 5 × 10⁻¹⁵ ずれる（計算の道は変えない。0 章の「計画との違い」）
    let (v, _, _) = scalar("10^(-50)", "");
    assert!(close(v, 1e-50, 1e-14), "{v}");
}

#[test]
fn complex_values() {
    let (re, im, _) = scalar("1+2i", "");
    assert_eq!((re, im), (1.0, 2.0));
    let (re, im, _) = scalar("e^(i π/3)", "");
    assert!((re - 0.5).abs() < 1e-15 && (im - 0.8660254037844386).abs() < 1e-15, "{re} {im}");
    // ln(−1) + 0i = πi（i を書いた式。ln(−1) だけなら実数の式なので、文書 22 の D11 で実数の値にならない）
    let (re, im, _) = scalar("ln(-1)+0i", "");
    assert!(re.abs() < 1e-15 && (im - std::f64::consts::PI).abs() < 1e-15, "{re} {im}");
}

#[test]
fn lists_and_tuples() {
    // リスト [1, 4, 9]
    assert_eq!(values("[1,2,3]^2"), vec![3.0, 3.0, 1.0, 0.0, 3.0, 1.0, 0.0, 4.0, 0.0, 9.0, 0.0]);
    // 組 (4, 6)
    assert_eq!(values("(1,2) + (3,4)"), vec![2.0, 1.0, 2.0, 0.0, 1.0, 4.0, 0.0, 6.0, 0.0]);
    // 勾配の点での値 (4, 1, 0)
    let v = values("@at(@grad(x^2 y), x, 1, y, 2)");
    assert_eq!(&v[..5], &[2.0, 1.0, 3.0, 0.0, 1.0], "{v:?}");
    let comps: Vec<f64> = v[5..].chunks(2).map(|c| c[0]).collect();
    assert!(comps.iter().zip([4.0, 1.0, 0.0]).all(|(a, b)| (a - b).abs() < 1e-12), "{comps:?}");
    // 組のリスト（組の中のリストを展開した形）
    assert_eq!(values("([1,2], 3)"), vec![4.0, 2.0, 2.0, 0.0, 2.0, 1.0, 0.0, 3.0, 0.0, 2.0, 0.0, 3.0, 0.0]);
    // 長いリストは先頭 64 個と全部の個数
    let long = format!("[{}]", (1..=200).map(|k| k.to_string()).collect::<Vec<_>>().join(","));
    let v = values(&long);
    assert_eq!(&v[..5], &[3.0, 64.0, 1.0, 0.0, 200.0], "{:?}", &v[..5]);
    assert_eq!(v.len(), 5 + 2 * 64);
    assert_eq!(v[5 + 2 * 63], 64.0);
}

#[test]
fn defined_functions() {
    assert_eq!(scalar("f(2)", "f(x) = x^2"), (4.0, 0.0, false));
    assert_eq!(scalar("g(1,2)", "g(x,y) = x y"), (2.0, 0.0, false));
}

#[test]
fn numeric_procedures_are_marked() {
    let (v, _, numeric) = scalar("@int(t,0,1) t^2", "");
    assert!((v - 1.0 / 3.0).abs() < 1e-14 && numeric, "{v}");
    let (v, _, numeric) = scalar("@sum(k,1,∞) 1/k^2", "");
    assert!((v - std::f64::consts::PI.powi(2) / 6.0).abs() < 1e-11 && numeric, "{v}");
    // 極限だけの行（Plot::Limit）
    let (v, _, numeric) = scalar("@lim(x,0) sin(x)/x", "");
    assert!((v - 1.0).abs() < 1e-12 && numeric, "{v}");
    // 有限の和は数値の手続きではない
    let (v, _, numeric) = scalar("@sum(k,1,10) k", "");
    assert_eq!((v, numeric), (55.0, false));
}

#[test]
fn non_finite_values_are_returned() {
    if let Some(m) = run_in("1/0", "", false, &[0.0; 10]) {
        let v = m.values();
        assert_eq!(&v[..3], &[1.0, 1.0, 1.0]);
        assert!(!v[5].is_finite() || !v[6].is_finite(), "{v:?}");
    }
}

#[test]
fn expressions_with_coordinates_have_no_value() {
    assert!(values("x + 1").is_empty());
    assert!(values("e^(i t)").is_empty());
    assert!(values("[x, 1]").is_empty());
    // 定義の行・パラメータの定義の行も値を出さない（値は定義の側にある）
    assert!(values("a = 2").is_empty());
}

#[test]
fn same_value_in_2d_and_rotated_views() {
    let flat = values_in("1+2", "", true, &[0.0; 10]);
    assert_eq!(&flat[..], &[1.0, 1.0, 1.0, 0.0, 1.0, 3.0, 0.0]);
    let mut rot = [0.0; 10];
    rot[0] = 0.7;
    rot[3] = -0.4;
    let turned = values_in("1+2", "", false, &rot);
    assert_eq!(turned, flat);
}

#[test]
fn plus_minus_gives_two_values() {
    assert_eq!(values("1 ± 2"), vec![3.0, 2.0, 1.0, 0.0, 2.0, 3.0, 0.0, -1.0, 0.0]);
}

/// 有限の区間の激しく振動する積分 ∫_0^b sin(x²) dx（≈ √(π/8) − cos(b²)/(2b)）。振動の回数が多すぎて値が出せないのはよいが、
/// 有限の区間に「上の端までの積分が振動し続けて、極限がありません」と言わない（b = 1000 は「計算の回数の上限」で通る）。
/// 「収束しません」を止めただけだと、b = 2000・5000・10⁴ は誤差の見積もりの注意つきで意味の無い値（−0.52・4.4・−15）を出していた
#[test]
fn long_finite_oscillatory_integral_is_not_called_divergent() {
    for b in [1000.0f64, 2000.0, 5000.0, 10000.0, 1e6] {
        let src = format!("@int(x,0,{b}) sin(x^2)");
        let want = (std::f64::consts::PI / 8.0).sqrt() - (b * b).cos() / (2.0 * b);
        definitions("");
        match graph_core::equation::compile_with(&src, &graph_core::eval::Params::new(), &graph_core::equation::Space::standard()) {
            Err(e) => assert!(!e.contains("収束しません") && !e.contains("極限がありません"), "{src}: 有限の区間なのに「{e}」"),
            Ok(_) => {
                let v = values(&src);
                assert!(v.len() == 7 && (v[5] - want).abs() < 1e-6, "{src}: 値も誤りも無い・違う値 {v:?}（{want}）");
            }
        }
    }
}

/// #263: 値が ±∞・定義されない式は、虚部を NaN にせず実数の値で返す（画面が「値が実数になりません。⚙ の複素数の色分けで…」と言わないように）。
/// Γ(172) は複素数の道では ∞ + NaN i、0/0 は NaN + NaN i になっていた
#[test]
fn infinite_and_undefined_values_are_real() {
    for (src, want) in [("gamma(172)", f64::INFINITY), ("100000!", f64::INFINITY), ("10^308*10", f64::INFINITY)] {
        let v = values(src);
        assert!(v.len() == 7 && v[5] == want && v[6] == 0.0, "{src}: {v:?}");
    }
    // 定義されない（1/0 は左右で ±∞ が違うので、定義されないでよい）
    for src in ["0/0", "1/0"] {
        let v = values(src);
        assert!(v.len() == 7 && v[5].is_nan() && v[6] == 0.0, "{src}: {v:?}");
    }
    // 複素数の値はそのまま（i を書いた式。実数の式の sqrt(-4) は文書 22 の D11 で実数の値にならない）
    let v = values("sqrt(-4)+0i");
    assert!(v.len() == 7 && v[5] == 0.0 && v[6] == 2.0, "sqrt(-4)+0i: {v:?}");
}

/// #263: 等式の行 y = 1/a（a = 0）は値の行が無いので、値がどこでも定義されないことを `undefined_note` で知らせる
/// （画面はこれを「値が実数になりません」の代わりに出す）。値が複素数の行・描ける行は空
#[test]
fn undefined_note_for_explicit_rows() {
    let note = |src: &str, a: f64, flat: bool| {
        definitions("");
        let m = plot(
            src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "t", &[0.0, 5.0], "a", &[a, 0.0], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16,
            &[0.0; 10], &[0.0; 5], 0.0, 0, false, flat, 1, false, 0,
        )
        .unwrap_or_else(|_| panic!("{src} が描けない"));
        m.undefined_note()
    };
    let want = "a = 0 では、値がどこでも定義されません（0 で割る・値が無限大になるなど）";
    for flat in [false, true] {
        assert_eq!(note("y = 1/a", 0.0, flat), want);
        assert_eq!(note("z = 1/a", -0.0, flat), want, "−0 も 0 と書く");
        assert_eq!(note("y = 1/a", 2.0, flat), "");
        assert_eq!(note("z = sqrt(-1-x^2)", 0.0, flat), "", "値が複素数");
        assert_eq!(note("y = 1/x", 0.0, flat), "");
    }
    assert_eq!(note("y = 1/a", 0.5, false), "");
    assert_eq!(note("z = ln(a*0)", 1.5, false), "a = 1.5 では、値がどこでも定義されません（0 で割る・値が無限大になるなど）");
}
