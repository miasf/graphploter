//! 集合の書き方の残り（`core/src/set_writings.rs`）と、範囲・三角関数のある解の個数（`textbook/root_counts.rs`）。
//!
//! 文の答えは手計算で決めた表 `data/set_writings.tsv`（番号・分野・行（LaTeX）・答え・理由）。`data/set_writings.txt` は、その行を画面が
//! 計算エンジンの文に直したもの（同じ順。web の `latexSetWritings.test.ts` が、今の変換と同じかを見る）
#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

#[test]
fn every_statement_gets_the_right_answer() {
    sets::check_table(include_str!("data/set_writings.tsv"), include_str!("data/set_writings.txt"));
}

/// 分野ごとに、短い書き方・教科書の定義の式そのまま・名前や次元や数を変えた例の 3 通り（`data/set_writings_ways.tsv`）
#[test]
fn definitions_written_out_agree_with_the_short_forms() {
    sets::check_table(include_str!("data/set_writings_ways.tsv"), include_str!("data/set_writings_ways.txt"));
}

fn sheet(defs: &[&str]) -> Sets {
    defs.iter().fold(Sets::new().set("line=true").half(12.0), |s, d| s.def(d))
}

#[track_caller]
fn says(defs: &[&str], row: &str, parts: &[&str]) {
    let k = sheet(defs).read(row).unwrap_or_else(|e| panic!("{defs:?} ; {row} が誤り: {e}"));
    for p in parts {
        assert!(k.contains(p), "{defs:?} ; {row}: 「{p}」が無い: {k}");
    }
}

/// 断る行の、理由
#[track_caller]
fn refuses(defs: &[&str], row: &str, part: &str) {
    let e = sheet(defs).error(row);
    assert!(e.contains(part), "{defs:?} ; {row}: 「{part}」が無い: {e}");
}

const EVEN: &str = "A_(n)= @cases([0,2], mod (n,2)=0; [1,3], mod (n,2)=1)";
const QUARTERS: &str = "K_(n+1)=((K_(n))/(4))∪((K_(n)+3)/(4)), K_0=[0,1]";

/// 図は、答えを直に書いた行と同じ
#[test]
fn pictures_match_the_set_written_out() {
    let s = sheet(&["A=⦃x∣x∈([0,1])⦄", "X=⦃x∣x∈([0,3])⦄", "B=⦃x∣x∈([0,5))⦄"]);
    s.same("∁_(X)A", "⦃x∣x∈(1,3]⦄");
    s.same("A^({c_X})", "⦃x∣x∈(1,3]⦄");
    s.same("B⊖A", "⦃x∣x∈[0,4)⦄");
    s.same("⦃t∣t+A⊆B⦄", "⦃x∣x∈[0,4)⦄");
    s.same("{dom} (x↦ sqrt(4-x^(2)))", "⦃x∣x∈([-2,2])⦄");
    s.same("⦃x∣{count} (⦃t∣(t∈[-1,2])∧(t^(2)=x)⦄) =2⦄", "⦃x∣x∈(0,1]⦄");
    sheet(&[EVEN]).same("@limsup(n,∞) A_(n)", "⦃x∣x∈([0,3])⦄");
    sheet(&[EVEN]).same("A_4", "⦃x∣x∈([0,2])⦄");
    sheet(&[QUARTERS]).same("K_1", "[0,((1)/(4))]∪[((3)/(4)),1]");
    s.same("⦃(1,2),(2,3)⦄∘⦃(1,1),(3,2)⦄", "⦃(1,2),(3,3)⦄");
}

/// 属するかの行・ほかの演算の中でも同じ集合
#[test]
fn the_sets_work_inside_other_rows() {
    let s = sheet(&["A=⦃x∣x∈([0,5])⦄", "B=⦃x∣x∈([0,2])⦄"]);
    s.member("⦃t∣t+B⊆A⦄", &[0.0, 1.5, 3.0], &[-0.1, 3.1, 5.0]);
    s.member("(A⊖B)∪⦃9⦄", &[0.0, 3.0, 9.0], &[4.0, 8.0]);
    sheet(&[EVEN]).member("@liminf(n,∞) A_(n)", &[1.0, 1.5, 2.0], &[0.5, 2.5]);
    let disc = sheet(&["D= ⦃(x,y)∣x^(2)+y^(2)<=4⦄", "E= ⦃(x,y)∣x^(2)+y^(2)<=1⦄"]);
    disc.member("D⊖E", &[(0.0, 0.0), (1.0, 0.0), (0.6, 0.8)], &[(1.1, 0.0), (0.8, 0.8), (2.0, 0.0)]);
    // 名前を付けても同じ
    sheet(&["A=⦃x∣x∈([0,5])⦄", "B=⦃x∣x∈([0,2])⦄", "C=A⊖B"]).member("C", &[0.0, 3.0], &[3.5]);
}

