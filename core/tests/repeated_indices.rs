//! 和の記号を省いた縮約（1 つの項に 2 回出る番号は足す。`textbook/repeated.rs`）。
//! 同じ量を Σ を書いた形・行列の形でも確かめ、真と偽を対にする。答えは手計算
#[path = "common/view.rs"]
mod view;
use view::Sheet;

fn kind(rows: &[&str]) -> String {
    match Sheet::new(rows).read(rows.len() - 1) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

#[track_caller]
fn judged(truth: bool, rows: &[&str]) {
    let k = kind(rows);
    assert!(k.contains(if truth { "（真）" } else { "（偽）" }), "{rows:?}: {k}");
}

const A: &str = "A=⟦1,2;3,4⟧";

#[test]
fn products_of_the_sign_symbol() {
    for e in ["{varepsilon}", "{epsilon}"] {
        judged(true, &[&format!("{e}_(ijk){e}_(ijk)=6")]);
        judged(false, &[&format!("{e}_(ijk){e}_(ijk)=5")]);
        judged(true, &[&format!("{e}_(ijk){e}_(ijl)=2@cdiff(kl)")]);
        judged(false, &[&format!("{e}_(ijk){e}_(ijl)=@cdiff(kl)")]);
        judged(true, &[&format!("{e}_(ijk){e}_(ilm)=@cdiff(jl)@cdiff(km)-@cdiff(jm)@cdiff(kl)")]);
        judged(false, &[&format!("{e}_(ijk){e}_(ilm)=@cdiff(jl)@cdiff(km)+@cdiff(jm)@cdiff(kl)")]);
        // 文字を替えて
        judged(true, &[&format!("{e}_(aij){e}_(akl)=@cdiff(ik)@cdiff(jl)-@cdiff(il)@cdiff(jk)")]);
    }
    assert!(kind(&["{varepsilon}_(ijk){varepsilon}_(ijk)=6"]).contains("2 回出る番号 i・j・k について足しました"));
}

#[test]
fn only_deltas() {
    judged(true, &["@cdiff(ii)=3"]);
    judged(false, &["@cdiff(ii)=1"]);
    judged(true, &["@cdiff(ij)@cdiff(ij)=3"]);
    judged(true, &["@cdiff(ij)@cdiff(jk)=@cdiff(ik)"]);
    judged(false, &["@cdiff(ij)@cdiff(jk)=2@cdiff(ik)"]);
}

#[test]
fn products_of_matrices_and_points() {
    judged(true, &[A, "A_(ij)A_(ij)=30"]);
    judged(false, &[A, "A_(ij)A_(ij)=29"]);
    judged(true, &[A, "A_(ij)A_(ji)=29"]);
    judged(true, &[A, "u=(1,2)", "A_(ij)u_(i)u_(j)=27"]);
    judged(true, &[A, "A_(ii)=@tr(A)"]);
    judged(true, &[A, "A_(ij)@cdiff(ij)=5"]);
    judged(true, &["u=(1,2,3)", "v=(1,0,1)", "u_(i)v_(i)=4"]);
    judged(false, &["u=(1,2,3)", "v=(1,0,1)", "u_(i)v_(i)=5"]);
    judged(true, &["u=(1,2,3)", "v=(1,0,1)", "u_(k)v_(k)=u·v"]);
    judged(true, &["u=(1,2,3)", "v=(1,0,1)", "w=u×v", "{varepsilon}_(ijk)u_(j)v_(k)=w_(i)"]);
    judged(false, &["u=(1,2,3)", "v=(1,0,1)", "w=v×u", "{varepsilon}_(ijk)u_(j)v_(k)=w_(i)"]);
    let (b, c) = ("B=⟦0,1;1,0⟧", "C=AB");
    judged(true, &[A, b, c, "A_(ik)B_(kj)=C_(ij)"]);
    judged(false, &[A, b, "C=BA", "A_(ik)B_(kj)=C_(ij)"]);
    // かっこの中の和も
    judged(true, &[A, b, c, "A_(ik)(B_(kj)+B_(kj))=2C_(ij)"]);
}

/// 番号が片方の辺に 1 回だけ残るなら、足さない（成分ごとの積）
#[test]
fn free_letters_are_not_summed() {
    let (b, c) = ("B=⟦5,6;7,8⟧", "C=⟦5,12;21,32⟧");
    judged(true, &[A, b, c, "A_(ij)B_(ij)=C_(ij)"]);
    judged(true, &[A, b, c, "C_(ij)=A_(ij)B_(ij)"]);
    judged(true, &["u=(1,2)", "v=(3,4)", "p=(3,8)", "u_(i)v_(i)=p_(i)"]);
}

/// 組の成分だけの等式も、番号の全部で
#[test]
fn components_of_points() {
    let (u, v) = ("u=(1,2)", "v=(3,4)");
    judged(true, &[u, "p=(2,4)", "2u_(i)=p_(i)"]);
    judged(true, &[u, "p=(2,4)", "p_(i)=2u_(i)"]);
    judged(false, &[u, "p=(2,5)", "2u_(i)=p_(i)"]);
    judged(true, &[u, v, "u_(i)v_(j)=v_(j)u_(i)"]);
    judged(false, &[u, v, "u_(i)v_(j)=u_(j)v_(i)"]);
    judged(true, &[u, v, "M=⟦3,4;6,8⟧", "u_(i)v_(j)=M_(ij)"]);
}

/// 対角の成分 1 つと数の等式は、1 つずつ比べ、そう書く
#[test]
fn one_diagonal_component() {
    let k = kind(&["I=⟦1,0;0,1⟧", "I_(ii)=1"]);
    assert!(k.contains("（真）") && k.contains("足さずに"), "{k}");
    judged(false, &[A, "A_(ii)=1"]);
}

/// 名前の無い値と、名前を付けた値
#[test]
fn values() {
    let exact = |rows: &[&str]| graph_core::exact_eval(rows[rows.len() - 1], &rows[..rows.len() - 1].join("\n"), "", &[], "", 0.0).latex();
    for (rows, v) in [(&["u=(1,2,3)", "v=(1,0,1)", "u_(i)v_(i)"][..], "4"), (&[A, "A_(ij)A_(ij)"], "30"), (&["{varepsilon}_(ijk){varepsilon}_(ijk)"], "6")] {
        assert_eq!(exact(rows), v, "{rows:?}");
    }
}

/// 数列の積・決めていない名前は、そのまま
#[test]
fn sequences_are_left_alone() {
    for rows in [&["a_(n)=2^(n)", "b_(n)=2^(-n)", "a_(n)b_(n)=1"][..], &["a_(n)=n", "a_(n)a_(n)"], &["a=(1,2)", "b=(3,4)", "a_1b_1+a_2b_2+…+a_(n)b_(n)"]] {
        assert!(!kind(rows).contains("足しました"), "{rows:?}: {}", kind(rows));
    }
}

/// 大きさの文字 m, n は番号でない
#[test]
fn size_letters_are_not_summed() {
    let b = "B_(m,n)=@matrixof(i,1,m;j,1,n)(i+j)";
    for rows in [&[b, "B_(m,n)B_(n,m)"][..], &[b, "B_(m,n)B_(m,n)"], &[b, "C_(m,n)=2B_(m,n)", "C_(m,n)C_(n,m)"], &["J_(m,n)=(1)_(1≤i≤m,1≤j≤n)", "J_(m,n)J_(n,m)=nJ_(m,m)"]] {
        assert!(!kind(rows).contains("足しました"), "{rows:?}: {}", kind(rows));
    }
}
