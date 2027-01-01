//! 微分方程式・ベクトル解析・物理の式の、教科書の書き方のままの行（core/src/textbook/motions.rs・boundary_theorems.rs・jets.rs）。
//! 行は tests/data/motions.txt: `T|`（真）・`F|`（偽）・`U|`（決められないと言うべき行）の後に、前の行を ` ; ` で区切って並べる。答えは手計算

#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn kind(rows: &[&str]) -> String {
    match Sheet::new(rows).set("line", true).read(rows.len() - 1) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

/// 真・偽。微分方程式の図の行は、解かどうかの注
fn truth(kind: &str) -> char {
    if kind.contains("この方程式の解ではありません") || kind.contains("成り立たない（偽）") || kind.contains("恒等式としては偽") {
        'F'
    } else if kind.contains("成り立つ（真）") || kind.contains("この方程式の解です") {
        'T'
    } else {
        'U'
    }
}

fn check(part: usize, parts: usize) {
    let lines: Vec<&str> = include_str!("data/motions.txt").lines().filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
    let bad: Vec<String> = lines
        .iter()
        .enumerate()
        .filter(|(k, _)| k % parts == part)
        .filter_map(|(_, l)| {
            let (want, row) = l.split_once('|').expect("T|・F|・U|");
            let rows: Vec<&str> = row.split(" ; ").collect();
            let got = kind(&rows);
            let right = want.starts_with(truth(&got)) && !got.starts_with("誤り");
            (!right).then(|| format!("{l}\n    {got}"))
        })
        .collect();
    assert!(bad.is_empty(), "{} 行が違う:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn rows_1() {
    check(0, 4);
}

#[test]
fn rows_2() {
    check(1, 4);
}

#[test]
fn rows_3() {
    check(2, 4);
}

#[test]
fn rows_4() {
    check(3, 4);
}

/// 条件の行が無いときは、真とも偽とも言わず、足りない行を書く
#[test]
fn missing_conditions() {
    let k = kind(&["E=((1)/(2))mv^(2)+mgh", "@diff(t) E =0"]);
    assert!(k.contains("決められません") && k.contains('v') && k.contains('h'), "{k}");
}

/// 反例の場は、条件の行を満たす
#[test]
fn counterexample_fields() {
    let k = kind(&["@div {vec_E} =((rho)/({varepsilon}_0))", "@intset((x,y,z),(x,y,z)∈∂(V); {vec},{d_S})({vec_E}) = {varepsilon}_0 @intset((x,y,z),(x,y,z)∈V; {d_V})(rho)"]);
    assert!(k.contains("成り立たない（偽）") && k.contains("左 − 右"), "{k}");
}

/// 波括弧の集合は、今までどおり集合
#[test]
fn sets_stay_sets() {
    for rows in [&["A=⦃1,2⦄"][..], &["⦃1,2⦄=⦃2,1⦄"], &["⦃a,b⦄=⦃b,a⦄"], &["A=⦃1,2⦄", "B=⦃2,3⦄", "A∩B=⦃2⦄"]] {
        let k = kind(rows);
        assert!(!k.contains("ポアソン") && !k.starts_with("誤り"), "{rows:?}: {k}");
    }
}

/// 場の方程式を並べただけの行は、前の行から出なくても、偽と言わない（マクスウェル・コーシー・リーマン・ポアソンの方程式）
#[test]
fn laws_are_not_false() {
    let maxwell = ["@div {vec_E} =0", "@div {vec_B} =0", "@rot {vec_E} =-((∂ {vec_B})/(∂t))", "@rot {vec_B} =((1)/(c^(2)))((∂ {vec_E})/(∂t))"];
    let others: [&[&str]; 4] = [&["u_(x)=v_(y)", "u_(y)=-v_(x)"], &["{vec_E} =- @grad phi", "@div {vec_E} =((rho)/({varepsilon}_0))"], &["u_(t)=ku_(xx)", "u_(xx)=0"], &["@rot {vec_F} = 0", "@div {vec_F} =0"]];
    for rows in (2..=4).map(|n| &maxwell[..n]).chain(others) {
        let k = kind(rows);
        assert!(!k.contains("（偽）"), "{rows:?}: {k}");
    }
}

/// ∇ を重ねた公式の主張は、条件を満たす場の反例で偽
#[test]
fn nested_operators_are_claims() {
    for rows in [&["@div {vec_u} =0", "@rot ( @rot {vec_u} )= @lap {vec_u}"], &["@rot {vec_F} =0", "@grad ( @div {vec_F} )=- @lap {vec_F}"], &["@lap f=g", "@grad ( @lap f)=0"]] {
        let k = kind(rows);
        assert!(k.contains("（偽）"), "{rows:?}: {k}");
    }
}

/// g=h∘f の g(-x) の中の f(-x) は、f(x) とは別の値
#[test]
fn composed_values_move() {
    let k = kind(&["f(-x)=-f(x)", "g(x)=h(f(x))", "g(-x)=g(x)"]);
    assert!(k.contains("（偽）"), "{k}");
    let k = kind(&["f(-x)=f(x)", "g(x)=h(f(x))", "g(-x)=g(x)"]);
    assert!(!k.contains("（偽）"), "{k}");
}

/// 値の決まりの行 D(e_1,e_2)=1 は、2 変数の関数の定義ではない（交代性の行は、性質の行のまま）
#[test]
fn alternating_rows_stay_properties() {
    let k = kind(&["D(au+bv,w)=a D(u,w)+b D(v,w)", "D(e_1,e_2)=1", "D(u,v)=-D(v,u)"]);
    assert!(k.contains("D の性質"), "{k}");
}
