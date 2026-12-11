//! 常微分方程式の厳密解への描き替え（文書 8 の OD2）: 厳密値の道の特殊解の一覧（`exact::ode::plot_spec`）を、
//! 描く道（`ode_exact` → `ode_built`）が数値解の代わりに使う。数値解と合わない・定義されない所では偽の線を描かない

use graph_core::exact;
use graph_core::plot;

const D: [f64; 6] = [-6.0, 6.0, -6.0, 6.0, -6.0, 6.0];

/// 厳密値の道の、描き替えの一覧（`ExactResult::ode_plot`）
fn spec(src: &str) -> String {
    let p = graph_core::eval::Params::new();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &p));
    exact::evaluate(src, &p).ode_plot
}

struct Drawn {
    kind: String,
    /// 点 (x, y) の列（NaN は線の切れ目）
    points: Vec<[f32; 2]>,
}

/// 初期値の欄 `init` を付け、厳密解の一覧 `exact` を渡して描く
fn draw(src: &str, init: &str, exact: &str) -> Drawn {
    graph_core::mesh::set_fixed_timing(true);
    graph_core::definitions("");
    graph_core::ode_init(init);
    graph_core::ode_start("", false);
    graph_core::ode_exact(exact);
    let m = plot(src, &D, 40, 24, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0)
        .unwrap_or_else(|_| panic!("{src} が描けない"));
    Drawn { kind: m.kind().to_string(), points: m.positions().chunks_exact(3).map(|p| [p[0], p[1]]).collect() }
}

/// 線の切れ目（NaN）で分けた解曲線（傾きの場の線分は 2 点なので除く）
fn curves(points: &[[f32; 2]]) -> Vec<Vec<[f32; 2]>> {
    points.split(|p| !p[0].is_finite()).map(|c| c.to_vec()).filter(|c| c.len() > 2).collect()
}

const EXACT: &str = "（厳密解で描いています）";

/// 完了の条件: y′ + y = x, y(0) = 1 は厳密解 y = x − 1 + 2e^{−x} で描き、数値解との差は表示範囲で数値解の精度の範囲。
/// 計画の「10⁻⁶ 以下」は、数値解（ドルマン・プリンス法。1 歩の許し 10⁻⁹ + 10⁻⁶|y|）の誤差が積み重なって届かない
/// （測って相対 1.1 × 10⁻⁵。差は数値解の側の誤差: 厳密解の点は式の値と 10⁻⁶ 以下で合う）ので、相対 2 × 10⁻⁵ で確かめる
#[test]
fn linear_switches_to_exact() {
    let s = spec("y'+y=x, y(0)=1");
    let line: Vec<&str> = s.lines().collect();
    assert_eq!(line.len(), 1, "{s}");
    let f: Vec<&str> = line[0].split('\t').collect();
    assert_eq!((f[0], f[1], f[2], f[3], f[5]), ("y", "x", "0.0", "1.0", "y=x-1+2e^{-x}"), "{s}");

    let numeric = draw("y'+y=x, y(0)=1", "", "");
    let exact = draw("y'+y=x, y(0)=1", "", &s);
    assert!(!numeric.kind.contains("厳密解"), "{}", numeric.kind);
    assert!(exact.kind.ends_with(EXACT), "{}", exact.kind);
    let (cn, ce) = (curves(&numeric.points), curves(&exact.points));
    assert_eq!(cn[0].len(), ce[0].len(), "同じ時刻の点で描く");
    let phi = |x: f64| x - 1.0 + 2.0 * (-x).exp();
    let mut checked = 0;
    let mut worst = (0.0f64, 0.0f32);
    for (a, b) in cn[0].iter().zip(&ce[0]) {
        assert_eq!(a[0], b[0]);
        // 厳密解の点は式の値（f32 に丸めた）
        let want = phi(b[0] as f64);
        assert!((b[1] as f64 - want).abs() <= 1e-6 * want.abs().max(1.0), "x = {}: {} ≠ {want}", b[0], b[1]);
        // 表示範囲の中で、数値解との差は数値解の精度の範囲（f32 の丸めの分を足す）
        if (D[2] as f32..=D[3] as f32).contains(&a[1]) {
            let r = ((a[1] - b[1]) as f64).abs() / (a[1] as f64).abs().max(1.0);
            if r > worst.0 {
                worst = (r, a[0]);
            }
            assert!(((a[1] - b[1]) as f64).abs() <= 2e-5 * (a[1] as f64).abs().max(1.0) + 1e-6, "x = {}: 数値解 {} 厳密解 {}", a[0], a[1], b[1]);
            checked += 1;
        }
    }
    eprintln!("数値解との差の最大（相対）: {:e}（x = {}）、{checked} 点", worst.0, worst.1);
    assert!(checked > 50, "{checked}");
    // 傾きの場はそのまま
    assert_eq!(numeric.points.len(), exact.points.len());
}

