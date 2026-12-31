//! 端や中身に文字のある積分の文: 極をまたぐ端・母数での微分・正と負で違う値・端の入れ替え・動く文字の名前のぶつかり・無限遠での値。
//! 真の行には、少しだけ違う偽の行を付ける。答えは手計算

#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn kind(lines: &[&str]) -> String {
    match Sheet::new(lines).set("line", true).read(lines.len() - 1) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

fn check(truth: bool, rows: &[&[&str]]) {
    let want = if truth { "成り立つ（真）" } else { "成り立たない（偽）" };
    let bad: Vec<String> = rows.iter().map(|r| (r, kind(r))).filter(|(_, k)| !k.starts_with(want)).map(|(r, k)| format!("{r:?}: {k}")).collect();
    assert!(bad.is_empty(), "{want} のはず:\n{}", bad.join("\n"));
}

/// 端の間に極があれば、積分は発散する（前は、正の点だけを試して「真」と答えていた）
#[test]
fn poles_between_the_ends() {
    let same = |f: &str, set: &str| format!("@forall(a∈{set}) @forall(b∈{set}) @int(x,a,b)({f})=-@int(x,b,a)({f})");
    for f in ["(1)/(x^(2))", "(1)/((x-5)^(2))", "(1)/(x)"] {
        check(false, &[&[&same(f, "ℝ")]]);
        check(true, &[&[&same(f, if f.contains('5') { "(5,∞)" } else { "(0,∞)" })]]);
    }
    check(true, &[&["@forall(a∈(0,∞)) @forall(b∈(0,∞)) @int(x,a,b)((1)/(x^(2)))=(1)/(a)-(1)/(b)"]]);
}

#[test]
fn ends_of_one_integrand() {
    let f = |a: &str, b: &str| format!("@int(x,{a},{b})(e^(-x^(2)))");
    let all = "@forall(a∈ℝ) @forall(b∈ℝ)";
    check(true, &[
        &[&format!("{all} {}=-{}", f("a", "b"), f("b", "a"))],
        &[&format!("{all} @forall(c∈ℝ) {}+{}={}", f("a", "b"), f("b", "c"), f("a", "c"))],
        &[&format!("{all} {}={}-{}", f("a", "b"), f("0", "b"), f("0", "a"))],
    ]);
    check(false, &[
        &[&format!("{all} {}={}", f("a", "b"), f("b", "a"))],
        &[&format!("{all} @forall(c∈ℝ) {}+{}={}", f("a", "b"), f("b", "c"), f("c", "a"))],
    ]);
}

#[test]
fn rates_by_a_letter() {
    const I: &str = "I(a)=@int(x,0,∞)(e^(-ax))";
    const S: &str = "S(x)=@int(t,1,x)((1)/(t))";
    check(true, &[
        &[I, "@forall(a∈(0,∞)) I'(a)=-(1)/(a^(2))"],
        &[I, "@forall(a∈(0,∞)) I''(a)=(2)/(a^(3))"],
        &["@forall(a∈(0,∞)) @diff(a) @int(x,0,∞)(e^(-ax))=-(1)/(a^(2))"],
        &[S, "@forall(x∈(0,∞)) S'(x)=(1)/(x)"],
        &["S(x)=@int(t,0,x)((sin(t))/(t))", "@forall(x∈(0,∞)) S'(x)=(sin(x))/(x)"],
    ]);
    check(false, &[
        &[I, "@forall(a∈(0,∞)) I'(a)=(1)/(a^(2))"],
        &[S, "@forall(x∈(0,∞)) S'(x)=-(1)/(x)"],
        &[S, "@forall(x∈ℝ) S'(x)=(1)/(x)"],
    ]);
    // 発散する積分から始まる関数の導関数を、真と言わない
    let k = kind(&["S(x)=@int(t,0,x)((1)/(t))", "@forall(x∈(0,∞)) S'(x)=(1)/(x)"]);
    assert!(!k.starts_with("成り立つ（真）"), "{k}");
}

