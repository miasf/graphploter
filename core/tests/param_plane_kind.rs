//! 線形の系の平衡点の種類を説明に出す（文書 18 `docs/plan-param-plane.md` の PP6）

use graph_core::linear_kind::{self, LinearKind};
use graph_core::plot;

const D: [f64; 6] = [-4.0, 4.0, -3.0, 3.0, -3.0, 3.0];

/// 行 `src` を、スライダー `params`（名前, 値）を付けて 2D（`flat`）か 3D で描き、説明を返す
fn kind_of(src: &str, init: &str, params: &[(&str, f64)], flat: bool) -> String {
    graph_core::definitions("");
    graph_core::ode_init(init);
    graph_core::ode_start("", false);
    let names: Vec<&str> = params.iter().map(|p| p.0).collect();
    let values: Vec<f64> = params.iter().flat_map(|p| [p.1, 0.0]).collect();
    let Ok(m) = plot(src, &D, 40, 24, "", &[], &names.join(","), &values, "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, flat, 1, false, 0) else {
        panic!("{src} が描けない");
    };
    m.kind().to_string()
}

const ODE: &str = "x'=y, y'=-qx+py";
const FIELD: &str = "(y, -qx+py)";
/// 初期値の欄は空（座標は 1 の 1 本）
const INIT: &str = "";

/// 完了の条件の表: (p, q)・説明に出る文
const TABLE: [((f64, f64), &str); 8] = [
    ((0.0, -1.0), "原点: 鞍点（τ = 0、Δ = −1、固有値 1, −1）"),
    ((-3.0, 2.0), "原点: 安定な結節点（τ = −3、Δ = 2、固有値 −1, −2）"),
    ((3.0, 2.0), "原点: 不安定な結節点（τ = 3、Δ = 2、固有値 2, 1）"),
    ((-2.0, 5.0), "原点: 安定な渦状点（τ = −2、Δ = 5、固有値 −1 ± 2i）"),
    ((2.0, 5.0), "原点: 不安定な渦状点（τ = 2、Δ = 5、固有値 1 ± 2i）"),
    ((0.0, 4.0), "原点: 渦心点（中心。τ = 0 の境目。τ = 0、Δ = 4、固有値 ±2i）"),
    ((-2.0, 1.0), "原点: 安定な退化した結節点（τ² = 4Δ の境目。τ = −2、Δ = 1、固有値 −1（重解））"),
    ((1.0, 0.0), "原点: 平衡点が原点を通る直線に並ぶ（Δ = 0 の境目。τ = 1、Δ = 0、固有値 1, 0）"),
];

#[test]
fn table_of_kinds_for_ode_and_field() {
    for ((p, q), text) in TABLE {
        let params = [("p", p), ("q", q)];
        // 常微分方程式の行: 今の説明（解曲線 1 本）の後ろに足すだけ。2D でも 3D でも
        for flat in [true, false] {
            let k = kind_of(ODE, INIT, &params, flat);
            assert_eq!(k, format!("常微分方程式の解曲線 · {text}"), "(p, q) = ({p}, {q}), flat = {flat}");
        }
        // 2D のベクトル場の行
        let k = kind_of(FIELD, "", &params, true);
        assert!(k.starts_with("ベクトル場 · ") && k.ends_with(&format!(" · {text}")), "(p, q) = ({p}, {q}): {k}");
    }
}

#[test]
fn star_node_and_zero_matrix() {
    assert_eq!(kind_of("x'=-2x, y'=-2y", INIT, &[], true), "常微分方程式の解曲線 · 原点: 安定な星状の結節点（τ² = 4Δ の境目。τ = −4、Δ = 4、固有値 −2（重解））");
    assert_eq!(kind_of("(x, y)", "", &[], true).rsplit(" · ").next(), Some("原点: 不安定な星状の結節点（τ² = 4Δ の境目。τ = 2、Δ = 1、固有値 1（重解））"));
    assert_eq!(kind_of("x'=0, y'=0", INIT, &[], true), "常微分方程式の解曲線 · 平衡点: すべての点（行列が 0）");
}