/// 解の爆発 y′ = y², y(0) = 1（y = 1/(1 − x)）: 極 x = 1 の向こうの枝（y < 0）は描かない
#[test]
fn blow_up_is_cut_at_the_pole() {
    let s = spec("y'=y^2, y(0)=1");
    assert!(s.contains("y=\\frac{1}{1-x}") || s.contains("y=-\\frac{1}{x-1}"), "{s}");
    let d = draw("y'=y^2, y(0)=1", "", &s);
    assert!(d.kind.ends_with(EXACT), "{}", d.kind);
    let c = &curves(&d.points)[0];
    assert!(c.iter().all(|p| p[0] < 1.0 && p[1] > 0.0), "極の向こうの点がある");
    // 極の近くまで描く（表示範囲の上の端を越える）
    assert!(c.iter().any(|p| p[1] > D[3] as f32));
    assert_eq!(curves(&d.points).len(), 1, "解曲線は 1 本");
}

/// 定義域の端・両側の極: y′ = 1/x, y(1) = 0（y = ln|x|）は x = 0 の向こう（x < 0 の枝）を描かない。
/// y′ = xy², y(0) = 1（y = 2/(2 − x²)）は極 ±√2 の間だけ（外側の枝 y < 0 を描かない）
#[test]
fn domain_end_is_cut() {
    let s = spec("y'=1/x, y(1)=0");
    assert!(s.contains("ln(abs(x))"), "{s}");
    let d = draw("y'=1/x, y(1)=0", "", &s);
    assert!(d.kind.ends_with(EXACT), "{}", d.kind);
    let c = curves(&d.points);
    assert_eq!(c.len(), 1);
    assert!(c[0].iter().all(|p| p[0] > 0.0), "x ≤ 0 の点がある");
    for p in &c[0] {
        let want = (p[0] as f64).ln();
        assert!((p[1] as f64 - want).abs() <= 1e-6 * want.abs().max(1.0), "x = {}", p[0]);
    }

    let s = spec("y'=x y^2, y(0)=1");
    let d = draw("y'=x y^2, y(0)=1", "", &s);
    assert!(d.kind.ends_with(EXACT), "{}", d.kind);
    let c = curves(&d.points);
    assert_eq!(c.len(), 1);
    let r = 2f32.sqrt();
    assert!(c[0].iter().all(|p| p[0].abs() < r && p[1] > 0.0), "極の外側の点がある");
    assert!(c[0].iter().any(|p| p[0] > 1.3) && c[0].iter().any(|p| p[0] < -1.3), "両側の極の近くまで描く");
}

/// 点の列が同じか（線の切れ目の NaN も同じ所に）
fn same(a: &[[f32; 2]], b: &[[f32; 2]]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(p, q)| p[0].to_bits() == q[0].to_bits() && p[1].to_bits() == q[1].to_bits())
}

