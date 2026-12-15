//! 小窓の線形写像の行（文書 18 `docs/plan-param-plane.md` の PP8）の物差し: 点を動かしている間に画面のスレッドで作り直す鍵
//! （`linear_keys_now`）が、行の計算（`plot` の `linear_keys`・`linear_turns`・`linear_collapse`）と同じ数になること。
//! サンプルの行列 $A = \begin{pmatrix}1 & a\\ b & 1\end{pmatrix}$ の (a, b) = (0, 0)・(1, 1)・(2, 1) の鍵も確かめる

/// 2D 表示・表示範囲 [−3, 3]² で線形写像の行を描く（定義の行 defs・パラメータ (名前, 値)）
fn draw(src: &str, defs: &str, staged: bool, params: &[(&str, f64)]) -> graph_core::MeshResult {
    let (names, values) = args(params);
    graph_core::definitions(defs);
    graph_core::linear_style(1.0, staged);
    graph_core::plot(
        src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "", &[], &names, &values, "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10],
        &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("描けない: {src}（{defs}）"))
}

/// パラメータの名前（カンマ区切り）と値（実部・虚部の組）
fn args(params: &[(&str, f64)]) -> (String, Vec<f64>) {
    (params.iter().map(|p| p.0).collect::<Vec<_>>().join(","), params.iter().flat_map(|p| [p.1, 0.0]).collect())
}

/// 画面のスレッドの鍵（[鍵の数, 鍵…, 道の数, 道…, 潰れる s の数, s…] を 3 つに分ける）
fn now(src: &str, defs: &str, staged: bool, params: &[(&str, f64)]) -> [Vec<f64>; 3] {
    let (names, values) = args(params);
    graph_core::definitions(defs);
    let raw = graph_core::linear_keys_now(src, &names, &values, staged).unwrap_or_else(|_| panic!("鍵を作れない: {src}"));
    let mut out: [Vec<f64>; 3] = Default::default();
    let mut k = 0;
    for part in &mut out {
        let n = raw[k] as usize;
        *part = raw[k + 1..k + 1 + n].to_vec();
        k += 1 + n;
    }
    assert_eq!(k, raw.len(), "並びの長さ");
    out
}

const SAMPLE: &str = "@linear(⟦1,a;b,1⟧)";

#[test]
fn keys_match_the_plot() {
    // 1 段（直に書いた行列・定義の名前）と、段に分けた積（LX7）・べき。回転を含む行列は回転として動かす道の数（LX9）もある
    let defs = "A=⟦1,a;b,1⟧\nB=⟦0,-1;1,0⟧";
    let cases: [(&str, &str, bool); 6] = [
        (SAMPLE, "", false),
        ("@linear(A)", defs, false),
        ("@linear(A B)", defs, true),
        ("@linear(A B)", defs, false),
        ("@linear(B^2 A)", defs, true),
        ("@linear(⟦cos(a),-sin(a);sin(a),cos(a)⟧)", "", false),
    ];
    for (src, d, staged) in cases {
        for ab in [(0.0, 0.0), (1.0, 1.0), (2.0, 1.0), (-0.7, 2.3)] {
            let p = [("a", ab.0), ("b", ab.1)];
            let m = draw(src, d, staged, &p);
            let [keys, turns, collapse] = now(src, d, staged, &p);
            assert_eq!(keys, m.linear_keys(), "鍵: {src} {ab:?}");
            assert_eq!(turns, m.linear_turns(), "回転として動かす道: {src} {ab:?}");
            assert_eq!(collapse, m.linear_collapse(), "潰れる s: {src} {ab:?}");
        }
    }
}

#[test]
fn sample_keys() {
    let key = |a: f64, b: f64| now(SAMPLE, "", false, &[("a", a), ("b", b)])[0].clone();
    // (0, 0): 単位行列（格子が動かない）
    assert_eq!(key(0.0, 0.0), vec![2.0, 1.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
    // (1, 1): 行が (1, 1)・(1, 1) で、どの点も直線 y = x の上へ
    let k = key(1.0, 1.0);
    assert_eq!(&k[2..8], &[1.0, 1.0, 0.0, 1.0, 1.0, 0.0]);
    // (2, 1): det = 1 − ab = −1
    let k = key(2.0, 1.0);
    let det = k[2] * k[6] - k[3] * k[5];
    assert_eq!(det, -1.0);
    // 行列でない・大きさの違う式は、行の計算と同じ文の誤り
    graph_core::definitions("");
    assert!(graph_core::linear_keys_of("@linear(a)", &[("a".to_string(), num_complex::Complex64::new(1.0, 0.0))].into_iter().collect(), false).is_err());
}
