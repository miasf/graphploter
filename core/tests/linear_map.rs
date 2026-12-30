//! 線形写像の図の数値の土台（文書 14 `docs/plan-linear-maps.md` の LX0）の物差し:
//! 特異値分解・鍵の行列の補間と行列式・途中で潰れる s・種類の名前・階数の言い切り方・時間

use graph_core::eval::Params;
use graph_core::linalg::{Matrix, RankHow};
use graph_core::linear_map::{analyze, det_at, from_expr, key_at, texts, Kind};
use graph_core::parser::parse;

fn rng(seed: &mut u64) -> f64 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    ((*seed >> 33) as f64 / (1u64 << 31) as f64) * 2.0 - 1.0
}

fn mat(rows: usize, cols: usize, a: &[f64]) -> Matrix {
    Matrix::new(rows, cols, a.to_vec())
}

fn mul(a: &Matrix, b: &Matrix) -> Matrix {
    let mut c = vec![0.0; a.rows * b.cols];
    for i in 0..a.rows {
        for j in 0..b.cols {
            c[i * b.cols + j] = (0..a.cols).map(|l| a.at(i, l) * b.at(l, j)).sum();
        }
    }
    Matrix::new(a.rows, b.cols, c)
}

fn max_abs(a: &[f64]) -> f64 {
    a.iter().fold(0.0f64, |m, v| m.max(v.abs()))
}

/// 直交行列か（QᵀQ が単位行列から tol 以内）
fn orthogonal(q: &Matrix, tol: f64) -> bool {
    let qtq = mul(&q.transpose(), q);
    (0..q.cols).all(|i| (0..q.cols).all(|j| (qtq.at(i, j) - (i == j) as u8 as f64).abs() <= tol))
}

fn col(m: &Matrix, j: usize) -> Vec<f64> {
    (0..m.rows).map(|i| m.at(i, j)).collect()
}

/// ±want と tol 以内
fn parallel(v: &[f64], want: &[f64], tol: f64) -> bool {
    let d = |s: f64| v.iter().zip(want).all(|(x, y)| (x - s * y).abs() <= tol);
    d(1.0) || d(-1.0)
}

#[test]
fn svd_of_random_matrices() {
    let mut seed = 14u64;
    for (m, n) in [(2, 2), (3, 3), (3, 2), (2, 3)] {
        for _ in 0..250 {
            let a: Vec<f64> = (0..m * n).map(|_| 3.0 * rng(&mut seed)).collect();
            let a = Matrix::new(m, n, a);
            let svd = a.svd();
            assert_eq!(svd.s.len(), m.min(n));
            assert!(svd.s.iter().all(|&v| v >= 0.0), "{a:?}");
            assert!(svd.s.windows(2).all(|w| w[0] >= w[1]), "{a:?}");
            assert!(orthogonal(&svd.u, 1e-12) && orthogonal(&svd.v, 1e-12), "{a:?}");
            assert_eq!((svd.u.rows, svd.v.rows), (m, n));
            // U Σ Vᵀ
            let mut sig = vec![0.0; m * n];
            for (i, &s) in svd.s.iter().enumerate() {
                sig[i * n + i] = s;
            }
            let back = mul(&mul(&svd.u, &Matrix::new(m, n, sig)), &svd.v.transpose());
            let err = max_abs(&back.a.iter().zip(&a.a).map(|(x, y)| x - y).collect::<Vec<_>>());
            assert!(err <= 1e-12 * max_abs(&a.a), "{a:?}: {err}");
        }
    }
}

#[test]
fn svd_of_known_matrices() {
    let r2 = 0.5f64.sqrt();
    let s = mat(2, 2, &[2.0, 1.0, 1.0, 2.0]).svd();
    assert!((s.s[0] - 3.0).abs() < 1e-12 && (s.s[1] - 1.0).abs() < 1e-12, "{s:?}");
    assert!(parallel(&col(&s.v, 0), &[r2, r2], 1e-12), "{s:?}");

    let s = mat(2, 2, &[1.0, 1.0, 0.0, 1.0]).svd();
    assert!((s.s[0] - 1.6180340).abs() < 1e-7 && (s.s[1] - 0.6180340).abs() < 1e-7, "{s:?}");

    let s = mat(2, 2, &[1.0, 2.0, 2.0, 4.0]).svd();
    assert!((s.s[0] - 5.0).abs() < 1e-12 && s.s[1].abs() < 1e-12, "{s:?}");
    let r5 = 5f64.sqrt();
    assert!(parallel(&col(&s.u, 0), &[1.0 / r5, 2.0 / r5], 1e-12), "{s:?}");
    let (u1, u2) = (col(&s.u, 0), col(&s.u, 1));
    assert!((u1[0] * u2[0] + u1[1] * u2[1]).abs() < 1e-12 && orthogonal(&s.u, 1e-12), "{s:?}");

    for (m, n) in [(2, 2), (3, 3), (3, 2), (2, 3)] {
        let s = Matrix::new(m, n, vec![0.0; m * n]).svd();
        assert!(s.s.iter().all(|&v| v == 0.0) && s.s.len() == m.min(n), "{s:?}");
        assert!(orthogonal(&s.u, 1e-15) && orthogonal(&s.v, 1e-15), "{s:?}");
    }
}

/// 行列の式から鍵を作る
fn keys(src: &str) -> Vec<[f64; 9]> {
    from_expr(&parse(src).unwrap(), &Params::new(), false).unwrap_or_else(|e| panic!("{src}: {e}")).keys
}

