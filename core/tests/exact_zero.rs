//! ちょうど 0 の積分の真偽（文書 33 の「漸化式の ∀n と、ちょうど 0 の積分」）。答えは手計算

use graph_core::equation::{compile_with, Space};
use graph_core::eval::Params;
use graph_core::expand::{install, kind_label, notes, Defs};
use num_complex::Complex64 as C;

/// 行の答え（種類の文と注。誤りなら「誤り: 」）
fn said(src: &str, defs: &str, ps: &[(&str, f64)]) -> String {
    let params: Params = ps.iter().map(|(n, v)| (n.to_string(), C::new(*v, 0.0))).collect();
    let _d = install(Defs::parse(defs, &params));
    match graph_core::views::look(src, &params, &Space::standard(), [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, "") {
        Ok(l) => format!("{}（{}）", l.kind, notes().join("・")),
        Err(e) => match compile_with(src, &params, &Space::standard()) {
            Ok(p) => kind_label().unwrap_or_else(|| p.kind_label()),
            Err(_) => format!("誤り: {e}"),
        },
    }
}

fn all(truth: Option<bool>, rows: &[&str]) {
    for row in rows {
        let k = said(row, "", &[]);
        match truth {
            Some(true) => assert!(k.starts_with("成り立つ（真）"), "{row}: {k}"),
            Some(false) => assert!(k.starts_with("成り立たない（偽）"), "{row}: {k}"),
            None => assert!(!k.contains("（真）") && !k.contains("（偽）"), "{row}: {k}"),
        }
    }
}

/// 0 に近いだけの積分と、ちょうど 0 の積分を分ける
#[test]
fn nearly_zero_is_not_zero() {
    all(Some(false), &[
        "@int(x,-1,1)(x^3+10^(-12))=0",
        "@int(x,-1,1)(sin(x^3)+10^(-13))=0",
        "@int(t,-2,2)(sinh(t^5)-10^(-14))=0",
        "@int(x,-1,1)(x^2+10^(-13))=2/3",
        "@int(x,-1,1)(sin(x^3)+10^(-13))<0",
        // 足すと消えそうで消えない
        "@int(x,-1,1)(sin(x^3)+(1+10^(-20))-1)=0",
        "@int(x,-1,2)(x^3)=0",
        "@int(x,-pi,pi)(sin(x)^2)=0",
        "@int(x,0,pi)(cos(x)^3+10^(-15))=0",
        "@int(x,-1,1)(x^3)≠0",
    ]);
    all(Some(true), &[
        "@int(x,-1,1)(x^3+10^(-12))>0",
        "@int(x,-1,1)(x^3+10^(-12))=2*10^(-12)",
        "@int(x,-1,1)(sin(x^3)+10^(-13))>0",
        "@int(x,-1,1)(sin(x^3)+10^(-13))=2*10^(-13)",
        "@int(x,-1,1)(x^3*exp(x^2))=0",
        "@int(x,-1,1)(sin(x)/(1+x^2))=0",
        "@int(x,0,pi)(cos(x)/(2+sin(x)))=0",
        "@int(x,-1,1)(x^3+x^2)=2/3",
        "@int(x,0,2*pi)(sin(x))=0",
        "@int(x,0,2)((x-1)^3*exp((x-1)^2))=0",
        "@int(x,-1,1)(tan(x)*abs(x))=0",
    ]);
}

/// 発散する積分・広義積分を、対称だから 0 と言わない
#[test]
fn symmetry_needs_a_value_everywhere() {
    for row in ["@int(x,-1,1)(1/x)=0", "@int(x,-2,2)(tan(x))=0", "@int(x,-1,1)(1/x^3)=0"] {
        let k = said(row, "", &[]);
        assert!(k.contains("発散"), "{row}: {k}");
    }
    // a = 0 では、積分の中身に値が無い
    all(Some(false), &["@forall(a∈ℝ) @int(x,-1,1)(x/a)=0"]);
    all(Some(true), &["@forall(a∈(0,∞)) @int(x,-1,1)(x/a)=0", "@forall(a) @int(x,0,1)(x/(a^2+1))=1/(2(a^2+1))"]);
}

/// 数値でしか求まらない値は、差が許しの中でも、等しいとも大きいとも言わない
#[test]
fn close_numbers_are_not_a_proof() {
    // どちらも式では書けない積分。左右の差は 2·10⁻¹³（中身に 10⁻¹³ を足した）
    let row = "@int(x,-1,1)(exp(sin(x))+10^(-13))=@int(x,-1,1)(exp(sin(x)))";
    let k = said(row, "", &[]);
    assert!(k.starts_with("真か偽か、") && k.contains("確かめていません"), "{k}");
    let k = said(&row.replace(")=@", ")<@"), "", &[]);
    assert!(k.starts_with("真か偽か、"), "{k}");
    // 小数を書いた行も同じ。丸めた値だと言うなら ≈
    assert!(said("@int(x,0,1)(exp(-x^2))=0.746824132812427", "", &[]).starts_with("真か偽か、"));
    assert!(said("@int(x,0,1)(exp(-x^2))≈0.746824132812427", "", &[]).starts_with("成り立つ（真）"));
    assert!(said("@int(x,0,1)(exp(-x^2))=0.7468", "", &[]).starts_with("成り立たない（偽）"));
}

/// 番号・端の入った積分（直交性・フーリエ係数）
#[test]
fn integrals_with_letters() {
    all(Some(true), &[
        "@forall(m∈ℕ) @forall(n∈ℕ) @int(x,-pi,pi)(sin(m*x)*cos(n*x))=0",
        "@forall(m∈ℕ) @forall(n∈ℕ) (m≠n⇒@int(x,-pi,pi)(cos(m*x)*cos(n*x))=0)",
        "@forall(p∈ℕ) @forall(q∈ℕ) (p≠q⇒@int(t,0,2*pi)(sin(p*t)*sin(q*t))=0)",
        "@forall(n∈ℕ) @int(x,-pi,pi)(sin(n*x)^2)=pi",
        "@forall(m∈ℕ) @int(x,0,2*pi)(sin(m*x))=0",
        "@forall(m∈ℤ) @int(x,-pi,pi)(sin(m*x))=0",
        "@forall(a∈ℝ) @int(x,-a,a)(sin(x^3))=0",
        "@forall(a∈ℝ) @int(x,-a,a)(x^3*exp(x^2))=0",
        "@forall(n∈ℕ) @int(x,-pi,pi)(x^2*sin(n*x))=0",
        "@forall(x∈ℝ) @int(t,0,x)(sin(t)^2)=x/2-sin(2*x)/4",
        "@forall(x∈ℝ) @int(x,-x,x)(x^3)=0",
        "@forall(m∈ℤ) sin(m*pi)=0",
        "@forall(m∈ℤ) cos(2*m*pi)=1",
    ]);
    all(Some(false), &[
        "@forall(m∈ℕ) @forall(n∈ℕ) @int(x,-pi,pi)(cos(m*x)*cos(n*x))=0",
        // m = −n
        "@forall(m∈ℤ) @forall(n∈ℤ) (m≠n⇒@int(x,-pi,pi)(cos(m*x)*cos(n*x))=0)",
        "@forall(m∈ℤ) @int(x,-pi,pi)(cos(m*x))=0",
        "@forall(m∈ℝ) @int(x,0,2*pi)(sin(m*x))=0",
        "@forall(a∈ℝ) @int(x,-a,a)(x^2)=0",
        "@forall(m∈ℤ) cos(m*pi)=1",
        "@forall(m∈ℝ) sin(m*pi)=0",
        "@forall(m∈ℕ) @int(x,0,pi)(sin(m*x))=0",
    ]);
}

/// スライダーの整数・自作の関数の中でも同じ
#[test]
fn sliders_and_functions() {
    let ps = [("m", 2.0), ("n", 3.0)];
    let k = said("@int(x,-pi,pi)(sin(m*x)*cos(n*x))=0", "", &ps);
    assert!(k.starts_with("成り立つ（真）"), "{k}");
    let k = said("@int(x,-1,1)(f(x))=0", "f(x)=x^5*cos(x)", &[]);
    assert!(k.starts_with("成り立つ（真）"), "{k}");
    let k = said("@int(x,-1,1)(f(x)+10^(-12))=0", "f(x)=x^5*cos(x)", &[]);
    assert!(k.starts_with("成り立たない（偽）"), "{k}");
}

/// ちょうど 0 のフーリエ係数の和は 0 の直線で、「目標に届いていません」の注が無い
#[test]
fn zero_coefficients_are_quiet() {
    let defs = "a_(n)=(1/pi)*@int(t,-pi,pi)(t*cos(n*t))\nb_(n)=(1/pi)*@int(t,-pi,pi)(t*sin(n*t))";
    assert!(said("0=a_(3)", defs, &[]).starts_with("成り立つ（真）"));
    let k = said("y=@sum(n,1,5) a_(n)*cos(n*x)", defs, &[]);
    assert!(!k.contains("目標") && !k.contains("誤り"), "{k}");
    assert!(said("-1=b_(2)", defs, &[]).starts_with("成り立つ（真）"));
}

/// 定義から決まる極限は、数値の近さでなく正確に比べる
#[test]
fn limits_by_definition() {
    let floor = "f(x)=floor(x)";
    for (row, defs, want) in [
        ("( @lim(t,2,1) f(t))-( @lim(t,2,-1) f(t))=1", floor, true),
        ("( @lim(t,-3,1) f(t))+( @lim(t,-3,-1) f(t))=-7", floor, true),
        ("( @lim(t,2,1) f(t))-( @lim(t,2,-1) f(t))=1+10^(-12)", floor, false),
        ("( @lim(t,2,1) ceil(t))-( @lim(t,2,-1) ceil(t))=1", "", true),
        ("( @lim(t,1,-1) (t^(2)+floor(t)))+( @lim(t,1,1) floor(t))=2", "", true),
        ("@lim(x,∞) @int(t,-∞,x)(e^(-t^(2)))=sqrt(pi)", "", true),
        ("@lim(x,∞) @int(t,-∞,x)(e^(-t^(2)))=sqrt(pi)+10^(-13)", "", false),
        ("@lim(x,-∞) @int(t,x,0)(e^(t))=1", "", true),
        ("@at(@laplace(t)(f),x,2)=@int(t,0,∞)(f(t)*e^(-2*t))", "f(x)=x^2+1", true),
        ("@at(@laplace(t)(f),x,2)=@int(t,0,∞)(f(t)*e^(-2*t))+10^(-12)", "f(x)=x^2+1", false),
    ] {
        let k = said(row, defs, &[]);
        assert!(k.starts_with(if want { "成り立つ（真）" } else { "成り立たない（偽）" }), "{row}: {k}");
    }
    let k = said("( @lim(t,a,1) f(t))-( @lim(t,a,-1) f(t))=1", floor, &[("a", 2.0)]);
    assert!(k.starts_with("成り立つ（真）") && k.contains("a = 2 のとき"), "{k}");
}
