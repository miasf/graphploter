//! 2 行の書き方 $\begin{pmatrix}1&2\\2&1\end{pmatrix}$ を、置換と読むか行列と読むか（使い方で決める）。
//! 置換は番号の値で持つので、取り違えると $\sigma v$ が番号の倍になる

#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn says(rows: &[&str]) -> String {
    Sheet::new(rows).set("line", true).kind(rows.len() - 1)
}

#[track_caller]
fn holds(rows: &[&str]) {
    let got = says(rows);
    assert!(got.contains("（真）"), "{rows:?}: {got}");
}

#[track_caller]
fn fails(rows: &[&str]) {
    let got = says(rows);
    assert!(got.contains("（偽）"), "{rows:?}: {got}");
}

/// ベクトル・行列と掛けた名前は、どの文字でも行列
#[test]
fn a_table_times_a_vector_is_a_matrix() {
    for name in ["sigma", "rho", "tau", "mu", "{eta}", "A", "m"] {
        let m = &format!("{name}=⟦2,1;1,2⟧")[..];
        holds(&[m, "v=(1,3)", &format!("{name} v=(5,7)")]);
        fails(&[m, "v=(1,3)", &format!("{name} v=(2,6)")]);
        holds(&[m, "v=(1,3)", &format!("v*{name} v=26")]);
        fails(&[m, "v=(1,3)", &format!("v*{name} v=20")]);
        // 上の行が 1, 2 の順でも
        let m = &format!("{name}=⟦1,2;2,1⟧")[..];
        holds(&[m, "v=(1,3)", &format!("{name} v=(7,5)")]);
        fails(&[m, "v=(1,3)", &format!("{name} v=(2,6)")]);
        holds(&[m, &format!("@det ({name})=-3")]);
        fails(&[m, &format!("@det ({name})=-1")]);
        holds(&[m, &format!("@tr ({name})=2")]);
    }
    holds(&["sigma=⟦2,1;1,2⟧", "n=((1)/(sqrt(2)))(1,1)", "n*sigma n=3"]);
    fails(&["sigma=⟦2,1;1,2⟧", "n=((1)/(sqrt(2)))(1,1)", "n*sigma n=2"]);
    holds(&["sigma=⟦1,2;2,1⟧", "n=((1)/(sqrt(2)))(1,1)", "n*sigma n=3"]);
    holds(&["sigma=⟦2,1;1,2⟧", "u=(1,0)", "v=(1,3)", "sigma u*sigma v=17"]);
}

/// 動くベクトルとの積でも
#[test]
fn a_table_in_a_quadratic_form_is_a_matrix() {
    holds(&["sigma=⟦2,1;1,2⟧", "@forall(v∈ℝ^(2)∖⦃(0,0)⦄) v*sigma v>0"]);
    fails(&["sigma=⟦1,2;2,1⟧", "@forall(v∈ℝ^(2)∖⦃(0,0)⦄) v*sigma v>0"]);
}

/// 置換として使った名前は、今までどおり
#[test]
fn a_table_given_a_number_is_a_permutation() {
    let s = "sigma=⟦1,2;2,1⟧";
    holds(&[s, "sigma(1)=2"]);
    fails(&[s, "sigma(1)=1"]);
    holds(&[s, "sign(sigma)=-1"]);
    fails(&[s, "sign(sigma)=1"]);
    holds(&["sigma=⟦1,2,3;2,3,1⟧", "3sigma(1)+1=7"]);
    fails(&["sigma=⟦1,2,3;2,3,1⟧", "3sigma(1)+1=4"]);
    // 上の行が 1, 2 の順でなくても、番号を入れれば置換
    holds(&["sigma=⟦2,1;1,2⟧", "sigma(1)=2"]);
    holds(&["sigma=⟦1,2,3;2,3,1⟧", "tau=⟦1,2,3;2,1,3⟧", "(sigma∘tau)(1)=3"]);
    fails(&["sigma=⟦1,2,3;2,3,1⟧", "tau=⟦1,2,3;2,1,3⟧", "sigma∘tau=tau∘sigma"]);
}

/// 置換のまま、ベクトルに番号の倍を掛けない
#[test]
fn a_permutation_does_not_scale_a_vector() {
    for row in ["sigma v=(2,6)", "v*sigma v=20"] {
        let told = Sheet::new(&["sigma=(1 2)", "v=(1,3)", row]).error(2);
        assert!(told.contains("置換"), "{row}: {told}");
    }
}