#[test]
fn det_along_the_straight_path() {
    let rot = keys("⟦0,-1;1,0⟧");
    assert!((det_at(&rot, 0.5) - 0.5).abs() <= 1e-12);
    let swap = keys("⟦0,1;1,0⟧");
    for s in [0.0, 0.25, 0.5, 0.8, 1.0] {
        assert!((det_at(&swap, s) - (1.0 - 2.0 * s)).abs() <= 1e-12, "{s}");
    }
    assert!((det_at(&swap, 0.25) - 0.5).abs() <= 1e-12 && det_at(&swap, 0.5).abs() <= 1e-12);
    let sym = keys("⟦2,1;1,2⟧");
    for s in [0.0, 0.3, 0.5, 1.0] {
        // 固有値 1, 3 なので (1 − s + s)(1 − s + 3s) = 1 + 2s
        assert!((det_at(&sym, s) - (1.0 + 2.0 * s)).abs() <= 1e-12, "{s}");
    }
    assert!((det_at(&sym, 0.5) - 2.0).abs() <= 1e-12);
    // 範囲の外は丸める。K(0) = I、K(1) = A（右下は 1）
    assert_eq!(key_at(&sym, -1.0), [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
    assert_eq!(key_at(&sym, 1.0), [2.0, 1.0, 0.0, 1.0, 2.0, 0.0, 0.0, 0.0, 1.0]);
    assert_eq!(key_at(&sym, 7.0), key_at(&sym, 1.0));
}

fn analysis(src: &str) -> graph_core::linear_map::Analysis {
    let map = from_expr(&parse(src).unwrap(), &Params::new(), false).unwrap_or_else(|e| panic!("{src}: {e}"));
    analyze(&map.factors[0])
}

#[test]
fn collapse_points() {
    let close = |src: &str, want: &[f64]| {
        let c = analysis(src).collapse;
        assert!(c.len() == want.len() && c.iter().zip(want).all(|(x, y)| (x - y).abs() < 1e-12), "{src}: {c:?}");
    };
    close("⟦0,1;1,0⟧", &[0.5]);
    close("⟦1,0;0,-2⟧", &[1.0 / 3.0]);
    close("⟦-1,0;0,-1⟧", &[0.5]);
    close("⟦1,2;2,4⟧", &[1.0]);
    close("⟦2,1;1,2⟧", &[]);
    close("⟦0,-1;1,0⟧", &[]);
    close("⟦1,0,0;0,-1,0;0,0,-3⟧", &[0.25, 0.5]);
    // −I は s = 1/2 で全部が原点へ（左上の 2×2 が 0。z はそのまま）
    let k = key_at(&keys("⟦-1,0;0,-1⟧"), 0.5);
    assert!(k[..2].iter().chain(&k[3..5]).all(|v| v.abs() < 1e-15) && k[8] == 1.0, "{k:?}");
}

fn kind_name(src: &str) -> String {
    let map = from_expr(&parse(src).unwrap(), &Params::new(), false).unwrap_or_else(|e| panic!("{src}: {e}"));
    texts(&map, &analyze(&map.factors[0])).kind
}

#[test]
fn kind_names() {
    for (src, want) in [
        ("⟦0,0;0,0⟧", "零写像（すべての点が原点に写る）"),
        ("⟦1,0;0,1⟧", "恒等写像（動かない）"),
        ("⟦2,0;0,2⟧", "2 倍の拡大"),
        ("⟦0.5,0;0,0.5⟧", "0.5 倍の縮小"),
        ("⟦-2,0;0,-2⟧", "180° の回転と 2 倍"),
        ("⟦-1,0;0,-1⟧", "180° の回転"),
        ("⟦0,-1;1,0⟧", "回転 90°"),
        ("⟦0,1;-1,0⟧", "回転 −90°"),
        ("⟦0,1;1,0⟧", "鏡映（直線 y = x について）"),
        ("⟦1,0;0,-1⟧", "鏡映（x 軸について）"),
        ("⟦-1,0;0,1⟧", "鏡映（y 軸について）"),
        ("⟦0,-2;2,0⟧", "回転 90° と 2 倍"),
        ("⟦1,0;0,0⟧", "x 軸への直交射影"),
        ("⟦0.5,0.5;0.5,0.5⟧", "直線 y = x への直交射影"),
        ("⟦1,1;0,0⟧", "x 軸への射影（直線 y = −x に沿って）"),
        ("⟦1,2;2,4⟧", "階数 1（平面が直線に潰れる）"),
        ("⟦2,0;0,3⟧", "x 軸の向きへ 2 倍、y 軸の向きへ 3 倍"),
        ("⟦1,1;0,1⟧", "せん断（x 軸の向きにずらす）"),
        ("⟦1,0;2,1⟧", "せん断（y 軸の向きにずらす）"),
        ("⟦2,1;1,2⟧", "対称（直交する向き (1, 1) へ 3 倍、(1, −1) へ 1 倍）"),
        ("⟦1,2;3,4⟧", ""),
        // 3×3
        ("⟦0,0,0;0,0,0;0,0,0⟧", "零写像（すべての点が原点に写る）"),
        ("⟦1,0,0;0,1,0;0,0,1⟧", "恒等写像（動かない）"),
        ("⟦3,0,0;0,3,0;0,0,3⟧", "3 倍の拡大"),
        ("⟦-1,0,0;0,-1,0;0,0,-1⟧", "原点についての点対称"),
        ("⟦0,-1,0;1,0,0;0,0,1⟧", "回転 90°（軸 (0, 0, 1) の周り）"),
        ("⟦0,0,1;1,0,0;0,1,0⟧", "回転 120°（軸 (1, 1, 1) の周り）"),
        ("⟦-1,0,0;0,-1,0;0,0,1⟧", "回転 180°（軸 (0, 0, 1) の周り）"),
        ("⟦1,0,0;0,1,0;0,0,-1⟧", "鏡映（平面 z = 0 について）"),
        ("⟦0,1,0;1,0,0;0,0,1⟧", "鏡映（平面 x − y = 0 について）"),
        ("⟦1,0,0;0,1,0;0,0,0⟧", "階数 2（空間が平面に潰れる）"),
        ("⟦1,1,1;1,1,1;1,1,1⟧", "階数 1（空間が直線に潰れる）"),
        ("⟦1,0,0;0,2,0;0,0,3⟧", "x 軸の向きへ 1 倍、y 軸の向きへ 2 倍、z 軸の向きへ 3 倍"),
        ("⟦2,1,0;1,2,0;0,0,5⟧", "対称（直交する向き (0, 0, 1) へ 5 倍、(1, 1, 0) へ 3 倍、(1, −1, 0) へ 1 倍）"),
        ("⟦3,1,1;1,3,1;1,1,3⟧", "対称（直交する向き (1, 1, 1) へ 5 倍、それに直交する平面で 2 倍）"),
        ("⟦1,1,0;0,1,0;0,0,1⟧", ""),
    ] {
        assert_eq!(kind_name(src), want, "{src}");
    }
    // cos・sin を f64 で入れた回転 30°
    let (c, s) = (30f64.to_radians().cos(), 30f64.to_radians().sin());
    let m = Matrix::new(2, 2, vec![c, -s, s, c]);
    let a = analyze(&m);
    assert!(matches!(a.kind, Kind::Rotation { .. }), "{:?}", a.kind);
    assert_eq!(graph_core::linear_map::kind_text(&a), "回転 30°");
}

/// `@rank` の行の説明（計算エンジンの入口から）
fn rank_line(src: &str) -> String {
    graph_core::definitions("");
    graph_core::plot(src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, false, 1, false, 0)
        .unwrap_or_else(|_| panic!("{src} が描けない"))
        .kind()
}

#[test]
fn rank_wording_matches_rank_line() {
    // ちょうど: 成分が有限桁の小数なので有理数で掃き出す
    let exact = "⟦1,2;2,4⟧";
    // 丸め: √2 のちょうど特異な行列。0 とみなした特異値は丸め誤差の程度
    let rounding = "⟦sqrt(2),2;1,sqrt(2)⟧";
    // 近似: 丸め誤差より大きい特異値（10⁻¹¹ の程度）を 0 とみなした
    let approx = "⟦sqrt(2),2;1,sqrt(2)+10^(-10)⟧";
    for (src, how) in [(exact, "exact"), (rounding, "rounding"), (approx, "approx")] {
        let map = from_expr(&parse(src).unwrap(), &Params::new(), false).unwrap();
        let m = &map.factors[0];
        let judged = m.reduce_judged().1;
        let a = analyze(m);
        assert_eq!(a.rank_how, judged, "{src}");
        assert_eq!(a.rank, 1, "{src}");
        match how {
            "exact" => assert_eq!(judged, RankHow::Exact),
            "rounding" => assert_eq!(judged, RankHow::Rounding),
            _ => assert!(matches!(judged, RankHow::Approx(..)), "{judged:?}"),
        }
        let t = texts(&map, &a).det_rank;
        let line = rank_line(&format!("@rank({src})"));
        if how == "approx" {
            // `@rank` の行: 「rank ≈ 1（{判定基準}。高さがこの値の平面）」。同じ判定基準の文を出す
            let note = line.strip_prefix("rank ≈ 1（").and_then(|r| r.strip_suffix("。高さがこの値の平面）")).unwrap_or_else(|| panic!("{line}"));
            assert!(note.starts_with("数値の階数。特異値 "), "{line}");
            assert!(t.contains("階数 ≈ 1: ") && t.contains(&format!("（単射でも全射でもない。{note}）")), "{t}");
        } else {
            // 小数で決めた階数には、値は「=」のまま、使った境目を書く
            let basis = if how == "rounding" { "階数は小数で決めた。最大の特異値の 10⁻⁹ 倍以下の特異値を 0 とみなす。" } else { "" };
            assert_eq!(line, format!("rank = 1（{basis}高さがこの値の平面）"));
            assert!(t.contains("階数 1: ") && t.contains("（単射でも全射でもない）") && !t.contains("≈ 1"), "{t}");
        }
    }
    // 行列式も `det` の行と同じ書き方
    let map = from_expr(&parse("⟦2,1;1,2⟧").unwrap(), &Params::new(), false).unwrap();
    assert_eq!(texts(&map, &analyze(&map.factors[0])).det_rank, "det A = 3 · 階数 2（単射・全射。逆行列がある）");
    let map = from_expr(&parse("⟦1,2;2,4⟧").unwrap(), &Params::new(), false).unwrap();
    assert_eq!(texts(&map, &analyze(&map.factors[0])).det_rank, "det A = 0 · 階数 1: 平面が直線 Im A = span{(1, 2)} に潰れる。ker A = span{(2, −1)} の向きが 1 点に潰れる（単射でも全射でもない）");
    let map = from_expr(&parse(rounding).unwrap(), &Params::new(), false).unwrap();
    let t = texts(&map, &analyze(&map.factors[0])).det_rank;
    assert!(t.starts_with("det A ≈ ") && t.contains("0 かどうかは確かめられない）"), "{t}");
}

#[test]
fn eigen_and_singular_texts() {
    let map = from_expr(&parse("⟦2,1;1,2⟧").unwrap(), &Params::new(), false).unwrap();
    let a = analyze(&map.factors[0]);
    let t = texts(&map, &a);
    // 固有値・特異値の文は LX3 の形
    assert_eq!(t.eigen, "固有値 1: (1, −1) の向き ／ 固有値 3: (1, 1) の向き");
    assert_eq!(t.singular, "特異値 3, 1（単位円 → 半軸 3 と 1 の楕円）");
    assert_eq!(a.eigen.iter().map(|e| e.vectors.len()).collect::<Vec<_>>(), [1, 1]);
    let map = from_expr(&parse("⟦0,-2;2,0⟧").unwrap(), &Params::new(), false).unwrap();
    let t = texts(&map, &analyze(&map.factors[0]));
    assert_eq!(t.eigen, "固有値 ±2i: 回転 90° と 2 倍（実数の固有ベクトルは無い）");
    let map = from_expr(&parse("⟦1,1;0,1⟧").unwrap(), &Params::new(), false).unwrap();
    let a = analyze(&map.factors[0]);
    assert_eq!(texts(&map, &a).eigen, "固有値 1（2 重）: (1, 0) の向き（固有ベクトルは 1 本だけ。対角化できない）");
    assert_eq!(texts(&map, &a).singular, "特異値 1.61803, 0.618034（単位円 → 半軸 1.61803 と 0.618034 の楕円）");
    // 重根（固有値の反復を、多項式の値が丸め誤差の程度になった所で止めても同じ値）: (値, 重複度)
    for (src, want) in [
        ("⟦1,1,0;0,1,1;0,0,1⟧", vec![(1.0, 3)]),
        ("⟦0.7,0,0;0,0.7,0;0,0,0.7⟧", vec![(0.7, 3)]),
        ("⟦2,1,0;0,2,0;0,0,5⟧", vec![(2.0, 2), (5.0, 1)]),
        ("⟦-1,0;0,-1⟧", vec![(-1.0, 2)]),
        ("⟦1,-1;1,-1⟧", vec![(0.0, 2)]),
    ] {
        let a = analysis(src);
        let got: Vec<(f64, usize)> = a.eigen.iter().map(|e| ((e.re * 1e9).round() / 1e9, e.mult)).collect();
        assert_eq!(got, want, "{src}");
        assert!(a.eigen.iter().all(|e| e.im == 0.0), "{src}");
    }
    // 核と像（階数 1）
    let a = analysis("⟦1,2;2,4⟧");
    assert_eq!((a.kernel.len(), a.image.len()), (1, 1));
    let r5 = 5f64.sqrt();
    assert!(parallel(&a.kernel[0], &[2.0 / r5, -1.0 / r5, 0.0], 1e-12) && parallel(&a.image[0], &[1.0 / r5, 2.0 / r5, 0.0], 1e-12), "{a:?}");
}

#[test]
fn from_expr_errors() {
    let err = |src: &str| from_expr(&parse(src).unwrap(), &Params::new(), false).unwrap_err();
    assert_eq!(err("⟦1,2,3,4;5,6,7,8⟧"), "線形写像の図は 2×2・3×3 の行列で描けます（今は 2×4）");
    assert_eq!(err("⟦1;2⟧"), "線形写像の図は 2×2・3×3 の行列で描けます（今は 2×1）");
    assert!(err("⟦x,1;1,1⟧").contains("数とパラメータだけ"), "{}", err("⟦x,1;1,1⟧"));
    // パラメータの成分は値を入れる
    let mut ps = Params::new();
    ps.insert("a".into(), num_complex::Complex64::new(2.0, 0.0));
    let map = from_expr(&parse("⟦a,0;0,1⟧").unwrap(), &ps, false).unwrap();
    assert_eq!(map.factors[0].a, vec![2.0, 0.0, 0.0, 1.0]);
    assert_eq!((map.rows, map.cols, map.keys.len(), map.turns.len()), (2, 2, 1, 1));
}

/// 時間: analyze 1 回が 0.1 ms 以内（3×3）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "timing")]
fn analyze_is_fast() {
    let ms = [
        mat(3, 3, &[2.0, 1.0, 0.0, 1.0, 3.0, 1.0, 0.0, 1.0, 4.0]),
        mat(3, 3, &[0.3, -1.7, 2.2, 1.1, 0.4, -0.9, 2.5, 1.3, 0.6]),
        mat(3, 3, &[2f64.sqrt(), 1.0, 0.0, -1.0, 3f64.sqrt(), 2.0, 0.5, 0.0, std::f64::consts::PI]),
        // 重根（ジョルダン細胞・単位行列・kI）。固有値のデュラン・ケルナー法が 2000 回回っていた
        mat(3, 3, &[1.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0]),
        mat(3, 3, &[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]),
        mat(3, 3, &[0.7, 0.0, 0.0, 0.0, 0.7, 0.0, 0.0, 0.0, 0.7]),
        mat(3, 3, &[2.0, 1.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 5.0]),
    ];
    for m in &ms {
        std::hint::black_box(analyze(m));
        let n = 200;
        let t = std::time::Instant::now();
        for _ in 0..n {
            std::hint::black_box(analyze(std::hint::black_box(m)));
        }
        let per = t.elapsed().as_secs_f64() * 1e3 / n as f64;
        assert!(per <= 0.1, "{m:?}: {per} ms");
    }
}

// ---- LX9: 回転として動かす道（極分解 M = QS。D2）----

mod lx9 {
    use graph_core::eval::Params;
    use graph_core::linear_map::{det3, from_expr, key_at, key_at_path, keys_of, turns_of, Key, LinearMap, Path, IDENTITY};
    use graph_core::linalg::Matrix;
    use graph_core::parser::parse;

    fn map(src: &str) -> LinearMap {
        from_expr(&parse(src).unwrap(), &Params::new(), false).unwrap_or_else(|e| panic!("{src}: {e}"))
    }

    /// 2×2 の回転 θ（度）の行列の式（cos・sin を f64 で入れたもの）
    fn rot_src(deg: f64) -> String {
        let (s, c) = deg.to_radians().sin_cos();
        format!("⟦{c},{};{s},{c}⟧", -s)
    }

    fn mul(a: &Key, b: &Key) -> Key {
        std::array::from_fn(|k| (0..3).map(|l| a[k / 3 * 3 + l] * b[l * 3 + k % 3]).sum())
    }

    fn transpose(a: &Key) -> Key {
        std::array::from_fn(|k| a[k % 3 * 3 + k / 3])
    }

    fn max_diff(a: &Key, b: &Key) -> f64 {
        a.iter().zip(b).fold(0.0f64, |m, (x, y)| m.max((x - y).abs()))
    }

    /// z 軸まわりの回転 θ（度）の鍵
    fn rz(deg: f64) -> Key {
        let (s, c) = deg.to_radians().sin_cos();
        [c, -s, 0.0, s, c, 0.0, 0.0, 0.0, 1.0]
    }

    fn steps() -> impl Iterator<Item = f64> {
        (0..=20).map(|i| i as f64 * 0.05)
    }

    /// 回転として動かす段の分を除いた、潰れる s（画面の collapseOnPath と同じ）
    fn collapse_left(m: &LinearMap, path: Path) -> Vec<f64> {
        let a = graph_core::linear_map::analyze(&graph_core::linear_map::product(m));
        a.collapse.into_iter().filter(|&s| !graph_core::linear_map::stage_turns(&m.turns, (s.ceil() as usize).max(1) - 1, path)).collect()
    }

    #[test]
    fn rotations_turn_without_shrinking() {
        for (src, half) in [(rot_src(90.0), 45.0), (rot_src(30.0), 15.0), (rot_src(-120.0), -60.0), ("⟦-1,0;0,-1⟧".to_string(), 90.0)] {
            let m = map(&src);
            let t = m.turns[0].as_ref().unwrap_or_else(|| panic!("{src}: turns が無い"));
            assert!(t.auto, "{src}: 自動で回転として");
            for s in steps() {
                let k = key_at_path(&m.keys, &m.turns, s, Path::Auto);
                assert!(max_diff(&mul(&transpose(&k), &k), &IDENTITY) <= 1e-12, "{src} s = {s}: {k:?}");
                assert!((det3(&k) - 1.0).abs() <= 1e-12, "{src} s = {s}");
            }
            let k = key_at_path(&m.keys, &m.turns, 0.5, Path::Auto);
            assert!(max_diff(&k, &rz(half)) <= 1e-12, "{src}: K(0.5) = {k:?}（回転 {half}° のはず）");
            assert!(collapse_left(&m, Path::Auto).is_empty(), "{src}");
        }
        // −I は、まっすぐなら s = 0.5 で潰れる（画面が除く前の値）
        assert_eq!(collapse_left(&map("⟦-1,0;0,-1⟧"), Path::Straight), vec![0.5]);
    }

    #[test]
    fn rotation_with_scale_and_negative_diagonal() {
        let m = map("⟦0,-2;2,0⟧");
        assert!(m.turns[0].as_ref().unwrap().auto);
        for s in steps() {
            let k = key_at_path(&m.keys, &m.turns, s, Path::Auto);
            let want = rz(90.0 * s).map(|v| v * (1.0 + s));
            let want: Key = std::array::from_fn(|i| if i == 8 { 1.0 } else { want[i] });
            assert!(max_diff(&k, &want) <= 1e-12, "s = {s}: {k:?}");
            assert!((det3(&k) - (1.0 + s).powi(2)).abs() <= 1e-12, "s = {s}");
        }
        let m = map("⟦-1,0;0,-2⟧");
        assert!(m.turns[0].as_ref().unwrap().auto, "diag(−1, −2) は自動で回転として");
        for s in steps() {
            assert!(det3(&key_at_path(&m.keys, &m.turns, s, Path::Auto)) >= 1.0 - 1e-12, "s = {s}");
        }
        assert!(collapse_left(&m, Path::Auto).is_empty());
    }

    #[test]
    fn positive_eigenvalues_go_straight() {
        let m = map("⟦2,1;1,2⟧");
        let t = m.turns[0].as_ref().expect("det > 0 なので turns はある");
        assert!(!t.auto, "対称で正定値は自動でまっすぐ");
        for s in steps() {
            let straight = key_at(&m.keys, s);
            assert_eq!(key_at_path(&m.keys, &m.turns, s, Path::Auto), straight, "s = {s}");
            // Q = I なので「回転として」を選んでも同じ
            assert!(max_diff(&key_at_path(&m.keys, &m.turns, s, Path::Turn), &straight) <= 1e-12, "s = {s}");
        }
        let shear = map("⟦1,1;0,1⟧");
        assert!(!shear.turns[0].as_ref().expect("せん断は det = 1").auto, "せん断は自動でまっすぐ");
        // まっすぐを選ぶと、回転も今までどおり弦の上を動く（90° は s = 0.5 で面積が半分）
        let r = map(&rot_src(90.0));
        assert!((det3(&key_at_path(&r.keys, &r.turns, 0.5, Path::Straight)) - 0.5).abs() <= 1e-12);
    }

    #[test]
    fn no_turn_when_det_is_not_positive() {
        for src in ["⟦0,1;1,0⟧", "⟦1,2;2,4⟧", "⟦0,0;0,0⟧", "⟦1,0;0,0.000000000001⟧", "⟦1,0;0,-0.000000000001⟧"] {
            let m = map(src);
            assert_eq!(m.turns, vec![None], "{src}");
            for s in steps() {
                assert_eq!(key_at_path(&m.keys, &m.turns, s, Path::Turn), key_at(&m.keys, s), "{src} s = {s}");
            }
        }
    }

    #[test]
    fn stage_ends_are_the_keys() {
        let m = map(&rot_src(90.0));
        assert_eq!(key_at_path(&m.keys, &m.turns, 1.0, Path::Turn), m.keys[0], "K(1) は鍵とビットまで同じ");
        assert_eq!(key_at_path(&m.keys, &m.turns, 0.0, Path::Turn), IDENTITY);
        // 合成（LX7 の前なので、因子を並べて作る）: B = 回転 90°、A = せん断。写す順は B、A
        let b = Matrix::new(2, 2, vec![0.0, -1.0, 1.0, 0.0]);
        let a = Matrix::new(2, 2, vec![1.0, 1.0, 0.0, 1.0]);
        let factors = vec![b, a];
        let keys = keys_of(&factors);
        let turns = turns_of(&factors);
        assert!(turns[0].as_ref().unwrap().auto && !turns[1].as_ref().unwrap().auto, "1 段目は回転として、2 段目はまっすぐ");
        assert_eq!(key_at_path(&keys, &turns, 1.0, Path::Auto), [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]);
        assert_eq!(key_at_path(&keys, &turns, 2.0, Path::Auto), [1.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]);
        assert!(max_diff(&key_at_path(&keys, &turns, 0.5, Path::Auto), &rz(45.0)) <= 1e-12);
        assert_eq!(key_at_path(&keys, &turns, 1.5, Path::Auto), key_at(&keys, 1.5), "2 段目はまっすぐ");
    }

    #[test]
    fn rotations_in_space() {
        let m = map("⟦0,0,1;1,0,0;0,1,0⟧");
        let t = m.turns[0].as_ref().unwrap();
        assert!((t.angle - 120f64.to_radians()).abs() <= 1e-12, "{t:?}");
        let r3 = 1.0 / 3f64.sqrt();
        assert!(t.axis.iter().all(|&x| (x - r3).abs() <= 1e-12), "{t:?}");
        for s in steps() {
            let k = key_at_path(&m.keys, &m.turns, s, Path::Auto);
            for i in 0..3 {
                assert!((k[i * 3] + k[i * 3 + 1] + k[i * 3 + 2] - 1.0).abs() <= 1e-12, "s = {s}: K(1, 1, 1) = (1, 1, 1)");
            }
            assert!(max_diff(&mul(&transpose(&k), &k), &IDENTITY) <= 1e-12 && (det3(&k) - 1.0).abs() <= 1e-12, "s = {s}");
        }
        // diag(−1, −1, 1): 軸は π の近くの枝（Q + I の列）で z 軸。K(0.5) は z 軸まわり 90°
        let m = map("⟦-1,0,0;0,-1,0;0,0,1⟧");
        let t = m.turns[0].as_ref().unwrap();
        assert!(t.auto && (t.angle - std::f64::consts::PI).abs() <= 1e-12 && t.axis == [0.0, 0.0, 1.0], "{t:?}");
        assert!(max_diff(&key_at_path(&m.keys, &m.turns, 0.5, Path::Auto), &rz(90.0)) <= 1e-12);
        // 3D でも、固有値が全部正の実数ならまっすぐ。鏡映は turns が無い
        assert!(!map("⟦2,0,0;0,3,0;0,0,1⟧").turns[0].as_ref().unwrap().auto);
        assert_eq!(map("⟦1,0,0;0,1,0;0,0,-1⟧").turns, vec![None]);
    }

    #[test]
    fn half_turn_goes_left() {
        // 180° と 179.99999999° は同じ向き（左回り）に回る
        for src in [rot_src(180.0), rot_src(179.99999999), rot_src(-179.99999999), "⟦-1,0;0,-1⟧".into(), "⟦-1,-0;0,-1⟧".into()] {
            let m = map(&src);
            let t = m.turns[0].as_ref().unwrap();
            assert_eq!(t.angle, std::f64::consts::PI, "{src}");
            assert!(max_diff(&key_at_path(&m.keys, &m.turns, 0.5, Path::Auto), &rz(90.0)) <= 1e-9, "{src}");
        }
    }

    #[test]
    fn turns_reach_the_screen() {
        graph_core::definitions("");
        graph_core::linear_style(1.0, false);
        let m = graph_core::plot(
            "@linear(⟦0,-1;1,0⟧)", &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16,
            &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
        )
        .unwrap_or_else(|_| panic!("描けない"));
        let t = m.linear_turns();
        assert_eq!(t.len(), 15);
        assert_eq!(&t[..2], &[1.0, 1.0]);
        assert!((t[2] - std::f64::consts::FRAC_PI_2).abs() <= 1e-12 && t[3..6] == [0.0, 0.0, 1.0], "{t:?}");
        assert!(t[6..].iter().zip(&IDENTITY).all(|(a, b)| (a - b).abs() <= 1e-12), "S = I: {t:?}");
        // det ≤ 0 の段はすべて 0
        let m = graph_core::plot(
            "@linear(⟦0,1;1,0⟧)", &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16,
            &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
        )
        .unwrap_or_else(|_| panic!("描けない"));
        assert_eq!(m.linear_turns(), vec![0.0; 15]);
    }
}

// ---- LX1: 写像の行 @linear(A) と基本の図 ----

/// 2D 表示・表示範囲 [−3, 3]² で線形写像の行を描く（間隔 step。定義の行 defs とパラメータ params）
fn draw(src: &str, step: f64, defs: &str, params: &[(&str, f64)]) -> graph_core::MeshResult {
    graph_core::definitions(defs);
    graph_core::linear_style(step, false);
    let names: Vec<&str> = params.iter().map(|p| p.0).collect();
    let values: Vec<f64> = params.iter().flat_map(|p| [p.1, 0.0]).collect();
    graph_core::plot(
        src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "", &[], &names.join(","), &values, "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16,
        &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("描けない: {src}"))
}

/// 部品（役, 形, 点）
fn drawn_parts(m: &mut graph_core::MeshResult) -> Vec<(u32, u32, Vec<[f64; 3]>)> {
    let index = m.linear_part_index();
    let pts = m.take_linear_points();
    index
        .chunks_exact(5)
        .map(|p| {
            let (start, n) = (p[3] as usize, p[4] as usize);
            let v = (start..start + n).map(|k| [pts[3 * k] as f64, pts[3 * k + 1] as f64, pts[3 * k + 2] as f64]).collect();
            (p[0], p[1], v)
        })
        .collect()
}

fn apply(k: &[f64], q: &[f64; 3]) -> [f64; 3] {
    std::array::from_fn(|i| (0..3).map(|j| k[i * 3 + j] * q[j]).sum())
}

/// 役の番号（linear_map::Role）と形（Shape）
const GRID_U: u32 = 0;
const GRID_V: u32 = 1;
const SQUARE: u32 = 2;
const CIRCLE: u32 = 3;
const LINES: u32 = 0;
const STRIP: u32 = 1;
const FILL: u32 = 2;

#[test]
fn linear_row_keys_and_parts() {
    let mut m = draw("@linear(⟦2,1;1,2⟧)", 1.0, "", &[]);
    assert!(m.kind().starts_with("線形写像 x ↦ A x（2×2）"), "{}", m.kind());
    assert!(m.curve() && m.positions().iter().all(|v| !v.is_finite()), "本体のメッシュは空");
    let keys = m.linear_keys();
    assert_eq!(keys, vec![2.0, 1.0, 2.0, 1.0, 0.0, 1.0, 2.0, 0.0, 0.0, 0.0, 1.0]);
    let k = &keys[2..11];
    // 止まった文（種類・行列式と階数）
    let texts = m.linear_texts();
    let lines: Vec<&str> = texts.split('\n').collect();
    assert_eq!(lines.len(), 4, "{texts}");
    assert_eq!(lines[0], "対称（直交する向き (1, 1) へ 3 倍、(1, −1) へ 1 倍）");
    assert!(lines[1].starts_with("det A = 3") && lines[1].contains("階数 2（単射・全射。逆行列がある）"), "{}", lines[1]);
    let parts = drawn_parts(&mut m);
    let total: usize = parts.iter().map(|p| p.2.len()).sum();
    assert!(total <= 2000, "点の合計 {total}");
    // 単位正方形の縁の 4 点に鍵を掛けると (0,0), (2,1), (3,3), (1,2)
    let edge = parts.iter().find(|p| p.0 == SQUARE && p.1 == STRIP).expect("正方形の縁");
    let moved: Vec<[f64; 3]> = edge.2[..4].iter().map(|q| apply(k, q)).collect();
    assert_eq!(moved, vec![[0.0, 0.0, 0.0], [2.0, 1.0, 0.0], [3.0, 3.0, 0.0], [1.0, 2.0, 0.0]]);
    assert_eq!(edge.2[4], edge.2[0], "縁は閉じる");
    assert!(parts.iter().any(|p| p.0 == SQUARE && p.1 == FILL && p.2.len() == 6), "塗りは三角形 2 枚");
    // 単位円の点に鍵を掛け、A⁻¹ で戻すと単位円から 10⁻⁶ 以内
    let circle = parts.iter().find(|p| p.0 == CIRCLE).expect("単位円");
    assert_eq!(circle.2.len(), 129);
    let inv = [2.0 / 3.0, -1.0 / 3.0, 0.0, -1.0 / 3.0, 2.0 / 3.0, 0.0, 0.0, 0.0, 1.0];
    let worst = circle.2.iter().map(|q| {
        let p = apply(&inv, &apply(k, q));
        (p[0].hypot(p[1]) - 1.0).abs()
    });
    let worst = worst.fold(0.0, f64::max);
    assert!(worst <= 1e-6, "単位円からのずれ {worst:e}");
    // 格子: 線は全部 2 点ずつ。f = 1 なので族ごとに 7 本（x = −3, …, 3）
    for role in [GRID_U, GRID_V] {
        let g = parts.iter().find(|p| p.0 == role).expect("格子");
        assert_eq!(g.1, LINES);
        assert_eq!(g.2.len(), 14, "族 {role}: {} 点", g.2.len());
        for seg in g.2.chunks_exact(2) {
            let fixed = if role == GRID_U { 0 } else { 1 };
            assert_eq!(seg[0][fixed], seg[1][fixed], "x 一定・y 一定の直線");
            assert_eq!((seg[0][1 - fixed].abs(), seg[1][1 - fixed].abs()), (3.0, 3.0), "表示範囲の端から端まで");
        }
    }
    // 基底: 原点から e₁・e₂ の線分と先の点。鍵を掛けると A の列ベクトル
    for (role, col) in [(4, [2.0, 1.0, 0.0]), (5, [1.0, 2.0, 0.0])] {
        let tip = parts.iter().find(|p| p.0 == role && p.1 == 3).expect("基底の先");
        assert_eq!(apply(k, &tip.2[0]), col);
        let line = parts.iter().find(|p| p.0 == role && p.1 == LINES).expect("基底の線");
        assert_eq!(line.2[0], [0.0, 0.0, 0.0]);
    }
}

/// 族ごとの格子の線の範囲（最小・最大）と本数
fn grid_span(src: &str, step: f64) -> (f64, f64, usize, usize) {
    let mut m = draw(src, step, "", &[]);
    let parts = drawn_parts(&mut m);
    let u = parts.iter().find(|p| p.0 == GRID_U).unwrap();
    let v = parts.iter().find(|p| p.0 == GRID_V).unwrap();
    let ys = u.2.iter().map(|p| p[1]);
    let (lo, hi) = ys.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), y| (a.min(y), b.max(y)));
    (lo, hi, u.2.len() / 2, v.2.len() / 2)
}