/// 1 次式でない系・時間を使う系・原点で 0 でない系・1 本の形・3D の場・3 状態は、種類を出さない
#[test]
fn no_kind_when_not_linear() {
    for src in ["x'=y, y'=-sin(x)", "x'=y, y'=-x+cos(t)", "x'=y+1, y'=-x", "x'=y, y'=-x+x^3", "x'=y, y'=-abs(x)", "x'=y, y'=-sin(pi x)/pi", "x'=y+1-cos(16pi x), y'=-x", "x'=y+sin(1024pi x), y'=-x-y"] {
        let k = kind_of(src, INIT, &[], true);
        assert!(k.starts_with("常微分方程式") && !k.contains("原点") && !k.contains("平衡点"), "{src}: {k}");
    }
    let k = kind_of("y''=-y", "", &[], true);
    assert!(!k.contains("原点"), "1 本の形: {k}");
    let k = kind_of("x'=y, y'=-x, z'=-z", "(1, 0, 0)", &[], false);
    assert!(!k.contains("原点"), "3 状態: {k}");
    let k = kind_of("(y, -sin(x))", "", &[], true);
    assert!(k.starts_with("ベクトル場") && !k.contains("原点"), "{k}");
    let k = kind_of("(-y, x)", "", &[], false);
    assert!(k.starts_with("ベクトル場") && !k.contains("原点"), "3D の場: {k}");
}

/// 境目は相対の許し幅で決まる: 成分の大きさの 1e-9 倍より小さいずれは境目、大きいずれは境目でない
#[test]
fn boundaries_use_relative_tolerance() {
    let k = |a: [[f64; 2]; 2]| linear_kind::classify_linear(a, linear_kind::TOL).kind;
    assert_eq!(k([[0.0, 1.0], [-1.0, -2.0 + 1e-12]]), LinearKind::Degenerate { stable: true, star: false });
    assert_eq!(k([[0.0, 1.0], [-1.0, -2.0 + 1e-6]]), LinearKind::Spiral { stable: true });
    assert_eq!(k([[0.0, 1.0], [-1.0, -2.0 - 1e-6]]), LinearKind::Node { stable: true });
    assert_eq!(k([[0.0, 1e8], [1e-20, 1.0]]), LinearKind::Line);
    assert_eq!(k([[3e-12, 1.0], [-4.0, 0.0]]), LinearKind::Center);
    // スライダーの小数（0.1 など）でも、成分の値はそのまま（原点の刻み 1 の中心差分）
    let k = kind_of(ODE, INIT, &[("p", -0.2), ("q", 0.01)], true);
    assert!(k.ends_with("原点: 安定な退化した結節点（τ² = 4Δ の境目。τ = −0.2、Δ = 0.01、固有値 −0.1（重解））"), "{k}");
}

/// 追加の時間は 1 行あたり 0.1 ms 以内
#[test]
fn time_per_row() {
    graph_core::definitions("");
    let plot = graph_core::equation::compile("x'=y, y'=2x-3y").unwrap();
    let field = graph_core::equation::compile_with(FIELD.replace('q', "2").replace('p', "(-3)").as_str(), &Default::default(), &graph_core::equation::Space::standard()).unwrap();
    let n = 2000;
    let mut best = f64::INFINITY;
    for _ in 0..5 {
        let t = std::time::Instant::now();
        for _ in 0..n {
            assert!(linear_kind::note(std::hint::black_box(&plot), true).is_some());
            assert!(linear_kind::note(std::hint::black_box(&field), true).is_some());
        }
        best = best.min(t.elapsed().as_secs_f64() * 1e3 / (2 * n) as f64);
    }
    println!("種類の判定: 1 行 {best:.4} ms");
    assert!(best < 0.1, "{best} ms");
}
