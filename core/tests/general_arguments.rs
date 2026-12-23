//! 一般の定義（文書 29）: 引数に関数・点・集合・関係を取る定義。答えは手計算

#[path = "common/sets.rs"]
mod sets;

use graph_core::exact_eval;
use sets::Sets;

/// 定義の行 `defs`（` ; ` 区切り）を入れた図
fn with(defs: &str) -> Sets {
    defs.split(" ; ").fold(Sets::new(), |s, d| s.def(d))
}

/// 行の数の値（厳密値の道の近似）
fn value(defs: &str, row: &str) -> f64 {
    let r = exact_eval(row, &defs.replace(" ; ", "\n"), "", &[], 0.0);
    assert!(r.status() == 1, "{row} の厳密値が出ない: {} {}", r.status(), r.reason());
    r.approx()[0]
}

#[track_caller]
fn same_value(defs: &str, row: &str, want: f64) {
    let got = value(defs, row);
    assert!((got - want).abs() < 1e-9, "{row}: {got} ≠ {want}");
    // 描く道でも読める
    with(defs).read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
}

/// 2 つの書き方が、同じ図になる
#[track_caller]
fn same(defs: &str, a: &str, b: &str) {
    with(defs).same(a, b);
}

const G: &str = "g(x)=x^(2)";

#[test]
fn functions_are_passed_to_functions() {
    let t = &format!("{G} ; T(f,x)=f(f(x))+1");
    same_value(t, "T(g,2)", 17.0);
    same(t, "y=T(g,x)", "y=x^4+1");
    same_value(&format!("{G} ; T(f,a)=f(a)+f(2a)"), "T(g,3)", 45.0);
    // 引数の無い関数の定義・組み込みの関数・関数の式
    same_value(&format!("{G} ; k(x)=x+1 ; h=g+k"), "h(2)", 7.0);
    same_value(&format!("{t} ; k(x)=x+1 ; h=g+k"), "T(h,1)", 14.0);
    same(t, "y=T( sin ,x)", "y= sin ( sin (x))+1");
    same_value(&format!("{t} ; k(x)=x+1"), "T(g∘k,1)", 26.0);
    // 式の途中・入れ子
    same_value(t, "2T(g,T(g,1))-1", 2.0 * 17.0 - 1.0);
    // 使った結果を、ふつうの定義で使う
    same_value(&format!("{t} ; p(x)=T(g,x)-1"), "p(2)", 16.0);
}

#[test]
fn operators_use_derivatives_integrals_and_sums() {
    same_value("g(x)=x^(3) ; N(f,x)=x-((f(x))/(f'(x)))", "N(g,2)", 4.0 / 3.0);
    same_value(&format!("{G} ; M(f)= @int(t,0,1)(f(t))"), "M(g)", 1.0 / 3.0);
    same_value(&format!("{G} ; M(f)= @int(t,0,1)(f(t))"), "6M(g)^(2)", 6.0 / 9.0);
    same_value(&format!("{G} ; M(f,n)= @sum(k,1,n) f(k)"), "M(g,4)", 30.0);
}

#[test]
fn bound_letters_do_not_capture_the_passed_names() {
    // 本体の Σ の文字が、渡した関数の名前と同じ
    same_value(&format!("{G} ; T(f,n)= @sum(g,1,n) f(g)"), "T(g,4)", 30.0);
    // 残る数の引数が、渡した関数の名前と同じ
    same_value(&format!("{G} ; T(f,g)=f(g)+g"), "T(g,3)", 12.0);
}

#[test]
fn general_definitions_use_each_other() {
    let d = &format!("{G} ; T(f,x)=f(f(x)) ; V(f,x)=T(f,x)+T(f,2x)");
    same_value(d, "V(g,1)", 17.0);
    // 自分を大きくしながら呼び続ける定義は、止まって理由を言う
    let e = with(&format!("{G} ; T(f,x)=T(f∘f,x)+f(x)")).error("T(g,1)");
    assert!(e.contains("呼び続けています"), "{e}");
}

#[test]
fn numbers_keep_the_old_reading() {
    // 数を渡した a(x+1) は積
    same_value("f(a,x)=a(x+1)", "f(2,3)", 8.0);
    // 同じ定義に、関数も渡せる
    same_value(&format!("{G} ; f(a,x)=a(x+1)"), "f(g,3)", 16.0);
    // 前から動いていた集合の族
    same("h(x,y)=x+2y ; L(f,c)=⦃(x,y)∣f(x,y)=c⦄", "L(h,1)", "⦃(x,y)∣x+2y=1⦄");
    same(&format!("{G} ; U(f,t)=⦃x∣f(x)>t⦄"), "U(g,1)", "⦃x∣x^2>1⦄");
}

#[test]
fn sliders_stay_arguments() {
    // 具体化した定義と行の文は、スライダーの値によらない
    let opened = |a: f64| {
        let mut rows = ["y=T(g,ax)".to_string()];
        let params = [("a".to_string(), num_complex::Complex64::new(a, 0.0))].into_iter().collect();
        let defs = graph_core::generic::open(&format!("{G}\nT(f,x)=f(f(x))+1"), &mut rows, &params).unwrap().unwrap();
        (defs, rows)
    };
    assert_eq!(opened(2.0), opened(3.0));
    let s = with(&format!("{G} ; T(f,x)=f(f(x))+1")).slider("a", 2.0);
    s.same("y=T(g,ax)", "y=(ax)^4+1");
}

#[test]
fn the_row_knows_the_names_the_user_wrote() {
    let used = |defs: &str, row: &str| {
        let mut u = with(defs).used(row).unwrap();
        u.sort();
        u.join(",")
    };
    let t = &format!("{G} ; T(f,x)=f(f(x))+1 ; M(f)= @int(t,0,1)(f(t))");
    assert_eq!(used(t, "y=T(g,x)"), "T,g");
    assert_eq!(used(t, "M(g)"), "M,g");
    // 直に入った定義も、使う行まで伝わる
    assert_eq!(used(&format!("{t} ; p(x)=x+M(g)"), "y=p(x)"), "M,g,p");
}

#[test]
fn a_general_definition_says_what_it_takes() {
    let s = with(G);
    let kind = |row: &str| s.clone().def(row).read(row).unwrap();
    let k = kind("T(f,x)=f(f(x))+1");
    assert!(k.contains("T(f, x) の定義") && k.contains("f に関数"), "{k}");
    assert!(s.clone().def("T(f,x)=f(f(x))+1").shape("T(f,x)=f(f(x))+1").is_empty());
    // 積に読める a(x+1) は、今までどおり 2 変数の関数
    assert!(!kind("p(a,x)=a(x+1)").contains("渡して"));
}
