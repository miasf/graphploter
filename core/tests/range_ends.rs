//! 範囲の端・場合分けの境目での導関数を、枝の式のまま決める（数値の極限では「決められない」までしか言えない）。
//! 点の関数 γ(t) = (x(t), y(t)) も成分ごとに。折れ目・飛びでは存在しない

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn answer(def: &str, row: &str) -> String {
    Sets::new().slider("a", 0.3).def(def).set("line=true").read(row).unwrap_or_else(|e| format!("断り {e}"))
}

fn check(def: &str, yes: &[&str], no: &[&str], none: &[&str]) {
    for (rows, head) in [(yes, "成り立つ（真）"), (no, "成り立たない（偽）"), (none, "断り")] {
        for r in rows {
            let t = answer(def, r);
            assert!(t.starts_with(head), "{def} / {r}: {t}（{head} のはず）");
        }
    }
}

#[test]
fn a_function_on_a_closed_range() {
    check("f(x)= @cases(sin x,0<=x<=1)", &["f'(0)=1", "f'(1)=cos(1)", "f''(0)=0"], &["f'(0)=0", "f'(1)=0.54"], &["f'(2)=1"]);
    check("f(x)= @cases(x^(3/2),0<=x<=1)", &["f'(0)=0"], &["f'(0)=1"], &[]);
}

#[test]
fn a_joint_needs_both_sides() {
    check("f(x)= @cases(x^2,0<=x<=1;2x-1,1<x<=2)", &["f'(1)=2", "f'(2)=2"], &["f'(1)=3"], &["f''(1)=2"]);
    check("f(x)= @cases(x^2,0<=x<=1;2-x,1<x<=2)", &["f'(0)=0", "f'(2)=-1"], &[], &["f'(1)=2", "f'(1)=-1"]);
    // 10⁻¹² だけ飛んでいる: 真と言わない
    let t = answer("f(x)= @cases(x^2,0<=x<=1;2x-1+10^(-12),1<x<=2)", "f'(1)=2");
    assert!(!t.starts_with("成り立つ"), "{t}");
    check("f(x)= @cases(5,x=0;x,0<x<=1)", &[], &[], &["f'(0)=1"]);
}

#[test]
fn a_path_component_by_component() {
    check("γ(t)= (@cases(sin t,0<=t<2 pi),@cases(sin 2t,0<=t<2 pi))", &["γ'(0)=(1,2)", "γ''(0)=(0,0)"], &["γ'(0)=(1,0)", "γ'(0)=(1,2+10^(-11))"], &[]);
    check("γ(t)= (@cases(cos(a t),0<=t<=1),@cases(t^2,0<=t<=1))", &["γ'(1)=(-a sin(a),2)"], &["γ'(1)=(-a sin(a)+10^(-11),2)"], &[]);
    check("γ(t)= (@cases(sqrt(t),0<=t<=1),@cases(t,0<=t<=1))", &["γ'(1)=(1/2,1)"], &["γ'(1)=(1,1)"], &["γ'(0)=(1,1)"]);
    check("γ(t)=(abs(t),t)", &["γ'(2)=(1,1)"], &["γ'(2)=(1,2)"], &["γ'(0)=(0,1)", "γ'(0)=(1,1)"]);
}

/// 画面が小数部分と同じ字で送る {1}: 相手が集合の名前なら 1 要素の集合
#[test]
fn a_single_brace_against_a_named_set() {
    check("B=⦃1⦄", &["@fracpart(1) =B", "@fracpart(2.5) =0.5"], &["@fracpart(2) =B", "@fracpart(1) ≠B"], &[]);
}
