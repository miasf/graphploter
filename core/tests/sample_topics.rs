//! サンプルと新しい題材（文書 23。`docs/plan-sample-topics.md`）で直したアプリの読み取り。
//! 式は latex.ts が変えた後の、計算エンジンの文字で書く（LaTeX → 文は `web/src/lib/latex.test.ts`）。
//!
//! ST1: 指示関数の値（D8）。引数のある `\mathbf{1}_S(x)` を latex.ts が `@indicator(@cases(1, 条件; 0))` にする。
//! 値は場合分けで書いた形（拡張編を試した 3100・3107・3108）と同じで、読み方の行を出す

use graph_core::{definitions, plot, MeshResult};

fn run(src: &str, defs: &str) -> MeshResult {
    graph_core::mesh::set_fixed_timing(true);
    definitions(defs);
    let m = plot(src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, false, 1, false, 0)
        .unwrap_or_else(|_| panic!("{src} が描けない"));
    definitions("");
    m
}

/// 指示関数の文 `a` と場合分けの文 `b` が同じメッシュ（頂点がビットまで同じ・説明が同じ）になること。`a` の読み方の行
fn same(a: &str, b: &str, defs: &str) -> String {
    let ma = run(a, defs);
    let reading = ma.ellipsis_reading();
    let mb = run(b, defs);
    let (pa, pb) = (ma.positions(), mb.positions());
    assert!(!pa.is_empty(), "{a} が空");
    assert_eq!(pa.len(), pb.len(), "{a} と {b} の頂点の数");
    assert!(pa.iter().zip(&pb).all(|(x, y)| x.to_bits() == y.to_bits() || (x.is_nan() && y.is_nan())), "{a} と {b} の頂点");
    assert_eq!(ma.indices(), mb.indices(), "{a} と {b} の線");
    assert_eq!(ma.kind(), mb.kind(), "{a} と {b} の説明");
    reading
}

fn value(src: &str) -> f64 {
    graph_core::equation::eval_constant(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

/// 区間の直書き $y = \mathbf 1_{[0,1)}(x)$（3002・3102）と集合の名前 $\mathbf 1_A(x)$（3101）は、場合分けの 3100 と同じ図。読み方の行が出る
#[test]
fn indicator_graphs_match_cases() {
    let cases = "y= @cases(1, 0<=x<1; 0)";
    let r = same("y= @indicator( @cases(1, 0<=x<1; 0) )", cases, "");
    assert!(r.contains(r"\mathbf{1}_S(x)") && r.contains("入れば"), "{r}");
    let r = same("y= @indicator( @cases(1, x∈A; 0) )", "y= @cases(1, x∈A; 0)", "A= ⦃x∣0<=x<1⦄");
    assert!(r.contains(r"\mathbf{1}_S(x)"), "{r}");
    // 集合の名前でも、区間で書いた場合分けと同じ値（x = −1, 0, 0.5, 1 で 0, 1, 1, 0）
    let defs = "A= ⦃x∣0<=x<1⦄";
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &Default::default()));
    for (x, want) in [(-1.0, 0.0), (0.0, 1.0), (0.5, 1.0), (1.0, 0.0)] {
        assert_eq!(value(&format!("@indicator( @cases(1, {x}∈A; 0) )")), want, "x = {x}");
    }
    // 場合分けで書いた形には読み方の行を出さない
    assert_eq!(run(cases, "").ellipsis_reading(), "");
}

/// 条件の添字 $y = \mathbf 1_{x > 0}$（引数なし）は x > 0 で 1、それ以外 0
#[test]
fn indicator_condition_subscript() {
    same("y= @indicator( @cases(1, x>0; 0) )", "y= @cases(1, x>0; 0)", "");
    for (x, want) in [(-2.0, 0.0), (0.0, 0.0), (0.5, 1.0), (3.0, 1.0)] {
        assert_eq!(value(&format!("@indicator( @cases(1, {x}>0; 0) )")), want, "x = {x}");
    }
    // 直積の区間（引数 2 つ）: [0, 1) × [0, 2) の中で 1
    for (x, y, want) in [(0.5, 1.5, 1.0), (0.5, 2.0, 0.0), (1.0, 0.0, 0.0), (0.0, 0.0, 1.0)] {
        assert_eq!(value(&format!("@indicator( @cases(1, 0<=({x})<1∧0<=({y})<2; 0) )")), want, "({x}, {y})");
    }
}

