//! 条件が範囲を決める方程式の、解の全部と個数（$\{z\in\mathbb C\mid e^z=1,\ \lvert\operatorname{Im}z\rvert\le10\}$）。
//! 見えている範囲（±10）の外の解も数える

#[path = "common/view.rs"]
mod view;
use view::Sheet;

fn says(row: &str, want: &str) {
    let s = Sheet::new(&[row]).set("line", true);
    let kind = s.kind(0);
    assert!(kind.contains(want), "{row}\n  {kind}");
}

/// (集合の条件, 正しい個数)
const COUNTS: &[(&str, usize)] = &[
    ("e^(z)=1, abs( Im z)<=10", 3),
    // 端の上の解: 2π は入り、開いた端には入らない
    ("e^(z)=1, abs( Im z)<=2π", 3),
    ("e^(z)=1, abs( Im z)<2π", 1),
    ("e^(z)=1, abs(z)<50", 15),
    ("e^(2z)=1, 0<= Im z<=40", 13),
    ("e^(z)=-1, abs(z-30i)<=10", 3),
    ("sin(z)=0, abs(z)<=100", 63),
    ("cos(z)=2, abs( Re z)<=20", 14),
    ("e^(z)=1,  Re z=3", 0),
    // 周期で並ばない式は、範囲の縁を回る偏角で数える
    ("e^(z)=z, abs(z)<=10", 4),
    ("e^(z)=z+2, abs(z)<=20", 6),
    ("z e^(z)=0, abs(z)<=30", 1),
    // 方程式が 2 つ・解の無い集合
    ("e^(z)=1,  Im z=2π", 1),
    ("e^(z)=1,  Im z=π", 0),
    ("z^4=1, z^3=1", 1),
    ("z^2=1, z=3", 0),
];

#[test]
fn counts_right() {
    for (cond, n) in COUNTS {
        let set = format!("⦃z∣(z∈ℂ)∧({cond})⦄");
        says(&format!("{{count}} ({set})={n}"), "成り立つ（真）");
        says(&format!("{{count}} ({set})={}", n + 1), "成り立たない（偽）");
    }
}

#[test]
fn unbounded_ones_are_refused() {
    for cond in ["e^(z)=1, abs( Re z)<=10", "e^(z)=1,  Im z>0", "e^(z)=z, abs( Re z)<=3"] {
        let row = format!("{{count}} (⦃z∣(z∈ℂ)∧({cond})⦄)=3");
        let e = Sheet::new(&[&row]).error(0);
        assert!(e.contains("有限集合と分からない"), "{row}\n  {e}");
    }
}

#[test]
fn the_set_shows_every_point() {
    says("⦃z∣(z∈ℂ)∧(e^(z)=1, abs(z)<50)⦄", "点 15 個");
    says("⦃z∣(z∈ℂ)∧(e^(z)=1, abs(z)<=6)⦄", "有限集合");
}