#[test]
fn grid_reach_and_spacing() {
    // ¼ I は f = 4（範囲 [−12, 12]、間隔 1 で 25 本）、零行列は f = 8
    assert_eq!(grid_span("@linear(⟦0.25,0;0,0.25⟧)", 1.0), (-12.0, 12.0, 25, 25));
    assert_eq!(grid_span("@linear(⟦0,0;0,0⟧)", 1.0), (-24.0, 24.0, 49, 49));
    // 縮まない行列は f = 1
    assert_eq!(grid_span("@linear(⟦3,0;0,2⟧)", 1.0), (-3.0, 3.0, 7, 7));
    // 間隔 0.01 でも族ごとに 200 本以下（間隔を 2 倍ずつ）。軸（0）は入る
    let (_, _, nu, nv) = grid_span("@linear(⟦2,1;1,2⟧)", 0.01);
    assert!(nu <= 200 && nv <= 200 && nu > 100, "{nu}, {nv}");
    let (_, _, nu, _) = grid_span("@linear(⟦0,0;0,0⟧)", 0.01);
    assert!(nu <= 200, "{nu}");
    let mut m = draw("@linear(⟦2,1;1,2⟧)", 0.01, "", &[]);
    let parts = drawn_parts(&mut m);
    assert!(parts.iter().find(|p| p.0 == GRID_U).unwrap().2.iter().any(|p| p[0] == 0.0), "軸 x = 0 の線");
    // 間隔 0（画面が方眼を知らない）は 1
    assert_eq!(grid_span("@linear(⟦2,1;1,2⟧)", 0.0).2, 7);
}

