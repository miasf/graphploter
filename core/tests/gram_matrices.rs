//! 成分が積分の行列（グラム行列 $G_{ij}=\int f_if_j$）: 段・折れ目のある関数は区間に割って正確に、大きさは 6 を超えても、同じ成分は 1 回だけ。
//! 答えは手計算と、分数だけの別の計算（Python の Fraction）

#[path = "common/sets.rs"]
mod sets;

use graph_core::exact_eval;
use sets::Sets;

fn with(defs: &str, n: f64) -> Sets {
    defs.split(" ; ").fold(Sets::new(), |s, d| s.def(d)).slider("n", n)
}

fn exact(defs: &str, row: &str, n: f64) -> Result<String, String> {
    let r = exact_eval(row, &defs.replace(" ; ", "\n"), "n", &[n, 0.0], "", 0.0);
    if r.status() == 1 { Ok(r.latex()) } else { Err(r.reason()) }
}

/// 符号の関数 r_j（j 番目は 2ʲ 個の区間で ±1）は、互いに直交して長さ 1
const SIGNS: &str = "r_(j)(t)= @cases((-1)^(floor(2^(j)t)),0<=t<1, 1<=j<=n) ; G_(ij)= @lebint([0,1); {dx}; t)(r_(i)(t)r_(j)(t))";

#[test]
fn sign_functions_are_orthonormal_at_any_size() {
    for n in [4.0, 6.0, 7.0, 10.0] {
        assert_eq!(exact(SIGNS, "@det G", n).as_deref(), Ok("1"), "n = {n}");
        let kind = with(SIGNS, n).read("@det G").unwrap();
        assert!(kind.contains("det = 1（"), "n = {n}: {kind}");
        let kind = with(SIGNS, n).read("G").unwrap();
        assert!(kind.contains(&format!("{n}×{n} の行列")) || n < 4.0, "n = {n}: {kind}");
    }
    // 区間が 2³² 個になる番号でも
    assert_eq!(exact(SIGNS, "@det G", 32.0).as_deref(), Ok("1"));
    assert_eq!(exact(SIGNS, "G_(31,32)", 32.0).as_deref(), Ok("0"));
    let whole = exact(SIGNS, "G", 7.0).unwrap();
    let rows: Vec<Vec<&str>> = whole.trim_start_matches("\\begin{pmatrix}").trim_end_matches("\\end{pmatrix}").split("\\\\").map(|r| r.split('&').map(str::trim).collect()).collect();
    assert_eq!(rows.len(), 7, "{whole}");
    for (i, r) in rows.iter().enumerate() {
        for (j, v) in r.iter().enumerate() {
            assert_eq!(*v, if i == j { "1" } else { "0" }, "({i}, {j})");
        }
    }
    // 成分 1 つ。範囲の外の番号には値が無い
    assert_eq!(exact(SIGNS, "G_(3,3)", 8.0).as_deref(), Ok("1"));
    assert_eq!(exact(SIGNS, "G_(2,7)", 8.0).as_deref(), Ok("0"));
    let said = with(SIGNS, 8.0).error("G_(9,9)");
    assert!(said.contains("範囲の外"), "{said}");
}

/// 名前・文字・区間・関数を変えても同じ
#[test]
fn other_names_and_functions() {
    // 長さ 3 の区間で、∫₀³ = 3 が対角に並ぶ
    let k = "s_(k)(x)= @cases( sign (1-2 mod( floor(2^(k)x),2)),0<=x<3, 1<=k<=n) ; K_(pq)= @int(x,0,3)(s_(p)(x)s_(q)(x))";
    assert_eq!(exact(k, "@det K", 7.0).as_deref(), Ok("2187"));
    assert_eq!(exact(k, "K_(4,4)", 7.0).as_deref(), Ok("3"));
    // 折れ線の関数 max(x−i/n, 0): ∫ (x−1/7)² = (6/7)³/3 = 72/343
    let h = "h_(ij)= @int(x,0,1)(max (x-((i)/(n)),0) max (x-((j)/(n)),0)) , 1<=i<=n, 1<=j<=n";
    assert_eq!(exact(h, "h_(1,1)", 7.0).as_deref(), Ok("\\frac{72}{343}"));
    assert_eq!(exact(h, "h_(7,2)", 7.0).as_deref(), Ok("0"));
    // 段の数が n で決まる族
    let c = "c_(ij)= @int(x,0,1)( floor(i x) floor(j x)) , 1<=i<=n, 1<=j<=n";
    // ∫⌊2x⌋⌊3x⌋ = ∫_{1/2}^{2/3} 1 + ∫_{2/3}^1 2 = 5/6
    assert_eq!(exact(c, "c_(2,3)", 8.0).as_deref(), Ok("\\frac{5}{6}"));
    assert_eq!(exact(c, "c_(3,2)", 8.0).as_deref(), Ok("\\frac{5}{6}"));
}

