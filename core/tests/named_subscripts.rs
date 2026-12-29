//! 座標の字の添字が付いた名前 σ_x・v_x・e_y（画面が 1 つの名前 {sigma_x} にして渡す）と、見出しのギリシャ文字
#[path = "common/view.rs"]
mod view;
use view::Sheet;

fn kind(rows: &[&str]) -> String {
    Sheet::new(rows).set("line", true).kind(rows.len() - 1)
}

const X: &str = "{sigma_x}=⟦0,1;1,0⟧";
const Y: &str = "{sigma_y}=⟦0,-i;i,0⟧";
const Z: &str = "{sigma_z}=⟦1,0;0,-1⟧";

#[test]
fn pauli_matrices() {
    let says = |row: &str| kind(&[X, Y, Z, row]);
    for row in ["{sigma_x}{sigma_y}-{sigma_y}{sigma_x}=2i {sigma_z}", "{sigma_x}{sigma_y}=i {sigma_z}", "@tr({sigma_x})=0", "@det({sigma_y})=-1"] {
        assert!(says(row).starts_with("成り立つ（真）"), "{row}: {}", says(row));
    }
    for row in ["{sigma_x}{sigma_y}={sigma_z}", "{sigma_x}{sigma_y}={sigma_y}{sigma_x}", "@det({sigma_y})=1"] {
        assert!(says(row).starts_with("成り立たない（偽）"), "{row}: {}", says(row));
    }
}

#[test]
fn unit_vectors_and_components() {
    let e = ["{e_x}=(1,0,0)", "{e_y}=(0,1,0)", "{e_x}×{e_y}=(0,0,1)"];
    assert!(kind(&e).starts_with("成り立つ（真）"), "{}", kind(&e));
    let k = Sheet::new(&["{v_x}^(2)+{v_y}^(2)=25"]).set("line", true).param("v_x", 3.0).param("v_y", 4.0).kind(0);
    assert!(k.starts_with("成り立つ（真）"), "{k}");
}

#[test]
fn captions_use_the_letter() {
    for (row, name) in [(X, "σ_x"), ("{psi}_1=(1,2)", "ψ₁"), ("{omega_B}=(1,2)", "ω_B"), ("{v_theta}=(1,2)", "v_θ"), ("sigma=(1,2)", "σ"), ("{A_B}=(1,2)", "A_B")] {
        assert!(kind(&[row]).starts_with(&format!("{name} の定義")), "{row}: {}", kind(&[row]));
    }
    // 英字の番号つき・飾りの付いた名前は今までどおり
    assert!(kind(&["a_1=(1,2)"]).starts_with("a1 の定義"), "{}", kind(&["a_1=(1,2)"]));
}