// ---- LX3: 固有ベクトルと特異値の軸 ----

const EIGEN: u32 = 8;
const SINGULAR: u32 = 9;
const TIPS: u32 = 3;

/// 役 role の (線分の 2 点の組, 先の点)
fn role_parts(parts: &[(u32, u32, Vec<[f64; 3]>)], role: u32) -> (Vec<[[f64; 3]; 2]>, Vec<[f64; 3]>) {
    let lines = parts.iter().filter(|p| p.0 == role && p.1 == LINES).flat_map(|p| p.2.chunks_exact(2).map(|c| [c[0], c[1]]).collect::<Vec<_>>()).collect();
    let tips = parts.iter().filter(|p| p.0 == role && p.1 == TIPS).flat_map(|p| p.2.clone()).collect();
    (lines, tips)
}

/// 止まった文の 3 行目（固有値）と 4 行目（特異値）
fn eigen_singular_lines(m: &graph_core::MeshResult) -> (String, String) {
    let t = m.linear_texts();
    let lines: Vec<&str> = t.split('\n').collect();
    (lines[2].to_string(), lines[3].to_string())
}

/// 原点を通る向き d（長さ 1）の直線からの距離
fn off_line(p: &[f64; 3], d: &[f64; 3]) -> f64 {
    let t = p[0] * d[0] + p[1] * d[1] + p[2] * d[2];
    ((p[0] - t * d[0]).powi(2) + (p[1] - t * d[1]).powi(2) + (p[2] - t * d[2]).powi(2)).sqrt()
}