/// 積分の中の指示関数: $\int_0^x \mathbf 1_{[1/3, 2/3]}(s)\,ds$ の x = 1 の値が 1/3（3010）、$\int_{-3}^{3}\mathbf 1_{[1,4)}(x^2)\,dx = 2$（3003）、
/// $L^p$ ノルム $\left(\int_0^1 (n^\alpha \mathbf 1_{(0,1/n)}(x))^p dx\right)^{1/p}$ が場合分けの 3107 と同じ値（n = 4・α = 1/2・p = 2 で 1）
#[test]
fn indicator_integrals() {
    let v = value("@int(s,0,1)(@indicator( @cases(1, ((1)/(3))<=s<=((2)/(3)); 0) ))");
    assert!((v - 1.0 / 3.0).abs() < 1e-6, "{v}");
    let v = value("@int(x,-3,3)(@indicator( @cases(1, 1<=x^(2)<4; 0) ))");
    assert!((v - 2.0).abs() < 1e-6, "{v}");
    let a = value("( @int(x,0,1)((4^(0.5) @indicator( @cases(1, 0<x<((1)/(4)); 0) ))^(2)) )^(((1)/(2)))");
    let b = value("( @int(x,0,1)((4^(0.5) @cases(1, 0<x<((1)/(4)); 0))^(2)) )^(((1)/(2)))");
    assert_eq!(a.to_bits(), b.to_bits(), "{a} と {b}");
    assert!((a - 1.0).abs() < 1e-3, "{a}");
    // 累積の関数 y = ∫_0^x 𝟙_{[1/3, 2/3]}(s) ds は、場合分けで書いた 3108 と同じ図
    same(
        "y= @int(s,0,x)(@indicator( @cases(1, ((1)/(3))<=s<=((2)/(3)); 0) ))",
        "y= @int(s,0,x)(@cases(1, ((1)/(3))<=s<=((2)/(3)); 0))",
        "",
    );
}

// ---- ST3: 4 次元の連立不等式（D10）。表示していない座標 w だけの関係（w ≥ 0）は、断面の値で真偽を決める ----

/// 4 次元の単体 x, y, z, w ≥ 0, x + y + z + w ≤ 1（174・3300・3405）
const ST3_SIMPLEX: &str = "x>=0,y>=0,z>=0,w>=0,x+y+z+w<=1";

