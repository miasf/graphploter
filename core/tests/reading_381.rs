//! 読み方の小さな不具合（#381）。文字列は latex.ts が LaTeX から作る形（LaTeX → 文は `web/src/lib/latex381.test.ts`）

use graph_core::equation::{compile_with, Space};
use graph_core::eval::Params;
use graph_core::expand::{install, kind_label, Defs};
use graph_core::{definitions, plot, MeshResult};

fn run_with(src: &str, defs: &str, names: &str, values: &[f64]) -> MeshResult {
    graph_core::mesh::set_fixed_timing(true);
    definitions(defs);
    let mut p = Params::new();
    for (n, v) in names.split(',').filter(|n| !n.is_empty()).zip(values.chunks(2)) {
        p.insert(n.into(), num_complex::Complex64::new(v[0], v[1]));
    }
    {
        let _d = install(Defs::parse(defs, &p));
        if let Err(e) = compile_with(src, &p, &Space::standard()) {
            panic!("{src}: {e}");
        }
    }
    plot(src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "t", &[0.0, 5.0], names, values, "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, false, 1, false, 0)
        .unwrap_or_else(|_| panic!("{src} が描けない"))
}

fn same(a: &str, b: &str, defs: &str, names: &str, values: &[f64]) {
    let (ma, mb) = (run_with(a, defs, names, values), run_with(b, defs, names, values));
    let (pa, pb) = (ma.positions(), mb.positions());
    assert!(!pa.is_empty(), "{a} が空");
    assert_eq!(pa.len(), pb.len(), "{a} と {b} の頂点の数");
    assert!(pa.iter().zip(&pb).all(|(x, y)| (x - y).abs() < 1e-5 || (x.is_nan() && y.is_nan())), "{a} と {b} の頂点");
}

/// 1: 数列 k_n の番号に大文字のスライダー N（latex.ts は k_N を 1 つの名前 {k_N} にする）
#[test]
fn capital_index_of_a_sequence() {
    let defs = "k_(n)=n^(2)";
    same("y= {k_N} x", "y=k_(N)x", defs, "N", &[2.0, 0.0]);
    same("y= {k_N} x", "y=4x", defs, "N", &[2.0, 0.0]);
    same("y< {k_N} x", "y<4x", defs, "N", &[2.0, 0.0]);
    // 束縛した大文字の添字・定義の中
    same("y= @sum(N,1,3) {k_N} x", "y=14x", defs, "", &[]);
    same("y=f(x)", "y=4x", "k_(n)=n^(2)\nf(x)= {k_N} x", "N", &[2.0, 0.0]);
    // 同じ名前のスライダー（ボルツマン定数 k_B など）があれば、そちら
    same("y= {k_B} x", "y=0.5x", defs, "k_B,B", &[0.5, 0.0, 2.0, 0.0]);
    // 数列 k が無ければ、今までどおり 1 つの名前
    let p = Params::new();
    let _d = install(Defs::parse("", &p));
    let e = compile_with("y= {k_B} x", &p, &Space::standard()).err().unwrap_or_default();
    assert!(e.contains("k_B"), "{e}");
}

/// 2: 条件の波括弧の中の絶対値（latex.ts が範囲の並びにする）
#[test]
fn absolute_value_range() {
    let m = run_with("y=x^(2), abs(x)<=1", "", "", &[]);
    let p = m.positions();
    let (lo, hi) = p.chunks_exact(3).filter(|v| v[0].is_finite()).fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v[0]), b.max(v[0])));
    assert!((lo + 1.0).abs() < 1e-3 && (hi - 1.0).abs() < 1e-3, "{lo}..{hi}");
}

