//! 二項係数・順列の数の、文字のままの等式（core/src/discrete/counting.rs）
#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn says(row: &str) -> String {
    match Sheet::new(&[row]).read(0) {
        Ok(l) => l.kind.to_string(),
        Err(e) => format!("誤り: {e}"),
    }
}

#[test]
fn true_for_every_pair() {
    for row in [
        "nCr(n,r)=nCr(n,n-r)",
        "nCr(n,r)=nCr(n-1,r-1)+nCr(n-1,r)",
        "nCr(n,r)=((n!)/(r!(n-r)!))",
        "nPr(n,r)=((n!)/((n-r)!))",
        "nPr(n,k)=nCr(n,k) k!",
        "k nCr(n,k)=n nCr(n-1,k-1)",
        "nCr(n,k)nCr(k,m)=nCr(n,m)nCr(n-m,k-m)",
        "((nCr(n,k+1))/(nCr(n,k)))=((n-k)/(k+1))",
        "nCr(m+1,p+1)=((m+1)/(p+1))nCr(m,p)",
    ] {
        let k = says(row);
        assert!(k.starts_with("成り立つ（真）。どの整数"), "{row}: {k}");
    }
}

#[test]
fn false_with_a_pair() {
    for row in [
        "nCr(n,r)=nCr(n,r-1)",
        "nCr(n,r)=nCr(n-1,r-1)+nCr(n-1,r+1)",
        "nCr(n,r)=((n!)/(r!(n+r)!))",
        "nPr(n,r)=nCr(n,r)",
        "k nCr(n,k)=n nCr(n,k-1)",
        "nCr(n,k)nCr(k,m)=nCr(n,m)nCr(n,k-m)",
    ] {
        let k = says(row);
        assert!(k.starts_with("成り立たない（偽）。反例"), "{row}: {k}");
    }
}

/// 値を決める式・座標の式は、今までどおり（スライダーの案内か、図）
#[test]
fn other_rows_stay() {
    assert!(!says("nCr(n,r)=10").contains("成り立"));
    assert!(!says("y=nCr(x,2)").contains("成り立"));
    let fixed = Sheet::new(&["nCr(n,r)=nCr(n,n-r)"]).param("n", 5.0).param("r", 2.0).kind(0);
    assert!(fixed.starts_with("成り立つ（真）"), "{fixed}");
}
