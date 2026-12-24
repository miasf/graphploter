//! 範囲に引数・座標の入る Σ・Π（文書 36 の RG3）: 約数の和・互いに素な数の和・階段のグラフ。答えは手計算。
//! 式は計算エンジンの文（`latexToText` の出力）

#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::Plot;
use graph_core::{definitions, plot, view_settings, MeshResult};
use sets::Sets;

/// 整数の点の行が描く点
fn lattice(rows: &[&str], x: [f64; 2]) -> Vec<[f64; 2]> {
    let mut own = [rows.last().unwrap().to_string()];
    let _d = graph_core::generic::install(&rows.join("\n"), &mut own, &Default::default()).unwrap();
    let look = graph_core::views::look(&own[0], &Default::default(), &graph_core::equation::Space::standard(), [x[0], x[1], -10.0, 10.0, -10.0, 10.0], true, "").unwrap_or_else(|e| panic!("{rows:?}: {e}"));
    assert!(look.kind.contains("整数の点"), "{rows:?}: {}", look.kind);
    match look.plot {
        Plot::Points { points, line: false, .. } => points.iter().map(|p| [p[0], p[1]]).collect(),
        p => panic!("{rows:?}: {}", p.kind_label()),
    }
}

/// 行の値（`y = f(x)` の行を、x の並びで）。値の無い所は NaN
fn values(row: &str, xs: &[f64]) -> Vec<f64> {
    let _d = graph_core::generic::install("", &mut [row.to_string()], &Default::default()).unwrap();
    let look = graph_core::views::look(row, &Default::default(), &graph_core::equation::Space::standard(), [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, "").unwrap_or_else(|e| panic!("{row}: {e}"));
    match look.plot {
        Plot::Explicit { axis: 1, prog, .. } => {
            let mut out = vec![0.0; xs.len()];
            prog.eval_batch_real(&[xs, &vec![0.0; xs.len()]], &mut out);
            out
        }
        p => panic!("{row}: {}", p.kind_label()),
    }
}

fn mesh(rows: &[&str], x: [f64; 2], y: [f64; 2]) -> MeshResult {
    let (row, defs) = rows.split_last().unwrap();
    definitions(&defs.join("\n"));
    view_settings("");
    plot(row, &[x[0], x[1], y[0], y[1], -5.0, 5.0], 150, 80, "t", &[0.0, 1.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0)
        .unwrap_or_else(|_| panic!("{row} が描けない"))
}

fn pairs(v: &[f32]) -> Vec<[f64; 2]> {
    let mut out: Vec<[f64; 2]> = v.chunks_exact(3).map(|p| [f64::from(p[0]), f64::from(p[1])]).collect();
    out.sort_by(|a, b| a.partial_cmp(b).unwrap());
    out
}

#[track_caller]
fn same(got: &[[f64; 2]], want: &[[f64; 2]], what: &str) {
    let near = |a: &[f64; 2], b: &[f64; 2]| (a[0] - b[0]).abs() < 1e-5 && (a[1] - b[1]).abs() < 1e-5;
    assert!(got.len() == want.len() && got.iter().zip(want).all(|(a, b)| near(a, b)), "{what}\n  得た {got:?}\n  正解 {want:?}");
}

#[track_caller]
fn truths(s: &Sets, rows: &[(&str, bool)]) {
    for (row, v) in rows {
        let got = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!(got.contains(if *v { "（真）" } else { "（偽）" }), "{row}: {got}");
    }
}

/// 定義に入れた約数の和・積・互いに素な数の和の値
#[test]
fn ranges_with_arguments() {
    let s = Sets::new()
        .def("f(n)= @sumset(d; d∣n) d")
        .def("g(n)= @sumset(d; d∣n) mu (d)((n)/(d))")
        .def("h(m)=m @prodset(p; p∣m) (1-((1)/(p)))")
        .def("c(n)= @sumset(k; 1<=k<=n, gcd (k,n)=1) k")
        .def("T(x)= @sumset(n; n<=x) ((1)/(n))")
        .def("q(x)= @sumset(p; p<x) p");
    truths(&s, &[
        ("f(12)=28", true),
        ("f(12)=27", false),
        ("f(7)=8", true),
        ("f(7)=7", false),
        ("f(1)=1", true),
        ("g(12)= phi (12)", true),
        ("g(12)= phi (12)+1", false),
        ("h(12)=4", true),
        ("h(12)=6", false),
        // 互いに素な数の和 nφ(n)/2 = 12·4/2
        ("c(12)=24", true),
        ("c(12)=12", false),
        ("T(3.5)=((11)/(6))", true),
        ("T(3)=T(3.99)", true),
        ("T(3)=T(4)", false),
        ("T(0.5)=0", true),
        // 2 + 3 + 5
        ("q(7)=10", true),
        ("q(7.5)=10", false),
        // 定義どうしの組み合わせ: Σ_{n ≤ 6} σ(n) = 1+3+4+7+6+12
        ("@sum(n,1,6) f(n)=33", true),
        ("@sum(n,1,6) f(n)=32", false),
        ("f(f(6))=28", true),
        ("f(f(6))=12", false),
    ]);
}

/// 定義に数を入れた値は、厳密値も
#[test]
fn exact_values() {
    for (rows, want) in [
        (vec!["f(n)= @sumset(d; d∣n) d", "f(12)"], "28"),
        (vec!["f(n)= @sumset(d; d∣n) ((1)/(d))", "f(6)"], "2"),
        (vec!["h(m)=m @prodset(p; p∣m) (1-((1)/(p)))", "h(12)"], "4"),
        (vec!["T(x)= @sumset(n; n<=x) ((1)/(n))", "T(3)"], r"\frac{11}{6}"),
    ] {
        let mut own = [rows[1].to_string()];
        let _d = graph_core::generic::install(rows[0], &mut own, &Default::default()).unwrap();
        let r = graph_core::exact::evaluate(&own[0], &Default::default());
        assert_eq!(r.latex, want, "{rows:?}: {:?}", r.outcome);
    }
}

/// 整数の点で描く: 点の並びと、ほかの所の値の無さ
#[test]
fn arguments_only_at_integers() {
    let sigma = [1.0, 3.0, 4.0, 7.0, 6.0, 12.0];
    for rows in [
        vec!["f(n)= @sumset(d; d∣n) d"],
        vec!["f(n)= @sumset(d; d∣n) d", "y=f(x)"],
        vec!["y= @sumset(k; k∣x) k"],
        vec!["y= divisorSigma (1,x)"],
    ] {
        let want: Vec<[f64; 2]> = sigma.iter().enumerate().map(|(k, v)| [k as f64 + 1.0, *v]).collect();
        same(&lattice(&rows, [0.5, 6.5]), &want, rows.last().unwrap());
    }
    // 2x が整数の点（x = 1/2 も）
    same(&lattice(&["y= totient (2x)"], [0.0, 2.2]), &[[0.5, 1.0], [1.0, 1.0], [1.5, 2.0], [2.0, 2.0]], "φ(2x)");
    // 条件の gcd の相手が x
    same(&lattice(&["y= @sumset(k; 1<=k<=x, gcd (k,x)=1) 1"], [-2.5, 5.5]), &[[-2.0, 0.0], [-1.0, 0.0], [0.0, 0.0], [1.0, 1.0], [2.0, 1.0], [3.0, 2.0], [4.0, 2.0], [5.0, 4.0]], "互いに素");
}

/// 階段: 段の値・端の ○●・縦線が無いこと
#[test]
fn staircases() {
    // Σ_{n≤x} 1/n と、番号の上を ⌊x⌋ と書いたもの
    for row in ["y= @sumset(n; n<=x) ((1)/(n))", "y= @sumset(k; 1<=k<=x) ((1)/(k))", "y= @sum(n,1,floor(x)) ((1)/(n))"] {
        let v = values(row, &[-3.0, 0.5, 1.0, 1.5, 2.0, 3.999, 4.0]);
        for (a, b) in v.iter().zip([0.0, 0.0, 1.0, 1.0, 1.5, 11.0 / 6.0, 25.0 / 12.0]) {
            assert!((a - b).abs() < 1e-14, "{row}: {v:?}");
        }
        let mut m = mesh(&[row], [-0.5, 3.5], [-1.0, 3.0]);
        same(&pairs(&m.take_marks()), &[[1.0, 1.0], [2.0, 1.5], [3.0, 11.0 / 6.0]], row);
        same(&pairs(&m.take_holes()), &[[1.0, 0.0], [2.0, 1.0], [3.0, 1.5]], row);
        // 縦に動く線分が無い
        let p: Vec<[f64; 2]> = m.positions().chunks_exact(3).map(|p| [f64::from(p[0]), f64::from(p[1])]).collect();
        assert!(p.windows(2).all(|w| w[0][0].is_nan() || w[1][0].is_nan() || (w[0][1] - w[1][1]).abs() < 1e-6), "{row}: 跳ぶ所に線がある");
    }
    // 開いた端 n < x は、左の段が端の値を含む
    let mut m = mesh(&["y= @sumset(n; n<x) 1"], [0.5, 2.5], [-1.0, 3.0]);
    same(&pairs(&m.take_marks()), &[[1.0, 0.0], [2.0, 1.0]], "n < x の ●");
    same(&pairs(&m.take_holes()), &[[1.0, 1.0], [2.0, 2.0]], "n < x の ○");
    // 素数だけの和: 素数でない整数（4）では跳ばない
    let (l2, l3, l5) = (2f64.ln(), 3f64.ln(), 5f64.ln());
    let mut m = mesh(&["y= @sumset(p; p<=x) ln p"], [0.5, 6.5], [-1.0, 5.0]);
    same(&pairs(&m.take_marks()), &[[2.0, l2], [3.0, l2 + l3], [5.0, l2 + l3 + l5]], "θ(x) の ●");
    // 素数の個数
    assert_eq!(values("y= primepi (x)", &[1.0, 2.0, 10.0, 30.5]), [0.0, 1.0, 4.0, 10.0]);
    let mut m = mesh(&["y= primepi (x)"], [0.5, 4.5], [-1.0, 4.0]);
    same(&pairs(&m.take_marks()), &[[2.0, 1.0], [3.0, 2.0]], "π(x) の ●");
    // メルテンス関数 M(1), …, M(10) = 1 0 −1 −1 −2 −1 −2 −2 −2 −1
    let ns: Vec<f64> = (1..=10).map(f64::from).collect();
    assert_eq!(values("y= @sum(n,1,floor(x)) mu (n)", &ns), [1.0, 0.0, -1.0, -1.0, -2.0, -1.0, -2.0, -2.0, -2.0, -1.0]);
}

/// 引いた表示の、低い段の階段でも、段どうしを線で結ばない（丸は混みすぎるので描かない）
#[test]
fn low_stairs_are_not_joined() {
    for row in ["y= @sumset(p; p<=x) ln p", "y= @sum(n,1,floor(x)) mu (n)", "y= primepi (x)"] {
        let m = mesh(&[row], [-5.0, 205.0], [-60.0, 60.0]);
        let p: Vec<[f64; 2]> = m.positions().chunks_exact(3).map(|p| [f64::from(p[0]), f64::from(p[1])]).collect();
        let joined = p.windows(2).filter(|w| !w[0][0].is_nan() && !w[1][0].is_nan() && (w[0][1] - w[1][1]).abs() > 1e-6).count();
        assert_eq!(joined, 0, "{row}");
        assert!(p.iter().filter(|p| p[0].is_nan()).count() > 40, "{row}");
    }
}

/// 上の端のほかにも x が入る和（表を引かない道）・積・下の端が動く和
#[test]
fn other_moving_ranges() {
    // Σ_{n≤x} x/n: x = 3.5 で 3.5·11/6
    let v = values("y= @sumset(n; n<=x) ((x)/(n))", &[3.5, 0.0]);
    assert!((v[0] - 3.5 * 11.0 / 6.0).abs() < 1e-14 && v[1] == 0.0, "{v:?}");
    // Σ_{x≤n≤2x} 1: x = 2 で 2, 3, 4、x = 2.5 で 3, 4, 5
    assert_eq!(values("y= @sumset(n; x<=n<=2x) 1", &[2.0, 2.5, -1.0]), [3.0, 3.0, 0.0]);
    // Π_{p≤x} p: 2·3·5·7
    assert_eq!(values("y= @prodset(p; p<=x) p", &[1.0, 10.0]), [1.0, 210.0]);
    // 2 つの条件: 3 で割って 1 余る n の和 1 + 4 + 7
    assert_eq!(values("y= @sumset(n; n<=x, mod(n,3)=1) n", &[9.0]), [12.0]);
    // 項に値が無い所（1/(n − 2)）から先は値が無い
    let v = values("y= @sumset(n; n<=x) ((1)/(n-2))", &[1.0, 2.0, 3.0]);
    assert!(v[0] == -1.0 && v[1].is_nan() && v[2].is_nan(), "{v:?}");
}

/// 広い範囲・遠い所でも、足した値が正しい: Σ_{n≤x} φ(n)（x = 10⁴ で 30397486）・θ(10⁶)
#[test]
fn far_away() {
    assert_eq!(values("y= @sumset(n; n<=x) phi (n)", &[100.0, 1e4]), [3044.0, 30_397_486.0]);
    assert_eq!(values("y= @sumset(p; p<=x) 1", &[1e6, 5e6, 6e6]), [78_498.0, 348_513.0, 412_849.0]);
    assert_eq!(values("y= @sumset(n; n<=x) 1", &[1e7, 3.0, 5e6]), [1e7, 3.0, 5e6]);
}

/// 決めていない文字は、その名前の誤り。範囲が決まらない行は、今までどおりの案内
#[test]
fn missing_names_and_ranges() {
    let s = Sets::new();
    let e = s.read("y= @sumset(d; d∣m) d").unwrap_err();
    assert!(e.contains("'m'"), "{e}");
    let e = s.read("@sumset(k; gcd (k,12)=1) k").unwrap_err();
    assert!(e.contains("範囲を"), "{e}");
    let e = s.read("y= @sumset(k; gcd (k,x)=1) k").unwrap_err();
    assert!(e.contains("範囲を"), "{e}");
    // 数だけの範囲も、下の端を書かなければ 1 から
    truths(&s, &[("@sumset(n; n<=10) n=55", true), ("@sumset(n; n<10) n=55", false), ("@sumset(n; 0<=n<=2) 1=3", true)]);
}
