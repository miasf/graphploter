//! 式の中の逆関数・条件で決めた写像の微分と積分と単調の文（文書 36 の RG9）。答えは手計算。

#[path = "common/sets.rs"]
mod sets;

use graph_core::eval::Params;
use sets::Sets;

/// 定義の行と、値の行の値
#[track_caller]
fn value(defs: &[&str], row: &str) -> f64 {
    let mut own = [row.to_string()];
    let _d = graph_core::generic::install(&defs.join("\n"), &mut own, &Params::new()).unwrap_or_else(|e| panic!("{defs:?} {row}: {e}"));
    graph_core::equation::eval_constant_with(&own[0], &Params::new()).unwrap_or_else(|e| panic!("{defs:?} {row}: {e}")).0
}

#[track_caller]
fn refused(defs: &[&str], row: &str, why: &str) {
    let mut own = [row.to_string()];
    let got = match graph_core::generic::install(&defs.join("\n"), &mut own, &Params::new()) {
        Err(e) => e,
        Ok(_) => {
            let s = defs.iter().fold(Sets::new(), |s, d| s.def(d));
            s.read(row).unwrap_or_else(|e| e)
        }
    };
    assert!(got.contains(why), "{defs:?} {row}: {got}");
}

const CUBE: &str = "y=g(x):⇔y^(3)+y=x";
const ROOT: &str = "y=h(x):⇔y>=0∧y^(2)=x";

#[test]
fn values() {
    let same = |defs: &[&str], row: &str, want: f64| {
        let got = value(defs, row);
        assert!((got - want).abs() <= 1e-9 * want.abs().max(1.0), "{defs:?} {row}: {got} ≠ {want}");
    };
    // 27 + 3
    same(&[CUBE], "g^(-1)(3)", 30.0);
    same(&[CUBE], "(g^(-1))'(2)", 13.0);
    same(&[CUBE], "g^(-1)(g(5))", 5.0);
    same(&[CUBE], "g'(10)", 1.0 / 13.0);
    // −g_yy g'³ の形: g'' = −6y/(3y²+1)³、y = 1 で −6/64
    same(&[CUBE], "g''(2)", -6.0 / 64.0);
    // ∫₀¹⁰ g = [y⁴·3/4 + y²/2]₀²
    same(&[CUBE], "@int(x,0,10)(g(x))", 14.0);
    same(&[ROOT], "h^(-1)(3)", 9.0);
    same(&["y=w(x):⇔y+e^(y)=x"], "w^(-1)(0)", 1.0);
    // ふつうの定義の関数
    same(&["f(x)=x^(3)+x"], "f^(-1)(10)", 2.0);
    same(&["f(x)=x^(3)+x"], "f^(-1)(2)+1", 2.0);
    same(&["f(x)=x^(3)+x"], "(f^(-1))'(2)", 0.25);
    same(&["f(x)=x^(3)+x"], "@int(x,0,2)(f^(-1)(x))", 1.25);
    same(&["f(x)=e^(x)"], "f^(-1)(2)", 2f64.ln());
    same(&["p(t)=((t)/(t+1))"], "p^(-1)(((1)/(2)))", 1.0);
    // ほかの定義の中
    same(&["f(x)=2x+1", "k(x)=f^(-1)(x)+1"], "k(5)", 3.0);
}

/// 値の無い所・1 つに決まらない所では、値を出さない
#[test]
fn nothing_is_chosen() {
    refused(&[ROOT], "h^(-1)(-3)", "値はありません");
    refused(&[ROOT], "h'(-1)", "値はありません");
    refused(&["y=k(x):⇔y^(2)=x"], "k'(4)", "1 つに決まりません");
    refused(&["y=k(x):⇔y^(2)=x"], "@int(x,0,4)(k(x))", "1 つに決まりません");
    refused(&["f(x)=x^(2)"], "f^(-1)(4)", "1 つに決まりません");
    refused(&["f(x)= sin x"], "f^(-1)(((1)/(2)))", "1 つに決まりません");
    refused(&["f(x)=e^(x)"], "f^(-1)(-1)", "値はありません");
}

#[test]
fn statements() {
    let rows: [(&str, &str, bool); 20] = [
        (CUBE, "@forall(x) g(g^(-1)(x))=x", true),
        (CUBE, "@forall(x) g^(-1)(g(x))=x", true),
        (CUBE, "@forall(x) g^(-1)(g(x))=x+1", false),
        (CUBE, "@forall(x) g(g^(-1)(x))=2x", false),
        (CUBE, "@forall(x) @forall(y) x<y⇒g(x)<g(y)", true),
        (CUBE, "@forall(x) @forall(y) x<y⇒g(x)>g(y)", false),
        (CUBE, "@forall(a) @forall(b) a>b⇒g(a)>g(b)", true),
        (CUBE, "@forall(x) @forall(y) x<y⇒g(y)>g(x)", true),
        (CUBE, "@forall(x) @forall(y) x<y⇒g(y)<=g(x)", false),
        ("y=g(x):⇔y^(3)+y=-x", "@forall(x) @forall(y) x<y⇒g(x)>g(y)", true),
        ("y=g(x):⇔y^(3)+y=-x", "@forall(x) @forall(y) x<y⇒g(x)<g(y)", false),
        ("y=g(x):⇔y+e^(y)=x", "@forall(x) @forall(y) x<y⇒g(x)<g(y)", true),
        ("y=g(x):⇔y+e^(y)=x", "@forall(x) @forall(y) x<y⇒g(x)>=g(y)", false),
        ("y=g(x):⇔y^(5)+y=x^(2)", "@forall(x) @forall(y) x<y⇒g(x)<g(y)", false),
        ("y=g(x):⇔y^(5)+y=x^(2)", "@forall(x∈[0,∞)) @forall(y∈[0,∞)) x<y⇒g(x)<=g(y)", true),
        (ROOT, "@forall(x∈[0,∞)) @forall(y∈[0,∞)) x<y⇒h(x)<h(y)", true),
        (ROOT, "@forall(x∈[0,∞)) @forall(y∈[0,∞)) x<y⇒h(x)>h(y)", false),
        ("f(x)=x^(3)+x", "@forall(x) f(f^(-1)(x))=x", true),
        ("f(x)=x^(3)+x", "@forall(x) f(f^(-1)(x))=x+1", false),
        ("f(x)=x^(3)+x", "@forall(x) f^(-1)(f(x))=x", true),
    ];
    for (def, row, v) in rows {
        let got = Sets::new().def(def).read(row).unwrap_or_else(|e| panic!("{def} {row}: {e}"));
        assert!(got.contains(if v { "（真）" } else { "（偽）" }), "{def} {row}: {got}");
    }
}

/// 前からある読み: 逆像・逆関数の曲線・逆行列
#[test]
fn older_readings_stay() {
    let s = Sets::new().def("f(x)=x^(2)").def("B=⦃1,4⦄");
    assert!(s.read("f^(-1)(B)").unwrap().contains("4 個"));
    let kind = |defs: &[&str], row: &str| defs.iter().fold(Sets::new(), |s, d| s.def(d)).read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
    assert_eq!(kind(&["f(x)=x^(3)+x"], "y=f^(-1)(x)"), kind(&["f(x)=x^(3)+x"], "f(y)=x"));
    assert_eq!(value(&["A= ⟦2,0;0,4⟧"], "@det(A^(-1))"), 0.125);
}
