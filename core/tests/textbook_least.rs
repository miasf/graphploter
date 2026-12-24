//! 始めの元と、閉じている演算で作る集合 ⋂{K ⊆ ℝ ∣ 0 ∈ K, ∀x ∈ K (x + 1 ∈ K)}（文書 34 の NS7 の E）。答えは手計算。

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

#[track_caller]
fn truths(s: &Sets, rows: &[(&str, bool)]) {
    for (row, v) in rows {
        let got = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!(got.contains(if *v { "（真）" } else { "（偽）" }), "{row}: {got}");
    }
}

/// `conds` の集合の、入る数・入らない数・等しい集合・等しくない集合。名前を付けても、直に書いても同じ
#[track_caller]
fn made(conds: &str, yes: &[&str], no: &[&str], same: &[&str], other: &[&str]) {
    let text = format!("@capof ⦃K⊆ℝ∣{conds}⦄");
    let named = Sets::new().def(&format!("N= {text}"));
    for (list, v) in [(yes, true), (no, false)] {
        for p in list {
            truths(&named, &[(&format!("{p}∈N"), v)]);
            truths(&Sets::new(), &[(&format!("{p}∈{text}"), v)]);
        }
    }
    for (list, v) in [(same, true), (other, false)] {
        for s in list {
            truths(&Sets::new(), &[(&format!("{text}={s}"), v)]);
        }
    }
}

const PLUS: &str = "@forall(x∈K) x+1∈K";
const TWO: &str = "@forall(x∈K) @forall(y∈K)";

#[test]
fn inductive_sets() {
    made(&format!("0∈K, {PLUS}"), &["0", "5", "1000"], &["-1", "1/2"], &["(ℤ∩[0,∞))", "⦃0,1,2,…⦄"], &["ℕ", "ℤ"]);
    made(&format!("1∈K, {PLUS}"), &["1", "7"], &["0"], &["ℕ"], &["(ℤ∩[0,∞))"]);
    // 書き方・順番・2 つの始めの元
    made(&format!("{PLUS}, 0∈K"), &["5"], &["-1"], &["(ℤ∩[0,∞))"], &["ℕ"]);
    made(&format!("0∈K∧ {PLUS}"), &["5"], &["-1"], &["(ℤ∩[0,∞))"], &["ℕ"]);
    made(&format!("0∈K, 1/2∈K, {PLUS}"), &["1/2", "7/2", "3"], &["1/3", "-1/2"], &["⦃((k)/(2))∣(k∈ℤ)∧(k>=0)⦄"], &["(ℤ∩[0,∞))"]);
    made("0∈K, @forall(x∈K) (x+1∈K∧x-1∈K)", &["-7", "7"], &["1/2"], &["ℤ"], &["ℕ"]);
    made("5∈K, @forall(x∈K) x-2∈K", &["5", "-101"], &["4", "7"], &["⦃5,3,1,…⦄"], &["⦃5,4,3,…⦄"]);
}

#[test]
fn groups_and_semigroups() {
    made(&format!("1∈K, {TWO} x-y∈K"), &["-3", "0", "8"], &["1/2"], &["ℤ"], &["ℕ"]);
    // 6 と 10 の差で作れるのは 2 の倍数
    made(&format!("6∈K, 10∈K, {TWO} x-y∈K"), &["2", "-4"], &["3"], &["⦃2k∣k∈ℤ⦄"], &["ℤ"]);
    // 1/2 と 1/3 なら 1/6 の倍数
    made(&format!("1/2∈K, 1/3∈K, {TWO} x-y∈K"), &["1/6", "-5/6"], &["1/12", "1/4"], &["⦃((k)/(6))∣k∈ℤ⦄"], &["ℤ"]);
    made(&format!("1∈K, {TWO} x+y∈K"), &["1", "9"], &["0", "-1"], &["ℕ"], &["ℤ"]);
    // 3 と 5 の和で作れない正の整数は 1, 2, 4, 7
    made(&format!("3∈K, 5∈K, {TWO} x+y∈K"), &["3", "5", "6", "8", "9", "10", "11"], &["0", "1", "2", "4", "7"], &[], &["ℕ"]);
    // 正の数と負の数があれば、両側へ
    made(&format!("2∈K, -3∈K, {TWO} x+y∈K"), &["-1", "0", "1"], &["1/2"], &["ℤ"], &["ℕ"]);
    made(&format!("0∈K, 1∈K, {TWO} x+y∈K, {TWO} xy∈K"), &["12"], &["-1"], &["(ℤ∩[0,∞))"], &["ℤ"]);
    made(&format!("1∈K, {TWO} x-y∈K, {TWO} xy∈K"), &["-12"], &["1/2"], &["ℤ"], &["ℕ"]);
    // 折り返し x ↦ −x で、逆向きにも進む
    made("1∈K, @forall(x∈K) x+2∈K, @forall(x∈K) -x∈K", &["-3", "5"], &["0", "2"], &["⦃2k+1∣k∈ℤ⦄"], &["ℤ"]);
}

