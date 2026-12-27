//! 大きい入力（係数の桁・Σ の項・行列の大きさ・$\{0,1\}^n$ の次元）でも終わること。時計は見ない: どれも、式の大きさが爆発すると終わらないか、
//! 「大きすぎます」になっていた行。答えは手計算（公式）か、このファイルの中の別の数え方で比べる。真の主張には、数を 1 つ変えた偽の主張を対で置く。
//! 時間の記録は `docs/record-large-inputs.md`

#[path = "common/sets.rs"]
mod sets;

use graph_core::eval::Params;
use graph_core::exact::Outcome;
use sets::Sets;

fn with(defs: &[&str]) -> Sets {
    defs.iter().fold(Sets::new(), |s, d| s.def(d))
}

/// 真の行と、その偽の対
#[track_caller]
fn pairs(s: &Sets, rows: &[(&str, &str)]) {
    for (yes, no) in rows {
        for (row, want) in [(yes, "成り立つ（真）"), (no, "成り立たない（偽）")] {
            let k = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
            assert!(k.contains(want), "{row}: {want} のはず: {k}");
        }
    }
}

fn opened<T>(rows: &[&str], f: impl FnOnce(&str, &Params) -> T) -> T {
    let params = Params::new();
    let mut own = [rows[rows.len() - 1].to_string()];
    let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params).unwrap();
    f(&own[0], &params)
}

fn value(rows: &[&str]) -> Result<f64, String> {
    opened(rows, |src, params| graph_core::equation::eval_constant_with(src, params).map(|v| v.0))
}

/// 厳密値の LaTeX（見つからなければ理由）
fn exact(rows: &[&str]) -> Result<String, String> {
    opened(rows, |src, params| {
        let r = graph_core::exact::evaluate(src, params);
        match r.outcome {
            Outcome::Found(_) => Ok(r.latex),
            Outcome::NotFound(why) | Outcome::Rejected(why) | Outcome::NotExist(why) => Err(why),
            Outcome::Guess(_) => Err("推定".into()),
        }
    })
}

/// 値も厳密値も `want`
#[track_caller]
fn is(rows: &[&str], want: f64, latex: &str) {
    let v = value(rows).unwrap_or_else(|e| panic!("{rows:?}: {e}"));
    assert!((v - want).abs() <= 1e-12 * want.abs(), "{rows:?}: {v} ≠ {want}");
    assert_eq!(exact(rows).as_deref(), Ok(latex), "{rows:?}");
}

// ---------------------------------------------------------------- 次数の混ざった多項式の領域（issue 391）

/// $\int_a^bf$（端で傾きが無限大の関数も。$x=\frac{a+b}2+\frac{b-a}2\sin^3$ の形の置き換えで端をなめらかにして、台形で足す）
fn integral(f: impl Fn(f64) -> f64, a: f64, b: f64) -> f64 {
    let n = 4000;
    let h = 8.0 / n as f64;
    (0..=n)
        .map(|k| {
            // tanh-sinh
            let t = -4.0 + h * k as f64;
            let u = std::f64::consts::FRAC_PI_2 * t.sinh();
            let w = std::f64::consts::FRAC_PI_2 * t.cosh() / u.cosh().powi(2);
            let v = f((a + b) / 2.0 + (b - a) / 2.0 * u.tanh());
            if v.is_finite() { v * w } else { 0.0 }
        })
        .sum::<f64>()
        * h
        * (b - a)
        / 2.0
}

/// 増える（減る）関数の根
fn root(f: impl Fn(f64) -> f64, mut a: f64, mut b: f64) -> f64 {
    let up = f(b) > 0.0;
    for _ in 0..200 {
        let m = (a + b) / 2.0;
        if (f(m) > 0.0) == up { b = m } else { a = m }
    }
    (a + b) / 2.0
}

fn over(vars: &str, set: &str, body: &str) -> String {
    format!("@intset(({vars}),({vars})∈{set}; {{form}})({body})")
}

