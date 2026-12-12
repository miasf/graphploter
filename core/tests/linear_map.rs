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
        ("⟦0,0;0,0⟧", "零写像（全部が原点へ）"),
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
        ("⟦0,0,0;0,0,0;0,0,0⟧", "零写像（全部が原点へ）"),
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
            assert!(t.contains(&format!("階数 ≈ 1（単射でも全射でもない。{note}）")), "{t}");
        } else {
            assert_eq!(line, "rank = 1（高さがこの値の平面）");
            assert!(t.contains("階数 1（単射でも全射でもない）") && !t.contains("≈ 1"), "{t}");
        }
    }
    // 行列式も `det` の行と同じ書き方
    let map = from_expr(&parse("⟦2,1;1,2⟧").unwrap(), &Params::new(), false).unwrap();
    assert_eq!(texts(&map, &analyze(&map.factors[0])).det_rank, "det A = 3 · 階数 2（単射・全射）");
    let map = from_expr(&parse("⟦1,2;2,4⟧").unwrap(), &Params::new(), false).unwrap();
    assert_eq!(texts(&map, &analyze(&map.factors[0])).det_rank, "det A = 0 · 階数 1（単射でも全射でもない）");
    let map = from_expr(&parse(rounding).unwrap(), &Params::new(), false).unwrap();
    let t = texts(&map, &analyze(&map.factors[0])).det_rank;
    assert!(t.starts_with("det A ≈ ") && t.contains("0 かどうかは確かめられない）"), "{t}");
}

#[test]
fn eigen_and_singular_texts() {
    let map = from_expr(&parse("⟦2,1;1,2⟧").unwrap(), &Params::new(), false).unwrap();
    let a = analyze(&map.factors[0]);
    let t = texts(&map, &a);
    assert_eq!(t.eigen, "固有値 1, 3");
    assert_eq!(t.singular, "特異値 3, 1");
    assert_eq!(a.eigen.iter().map(|e| e.vectors.len()).collect::<Vec<_>>(), [1, 1]);
    let map = from_expr(&parse("⟦0,-2;2,0⟧").unwrap(), &Params::new(), false).unwrap();
    let t = texts(&map, &analyze(&map.factors[0]));
    assert_eq!(t.eigen, "固有値 ±2i（回転 90° と 2 倍。実数の固有ベクトルは無い）");
    let map = from_expr(&parse("⟦1,1;0,1⟧").unwrap(), &Params::new(), false).unwrap();
    let a = analyze(&map.factors[0]);
    assert_eq!(texts(&map, &a).eigen, "固有値 1（2 重）");
    assert_eq!(texts(&map, &a).singular, "特異値 1.61803, 0.618034");
    // 重根（固有値の反復を、多項式の値が丸め誤差の程度になった所で止めても同じ値）
    for (src, want) in [
        ("⟦1,1,0;0,1,1;0,0,1⟧", "固有値 1（3 重）"),
        ("⟦0.7,0,0;0,0.7,0;0,0,0.7⟧", "固有値 0.7（3 重）"),
        ("⟦2,1,0;0,2,0;0,0,5⟧", "固有値 2（2 重）, 5"),
        ("⟦-1,0;0,-1⟧", "固有値 −1（2 重）"),
        ("⟦1,-1;1,-1⟧", "固有値 0（2 重）"),
    ] {
        let map = from_expr(&parse(src).unwrap(), &Params::new(), false).unwrap();
        assert_eq!(texts(&map, &analyze(&map.factors[0])).eigen, want, "{src}");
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