#[test]
fn powers() {
    made("1∈K, @forall(x∈K) 2x∈K", &["1", "8", "1024"], &["0", "6", "1/2"], &["⦃2^(k)∣(k∈ℤ)∧(k>=0)⦄"], &["ℕ"]);
    made("1∈K, @forall(x∈K) ((x)/(2))∈K", &["1", "1/8"], &["2", "0", "1/6"], &[], &[]);
    made("1∈K, @forall(x∈K) 2x∈K, @forall(x∈K) ((x)/(2))∈K", &["4", "1/4"], &["3", "0"], &[], &[]);
    // 0, 1, 3, 7, 15, … = 2ᵏ − 1
    made("0∈K, @forall(x∈K) 2x+1∈K", &["0", "1", "7", "15"], &["2", "5", "-1"], &[], &[]);
    made(&format!("2∈K, {TWO} xy∈K"), &["2", "16"], &["1", "6"], &[], &[]);
    made("3∈K, @forall(x∈K) -2x∈K", &["3", "-6", "12"], &["6", "-3"], &[], &[]);
}

/// 増えなくなれば有限集合・始めの元が無ければ空集合
#[test]
fn finite_sets() {
    made("0∈K, @forall(x∈K) 1-x∈K", &["0", "1"], &["1/2", "2"], &["⦃0,1⦄"], &["⦃0,1,2⦄"]);
    made("5∈K, @forall(x∈K) -x∈K", &["-5"], &["0"], &["⦃-5,5⦄"], &["⦃5⦄"]);
    let empty = Sets::new().read(&format!("@capof ⦃K⊆ℝ∣{PLUS}⦄")).unwrap();
    assert!(empty.contains("空集合"), "{empty}");
}

/// 文の中・ほかの集合との演算・図
#[test]
fn used_like_other_sets() {
    let s = Sets::new().def(&format!("N= @capof ⦃K⊆ℝ∣0∈K, {PLUS}⦄")).def("P= @capof(⦃K∣(K⊆ℝ)∧(1∈K, @forall(x∈K) 2x∈K)⦄)");
    truths(&s, &[
        ("@forall(x∈N) x+1∈N", true),
        ("@forall(x∈N) x-1∈N", false),
        ("@exists(x∈N) x^(2)=2", false),
        ("N=(ℤ∩[0,∞))", true),
        ("N=ℕ", false),
        ("8∈P", true),
        ("6∈P", false),
        ("8∈N∩P", true),
        ("6∈N∩P", false),
    ]);
    let seen: Vec<f64> = s.shape("P").xs().into_iter().filter(|x| *x <= 5.0).collect();
    assert_eq!(seen, [1.0, 2.0, 4.0]);
    let note = s.read("P").map(|_| ()).and(Sets::new().read("@capof ⦃K⊆ℝ∣1∈K, @forall(x∈K) 2x∈K⦄")).unwrap();
    assert!(note.contains("{1, 2, 4, 8, 16, …}。1 から"), "{note}");
    // スライダー
    truths(&Sets::new().slider("h", 3.0), &[("9∈@capof ⦃K⊆ℝ∣0∈K, @forall(x∈K) x+h∈K⦄", true), ("8∈@capof ⦃K⊆ℝ∣0∈K, @forall(x∈K) x+h∈K⦄", false)]);
}

/// 形の決まらないもの・部分集合の無いもの
#[test]
fn no_guessing() {
    for (row, word) in [
        (format!("@capof ⦃K⊆ℝ∣0∈K, 1∈K, {TWO} ((x+y)/(2))∈K⦄"), "いちばん小さい集合の形を決められません"),
        ("@capof ⦃K⊆ℝ∣2∈K, @forall(x∈K) x^(2)∈K⦄".into(), "1 次式"),
        (format!("@capof ⦃K⊆ℕ∣0∈K, {PLUS}⦄"), "ℕ の部分集合が無い"),
        ("@capof ⦃K⊆ℤ∣0∈K, @forall(x∈K) x+1/2∈K⦄".into(), "ℤ の部分集合が無い"),
    ] {
        let e = Sets::new().error(&row);
        assert!(e.contains(word), "{row}: {e}");
    }
}
