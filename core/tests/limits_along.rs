//! 近づき方に条件を付けた極限 $\lim_{h\to a,\ h\in E}$（`core/src/derivatives/along.rs`）。答えは手計算

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

/// 番号の列と 0
const POINTS: &str = "E=(⦃0⦄∪⦃((1)/(n))∣n∈ℕ,n>=1⦄)";

fn read(def: &str, row: &str) -> String {
    def.split(" ; ").filter(|d| !d.is_empty()).fold(Sets::new(), |s, d| s.def(d)).read(row).unwrap_or_else(|e| e)
}

#[track_caller]
fn truths(def: &str, yes: &[&str], no: &[&str]) {
    for (rows, want) in [(yes, "成り立つ（真）"), (no, "成り立たない（偽）")] {
        for row in rows {
            let said = read(def, row);
            assert!(said.starts_with(want), "{def} ; {row}: {said}");
        }
    }
}

#[track_caller]
fn says(def: &str, row: &str, want: &str) {
    let said = read(def, row);
    assert!(said.contains(want), "{def} ; {row}: {said}");
}

/// 点の列に沿った極限。実数の全体から近づけると振動する式でも決まる
#[test]
fn along_a_sequence() {
    truths(&format!("{POINTS} ; f(t)=t^(2)+3t"), &["@limon(h,0;h∈E) ((f(h)-f(0))/(h))=3"], &["@limon(h,0;h∈E) ((f(h)-f(0))/(h))=0"]);
    truths(POINTS, &["@limon(h,0;h∈E) sin((pi)/(h))=0"], &["@limon(h,0;h∈E) cos((pi)/(h))=1"]);
}

/// 集積点でなければ、極限は考えられない
#[test]
fn only_at_accumulation_points() {
    says(POINTS, "@limon(h,2;h∈E) h=2", "集積点ではない");
    says("", "@limon(x,0;x∈ℤ) x=0", "集積点ではない");
}

/// 区間の端では片側、中では両側
#[test]
fn inside_an_interval() {
    truths("E=⦃x∣x∈([0,2])⦄", &["@limon(x,0;x∈E) ((abs(x))/(x))=1", "@limon(x,2;x∈E) ((abs(x-2))/(x-2))=-1"], &["@limon(x,0;x∈E) ((abs(x))/(x))=-1"]);
    truths("E=⦃x∣x∈([-1,2])⦄", &[], &["@limon(x,0;x∈E) ((abs(x))/(x))=1"]);
    truths("", &["@limon(x,0;x∈ℚ) ((sin x)/(x))=1"], &["@limon(x,0;x∈ℚ) ((sin x)/(x))=2"]);
    says("", "@limon(x,0;x∈ℚ) ((abs(x))/(x))=1", "極限は存在しません");
}

/// 同じ式でも、実数の h と複素数の h で違う
#[test]
fn real_and_complex_steps() {
    truths("", &["@limon(h,0;h∈ℝ) ((conj(h))/(h))=1"], &[]);
    says("", "@limon(h,0;h∈ℂ) ((conj(h))/(h))=1", "極限は存在しません");
    truths("f(z)=z^(2)", &["@limon(h,0;h∈ℂ) ((f(1+i+h)-f(1+i))/(h))=2+2i"], &["@limon(h,0;h∈ℂ) ((f(1+i+h)-f(1+i))/(h))=2"]);
    // ih と書いた h は、虚軸の向きの実数の刻み
    truths("f(x)=e^(x)", &["@lim(h,0) ((Im (f(1+ih)))/(h))=e"], &["@lim(h,0) ((Im (f(1+ih)))/(h))=1"]);
}

/// 除く所の条件
#[test]
fn away_from_a_point_or_the_diagonal() {
    truths("", &["@limon(x,1;x≠1) ((x^(2)-1)/(x-1))=2"], &["@limon(x,1;x≠1) ((x^(2)-1)/(x-1))=1"]);
    truths("f(x)=x^(2)", &[], &["@mlimon((u,v),(1,1);u≠v) ((f(u)-f(v))/(u-v))=1"]);
    says("", "@limon(x,1;x≠2) x=1", "分母が 0 になる所");
}
