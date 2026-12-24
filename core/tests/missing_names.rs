//! 決めていない名前の全部（BF23。画面の「a, b のスライダーを追加」）: 誤り「変数 'a' はここでは使えません」の式で、
//! コンパイルが止まった名前のほかに、同じ式で決めていない名前も返す（`graph_core::missing_names`）

use graph_core::eval::Params;
use num_complex::Complex64 as C;

/// 式の誤りと、その最初の名前から聞いた決めていない名前の全部
fn missing(src: &str, defs: &str) -> (String, Vec<String>) {
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &Default::default()));
    let err = graph_core::equation::compile(src).err().unwrap_or_default();
    let first = err.strip_prefix("変数 '").and_then(|r| r.split_once('\'')).map(|(n, _)| n.to_string());
    let names = first.map(|f| graph_core::missing_names(&f).split(',').map(str::to_string).collect()).unwrap_or_default();
    (err, names)
}

#[test]
fn all_undefined_names_of_a_row() {
    for (src, want) in [
        ("z = a x + b y", &["a", "b"][..]),
        ("y = a x + b", &["a", "b"]),
        ("z = abc x", &["a", "b", "c"]),
        ("z = {alpha} x + c_1", &["alpha", "c1"]),
        ("x^2 + y^2 = r^2 + q", &["r", "q"]),
        // 1 つだけなら 1 つ
        ("z = a x^2", &["a"]),
    ] {
        let (err, names) = missing(src, "");
        assert!(err.starts_with(&format!("変数 '{}' はここでは使えません", want[0])), "{src}: {err}");
        assert_eq!(names, want, "{src}");
    }
}

#[test]
fn bound_and_defined_names_are_not_missing() {
    // Σ の添字・積分の変数は束縛された名前、定義した関数・パラメータは決めた名前
    for (src, defs, want) in [
        ("y = @sum(k, 1, 5) x^k / c + d", "", &["c", "d"][..]),
        // Σ の上限は展開の前に上限だけを計算するが、行の全体から中身の名前も集める（前は n を足すと次に c が出た）
        ("y = @sum(k, 1, n) x^k / c", "", &["n", "c"]),
        ("y = @int(t, 0, a) t x", "", &["a"]),
        ("z = f(x) + a + b", "f(x) = x^2", &["a", "b"]),
    ] {
        let (err, names) = missing(src, defs);
        assert!(err.starts_with(&format!("変数 '{}' はここでは使えません", want[0])), "{src}: {err}");
        assert_eq!(names, want, "{src}");
    }
}

#[test]
fn range_fields_report_all_names() {
    // 範囲・刻みの欄（パラメータを使ってよい式）: 決めたパラメータは除く
    let params: Params = [("b".to_string(), C::new(1.0, 0.0))].into_iter().collect();
    let err = graph_core::equation::eval_constant_with("a + b + c", &params).unwrap_err();
    assert!(err.starts_with("変数 'a' はここでは使えません"), "{err}");
    assert_eq!(graph_core::missing_names("a"), "a,c");
}

#[test]
fn unknown_first_name_is_returned_alone() {
    // 覚えていない名前（コンパイルの外の誤り）は、その名前だけ
    assert_eq!(graph_core::missing_names("zz9"), "zz9");
}

/// 行の誤り（`equation::compile_with`。パラメータ `list`）
fn row_error(src: &str, defs: &str, list: &[(&str, f64)]) -> String {
    let p: Params = list.iter().map(|(n, v)| (n.to_string(), C::new(*v, 0.0))).collect();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(defs, &p));
    graph_core::equation::compile_with(src, &p, &graph_core::equation::Space::standard()).err().unwrap_or_default()
}

