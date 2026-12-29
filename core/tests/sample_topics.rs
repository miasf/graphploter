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

/// スライダーと数だけの等式が座標の式と並ぶ行（x ≥ 0, 2a = 2）は今までどおりの誤り。表示していない座標だけの連立（w ≥ 0, w ≤ 1）は、断面の値で全部か空か。値の決まったスライダーだけの不等式（a > 0, b > 0）は、
/// 左辺が名前 1 つでも、今の値での真偽（前は「パラメータの定義は、1 行に 1 つだけ」という別の誤りだった）
#[test]
fn st3_errors_kept() {
    let space = graph_core::equation::Space::basic(4, [0, 1, 2], vec![0.0; 4]);
    let params = [("a".to_string(), num_complex::Complex64::new(1.0, 0.0)), ("b".to_string(), num_complex::Complex64::new(2.0, 0.0))]
        .into_iter()
        .collect();
    for (src, want) in [("x>=0,2a=2", "表示中の座標"), ("x>=0,a=1", "パラメータの定義")] {
        let e = graph_core::equation::compile_with(src, &params, &space).err().unwrap_or_default();
        assert!(e.contains(want), "{src}: {e}");
    }
    for (src, want) in [("w>=0,w<=1", "すべての点が入ります"), ("w>0,w<=1", "この断面は空です")] {
        let kind = graph_core::views::look(src, &params, &space, [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], false, "").map(|l| l.kind).unwrap_or_default();
        assert!(kind.contains(want), "{src}: {kind}");
    }
    for (src, want) in [("a>0,b>0", "（真）"), ("a>0,b>2", "（偽）"), ("a+b>0,b>0", "（真）"), ("a+b>4,b>0", "（偽）"), ("a<b", "（真）")] {
        let _ = graph_core::generic::install("", &mut [src.to_string()], &params);
        let kind = graph_core::views::look(src, &params, &space, [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], true, "").map(|l| l.kind).unwrap_or_default();
        assert!(kind.contains(want), "{src}: {kind}");
    }
    // 座標の不等式と並ぶ、スライダーだけの不等式は、全体に掛かる条件（文書 33 の TI10）
    assert!(graph_core::equation::compile_with("x>=0,2a>0", &params, &space).is_ok());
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

// ---- ST5: 「または」のかたまりの刈り込みと上限 64（D12）。集合の差の否定がかたまりを掛け算で増やすので、
// 矛盾するかたまり（y = 0 と y ≠ 0、x ≤ 1/3 と x ≥ 2/3）を捨て、同じかたまりを 1 つにしてから数える ----

/// 立方体から、2 つの座標が真ん中の 3 分の 1（開区間）に入る所を除く（メンガーのスポンジの 1 段目）
const ST5_SPONGE: &str = "⦃(x,y,z)∣0<=x<=1,0<=y<=1,0<=z<=1⦄ ∖( ⦃(x,y,z)∣1/3<x<2/3,1/3<y<2/3⦄ ∪ ⦃(x,y,z)∣1/3<y<2/3,1/3<z<2/3⦄ ∪ ⦃(x,y,z)∣1/3<z<2/3,1/3<x<2/3⦄ )";
/// 線分 [0, 1] から開区間を 3 つ除く（カントール集合の 2 段目）
const ST5_CANTOR: &str = "⦃(x,y)∣y=0,0<=x<=1⦄ ∖( ⦃(x,y)∣y=0,1/3<x<2/3⦄ ∪ ⦃(x,y)∣y=0,1/9<x<2/9⦄ ∪ ⦃(x,y)∣y=0,7/9<x<8/9⦄ )";
/// 除く長さを変えた 2 段目（真ん中の 1/4、残りの真ん中の 1/16）
const ST5_FAT: &str = "⦃(x,y)∣y=0,0<=x<=1⦄ ∖( ⦃(x,y)∣y=0,3/8<x<5/8⦄ ∪ ⦃(x,y)∣y=0,5/32<x<7/32⦄ ∪ ⦃(x,y)∣y=0,25/32<x<27/32⦄ )";

fn st5_clauses(src: &str) -> Result<Vec<Vec<graph_core::logic::Lit>>, String> {
    let f = graph_core::parser::parse_formula(src, &[]).unwrap_or_else(|e| panic!("{src}: {e}"));
    graph_core::logic::clauses(&f, &["x".into(), "y".into(), "z".into()], &|_: &str| None)
}

/// 選言標準形での点 (x, y, z) の所属（原子を 1 つずつ計算する）
fn st5_holds(cs: &[Vec<graph_core::logic::Lit>], p: [f64; 3]) -> bool {
    use graph_core::logic::Op;
    let at = |e: &graph_core::parser::Expr| {
        let prog = graph_core::eval::Program::compile(e, &["x", "y", "z"]).unwrap();
        let mut out = [0.0];
        prog.eval_batch_real(&[&[p[0]], &[p[1]], &[p[2]]], &mut out);
        out[0]
    };
    cs.iter().any(|c| {
        c.iter().all(|l| {
            let (a, b) = (at(&l.l), at(&l.r));
            match l.op {
                Op::Lt => a < b,
                Op::Le => a <= b,
                Op::Eq => a == b,
                Op::Ne => a != b,
            }
        })
    })
}

/// 刈り込みで答えの集合が変わらない: 1/18 刻みの格子（区間の端 1/3・2/3・1/9 … の上の点と、箱の外を含む）で、
/// 選言標準形の所属が集合の定義のままの所属と一致する
#[test]
fn st5_pruned_sets_keep_their_points() {
    let mid = |v: f64| 1.0 / 3.0 < v && v < 2.0 / 3.0;
    let unit = |v: f64| (0.0..=1.0).contains(&v);
    let cs = st5_clauses(ST5_SPONGE).unwrap();
    // 刈り込む前は 4³ = 64 個。矛盾を捨てて同じかたまりを 1 つにすると 20 個
    assert_eq!(cs.len(), 20, "かたまりの数");
    let grid: Vec<f64> = (-1..=19).map(|k| k as f64 / 18.0).collect();
    let mut kept = 0;
    for &x in &grid {
        for &y in &grid {
            for &z in &grid {
                let want = unit(x) && unit(y) && unit(z) && !((mid(x) && mid(y)) || (mid(y) && mid(z)) || (mid(z) && mid(x)));
                assert_eq!(st5_holds(&cs, [x, y, z]), want, "({x}, {y}, {z})");
                kept += usize::from(want);
            }
        }
    }
    assert!(kept > 0);
    // 27 個の小さな立方体の真ん中: 残るのは 20 個（2 つ以上の座標が真ん中のものが除かれる）
    let centers = [1.0 / 6.0, 0.5, 5.0 / 6.0];
    let left = (0..27).map(|k| [centers[k % 3], centers[k / 3 % 3], centers[k / 9]]).filter(|&p| st5_holds(&cs, p)).count();
    assert_eq!(left, 20);
    for (src, gaps) in [
        (ST5_CANTOR, [(1.0, 3.0, 2.0, 3.0), (1.0, 9.0, 2.0, 9.0), (7.0, 9.0, 8.0, 9.0)]),
        (ST5_FAT, [(3.0, 8.0, 5.0, 8.0), (5.0, 32.0, 7.0, 32.0), (25.0, 32.0, 27.0, 32.0)]),
    ] {
        let cs = st5_clauses(src).unwrap();
        // 刈り込む前は 3³ = 27 個（y ≠ 0 を含む）。残るのは区間 4 本
        assert_eq!(cs.len(), 4, "{src}: かたまりの数");
        let xs: Vec<f64> = (-4..=292).map(|k| k as f64 / 288.0).chain(gaps.iter().flat_map(|g| [g.0 / g.1, g.2 / g.3])).collect();
        for x in xs {
            for y in [0.0, 1e-9, -0.5] {
                let want = y == 0.0 && unit(x) && !gaps.iter().any(|g| g.0 / g.1 < x && x < g.2 / g.3);
                assert_eq!(st5_holds(&cs, [x, y, 0.0]), want, "{src}: ({x}, {y})");
            }
        }
    }
}

/// 3D の 1 段目は不等式の領域として描け（箱 [0, 1]³ の中）、2D の 2 段目は線分 4 本（点の x の切れ目が取り除く区間の端）。
/// 十字 1 本だけを取り除く形は矛盾が無いので、かたまりは今までどおり 4 個
#[test]
fn st5_sponge_and_cantor_draw() {
    let m = st4_run(ST5_SPONGE, "", &[], false);
    assert_eq!(m.kind(), "不等式の領域");
    assert!(!m.indices().is_empty());
    let (lo, hi) = st3_extent(&m);
    assert!(lo > -1e-3 && hi < 1.0 + 1e-3, "箱の外 [{lo}, {hi}]");
    for (src, ends) in [
        (ST5_CANTOR, [1.0 / 9.0, 2.0 / 9.0, 1.0 / 3.0, 2.0 / 3.0, 7.0 / 9.0, 8.0 / 9.0]),
        (ST5_FAT, [5.0 / 32.0, 7.0 / 32.0, 3.0 / 8.0, 5.0 / 8.0, 25.0 / 32.0, 27.0 / 32.0]),
    ] {
        let p = st4_run(src, "", &[], true).positions();
        let mut xs: Vec<f32> = p.chunks(3).filter(|v| v[0].is_finite()).map(|v| v[0]).collect();
        assert!(!xs.is_empty(), "{src}: 点が無い");
        xs.sort_by(f32::total_cmp);
        xs.dedup();
        assert!(xs[0].abs() < 1e-6 && (xs[xs.len() - 1] - 1.0).abs() < 1e-6, "{src}: 端 {} {}", xs[0], xs[xs.len() - 1]);
        let jumps: Vec<f32> = xs.windows(2).filter(|w| w[1] - w[0] > 0.02).flat_map(|w| [w[0], w[1]]).collect();
        assert_eq!(jumps.len(), 6, "{src}: 切れ目 {jumps:?}");
        assert!(jumps.iter().zip(ends).all(|(a, b)| (*a as f64 - b).abs() < 1e-6), "{src}: 切れ目 {jumps:?}");
    }
    let cross = st5_clauses("⦃(x,y,z)∣0<=x<=1,0<=y<=1,0<=z<=1⦄ ∖ ⦃(x,y,z)∣1/3<x<2/3,1/3<y<2/3⦄").unwrap();
    assert_eq!(cross.iter().map(Vec::len).collect::<Vec<_>>(), vec![7; 4]);
}

/// 上限 64: 刈り込めない 2 択を 6 つ掛けると 64 個で描け、7 つで 128 個は誤り。文に数の目安が付く
#[test]
fn st5_limit_and_count() {
    let pairs = ["x", "y", "z", "x+y", "x-y", "y+z", "x+z"].map(|e| format!("({e}<1 ∨ {e}>2)"));
    assert_eq!(st5_clauses(&pairs[..6].join(" ∧ ")).unwrap().len(), 64);
    let e = st5_clauses(&pairs.join(" ∧ ")).unwrap_err();
    assert_eq!(e, "条件が複雑すぎます（「または」で分けると約 128 個になり、64 個を超えます）");
    // 同じかたまりは 1 つ（x < 1 ∨ x < 1）。矛盾しない別の式どうしは捨てない
    assert_eq!(st5_clauses("x<1 ∨ x<1").unwrap().len(), 1);
    assert_eq!(st5_clauses("(x<1 ∨ y>2) ∧ (y<3 ∨ x>0)").unwrap().len(), 4);
    assert_eq!(st5_clauses("(x<1 ∨ y>2) ∧ (y<1 ∨ x>2)").unwrap().len(), 2); // x < 1 ∧ x > 2 と y > 2 ∧ y < 1 を捨てる
    // 矛盾: 等式と ≠・<、数との比べ（端が同じで片方が厳密）。端が同じで両方 ≤ なら 1 点が残る。
    // 矛盾するかたまりは「または」のほか（z > 5）だけを残す
    let left = |c: &str| st5_clauses(&format!("({c}) ∨ z>5")).unwrap().len();
    for c in ["y=0 ∧ y≠0", "x+y=1 ∧ x+y<1", "x<1/3 ∧ x>=1/3", "x=2 ∧ x<=1", "x^2<y ∧ y<=x^2"] {
        assert_eq!(left(c), 1, "{c}");
    }
    assert_eq!(left("x<=1/3 ∧ x>=1/3"), 2);
    // 全部が矛盾すれば、空集合の式として 1 つ残す（今までどおり空集合の説明になる）
    assert_eq!(st5_clauses("x>0 ∧ x<0").unwrap().len(), 1);
}
