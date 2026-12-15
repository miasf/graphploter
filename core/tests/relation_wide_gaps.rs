//! 関係の判定（文書 13 の RL5）の範囲の外の探しでまだ見落とす形。直したら ignore を外す

use graph_core::eval::Params;
use graph_core::expand::{install, Defs};
use graph_core::relation::{self, judge::{self, Grade, EACH_HAS}};

/// #288: 範囲の外の探し（`wide`）は範囲の上端から範囲の長さ 1 つ分離れた点から始まるので、範囲のすぐ外を飛ばす。
/// x ≤ y ≤ x + 1 は各 x に y があるのに、範囲の端の近くの x で「y が見つからない」と言う
#[test]
#[ignore = "#288: x≤y≤x+1 で各 x に y が見つからないと言う"]
fn band_relation_has_partners_near_the_edge() {
    let defs = "R= ⦃(x,y)∣((x,y)∈ℝ×ℝ)∧(x<=y)∧(y<=x+1)⦄";
    let params = Params::new();
    let _d = install(Defs::parse(defs, &params));
    let r = relation::of("R").expect("R が関係にならない");
    // 画面 1400×860 の既定の範囲くらい
    let rep = judge::judge_within(&r, &params, [-16.3, 16.3, -10.0, 10.0], 1e6);
    let v = &rep.verdicts[EACH_HAS];
    assert_ne!(v.grade, Grade::NotFound, "各 x に y: {v:?}");
    assert_ne!(v.grade, Grade::Refuted, "各 x に y: {v:?}");
}
