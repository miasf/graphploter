//! 教科書の文と値（文書 33 の「残りの組 1（文と値）」）。答えは手計算。文は `latexToText` の出力の形。

#[path = "common/sets.rs"]
mod sets;

use graph_core::eval::Params;
use graph_core::exact::{convert::set_written, Outcome};
use sets::Sets;

/// 式で書いたスライダーの行と、定義の行のあるシート
struct Sheet {
    sets: Sets,
    written: String,
}

fn sheet(sliders: &[&str], defs: &[&str]) -> Sheet {
    let mut sets = defs.iter().fold(Sets::new().set("line=true"), |s, d| s.def(d));
    let mut params = Params::new();
    for row in sliders {
        let (name, body) = row.split_once('=').unwrap();
        let v = graph_core::equation::eval_constant_complex(body, &params).unwrap();
        params.insert(name.into(), v);
        sets = sets.slider(name, v.re);
    }
    Sheet { sets, written: sliders.join("\n") }
}

impl Sheet {
    fn read(&self, row: &str) -> Result<String, String> {
        set_written(&self.written);
        let out = self.sets.read(row);
        set_written("");
        out
    }

    #[track_caller]
    fn answer(&self, row: &str) -> &'static str {
        match self.read(row) {
            Ok(k) if k.starts_with("成り立つ（真）") => "真",
            Ok(k) if k.starts_with("成り立たない（偽）") => "偽",
            Ok(k) if k.contains("決められません") => "?",
            other => panic!("{row}: 文の答えでない: {other:?}"),
        }
    }

    #[track_caller]
    fn truths(&self, yes: &[&str], no: &[&str]) {
        for (rows, want) in [(yes, "真"), (no, "偽")] {
            for row in rows {
                assert_eq!(self.answer(row), want, "{} ; {row}: {:?}", self.written, self.read(row));
            }
        }
    }
}

// ---------------------------------------------------------------- 1 代数の数の所属

#[test]
fn a_slider_written_as_a_formula_keeps_its_number() {
    for (row, rational) in [
        ("a=sqrt(4)", true),
        ("a=sqrt(2)*sqrt(8)", true),
        ("a=(sqrt(2)+1)*(sqrt(2)-1)", true),
        ("a=sqrt(9)/7", true),
        ("a=sqrt(2)", false),
        ("a=sqrt(2)+1", false),
        ("a=surd(5,3)", false),
        ("a=π/3", false),
    ] {
        let s = sheet(&[row], &[]);
        let (yes, no) = (["a∈ℚ", "a+1/3∈ℚ", "¬(a∉ℚ)"], ["¬(a∈ℚ)", "a∈ℝ∖ℚ"]);
        if rational { s.truths(&yes[..2], &no) } else { s.truths(&no, &yes[..2]) }
    }
    // ほかの名前・ほかのスライダーを使う式
    let s = sheet(&["p=sqrt(3)", "q=p*sqrt(12)", "r=p+1"], &[]);
    s.truths(&["q∈ℚ", "q∈ℤ", "p^2∈ℕ", "r-p∈ℤ", "¬(r∈ℚ)"], &["p∈ℚ", "r∈ℚ", "¬(q∈ℤ)", "p∈ℤ"]);
}

#[test]
fn a_moved_slider_is_only_a_decimal() {
    // 動かした後の行は小数。元の数は分からない
    let mut s = sheet(&["a=sqrt(2)"], &[]);
    s.written = "a=1.4142135623730951".into();
    assert_eq!(s.answer("a∈ℚ"), "?");
    s.written = String::new();
    assert_eq!(s.answer("a∈ℚ"), "?");
    // 値の合わない式は使わない
    s.written = "a=sqrt(3)".into();
    assert_eq!(s.answer("a∈ℚ"), "?");
    // 動かしたスライダーを使う式も
    let mut s = sheet(&["b=sqrt(2)", "a=2*b"], &[]);
    s.written = "a=2*b".into();
    assert_eq!(s.answer("a∈ℚ"), "?");
}

#[test]
fn a_written_slider_is_compared_exactly() {
    let s = sheet(&["a=sqrt(2)", "b=10^(-12)", "c=@sum(k,1,∞) 1/k^2"], &[]);
    s.truths(&["a^2=2", "a^2<2+b", "@forall(x∈ℝ) x^2+a^2>=2", "6 c=π^2", "a^2=2∧a>1"], &["a^2=2+10^(-12)", "a^2<2", "@forall(x∈ℝ) x^2+a^2>=2+10^(-12)", "6 c=π^2+10^(-12)", "a^2=2∧a<1"]);
}

// ---------------------------------------------------------------- 2 文の中の無限和・極限・積分

const SUM: &str = "@sum(k,1,∞) 1/k^2";
const LIMIT: &str = "@lim(n,∞) (1+((1)/(n)))^(n)";
const AREA: &str = "@int(x,0,∞) e^(-x^2)";

