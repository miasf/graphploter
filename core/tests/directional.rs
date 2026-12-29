//! 方向微分 $D_{\mathbf u} f$ の記法と、記号微分での展開（文書 2 `docs/plan-analysis.md` の W0）。
//! LaTeX からの変換（`D_{\mathbf{u}}f\left(1,2\right)` → `@at(@ddir({vec_u}) f,x,1,y,2)`）は `web/src/lib/latex.test.ts`
use graph_core::eval::{Params, Program};
use graph_core::{definitions, expand, parser, plot, MeshResult};

fn run(src: &str, defs: &str) -> Option<MeshResult> {
    run_flags(src, defs, 0)
}

/// `plot` を、表示範囲 [−3, 3]³・ビット `flags` で呼ぶ
fn run_flags(src: &str, defs: &str, flags: u32) -> Option<MeshResult> {
    definitions(defs);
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
        &[0.0; 10],
        &[0.0; 5],
        0.0,
        0,
        false,
        false,
        1,
        false,
        flags,
    )
    .ok()
}

/// 定数の式の値（V0 の値。[形, 個数, 長さ, numeric, 全部の個数, re, im]）
fn value(src: &str, defs: &str) -> f64 {
    let v = run(src, defs).unwrap_or_else(|| panic!("{src} が描けない")).values();
    assert_eq!(&v[..3], &[1.0, 1.0, 1.0], "{src}: 数 1 つではない {v:?}");
    assert_eq!(v[6], 0.0, "{src}: 虚部 {v:?}");
    v[5]
}

/// 式を展開して、座標 `vars` の関数としてコンパイルする。展開で足した説明も返す
fn compiled(src: &str, defs: &str, vars: &[&str]) -> Result<(Program, Vec<String>), String> {
    let params = Params::new();
    let _d = expand::install(expand::Defs::parse(defs, &params));
    let ast = parser::parse(src).map_err(|e| format!("{e:?}"))?;
    let expr = expand::expand(&ast, &params)?;
    let notes = expand::notes();
    Ok((Program::compile_with(&expr, vars, &params).map_err(|e| format!("{e:?}"))?, notes))
}

/// エラーの文（plot のエラーは JsError なので、同じ文を返す compile で確かめる）
fn error_of(src: &str, defs: &str) -> String {
    let _d = expand::install(expand::Defs::parse(defs, &Default::default()));
    graph_core::equation::compile(src).err().unwrap_or_default()
}

fn at(p: &Program, xy: &[f64]) -> f64 {
    let cols: Vec<[f64; 1]> = xy.iter().map(|v| [*v]).collect();
    let refs: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
    let mut out = [num_complex::Complex64::default()];
    p.eval_batch(&refs, &mut out);
    out[0].re
}

#[test]
fn surface_of_the_directional_derivative() {
    // D_{(1,1)}(x² y) = (2xy + x²)/√2。表示範囲 [-3, 3]² の格子で
    let (p, notes) = compiled("@ddir((1,1)) (x^2 y)", "", &["x", "y"]).unwrap();
    for i in 0..=24 {
        for j in 0..=24 {
            let (x, y) = (-3.0 + 0.25 * i as f64, -3.0 + 0.25 * j as f64);
            let want = (2.0 * x * y + x * x) / 2f64.sqrt();
            let got = at(&p, &[x, y]);
            assert!((got - want).abs() <= 1e-12 * want.abs().max(1.0), "({x}, {y}): {got} と {want}");
        }
    }
    // 単位ベクトルでない向きは、直したことを説明に出す（D6）
    assert!(notes.iter().any(|n| n.contains("û = u / ‖u‖")), "{notes:?}");
    // 画面と同じ入口で曲面として描ける（z = の無い式・z = の式）
    assert!(run("@ddir((1,1)) (x^2 y)", "").is_some_and(|m| !m.positions().is_empty()));
    assert!(run("z = @ddir((1,1)) (x^2 y)", "").is_some_and(|m| !m.positions().is_empty()));
}