#[test]
fn eigen_lines_of_a_symmetric_matrix() {
    let mut m = draw("@linear(⟦2,1;1,2⟧)", 1.0, "", &[]);
    let (eig, _) = eigen_singular_lines(&m);
    assert_eq!(eig, "固有値 1: (1, −1) の向き ／ 固有値 3: (1, 1) の向き");
    let keys = m.linear_keys();
    let keys: Vec<[f64; 9]> = vec![std::array::from_fn(|i| keys[2 + i])];
    let parts = drawn_parts(&mut m);
    let total: usize = parts.iter().map(|p| p.2.len()).sum();
    assert!(total <= 2000, "点の合計 {total}");
    let (lines, tips) = role_parts(&parts, EIGEN);
    assert_eq!((lines.len(), tips.len()), (2, 2), "固有の直線 2 本と点 2 つ");
    let r2 = 0.5f64.sqrt();
    for (line, tip) in lines.iter().zip(&tips) {
        // 直線は原点を通り、点 v（長さ 1）の向き。格子の箱（[−3, 3]²）の角まで届く
        let d = *tip;
        assert!((d[0].hypot(d[1]) - 1.0).abs() <= 1e-6, "{d:?}");
        assert!(parallel(&d, &[r2, r2, 0.0], 1e-6) || parallel(&d, &[r2, -r2, 0.0], 1e-6), "{d:?}");
        assert!(line.iter().all(|p| off_line(p, &d) <= 1e-5), "{line:?}");
        assert!(line.iter().all(|p| p[0].hypot(p[1]) >= 18f64.sqrt() - 1e-4), "{line:?}");
        // まっすぐの道の K(s) で動かしても、点は元の直線の上
        for s in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let p = apply(&key_at(&keys, s), &d);
            assert!(off_line(&p, &d) <= 1e-6, "s = {s}: {p:?}");
        }
        let end = apply(&keys[0], &d);
        let len = end[0].hypot(end[1]);
        let want = if parallel(&d, &[r2, r2, 0.0], 1e-6) { 3.0 } else { 1.0 };
        assert!((len - want).abs() <= 1e-6, "長さ {len}（{want}）");
    }
}

