//! 有限集合（文書 13 の FN0）でまだ使えない形。直したら ignore を外す

use graph_core::equation::compile;
use graph_core::eval::Params;
use graph_core::expand::{install, Defs};

/// #289: 波括弧の並びの中の名前の点（`\{P\}`、P = (1, 2)）を、所属で組に開いていない
#[test]
#[ignore = "#289: (1,2)∈{P} が成分の数の誤りになる"]
fn named_point_in_finite_set() {
    let defs = "P=(1,2)";
    let params = Params::new();
    let _d = install(Defs::parse(defs, &params));
    for src in ["(1,2)∈⦃P⦄", "(1,3)∈⦃P⦄"] {
        if let Err(e) = compile(src) {
            panic!("{src}: {e}");
        }
    }
}