/// 数値解と合わない式（違う解・古い式）・初期値の違う一覧は使わない（数値解のまま）
#[test]
fn mismatched_formula_stays_numeric() {
    let numeric = draw("y'+y=x, y(0)=1", "", "");
    // 式が違う（e^{-x} の係数が 3）
    let wrong = draw("y'+y=x, y(0)=1", "", "y\tx\t0.0\t1.0\tx-1+3*exp(-x)\ty=x-1+3e^{-x}\n");
    assert!(!wrong.kind.contains("厳密解"), "{}", wrong.kind);
    assert!(same(&wrong.points, &numeric.points));
    // 初期値が違う（欄を 2 にした直後の、y(0) = 1 の古い一覧）
    let stale = draw("y'+y=x", "2", &spec("y'+y=x, y(0)=1"));
    assert!(!stale.kind.contains("厳密解"), "{}", stale.kind);
    // 未知関数の名前が違う
    let other = draw("y'+y=x, y(0)=1", "", "z\tx\t0.0\t1.0\tx-1+2*exp(-x)\tz=x-1+2e^{-x}\n");
    assert!(!other.kind.contains("厳密解"));
    // 読めない行
    let junk = draw("y'+y=x, y(0)=1", "", "y\tx\tabc\n\t\t\n");
    assert!(same(&junk.points, &numeric.points));
}

/// 式が数値解より手前で定義されなくなる（数値解の点が 4 つ以上残る）なら、途中の穴かもしれないので数値解のまま
#[test]
fn undefined_before_numeric_end_stays_numeric() {
    // y′ = 1, y(0) = 0 の解 y = x を、|x| > 3 で定義されない形（0 の負のべき）で渡す
    let d = draw("y'=1, y(0)=0", "", "y\tx\t0.0\t0.0\tx+0^(1-(x/3)^2)\ty=x\n");
    assert!(!d.kind.contains("厳密解"), "{}", d.kind);
}

/// 解けない式（y′ = sin(xy)）・陰の形の特殊解・初期値の無い行は一覧が空（数値解のまま）
#[test]
fn no_spec_without_explicit_particular() {
    assert_eq!(spec("y'=\\sin(x y), y(0)=1"), "");
    assert_eq!(spec("y'=sin(x y), y(0)=1"), "");
    assert_eq!(spec("y'=2x y"), "", "初期値の無い一般解は描かない");
    // 陰の形（x²y + x + y² = C₁）
    assert_eq!(spec("(2x y+1)+(x^2+2y)y'=0, y(0)=1"), "");
}

/// 初期値のリスト: 値ごとの特殊解で、本数ぶん描き替える
#[test]
fn list_of_initial_values() {
    let s = spec("y'=y, y(0)=[0.5,1,2]");
    assert_eq!(s.lines().count(), 3, "{s}");
    let d = draw("y'=y, y(0)=[0.5,1,2]", "", &s);
    assert!(d.kind.contains("（3 本）") && d.kind.ends_with(EXACT), "{}", d.kind);
    // 2 本だけ合う一覧なら「3 本のうち 2 本」
    let two: String = s.lines().take(2).map(|l| format!("{l}\n")).collect();
    let d = draw("y'=y, y(0)=[0.5,1,2]", "", &two);
    assert!(d.kind.ends_with("（3 本のうち 2 本を厳密解で描いています）"), "{}", d.kind);
}

/// 一覧は次の 1 回の plot だけに効く
#[test]
fn spec_is_for_one_plot() {
    let s = spec("y'+y=x, y(0)=1");
    assert!(draw("y'+y=x, y(0)=1", "", &s).kind.ends_with(EXACT));
    graph_core::definitions("");
    graph_core::ode_init("");
    graph_core::ode_start("", false);
    let m = plot("y'+y=x, y(0)=1", &D, 40, 24, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0)
        .unwrap_or_else(|_| panic!("描けない"));
    assert!(!m.kind().contains("厳密解"));
}