#[test]
fn unit_direction_has_no_note() {
    let (_, notes) = compiled("@ddir((0.6,0.8)) (x^2 y)", "", &["x", "y"]).unwrap();
    assert!(!notes.iter().any(|n| n.contains("û")), "{notes:?}");
    let (_, notes) = compiled("@ddir((1,0)) (x^2 y)", "", &["x", "y"]).unwrap();
    assert!(!notes.iter().any(|n| n.contains("û")), "{notes:?}");
}

#[test]
fn value_at_a_point() {
    // D_u f(1, 2)、f(x, y) = x² y、u = (3, 4): ∇f = (2xy, x²) = (4, 1)、(4·3 + 1·4)/5 = 16/5
    let v = value("@at(@ddir({vec_u}) f,x,1,y,2)", "f(x,y) = x^2 y\n{vec_u} = (3,4)");
    assert!((v - 3.2).abs() <= 1e-12, "{v}");
    // D_{(1,1,1)} f(1, 2, 3)、f = xyz: (yz + xz + xy)/√3 = (6 + 3 + 2)/√3 = 11/√3
    let v = value("@at(@ddir((1,1,1)) f,x,1,y,2,z,3)", "f(x,y,z) = x y z");
    let want = 11.0 / 3f64.sqrt();
    assert!((v - want).abs() <= 1e-12 * want, "{v} と {want}");
    // 向き (1, 0) は ∂f/∂x、(0, 1) は ∂f/∂y
    assert!((value("@at(@ddir((1,0)) f,x,1,y,2)", "f(x,y) = x^2 y") - 4.0).abs() <= 1e-12);
    assert!((value("@at(@ddir((0,1)) f,x,1,y,2)", "f(x,y) = x^2 y") - 1.0).abs() <= 1e-12);
    // 向きはスライダーでもよい（長さは式のまま）
    let mut params = Params::new();
    params.insert("a".into(), num_complex::Complex64::new(3.0, 0.0));
    let ast = parser::parse("@at(@ddir((a,4)) (x^2 y),x,1,y,2)").unwrap();
    let _d = expand::install(expand::Defs::parse("", &params));
    let p = Program::compile_with(&expand::expand(&ast, &params).unwrap(), &[], &params).unwrap();
    assert!((at(&p, &[]) - 3.2).abs() <= 1e-12);
}

#[test]
fn directional_errors() {
    assert!(error_of("@ddir((0,0)) f", "f(x,y) = x^2 y").contains("向きのベクトルが 0 です"));
    assert!(error_of("@ddir((1,1,1)) f", "f(x,y) = x^2 y").contains("f は 2 変数ですが、向きは 3 次元です"));
    assert!(error_of("@ddir(2) f", "f(x,y) = x^2 y").contains("2 つか 3 つの成分"));
}

#[test]
fn sequence_terms_named_d_are_unchanged() {
    // D_{n} = 1/n は数列 D の定義のまま（LaTeX は D_(n)=((1)/(n))。方向微分になるのは下付きが太字・矢印・組のときだけ）
    let seq = |src: &str| {
        let p = Params::new();
        let _d = expand::install(expand::Defs::parse("D_(n) = 1/n", &p));
        graph_core::equation::eval_constant_with(src, &p).map(|v| v.0)
    };
    assert!((seq("D_(3)").unwrap() - 1.0 / 3.0).abs() <= 1e-15);
    assert!((seq("D_(2)+D_(4)").unwrap() - 0.75).abs() <= 1e-15);
}

// ---------------------------------------------------------------------------
// W1: 点での方向微分を、定義の極限でも求める（文書 2 の W1。2.3・2.4）
// ---------------------------------------------------------------------------

/// 点での方向微分の確かめ（`MeshResult::ddir_report`）を読んだもの
#[derive(Debug)]
struct Ddir {
    /// 式の値（V0 の値の欄。値なしは NaN）
    value: f64,
    symbolic: f64,
    /// 両側の状態: 0 判定できない、1 有限、2 無限、3 振動、4 左右が違う、5 f(a) が定義されない
    state: u8,
    limit: f64,
    right_state: u8,
    right: f64,
    /// 0 いいえ、1 はい、2 分からない
    linear: u8,
    /// 0 無い、1 記号の値、2 定義の極限、3 記号の値（確かめられない）、4 判定できない
    shown: u8,
    /// 微分可能でない理由: 0 言えない、1 有限でない、2 偏微分の ∇f·û と違う、3 1 次でない、4 ほかの向き
    reason: u8,
    gradient: f64,
    direction: f64,
    numeric: bool,
}