#[test]
fn fields_that_took_parameters_keep_the_name_error() {
    // 前は「数とスライダーだけで書いてください」などの文になり、ボタンが出なかった所（パラメータを使ってよい欄）
    let e = row_error("@newton(f, n, q)", "f(z) = z^3 - 1", &[]);
    assert!(e.starts_with("変数 'n' はここでは使えません"), "{e}");
    let e = row_error("@newton(f, 50, q + r)", "f(z) = z^3 - 1", &[]);
    assert!(e.starts_with("変数 'q' はここでは使えません"), "{e}");
    assert_eq!(graph_core::missing_names("q"), "q,r");
    // 座標はスライダーにできないので、今までの文のまま
    let e = row_error("@newton(f, 50, x)", "f(z) = z^3 - 1", &[]);
    assert!(e.contains("緩和係数 a は、数とスライダーだけで書いてください"), "{e}");
    // 点の欄（点を調べる）・半径 ε・測地線の欄
    let e = graph_core::equation::eval_point_with("(a, b + 1)", &Params::new()).unwrap_err();
    assert!(e.starts_with("変数 'a' はここでは使えません"), "{e}");
    assert_eq!(graph_core::missing_names("a"), "a,b");
    let e = graph_core::equation::eval_values_with("2 s", &Params::new()).unwrap_err();
    assert!(e.starts_with("変数 's' はここでは使えません"), "{e}");
}

#[test]
fn value_definitions_report_undefined_names() {
    // 描かない値の定義の行（前は誤りを出さず「p の定義」だけだった）
    let e = row_error("p = (a, 1)", "p = (a, 1)", &[]);
    assert!(e.starts_with("変数 'a' はここでは使えません"), "{e}");
    let e = row_error("q = (a y, b x)", "q = (a y, b x)", &[]);
    assert!(e.starts_with("変数 'a' はここでは使えません"), "{e}");
    assert_eq!(graph_core::missing_names("a"), "a,b");
    // 決めた名前・座標・媒介変数だけなら今までどおり（誤りなし）
    for (src, list) in [("p = (a, 1)", &[("a", 2.0)][..]), ("F = (y, x)", &[]), ("c = (cos(t), sin(t))", &[]), ("m = 3", &[])] {
        assert_eq!(row_error(src, src, list), "", "{src}");
    }
}

#[test]
fn sequences_report_the_first_term_and_the_rest() {
    // 漸化式の初項 a_1 と右辺の d を 1 回で（前は a1 だけで、a1 を足すと次に d が出た）。添字 n・数列の名前 a は数えない
    let e = row_error("a_(n) = a_(n-1) + d", "a_(n) = a_(n-1) + d", &[]);
    assert!(e.starts_with("変数 'a1' はここでは使えません"), "{e}");
    assert_eq!(graph_core::missing_names("a1"), "a1,d");
    // 両方を決めれば誤りなし
    assert_eq!(row_error("a_(n) = a_(n-1) + d", "a_(n) = a_(n-1) + d", &[("a1", 1.0), ("d", 2.0)]), "");
    // 媒介変数・角度の行は、t・θ・r を数えない
    let e = row_error("(cos(q t), sin(t))", "", &[]);
    assert!(e.starts_with("変数 'q' はここでは使えません"), "{e}");
    assert_eq!(graph_core::missing_names("q"), "q");
}

/// 範囲の集合の式で決めていない名前も、名前の誤りにする（画面はスライダーが届くまで待つ。前は「変数 x, y とパラメータだけの式で…」が
/// 赤く残り、サンプルを開いた直後に誤りに見えた）。座標の文字の使い間違いは、今までの文のまま
#[test]
fn regions_of_boundary_integrals_name_the_undefined_letter() {
    let (disc, half, mix) = ("D= ⦃(x,y)∣x^(2)+y^(2)<=a⦄", "S= ⦃(x,y,z)∣x^(2)+y^(2)+z^(2)=b,z>=0⦄", "D= ⦃(x,y)∣x^(2)+y^(2)<=z⦄");
    for (src, defs, want) in [
        ("@intset((x,y),(x,y)∈∂(D); {vec},{d_r})((-y,x))", disc, "a"),
        ("@intset((x,y),(x,y)∈∂(D); {d_z})(conj(z)) = @intset((x,y),(x,y)∈D; {form})(d conj(z) ∧dz)", disc, "a"),
        ("@intset((x,y,z),(x,y,z)∈∂(S); {vec},{d_r})((-y,x,0))", half, "b"),
    ] {
        let err = row_error(src, defs, &[]);
        assert!(err.starts_with(&format!("変数 '{want}' はここでは使えません")), "{src}: {err}");
    }
    let err = row_error("@intset((x,y),(x,y)∈∂(D); {vec},{d_r})((-y,x))", mix, &[]);
    assert!(!err.contains("はここでは使えません") && !err.is_empty(), "{err}");
}