#[test]
fn regions_of_mixed_degree() {
    // (集合, 点の文字, 境目の y^e = g(x)、e)
    type Edge = fn(f64) -> f64;
    let cases: [(&str, [&str; 2], Edge, i32); 3] = [
        ("Q=⦃(x,y)∣x^(4)+y^(4)+x^(3)/2<=1⦄", ["x", "y"], |x| 1.0 - x.powi(4) - x.powi(3) / 2.0, 4),
        ("K=⦃(x,y)∣x^(4)+y^(4)-x^(3)/3<=2⦄", ["x", "y"], |x| 2.0 - x.powi(4) + x.powi(3) / 3.0, 4),
        ("G=⦃(x,y)∣x^(4)+2y^(2)+x^(3)<=3⦄", ["x", "y"], |x| (3.0 - x.powi(4) - x.powi(3)) / 2.0, 2),
    ];
    for (def, [x, y], g, e) in cases {
        let name = &def[..1];
        let (a, b) = (root(g, -3.0, 0.0), root(g, 0.0, 3.0));
        let area = 2.0 * integral(|x| g(x).max(0.0).powf(1.0 / f64::from(e)), a, b);
        let vars = format!("{x},{y}");
        let (inside, edge) = (format!("d{x}∧d{y}"), format!("{x} d{y}"));
        for (set, body, want) in [(name.to_string(), &inside, area), (format!("2{name}"), &inside, 2.0 * area), (format!("∂({name})"), &edge, area)] {
            let row = over(&vars, &set, body);
            let v = value(&[def, &row]).unwrap_or_else(|e| panic!("{def} {row}: {e}"));
            assert!((v - want).abs() < 1e-8 * want, "{def} {row}: {v} ≠ {want}");
            // 近い値を、式の値として見せない
            assert!(exact(&[def, &row]).is_err(), "{def} {row}");
        }
    }
}

// ---------------------------------------------------------------- 長い Σ

#[test]
fn long_sums() {
    // Σ_{i,j ≤ n} ij = (n(n+1)/2)²
    is(&["@sum(i,1,1000) @sum(j,1,1000) i j"], 250_500_250_000.0, "250500250000");
    is(&["@sum(i,1,10000) @sum(j,1,10000) i j"], 2_500_500_025_000_000.0, "2500500025000000");
    // Σ (m + p)² = 2n Σm² + 2(Σm)²（n = 300）
    is(&["@sum(m,1,300) @sum(p,1,300) (m+p)^2"], 9_504_075_000.0, "9504075000");
    // 項の数によらない: n(n+1)(2n+1)/6
    is(&["@sum(k,1,100000) k^2"], 333_338_333_350_000.0, "333338333350000");
    is(&["@sum(k,-100,100) (k^3-2k+1)"], 201.0, "201");
    // 短い和・中の端が外の番号の和・空の和は、今までどおり
    is(&["@sum(i,1,100) @sum(j,1,i) j"], 171_700.0, "171700");
    is(&["@sum(k,5,4) k^2"], 0.0, "0");
    // 割り算のある項は、0 で割る番号があれば値が無い
    assert!(exact(&["@sum(k,-100,100) k^2/k"]).is_err());
}

#[test]
fn large_terms_that_cancel() {
    // 二項定理 (1 − 1)ⁿ = 0、Σ (−1)^k k C(n,k) = 0、Σ (−1)^k C(n,k)/(k+1) = 1/(n+1)
    is(&["@sum(k,0,100) (-1)^k nCr(100,k)"], 0.0, "0");
    is(&["@sum(k,0,90) (-1)^k k nCr(90,k)"], 0.0, "0");
    pairs(&Sets::new(), &[("@sum(k,0,100) (-1)^k nCr(100,k)=0", "@sum(k,0,100) (-1)^k nCr(100,k)=1")]);
}

// ---------------------------------------------------------------- 行列

