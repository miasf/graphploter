//! 加群 $\mathbb Z/n\mathbb Z$ のねじれと、$\mathbb Z^2/A\mathbb Z^2$（文書 42 の ST8 の 4）

#[path = "common/rings.rs"]
mod rings;

use rings::*;

#[test]
fn torsion_and_multiples() {
    let s = page(&["M=ℤ/12ℤ"]);
    says(&s, &[("M[4]", "4 個: 0, 3, 6, 9"), ("M[5]", "1 個: 0"), ("3M", "4 個: 0, 3, 6, 9"), ("5M", "12 個"), ("M[2]∪M[3]", "4 個: 0, 4, 6, 8"), ("M/4M", "元 4 個")]);
    truths(&s, &[
        ("M[4]=⦃m∣(m∈M)∧(4m=0)⦄", true),
        ("M[4]=⦃m∣(m∈M)∧(3m=0)⦄", false),
        ("3M=⦃3m∣m∈M⦄", true),
        ("3M=⦃2m∣m∈M⦄", false),
        ("abs(M/4M)=abs(M[4])", true),
        ("abs(M/4M)=abs(4M)", false),
        ("M は自由加群", false),
    ]);
    notes(&s, &[("M は自由加群", "12·1 = 0")]);
    truths(&page(&["M=ℤ/1ℤ"]), &[("M は自由加群", true)]);
    // 名前・法を変えても
    let s = page(&["G=ℤ/nℤ"]).slider("n", 18.0);
    says(&s, &[("G[6]", "6 個: 0, 3, 6, 9, 12, 15"), ("6G", "3 個: 0, 6, 12")]);
}

#[test]
fn the_plane_lattice_modulo_a_matrix() {
    for (a, n, shape) in [("⟦2,1;0,3⟧", 6, "ℤ/6ℤ"), ("⟦2,0;0,2⟧", 4, "ℤ/2ℤ ⊕ ℤ/2ℤ"), ("⟦1,2;3,4⟧", 2, "ℤ/2ℤ"), ("⟦-3,1;1,2⟧", 7, "ℤ/7ℤ")] {
        let s = page(&[&format!("A={a}")]);
        says(&s, &[("ℤ^(2)/Aℤ^(2)", &format!("{n} 個の類。{shape} と同じ形"))]);
        values(&s, &[("abs(ℤ×ℤ/A(ℤ×ℤ))", f64::from(n))]);
        truths(&s, &[("abs(ℤ×ℤ/A(ℤ×ℤ))= abs( @det A)", true), ("abs(ℤ×ℤ/A(ℤ×ℤ))=5", false)]);
        // 領域の中の点と、v と同じ類の点で、類の数だけの代表元
        let t = scene(&s, "ℤ^(2)/Aℤ^(2)");
        assert_eq!(t.handles.len(), 1);
        says(&page(&[]), &[(&format!("ℤ^(2)/{a}ℤ^(2)"), &format!("{n} 個の類"))]);
    }
    let s = page(&["A=⟦1,2;2,4⟧"]);
    says(&s, &[("ℤ^(2)/Aℤ^(2)", "類は無限個")]);
    refuses(&s, &[("abs(ℤ×ℤ/A(ℤ×ℤ))", "無限個")]);
    let s = page(&["A=⟦2,1;1,k⟧"]).slider("k", 3.0);
    values(&s, &[("abs(ℤ×ℤ/A(ℤ×ℤ))", 5.0)]);
    refuses(&page(&["A=⟦2,1;1,k⟧"]).slider("k", 0.5), &[("ℤ^(2)/Aℤ^(2)", "整数")]);
}
