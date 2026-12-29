//! 解の個数で決めた集合 $\{x\mid\#\{t\mid P(t)=x\}=k\}$（`textbook/root_counts.rs`）。期待値は手計算（式は計算エンジンの文）
#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

#[track_caller]
fn says(line: &str, part: &str) {
    let k = Sets::new().set("line=true").shape(line).kind;
    assert!(k.contains(part), "{line}: {k}");
}

const YES: &str = "成り立つ（真）";
const NO: &str = "成り立たない（偽）";

/// ⦃v ∣ #{u ∣ 等式} 比べ⦄
fn set(v: &str, u: &str, equation: &str, compared: &str) -> String {
    format!("⦃{v}∣({v}∈ℝ)∧({{count}} (⦃{u}∣({u}∈ℝ)∧({equation})⦄) {compared})⦄")
}

#[test]
fn quadratic() {
    let s = |c: &str| set("x", "t", "t^(2)=x", c);
    says(&format!("{}=(0,∞)", s("=2")), YES);
    says(&format!("{}=[0,∞)", s("=2")), NO);
    says(&format!("{}=⦃0⦄", s("=1")), YES);
    says(&format!("{}=(-∞,0)", s("=0")), YES);
    says(&format!("{}=∅", s("=3")), YES);
    says(&format!("{}=ℝ", s("<=2")), YES);
}

#[test]
fn cubic_and_quartic() {
    let s = |c: &str| set("x", "t", "t^(3)-3t=x", c);
    says(&format!("{}=(-2,2)", s("=3")), YES);
    says(&format!("{}=[-2,2]", s("=3")), NO);
    says(&format!("{}=⦃-2,2⦄", s("=2")), YES);
    says(&format!("{}=[-2,2]", s(">=2")), YES);
    says(&format!("{}=⦃0⦄", set("x", "t", "t^(4)-2t^(2)=x", "=3")), YES);
    says(&format!("{}=ℝ", set("x", "t", "t^(3)+t=x", "=1")), YES);
}

#[test]
fn any_letters_and_either_side() {
    says(&format!("{}=(-∞,0)", set("a", "t", "t^(2)+a=0", "=2")), YES);
    says(&format!("{}=(-∞,1)", set("a", "t", "t^(2)+a=0", "=2")), NO);
    says(&format!("{}=(-2,2)", set("b", "x", "x^(3)-3x+b=0", "=3")), YES);
    says(&format!("{}=(0,∞)", set("t", "x", "x^(2)=t", "=2")), YES);
}

/// 範囲の条件のついた形（前は断っていた）: t² = x, t < 9 の解が 2 個なのは 0 < x < 81（81 では t = −9 だけ）
#[test]
fn a_condition_on_the_inner_letter_is_counted() {
    let s = set("x", "t", "t^(2)=x,t<9", "=2");
    says(&format!("{s}=(0,81)"), YES);
    says(&format!("{s}=(0,∞)"), NO);
}

/// 個数の変わり方が決まらない形では、文字の値によらない「2 個」（t = ±√x と形だけ解いた数）と答えない
#[test]
fn a_count_that_depends_on_the_letter_is_not_a_fixed_number() {
    let s = set("x", "t", "t^(2)+cos(t^(3))=x", "=2");
    for line in [format!("{s}=(0,∞)"), format!("{s}=ℝ")] {
        // 誤りの文（誤りが無ければここで落ちる）。内側の名前 #pt0 も出さない
        let error = Sets::new().set("line=true").error(&line);
        assert!(!error.contains('#'), "{line}: {error}");
    }
}