#[test]
fn large_matrices() {
    // det(max(i,j)) = (−1)^{n−1} n
    is(&["@det @matrixof(i,1,60;j,1,60)(max (i,j))"], -60.0, "-60");
    // I + vvᵀ（v_i = √i）の行列式は 1 + Σ i
    is(&["@det @matrixof(i,1,10;j,1,10)(sqrt(i j)+max(0,1-abs(i-j)))"], 56.0, "56");
    // √2 を行ごとに掛けたもの: (√2)⁸·det(min(i,j)) = 16
    is(&["@det @matrixof(i,1,8;j,1,8)(sqrt(2)min (i,j))"], 16.0, "16");
    // 0 の行列式・行の入れ替えの要る行列・分数の行列（コーシーの行列式 1/2·1/4 − 1/3·1/3 = 1/72）
    is(&["@det @matrixof(i,1,40;j,1,40)(i+j)"], 0.0, "0");
    is(&["@det ⟦0,0,2;0,3,1;5,1,1⟧"], -30.0, "-30");
    is(&["@det @matrixof(i,1,2;j,1,2)(1/(i+j))"], 1.0 / 72.0, r"\frac{1}{72}");
    let inverse = exact(&["@inv(@matrixof(i,1,40;j,1,40)(min (i,j)))"]).unwrap();
    assert!(inverse.starts_with(r"\begin{pmatrix}2 & -1 & 0"), "{inverse}");
    assert_eq!(exact(&["@rank(@matrixof(i,1,50;j,1,50)(i+j))"]).as_deref(), Ok("2"));
}

/// 関係の無い数の並ぶ行列式は、短い式が無い。式を開き続けずに断り、値は数値で出す
#[test]
fn a_determinant_without_a_short_form_stops() {
    let row = "@det @matrixof(i,1,8;j,1,8)(cos(i j))";
    assert!(exact(&[row]).is_err());
    let a: Vec<Vec<f64>> = (1..=8).map(|i| (1..=8).map(|j| f64::from(i * j).cos()).collect()).collect();
    let (mut m, mut det) = (a, 1.0);
    for c in 0..8 {
        let p = (c..8).max_by(|i, j| m[*i][c].abs().total_cmp(&m[*j][c].abs())).unwrap();
        if p != c {
            m.swap(p, c);
            det = -det;
        }
        det *= m[c][c];
        for i in c + 1..8 {
            let f = m[i][c] / m[c][c];
            for j in c..8 {
                m[i][j] -= f * m[c][j];
            }
        }
    }
    let v = value(&[row]).unwrap();
    assert!((v - det).abs() < 1e-9 * (1.0 + det.abs()), "{v} ≠ {det}");
}

// ---------------------------------------------------------------- {0,1}ⁿ

#[test]
fn counting_in_large_cubes() {
    is(&["abs(⦃0,1⦄^(12))"], 4096.0, "4096");
    is(&["abs(⦃0,1,2⦄^(30))"], 3f64.powi(30), "205891132094649");
    assert_eq!(value(&["abs(⦃0,1⦄^(1000))"]).unwrap(), 2f64.powi(1000));
    // 重なって書いた要素は 1 つ
    is(&["abs(⦃0,1,1⦄^(20))"], 1_048_576.0, "1048576");
    let ones = |n: usize, k: usize| format!("abs(⦃x∣(x∈⦃0,1⦄^({n}))∧(@sum(i,1,{n}) x_(i)={k})⦄)");
    // C(10,2)・C(12,5)・C(1000,2)
    is(&[&ones(10, 2)], 45.0, "45");
    is(&[&ones(12, 5)], 792.0, "792");
    is(&[&ones(1000, 2)], 499_500.0, "499500");
    is(&[&ones(10, 11)], 0.0, "0");
    // 番号の重み: Σ i x_i = 5 は {5}・{1,4}・{2,3} の 3 通り
    is(&["abs(⦃x∣(x∈⦃0,1⦄^(9))∧(@sum(i,1,9) i x_(i)=5)⦄)"], 3.0, "3");
}

