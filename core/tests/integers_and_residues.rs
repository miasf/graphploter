//! 整数・剰余・多項式の環の行（nt1）。答えは手計算。正しい主張と間違った主張を対で、文字・数を替えて

#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::Plot;
use graph_core::exact_eval;
use sets::Sets;

fn page(defs: &[&str]) -> Sets {
    defs.iter().fold(Sets::new().set("line=true"), |s, d| s.def(d))
}

/// 種類の文と、図に付く注
#[track_caller]
fn told(s: &Sets, row: &str) -> String {
    let kind = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
    match s.plot(row) {
        Ok(Plot::Scene(x)) => format!("{kind} / {}", x.notes.join(" / ")),
        _ => kind,
    }
}

#[track_caller]
fn truths(s: &Sets, rows: &[(&str, bool)]) {
    for (row, v) in rows {
        let got = told(s, row);
        assert!(got.contains(if *v { "（真）" } else { "（偽）" }), "{row}: {got}");
    }
}

#[track_caller]
fn says(s: &Sets, rows: &[(&str, &str)]) {
    for (row, word) in rows {
        let got = told(s, row);
        assert!(got.contains(word), "{row}: {got} に {word} が無い");
    }
}

#[track_caller]
fn refuses(s: &Sets, rows: &[(&str, &str)]) {
    for (row, word) in rows {
        match s.read(row) {
            Err(e) => assert!(e.contains(word), "{row}: {e} に {word} が無い"),
            Ok(t) => panic!("{row} は断るはず: {t}"),
        }
    }
}

/// 値の行: 描く道の値
#[track_caller]
fn values(s: &Sets, rows: &[(&str, f64)]) {
    for (row, v) in rows {
        s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        let got = s.mesh(row).values()[5];
        assert!((got - v).abs() < 1e-9, "{row}: {got} ≠ {v}");
    }
}

/// 厳密値の道の値
#[track_caller]
fn exact(row: &str, defs: &str, want: &str) {
    let r = exact_eval(row, defs, "", &[], "", 0.0);
    assert_eq!(r.latex(), want, "{row}: {}", r.reason());
}

// ---- 連立の合同式・床 ----

#[test]
fn systems_of_congruences_and_floors() {
    let s = page(&[]);
    says(&s, &[
        ("mod((x)-(1),4)=0,mod((x)-(4),7)=0", "x ≡ 25 (mod 28)"),
        ("mod((x)-(2),3)=0,mod((x)-(3),5)=0,mod((x)-(2),7)=0", "x ≡ 23 (mod 105)"),
        // 係数のある合同式: 2x ≡ 3 (mod 5) は x ≡ 4
        ("mod((x)-(2),3)=0,mod((2x)-(3),5)=0", "x ≡ 14 (mod 15)"),
        ("floor(x)=1, floor(3x)=4", "4/3 ≤ x < 5/3"),
        ("floor(2x)=3, ceil(x)=2", "3/2 ≤ x < 2"),
        // 傾きが負: 2 ≤ −x < 3 は −3 < x ≤ −2、⌈x⌉ = −2 は −3 < x ≤ −2
        ("floor(-x)=2, ceil(x)=-2", "−3 < x ≤ −2"),
        ("floor(x)=2, ceil(x)=2", "x = 2"),
    ]);
    refuses(&s, &[
        // 1 ≤ x < 2 と 7/3 ≤ x < 8/3
        ("floor(x)=1, floor(3x)=7", "解がありません"),
        ("floor(x)=2, ceil(x)=4", "解がありません"),
        ("mod((x)-(1),4)=0,mod((x)-(2),6)=0", "解がありません"),
    ]);
    // 1 本だけなら、今までの文のまま
    assert!(!s.read("floor(x)=1, y=2").unwrap().contains('≤'));
}

#[test]
fn floors_in_sets_are_intervals() {
    let s = page(&[]);
    s.same("⦃x∣(x∈ℝ)∧(floor(x)=1, floor(3x)=4)⦄", "⦃x∣4/3<=x<5/3⦄");
    s.same("⦃t∣ceil(2t)=3⦄", "⦃t∣1<t<=3/2⦄");
    s.same("⦃x∣floor(x)=1, floor(3x)=7⦄", "∅");
}

// ---- 大きいべき・階乗・逆元 ----

