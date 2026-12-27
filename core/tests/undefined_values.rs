//! 値の無い行に、何が起きたかを言う（`core/src/limits_state/undefined.rs`）: $f(z)=\frac1z$ の $f(0)$・$f(\infty)$。
//! 続けて、$y$ の決まっていない $\frac d{dx}(y^2)$（`core/src/derivatives/total.rs`）

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn sheet(defs: &[&str]) -> Sets {
    defs.iter().fold(Sets::new(), |s, d| s.def(d))
}

fn kind(defs: &[&str], row: &str) -> String {
    sheet(defs).read(row).unwrap_or_else(|e| format!("誤り: {e}"))
}

#[track_caller]
fn says(defs: &[&str], row: &str, words: &[&str]) {
    let k = kind(defs, row);
    for w in words {
        assert!(k.contains(w), "{defs:?} {row}: {k}（{w} が無い）");
    }
}

#[test]
fn division_by_zero_and_infinity() {
    let inverse = &["f(z)=((1)/(z))"][..];
    says(inverse, "f(0)", &["0 で割る", "ℂ̂ では f(0) = ∞"]);
    says(inverse, "f(∞)", &["∞ は数ではない", "ℂ̂ では f(∞) = 0"]);
    // 名前・文字を変えても
    says(&["g(w)=((3w+1)/(w-2))"], "g(2)", &["w = 2 では 0 で割る", "ℂ̂ では g(2) = ∞"]);
    says(&["g(w)=((3w+1)/(w-2))"], "g(∞)", &["ℂ̂ では g(∞) = 3"]);
    says(&["h(z)=((1)/(z^(2)+1))"], "h(i)", &["0 で割る", "ℂ̂ では h(i) = ∞"]);
    says(&["p(z)=z^(2)"], "p(∞)", &["ℂ̂ では p(∞) = ∞"]);
    // 向きで行き先が違う
    says(&["f(z)=e^(z)"], "f(∞)", &["近づき方で行き先が違う"]);
    says(&["f(z)=((conj(z))/(z))"], "f(0)", &["0/0", "近づき方で行き先が違う"]);
    // 0/0 は、極限があれば言う
    says(&["f(z)=((sin z)/(z))"], "f(0)", &["0/0", "極限は 1"]);
    says(&["f(x)=((sin x)/(x))"], "f(0)", &["0/0", "極限は 1"]);
    // 実数の関数に、複素平面の話はしない
    let real = kind(&["f(x)=((1)/(x))"], "f(0)");
    assert!(real.contains("0 で割る") && !real.contains("ℂ̂"), "{real}");
    says(&[], "((1)/(0))", &["0 で割っている"]);
    says(&[], "((0)/(0))", &["0/0"]);
    // 値のある行には、何も足さない
    for (d, row) in [("f(z)=((1)/(z))", "f(2)"), ("f(x)=x^(2)", "f(0)"), ("f(z)=((1)/(z))", "f(i)"), ("f(x)=((1)/(x))", "f(∞)")] {
        let k = kind(&[d], row);
        assert!(!k.contains("割る") && !k.contains("∞ は数"), "{d} {row}: {k}");
    }
}

#[test]
fn equations_on_the_extended_plane() {
    // pa1: ℂ̂ の上の写像と宣言したとき（画面が付ける印 `@sphere`）だけ、∞ も値。宣言が無ければ「定義されません」
    let inverse = "f(z)=((1)/(z)) @sphere";
    let moebius = "f(z)=((z+1)/(z-1)) @sphere";
    for (def, yes, no) in [
        (inverse, "f(0)=∞", "f(0)=0"),
        (inverse, "f(∞)=0", "f(∞)=1"),
        (moebius, "f(1)=∞", "f(1)=2"),
        (moebius, "f(∞)=1", "f(∞)=-1"),
        ("f(z)=z^(2) @sphere", "f(∞)=∞", "f(∞)=0"),
    ] {
        assert!(kind(&[def], yes).starts_with("成り立つ（真）"), "{def} {yes}: {}", kind(&[def], yes));
        assert!(kind(&[def], no).starts_with("成り立たない（偽）"), "{def} {no}: {}", kind(&[def], no));
    }
    // 実数の関数・行き先の決まらない関数では、真とも偽とも言わず、理由を言う
    for (def, row) in [("f(x)=((1)/(x))", "f(0)=∞"), ("f(x)=((1)/(x))", "f(0)=0"), ("f(z)=((conj(z))/(z))", "f(0)=1")] {
        let k = kind(&[def], row);
        assert!(k.starts_with("誤り") && k.contains("0 で割る") | k.contains("0/0"), "{def} {row}: {k}");
    }
}

/// 画面は、∂ でない d/dx に印の空白を付けて送る
#[test]
fn derivative_of_a_letter_that_is_not_given() {
    // 行に y′・dy/dx・y(x) がある、ほかの行に y = y(x) がある: y は x の関数
    for (defs, yes, no) in [
        (&[][..], "@diff( x) (y^(2))=2yy'", "@diff( x) (y(x)^(2))=y(x)y(x)"),
        (&[], "@diff( x) (y^(2))=2y @diff(x) y", "@diff( x) (y(x)^(3))=3y(x)^(2)"),
        (&["y=y(x)"], "@diff( x) (y^(3))=3y^(2)y'", "@diff( x) (y(x)^(2))=2y(x)"),
        (&[], "@diff( x) (xy)=y+xy'", "@diff( x) (xy(x))=y(x)"),
        (&[], "@diff( x) (sin y)=y' cos y", "@diff( x) (sin(y(x)))=cos(y(x))"),
    ] {
        assert!(kind(defs, yes).starts_with("成り立つ（真）"), "{defs:?} {yes}: {}", kind(defs, yes));
        assert!(!kind(defs, no).contains("（真）"), "{defs:?} {no}: {}", kind(defs, no));
    }
    says(&["y=y(x)"], "@diff( x) (y^(2))", &["2y(x)y′(x)", "x の関数と読みました"]);
    // どの関数でも成り立つわけではない等式は、y を決める微分方程式
    says(&[], "@diff( x) (y^(2))=2xy'", &["微分方程式", "x の関数と読みました"]);
    // ほかの行に y = x³
    let cube = &["y=x^(3)"][..];
    let v = sheet(cube);
    for (row, x) in [("@diff( x) (y^(2))", "6x^(5)"), ("@diff(x) ((x^(3))^(2))", "6x^(5)")] {
        v.same(&format!("z={row}"), &format!("z={x}"));
    }
    assert!(kind(cube, "@diff( x) (y^(2))=6x^(5)").starts_with("成り立つ（真）"), "{}", kind(cube, "@diff( x) (y^(2))=6x^(5)"));
    assert!(kind(cube, "@diff( x) (y^(2))=2y").contains("（偽）"), "{}", kind(cube, "@diff( x) (y^(2))=2y"));
    // どこにも書いていなければ、関係しない文字と読んだと言う。∂ は、いつも 0 で、何も言わない
    says(&[], "@diff( x) (y^(2))", &["y は x に関係しない文字と読みました"]);
    for row in ["@diff(x) (y^(2))", "@diff(x) (x^(2))"] {
        assert!(!kind(&[], row).contains("読みました"), "{row}: {}", kind(&[], row));
    }
    assert_eq!(Sets::new().mesh("@diff(x) (y^(2))").values()[5], 0.0);
}