#[test]
fn a_constant_series_limit_or_integral_has_its_exact_value() {
    let s = sheet(&[], &[]);
    for (e, v, w) in [(SUM, "π^2/6", "π^2/8"), (LIMIT, "e", "e^2/3"), (AREA, "sqrt(π)/2", "sqrt(π)/3")] {
        let near = format!("{v}+10^(-12)");
        s.truths(&[&format!("({e})={v}"), &format!("({e})<{near}"), &format!("({e})≠{near}")], &[&format!("({e})={near}"), &format!("({e})={w}"), &format!("({e})<{v}"), &format!("({e})≠{v}")]);
        // ∧・∨・⇒ でつないだ文
        s.truths(
            &[&format!("({e})={v}∧1<2"), &format!("({e})={near}∨1<2"), &format!("¬(({e})={near})"), &format!("({e})={near}⇒1>2")],
            &[&format!("({e})={v}∧1>2"), &format!("({e})={near}∧1<2"), &format!("({e})={near}∨1>2"), &format!("({e})={v}⇒1>2")],
        );
        // ∀・∃ の中
        s.truths(
            &[&format!("@forall(t∈ℝ) t^2+({e})>={v}"), &format!("@exists(t∈ℝ) t^2+({e})={near}")],
            &[&format!("@forall(t∈ℝ) t^2+({e})>={near}"), &format!("@exists(t∈ℝ) t^2+({e})={v}-10^(-12)")],
        );
    }
}

#[test]
fn a_statement_joined_without_coordinates_has_an_answer() {
    let s = sheet(&[], &[]);
    s.truths(&["1<2∧2<3", "sqrt(2)∉ℚ∧1<2", "sqrt(2)∈ℚ∨π>3", "¬(2<1)", "2<1⇒3<1"], &["1<2∧3<2", "sqrt(2)∈ℚ∧1<2", "sqrt(2)∈ℚ∨π<3", "¬(1<2)", "1<2⇒3<1"]);
    // 座標・決めていない名前のある行は、今までどおり
    assert!(!s.read("x>1∧y<2").unwrap().contains("成り立"));
    assert!(s.read("A∧B").unwrap().contains("命題論理"));
}

// ---------------------------------------------------------------- 6 無限の範囲の文

#[test]
fn a_telescoping_sum_is_settled_for_every_number() {
    let s = sheet(&[], &[]);
    // Σ1/(k(k+1)) = 1 − 1/(n+1)、Σ1/(k(k+2)) = 3/4 − …、Σ1/(4k²−1) = 1/2 − 1/(2(2n+1))
    for (t, top) in [("1/(k (k+1))", "1"), ("1/(k (k+2))", "3/4"), ("1/(4 k^2-1)", "1/2"), ("(1/k-1/(k+1))", "1"), ("1/(k (k+1) (k+2))", "1/4"), ("(2 k+1)/(k^2 (k+1)^2)", "1")] {
        let sum = format!("(@sum(k,1,n) {t})");
        s.truths(
            &[&format!("@forall(n∈ℕ) {sum}<{top}"), &format!("@exists(n∈ℕ) {sum}>{top}-10^(-6)"), &format!("@forall(n∈ℕ) {sum}≠{top}")],
            &[&format!("@forall(n∈ℕ) {sum}<{top}-10^(-6)"), &format!("@exists(n∈ℕ) {sum}>={top}"), &format!("@forall(n∈ℕ) {sum}<99/100*({top})")],
        );
    }
    // 名前・始まりを変えて: Σ_{j=3}^{m} 1/((j−1)j) = 1/2 − 1/m
    s.truths(&["@forall(m∈ℕ) (@sum(j,3,m) 1/((j-1) j))<1/2", "@forall(m∈ℤ) (@sum(j,3,m) 1/((j-1) j))>=0"], &["@forall(m∈ℕ) (@sum(j,3,m) 1/((j-1) j))<1/2-10^(-7)", "@forall(m∈ℕ) (@sum(j,3,m) 1/((j-1) j))=1/2-1/m"]);
    // ε–N
    s.truths(&["@forall(r∈(0,∞)) @exists(N∈ℕ) @forall(n∈ℕ∩[N,∞)) abs((@sum(k,1,n) 1/(k (k+1)))-1)<r"], &["@forall(r∈(0,∞)) @exists(N∈ℕ) @forall(n∈ℕ∩[N,∞)) abs((@sum(k,1,n) 1/(k (k+1)))-2)<r"]);
}

#[test]
fn a_sum_that_does_not_telescope_stays_open() {
    let s = sheet(&[], &[]);
    // 調和数の残る和・分母が 0 になる番号のある和は、閉じた形で言い切らない
    assert_eq!(s.answer("@forall(n∈ℕ) (@sum(k,1,n) 1/k^2)<2"), "?");
    assert_ne!(s.answer("@forall(n∈ℕ) (@sum(k,1,n) 1/((k-3) (k-4)))<100"), "真");
    assert_ne!(s.answer("@forall(n∈ℕ) (@sum(k,1,n) (k-3)/((k-3) k (k+1)))<1"), "真");
}

#[allow(dead_code)]
fn exact(sliders: &[&str], defs: &[&str], row: &str) -> Outcome {
    let params = Params::new();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse(&defs.join("\n"), &params));
    set_written(&sliders.join("\n"));
    graph_core::exact::evaluate(row, &params).outcome
}