/// 2 階の行（文書 8 の OD1）: 状態の全部の成分（y と y′）の初期値で突き合わせ、y を厳密解 y = cos x で描く
#[test]
fn second_order_switches_to_exact() {
    let src = "y''+y=0, y(0)=1, y'(0)=0";
    let s = spec(src);
    let f: Vec<&str> = s.lines().next().unwrap_or("").split('\t').collect();
    assert_eq!(f.get(..6), Some(&["y", "x", "0.0", "1.0,0.0", "cos(x)", "y=\\cos x"][..]), "{s}");
    let numeric = draw(src, "", "");
    let exact = draw(src, "", &s);
    assert!(!numeric.kind.contains("厳密解"), "{}", numeric.kind);
    assert!(exact.kind.ends_with(EXACT), "{}", exact.kind);
    let (cn, ce) = (curves(&numeric.points), curves(&exact.points));
    assert_eq!(cn[0].len(), ce[0].len(), "同じ時刻の点で描く");
    let mut checked = 0;
    for (a, b) in cn[0].iter().zip(&ce[0]) {
        assert_eq!(a[0], b[0]);
        let want = (b[0] as f64).cos();
        assert!((b[1] as f64 - want).abs() <= 1e-6, "x = {}: {} ≠ {want}", b[0], b[1]);
        assert!(((a[1] - b[1]) as f64).abs() <= 2e-5, "x = {}: 数値解 {} 厳密解 {}", a[0], a[1], b[1]);
        checked += 1;
    }
    assert!(checked > 50, "{checked}");
    // y′ の初期値が違う（欄の古い一覧）なら数値解のまま
    let stale = draw("y''+y=0, y(0)=1, y'(0)=1", "", &s);
    assert!(!stale.kind.contains("厳密解"), "{}", stale.kind);
}

/// 連立の行（文書 8 の OD1）: x′ = −y, y′ = x, x(0) = 1, y(0) = 0 の解曲線（相平面の単位円）を厳密解 (cos t, sin t) で描く
#[test]
fn system_switches_to_exact() {
    let src = "x'=-y, y'=x, x(0)=1, y(0)=0";
    let s = spec(src);
    let f: Vec<&str> = s.lines().next().unwrap_or("").split('\t').collect();
    assert_eq!(f.get(..5), Some(&["x,y", "t", "0.0", "1.0,0.0", "cos(t)"][..]), "{s}");
    assert_eq!(f.get(6), Some(&"sin(t)"), "{s}");
    let numeric = draw(src, "", "");
    let exact = draw(src, "", &s);
    assert!(!numeric.kind.contains("厳密解"), "{}", numeric.kind);
    // 線形の系なので、後ろに種類の文（文書 18 の PP6）が付く
    assert!(exact.kind.ends_with(&format!("{EXACT} · 原点: 渦心点（中心。τ = 0 の境目。τ = 0、Δ = 1、固有値 ±i）")), "{}", exact.kind);
    let ce = curves(&exact.points);
    assert!(ce[0].len() > 20, "{}", ce[0].len());
    for p in &ce[0] {
        let r = (p[0] as f64).hypot(p[1] as f64);
        assert!((r - 1.0).abs() <= 1e-6, "{p:?}");
    }
    // 片方の成分の式が無い一覧（x だけ）は使わない
    let only_x: String = s.lines().map(|l| {
        let f: Vec<&str> = l.split('\t').collect();
        format!("x\t{}\t{}\t{}\t{}\t{}\n", f[1], f[2], f[3], f[4], f[5])
    }).collect();
    let d = draw(src, "", &only_x);
    assert!(!d.kind.contains("厳密解"), "{}", d.kind);
}

#[test]
#[ignore = "調べるときだけ"]
fn probe() {
    for s in ["y'=-x/y, y(0)=1", "y'=1/(2y), y(0)=1", "y'=-y^3, y(0)=1", "y'=x/y, y(0)=1", "y'=y^2, y(0)=-1", "y'=1+y^2, y(0)=0", "y'=y/x, y(1)=1", "y'=1/x, y(1)=0", "y'=x y^2, y(0)=1", "y'=y(1-y), y(0)=0.5", "y'+y=y^2, y(0)=2"] {
        eprintln!("{s} → {:?}", spec(s));
    }
}
