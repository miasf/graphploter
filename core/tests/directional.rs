//! 方向微分 $D_{\mathbf u} f$ の記法と、記号微分での展開（文書 2 `docs/plan-analysis.md` の W0）。
//! LaTeX からの変換（`D_{\mathbf{u}}f\left(1,2\right)` → `@at(@ddir({vec_u}) f,x,1,y,2)`）は `web/src/lib/latex.test.ts`
use graph_core::eval::{Params, Program};
use graph_core::{definitions, expand, parser, plot, MeshResult};

fn run(src: &str, defs: &str) -> Option<MeshResult> {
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
        0,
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
