//! 有限集合の関係（文書 13 の FN0）でまだ判定できない形。直したら ignore を外す

use graph_core::eval::Params;
use graph_core::expand::{install, Defs};
use graph_core::relation::{self, judge::{self, Grade, ANTISYMMETRIC, REFLEXIVE, TRANSITIVE}};

/// #287: 要素が 128 個を超える台の関係は RL5 の標本に回るが、台の所属を選言標準形にすると
/// かたまりが 16 個を超えて、全部の性質が「判定できない」になる
#[test]
#[ignore = "#287: 129 個以上の有限の台の関係が全部「判定できない」"]
fn large_finite_carrier_is_sampled() {
    let list = (1..=129).map(|k| k.to_string()).collect::<Vec<_>>().join(",");
    let defs = format!("A=⦃{list}⦄\nR= ⦃(a,b)∣((a,b)∈A×A)∧(a<=b)⦄");
    let params = Params::new();
    let _d = install(Defs::parse(&defs, &params));
    let r = relation::of("R").expect("R が関係にならない");
    let rep = judge::judge_within(&r, &params, [-5.0, 5.0, -5.0, 5.0], 1e6);
    // 標本でも、反射・反対称・推移は「判定できない」以外（反例なし か 証明つき）になってほしい
    for k in [REFLEXIVE, ANTISYMMETRIC, TRANSITIVE] {
        assert_ne!(rep.verdicts[k].grade, Grade::Unknown, "性質 {k}: {:?}", rep.verdicts[k]);
    }
}