#[test]
fn eigen_lines_of_special_matrices() {
    // せん断: 直線 1 本（x 軸）と「対角化できない」
    let mut m = draw("@linear(⟦1,1;0,1⟧)", 1.0, "", &[]);
    let (eig, _) = eigen_singular_lines(&m);
    assert!(eig.contains("(1, 0) の向き") && eig.contains("対角化できない"), "{eig}");
    let (lines, tips) = role_parts(&drawn_parts(&mut m), EIGEN);
    assert_eq!((lines.len(), tips.len()), (1, 1));
    assert!(parallel(&tips[0], &[1.0, 0.0, 0.0], 1e-6), "{tips:?}");
    // 回転 90°: 線なしで「回転 90° と 1 倍」
    let mut m = draw("@linear(⟦0,-1;1,0⟧)", 1.0, "", &[]);
    let (eig, _) = eigen_singular_lines(&m);
    assert_eq!(eig, "固有値 ±i: 回転 90° と 1 倍（実数の固有ベクトルは無い）");
    assert_eq!(role_parts(&drawn_parts(&mut m), EIGEN), (vec![], vec![]));
    // 3I: 線なしで「どの向きも固有ベクトル（3 倍）」
    let mut m = draw("@linear(⟦3,0;0,3⟧)", 1.0, "", &[]);
    assert_eq!(eigen_singular_lines(&m).0, "どの向きも固有ベクトル（3 倍）");
    assert_eq!(role_parts(&drawn_parts(&mut m), EIGEN), (vec![], vec![]));
    // 階数 1: 固有値 0 の向き（核）と 5 の向き
    let mut m = draw("@linear(⟦1,2;2,4⟧)", 1.0, "", &[]);
    assert_eq!(eigen_singular_lines(&m).0, "固有値 0: (2, −1) の向き ／ 固有値 5: (1, 2) の向き");
    assert_eq!(role_parts(&drawn_parts(&mut m), EIGEN).0.len(), 2);
    // 回転と 2 倍（固有値が実数でない）・鏡映（固有値 ±1）
    assert_eq!(eigen_singular_lines(&draw("@linear(⟦1,-1;1,1⟧)", 1.0, "", &[])).0, "固有値 1 ± i: 回転 45° と 1.41421 倍（実数の固有ベクトルは無い）");
    assert_eq!(eigen_singular_lines(&draw("@linear(⟦0,1;1,0⟧)", 1.0, "", &[])).0, "固有値 −1: (1, −1) の向き ／ 固有値 1: (1, 1) の向き");
}

#[test]
fn singular_axes() {
    // v₁ ⊥ v₂、A v₁ ⊥ A v₂、‖A vᵢ‖ = σᵢ（特異値分解の数で）。部品の点は vᵢ そのもの
    let mut seed = 3u64;
    let mut cases: Vec<Vec<f64>> = vec![vec![2.0, 1.0, 1.0, 2.0], vec![1.0, 1.0, 0.0, 1.0], vec![1.0, 2.0, 2.0, 4.0], vec![0.0, 1.0, 1.0, 0.0], vec![3.0, 0.0, 0.0, 2.0]];
    cases.extend((0..40).map(|_| (0..4).map(|_| (rng(&mut seed) * 3.0 * 1000.0).round() / 1000.0).collect()));
    for a in &cases {
        let mat = mat(2, 2, a);
        let an = analyze(&mat);
        let (s, v) = (&an.svd.s, &an.svd.v);
        let (v1, v2) = (col(v, 0), col(v, 1));
        let av = |x: &[f64]| [a[0] * x[0] + a[1] * x[1], a[2] * x[0] + a[3] * x[1]];
        let (a1, a2) = (av(&v1), av(&v2));
        assert!((v1[0] * v2[0] + v1[1] * v2[1]).abs() <= 1e-12, "{a:?}");
        assert!((a1[0] * a2[0] + a1[1] * a2[1]).abs() <= 1e-9 * s[0] * s[0], "{a:?}");
        assert!((a1[0].hypot(a1[1]) - s[0]).abs() <= 1e-12 * s[0].max(1.0) && (a2[0].hypot(a2[1]) - s[1]).abs() <= 1e-12 * s[0].max(1.0), "{a:?}");
        let src = format!("@linear(⟦{},{};{},{}⟧)", a[0], a[1], a[2], a[3]);
        let mut m = draw(&src, 1.0, "", &[]);
        let (lines, tips) = role_parts(&drawn_parts(&mut m), SINGULAR);
        if (s[0] - s[1]).abs() <= 1e-9 * s[0] {
            assert!(lines.is_empty() && tips.is_empty(), "{a:?}");
            continue;
        }
        assert_eq!((lines.len(), tips.len()), (2, 2), "{a:?}");
        for (i, vi) in [&v1, &v2].iter().enumerate() {
            assert_eq!(lines[i][0], [0.0, 0.0, 0.0]);
            assert_eq!(lines[i][1], tips[i]);
            assert!((tips[i][0] - vi[0]).abs() <= 1e-7 && (tips[i][1] - vi[1]).abs() <= 1e-7, "{a:?}: {tips:?}");
        }
    }
    // せん断: 半軸 1.618034 と 0.618034（部品の点に A を掛けた長さ）
    let mut m = draw("@linear(⟦1,1;0,1⟧)", 1.0, "", &[]);
    assert_eq!(eigen_singular_lines(&m).1, "特異値 1.61803, 0.618034（単位円 → 半軸 1.61803 と 0.618034 の楕円）");
    let k = m.linear_keys()[2..11].to_vec();
    let (_, tips) = role_parts(&drawn_parts(&mut m), SINGULAR);
    let lens: Vec<f64> = tips.iter().map(|t| {
        let p = apply(&k, t);
        p[0].hypot(p[1])
    }).collect();
    assert!((lens[0] - 1.618034).abs() <= 1e-6 && (lens[1] - 0.618034).abs() <= 1e-6, "{lens:?}");
    // 回転: 軸なしで「円のまま」
    let mut m = draw("@linear(⟦0,-1;1,0⟧)", 1.0, "", &[]);
    assert_eq!(eigen_singular_lines(&m).1, "特異値 1, 1（単位円は半径 1 の円のまま）");
    assert_eq!(role_parts(&drawn_parts(&mut m), SINGULAR), (vec![], vec![]));
    assert_eq!(eigen_singular_lines(&draw("@linear(⟦2,0;0,2⟧)", 1.0, "", &[])).1, "特異値 2, 2（単位円は半径 2 の円のまま）");
    // 階数 1 は線分、零行列は原点（軸なし）
    assert_eq!(eigen_singular_lines(&draw("@linear(⟦1,2;2,4⟧)", 1.0, "", &[])).1, "特異値 5, 0（単位円 → 長さ 10 の線分）");
    let mut m = draw("@linear(⟦0,0;0,0⟧)", 1.0, "", &[]);
    assert_eq!(eigen_singular_lines(&m).1, "特異値 0, 0（単位円が原点に潰れる）");
    assert_eq!(role_parts(&drawn_parts(&mut m), SINGULAR), (vec![], vec![]));
}

