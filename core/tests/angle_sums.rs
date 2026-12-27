//! 逆三角関数の値の和の等式を、ちょうど判定する（近いだけで「真」と言わない・等しいものを「決められない」で終わらせない）。

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn starts(s: &Sets, row: &str, want: &str) {
    let kind = s.read(row).unwrap();
    assert!(kind.starts_with(want), "{row}: {kind}");
}

const TRUE: &str = "成り立つ（真）";
const FALSE: &str = "成り立たない（偽）";

#[test]
fn sums_of_inverse_functions() {
    let s = Sets::new();
    for (yes, no) in [
        ("arctan(1/2)+arctan(1/3)=π/4", "arctan(1/2)+arctan(1/4)=π/4"),
        ("4arctan(1/5)-arctan(1/239)=π/4", "4arctan(1/5)-arctan(1/238)=π/4"),
        ("arctan(7)+arctan(1/7)=π/2", "arctan(-7)+arctan(-1/7)=π/2"),
        // π の整数倍だけ違う値
        ("arctan(1)+arctan(2)+arctan(3)=π", "arctan(1)+arctan(2)+arctan(3)=0"),
        ("arctan(sqrt(2))+arctan(1/sqrt(2))=π/2", "arctan(sqrt(2))+arctan(1/sqrt(3))=π/2"),
        ("arcsin(3/5)+arcsin(4/5)=π/2", "arcsin(3/5)+arcsin(5/6)=π/2"),
        ("arccos(1/3)+arcsin(1/3)=π/2", "arccos(1/3)+arcsin(1/4)=π/2"),
        ("arctan(3/4)=arcsin(3/5)", "arctan(3/4)=arccos(3/5)"),
    ] {
        starts(&s, yes, TRUE);
        starts(&s, no, FALSE);
    }
}

/// 差がとても小さいだけの 2 つは、等しくない（$\arctan10^{20}$ と $\frac\pi2$ の差は $10^{-20}$）
#[test]
fn a_tiny_gap_is_not_equality() {
    let s = Sets::new();
    starts(&s, "arctan(10^(20))=π/2", FALSE);
    starts(&s, "arctan(10^(20))+arctan(10^(-20))=π/2", TRUE);
    starts(&s, "arctan(10^(20))+arctan(10^(-20)+10^(-40))=π/2", FALSE);
}

/// 鋭い山の積分の値 $\int_{-1}^1\frac{\varepsilon}{(x-1)^2+\varepsilon^2}dx=\arctan\frac2\varepsilon=\frac\pi2-\arctan\frac\varepsilon2$
#[test]
fn the_value_of_a_sharp_peak() {
    for e in [0.5, 0.01, 1e-7] {
        let s = Sets::new().slider("k", e);
        starts(&s, "@int(x,-1,1) (k/((x-1)^(2)+k^(2)))=π/2-arctan(k/2)", TRUE);
        starts(&s, "@int(x,-1,1) (k/((x-1)^(2)+k^(2)))=π/2-arctan(k/3)", FALSE);
    }
}
