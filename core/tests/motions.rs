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

/// 決めた量の無い、関数の値だけの食い違いは、その関数への条件なので偽と言わない。決まった関数の積分の値は、自由な文字ではない
#[test]
fn equations_for_functions_are_not_false() {
    for rows in [&["f'(x)=kf(x)", "f''(x)=kf(x)"][..], &["@div {vec_F} =f", "@div (g {vec_F} )= @grad g* {vec_F}"], &["@diff(x) u=f'(x)"], &["F(x)= @int(x)(((1)/(2+cos x)))", "F(2pi)-F(0)=((2pi)/(sqrt(3)))"]] {
        let k = kind(rows);
        assert!(!k.contains("（偽）"), "{rows:?}: {k}");
    }
}

/// ほかの段の書き方: シュワルツ微分 {f,x}、固定する文字の添字、2 階の偏導関数が原点で食い違う関数
#[test]
fn other_readings_stay() {
    let k = kind(&["f(x)=e^(x)", "⦃f,x⦄=-((1)/(2))"]);
    assert!(k.contains("（真）") && !k.contains("ポアソン"), "{k}");
    let k = kind(&["f(x,y)=x^(2)+y^(2)", "u(x,y)=x+y", "@falling(@diff(x) f(x,s-x),s) =4x-2s"]);
    assert!(k.contains("（真）"), "{k}");
    let k = kind(&["f(x,y)= @cases(((xy(x^(2)-y^(2)))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))", "f_(xy)=f_(yx)"]);
    assert!(k.contains("（偽）"), "{k}");
}

/// (fg)'(x) の (x) は点。波括弧の中が数だけなら集合
#[test]
fn values_of_derivatives_of_groups() {
    let k = kind(&["f(x)=-x sin ((x))", "g(x)=(-3x-3)^(3)", "(fg)'(x)=f'(x)g(x)+f(x)g'(x)"]);
    assert!(k.contains("（真）"), "{k}");
    let k = kind(&["f(x)=x^(3)+3x", "(f^(-1))'(4)=((1)/(f'(1)))"]);
    assert!(k.contains("（真）"), "{k}");
    let k = kind(&["A⋆B=(A∪B)∖(A∩B)", "⦃1,2⦄⋆⦃2,3⦄=⦃1,2⦄"]);
    assert!(k.contains("（偽）"), "{k}");
}

/// 系の行・求める方程式の行は、図のまま。極座標の式のラプラシアンは、極座標の段
#[test]
fn systems_and_polar_rows_stay() {
    for rows in [&["H(q,p)=(p^(2))/(2)+(q^(2))/(2)", "q'= @diff(p) H , p'=- @diff(q) H"], &["B=⟦0,1;2,0⟧", "@diff(t) {vec_u} =B {vec_u}"]] {
        let k = kind(rows);
        assert!(!k.contains("成り立"), "{rows:?}: {k}");
    }
    let k = kind(&["f(r,theta)=r^(3) cos(2 theta)+r", "@lap f=5r cos(2 theta)+((1)/(r))"]);
    assert!(k.contains("（真）"), "{k}");
}

/// 画面は y(x)=… の行を 2 つの形で渡す。決めていない f の ∂f/∂x は 0 ではない
#[test]
fn rows_as_the_screen_sends_them() {
    let y = ["y=Ce^(-x)+x-1", "y(x)=Ce^(-x)+x-1"];
    for (row, want) in [("y'+y=x", 'T'), ("y'+y=x-1", 'F'), ("y(0)=C-1", 'T'), ("y(0)=C+1", 'F')] {
        let k = kind(&[y[0], y[1], row]);
        assert_eq!(truth(&k), want, "{row}: {k}");
    }
    assert!(kind(&["P= @diff(x) f"]).contains("変数 'f' はここでは使えません"));
}

/// 偏微分の順の入れ替え: f を、x・y によらない文字と読んで 0=0 にしない
#[test]
fn mixed_partials_without_arguments() {
    for (row, want) in [("@diff(x) @diff(y) f = @diff(y) @diff(x) f", 'T'), ("@diff(x) @diff(y) f = - @diff(y) @diff(x) f", 'F'), ("@diff(x) @diff(y) u = @diff(y) @diff(x) u", 'T'), ("@diff(x) @diff(x) f = @diff(y) @diff(y) f", 'U')] {
        let k = kind(&[row]);
        assert_eq!(truth(&k), want, "{row}: {k}");
    }
}

/// 作用素の積 (∂_x+x)(∂_x-x)f は、順を替えると違う
#[test]
fn products_of_operators_are_not_swapped() {
    let (one, two) = ("( @diff(x) +x)( @diff(x) -x)f", "( @diff(x) -x)( @diff(x) +x)f");
    let k = kind(&[&format!("{one}={two}")]);
    assert!(!k.contains("（真）"), "{k}");
    let k = kind(&["f(x)=Ae^(x^(2)/2)", "( @diff(x) +x)f=0"]);
    assert!(!k.contains("（真）"), "{k}");
}
