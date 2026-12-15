//! 2 次形式 $\mathbf x^\top A\mathbf x = c$（文書 14 `docs/plan-linear-maps.md` の LX10）の物差し:
//! `\vec{x}^{T}A\vec{x}`（計算エンジンの字では `{vec_x} ^(T)A {vec_x}`）・内積の形 `\vec{x}\cdot A\vec{x}`（`{vec_x} *A {vec_x}`）を、
//! 成分で書いた $\begin{pmatrix}x&y\end{pmatrix}A\begin{pmatrix}x\\y\end{pmatrix}$ と同じ点の集まりに描き、
//! 対称部分 $S = \tfrac12(A + A^\top)$ の固有値の符号で種類の文（楕円・双曲線・…）を出し、主軸の直線と半軸の端の点（役 15）を返す。
//! （`\top`・`\mathbf` が同じ字になることは `web/src/lib/latex.test.ts`）

use graph_core::linalg::Matrix;
use graph_core::quadratic_form::QuadraticForm;

/// 表示範囲 [−3, 3]³ で描く（定義の行 defs・スライダー params・2D 表示か flat）
fn draw_with(src: &str, defs: &str, params: &[(&str, f64)], flat: bool) -> graph_core::MeshResult {
    graph_core::definitions(defs);
    let names = params.iter().map(|p| p.0).collect::<Vec<_>>().join(",");
    // 値は (実部, 虚部) の組
    let values: Vec<f64> = params.iter().flat_map(|p| [p.1, 0.0]).collect();
    graph_core::plot(
        src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "", &[], &names, &values, "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10],
        &[0.0; 5], 0.0, 0, false, flat, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("描けない: {src}（{defs}）"))
}

fn draw(src: &str, defs: &str) -> graph_core::MeshResult {
    draw_with(src, defs, &[], true)
}

/// 主軸の部品（役, 形, 点）
fn axes_of(m: &mut graph_core::MeshResult) -> Vec<(u32, u32, Vec<[f64; 3]>)> {
    let index = m.quadratic_axes_index();
    let pts = m.take_quadratic_axes_points();
    index
        .chunks_exact(5)
        .map(|p| {
            let (start, n) = (p[3] as usize, p[4] as usize);
            (p[0], p[1], (start..start + n).map(|k| [pts[3 * k] as f64, pts[3 * k + 1] as f64, pts[3 * k + 2] as f64]).collect())
        })
        .collect()
}

/// 頂点の並びが同じか（線の切れ目の NaN どうしも同じとみなす）
fn same_points(a: &[f32], b: &[f32]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x == y || (x.is_nan() && y.is_nan()))
}

/// $\mathbf x^\top A\mathbf x$
fn form(a: &Matrix, p: &[f64; 3]) -> f64 {
    let n = a.rows;
    (0..n).flat_map(|i| (0..n).map(move |j| (i, j))).map(|(i, j)| p[i] * a.a[i * n + j] * p[j]).sum()
}

fn quad(rows: usize, a: &[f64], c: f64) -> QuadraticForm {
    QuadraticForm::new(&Matrix::new(rows, rows, a.to_vec()), c, "A", false)
}

const A: &str = "A=⟦2,1;1,2⟧";

#[test]
fn same_points_as_the_component_form() {
    let base = draw("⟦x,y⟧ A ⟦x;y⟧ =1", A);
    let want = base.positions();
    assert!(want.len() > 30, "楕円が描けていない（{} 個）", want.len());
    // 成分で書いた形は今までどおり（2 次形式の文は付けない）
    assert!(!base.kind().starts_with("2 次形式"), "{}", base.kind());
    for src in ["{vec_x} ^(T)A {vec_x} =1", "{vec_x} *A {vec_x} =1", "{vec_x} ^(T) ⟦2,1;1,2⟧ {vec_x} =1"] {
        let m = draw(src, A);
        let got = m.positions();
        assert_eq!(got.len(), want.len(), "{src}: 点の数");
        let diff = got.iter().zip(&want).fold(0.0f64, |d, (a, b)| d.max((a - b).abs() as f64));
        assert!(diff <= 1e-9, "{src}: 点の差 {diff}");
        assert!(m.kind().starts_with("2 次形式 · 楕円"), "{src}: {}", m.kind());
    }
    // 3D 表示（3×3）も同じ
    let b = "B=⟦1,0,0;0,2,0;0,0,3⟧";
    let want = draw_with("⟦x,y,z⟧ B ⟦x;y;z⟧ =1", b, &[], false).positions();
    let got = draw_with("{vec_x} ^(T)B {vec_x} =1", b, &[], false).positions();
    assert!(want.len() > 100);
    assert!(same_points(&got, &want), "3×3 の楕円面の点");
}