/// 滑らかな関数の行列 ∫xⁱ⁺ʲ = 1/(i+j+1)。小さい行列（大きさ 6 まで）と、大きい行列で同じ道
#[test]
fn smooth_functions() {
    let h = "H_(ij)= @int(x,0,1)(x^(i+j)) , 1<=i<=n, 1<=j<=n";
    for (n, want) in [(3.0, "378000"), (7.0, "5708700736339601341845504000000"), (8.0, "12701009683686045652926579789004800000000")] {
        assert_eq!(exact(h, "@det H", n), Ok(format!("\\frac{{1}}{{{want}}}")), "n = {n}");
    }
    assert_eq!(exact(h, "H_(3,5)", 8.0).as_deref(), Ok("\\frac{1}{9}"));
}

/// 区切りが無理数の段・行列にならない族は、今までどおり
#[test]
fn rows_that_stay_as_they_were() {
    // ⌊x²⌋ の段は √2・√3 にある: ∫₀² = 5 − √2 − √3
    let kind = Sets::new().read("@int(x,0,2)(floor(x^(2)))").unwrap();
    assert!(kind.contains("不連続点は 4 個"), "{kind}");
    // 範囲の分からない族は、名前だけでは使えない
    let said = Sets::new().def("a_(pq)=2p+q").error("@det a");
    assert!(said.contains("番号 2 個の族"), "{said}");
    // 番号の範囲が互いに関わる族は、長方形の行列でない
    let said = with("b_(ij)=i+j,1<=i<j<=n", 8.0).error("@det b");
    assert!(said.contains("範囲の外"), "{said}");
    // 1 つずつの値は、行列にならなくても使える
    assert_eq!(exact("b_(ij)=i+j,1<=i<j<=n", "b_(2,5)", 8.0).as_deref(), Ok("7"));
    // 漸化の族
    let p = "u_(ij)=1,i=0,0<=j<=9 ; u_(ij)=u_(i-1,j)+1,1<=i<=9,0<=j<=9";
    assert!(with(p, 1.0).read("u_(3,2)").is_ok());
}

/// 厳密値: スライダーと同じ名前の引数・式で書いたスライダー・小数で書いた式
#[test]
fn letters_inside_the_integral() {
    let defs = "F(a)= @int(x,0,1)(floor(a x))";
    let at = |row: &str, a: f64| {
        let r = exact_eval(row, defs, "a", &[a, 0.0], "", 0.0);
        if r.status() == 1 { Ok(r.latex()) } else { Err(r.reason()) }
    };
    // 引数 3 の値は 0·1/3 + 1·1/3 + 2·1/3 = 1。スライダー a = 5 の値（2）ではない
    assert!(at("F(3)", 5.0).is_err() || at("F(3)", 5.0).as_deref() == Ok("1"), "{:?}", at("F(3)", 5.0));
    assert_eq!(at("@int(x,0,1)(floor(a x))", 5.0).as_deref(), Ok("2"));
    assert_eq!(at("@int(x,0,1)(abs(x-0.3))", 5.0).as_deref(), Ok("0.29"));
    assert_eq!(at("@int(x,0,1)(abs(x-3/10))", 5.0).as_deref(), Ok("\\frac{29}{100}"));
}
