//! 有限集合（文書 13 の FN0）でまだ使えない形。直したら ignore を外す

use graph_core::equation::compile;
use graph_core::eval::Params;
use graph_core::expand::{install, Defs};

/// #289: 波括弧の並びの中の名前の点（`\{P\}`、P = (1, 2)）を、所属で組に開いていない
#[test]
fn named_point_in_finite_set() {
    let defs = "P=(1,2)";
    let params = Params::new();
    let _d = install(Defs::parse(defs, &params));
    // 名前の点を書いた組と同じに読む（成り立つ・成り立たない・点 1 つの有限集合）
    for (named, written) in [("(1,2)∈⦃P⦄", "(1,2)∈⦃(1,2)⦄"), ("(1,3)∈⦃P⦄", "(1,3)∈⦃(1,2)⦄"), ("⦃P⦄", "⦃(1,2)⦄")] {
        let a = compile(named).unwrap_or_else(|e| panic!("{named}: {e}"));
        let b = compile(written).unwrap_or_else(|e| panic!("{written}: {e}"));
        assert_eq!(a.kind_label(), b.kind_label(), "{named} と {written}");
    }
}