#[test]
fn remainders_are_exact() {
    let s = page(&[]);
    values(&s, &[
        ("5^(90)%%11", 1.0),
        ("4^(-1)%%9", 7.0),
        // 2^10 ≡ 1 (mod 11) なので 2^1003 ≡ 2^3
        ("2^(1003)%%11", 8.0),
        // ウィルソン: 100! ≡ −1 (mod 101)
        ("100!%%101", 100.0),
        ("(12!+1)%%13", 0.0),
        // リュカ: 100 = 202₇、50 = 101₇ → C(2,1)·C(0,0)·C(2,1)
        ("nCr(100,50)%%7", 4.0),
    ]);
    values(&s.clone().slider("n", 90.0), &[("5^(n)%%11", 1.0), ("(n+10)!%%101", 100.0)]);
    truths(&s, &[
        ("mod((3^(-1))-(5),7)=0", true),
        ("mod((3^(-1))-(4),7)=0", false),
        ("mod((100!)-(-1),101)=0", true),
        ("mod((100!)-(1),101)=0", false),
        ("mod((3^(200))-(1),1000)=0", true),
    ]);
    refuses(&s, &[("4^(-1)%%6", "逆元がありません"), ("6^(-1)%%9", "最大公約数が 3")]);
}

// ---- 数論の関数 ----

#[test]
fn arithmetic_letters() {
    let s = page(&[]);
    values(&s, &[
        ("phi (20)", 8.0),
        ("mu (30)", -1.0),
        ("sigma (20)", 42.0),
        ("tau (20)", 6.0),
        ("tau (12)", 6.0),
        ("{Lambda} (9)", 3f64.ln()),
        // Σ_{d∣12} τ(d) = 1 + 2 + 2 + 3 + 4 + 6
        ("@sumset(d; d∣12) tau (d)", 18.0),
        // 1 + 2 + 2 + 3 + 2 + 4 + 2 + 4 + 3 + 4
        ("@sumset(n; n<=10) tau (n)", 27.0),
    ]);
    says(&s, &[("v_3(54)", "v₃(54) = 3"), ("v_5(54)", "v₅(54) = 0")]);
    truths(&s, &[("v_3(54)=3", true), ("v_3(54)=2", false), ("tau (12)=6", true), ("tau (12)=5", false), ("phi (20)=8", true), ("phi (20)=9", false)]);
    values(&page(&["f(n)=tau (n)"]), &[("f(12)", 6.0)]);
    // 自分で決めた行・スライダーがあれば、そちら
    values(&page(&["tau (n)=n^(2)"]), &[("tau (20)", 400.0)]);
    values(&page(&["phi (x)=x^(2)"]), &[("phi (20)", 400.0)]);
    values(&page(&[]).slider("tau", 3.0), &[("tau (20)", 60.0)]);
    exact("{Lambda} (9)", "", "\\ln 3");
}

#[test]
fn lone_fractions_are_legendre_symbols() {
    let s = page(&[]);
    // 平方数は、法 5 で 1, 4、法 7 で 1, 2, 4
    values(&s, &[("(((2)/(5)))", -1.0), ("(((2)/(7)))", 1.0), ("(((10)/(5)))", 0.0)]);
    says(&s, &[("(((2)/(5)))", "ルジャンドルの記号と読みました")]);
    truths(&s, &[("(((2)/(7)))=1", true), ("(((2)/(7)))=-1", false), ("(((-1)/(7)))=-1", true), ("(((3)/(3)))=1", true)]);
    // 分母が奇素数でない・式の中・括弧の無い分数は、分数のまま
    values(&s, &[("(((1)/(2)))", 0.5), ("(((2)/(15)))", 2.0 / 15.0), ("(((2)/(5)))+1", 1.4), ("((2)/(5))", 0.4)]);
}