/// 答えに、理由や例を添える
#[test]
fn answers_come_with_a_witness() {
    let p = "P= ⦃A∣(A∈ℝ^(2×2))∧(A=A^(T), x^(T)Ax>=0 @forall(x))⦄";
    says(&[p], "⟦1,2;2,1⟧ ∈P", &["成り立たない（偽）", "x = (", "xᵀAx = −"]);
    says(&[p], p, &["P の定義", "半正定値"]);
    says(&["S=(⦃1,2,3,4⦄)"], " ⦃⦃a,b⦄⊆S∣a≠b⦄", &["6 個", "{1, 2}", "{3, 4}"]);
    says(&["V= ⦃p∣(p∈ℝ @gauss(x))∧(@deg p<=2, p(1)=0)⦄"], "V", &["2 次元"]);
    says(&[QUARTERS], "{lambda} (K_(n))", &["(1/2)^(n)"]);
    says(&[QUARTERS], "{lambda} (K_(n))=3^(-n)", &["反例: n = 1", "1/2", "1/3"]);
    says(&["R= ⦃(x,x+1)∣x∈ℤ⦄"], "R∘ ⦃(x,2x)∣x∈ℤ⦄=⦃(x,2x+1)∣x∈ℤ⦄", &["成り立つ（真）", "右の S を先に"]);
}

/// 決められないことは、断る理由を言う（真・偽・0・空と言わない）
#[test]
fn what_cannot_be_decided_is_refused() {
    refuses(&["A_(n)= @cases([0,2], isprime (n)=1; [1,3])"], "@limsup(n,∞) A_(n)=[0,3]", "くり返し");
    refuses(&[EVEN], "@lim(n,∞) A_(n)", "上極限 [0,3] と下極限 [1,2]");
    refuses(&[], "⦃x∣{count} (⦃t∣(t∈[0,2])∧(cos (t^(2))+t=x)⦄) =1⦄=[0,1]", "どう変わるかを決められません");
    refuses(&["V= ⦃p∣(p∈ℝ @gauss(x))∧(p(1)=0)⦄"], "@dim V", "有限次元ではありません");
    refuses(&[], "⟦1,2;2,1⟧ ∈ ⦃A∣(A∈ℝ^(n×n))∧(A=A^(T), x^(T)Ax>=0 @forall(x))⦄", "n×n の値が決まりません");
    refuses(&["P= ⦃A∣(A∈ℝ^(2×2))∧(A=A^(T), @sum(i,1,3) @sum(j,1,3) A_(ij)x_(i)x_(j)>=0 @forall(x))⦄"], "⟦2,1;1,2⟧ ∈P", "行列の大きさ 2 と違います");
    // 0 を通らないので、部分空間でない
    refuses(&["V= ⦃ax^(2)+bx+c∣a,b,c∈ℝ, a+b+c=1⦄"], "@dim V=2", "1 次の等式");
    // 係数の 1 次式でない族・係数が整数の族
    refuses(&["W= ⦃ax^(2)+a^(2)∣a∈ℝ⦄"], "@dim W=1", "1 次の等式");
    refuses(&["W= ⦃ax^(2)+bx∣a,b∈ℤ⦄"], "@dim W=2", "1 次の等式");
    // 補集合の相手が集合と分からない ⊖ を、対称差と読まない
    refuses(&["A=⦃x∣x∈([0,5])⦄"], "A⊖Q=[0,3]", "集合と分かりません");
    // 写した先が重なるので、段ごとに同じ倍にならない
    refuses(&["L_(n+1)=((2L_(n))/(3))∪((L_(n)+1)/(2)), L_0=[0,1]"], "{lambda} (L_(n))", "重ならない");
    refuses(&["L_(n+1)=((2L_(n))/(3))∪((L_(n)+1)/(2)), L_0=[0,1]"], "{lambda} (L_(n))=(((7)/(6)))^(n)", "重ならない");
}

/// 値を 1 つ入れた行は、個数の変わり方が決まらない式でも、その値で数える
#[test]
fn one_value_is_still_counted() {
    let s = sheet(&[]);
    s.member("⦃x∣{count} (⦃t∣(t∈[0,2])∧(t^(2)=x)⦄) =1⦄", &[0.0, 0.5, 4.0], &[-1.0, 4.5]);
}