#[test]
fn shape_texts() {
    let kind = |src: &str, defs: &str| draw(src, defs).kind();
    let t = kind("{vec_x} ^(T)A {vec_x} =1", A);
    assert_eq!(t, "2 次形式 · 楕円（主軸 (1, 1) の向きに半軸 0.57735、(1, −1) の向きに半軸 1） · 固有値 3, 1");
    let t = kind("{vec_x} ^(T) ⟦1,0;0,-1⟧ {vec_x} =1", "");
    assert!(t.starts_with("2 次形式 · 双曲線（主軸 (1, 0) の向きに頂点まで 1。漸近線の傾き 1 と −1）"), "{t}");
    let t = kind("{vec_x} ^(T) ⟦1,0;0,0⟧ {vec_x} =1", "");
    assert!(t.contains("平行な 2 直線（(0, 1) の向き。原点からの距離 1）"), "{t}");
    let t = kind("{vec_x} ^(T) ⟦-1,0;0,-1⟧ {vec_x} =1", "");
    assert!(t.contains("点が無い"), "{t}");
    // 対称でない（xy = 1）: ½(A + Aᵀ) で考える
    let t = kind("{vec_x} ^(T) ⟦0,1;0,0⟧ {vec_x} =1", "");
    assert!(t.contains("双曲線（主軸 (1, 1) の向きに頂点まで 1.414214"), "{t}");
    assert!(t.contains("½(A + Aᵀ) の固有値 0.5, −0.5") && t.contains("対称でないので"), "{t}");
    // 円・右辺が負（−A と −c に直す）・不等式（境界）
    assert!(kind("{vec_x} ^(T) ⟦4,0;0,4⟧ {vec_x} =1", "").contains("円（半径 0.5）"));
    let t = kind("{vec_x} ^(T) ⟦-2,-1;-1,-2⟧ {vec_x} =-1", "");
    assert!(t.contains("楕円（主軸 (1, 1) の向きに半軸 0.57735、(1, −1) の向きに半軸 1）") && t.contains("固有値 −1, −3"), "{t}");
    assert!(kind("{vec_x} ^(T)A {vec_x} <=1", A).starts_with("2 次形式 · 境界: 楕円"));
    // 3×3（3D 表示）
    let kind3 = |m: &str| draw_with(&format!("{{vec_x}} ^(T) {m} {{vec_x}} =1"), "", &[], false).kind();
    let t = kind3("⟦1,0,0;0,2,0;0,0,3⟧");
    assert!(t.starts_with("2 次形式 · 楕円面（主軸 (0, 0, 1)・(0, 1, 0)・(1, 0, 0) の向きに半軸 0.57735, 0.707107, 1）"), "{t}");
    assert!(kind3("⟦1,0,0;0,1,0;0,0,-1⟧").contains("一葉双曲面（軸 (0, 0, 1)。くびれの半径 1）"));
    assert!(kind3("⟦1,0,0;0,-1,0;0,0,-1⟧").contains("二葉双曲面（軸 (1, 0, 0)。頂点まで 1）"));
    // 2D 表示の 3×3 は切り口、3D 表示の 2×2 は柱
    assert!(draw("{vec_x} ^(T) ⟦1,0,0;0,2,0;0,0,3⟧ {vec_x} =1", "").kind().ends_with("（2D 表示はその切り口）"));
    assert!(draw_with("{vec_x} ^(T)A {vec_x} =1", A, &[], false).kind().ends_with("（空間では z の向きに伸びた柱）"));
}

