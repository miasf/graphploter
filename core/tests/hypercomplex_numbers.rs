//! 二重数 $\mathbb R[\varepsilon]/(\varepsilon^2)$・$\mathbb R[j]/(j^2-1)$・四元数 $\mathbb H$（`core/src/textbook/hypercomplex.rs`）。
//! 真と偽を対で。環を書いていない行の $j$・$k$・$\varepsilon$ が変わらないことも

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

const DUAL: &str = "ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))";
const SPLIT: &str = "ℝ @gauss(j) /(j^(2)-1)";

fn kind(defs: &[&str], row: &str) -> String {
    defs.iter().fold(Sets::new(), |s, d| s.def(d)).read(row).unwrap_or_else(|e| format!("誤り: {e}"))
}

/// `body in place` の真偽。環を直に書いても、名前 R で書いても同じ
#[track_caller]
fn pairs(place: &str, defs: &[&str], rows: &[(&str, &str)]) {
    let named = format!("R={place}");
    for (yes, no) in rows {
        for (row, want) in [(yes, "（真）"), (no, "（偽）")] {
            let direct = kind(defs, &format!("{row} in {place}"));
            let by_name = kind(&[&[named.as_str()], defs].concat(), &format!("{row} in R"));
            assert!(direct.contains(want) && by_name.contains(want), "{row}: {direct} / {by_name}");
        }
    }
}

#[test]
fn dual_numbers() {
    let e = "{varepsilon}";
    pairs(DUAL, &[], &[
        (&format!("(1+ {e} )^(3)=1+3 {e}"), &format!("(1+ {e} )^(3)=1+2 {e}")),
        (&format!("{e} ^(2)=0"), &format!("2 {e} =0")),
        (&format!("((1)/(1+ {e} ))=1- {e}"), &format!("((1)/(1+ {e} ))=1+ {e}")),
        // 文字の係数
        (&format!("(a+b {e} )(c+d {e} )=ac+(ad+bc) {e}"), &format!("(a+b {e} )(c+d {e} )=ac+bd {e}")),
        (&format!("e^(a+b {e} )=e^(a)+be^(a) {e}"), &format!("e^(a+b {e} )=e^(a)+e^(b) {e}")),
        (&format!("sin(a+b {e} )=sin a+b cos (a) {e}"), &format!("sin(a+b {e} )=sin a-b cos (a) {e}")),
    ]);
    // f(a + bε) = f(a) + f′(a) b ε
    for f in ["f(x)=x^(3)", "f(x)=sin(x^(2))", "f(x)=((1)/(1+x^(2)))"] {
        pairs(DUAL, &[f], &[(&format!("f(a+b {e} )=f(a)+f'(a)b {e}"), &format!("f(a+b {e} )=f(a)+f'(a) {e}")), (&format!("f(2+ {e} )=f(2)+f'(2) {e}"), &format!("f(2+ {e} )=f(2)-f'(2) {e}"))]);
    }
    assert!(kind(&["f(x)=x^(3)"], &format!("f(2+ {e} ) in {DUAL}")).starts_with("値 8 + 12ε"), "{}", kind(&["f(x)=x^(3)"], &format!("f(2+ {e} ) in {DUAL}")));
    assert!(kind(&[], DUAL).starts_with("剰余環 ℝ[ε]/(ε²)"), "{}", kind(&[], DUAL));
    // ε で割れない
    assert!(kind(&[], &format!("((1)/( {e} )) in {DUAL}")).contains("単元ではありません"));
    assert!(kind(&[], &format!("((a)/(b {e} )) in {DUAL}")).contains("単元ではありません"));
}

#[test]
fn split_complex_numbers() {
    pairs(SPLIT, &[], &[
        ("j^(2)=1", "j^(2)=-1"),
        ("(1+j)(1-j)=0", "(1+j)(1-j)=2"),
        ("(a+bj)(a-bj)=a^(2)-b^(2)", "(a+bj)(a-bj)=a^(2)+b^(2)"),
        ("e^(jt)=cosh t+j sinh t", "e^(jt)=cos t+j sin t"),
        ("(3+2j)^(-1)=((3-2j)/(5))", "(3+2j)^(-1)=((3-2j)/(13))"),
    ]);
    // 零因子は、逆元が無い
    assert!(kind(&[], &format!("(a+aj)^(-1) in {SPLIT}")).contains("単元ではありません"));
    // 3 次の式で割った環の積
    pairs("ℝ @gauss(t) /(t^(3)-2)", &[], &[("(a+bt)t^(2)=2b+at^(2)", "(a+bt)t^(2)=b+at^(2)")]);
}