/// 定義の式で書いても同じ答え
#[test]
fn definitions_give_the_same_numbers() {
    let s = page(&[]);
    values(&s, &[
        ("{count} (⦃k∣(k∈ℤ)∧(k<=20)∧(gcd (k,20)=1)⦄)", 8.0),
        ("{count} (⦃k∣(k∈ℕ)∧(k<=20, gcd (k,20)=1)⦄)", 8.0),
        ("abs( ⦃k∣1<=k<=20, gcd (k,20)=1⦄ )", 8.0),
        ("{count} (⦃d∣d∣20⦄)", 6.0),
        ("{count} (⦃m∣1<=m<=12, gcd (m,12)=1⦄)", 4.0),
        ("@sumset(d; d∣20) d", 42.0),
    ]);
    truths(&s, &[("abs( ⦃k∣1<=k<=20, gcd (k,20)=1⦄ )=8", true), ("abs( ⦃k∣1<=k<=20, gcd (k,20)=1⦄ )=9", false)]);
    says(&s, &[("⦃k∣1<=k<=9, gcd (k,9)=1⦄", "有限集合（6 個: 1, 2, 4, 5, 7, 8）"), ("⦃d∣d∣12⦄", "有限集合（6 個: 1, 2, 3, 4, 6, 12）"), ("⦃n∣n∣12, 4∣n⦄", "有限集合（2 個: 4, 12）")]);
    // 倍数の集合（前は「組 (a, b, c) は…」の誤り）
    s.member("⦃n∣4∣n⦄", &[-8.0, 0.0, 4.0], &[2.0, 3.0, 4.5]);
    // 引数の入った範囲（前は、ℕ の全部を渡る和を途中で打ち切って f(20) = 4 と答えた）
    for def in [
        "f(n)={count} (⦃k∣(k∈ℤ)∧(k<=n)∧(gcd (k,n)=1)⦄)",
        "f(n)={count} (⦃k∣(k∈ℕ)∧(k<=n, gcd (k,n)=1)⦄)",
        "f(m)={count} (⦃j∣(j∈ℤ)∧(1<=j<=m, gcd (j,m)=1)⦄)",
        "f(n)=abs( ⦃k∣(k∈ℤ)∧(1<=k<=n, gcd (k,n)=1)⦄ )",
    ] {
        values(&page(&[def]), &[("f(20)", 8.0), ("f(7)", 6.0), ("f(1)", 1.0)]);
        // 定義の行そのもの（前は「要素の数を比べられません」の誤り）
        says(&page(&[def]), &[(def, "f の定義")]);
    }
    for def in ["N(n)={count} (⦃(x,y)∣((x,y)∈ℤ×ℤ)∧(x>=0, y>=0, 2x+5y<=n)⦄)", "N(n)={count} (⦃(a,b)∣((a,b)∈ℤ×ℤ)∧(a^(2)+b^(2)=n)⦄)", "N(n)={count} (⦃d∣d∣n⦄)"] {
        says(&page(&[def]), &[(def, "N の定義")]);
    }
    values(&page(&["phi (n)={count} (⦃k∣(k∈ℤ)∧(k<=n)∧(gcd (k,n)=1)⦄)"]), &[("phi (20)", 8.0)]);
    values(&page(&["f(n)={count} (⦃d∣(d∈ℕ)∧(d∣n)⦄)"]), &[("f(20)", 6.0), ("f(13)", 2.0)]);
    values(&page(&[]).slider("n", 20.0), &[("{count} (⦃k∣(k∈ℤ)∧(k<=n)∧(gcd (k,n)=1)⦄)", 8.0)]);
    // 1 次でない端: 25 = 0 + 25 = 9 + 16 で 4 + 8 個
    values(&page(&["r(n)={count} (⦃(a,b)∣((a,b)∈ℤ×ℤ)∧(a^(2)+b^(2)=n)⦄)"]), &[("r(25)", 12.0), ("r(3)", 0.0)]);
    values(&page(&["q(n)={count} (⦃k∣(k∈ℕ)∧(k^(2)<=n)⦄)"]), &[("q(10)", 3.0), ("q(100)", 10.0)]);
    // グラフ（階段）でも。q(x) は、平方数で 1 ずつ上がる
    let s = page(&["q(n)={count} (⦃k∣(k∈ℕ)∧(k^(2)<=n)⦄)"]);
    s.read("y=q(x)").unwrap_or_else(|e| panic!("{e}"));
    let s = page(&["f(n)={count} (⦃k∣(k∈ℕ)∧(k<=n)⦄)"]);
    s.read("y=f(x)").unwrap_or_else(|e| panic!("{e}"));
    s.read("y={count} (⦃k∣(k∈ℕ)∧(k<=x)⦄)").unwrap_or_else(|e| panic!("{e}"));
    // 端の無い数え上げは、途中までの数を答えない
    refuses(&page(&["w(n)={count} (⦃k∣(k∈ℕ)∧(gcd (k,n)=1)⦄)"]), &[("w(6)", "")]);
}