#[test]
fn linear_row_errors_and_params() {
    use graph_core::equation::{compile_with, Space};
    let err = |src: &str| compile_with(src, &Params::new(), &Space::standard()).err().unwrap_or_default();
    assert!(err("@linear(⟦x,1;1,1⟧)").contains("数とパラメータだけ"), "{}", err("@linear(⟦x,1;1,1⟧)"));
    assert_eq!(err("@linear(⟦1,2,3,4;5,6,7,8⟧)"), "線形写像の図は 2×2・3×3 の行列で描けます（今は 2×4）");
    // 3×3 は LX6 で描けるようになった（2D 表示では説明だけ。core/tests/linear_map_3d.rs）
    assert!(compile_with("@linear(⟦1,0,0;0,1,0;0,0,1⟧)", &Params::new(), &Space::standard()).is_ok());
    // 定義した A の成分のパラメータ a が used_params に入る（a を動かすと描き直す）
    let m = draw("@linear(A)", 1.0, "A=⟦1,a;0,1⟧", &[("a", 0.5)]);
    assert!(m.used_params().split(',').any(|n| n == "a"), "used_params: {}", m.used_params());
    assert_eq!(&m.linear_keys()[2..11], &[1.0, 0.5, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
    // 回転した表示では描かず、説明だけ
    let mut space = Space::standard();
    space.rotation[0] = 0.3;
    match compile_with("@linear(⟦2,1;1,2⟧)", &Params::new(), &space) {
        Ok(graph_core::equation::Plot::Multi(ps)) => assert!(ps.is_empty()),
        other => panic!("{:?}", other.map(|p| p.kind_label())),
    }
    assert!(graph_core::expand::kind_label().is_some_and(|k| k.contains("x, y, z を表示しているときに描けます")));
}

/// 時間: plot 1 回が 1 ms 以内（ネイティブ）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "timing")]
fn linear_plot_is_fast() {
    let _ = draw("@linear(⟦2,1;1,2⟧)", 1.0, "", &[]);
    let n = 100;
    let t = std::time::Instant::now();
    for _ in 0..n {
        std::hint::black_box(draw("@linear(⟦2,1;1,2⟧)", 1.0, "", &[]));
    }
    let per = t.elapsed().as_secs_f64() * 1e3 / n as f64;
    assert!(per <= 1.0, "{per} ms");
}

// ---- 区切りの直し（2026-12-15）: 格子の範囲の倍率 f を移行の道の全体で決める（D6） ----
mod grid_path {
    use graph_core::linear_map::{key_at_path, Key, Path};

    /// 2D 表示・表示範囲 `dom`（[x0, x1, y0, y1]）・間隔 1・「順に写す」staged で描き、鍵・段ごとの回転として動かす道・格子の箱 [x0, x1, y0, y1]・点の合計
    fn draw_in(src: &str, defs: &str, dom: [f64; 4], staged: bool) -> (Vec<Key>, Vec<f64>, [f64; 4], usize) {
        graph_core::definitions(defs);
        graph_core::linear_style(1.0, staged);
        let mut m = graph_core::plot(
            src, &[dom[0], dom[1], dom[2], dom[3], -3.0, 3.0], 40, 24, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16,
            &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
        )
        .unwrap_or_else(|_| panic!("描けない: {src}"));
        graph_core::definitions("");
        graph_core::linear_style(1.0, false);
        let raw = m.linear_keys();
        let keys: Vec<Key> = (0..raw[1] as usize).map(|j| std::array::from_fn(|i| raw[2 + 9 * j + i])).collect();
        let turns = m.linear_turns();
        let index = m.linear_part_index();
        let pts = m.take_linear_points();
        let mut bx = [f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY];
        for p in index.chunks_exact(5).filter(|p| p[0] <= 1) {
            for k in p[3] as usize..(p[3] + p[4]) as usize {
                let (x, y) = (pts[3 * k] as f64, pts[3 * k + 1] as f64);
                bx = [bx[0].min(x), bx[1].max(x), bx[2].min(y), bx[3].max(y)];
            }
        }
        (keys, turns, bx, pts.len() / 3)
    }

    /// 画面の角を K(s)⁻¹ で戻した点が格子の箱からはみ出す量のいちばん大きいもの（全部の s・動かし方で。負なら覆っている）
    fn worst_gap(keys: &[Key], turns_flat: &[f64], dom: [f64; 4], bx: [f64; 4]) -> f64 {
        // 回転として動かす道は、計算エンジンの turns を作り直さず、画面と同じ数（15 個ずつ）から組み立てる
        let turns: Vec<Option<graph_core::linear_map::Turn>> = turns_flat
            .chunks_exact(15)
            .map(|t| {
                (t[0] == 1.0).then(|| graph_core::linear_map::Turn {
                    angle: t[2],
                    axis: [t[3], t[4], t[5]],
                    stretch: std::array::from_fn(|i| t[6 + i]),
                    auto: t[1] == 1.0,
                })
            })
            .collect();
        let mut worst = f64::NEG_INFINITY;
        for path in [Path::Straight, Path::Turn, Path::Auto] {
            for i in 0..=400 * keys.len() {
                let k = key_at_path(keys, &turns, i as f64 / 400.0, path);
                let det = k[0] * k[4] - k[1] * k[3];
                assert!(det.abs() > 1e-9, "この検査は潰れない行列だけ");
                for (qx, qy) in [(dom[0], dom[2]), (dom[1], dom[2]), (dom[0], dom[3]), (dom[1], dom[3])] {
                    let x = (k[4] * qx - k[1] * qy) / det;
                    let y = (-k[3] * qx + k[0] * qy) / det;
                    worst = worst.max(bx[0] - x).max(x - bx[1]).max(bx[2] - y).max(y - bx[3]);
                }
            }
        }
        worst
    }

    const SQ: [f64; 4] = [-3.0, 3.0, -3.0, 3.0];

    #[test]
    fn rotation_straight_fills_the_screen_midway() {
        // サンプル「回転 — まっすぐ」（b = 2.6）: まっすぐの道の s = 0.5 で σ_min = cos 1.3 ≈ 0.27。
        // 前は最後の A（σ_min = 1）で f = 1 にしていて、途中の格子が画面の中ほどだけだった
        let (c, s) = (2.6f64.cos(), 2.6f64.sin());
        let defs = format!("A=⟦{c},{};{s},{c}⟧", -s);
        let (keys, turns, bx, total) = draw_in("@linear(A)", &defs, SQ, false);
        assert_eq!(keys.len(), 1);
        let gap = worst_gap(&keys, &turns, SQ, bx);
        assert!(gap <= 1e-6, "画面の角が格子の外: {gap}");
        // 前の 1 倍よりずっと広く、上限 8 倍以下。点は今までどおり 2,000 以下
        assert!(bx[1] > 3.0 * 3.5 && bx[1] <= 24.0 + 1e-9, "{bx:?}");
        assert!(total <= 2000, "点の合計 {total}");
        // 横長の画面（2D 表示の 1400 × 860 ほど）でも覆う（σ_min の逆数だけでは 90° 近く回すと縦が足りない）
        let wide = [-5.0, 5.0, -3.0, 3.0];
        let (keys, turns, bx, _) = draw_in("@linear(A)", &defs, wide, false);
        assert!(worst_gap(&keys, &turns, wide, bx) <= 1e-6, "{bx:?}");
    }

    #[test]
    fn staged_and_turn_paths_fill_the_screen() {
        // 段に分けたべき（2 段）: どの段の途中でも覆う
        let (c, s) = (2.6f64.cos(), 2.6f64.sin());
        let defs = format!("A=⟦{c},{};{s},{c}⟧", -s);
        let (keys, turns, bx, total) = draw_in("@linear(A^2)", &defs, SQ, true);
        assert_eq!(keys.len(), 2, "2 段");
        assert!(worst_gap(&keys, &turns, SQ, bx) <= 1e-6, "{bx:?}");
        assert!(total <= 2000, "点の合計 {total}");
        // 回転として動かす道でも縮む行列（90° の回転と y を ¼ 倍）: まっすぐと回転としての両方で覆う
        let (keys, turns, bx, _) = draw_in("@linear(⟦0,-0.25;1,0⟧)", "", SQ, false);
        assert_eq!(turns[0], 1.0, "回転として動かせる");
        assert!(worst_gap(&keys, &turns, SQ, bx) <= 1e-6, "{bx:?}");
        // 表示範囲の中心が原点でない（½ I を [0, 6] × [0, 4] で）: 箱は中心 (3, 2) から 3 倍
        let dom = [0.0, 6.0, 0.0, 4.0];
        let (keys, turns, bx, _) = draw_in("@linear(⟦0.5,0;0,0.5⟧)", "", dom, false);
        assert!(worst_gap(&keys, &turns, dom, bx) <= 1e-6, "{bx:?}");
        assert_eq!(bx, [-6.0, 12.0, -4.0, 8.0]);
    }

    #[test]
    fn collapse_on_the_path_uses_the_cap() {
        // まっすぐの道で途中で潰れる（鏡映は s = 0.5、180° の回転は s = 0.5 で原点へ）・階数が落ちる: 0 で割らず上限の 8 倍
        for src in ["@linear(⟦0,1;1,0⟧)", "@linear(⟦-1,0;0,-1⟧)", "@linear(⟦1,2;2,4⟧)", "@linear(⟦0,0;0,0⟧)"] {
            let (_, _, bx, total) = draw_in(src, "", SQ, false);
            assert_eq!(bx, [-24.0, 24.0, -24.0, 24.0], "{src}");
            assert!(total <= 2000, "{src}: 点の合計 {total}");
        }
        // 縮まない行列（固有値が正で 1 以上）は今までどおり 1 倍
        assert_eq!(draw_in("@linear(⟦2,1;1,2⟧)", "", SQ, false).2, SQ);
        assert_eq!(draw_in("@linear(⟦3,0;0,2⟧)", "", SQ, false).2, SQ);
    }

    /// 時間: 道を調べる数がいちばん多い形（6 段・どの段も回転として動かせる）でも plot 1 回が 1 ms 以内（ネイティブ）
    #[test]
    #[cfg_attr(not(feature = "timing"), ignore = "timing")]
    fn grid_path_is_fast() {
        let defs = "A=⟦0.9,-0.5;0.4,0.8⟧";
        let _ = draw_in("@linear(A^6)", defs, SQ, true);
        let n = 100;
        let t = std::time::Instant::now();
        for _ in 0..n {
            std::hint::black_box(draw_in("@linear(A^6)", defs, SQ, true));
        }
        let per = t.elapsed().as_secs_f64() * 1e3 / n as f64;
        assert!(per <= 1.0, "{per} ms");
    }
}

// ---- 不具合予想の確かめ（BF0）で再現したもの ----

/// 線形写像の行の文（種類・det と階数・固有値・特異値）
fn lm_texts(src: &str) -> graph_core::linear_map::Texts {
    let map = from_expr(&parse(src).unwrap(), &Params::new(), false).unwrap();
    let a = analyze(&map.factors[0]);
    texts(&map, &a)
}

#[test]
fn rank_with_short_irrationals() {
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &Default::default()));
    for src in ["⟦sqrt(5),5;1,sqrt(5)⟧", "⟦(1+sqrt(5))/2,1;1,2/(1+sqrt(5))⟧"] {
        let t = lm_texts(src).det_rank;
        assert!(t.contains("階数 1") && !t.contains("det A = 1.4"), "{src}: {t}");
    }
}

