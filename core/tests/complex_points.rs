//! 点の座標が複素数の集合 $\{(z,w)\in\mathbb C^2\mid\dots\}$ の相等・包含・空かどうかと、点を動く ∀・∃。
//! 実数の点だけを調べて「等しい」「空」と言わない。どの偽にも手で確かめた反例があり、真の行を対で置く。

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn sheet(defs: &[&str]) -> Sets {
    defs.iter().fold(Sets::new(), |s, d| s.def(&braces(d)))
}

fn braces(s: &str) -> String {
    s.replace('{', "⦃").replace('}', "⦄")
}

fn check(s: &Sets, yes: &[&str], no: &[(&str, &str)]) {
    for row in yes {
        let kind = s.read(&braces(row)).unwrap();
        assert!(kind.starts_with("成り立つ（真）"), "{row}: {kind}");
    }
    for (row, at) in no {
        let kind = s.read(&braces(row)).unwrap();
        assert!(kind.starts_with("成り立たない（偽）") && kind.contains(at), "{row}: {kind}");
    }
}

/// $x^2+y^2=0$ は、実数では原点だけ、複素数では $y=\pm ix$ の 2 直線
#[test]
fn a_real_point_is_two_complex_lines() {
    let complex = sheet(&["A={(x,y)∣((x,y)∈ℂ^(2))∧(x^(2)+y^(2)=0)}", "B={(0,0)}"]);
    check(&complex, &["B⊆A", "A≠B", "A≠∅", "A∪B=A", "A∩B=B", "A⊆A∪B", "A∩B⊆A", "@exists((x,y)∈A) x=1"], &[("A=B", "(1, i)"), ("A⊆B", "(1, i)"), ("@forall((x,y)∈A) x=0", "y = i"), ("@forall(p∈A) p=(0,0)", "p = (1, i)")]);
    let real = sheet(&["A={(x,y)∣((x,y)∈ℝ^(2))∧(x^(2)+y^(2)=0)}", "B={(0,0)}"]);
    check(&real, &["B⊆A", "A≠∅"], &[]);
    // 実数のほうは今までの道のまま（等しくないとは言わない）
    for row in ["A=B", "A⊆B"] {
        let kind = real.read(row).unwrap();
        assert!(!kind.starts_with("成り立たない"), "{row}: {kind}");
    }
}

/// $x^2+y^2+z^2=a$（a < 0）は、実数では空、複素数では空でない
#[test]
fn a_complex_sphere_is_never_empty() {
    for a in [-1.0, 0.0, 2.0] {
        let s = Sets::new().slider("a", a).def(&braces("A={(x,y,z)∣((x,y,z)∈ℂ^(3))∧(x^(2)+y^(2)+z^(2)=a)}"));
        check(&s, &["A≠∅"], &[("∅=A", "右にあって左にありません"), ("A⊆∅", "左にあって右にありません")]);
    }
    let s = Sets::new().slider("a", -1.0).def(&braces("A={(x,y,z)∣((x,y,z)∈ℝ^(3))∧(x^(2)+y^(2)+z^(2)=a)}"));
    check(&s, &["∅=A"], &[("A≠∅", "a = -1")]);
}

/// 複素数の直線は、実数の直線を含むが、等しくない。片方だけ複素数の $\mathbb C\times\mathbb R$ も
#[test]
fn complex_lines_and_real_lines() {
    let s = sheet(&["A={(x,y)∣((x,y)∈ℂ^(2))∧(x=y)}", "B={(x,y)∣((x,y)∈ℝ^(2))∧(x=y)}", "D={(x,y)∣((x,y)∈ℂ×ℝ)∧(x=y)}"]);
    check(&s, &["B⊆A", "D⊆A", "D⊆B", "B⊆D", "B=D"], &[("A=B", "(i, i)"), ("A⊆B", "(i, i)"), ("A⊆D", "(i, i)")]);
}

/// 1 本の多項式の方程式は、解が式で書けなくても、複素数の点を必ずもつ（代数学の基本定理）。係数がすべて 0 なら別
#[test]
fn one_polynomial_equation_always_has_complex_points() {
    for a in [-1.0, -0.7, 0.2, 3.0] {
        for f in ["x^(2)+y^(2)=a", "x^(5)-x y+y^(3)=a+7", "x^(5)-x+y^(5)-y=a", "a x+0 y=1"] {
            let s = Sets::new().slider("a", a).def(&braces(&format!("A={{(x,y)∣((x,y)∈ℂ^(2))∧({f})}}")));
            check(&s, &["A≠∅"], &[("A=∅", "")]);
        }
        for f in ["(a-a) x+(a-a) y=1", "(x y=1)∧(x=0)", "(x+y=1)∧(x+y=2)"] {
            let s = Sets::new().slider("a", a).def(&braces(&format!("A={{(x,y)∣((x,y)∈ℂ^(2))∧({f})}}")));
            check(&s, &["A=∅"], &[("A≠∅", "")]);
        }
    }
}

/// 決まらないときは「決められない」と言う（実数の点に反例が無いだけの「真」にしない）
#[test]
fn unknown_is_said_so() {
    let s = sheet(&["A={(x,y)∣((x,y)∈ℂ^(2))∧(x^(5)+y^(7)=3)∧(x^(3)y=5)}"]);
    let kind = s.read("A=∅").unwrap_or_default() + &s.read("∅=A").unwrap();
    assert!(!kind.contains("成り立つ（真）"), "{kind}");
}