fn ddir(src: &str, defs: &str) -> Ddir {
    let m = run(src, defs).unwrap_or_else(|| panic!("{src} が描けない"));
    let v = m.values();
    assert_eq!(&v[..3], &[1.0, 1.0, 1.0], "{src}: 数 1 つではない {v:?}");
    let r = m.ddir_report();
    assert_eq!(r.len(), 11, "{src}: 確かめの結果が無い {r:?}");
    Ddir {
        value: v[5],
        symbolic: r[0],
        state: r[1] as u8,
        limit: r[2],
        right_state: r[3] as u8,
        right: r[4],
        linear: r[5] as u8,
        shown: r[6] as u8,
        reason: r[7] as u8,
        gradient: r[8],
        direction: r[9],
        numeric: v[3] == 1.0,
    }
}

const CASES_X2Y: &str = "f(x,y) = @cases((x^2 y)/(x^2+y^2), x^2+y^2>0; 0)";

#[test]
fn differentiable_point_agrees() {
    // x² y、(1, 2)、u = (3, 4): 値 3.2、記号と極限が 10⁻⁸ で一致、1 次
    let d = ddir("@at(@ddir({vec_u}) f,x,1,y,2)", "f(x,y) = x^2 y\n{vec_u} = (3,4)");
    assert!((d.value - 3.2).abs() <= 1e-12, "{d:?}");
    assert!((d.symbolic - d.limit).abs() <= 1e-8, "{d:?}");
    assert_eq!((d.state, d.shown, d.linear, d.reason), (1, 1, 1, 0), "{d:?}");
    // 偏微分 (4, 1) から作った ∇f·û も 3.2
    assert!((d.gradient - 3.2).abs() <= 1e-8, "{d:?}");
    // 記号の値をそのまま出すので「≈」にしない（V0 の numeric）
    assert!(!d.numeric, "{d:?}");
    // sin x e^y、原点、(1, 1): 1/√2
    let d = ddir("@at(@ddir((1,1)) f,x,0,y,0)", "f(x,y) = sin(x) e^y");
    assert!((d.value - std::f64::consts::FRAC_1_SQRT_2).abs() <= 1e-12, "{d:?}");
    assert_eq!((d.state, d.shown, d.linear, d.reason), (1, 1, 1, 0), "{d:?}");
    // 3 変数（xyz、(1, 2, 3)、(1, 1, 1)）: 11/√3。1 次かは調べない（2）
    let d = ddir("@at(@ddir((1,1,1)) f,x,1,y,2,z,3)", "f(x,y,z) = x y z");
    let want = 11.0 / 3f64.sqrt();
    assert!((d.value - want).abs() <= 1e-12 * want, "{d:?}");
    assert_eq!((d.state, d.shown, d.linear, d.reason), (1, 1, 2, 0), "{d:?}");
    assert!((d.gradient - want).abs() <= 1e-8 * want, "{d:?}");
}

#[test]
fn not_differentiable_but_every_direction_exists() {
    // f = x² y / (x² + y²)（原点では 0）、原点、(cos 1, sin 1): 記号の値は 0（点の側の式 0 の導関数）、
    // 定義の極限は cos²1 sin 1。値は極限、「微分可能ではない」、1 次でない
    let d = ddir("@at(@ddir((cos(1),sin(1))) f,x,0,y,0)", CASES_X2Y);
    let want = 1f64.cos().powi(2) * 1f64.sin();
    assert!((want - 0.24564774821694).abs() <= 1e-13);
    assert!((d.value - want).abs() <= 1e-8, "{d:?}");
    assert_eq!(d.symbolic, 0.0, "{d:?}");
    assert_eq!((d.state, d.shown, d.linear), (1, 2, 0), "{d:?}");
    assert_ne!(d.reason, 0, "{d:?}");
    // 偏微分は両方 0 なので、偏微分から作った ∇f·û は 0（定義の極限と違う）
    assert_eq!(d.reason, 2, "{d:?}");
    assert!(d.gradient.abs() <= 1e-9, "{d:?}");
    // 定義の極限で求めた値は「≈」
    assert!(d.numeric, "{d:?}");
    // 同じ関数の x の向き: 記号の値 0 と極限 0 は一致するので値は 0。ただし 1 次でないので「微分可能ではない」は言う
    let d = ddir("@at(@ddir((1,0)) f,x,0,y,0)", CASES_X2Y);
    assert_eq!(d.value, 0.0, "{d:?}");
    assert_eq!((d.state, d.shown, d.linear, d.reason), (1, 1, 0, 3), "{d:?}");
}