#[test]
fn shapes_by_signs() {
    let t = |rows: usize, a: &[f64], c: f64| quad(rows, a, c).shape_text();
    // c = 0
    assert_eq!(t(2, &[1.0, 0.0, 0.0, 2.0], 0.0), "原点だけ");
    assert_eq!(t(2, &[1.0, 0.0, 0.0, -4.0], 0.0), "交わる 2 直線（傾き 0.5 と −0.5）");
    assert_eq!(t(2, &[0.0, 0.0, 0.0, 1.0], 0.0), "1 本の直線（(1, 0) の向き）");
    assert_eq!(t(2, &[0.0; 4], 0.0), "平面全体");
    assert_eq!(t(2, &[0.0; 4], 1.0), "点が無い（左辺はいつも 0 以下）");
    // 縦の漸近線: x² − x y = 1 は x = 0 と y = x が漸近線
    assert!(t(2, &[1.0, -0.5, -0.5, 0.0], 1.0).contains("漸近線の傾き 1 と ∞（縦）"), "{}", t(2, &[1.0, -0.5, -0.5, 0.0], 1.0));
    // 3×3
    let d = |a: f64, b: f64, c: f64| [a, 0.0, 0.0, 0.0, b, 0.0, 0.0, 0.0, c];
    assert_eq!(t(3, &d(1.0, 1.0, 1.0), 4.0), "球（半径 2）");
    assert_eq!(t(3, &d(1.0, 1.0, 4.0), 1.0), "楕円面（回転楕円面。軸 (0, 0, 1) の向きに半軸 0.5、それに直交する向きに半軸 1）");
    assert_eq!(t(3, &d(1.0, 4.0, 0.0), 1.0), "楕円柱（軸 (0, 0, 1)。半軸 0.5, 1）");
    assert_eq!(t(3, &d(1.0, 1.0, 0.0), 1.0), "円柱（軸 (0, 0, 1)。半径 1）");
    assert_eq!(t(3, &d(1.0, 0.0, -1.0), 1.0), "双曲柱（軸 (0, 1, 0)）");
    assert_eq!(t(3, &d(0.0, 4.0, 0.0), 1.0), "平行な 2 平面（法線 (0, 1, 0)。原点からの距離 0.5）");
    assert_eq!(t(3, &d(-1.0, 0.0, -2.0), 1.0), "点が無い（左辺はいつも 0 以下）");
    assert_eq!(t(3, &d(1.0, 1.0, -1.0), 0.0), "円錐（軸 (0, 0, 1)）");
    assert_eq!(t(3, &d(1.0, 2.0, -1.0), 0.0), "楕円錐（軸 (0, 0, 1)）");
    assert_eq!(t(3, &d(1.0, 1.0, 0.0), 0.0), "1 本の直線（(0, 0, 1) の向き）");
    assert_eq!(t(3, &d(1.0, 0.0, -1.0), 0.0), "交わる 2 平面");
    assert_eq!(t(3, &d(0.0, 0.0, 3.0), 0.0), "1 枚の平面（法線 (0, 0, 1)）");
    assert_eq!(t(3, &d(-1.0, -2.0, -3.0), 0.0), "原点だけ");
    assert_eq!(t(3, &[0.0; 9], 0.0), "空間全体");
    // 0 とみなす固有値は 10⁻⁹ max|s_ij| 以内（丸め誤差の 1e−17 で種類が変わらない）
    assert_eq!(t(2, &[1.0, 0.0, 0.0, 1e-17], 1.0), "平行な 2 直線（(0, 1) の向き。原点からの距離 1）");
}

#[test]
fn eigenvectors_are_orthonormal() {
    // 対称でない・重なった固有値・回した行列
    let cases: [(usize, Vec<f64>); 4] = [
        (2, vec![2.0, 1.0, 1.0, 2.0]),
        (2, vec![0.3, 1.7, -0.4, -2.0]),
        (3, vec![2.0, 1.0, 0.0, 1.0, 2.0, 0.0, 0.0, 0.0, 3.0]),
        (3, vec![1.0, 0.2, -0.7, 0.2, -2.0, 0.5, -0.7, 0.5, 0.4]),
    ];
    for (n, a) in cases {
        let q = quad(n, &a, 1.0);
        for i in 0..n {
            let v = q.vectors[i];
            // S v = λ v
            let sv: Vec<f64> = (0..n).map(|r| (0..n).map(|k| q.sym.a[r * n + k] * v[k]).sum()).collect();
            for r in 0..n {
                assert!((sv[r] - q.values[i] * v[r]).abs() <= 1e-12, "{a:?}: S v ≠ λ v");
            }
            for j in 0..n {
                let d: f64 = (0..3).map(|k| v[k] * q.vectors[j][k]).sum();
                assert!((d - if i == j { 1.0 } else { 0.0 }).abs() <= 1e-12, "{a:?}: 正規直交でない");
            }
        }
        assert!(q.values.windows(2).all(|w| w[0] >= w[1]), "大きい順");
    }
}

