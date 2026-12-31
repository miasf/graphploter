//! 端の動く積分 $F(x)=\int_a^{u(x)}f(t)\,dt$ の文（基本定理・奇偶・無限遠での値）と、端で発散する積分・erf の等式。
//! 答えは手計算。真の行には、少しだけ違う偽の行を付ける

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

const E: &str = "E(x)=@int(t,0,x)(e^(-t^(2)))";
const PHI: &str = "{Phi}(x)=((1)/(sqrt(2pi))) @int(t,-∞,x)(e^(-t^(2)/2))";

#[test]
fn the_fundamental_theorem() {
    check(
        true,
        &[
            &["@forall(x∈ℝ) @diff(x) @int(t,0,x)(e^(-t^(2)))=e^(-x^(2))"],
            &["@forall(x∈ℝ) @diff(x) @int(t,x,x^(2))(cos(t^(2)))=2x*cos(x^(4))-cos(x^(2))"],
            &[E, "@forall(x∈ℝ) E'(x)=e^(-x^(2))"],
            &[E, "@forall(x∈ℝ) E(-x)=-E(x)"],
            &[E, "@lim(x,∞) E(x)=((sqrt(pi))/(2))"],
            &[PHI, "@forall(x∈ℝ) {Phi}(-x)=1-{Phi}(x)"],
            &[PHI, "@lim(x,∞) {Phi}(x)=1"],
        ],
    );
    check(
        false,
        &[
            &["@forall(x∈ℝ) @diff(x) @int(t,x,x^(2))(cos(t^(2)))=2x*cos(x^(4))+cos(x^(2))"],
            &[E, "@forall(x∈ℝ) E(-x)=E(x)"],
            &[E, "@lim(x,∞) E(x)=sqrt(pi)"],
            &[PHI, "@forall(x∈ℝ) {Phi}(-x)=-{Phi}(x)"],
        ],
    );
}

/// 折れる中身・跳ぶ中身。範囲によって式の形が変わる
#[test]
fn integrands_with_corners_and_jumps() {
    check(
        true,
        &[
            &["@forall(x∈ℝ) @int(t,0,x)(abs(t))=((x*abs(x))/(2))"],
            &["@forall(x∈(0,∞)) @int(t,0,x)(abs(t))=((x^(2))/(2))"],
            &["@forall(x∈ℝ) @diff(x) @int(t,0,x)(abs(t))=abs(x)"],
        ],
    );
    check(false, &[&["@forall(x∈ℝ) @int(t,0,x)(abs(t))=((x^(2))/(2))"], &["@forall(x∈ℝ) @diff(x) @int(t,0,x)(floor(t))=floor(x)"]]);
    assert!(kind(&["@forall(x∈ℝ) @diff(x) @int(t,0,x)(floor(t))=floor(x)"]).contains("反例: x = 0"));
}

#[test]
fn the_error_function_and_its_definition() {
    check(
        true,
        &[
            &["@forall(x∈ℝ) erf(x)=((2)/(sqrt(pi))) @int(t,0,x)(e^(-t^(2)))"],
            &["@forall(x∈ℝ) @diff(x) erf(x)=((2)/(sqrt(pi)))e^(-x^(2))"],
            &["@forall(x∈ℝ) erf(-x)=-erf(x)"],
            &["@forall(x∈ℝ) erf(x)=1- erfc(x)"],
        ],
    );
    check(
        false,
        &[
            &["@forall(x∈ℝ) erf(x)=((1)/(sqrt(pi))) @int(t,0,x)(e^(-t^(2)))"],
            &["@forall(x∈ℝ) erf(-x)=erf(x)"],
            &["@forall(x∈ℝ) erf(x)=1+ erfc(x)"],
        ],
    );
}

/// 端で発散する積分。右端の近くは $1-t$ の丸めで 10⁻⁸ ずれるので、数値の差だけで偽としない
#[test]
fn beta_integrals() {
    check(
        true,
        &[
            &["@int(t,0,1)(((1)/(sqrt(t(1-t)))))=pi"],
            &["@int(t,2,5)(((1)/(sqrt((t-2)(5-t)))))=pi"],
            &["@int(t,0,1)(t^(-1/3)(1-t)^(-2/3))=((2pi)/(sqrt(3)))"],
            &["@int(t,0,1)(t^(1/2)(1-t)^(1/2))=((pi)/(8))"],
        ],
    );
    check(false, &[&["@int(t,0,1)(t^(1/2)(1-t)^(1/2))=((pi)/(4))"], &["@int(t,0,1)(t^(-1/3)(1-t)^(-2/3))=((2pi)/(sqrt(3)))+0.1"]]);
    // 真と示した行に、誤差の注は付けない
    assert!(!kind(&["@int(t,0,1)(t^(-1/3)(1-t)^(-2/3))=((2pi)/(sqrt(3)))"]).contains("誤差"));
    // 閉じた形の無い等しい式も、偽にはしない
    let k = kind(&["@int(t,0,1)(((t^(-1/3)(1-t)^(-2/3))/(1+t)))=((2pi)/(sqrt(3)))*2^(-2/3)"]);
    assert!(!k.starts_with("成り立たない"), "{k}");
}

/// べき級数の中心での値（0⁰=1 の項だけ）
#[test]
fn power_series_at_the_centre() {
    check(true, &[&["@sum(k,0,∞) (((-1)^(k))/((k!)^(2)))*0^(2k)=1"], &["@sum(n,0,∞) 0^(2n+1)=0"]]);
    check(false, &[&["@sum(k,0,∞) (((-1)^(k))/((k!)^(2)))*0^(2k)=2"]]);
}

/// $g(x)=\sum x^n$ は定義の行。同じ関数の 2 行目は主張
#[test]
fn a_series_that_defines_a_function() {
    for row in ["g(x)=@sum(n,0,∞) x^(n)", "g(x)=@sum(n,0,∞) x^(n)/n!"] {
        assert!(kind(&[row]).starts_with("g の定義"), "{row}: {}", kind(&[row]));
    }
    check(true, &[&["g(x)=((1)/(1-x))", "g(x)=@sum(n,0,∞) x^(n)"]]);
}