/// 4 次元（表示は x, y, z）・表示範囲 ±2 で、w の断面の値 `w`、x–w の回転 `xw` で描く
fn st3_run(src: &str, w: f64, xw: f64) -> MeshResult {
    graph_core::mesh::set_fixed_timing(true);
    let rd = graph_core::equation::rot_dims(4);
    let mut rotation = vec![0.0; rd * (rd - 1) / 2];
    rotation[2] = xw;
    plot(
        src, &[-2.0, 2.0, -2.0, 2.0, -2.0, 2.0], 64, 40, "", &[], "", &[], "", 4, &[0, 1, 2], &[0.0, 0.0, 0.0, w],
        &[f64::NAN; 8], "", &[], 16, &rotation, &vec![0.0; rd], 0.0, 0, false, false, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない（w = {w}）"))
}

/// 頂点の座標の (最小, 最大)（x, y, z をまとめて）
fn st3_extent(m: &MeshResult) -> (f32, f32) {
    let p: Vec<f32> = m.positions().into_iter().filter(|v| v.is_finite()).collect();
    (p.iter().copied().fold(f32::INFINITY, f32::min), p.iter().copied().fold(f32::NEG_INFINITY, f32::max))
}

/// w = 0 の断面は 3 次元の単体（箱 [0, 1]³）、w = 0.5 は辺 0.5 の単体、w = −0.1 は空。不等式の本数は書いたまま 5 本
#[test]
fn st3_simplex_slices() {
    let m = st3_run(ST3_SIMPLEX, 0.0, 0.0);
    assert!(m.indices().len() > 0, "w = 0 で三角形が無い");
    assert_eq!(m.kind(), "不等式の領域（5 本）");
    let (lo, hi) = st3_extent(&m);
    assert!(lo.abs() < 1e-2 && (hi - 1.0).abs() < 1e-2, "w = 0 の箱 [{lo}, {hi}]");
    let m = st3_run(ST3_SIMPLEX, 0.5, 0.0);
    assert!(m.indices().len() > 0, "w = 0.5 で三角形が無い");
    let (lo, hi) = st3_extent(&m);
    assert!(lo.abs() < 1e-2 && (hi - 0.5).abs() < 1e-2, "w = 0.5 の箱 [{lo}, {hi}]");
    let m = st3_run(ST3_SIMPLEX, -0.1, 0.0);
    assert!(m.indices().is_empty(), "w = −0.1 は空のはず（三角形 {}）", m.indices().len() / 3);
    // 厳密な不等式 w > 0 は、w = 0 の断面で空
    let m = st3_run("x>=0,y>=0,z>=0,w>0,x+y+z+w<=1", 0.0, 0.0);
    assert!(m.indices().is_empty(), "w > 0 の w = 0 は空のはず");
    // 4 次元の球の連立 x² + y² + z² + w² ≤ 1, w ≥ 0 は、w = 0.6 で半径 0.8 の球
    let m = st3_run("x^2+y^2+z^2+w^2<=1,w>=0", 0.6, 0.0);
    let (lo, hi) = st3_extent(&m);
    assert!((lo + 0.8).abs() < 2e-2 && (hi - 0.8).abs() < 2e-2, "半径 0.8 の球 [{lo}, {hi}]");
}

/// x–w を回すと w ≥ 0 は表示中の座標の式になるので、そのまま切り取りに使う（描けて、回さないときと形が違う）。
/// w = 0 の断面は回すと x ≥ 0 と w ≥ 0 で挟まれて厚さ 0 になるので、w = 0.3 の断面で比べる
#[test]
fn st3_rotated_simplex() {
    let flat = st3_extent(&st3_run(ST3_SIMPLEX, 0.3, 0.0));
    let m = st3_run(ST3_SIMPLEX, 0.3, 0.4);
    assert!(m.indices().len() > 0, "回した単体が描けない");
    assert!(m.kind().starts_with("不等式の領域（5 本）"), "{}", m.kind());
    let (lo, hi) = st3_extent(&m);
    assert!((lo - flat.0).abs() > 0.05 || (hi - flat.1).abs() > 0.05, "回しても同じ箱 [{lo}, {hi}]（回さないとき [{}, {}]）", flat.0, flat.1);
}

/// 座標を使わない関係（a > 0, b > 0）と、表示していない座標だけの連立（w ≥ 0, w ≤ 1）は今までどおりの誤り
/// （左辺が名前 1 つなら「パラメータの定義は…」、ほかは「表示中の座標…」）
#[test]
fn st3_errors_kept() {
    let space = graph_core::equation::Space::basic(4, [0, 1, 2], vec![0.0; 4]);
    let params = [("a".to_string(), num_complex::Complex64::new(1.0, 0.0)), ("b".to_string(), num_complex::Complex64::new(2.0, 0.0))]
        .into_iter()
        .collect();
    for (src, want) in [("a>0,b>0", "パラメータの定義"), ("a+b>0,b>0", "表示中の座標"), ("w>=0,w<=1", "表示中の座標"), ("x>=0,2a>0", "表示中の座標")] {
        let e = graph_core::equation::compile_with(src, &params, &space).err().unwrap_or_default();
        assert!(e.contains(want), "{src}: {e}");
    }
}

// ---- ST4: 張る空間 span{v₁, …, v_k}（D11）。latex.ts が @span(v₁, …) にし、列が v_i の行列の像（Im）と同じ図・説明にする ----

/// 3D（表示範囲 ±3）で描く。パラメータは (名前, 値)
fn st4_run(src: &str, defs: &str, params: &[(&str, f64)], flat: bool) -> MeshResult {
    graph_core::mesh::set_fixed_timing(true);
    definitions(defs);
    let names: Vec<&str> = params.iter().map(|p| p.0).collect();
    let values: Vec<f64> = params.iter().flat_map(|p| [p.1, 0.0]).collect();
    let m = plot(
        src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "t", &[0.0, 5.0], &names.join(","), &values, "", 3, &[0, 1, 2], &[0.0; 3],
        &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, flat, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"));
    definitions("");
    m
}

/// span{(1,0,1), (0,1,1)}（3307）は Im of 列が同じ 3×2 の行列と同じメッシュ。説明は 2 次元の平面と x + y − z = 0
#[test]
fn st4_span_matches_image() {
    let a = st4_run("@span((1,0,1),(0,1,1))", "", &[], false);
    let b = st4_run("Im ⟦1,0;0,1;1,1⟧", "", &[], false);
    assert!(!a.indices().is_empty(), "span の平面が空");
    assert_eq!(a.indices(), b.indices(), "span と Im の三角形");
    assert_eq!(a.positions().len(), b.positions().len(), "span と Im の頂点の数");
    assert!(a.positions().iter().zip(&b.positions()).all(|(x, y)| (x - y).abs() < 1e-6 || (x.is_nan() && y.is_nan())), "span と Im の頂点");
    assert_eq!(a.kind(), "span{(1, 0, 1), (0, 1, 1)}、(x, y, z) = s(1, 0, 1) + t(0, 1, 1)、x + y − z = 0（2 次元。平面）");
    assert!(b.kind().starts_with("Im ") && b.kind().ends_with("x + y − z = 0（2 次元。平面）"), "{}", b.kind());
}

/// 1 本なら直線（3701。2D の span{(1, 2)} は y = 2x。列が 1 つでも虚部と読まない）。1 次従属なベクトルは階数の次元（3702）
#[test]
fn st4_span_line_and_rank() {
    let m = st4_run("@span((1,2))", "", &[], true);
    assert_eq!(m.kind(), "span{(1, 2)}、(x, y) = t(1, 2)、2x − y = 0（1 次元。直線）");
    let p = m.positions();
    assert!(p.len() >= 6, "直線の頂点が無い");
    assert!(p.chunks(3).filter(|v| v[0].is_finite()).all(|v| (v[1] - 2.0 * v[0]).abs() < 1e-4 && v[2].abs() < 1e-6), "y = 2x の上に無い頂点");
    let m = st4_run("@span((1,0,0),(0,1,0),(1,1,0))", "", &[], false);
    assert_eq!(m.kind(), "span{(1, 0, 0), (0, 1, 0), (1, 1, 0)} = span{(1, 0, 0), (0, 1, 0)}、(x, y, z) = s(1, 0, 0) + t(0, 1, 0)、z = 0（2 次元。平面）");
    assert!(!m.indices().is_empty());
}

/// dim span{(1,2), (2,4)} = 1（3703）・rank も同じ。スライダーの文字の成分で、2 本目が 1 本目に重なると直線に潰れる。ベクトルの名前も使える
#[test]
fn st4_span_dimension_sliders_and_names() {
    assert_eq!(value("@dim @span((1,2),(2,4))"), 1.0);
    assert_eq!(value("@rank(@span((1,0,1),(0,1,1)))"), 2.0);
    assert!(st4_run("@dim @span((1,2),(2,4))", "", &[], true).kind().starts_with("dim = 1"));
    let plane = st4_run("@span((1,0,0),(1,a,0))", "", &[("a", 1.0)], false);
    assert!(plane.kind().ends_with("（2 次元。平面）") && !plane.indices().is_empty(), "{}", plane.kind());
    let line = st4_run("@span((1,0,0),(1,a,0))", "", &[("a", 0.0)], false);
    assert!(line.kind().ends_with("（1 次元。直線）") && line.indices().is_empty(), "{}", line.kind());
    let m = st4_run("@span({vec_u},(0,0,1))", "{vec_u}=(1,2,0)", &[], false);
    assert!(m.kind().starts_with("span{u, (0, 0, 1)} = span{(1, 2, 0), (0, 0, 1)}、"), "{}", m.kind());
}

/// 行列・成分の数の違うベクトル・式の中の span は誤りの文。Im のベクトル（虚部）は今のまま
#[test]
fn st4_span_errors() {
    for (src, want) in [
        ("@span(⟦1,2;3,4⟧)", "ベクトルを並べて"),
        ("@span((1,2),(1,2,3))", "成分の数がそろって"),
        ("x+@span((1,2))", "1 行にそれだけ"),
        ("@span((1,2,3,4))", "4 次元の空間の中の集合なので描けません（ベクトルの成分を 3 つ以下"),
    ] {
        let e = graph_core::equation::compile(src).err().unwrap_or_default();
        assert!(e.contains(want), "{src}: {e}");
    }
    let m = st4_run("Im {vec_b}", "{vec_b}=(1+i,2,3i)", &[], false);
    assert!(!m.kind().contains("span"), "{}", m.kind());
}
