//! 像の等式 $f([0,2])=[0,4]$・$f(A\cap B)\subseteq f(A)\cap f(B)$ と、∃ で書いた像（文書 36 の RG4）。答えは手計算。
//! 式は計算エンジンの文。新しく打った行と、保存した行の両方で見る
#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn typed() -> Sets {
    Sets::new().set("line=true")
}

const TRUE: &str = "成り立つ（真）";
const FALSE: &str = "成り立たない（偽）";

/// 定義の行（`;;` 区切り）と主張の行・答え・文に入る言葉
#[track_caller]
fn table(rows: &[(&str, &str, bool, &str)]) {
    let mut wrong = Vec::new();
    for (defs, row, want, word) in rows {
        let s = defs.split(";;").filter(|d| !d.trim().is_empty()).fold(typed(), |s, d| s.def(d.trim()));
        let got = s.read(row);
        let ok = got.as_ref().is_ok_and(|k| k.contains(if *want { TRUE } else { FALSE }) && k.contains(word) && !k.contains("証明ではない"));
        if !ok {
            wrong.push(format!("{defs} | {row}: {got:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

const AB: &str = "f(x)=x^2;;A=⦃x∣x∈([-1,0])⦄;;B=⦃x∣x∈([0,1])⦄";

#[test]
fn images_of_intervals() {
    table(&[
        ("f(x)=x^2", "f([0,2])=[0,4]", true, ""),
        ("f(x)=x^2", "f([0,2])=[0,5]", false, "5 は右にあって左にありません"),
        ("f(x)=x^2", "f([-1,2])=[0,4]", true, ""),
        ("f(x)=x^2", "f([-1,2])=[1,4]", false, "0 は左にあって右にありません"),
        ("f(x)=x^2", "f([0,2))=[0,4)", true, ""),
        ("f(x)=x^2", "f([0,2))=[0,4]", false, "4 は右にあって左にありません"),
        // 向きを逆に
        ("f(x)=x^2", "[0,4]=f([0,2])", true, ""),
        ("g(x)=3-2x", "g([0,2])=[-1,3]", true, ""),
        ("g(x)=3-2x", "g((0,2])=[-1,3)", true, ""),
        ("g(x)=3-2x", "g((0,2])=[-1,3]", false, "3 は右"),
        ("f(x)=1/x", "f((0,1])=[1,∞)", true, ""),
        ("f(x)=1/x", "f((0,1])=(1,∞)", false, "1 は左"),
        ("f(x)=x^3", "f([-1,2])=[-1,8]", true, ""),
        ("f(x)=x^2", "f([0,2])≠[0,4]", false, ""),
        ("f(x)=x^2", "f([0,2])≠[0,3]", true, ""),
        ("f(x)=x^2", "f([0,2])⊆[0,5]", true, ""),
        ("f(x)=x^2", "f([0,2])⊆[0,3]", false, ""),
    ]);
}

#[test]
fn images_of_whole_lines_and_lists() {
    table(&[
        ("f(x)=sin(x)", "f(ℝ)=[-1,1]", true, ""),
        ("f(x)=sin(x)", "f(ℝ)=[-1,1)", false, "1 は左"),
        ("f(x)=e^x", "f(ℝ)=(0,∞)", true, ""),
        ("f(x)=e^x", "f(ℝ)=[0,∞)", false, "0 は右"),
        ("", " sin(ℝ)=[-1,1]", true, ""),
        ("", " sin(ℝ)=[0,1]", false, ""),
        ("", " arctan(ℝ)=(-pi/2,pi/2)", true, ""),
        ("f(x)=x^2", "f(⦃1,2,3⦄)=⦃1,4,9⦄", true, ""),
        ("f(x)=x^2", "f(⦃1,2,3⦄)=⦃1,4,8⦄", false, ""),
        ("f(x)=x^2", "f(⦃-1,1⦄)=⦃1⦄", true, ""),
        ("f(x,y)=x+y", "f([0,1]×[0,1])=[0,2]", true, ""),
        ("f(x,y)=x+y", "f([0,1]×[0,1])=[0,1]", false, ""),
    ]);
}

#[test]
fn images_and_set_operations() {
    table(&[
        (AB, "f(A)=B", true, ""),
        (AB, "f(A)=A", false, ""),
        (AB, "f(A∩B)⊆f(A)∩f(B)", true, ""),
        // A ∩ B = {0} の像は {0}、f(A) ∩ f(B) = [0, 1]
        (AB, "f(A∩B)=f(A)∩f(B)", false, "右にあって左にありません"),
        (AB, "f(A∪B)=f(A)∪f(B)", true, ""),
        (AB, "f(A)∩f(B)⊆f(A∩B)", false, ""),
        // 1 対 1 なら等しい
        ("h(x)=2x+1;;P=⦃x∣x∈([-1,2])⦄;;Q=⦃x∣x∈([0,3])⦄", "h(P∩Q)=h(P)∩h(Q)", true, ""),
        (AB, "f^(-1)([1,4])=[-2,-1]∪[1,2]", true, ""),
        (AB, "f^(-1)([1,4])=[1,2]", false, "−1 は左"),
        (AB, "A⊆f^(-1)(f(A))", true, ""),
        (AB, "f^(-1)(f(A))=A", false, ""),
        (AB, "f(f^(-1)([-1,4]))⊆[-1,4]", true, ""),
        (AB, "f(f^(-1)([-1,4]))=[-1,4]", false, "−1 は右"),
    ]);
}

#[test]
fn image_equals_its_definition() {
    // f(A) と {y ∣ ∃x ∈ A, y = f(x)} は同じ
    for (f, set) in [("x^2", "[0,2]"), ("x^3-3x", "[0,2]"), ("sin(x)", "[0,2]")] {
        let s = typed().def(&format!("f(x)={f}")).def(&format!("A=⦃x∣x∈({set})⦄"));
        for p in ["-2.1", "-2", "-1/2", "0", "3/10", "1", "2", "4", "4.1"] {
            let a = s.inside("f(A)", &[p]);
            let b = s.inside("⦃y∣@exists(t∈A) y=f(t)⦄", &[p]);
            assert_eq!(a, b, "f = {f}, 点 {p}");
        }
    }
}

#[test]
fn single_rows_keep_their_reading() {
    let s = typed().def("f(x)=x^2");
    // 並びとも読める f([0,2]) も、行の全部なら像（文書 42 の ST3）。式の中では、要素ごとの値のまま
    assert!(s.read("f([0,2])").unwrap().contains("[0, 4]"));
    assert!(!s.read("f([0,2])+1").unwrap().contains("集合"));
    assert!(s.read("f(2)=4").unwrap().contains(TRUE));
    assert!(s.read("f(x)=[0,2]").is_ok());
    // ほかに読み方の無いものは像
    for row in ["f([0,2))", "f(ℝ)", "f([0,1]∪[2,3])"] {
        assert!(s.read(row).unwrap().contains("集合"), "{row}: {:?}", s.read(row));
    }
    // 定義の右辺でも
    s.clone().def("C=f([0,1]∪[2,3])").member("C", &[0.0, 1.0, 5.0, 9.0], &[2.0, 10.0]);
    // 名前がスライダー・集合でなければ、集合の等式にしない
    assert!(typed().def("f(x)=x^2").slider("a", 3.0).read("f(a)=9").unwrap().contains(TRUE));
}

#[test]
fn rows_without_images_are_untouched() {
    // 空白のある呼び出しだけで、像があったことにしない（標本点を通る曲線の行）
    let s = typed().def("f(x)=1/(1+x^2)").def("{Delta} = {partition} ([-3,3],5)").def(" {zeta}_(k)∈[x_(k-1),x_(k)]");
    let shown = s.read("y= {interp} (( {zeta}_(k),f( {zeta}_(k))))(x)");
    assert!(shown.is_ok(), "{shown:?}");
}

#[test]
fn saved_rows_with_parentheses() {
    // 保存した行の (0,2) は波括弧の並びかもしれないので、開区間とは読まない
    let s = Sets::new().def("f(x)=x^2");
    assert!(!s.read("f((0,2))=(0,4)").is_ok_and(|k| k.contains(TRUE) || k.contains(FALSE)));
    assert!(s.read("f([0,2])=[0,4]").unwrap().contains(TRUE));
    assert!(typed().def("f(x)=x^2").read("f((0,2))=(0,4)").unwrap().contains(TRUE));
}

// ---------------------------------------------------------------------------
// ∃ で書いた像
// ---------------------------------------------------------------------------

#[test]
fn existential_images_on_the_line() {
    let s = typed();
    // (−π/2, π/2)
    s.member("⦃x∣@exists(t∈ℝ) x= arctan(t)⦄", &["0", "3/2", "-3/2"], &["2", "-2"]);
    s.same("⦃x∣@exists(t∈ℝ) x= arctan(t)⦄", "⦃ arctan(t)∣t∈ℝ⦄");
    // 等式の向き・文字の名前・∃ の範囲の書き方
    s.same("⦃x∣@exists(s) arctan(s)=x⦄", "⦃ arctan(t)∣t∈ℝ⦄");
    // t³ − 3t は [0, 2] で最小 −2（t = 1）・最大 2（t = 2）
    s.same("⦃x∣@exists(t,0,2) x=t^3-3t⦄", "[-2,2]");
    s.member("⦃x∣@exists(t,0,2) x=t^3-3t⦄", &["-2", "2", "0"], &["-2.01", "2.01"]);
    // ほかの条件と一緒: arctan t > 1/2
    s.member("⦃x∣@exists(t) x= arctan(t)∧x>1/2⦄", &["0.6", "1.5"], &["1/2", "0", "-1"]);
    s.member("⦃x∣@exists(t∈(0,1)) x=t+ sin(t)⦄", &["1", "1/10"], &["0", "2", "-1"]);
    // 今までの道が解けるものは、そのまま
    s.same("⦃y∣@exists(x,0,2) y=x^2⦄", "[0,4]");
}

#[test]
fn existential_images_on_the_plane() {
    let s = typed();
    // 円
    s.same("⦃(x,y)∣@exists(t) x= cos(t)∧y= sin(t)⦄", "⦃( cos(t), sin(t))∣t∈ℝ⦄");
    // 上半分の弧は長さ π、端は (±1, 0)
    let arc = s.shape("⦃(x,y)∣@exists(t,0,pi) x= cos(t)∧y= sin(t)⦄");
    assert!((arc.solid - std::f64::consts::PI).abs() < 0.02 && arc.ends.len() == 2, "{arc:?}");
    s.same("⦃(x,y)∣@exists(t,0,pi) x= cos(t)∧y= sin(t)⦄", "⦃( cos(t), sin(t))∣0<=t<=pi⦄");
    // 残りの条件は、入れた式で
    s.same("⦃(x,y)∣@exists(t) x= cos(t)∧y= sin(t)∧0<=t<=pi∧x>=0⦄", "⦃( cos(t), sin(t))∣0<=t<=pi/2⦄");
}