#[test]
fn sums_over_divisors_take_the_argument() {
    let s = page(&["s(n)=@sumset(d; d∣n) d^(2)"]);
    values(&s, &[("s(10)", 130.0), ("s(1)", 1.0)]);
    truths(&s, &[("s(10)=130", true), ("s(10)=131", false)]);
    values(&page(&["h(n,k)=@sumset(d; d∣n) d^(k)"]), &[("h(10,2)", 130.0), ("h(6,0)", 4.0)]);
}

// ---- 格子の点 ----

#[test]
fn lattice_points_of_a_polygon() {
    let s = page(&[]);
    // y = 0,…,4 で x は 0〜10, 7, 5, 2, 0 → 11 + 8 + 6 + 3 + 1
    let t = "⦃(x,y)∣((x,y)∈ℤ×ℤ)∧(x>=0, y>=0, 2x+5y<=20)⦄";
    values(&s, &[
        (&format!("abs( {t} )"), 29.0),
        (&format!("{{count}} ({t})"), 29.0),
        ("{count} (⦃(a,b)∣((a,b)∈ℤ×ℤ)∧(a>0, b>0, 3a+4b<24)⦄)", 17.0),
        // x + 2y + 3z ≤ 12: z = 0,…,4 で 残り 12, 9, 6, 3, 0 → 49 + 30 + 16 + 6 + 1
        ("{count} (⦃(x,y,z)∣((x,y,z)∈ℤ×ℤ×ℤ)∧(x>=0, y>=0, z>=0, x+2y+3z<=12)⦄)", 102.0),
        // C(23, 3)
        ("{count} (⦃(x,y,z)∣((x,y,z)∈ℤ×ℤ×ℤ)∧(x>=0, y>=0, z>=0, x+y+z<=20)⦄)", 1771.0),
        // 並べきれない数も、端の差で: Σ_{y=0}^{400} (⌊(2000 − 5y)/2⌋ + 1) = 401,000 − 200,500 − 100 + 401
        ("{count} (⦃(x,y)∣((x,y)∈ℤ×ℤ)∧(x>=0, y>=0, 2x+5y<=2000)⦄)", 200_801.0),
    ]);
    truths(&s, &[(&format!("abs( {t} )=29"), true), (&format!("abs( {t} )=30"), false)]);
    says(&s, &[(t, "有限集合（29 個")]);
    // 引数・スライダーの入った端
    values(&page(&["N(n)={count} (⦃(x,y)∣((x,y)∈ℤ×ℤ)∧(x>=0, y>=0, 2x+5y<=n)⦄)"]), &[("N(20)", 29.0), ("N(4)", 3.0), ("N(0)", 1.0)]);
    values(&page(&[]).slider("N", 20.0), &[("abs( ⦃(x,y)∣((x,y)∈ℤ×ℤ)∧(x>=0, y>=0, 2x+5y<=N)⦄ )", 29.0)]);
    // 片側だけなら、有限個と言わない
    says(&s, &[("abs( ⦃(x,y)∣((x,y)∈ℤ×ℤ)∧(x>=0, 2x+5y<=20)⦄ )", "∞")]);
}

// ---- 判別式・終結式 ----