#[test]
fn both_signs() {
    let row = |set: &str, right: &str| format!("@forall(a∈{set}) @int(x,-∞,∞)((1)/(x^(2)+a^(2)))={right}");
    check(true, &[&[&row("ℝ∖⦃0⦄", "(pi)/(abs(a))")], &[&row("(-∞,0)", "-(pi)/(a)")], &[&row("(0,∞)", "(pi)/(a)")]]);
    check(false, &[&[&row("ℝ∖⦃0⦄", "(pi)/(a)")], &[&row("(-∞,0)", "(pi)/(a)")]]);
}

/// ∀ の文字と、積分の中で動く文字が同じ名前
#[test]
fn letters_of_the_same_name() {
    const E: &str = "E(x)=@int(t,0,x)(e^(-t^(2)))";
    const G: &str = "g(x)=@int(t,0,1)(xt)";
    check(true, &[&[E, "@forall(t∈ℝ) E(-t)=-E(t)"], &[E, "@lim(t,∞) E(t)=(sqrt(pi))/(2)"], &[G, "@forall(t∈ℝ) g(t)=(t)/(2)"]]);
    check(false, &[&[E, "@forall(t∈ℝ) E(-t)=E(t)"], &[G, "@forall(t∈ℝ) g(t)=(1)/(3)"]]);
}

#[test]
fn slow_limits() {
    const S: &str = "S(x)=@int(t,0,x)((sin(t))/(t))";
    check(true, &[&[S, "@lim(x,∞) S(x)=(pi)/(2)"], &["@lim(x,∞) @int(t,0,x)((sin(t))/(t))=(pi)/(2)"]]);
    check(false, &[&[S, "@lim(x,∞) S(x)=pi"]]);
    // 振動して収束しない
    let k = kind(&["@lim(x,∞) @int(t,0,x)(sin(t))=1"]);
    assert!(!k.starts_with("成り立つ"), "{k}");
}

/// 直交多項式・逆三角関数の倍角・原始根（$\cos(3\arccos x)$ は多項式、指数だけに出る番号はくり返しの 1 周分）
#[test]
fn chebyshev_and_primitive_roots() {
    const H: &str = "H_(n)(x)=(-1)^(n)e^(x^(2)) @diff(x,n) e^(-x^(2))";
    let units = |n: u32| format!("(ℤ/{n}ℤ)^(×)");
    let root = |n: u32| format!("@exists(g∈{0}) @forall(a∈{0}) @exists(k∈ℤ) a=g^(k)", units(n));
    check(true, &[
        &["@forall(x∈[-1,1]) cos(3acos(x))=4x^(3)-3x"],
        &["@forall(x∈[-1,1]) sin(2acos(x))=2x*sqrt(1-x^(2))"],
        &["@forall(x∈ℝ) sin(2atan(x))=(2x)/(1+x^(2))"],
        &[&root(7)],
        &[&root(9)],
    ]);
    check(false, &[&["@forall(x∈[-1,1]) cos(3acos(x))=4x^(3)+3x"], &["@forall(x∈ℝ) cos(2atan(x))=(1+x^(2))/(1-x^(2))"], &[&root(8)]]);
    // 底が数のとき・初めの段を先に書いた関数の列
    let powers = |g: u32| format!("@forall(a∈(ℤ/7ℤ)^(×)) @exists(k∈ℤ) a={g}^(k)");
    check(true, &[&[&powers(3)]]);
    check(false, &[&[&powers(2)]]);
    for first in ["T_0(x)=1, T_1(x)=x, T_(n+1)(x)=2xT_(n)(x)-T_(n-1)(x)", "F_0(x)=1, F_1(x)=x, F_(n+1)(x)=2xF_(n)(x)-F_(n-1)(x), n>=1"] {
        let f = &first[..1];
        let (yes, no) = (format!("@forall(x) {f}_3(x)=4x^(3)-3x"), format!("@forall(x) {f}_3(x)=4x^(3)+3x"));
        check(true, &[&[first, &yes]]);
        check(false, &[&[first, &no]]);
    }
    let k = kind(&[H, "@int(x,-∞,∞)(H_(2)(x)^(2)e^(-x^(2)))=4sqrt(pi)"]);
    assert!(k.starts_with("成り立たない（偽）"), "{k}");
}
