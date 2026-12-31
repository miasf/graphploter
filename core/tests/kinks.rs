//! 折れる関数（絶対値・符号・場合分け）の導関数と等式の ∀ の文。折れ目の点は、左右の導関数が同じときだけ微分できる。答えは手計算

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

const HALF: &str = "f(x)=@cases(x^(2), x≥0; 0)";
const SHIFTED: &str = "f(x)=@cases(x^(2), x≤1; 2x-1)";

#[test]
fn slopes_away_from_the_corner() {
    check(
        true,
        &[
            &["@forall(x∈(0,∞)) @diff(x) abs(x)=1"],
            &["@forall(x∈ℝ∖⦃0⦄) @diff(x) abs(x)=((x)/(abs(x)))"],
            &["@forall(x∈ℝ∖⦃0⦄) @diff(x) ln(abs(x))=((1)/(x))"],
            &["@forall(x∈(3,∞)) @diff(x) abs(2x-6)=2"],
            &[HALF, "@forall(x∈(0,∞)) f'(x)=2x"],
        ],
    );
    check(
        false,
        &[
            &["@forall(x∈ℝ∖⦃0⦄) @diff(x) abs(x)=1"],
            &["@forall(x∈ℝ∖⦃0⦄) @diff(x) ln(abs(x))=((1)/(abs(x)))"],
            &["@forall(x∈(2,∞)) @diff(x) abs(2x-6)=2"],
            &[HALF, "@forall(x∈(-1,∞)) f'(x)=2x"],
        ],
    );
}

#[test]
fn corners_where_the_slopes_agree() {
    check(
        true,
        &[
            &["@forall(x∈ℝ) @diff(x) (x*abs(x))=2abs(x)"],
            &[HALF, "@forall(x∈ℝ) f'(x)=x+abs(x)"],
            &[SHIFTED, "@forall(x∈[1,∞)) f'(x)=2"],
        ],
    );
    check(false, &[&["@forall(x∈ℝ) @diff(x) (x*abs(x))=2x"], &[SHIFTED, "@forall(x∈ℝ) f'(x)=2"]]);
}

/// 左右の導関数の違う点が範囲に入れば、その点が反例
#[test]
fn corners_without_a_derivative() {
    for (rows, at) in [(&["@forall(x∈ℝ) @diff(x) abs(x)= sign (x)"][..], "x = 0"), (&["@forall(x∈ℝ) @diff(x) abs(2x-6)=2 sign (x-3)"][..], "x = 3"), (&[SHIFTED, "@forall(x∈ℝ) f''(x)=1+ sign (1-x)"][..], "x = 1")] {
        let k = kind(rows);
        assert!(k.starts_with("成り立たない（偽）") && k.contains(at), "{rows:?}: {k}");
    }
}

/// 折れる中身の積分は 1 回だけ微分できる
#[test]
fn integrals_of_kinked_functions() {
    const F: &str = "F(x)=@int(t,0,x)(abs(t-1))";
    check(true, &[&[F, "@forall(x∈ℝ) F'(x)=abs(x-1)"], &["@forall(x∈ℝ) @diff(x) @int(t,0,x)(t*abs(t))=x*abs(x)"]]);
    check(false, &[&[F, "@forall(x∈ℝ) F'(x)=x-1"], &[F, "@forall(x∈ℝ) F(x)=(((x-1)^(2))/(2))"]]);
    let k = kind(&[F, "@forall(x∈ℝ) F''(x)= sign (x-1)"]);
    assert!(!k.starts_with("成り立つ（真）"), "{k}");
}

/// 折れ目で区切った積分の和: 密度（条件が |x| ≤ 1 でも）・フーリエ係数
#[test]
fn definite_integrals_of_kinked_functions() {
    const TENT: &str = "f(x)=@cases(1-abs(x), abs(x)≤1; 0, abs(x)>1)";
    check(
        true,
        &[
            &[TENT, "@int(x,-∞,∞) f(x)=1"],
            &[TENT, "@int(x,-∞,∞) x^(2) f(x)=1/6"],
            &["@forall(n∈ℕ) ((1)/(pi)) @int(x,-pi,pi)(sign (x) sin(n x))=((2(1-(-1)^(n)))/(pi n))"],
        ],
    );
    check(
        false,
        &[
            &[TENT, "@int(x,-∞,∞) f(x)=2"],
            &[TENT, "@int(x,-∞,∞) x^(2) f(x)=1/3"],
            &["@forall(n∈ℕ) ((1)/(pi)) @int(x,-pi,pi)(sign (x) sin(n x))=((4)/(pi n))"],
        ],
    );
}