#[test]
fn quaternions() {
    let hold = |row: &str, want: bool| {
        let k = kind(&[], &format!("{row} in {{vec_H}}"));
        assert!(k.contains(if want { "（真）" } else { "（偽）" }), "{row}: {k}");
    };
    for (yes, no) in [
        ("ij=k", "ji=k"),
        ("jk=i", "kj=i"),
        ("ki=j", "ik=j"),
        ("ijk=-1", "ijk=1"),
        ("i^(2)=j^(2)", "i^(2)=1"),
        ("ij≠ji", "ij≠k"),
        ("(1+i)(1+j)=1+i+j+k", "(1+j)(1+i)=1+i+j+k"),
        ("(a+bi+cj+dk)(a-bi-cj-dk)=a^(2)+b^(2)+c^(2)+d^(2)", "(a+bi+cj+dk)(a+bi+cj+dk)=a^(2)+b^(2)+c^(2)+d^(2)"),
        ("conj((a+bi)(c+dj))=conj(c+dj)conj(a+bi)", "conj((a+bi)(c+dj))=conj(a+bi)conj(c+dj)"),
        ("abs(1+2i+3j+4k)=sqrt(30)", "abs(1+2i+3j+4k)=10"),
        ("abs((1+i)(2-3k))=abs(1+i)abs(2-3k)", "abs((1+i)+(2-3k))=abs(1+i)+abs(2-3k)"),
        ("(1+i+j+k)^(-1)=((1-i-j-k)/(4))", "(1+i+j+k)^(-1)=((1-i-j-k)/(2))"),
        ("(ij)^(-1)=j^(-1)i^(-1)", "(ij)^(-1)=i^(-1)j^(-1)"),
    ] {
        hold(yes, true);
        hold(no, false);
    }
    // 0 の逆元・順番の決まらない割り算は、断る
    assert!(kind(&[], "{vec_H}").starts_with("四元数 ℍ"));
    assert!(kind(&[], "0^(-1)*j in {vec_H}").starts_with("誤り"));
    assert!(kind(&[], "((1+i)/(j)) in {vec_H}").contains("どちらか決まりません"));
}

/// $q\in\mathbb H$ と決めた名前
#[test]
fn named_quaternions() {
    let q = &["q=1+2i+3j+4k∈ {vec_H}"][..];
    assert!(kind(&[], q[0]).starts_with("q の定義"), "{}", kind(&[], q[0]));
    for (row, want) in [("q conj(q)=30", "（真）"), ("q conj(q)=31", "（偽）"), ("abs(q)=sqrt(30)", "（真）"), ("abs(q)=30", "（偽）"), ("abs(q)", "値 √30"), ("q^(-1)q=1", "（真）")] {
        assert!(kind(q, row).contains(want), "{row}: {}", kind(q, row));
    }
    let two = &["p=1+i∈ {vec_H}", "q=1+j∈ {vec_H}"][..];
    assert!(kind(two, "pq=qp").contains("（偽）") && kind(two, "abs(pq)=abs(p)abs(q)").contains("（真）"), "{}", kind(two, "pq=qp"));
    // j・k を単位と読むのは、環を書いた行だけ
    assert!(kind(q, "qj").contains("in ℍ") && kind(q, "qj in {vec_H}").starts_with("値 −3 − 4i + j + 2k"), "{}", kind(q, "qj in {vec_H}"));
}

/// 環の行があっても、ほかの行の j・k・ε は今までのまま
#[test]
fn letters_of_other_rows_do_not_change() {
    let (split, dual) = (format!("R={SPLIT}"), format!("D={DUAL}"));
    let rings = [split.as_str(), dual.as_str(), "q=1+2i+3j+4k∈ {vec_H}"];
    for row in ["@sum(j,1,3) j^(2)", "@sum(k,0,4) k", "i^(2)", "@sumset(k; k∈⦃1,2⦄) k"] {
        let with = rings.iter().fold(Sets::new(), |s, d| s.def(d));
        assert_eq!(with.mesh(row).values(), Sets::new().mesh(row).values(), "{row}");
        assert_eq!(kind(&rings, row), kind(&[], row), "{row}");
    }
    let slider = |s: Sets| s.slider("j", 2.0).slider("varepsilon", 0.5);
    let plain = slider(Sets::new());
    let with = slider(rings.iter().fold(Sets::new(), |s, d| s.def(d)));
    for row in ["3j+1", "2 {varepsilon}", "y=jx"] {
        assert_eq!(with.read(row), plain.read(row), "{row}");
        assert_eq!(with.shape(row).bits, plain.shape(row).bits, "{row}");
    }
    // 何乗かで 0 になる ε は、環を書き忘れた行でもその元と読む（前は断って書き方を案内した。da2）。数とまぎれる j の行には、書き方を案内する
    let k = kind(&[&dual], "(1+ {varepsilon} )^(3)");
    assert!(k.starts_with("値 1+3 ε"), "{k}");
    let k = kind(&[&split], "(1+j)^(3)");
    assert!(k.starts_with("誤り") && k.contains("in（"), "{k}");
    // 決まりの行が無い ij = k は、四元数の単位と読む（注は `named_values.rs`）
    assert!(kind(&[], "ij=k").contains("（真）"));
    assert!(!kind(&[], "ij=-k").contains("（真）"));
}