/// 自分で決めた演算の ⊖・⊕ は、その演算のまま
#[test]
fn declared_operations_keep_their_meaning() {
    assert_eq!(sheet(&["x⊖y=x+2y"]).mesh("3⊖4").values()[5], 11.0);
    assert_eq!(sheet(&["x⊕y=x*y"]).mesh("3⊕4").values()[5], 12.0);
}

/// 画面は、読む行そのものも定義の一覧に入れて渡す。漸化式で決まった段の行は、それでも主張
#[test]
fn a_stage_row_listed_beside_itself_is_still_a_claim() {
    for (row, truth) in [("K_1=([0,((1)/(4))]∪[((3)/(4)),1])", "（真）"), ("K_1=[0,((1)/(4))]", "（偽）")] {
        says(&[QUARTERS, row], row, &[truth]);
        // 間違った主張の行があっても、次の段は漸化式のとおり
        says(&[QUARTERS, row], "{lambda} (K_2)=((1)/(4))", &["（真）"]);
    }
}

/// 前の 2 段を使う漸化式は、初めの段が 2 つ（どちらも定義）。その先の段は主張
#[test]
fn two_first_stages_are_both_definitions() {
    let defs = ["F_(n+2)=F_(n+1)∪(F_(n)+2), F_0=[0,1], F_1=[1,2]", "F_1=[1,2]"];
    says(&defs, "F_2=[1,3]", &["（真）"]);
    says(&defs, "F_2=[0,3]", &["（偽）"]);
}

/// 係数が 3 つの多項式の族は、その行だけでも空間として読む
#[test]
fn a_family_of_polynomials_reads_alone() {
    let v = "V= ⦃ax^(2)+bx+c∣a,b,c∈ℝ, a+b+c=0⦄";
    says(&[], v, &["2 次元"]);
    says(&[v], v, &["2 次元"]);
}

/// ただの A⊕B は、前からの対称差。A⊖B のある一覧では点の和
#[test]
fn a_circled_plus_is_a_sum_only_next_to_an_erosion() {
    let (a, b) = ("A=⦃x∣x∈([0,5])⦄", "B=⦃x∣x∈([0,2])⦄");
    assert!(!sheet(&[a, b]).read("A⊕B").unwrap().contains("点の和"));
    says(&[a, b, "C=A⊖B"], "A⊕B=[0,7]", &["成り立つ（真）", "点の和"]);
    says(&[a, b], "(A⊖B)⊕B=A", &["成り立つ（真）"]);
}

/// ∀ の中の < と ≤ の混ざった条件: 前は、境目の点まで入れていた（どちらの等式も「真」）
#[test]
fn forall_keeps_strict_and_weak_conditions_apart() {
    for set in ["⦃t∣@forall(b∈[0,2]) t+b∈[0,5)⦄", "⦃t∣@forall(b,0,2) (0<=t+b)∧(t+b<5)⦄"] {
        says(&[], &format!("{set}=[0,3)"), &["成り立つ（真）"]);
        says(&[], &format!("{set}=[0,3]"), &["成り立たない（偽）", "3"]);
    }
}

/// スライダーを動かすと、答えが変わる（使ったスライダーに入っている）
#[test]
fn sliders_are_recorded() {
    let s = |b: f64| Sets::new().set("line=true").def("A=⦃x∣x∈([0,5])⦄").def("B=⦃x∣x∈([0,b])⦄").slider("b", b);
    assert!(s(1.0).read("A⊖B=⦃x∣x∈([0,4])⦄").unwrap().contains("（真）"));
    assert!(s(2.0).read("A⊖B=⦃x∣x∈([0,4])⦄").unwrap().contains("（偽）"));
    assert_eq!(s(1.0).used_sliders("A⊖B").unwrap(), ["b"]);
    let c = |a: f64| Sets::new().set("line=true").slider("a", a);
    let row = "⦃x∣{count} (⦃t∣(t∈[0,a])∧(t^(2)=x)⦄) =1⦄=⦃x∣x∈([0,4])⦄";
    assert!(c(2.0).read(row).unwrap().contains("（真）") && c(1.0).read(row).unwrap().contains("（偽）"));
    assert_eq!(c(2.0).used_sliders(row).unwrap(), ["a"]);
    // 文から消えた定義の名前も、使った名前に入る
    let used = sheet(&["A=⦃x∣x∈([0,1])⦄", "X=⦃x∣x∈([0,3])⦄"]).used("∁_(X)A").unwrap();
    assert!(used.contains(&"A".to_string()) && used.contains(&"X".to_string()), "{used:?}");
    let used = sheet(&[EVEN]).used("@limsup(n,∞) A_(n)").unwrap();
    assert!(used.contains(&"A".to_string()), "{used:?}");
}