#[test]
fn axes_tips_lie_on_the_curve() {
    let cases: [(usize, Vec<f64>, f64); 7] = [
        (2, vec![2.0, 1.0, 1.0, 2.0], 1.0),
        (2, vec![1.0, 0.0, 0.0, -1.0], 1.0),
        (2, vec![0.0, 1.0, 0.0, 0.0], 1.0),
        (2, vec![0.3, 1.7, -0.4, -2.0], -2.5),
        (3, vec![1.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 3.0], 1.0),
        (3, vec![1.0, 0.2, -0.7, 0.2, -2.0, 0.5, -0.7, 0.5, 0.4], 2.0),
        (3, vec![1.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, -1.0], 1.0),
    ];
    for (n, a, c) in cases {
        let q = quad(n, &a, c);
        let m = Matrix::new(n, n, a.clone());
        let tips = q.tips();
        assert!(!tips.is_empty(), "{a:?}: 端の点が無い");
        for p in &tips {
            let v = form(&m, p);
            assert!((v - c).abs() <= 1e-9, "{a:?}: x^T A x = {v} ≠ {c}");
        }
    }
    // 描いた部品（f32）: 楕円 2×2 で直線 2 本と端の点 4 つ、役 15
    let mut m = draw("{vec_x} ^(T)A {vec_x} =1", A);
    let parts = axes_of(&mut m);
    assert_eq!(parts.iter().map(|p| (p.0, p.1, p.2.len())).collect::<Vec<_>>(), vec![(15, 0, 4), (15, 3, 4)]);
    let am = Matrix::new(2, 2, vec![2.0, 1.0, 1.0, 2.0]);
    for p in &parts[1].2 {
        assert!((form(&am, p) - 1.0).abs() <= 1e-6, "{p:?}");
    }
    // 直線は表示範囲の箱の角まで（2D は √18）
    let far = parts[0].2.iter().map(|p| (p[0] * p[0] + p[1] * p[1]).sqrt()).fold(0.0, f64::max);
    assert!((far - 18f64.sqrt()).abs() < 1e-5, "{far}");
    // 円は主軸が決まらないので部品なし。3D の楕円面は直線 3 本と端の点 6 つ。2D 表示の 3×3 は描かない
    assert!(axes_of(&mut draw("{vec_x} ^(T) ⟦4,0;0,4⟧ {vec_x} =1", "")).is_empty());
    let mut m3 = draw_with("{vec_x} ^(T) ⟦1,0,0;0,2,0;0,0,3⟧ {vec_x} =1", "", &[], false);
    assert_eq!(axes_of(&mut m3).iter().map(|p| p.2.len()).collect::<Vec<_>>(), vec![6, 6]);
    assert!(axes_of(&mut draw("{vec_x} ^(T) ⟦1,0,0;0,2,0;0,0,3⟧ {vec_x} =1", "")).is_empty());
    // 双曲線は頂点 2 つ
    let mut mh = draw("{vec_x} ^(T) ⟦1,0;0,-1⟧ {vec_x} =1", "");
    let ph = axes_of(&mut mh);
    assert_eq!(ph.iter().map(|p| p.2.len()).collect::<Vec<_>>(), vec![4, 2]);
}

#[test]
fn defined_vector_does_not_change_the_reading() {
    let plain = draw("{vec_x} ^(T)A {vec_x} =1", A);
    let shadowed = draw("{vec_x} ^(T)A {vec_x} =1", &format!("{A}\n{{vec_x}}=(1,2)"));
    assert_eq!(shadowed.kind(), plain.kind());
    assert!(same_points(&shadowed.positions(), &plain.positions()));
}

#[test]
fn slider_changes_the_shape() {
    // A = [[1, a], [a, 1]]: |a| < 1 で楕円、|a| > 1 で双曲線。主軸は (1, 1)・(1, −1) のまま、長い軸が入れ替わる
    let defs = "A=⟦1,a;a,1⟧";
    let src = "{vec_x} ^(T)A {vec_x} =1";
    let e = draw_with(src, defs, &[("a", 0.5)], true);
    assert!(e.kind().contains("楕円（主軸 (1, 1) の向きに半軸 0.816497、(1, −1) の向きに半軸 1.414214）"), "{}", e.kind());
    assert!(e.used_params().split(',').any(|p| p == "a"), "スライダー a で描き直す: {}", e.used_params());
    let h = draw_with(src, defs, &[("a", 2.0)], true);
    assert!(h.kind().contains("双曲線（主軸 (1, 1) の向きに頂点まで 0.57735"), "{}", h.kind());
    let p = draw_with(src, defs, &[("a", 1.0)], true);
    assert!(p.kind().contains("平行な 2 直線（(1, −1) の向き"), "{}", p.kind());
}

#[test]
fn other_forms_are_unchanged() {
    // 正方でない行列・行列でない真ん中は、今までどおり（2 次形式として読まない）
    let bad = std::panic::catch_unwind(|| draw("{vec_x} ^(T) ⟦1,2;3,4;5,6⟧ {vec_x} =1", "").kind());
    assert!(bad.is_err(), "3×2 は描けない");
    // ベクトルの内積 v · w・行列の等式の誤りは変わらない
    let v = draw("{vec_v} * {vec_w} = x", "{vec_v}=(1,2)\n{vec_w}=(3,4)");
    assert!(!v.kind().starts_with("2 次形式"));
    let eq = std::panic::catch_unwind(|| draw("A {vec_x} = {vec_x}", A).kind());
    assert!(eq.is_err());
    // 係数の付いた形 3 xᵀ A x = 1 も同じ点（文は付けない: 式の全体が 2 次形式ではない）
    let m = draw("3 {vec_x} ^(T)A {vec_x} =1", A);
    assert!(m.positions().len() > 30 && !m.kind().starts_with("2 次形式"), "{}", m.kind());
}
