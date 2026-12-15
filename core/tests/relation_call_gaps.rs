//! 写像を順序対の集合で書いたもの（文書 13 の RL2・RL9）でまだ使えない形。直したら ignore を外す

use graph_core::equation::eval_constant;
use graph_core::eval::Params;
use graph_core::expand::{install, Defs};

/// #290: 関数の定義の中で、集合で書いた写像を呼ぶ（h(x) = f(x) + 1）と「集合 f は式の中では使えません」になる。
/// 行に直接書いた f(f(1)) は使える
#[test]
#[ignore = "#290: 関数の定義の中の f(x)（f は集合の写像）が誤りになる"]
fn set_map_called_inside_function_definition() {
    let defs = "f= ⦃(x,y)∣y=x^(3)+x⦄\nh(x)=f(x)+1";
    let params = Params::new();
    let _d = install(Defs::parse(defs, &params));
    // f(1) = 2 なので h(1) = 3
    let v = eval_constant("h(1)").unwrap_or_else(|e| panic!("h(1): {e}"));
    assert!((v - 3.0).abs() < 1e-12, "h(1) = {v}");
}