#[test]
fn only_one_sided() {
    // |x| + |y|、原点、(cos 1, sin 1): 値なし（両側なし）、h → 0⁺ なら cos 1 + sin 1
    let d = ddir("@at(@ddir((cos(1),sin(1))) f,x,0,y,0)", "f(x,y) = abs(x)+abs(y)");
    assert!(d.value.is_nan(), "{d:?}");
    assert_eq!((d.state, d.shown, d.right_state), (4, 0, 1), "{d:?}");
    let want = 1f64.cos() + 1f64.sin();
    assert!((want - 1.3817732907).abs() <= 1e-10);
    assert!((d.right - want).abs() <= 1e-9, "{d:?}");
    // √(x² + y²)、原点、(1, 0): 値なし、h → 0⁺ なら 1
    let d = ddir("@at(@ddir((1,0)) f,x,0,y,0)", "f(x,y) = sqrt(x^2+y^2)");
    assert!(d.value.is_nan(), "{d:?}");
    assert_eq!((d.state, d.shown, d.right_state), (4, 0, 1), "{d:?}");
    assert!((d.right - 1.0).abs() <= 1e-9, "{d:?}");
    // √|xy|、原点、(1, 1): 片側だけ（h → 0⁺ なら 1/√2）
    let d = ddir("@at(@ddir((1,1)) f,x,0,y,0)", "f(x,y) = sqrt(abs(x y))");
    assert!(d.value.is_nan(), "{d:?}");
    assert_eq!((d.state, d.shown, d.right_state), (4, 0, 1), "{d:?}");
    assert!((d.right - std::f64::consts::FRAC_1_SQRT_2).abs() <= 1e-9, "{d:?}");
}

#[test]
fn sqrt_abs_xy_along_an_axis() {
    // √|xy|、原点、(1, 0): 記号の値は 0 割り（NaN）、定義の極限は 0。偏微分 (0, 0) とは合うが、
    // θ = π/4 の向きに両側の方向微分が無いので「微分可能ではない」（理由 4、向き k = 1）
    let d = ddir("@at(@ddir((1,0)) f,x,0,y,0)", "f(x,y) = sqrt(abs(x y))");
    assert!(d.symbolic.is_nan(), "{d:?}");
    assert_eq!(d.value, 0.0, "{d:?}");
    assert_eq!((d.state, d.shown, d.linear, d.reason), (1, 2, 2, 4), "{d:?}");
    assert_eq!(d.direction, 1.0, "{d:?}");
}

#[test]
fn undefined_at_the_point() {
    // 1/x、(0, 1): f(a) が定義されていない
    let d = ddir("@at(@ddir((1,0)) f,x,0,y,1)", "f(x,y) = 1/x");
    assert!(d.value.is_nan(), "{d:?}");
    assert_eq!((d.state, d.shown), (5, 0), "{d:?}");
}