#[test]
fn close_eigenvalues_are_not_merged() {
    let ev = Matrix::new(2, 2, vec![1.0, 0.0, 0.0, 1.00005]).eigenvalues();
    assert!(ev.len() == 2 && (ev[0].re - 1.0).abs() < 1e-9 && (ev[1].re - 1.00005).abs() < 1e-9, "{ev:?}");
    let ev = Matrix::new(2, 2, vec![1.0, -0.00001, 0.00001, 1.0]).eigenvalues();
    assert!(ev.iter().any(|e| (e.im.abs() - 1e-5).abs() < 1e-9), "{ev:?}");
}

#[test]
fn small_eigenvalue_is_not_snapped() {
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &Default::default()));
    let t = lm_texts("⟦100,0;0,0.000001⟧").eigen;
    assert!(!t.contains("固有値 0:") && t.contains("0.000001"), "{t}");
    let t = lm_texts("⟦100,0;0,0.500004⟧").eigen;
    assert!(t.contains("0.500004"), "{t}");
}

/// 近い固有値・小さい固有値・重根（BF2。#352・#353）
#[test]
fn eigenvalue_grouping_and_snapping() {
    let ev = |a: Vec<f64>| {
        let n = (a.len() as f64).sqrt() as usize;
        Matrix::new(n, n, a).eigenvalues().iter().map(|e| (e.re, e.im, e.mult)).collect::<Vec<_>>()
    };
    assert_eq!(ev(vec![0.00001, 0.0, 0.0, 0.00002]).len(), 2);
    assert_eq!(ev(vec![0.00001, 0.0, 0.0, 0.00001]), vec![(0.00001, 0.0, 2)]);
    // 重根はまとめたまま（対角化できるもの・できないもの・零行列）
    assert_eq!(ev(vec![2.0, 1.0, 0.0, 2.0]), vec![(2.0, 0.0, 2)]);
    assert_eq!(ev(vec![0.0, 1.0, 0.0, 0.0]), vec![(0.0, 0.0, 2)]);
    assert_eq!(ev(vec![0.0; 4]), vec![(0.0, 0.0, 2)]);
    assert_eq!(ev(vec![1.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0]), vec![(1.0, 0.0, 3)]);
    // 近い 2 つの固有値の固有ベクトル（ジョルダン形に近いものも）
    for a in [vec![1.0, 0.0, 0.0, 1.00005], vec![1.0, 1.0, 0.0, 1.00005]] {
        let m = Matrix::new(2, 2, a.clone());
        let e = m.eigenvalues();
        assert_eq!(e.len(), 2, "{a:?}: {e:?}");
        for x in &e {
            assert_eq!(m.shifted(x.re).null_space_basis_tol(1e-7).len(), 1, "{a:?}: {e:?}");
        }
    }
    // 寄せるのは丸めの程度だけ: 整数・分数の固有値は今までどおり
    // 10⁻⁶ は 0 に寄せない（値は丸めで相対 10⁻⁹ ほどずれる）
    let e = ev(vec![100.0, 0.0, 0.0, 0.000001]);
    assert!(e.len() == 2 && (e[0].0 / 0.000001 - 1.0).abs() < 1e-6 && e[1] == (100.0, 0.0, 1), "{e:?}");
    assert_eq!(ev(vec![1.0, 2.0, 2.0, 4.0]), vec![(0.0, 0.0, 1), (5.0, 0.0, 1)]);
    assert_eq!(ev(vec![2.0, 1.0, 1.0, 2.0]), vec![(1.0, 0.0, 1), (3.0, 0.0, 1)]);
}