#[test]
fn discriminants_and_resultants() {
    let s = page(&[]);
    says(&s, &[
        ("{disc} (x^(3)+ax+b)", "−4a³ − 27b²"),
        ("{disc} (ax^(2)+bx+c)", "b² − 4ac"),
        ("{Disc} (t^(2)+pt+q)", "p² − 4q"),
        ("{disc}_(x)(x^(2)+ax+b)", "a² − 4b"),
        ("@resultant(x^(2)-2;x-a)", "a² − 2"),
        ("@resultant(x-a;x-b)", "a − b"),
    ]);
    truths(&s, &[
        ("{disc} (ax^(2)+bx+c)=b^(2)-4ac", true),
        ("{disc} (ax^(2)+bx+c)=b^(2)+4ac", false),
        ("{disc} (x^(3)+ax+b)=-4a^(3)-27b^(2)", true),
        ("{disc} (x^(3)+ax+b)=4a^(3)+27b^(2)", false),
        ("@resultant(x^(2)-2;x-a)=a^(2)-2", true),
        ("@resultant(x-a;x-b)=b-a", false),
        ("{disc} (2x^(2)+3x-1)=17", true),
        // 主の文字を 2 つ目（終結式は 3 つ目）に書く形
        ("{disc} (ax^(2)+bx+c,x)=b^(2)-4ac", true),
        ("{disc} (ax^(2)+bx+c,x)=b^(2)+4ac", false),
        ("@resultant(x^(2)-1;x-a;x)=a^(2)-1", true),
        ("@resultant(x^(2)-1;x-a;x)=a^(2)+1", false),
        // 係数が座標の文字でも、展開して同じなら恒等式
        ("{disc}_(z)(xz^(2)+yz+1)=y^(2)-4x", true),
    ]);
    values(&s, &[
        ("{disc} (x^(2)-3x+1)", 5.0),
        ("{Disc} (x^(3)-x)", 4.0),
        ("@resultant(x^(2)+1;x^(2)-1)", 4.0),
        // 共通の根 1
        ("@resultant(x^(2)-1;x^(3)-1)", 0.0),
    ]);
    says(&s, &[("{disc} (x^(3)+ax+b)=0", "いつでも成り立つ式ではありません"), ("{disc} (t^(3)+xt+y)=0", "陰関数")]);
    // 係数に値があれば、数
    values(&page(&[]).slider("a", -1.0).slider("b", 0.0), &[("{disc} (x^(3)+ax+b)", 4.0)]);
    values(&page(&["D(a,b)={disc} (x^(2)+ax+b)"]), &[("D(5,6)", 1.0)]);
    values(&page(&["f(x)=x^(2)-2", "g(t)=t-3"]), &[("@resultant(f;g)", 7.0), ("{disc} (f(x))", 8.0)]);
    // disc(f) は、今までどおり不連続点の集合。留数もそのまま
    says(&page(&["f(x)=x^(3)-2x+5"]), &[("{disc} (f)", "不連続点の集合")]);
    values(&s, &[("(@res(z,0) (((1)/(z))))", 1.0)]);
    refuses(&s, &[("{disc} (sin(x))", "多項式ではありません"), ("{disc} (ab+c)", "どの文字の多項式か")]);
}

// ---- 有限体 ----

#[test]
fn elements_of_finite_fields() {
    let s = page(&["K={vec_F}_3 @gauss(x) /(x^(2)+1)"]);
    says(&s, &[
        // 3⁻¹ = 5（前は 5·1 を「51」と書いた）
        ("3^(-1)∈ {vec_F}_7", "3⁻¹ = 5"),
        ("3^(-1) in {vec_F}_7", "値 5"),
        // (x + 1)(x + 2) = x² + 3x + 2 = −1 + 2 = 1
        ("(x+1)^(-1)∈K", "[x + 2]"),
        ("(x+1)^(-1) in K", "値 [x + 2]"),
        ("2x+1∈ {vec_F}_3 @gauss(x) /(x^(2)+1)", "（真）"),
        // 𝔽₅ では x² + 1 = (x + 2)(x + 3)。逆元の無い元は 0 と、2 つの因数の倍数 4 + 4 個
        ("{vec_F}_5 @gauss(x) /(x^(2)+1)", "逆元の無い元は、0 のほかに 8 個"),
        ("{vec_F}_5 @gauss(x) /(x^(2)+1)", "体ではない"),
    ]);
    assert!(!told(&s, "3^(-1)∈ {vec_F}_7").contains("51"));
    // 逆元の一覧と、演算の表
    says(&s, &[
        ("{vec_F}_7", "逆元: 1⁻¹ = 1、2⁻¹ = 4、3⁻¹ = 5、4⁻¹ = 2、5⁻¹ = 3、6⁻¹ = 6"),
        ("{vec_F}_3 @gauss(x) /(x^(2)+1)", "[x + 1]⁻¹ = [x + 2]"),
        ("{table} ({vec_F}_7)", "足し算と掛け算の表"),
        ("{table} (K)", "元 9 個の体"),
        ("{table} (ℤ/6ℤ)", "体ではない"),
    ]);
    let Ok(Plot::Scene(t)) = s.plot("{table} ({vec_F}_7)") else { panic!("表が図でない") };
    let cells = t.cells.expect("マス目");
    // 横に 2 つの表（8 列・間 1 列・8 列）。掛け算の表の 3 の行・5 の列は 15 = 1
    assert_eq!((cells.raster.w, cells.raster.h), (17, 8));
    assert_eq!(cells.texts[(8 - 1 - 4) * 17 + 9 + 6], "1");
    assert_eq!(cells.texts[(8 - 1 - 4) * 17 + 6], "1");
    truths(&s, &[("(x+1)(x+2)=1 in K", true), ("(x+1)(x+2)=x in K", false)]);
    refuses(&page(&["R={vec_F}_5 @gauss(x) /(x^(2)+1)"]), &[("(x+2)^(-1) in R", "単元でない"), ("(x+2)^(-1)∈R", "単元でない")]);
}