#[test]
fn symbolic_slip_is_not_called_non_differentiable() {
    // 原点だけ 0 と書いた x + y（どこでも x + y と同じなので微分可能）: 記号微分は原点の側の式 0 の導関数で 0 を返すが、
    // 定義の極限は √2。値は極限で、「微分可能ではない」とは言わない（偏微分も 1、1 次）
    let d = ddir("@at(@ddir((1,1)) f,x,0,y,0)", "f(x,y) = @cases(x+y, x^2+y^2>0; 0)");
    assert_eq!(d.symbolic, 0.0, "{d:?}");
    assert!((d.value - 2f64.sqrt()).abs() <= 1e-9, "{d:?}");
    assert_eq!((d.state, d.shown, d.linear, d.reason), (1, 2, 1, 0), "{d:?}");
    // ∛(x³) = x（微分可能）: 記号の値は 0 割りで計算できないが、極限は 1。「微分可能ではない」とは言わない
    // （θ = 3π/4 の向きは ∛ の丸め誤差だけの 0 で、極限は「判定できない」になるので、1 次かは分からない（2）。言い過ぎないこと）
    let d = ddir("@at(@ddir((1,0)) f,x,0,y,0)", "f(x,y) = cbrt(x^3) + y");
    assert!((d.value - 1.0).abs() <= 1e-9, "{d:?}");
    assert_eq!((d.state, d.shown, d.reason), (1, 2, 0), "{d:?}");
    assert_ne!(d.linear, 0, "{d:?}");
}

#[test]
fn smooth_point_with_zero_gradient() {
    // x² + y² の原点: どの向きの極限も 0（丸め誤差の 10⁻¹⁵ ほど）。1 次でない・微分可能でないとは言わない
    let d = ddir("@at(@ddir((1,0)) f,x,0,y,0)", "f(x,y) = x^2+y^2");
    assert_eq!(d.value, 0.0, "{d:?}");
    assert_eq!((d.state, d.shown, d.linear, d.reason), (1, 1, 1, 0), "{d:?}");
}

#[test]
fn infinite_directional_derivative() {
    // ∛x + y、原点、(1, 0): 定義の極限は +∞（両側とも）。値は ∞ で、「微分可能ではない」（有限でない）
    let d = ddir("@at(@ddir((1,0)) f,x,0,y,0)", "f(x,y) = cbrt(x) + y");
    assert_eq!(d.value, f64::INFINITY, "{d:?}");
    assert_eq!((d.state, d.reason), (2, 1), "{d:?}");
}

#[test]
fn function_name_for_the_notes() {
    // 説明の文に使う関数の名前: D_u g(0, 0) なら g、式に掛けたなら f
    let m = run("@at(@ddir((1,0)) g,x,0,y,0)", "g(x,y) = x^2 + y").unwrap();
    assert_eq!(m.ddir_name(), "g");
    let m = run("@at(@ddir((1,0)) (x^2 y),x,1,y,2)", "").unwrap();
    assert_eq!(m.ddir_name(), "f");
    assert_eq!(m.ddir_report().len(), 11);
}

#[test]
fn surfaces_are_not_checked() {
    // 点を決めない方向微分（曲面）・点が座標の式では、確かめない（結果は空）
    let m = run("@ddir((1,1)) (x^2 y)", "").unwrap();
    assert!(m.ddir_report().is_empty());
    let m = run("@ddir((1,1)) (x^2 y) + 1", "").unwrap();
    assert!(m.ddir_report().is_empty());
}

#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn one_point_within_20ms() {
    // 8 方向を含めて 1 つの点で 20 ms 以内（式の読み・展開・記号微分も含めた 1 行のコンパイル。5 回の最小）
    let _d = expand::install(expand::Defs::parse(CASES_X2Y, &Default::default()));
    let mut best = f64::INFINITY;
    for _ in 0..5 {
        let t = std::time::Instant::now();
        graph_core::equation::compile("@at(@ddir((cos(1),sin(1))) f,x,0,y,0)").unwrap();
        best = best.min(t.elapsed().as_secs_f64() * 1e3);
    }
    eprintln!("点での方向微分の確かめ（8 方向を含む 1 行のコンパイル）: {best:.2} ms");
    assert!(best <= 20.0, "{best} ms");
}

#[test]
fn defined_on_one_side_only() {
    // √x + y、原点、(1, 0): 左（x < 0）で f が定義されないので両側の極限は判定できない。記号の値も ∞（0 割り）なので値は出さず、
    // 右の極限 +∞ を添える（画面の文は「方向微分の値は判定できません」「h → 0⁺ の片側の極限は ≈ ∞」）
    let d = ddir("@at(@ddir((1,0)) f,x,0,y,0)", "f(x,y) = sqrt(x) + y");
    assert!(d.value.is_nan(), "{d:?}");
    assert_eq!((d.state, d.shown, d.right_state), (0, 4, 2), "{d:?}");
    assert_eq!(d.right, f64::INFINITY, "{d:?}");
}

