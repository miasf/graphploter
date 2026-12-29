//! 数の宣言 $a,b\in\mathbb R$・$n\in\mathbb N$ の下の文（`core/src/matrix_letters/scalars.rs`）。
//! 前は「ℝ から選んだ元」のはじめの値 0 だけを比べ、$(a+b)^2=a^2+b^2$ も $\forall k\in\mathbb R\ (k\ge0)$ も「真」と答えていた
#[path = "common/view.rs"]
mod view;
use view::Sheet;

fn kind(rows: &[&str]) -> String {
    Sheet::new(rows).set("line", true).kind(rows.len() - 1)
}

#[test]
fn statements_about_declared_numbers() {
    let pairs: [(&[&str], &str, &str); 12] = [
        (&["a∈ℝ", "b∈ℝ"], "(a+b)^(2)=a^(2)+2a b+b^(2)", "(a+b)^(2)=a^(2)+b^(2)"),
        (&["a,b∈ℝ"], "a^(2)+b^(2)>=2a b", "a^(2)+b^(2)>a b"),
        (&["p∈ℝ", "q∈ℝ"], "abs(p+q)<=abs(p)+abs(q)", "abs(p+q)=abs(p)+abs(q)"),
        (&["a∈ℝ", "a>0"], "a+1/a>=2", "a+1/a>=3"),
        (&["n∈ℕ"], "n^(2)>=n", "n^(2)>=2n"),
        (&["m∈ℤ"], "m(m+1)/2∈ℤ", "m/2∈ℤ"),
        (&["k∈ℝ"], "@forall(k∈ℝ) (k^(2)>=0)", "@forall(k∈ℝ) (k>=0)"),
        (&["k∈ℝ"], "@forall(k∈ℝ) (sqrt(k^(2))=abs(k))", "@forall(k∈ℝ) (sqrt(k^(2))=k)"),
        (&["k∈ℝ"], "@exists(k∈ℝ) (k^(2)=2)", "@exists(k∈ℝ) (k^(2)=-2)"),
        (&["k∈ℤ"], "@unique(k∈ℤ) (k^(3)=8)", "@unique(k∈ℤ) (k^(2)=4)"),
        (&["k∈[0,1]"], "@forall(k∈ℝ) (k^(2)>=0)", "@forall(k∈ℝ) (k>=0)"),
        (&["u∈ℝ^(3)", "k∈ℝ", "k>0"], "abs(ku)=k*abs(u)", "abs(ku)=k^(2)*abs(u)"),
    ];
    for (rows, right, wrong) in pairs {
        let ask = |row: &str| kind(&rows.iter().copied().chain([row]).collect::<Vec<_>>());
        let (a, b) = (ask(right), ask(wrong));
        assert!(a.starts_with("成り立つ（真）"), "{rows:?} {right}: {a}");
        assert!(b.starts_with("成り立たない（偽）"), "{rows:?} {wrong}: {b}");
    }
}

/// 変えない読み: 値だけの行・図の座標のある行・区間から選んだ元・方程式・範囲の行
#[test]
fn chosen_values_stay() {
    assert!(kind(&["k∈ℝ", "k>=0"]).contains("範囲の宣言"), "{}", kind(&["k∈ℝ", "k>=0"]));
    assert!(kind(&["k∈ℝ", "k^(2)=4"]).starts_with("k の方程式"));
    assert!(kind(&["c∈[1,2]", "c=3/2"]).contains("（真）") || !kind(&["c∈[1,2]", "c=3/2"]).contains("（偽）"));
    assert!(Sheet::new(&["k∈ℝ", "y=k x+1"]).kind(1).starts_with("y = f(x"));
    assert!(kind(&["k∈ℝ", "f(x)=k x", "f(2)=2k"]).starts_with("成り立つ（真）"));
}
