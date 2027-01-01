//! 中身を決めていない集合の文: どの集合でも成り立つか（真は全部の場合の確かめ、偽は反例の集合）

#[path = "common/view.rs"]
mod view;
use view::Sheet;

fn say(lines: &[&str]) -> String {
    let k = lines.len() - 1;
    let sheet = Sheet::new(lines).set("line", true);
    let made = sheet.scene(k);
    format!("{} / {}", made.kind, made.notes.join(" / "))
}

fn kind(lines: &[&str]) -> String {
    Sheet::new(lines).set("line", true).kind(lines.len() - 1)
}

fn all(rows: &[(&str, bool)]) {
    for (row, truth) in rows {
        let said = say(&[row]);
        assert!(said.starts_with(if *truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{row}: {said}");
        assert_eq!(said.contains("反例: "), !truth, "{row}: {said}");
    }
}

#[test]
fn laws_of_union_and_intersection() {
    all(&[
        ("A∪B=B∪A", true),
        ("A∪B=A∩B", false),
        ("A∩(B∪C)=(A∩B)∪(A∩C)", true),
        ("A∩(B∪C)=(A∩B)∪C", false),
        ("A∪(A∩B)=A", true),
        ("A∪(A∩B)=B", false),
        ("A∖(B∩C)=(A∖B)∪(A∖C)", true),
        ("A∖(B∩C)=(A∖B)∩(A∖C)", false),
        ("A∖B∖C=A∖(B∪C)", true),
        ("A∖(B∖C)=A∖B∖C", false),
        ("A△B△C=A△(B△C)", true),
        ("A△B=(A∖B)∪(B∖A)", true),
        ("A△B=A∪B", false),
        ("A∩∅=∅", true),
        ("A∪∅=∅", false),
        ("M∪N=N∪M", true),
        ("A_1∪A_2=A_2∪A_1", true),
    ]);
}

#[test]
fn complements_follow_de_morgan() {
    all(&[
        ("(A∪B)ᶜ=A^(c)∩B^(c)", true),
        ("(A∪B)ᶜ=A^(c)∪B^(c)", false),
        ("@cl(A∪B)=conj(A)∩conj(B)", true),
        // 補集合としては偽だが、閉包としては真（位相の文。`views/any_letters/topology.rs`）
        ("@cl(A∪B)=conj(A)∪conj(B)", true),
        ("X∖(A∪B)=(X∖A)∩(X∖B)", true),
        ("(A⊆B)⇔(B^(c)⊆A^(c))", true),
        ("(A⊆B)⇔(A^(c)⊆B^(c))", false),
        ("A∪A^(c)=U", true),
        ("A∩A^(c)=U", false),
    ]);
    assert!(say(&["@cl(A∪B)=conj(A)∩conj(B)"]).contains("上線は補集合"));
}

#[test]
fn inclusions_with_logic_and_elements() {
    all(&[
        ("A⊆B⇒A∩C⊆B∩C", true),
        ("A∩C⊆B∩C⇒A⊆B", false),
        ("A⊂B∧B⊂C⇒A⊂C", true),
        ("A⊆B⊆C⇒A⊆C", true),
        ("A⊆B⇔A∪B=B", true),
        ("A⊆B⇔A∪B=A", false),
        ("A⊊B⇒B∖A≠∅", true),
        ("A⊆B⇒B∖A≠∅", false),
        ("A∪B=A∪C⇒B=C", false),
        ("x∈A∪B⇔x∈A∨x∈B", true),
        ("x∈A∪B⇔x∈A∧x∈B", false),
        ("A∪B=⦃x∣x∈A∨x∈B⦄", true),
        ("A∪B=⦃x∣x∈A∧x∈B⦄", false),
        ("A⊆B⇔@forall(x) x∈A⇒x∈B", true),
        ("A⊆B⇔@exists(x) x∈A∧x∈B", false),
        ("(@exists(x∈A) x∈B)⇒A∩B≠∅", true),
    ]);
}

#[test]
fn products_and_power_sets() {
    all(&[
        ("A×(B∪C)=(A×B)∪(A×C)", true),
        ("A×B=B×A", false),
        ("A×B=B×A⇒A=B", false),
        ("(x,y)∈A×B⇔x∈A∧y∈B", true),
        ("(A∩B)×(C∩D)=(A×C)∩(B×D)", true),
        ("(A∪B)×(C∪D)=(A×C)∪(B×D)", false),
        ("P(A)∪P(B)⊆P(A∪B)", true),
        ("P(A)∪P(B)=P(A∪B)", false),
        ("{cal_P} (A∩B)={cal_P} (A)∩{cal_P} (B)", true),
        ("{cal_P} (A∖B)={cal_P} (A)∖{cal_P} (B)", false),
        ("A⊆B⇔A∈{cal_P} (B)", true),
    ]);
}

#[test]
fn numbers_of_elements() {
    all(&[
        ("abs(A∪B)=abs(A)+abs(B)-abs(A∩B)", true),
        ("abs(A∪B)=abs(A)+abs(B)", false),
        ("{count} (A∪B)={count} (A)+{count} (B)-{count} (A∩B)", true),
        ("A∩B=∅⇒abs(A∪B)=abs(A)+abs(B)", true),
        ("abs(A∪B)=abs(A)+abs(B)⇔A∩B=∅", true),
        ("abs(A∪B)=abs(A)⇔B⊆A", true),
        ("abs(A∪B)=abs(A)⇔A⊆B", false),
        ("abs(A)=abs(B)⇒A=B", false),
        ("A⊆B⇒abs(A)<=abs(B)", true),
        ("A⊆B⇒abs(A)<abs(B)", false),
        // 小さい集合では成り立ち、大きい集合で破れる
        ("abs(A)<=5", false),
        ("abs(A)≠7⇒A=A∪A", true),
    ]);
    assert!(say(&["abs(A∪B)=abs(A)+abs(B)-abs(A∩B)"]).contains("どの有限集合"));
}

#[test]
fn five_and_six_letters() {
    all(&[("A∩B∩C∩D∩E⊆A∪F", true), ("A∩B∩C∩D∩E=A∩F", false), ("A⊆B∧B⊆C∧C⊆D∧D⊆E⇒A⊆E", true), ("A⊆B∧B⊆C∧C⊆D∧D⊆E⇒E⊆A", false)]);
}

#[test]
fn the_whole_set_from_another_line() {
    let said = say(&["A,B⊆X", "(A∪B)ᶜ=A^(c)∩B^(c)"]);
    assert!(said.starts_with("成り立つ（真）") && said.contains("全体集合は X"), "{said}");
    let said = say(&["A,B⊆X", "A∪B=X"]);
    assert!(said.contains("反例: X = {1}, A = ∅, B = ∅"), "{said}");
    let said = say(&["@forall(A∈{cal_P} (X)) A∪(X∖A)=X"]);
    assert!(said.starts_with("成り立つ（真）") && said.contains("全体集合は X"), "{said}");
}

#[test]
fn sets_that_are_defined_keep_their_own_reading() {
    // 決めた集合は、その中身で判定する
    assert!(!kind(&["A=⦃1,2⦄", "B=⦃2,3⦄", "A∪B=B∪A"]).contains("どの集合"));
    assert!(kind(&["A=⦃1,2⦄", "B=⦃1,2⦄", "A∪B=A∩B"]).starts_with("成り立つ（真）"));
    // ほかの行で決めた番号つきの集合
    assert!(!kind(&["E_0=⦃0⦄, E_(n+1)=E_(n)∪(E_(n)+2)", "abs(E_5)=6"]).contains("（偽）"));
    // 片方だけ決まっていれば、もう片方は「どの集合でも」（textbook/given_rows）。B によって変わる文は、真偽を言わない
    assert!(kind(&["A=⦃1,2⦄", "A∪B=B∪A"]).starts_with("成り立つ（真）"));
    let k = kind(&["A=⦃1,2⦄", "A∪B=A"]);
    assert!(!k.contains("（真）") && !k.contains("（偽）"), "{k}");
    // 決まっていない集合 1 つの包含・C の定義は、文にしない
    for row in ["A⊆B", "C=A∪B", "x∈A"] {
        assert!(Sheet::new(&[row]).set("line", true).error(0).contains("定義"), "{row}");
    }
}

#[test]
fn unclear_order_is_asked() {
    let e = Sheet::new(&["A∖B∪C=A∖(B∪C)"]).set("line", true).error(0);
    assert!(e.contains("かっこ"), "{e}");
}