#[test]
fn undefined_names_in_directional() {
    // 向きの名前の行が無い（W0 では「成分のベクトルで書いてください」）
    let e = error_of("@ddir({vec_v}) f", "f(x,y) = x^2 y");
    assert!(e.contains("ベクトル v が定義されていません"), "{e}");
    // 関数の行が無い（W0 では値 0 になっていた）
    let e = error_of("@at(@ddir((1,0)) f,x,0,y,0)", "");
    assert!(e.contains("f は定義されていません"), "{e}");
    // 座標 x・パラメータは今までどおり（D_{(1,0)} x = 1、パラメータの方向微分は 0）
    assert_eq!(value("@at(@ddir((1,0)) x,x,0,y,0)", ""), 1.0);
}

// ---- W2: 方向微分の学習表示の標本（`MeshResult::ddir_lesson`。ビット 1024） ----

/// ビット 1024（`PLOT_DIRECTIONAL`）
const LESSON: u32 = 1024;
const ANGLES: usize = 72;
const STEPS: usize = 65;

/// `ddir_lesson` を読んだもの
#[derive(Debug)]
struct LessonData {
    radius: f64,
    point: [f64; 2],
    fa: f64,
    u_hat: [f64; 2],
    gradient: Option<[f64; 2]>,
    values: Vec<f64>,
    slopes: Vec<f64>,
    right: Vec<f64>,
}

fn lesson(src: &str, defs: &str) -> Option<LessonData> {
    let l = run_flags(src, defs, LESSON).unwrap_or_else(|| panic!("{src} が描けない")).ddir_lesson();
    if l.is_empty() {
        return None;
    }
    assert_eq!((l[9], l[10]), (ANGLES as f64, STEPS as f64));
    assert_eq!(l.len(), 11 + ANGLES * STEPS + 2 * ANGLES);
    let at = 11 + ANGLES * STEPS;
    Some(LessonData {
        radius: l[0],
        point: [l[1], l[2]],
        fa: l[3],
        u_hat: [l[4], l[5]],
        gradient: (l[6] == 1.0).then_some([l[7], l[8]]),
        values: l[11..at].to_vec(),
        slopes: l[at..at + ANGLES].to_vec(),
        right: l[at + ANGLES..].to_vec(),
    })
}

fn angle(j: usize) -> f64 {
    (5 * j) as f64 * std::f64::consts::PI / 180.0
}