/// 3: 媒介変数の曲線の後ろの範囲（latex.ts は波括弧の範囲も、丸括弧と同じ像集合の文にする）
#[test]
fn parametric_curve_with_range() {
    let m = run_with("⦃(t^(2),(1-t)^(2))∣0<=t<=1⦄", "", "", &[]);
    assert!(!m.positions().is_empty());
    let p = m.positions();
    assert!(p.chunks_exact(3).filter(|v| v[0].is_finite()).all(|v| (-1e-4..=1.0001).contains(&v[0]) && (-1e-4..=1.0001).contains(&v[1])), "範囲の外の点");
}

/// 4: 素数でない点は「境目」でなく、集合の外
#[test]
fn primality_is_decided() {
    let p = Params::new();
    let _d = install(Defs::parse("A=⦃1,2,3,4,5,6⦄", &p));
    let label = |src: &str| {
        compile_with(src, &p, &Space::standard()).unwrap_or_else(|e| panic!("{src}: {e}"));
        kind_label().unwrap_or_default()
    };
    // a + b が素数の組: 和 2, 3, 5, 7, 11 の組は 1 + 2 + 4 + 6 + 2 = 15
    let k = label("⦃(a,b)∣((a,b)∈A×A)∧( isprime(a+b)=1)⦄");
    assert!(k.contains("有限集合の点 15 個（すべての点 36 個を調べた）") && !k.contains("境目"), "{k}");
    let k = label("⦃(a,b)∣((a,b)∈A×A)∧( isprime(a^(2)+b^(2))=1)⦄");
    assert!(!k.contains("境目"), "{k}");
    let k = label("⦃(a,b)∣((a,b)∈A×A)∧( gcd(a,b)=1)⦄");
    assert!(k.contains("有限集合の点 23 個") && !k.contains("境目"), "{k}");
}

/// 5: 有限集合の指示関数（latex.ts は \mathbf 1_{\{0\}}(x) を x = 0 の場合分けにする）を 3D の集合の条件に
#[test]
fn indicator_of_a_finite_set() {
    let at = |x: &str| graph_core::equation::eval_constant(&format!("@indicator( @cases(1, {x}=1∨{x}=2; 0) )")).unwrap();
    assert_eq!([at("0"), at("1"), at("2"), at("3")], [0.0, 1.0, 1.0, 0.0]);
    for src in ["⦃(x,y,z)∣ @indicator( @cases(1, x+y=0; 0) )=1⦄", "⦃(x,y,z)∣ @indicator( @cases(1, x+y=0; 0) )=1,z<1⦄"] {
        let m = run_with(src, "", "", &[]);
        let p = m.positions();
        assert!(!p.is_empty(), "{src} が空");
        assert!(p.chunks_exact(3).all(|v| (v[0] + v[1]).abs() < 1e-3), "{src}: 平面 x + y = 0 の外の点");
    }
}

/// 6: 偏微分の略記に点を入れる
#[test]
fn partial_shorthand_at_a_point() {
    let defs = "f(x,y)=x^(2)y+y^(3)\na_(n)=n\nb_(n)=1/n";
    // f_x = 2xy、f_y = x² + 3y²、f_xy = 2x
    same("y=f_(x)(1,2)x", "y=4x", defs, "", &[]);
    same("y=f_(y)(1,2)", "y=13/6.5", "f(x,y)=x^(2)y/6.5+y^(3)/6.5", "", &[]);
    same("y=f_(xy)(1,1)x", "y=2x", defs, "", &[]);
    // 数列の項・スライダー・ほかの座標の式
    same("y=f_(x)(a_(n),b_(n))x", "y=2x", defs, "n", &[3.0, 0.0]);
    same("y=f_(x)(a,b)x", "y=1x", defs, "a,b", &[1.0, 0.0, 0.5, 0.0]);
    // 入れ替え（一度に入れる）
    same("z=f_(y)(y,x)", "z=y^(2)+3x^(2)", defs, "", &[]);
    // 点の無い f_x は前のまま
    same("z=f_(x)", "z=2x y", defs, "", &[]);
    same("z=f_(x)y", "z=2x y^(2)", defs, "", &[]);
}