#[test]
fn polynomials_over_finite_fields() {
    let s = page(&[]);
    truths(&s, &[
        ("(x^(5)+2x^(2))'=4x in {vec_F}_5 @gauss(x)", true),
        ("(x^(5)+2x^(2))'=5x^(4)+4x in {vec_F}_5 @gauss(x)", true),
        ("(x^(5)+2x^(2))'=2x in {vec_F}_5 @gauss(x)", false),
        ("@diff(x) (x^(5)+2x^(2))=4x in {vec_F}_5 @gauss(x)", true),
        ("(x^(5)+2x^(2))'=4x∈ {vec_F}_5 @gauss(x)", true),
        ("(x^(5)+2x^(2))'=4x ( {vec_F}_5 @gauss(x) )", true),
        // 1 年生の夢
        ("(x+1)^(5)=x^(5)+1 in {vec_F}_5 @gauss(x)", true),
        ("(x+1)^(5)=x^(5)+x+1 in {vec_F}_5 @gauss(x)", false),
        ("(t+1)^(3)=t^(3)+1 in {vec_F}_3 @gauss(t)", true),
        ("(t+1)^(3)=t^(3)+1 in {vec_F}_7 @gauss(t)", false),
        ("x^(2)+1=(x+2)(x+3) in {vec_F}_5 @gauss(x)", true),
        // どの元でも値は同じでも、違う多項式
        ("x^(5)=x in {vec_F}_5 @gauss(x)", false),
        ("gcd (x^(2)-1,x^(3)-1)=x-1 in {vec_F}_5 @gauss(x)", true),
    ]);
    says(&s, &[
        ("(x^(5)+2x^(2))' in {vec_F}_5 @gauss(x)", "値 4x"),
        ("(x+1)(x+2) in {vec_F}_5 @gauss(x)", "x² + 3x + 2"),
        ("x^(5)=x in {vec_F}_5 @gauss(x)", "値は同じ"),
        ("x^(2)+2 in {vec_F}_5 @gauss(x)", "既約"),
    ]);
    refuses(&s, &[("(x+1)^(-1) in {vec_F}_5 @gauss(x)", "単元でない"), ("(x^(2)+1)/x in {vec_F}_5 @gauss(x)", "割り切れない")]);
    // 名前を付けて
    for def in ["f=x^(5)+2x^(2) in {vec_F}_5 @gauss(x)", "f(x)=x^(5)+2x^(2)∈ {vec_F}_5 @gauss(x)"] {
        let s = page(&[def]);
        says(&s, &[(def, "x⁵ + 2x²"), ("f'", "値 4x"), ("f'(x)", "値 4x"), ("f(2)", "値 0")]);
        truths(&s, &[("f'=4x", true), ("f'=x", false)]);
    }
}

// ---- 同値類・推移閉包 ----

#[test]
fn classes_and_closures() {
    let s = page(&["x∼y⇔mod((x)-(y),4)=0"]);
    says(&s, &[("⦃1,2,3,4,5,6,7,8⦄/(∼)", "{1, 5}・{2, 6}・{3, 7}・{4, 8}")]);
    let s = page(&["R=(⦃(1,2),(2,3),(3,4)⦄)"]);
    says(&s, &[
        ("R^(+)", "R に足した組 3 個: (1, 3)、(1, 4)、(2, 4)"),
        ("R^(∗)", "R に足した組 7 個"),
        // 定義の式
        ("@bigcup(n; 1<=n<=∞) R^(n)", "R に足した組 3 個"),
    ]);
    truths(&s, &[
        ("R^(+)=⦃(1,2),(2,3),(3,4),(1,3),(2,4),(1,4)⦄", true),
        ("R^(+)=⦃(1,2),(2,3),(3,4),(1,3),(2,4)⦄", false),
        ("(1,4)∈R^(+)", true),
        ("(4,1)∈R^(+)", false),
        ("@bigcup(k; k>=1) R^(k)=R^(+)", true),
    ]);
    says(&page(&["S=(⦃(1,2),(2,3),(1,3)⦄)"]), &[("S^(+)", "足した組は無い")]);
}