#[test]
fn lesson_samples_of_a_smooth_function() {
    // x²y、点 (1, 2)、u = (3, 4): ∇f = (4, 1)。傾きは 4 cos θ + sin θ（最大 √17 は θ = atan2(1, 4)。画面の計算は directionalLesson.test.ts）
    let l = lesson("@at(@ddir({vec_u}) f,x,1,y,2)", "f(x,y) = x^2 y
{vec_u} = (3,4)").expect("標本が無い");
    assert_eq!(l.radius, 1.5, "表示範囲 [−3, 3] の横の幅の 1/4");
    assert_eq!(l.point, [1.0, 2.0]);
    assert_eq!(l.fa, 2.0);
    assert!((l.u_hat[0] - 0.6).abs() < 1e-15 && (l.u_hat[1] - 0.8).abs() < 1e-15, "{:?}", l.u_hat);
    let [a, b] = l.gradient.expect("1 次の形");
    assert!((a - 4.0).abs() < 1e-12 && (b - 1.0).abs() < 1e-12, "{a} {b}");
    for j in 0..ANGLES {
        let (s, c) = angle(j).sin_cos();
        assert!((l.slopes[j] - (4.0 * c + s)).abs() < 1e-12);
        assert_eq!(l.slopes[j], l.right[j]);
        // 切り口の点は曲面の上（標本の θ_j で 10⁻¹²）
        for k in 0..STEPS {
            let r = -1.5 + 3.0 * k as f64 / 64.0;
            let (x, y) = (1.0 + r * c, 2.0 + r * s);
            let z = l.values[j * STEPS + k];
            assert!((z - x * x * y).abs() < 1e-12, "θ_{j}, r = {r}: {z} と {}", x * x * y);
        }
        // r = 0 は点 a
        assert!((l.values[j * STEPS + 32] - 2.0).abs() < 1e-15);
    }
    // 定義の極限の値は、記号微分の値に近い（同じとみなす幅の中）
    let d = ddir("@at(@ddir((1,0)) f,x,1,y,2)", "f(x,y) = x^2 y");
    assert!((d.value - 4.0).abs() < 1e-12);
}

#[test]
fn lesson_does_not_change_the_rest() {
    // ビット 1024 を立てても、図形・値・確かめの結果は同じ（立てないときは標本が空）
    let src = "@at(@ddir({vec_u}) f,x,1,y,2)";
    let defs = "f(x,y) = x^2 y
{vec_u} = (3,4)";
    let off = run_flags(src, defs, 0).unwrap();
    let on = run_flags(src, defs, LESSON).unwrap();
    assert!(off.ddir_lesson().is_empty());
    assert!(!on.ddir_lesson().is_empty());
    assert_eq!(off.values(), on.values());
    assert_eq!(format!("{:?}", off.ddir_report()), format!("{:?}", on.ddir_report()));
    assert_eq!(off.positions(), on.positions());
    // 点での方向微分の無い式では、立てても何も作らない
    assert!(run_flags("x^2 y", "", LESSON).unwrap().ddir_lesson().is_empty());
}

#[test]
fn lesson_at_a_non_differentiable_point() {
    // x²y/(x²+y²)（原点は 0）: どの向きにも両側の方向微分 cos²θ sin θ があるが、1 次でない。標本は 72 の向きの定義の極限
    let l = lesson("@at(@ddir((cos(1),sin(1))) f,x,0,y,0)", CASES_X2Y).expect("標本が無い");
    assert!(l.gradient.is_none(), "1 次の形にしない");
    for j in 0..ANGLES {
        let (s, c) = angle(j).sin_cos();
        let want = c * c * s;
        assert!((l.slopes[j] - want).abs() < 1e-8, "θ_{j}: {} と {want}", l.slopes[j]);
        assert!((l.right[j] - want).abs() < 1e-8);
    }
}

#[test]
fn lesson_with_only_one_sided_derivatives() {
    // |x| + |y|、原点: 両側の方向微分はどの向きにも無い（NaN）。片側は |cos θ| + |sin θ|
    let l = lesson("@at(@ddir((cos(1),sin(1))) f,x,0,y,0)", "f(x,y) = abs(x)+abs(y)").expect("標本が無い");
    assert!(l.gradient.is_none());
    for j in 0..ANGLES {
        let (s, c) = angle(j).sin_cos();
        assert!(l.slopes[j].is_nan(), "θ_{j}: {}", l.slopes[j]);
        assert!((l.right[j] - (c.abs() + s.abs())).abs() < 1e-8, "θ_{j}: {}", l.right[j]);
    }
}

#[test]
fn no_lesson_without_a_picture() {
    // 3 変数（図は 2 変数だけ）・f(a) が定義されない点では標本を作らない
    assert!(lesson("@at(@ddir((1,1,1)) f,x,1,y,2,z,3)", "f(x,y,z) = x y z").is_none());
    assert!(lesson("@at(@ddir((1,0)) f,x,0,y,1)", "f(x,y) = 1/x").is_none());
}

#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn lesson_is_quick() {
    // 72 の向きの定義の極限（1 次でない点）でも、1 回の計算は 100 ms 以内（release。debug では測らない）
    if cfg!(debug_assertions) {
        return;
    }
    let t = std::time::Instant::now();
    let l = lesson("@at(@ddir((cos(1),sin(1))) f,x,0,y,0)", CASES_X2Y);
    let ms = t.elapsed().as_secs_f64() * 1e3;
    assert!(l.is_some());
    eprintln!("1 次でない点の学習表示の標本: {ms:.2} ms");
    assert!(ms < 100.0, "{ms} ms");
}