#[test]
fn sums_over_large_cubes() {
    let over = |n: usize, f: &str| format!("@sumset(x; x∈⦃0,1⦄^({n})) ({f})");
    // Σ_x Σ_i x_i = n 2^{n−1}、Σ_x (Σ_i x_i)² = n(n+1) 2^{n−2}、Σ_x Π(1+x_i) = 3ⁿ
    is(&[&over(10, "@sum(i,1,10) x_(i)")], 5120.0, "5120");
    is(&[&over(30, "@sum(i,1,30) x_(i)")], 30.0 * 2f64.powi(29), "16106127360");
    is(&[&over(8, "(@sum(i,1,8) x_(i))^2")], 4608.0, "4608");
    is(&[&over(20, "(@sum(i,1,20) x_(i))^2")], 420.0 * 2f64.powi(18), "110100480");
    is(&[&over(20, "@prod(i,1,20) (1+x_(i))")], 3f64.powi(20), "3486784401");
    // 符号つき: Σ_x (−1)^{Σx} = 0、番号を使わない項は点の個数倍
    is(&[&over(9, "(-1)^(@sum(i,1,9) x_(i))")], 0.0, "0");
    is(&[&over(40, "3")], 3.0 * 2f64.powi(40), "3298534883328");
    // 端の違う集合・小さい次元は今までどおり
    is(&["@sumset(x; x∈⦃-1,1⦄^(9)) (x_1 x_2+1)"], 512.0, "512");
    is(&[&over(3, "x_1+x_2")], 8.0, "8");
}

// ---------------------------------------------------------------- 番号の多い集合の ∃

#[test]
fn members_of_sets_with_many_indices() {
    let s = with(&["B=⦃r/(3^a 7^b)∣r∈ℤ, a∈ℕ, b∈ℕ⦄"]);
    pairs(&s, &[("@exists(x∈B) 9x=1", "@exists(x∈B) 5x=1"), ("@exists(x∈B) x^2=1/49", "@exists(x∈B) x^2=1/25"), ("((2)/(21))∈B", "((2)/(15))∈B"), ("@forall(x∈B) x/7∈B", "@forall(x∈B) x/2∈B")]);
}

// ---------------------------------------------------------------- 主張の行（真と、数を 1 つ変えた偽）

#[test]
fn claims_about_large_inputs() {
    pairs(
        &Sets::new(),
        &[
            ("@sum(i,1,1000) @sum(j,1,1000) i j=250500250000", "@sum(i,1,1000) @sum(j,1,1000) i j=250500250001"),
            ("@sum(k,1,100000) k^2=333338333350000", "@sum(k,1,100000) k^2=333338333350001"),
            ("@sum(m,1,300) @sum(p,1,300) (m+p)^2=9504075000", "@sum(m,1,300) @sum(p,1,300) (m+p)^2=9508545000"),
            ("@det @matrixof(i,1,60;j,1,60)(max (i,j))=-60", "@det @matrixof(i,1,60;j,1,60)(max (i,j))=60"),
            ("@rank(@matrixof(i,1,50;j,1,50)(i+j))=2", "@rank(@matrixof(i,1,50;j,1,50)(i+j))=3"),
            ("abs(⦃0,1⦄^(100))=2^(100)", "abs(⦃0,1⦄^(100))=2^(99)"),
            ("abs(⦃0,1,2⦄^(30))=3^(30)", "abs(⦃0,1,2⦄^(30))=2^(30)"),
            ("abs(⦃x∣(x∈⦃0,1⦄^(10))∧(@sum(i,1,10) x_(i)=2)⦄)=45", "abs(⦃x∣(x∈⦃0,1⦄^(10))∧(@sum(i,1,10) x_(i)=2)⦄)=46"),
            ("abs(⦃x∣(x∈⦃0,1⦄^(100))∧(@sum(i,1,100) x_(i)=2)⦄)=4950", "abs(⦃x∣(x∈⦃0,1⦄^(100))∧(@sum(i,1,100) x_(i)=2)⦄)=4951"),
            ("@sumset(x; x∈⦃0,1⦄^(10)) (@sum(i,1,10) x_(i))=5120", "@sumset(x; x∈⦃0,1⦄^(10)) (@sum(i,1,10) x_(i))=5121"),
            ("@sumset(v; v∈⦃0,1⦄^(30)) (@prod(k,1,30) (1+v_(k)))=3^(30)", "@sumset(v; v∈⦃0,1⦄^(30)) (@prod(k,1,30) (1+v_(k)))=3^(29)"),
            ("@sumset(x; x∈⦃0,1⦄^(20)) ((@sum(i,1,20) x_(i))^2)=110100480", "@sumset(x; x∈⦃0,1⦄^(20)) ((@sum(i,1,20) x_(i))^2)=110100481"),
        ],
    );
}