/// 左右の方向微分の差が `same` の幅（相対・絶対 10⁻⁶）の中だと、両側の方向微分があるとまとめ、微分可能のように値を出す。
/// f = 10⁻⁷|x| は左 −10⁻⁷・右 10⁻⁷、f = 10⁷x + |x| は左 10⁷ − 1・右 10⁷ + 1 で、どちらも x 方向の両側の方向微分は無い（#318。
/// 左右の値を、それぞれの誤差の見積もりと比べる）
#[test]
fn small_one_sided_differences_are_not_merged() {
    for defs in ["f(x,y) = 10^(-7) abs(x)", "f(x,y) = 10^7 x + abs(x)"] {
        let d = ddir("@at(@ddir((1,0)) f,x,0,y,0)", defs);
        assert_ne!(d.state, 1, "{defs}: 両側の方向微分を {} と言った {d:?}", d.limit);
        assert!(d.value.is_nan(), "{defs}: 値 {} を出した {d:?}", d.value);
    }
}

/// 左右の値を誤差の見積もりと比べても（#318）、なめらかな関数の点（差分商に桁落ちの雑音がある）では今までどおり
/// 両側の方向微分があり、記号の値を出す
#[test]
fn smooth_points_still_agree_with_error_estimates() {
    for (src, defs) in [
        ("@at(@ddir((1,1)) f,x,1,y,2)", "f(x,y) = e^(x+y)"),
        ("@at(@ddir((1,2)) f,x,0.3,y,0.7)", "f(x,y) = sin(x) cos(y)"),
        ("@at(@ddir((3,4)) f,x,10,y,20)", "f(x,y) = x^3 y^2"),
        ("@at(@ddir((1,0)) f,x,1,y,0)", "f(x,y) = 10^6 sin(x) + y"),
        ("@at(@ddir((1,1)) f,x,1,y,1)", "f(x,y) = ln(1+x^2+y^2)"),
        ("@at(@ddir((1,1,1)) f,x,1,y,2,z,3)", "f(x,y,z) = e^(x y z/10)"),
    ] {
        let d = ddir(src, defs);
        assert_eq!((d.state, d.shown, d.reason), (1, 1, 0), "{src} | {defs}: {d:?}");
    }
    // 10⁻⁷|x| の y の向き: 両側の方向微分 0 はあるが、x の向き（k = 0）の左右が違うので微分可能でない
    let d = ddir("@at(@ddir((0,1)) f,x,0,y,0)", "f(x,y) = 10^(-7) abs(x)");
    assert_eq!((d.state, d.value, d.reason, d.direction), (1, 0.0, 4, 0.0), "{d:?}");
}

/// 注に、どちらの長さの読みかと、もう一方の値を書く。f = xy + x、点 (1, 1): ∇f = (2, 1)、u = (2, 3) なら 7 と 7/√13
#[test]
fn both_lengths_are_told() {
    let notes = |src: &str| compiled(src, "f(x,y)=x*y+x", &[]).unwrap().1.join(" ／ ");
    let raw = notes("@at(@dirv((2,3)) f,x,1,y,1)");
    assert!(raw.contains("長さでは割らない") && raw.contains("7 ÷ √13 ≈ 1.94145"), "{raw}");
    let unit = notes("@at(@ddir((2,3)) f,x,1,y,1)");
    assert!(unit.contains("û") && unit.contains("割らなければ 7"), "{unit}");
    // 長さが整数の向き (3, 4): 2·3 + 4 = 10、10 ÷ 5 = 2
    let whole = notes("@at(@dirv((3,4)) f,x,1,y,1)");
    assert!(whole.contains("10 ÷ 5 ≈ 2") || whole.contains("10 ÷ 5 = 2"), "{whole}");
    // 長さ 1 の向きには、何も書かない
    assert_eq!(notes("@at(@dirv((0.6,0.8)) f,x,1,y,1)"), "");
    // 向きが勾配に直角なら、どの長さでも 0
    assert!(notes("@at(@dirv((1,-2)) f,x,1,y,1)").contains("長さを変えても 0"));
    // 点を決めない式は、割る長さだけ
    let field = compiled("@dirv((1,1)) (x^2*y)", "", &["x", "y"]).unwrap().1.join(" ／ ");
    assert!(field.contains("√2 で割る"), "{field}");
}
