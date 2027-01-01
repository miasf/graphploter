//! 上の行を条件にした主張と、等式の行の役目（表は `data/given_rows.tsv`。行の文は `data/given_rows.txt` で、web/src/lib/givenRowsTable.test.ts が作る）。
//!
//! 読むのは `core/src/textbook/given_rows`・`textbook/roles.rs`・`textbook/above.rs`・`textbook/chance/{changed,functions}.rs`

#[path = "common/view.rs"]
mod view;

use graph_core::equation::Plot;
use view::Sheet;

/// 終わりの行の種類の文と注（前の行も、画面と同じく上から読む）
fn told(line: &str) -> String {
    graph_core::mesh::set_fixed_timing(true);
    let (sliders, rows): (Vec<&str>, Vec<&str>) = line.split(" ; ").partition(|r| r.starts_with('$'));
    let sheet = sliders.iter().filter_map(|s| s[1..].split_once('=')).fold(Sheet::new(&rows).set("line", true), |s, (n, v)| s.param(n, v.parse().expect("スライダーの値")));
    for k in 0..rows.len() - 1 {
        let _ = sheet.read(k);
    }
    match sheet.read(rows.len() - 1) {
        Ok(l) => {
            let notes = if let Plot::Scene(s) = &l.plot { s.notes.join(" / ") } else { String::new() };
            format!("{} ‖ {notes}", l.kind)
        }
        Err(e) => format!("誤り: {e}"),
    }
}

/// 「真」「偽」「中」（どちらとも言わない）
fn fits(want: &str, got: &str) -> bool {
    let (truth, falsehood) = (got.contains("（真）"), got.contains("（偽）"));
    match want {
        "真" => truth && !falsehood,
        "偽" => falsehood && !truth,
        _ => !truth && !falsehood && ["決まりません", "決められません", "についての条件です"].iter().any(|w| got.contains(w)),
    }
}

/// 表の、番号を `parts` で割った余りが `part` の行（テストを分けて並べて流すため）
fn check(part: usize, parts: usize) {
    let lines = |t: &'static str| t.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).collect::<Vec<_>>();
    let (table, texts) = (lines(include_str!("data/given_rows.tsv")), lines(include_str!("data/given_rows.txt")));
    assert_eq!(table.len(), texts.len());
    let bad: Vec<String> = table.iter().zip(&texts).enumerate().filter(|(k, _)| k % parts == part).filter_map(|(_, (row, text))| {
        let c: Vec<&str> = row.split('\t').collect();
        let got = told(text);
        (!fits(c[3], &got)).then(|| format!("{} 番 {}\n    答え {}（{}）\n    今 {got}", c[0], c[2], c[3], c[4]))
    }).collect();
    assert!(bad.is_empty(), "{} 行が違う:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn table_first() {
    check(0, 4);
}

#[test]
fn table_second() {
    check(1, 4);
}

#[test]
fn table_third() {
    check(2, 4);
}

#[test]
fn table_fourth() {
    check(3, 4);
}

/// 中身を書いた行は、名前を決める行のまま、上の行から出るかを注に書く
#[test]
fn a_row_that_lists_its_contents_still_defines_the_name() {
    let above = "A=(⦃1,2⦄) ; A∪B=⦃1,2,3,4⦄ ; A∩B=∅";
    for (row, want) in [("B=(⦃3,4⦄)", "（真）"), ("B=(⦃3,5⦄)", "（偽）")] {
        let got = told(&format!("{above} ; {row}"));
        assert!(got.starts_with("B の定義") && got.contains(want), "{row}: {got}");
    }
    // 上の行に出てこない名前は、ただの定義
    let got = told("A=(⦃1,2⦄) ; A∩C=∅ ; B=(⦃3,4⦄)");
    assert!(got.starts_with("B の定義") && !got.contains("上の行だけ"), "{got}");
}

/// 分数で書いた大文字は数（V=IR の下の R=V/I）。書いていない文字が複素数でもよい等式は、真だけ
#[test]
fn formulas_of_physics() {
    for (line, want) in [("V=IR ; R=((V)/(I))", "（真）"), ("V=IR ; R=VI", ""), ("s=vt ; v=((s)/(t))", "（真）"), ("n=2k+1 ; k=((n-1)/(2))", "（真）")] {
        let got = told(line);
        assert!(if want.is_empty() { !got.contains("（真）") } else { got.contains(want) }, "{line}: {got}");
    }
}

/// 曲線の式を並べた一覧: 上の行は条件でない
#[test]
fn polar_curves_in_a_list_are_drawn() {
    for line in ["r=1+ cos {theta} ; r=2 cos {theta}", "r= {theta} ; r= sin (3 {theta} )"] {
        let got = told(line);
        assert!(!got.contains("（偽）") && !got.contains("決まりません"), "{line}: {got}");
    }
}

/// 条件の無い AB=I は、B を数と読んだ偽でなく、B を決める条件
#[test]
fn an_equation_for_an_unknown_matrix_is_a_condition() {
    for line in ["A= ⟦2,0;0,3⟧ ; AB=I", "{vec_a} =(1,2) ; {vec_a} * {vec_b} =0"] {
        let got = told(line);
        assert!(got.contains("だけからは決まりません") && got.contains("では成り立ち、"), "{line}: {got}");
    }
    let got = told("A= ⟦1,2;2,4⟧ ; AB=I");
    assert!(got.contains("（偽）"), "{got}");
}

/// スライダーの行は、スライダーのまま
#[test]
fn slider_rows_stay_sliders() {
    for line in ["$a=2 ; a+b=5 ; b=3", "sin {theta} =((1)/( sqrt(2))) ; {theta} =(( pi )/(4))"] {
        let got = told(line);
        assert!(!got.contains("（偽）") && !got.contains("決まりません"), "{line}: {got}");
    }
}

/// 上の行とつながらない等式・初めて出る名前は、名前を決める行のまま（真偽を言わない）
#[test]
fn rows_that_only_define_are_left_alone() {
    for line in ["a>0 ; c=a^(2)", "a+b=3 ; p=ab", "A⊂B ; C=A∪B", "A=(⦃1,2⦄) ; C=A∪B", "A= ⟦2,0;0,3⟧ ; B=A^(-1)"] {
        let got = told(line);
        assert!(!got.contains("（偽）") && !got.contains("決まりません"), "{line}: {got}");
    }
}

/// 置換・点の入った積、行列の分解の行は、数の式・成分の方程式と読まない
#[test]
fn permutations_and_factorizations_keep_their_reading() {
    for line in ["{tau} =(1 2 3) ; v=(1,3,5) ; v* {tau} v=20", "A= ⟦2,1;1,3⟧ ; A=QR", "A= ⟦0,1;4,5⟧ ; PA=LU ; @det P=-1", "A= ⟦3,1;1,3⟧ ; B= ⟦0,1;1,1⟧ ; C_(ij)=A_(ik)B_(kj) ; C-AB=O"] {
        let got = told(line);
        assert!(!got.contains("どの行列") && !got.contains("（偽）") && !got.contains("決まりません"), "{line}: {got}");
    }
    let got = told("{vec_a} =(k,2) ; {vec_b} =(2,-1) ; {vec_a} * {vec_b} =0 ; k=2");
    assert!(!got.contains("（偽）"), "{got}");
}

/// 行列・確率・群の大文字を、集合と読まない
#[test]
fn capitals_of_other_fields_are_not_sets() {
    for line in ["A= ⟦1,2;3,4⟧ ; B= ⟦0,1;1,0⟧ ; A=B", "X∼N(0,1) ; Y=X^( 2) ; E[Y]=1", "H⊂G ; G=( {bb_Z}/6 {bb_Z} )"] {
        let got = told(line);
        assert!(!got.contains("どの集合"), "{line}: {got}");
    }
}

/// 2 次方程式の解と係数の関係: 実数の解が無くても、偽とは言わない（複素数の解がある）
#[test]
fn complex_roots_are_not_called_false() {
    let got = told("{alpha} + {beta} =3 ; {alpha} {beta} =5");
    assert!(!got.contains("（偽）") && got.contains("実数の"), "{got}");
    let got = told("{alpha} + {beta} =3 ; {alpha} {beta} =5 ; {alpha} ^(2)+ {beta} ^(2)=-1");
    assert!(got.contains("（真）"), "{got}");
    // 大小の条件があれば実数
    let got = told("a>0 ; a+b=3 ; ab=5");
    assert!(got.contains("（偽）"), "{got}");
}

/// 読めない条件の行があれば、偽とは言わない
#[test]
fn unread_conditions_never_give_false() {
    for line in ["A= ⟦1,1;0,1⟧ ; AB=BA ; B は対称行列 ; AB=B", "A=(⦃1,2⦄) ; A⊂B ; B は開集合 ; A∩B=B"] {
        let got = told(line);
        assert!(!got.contains("（偽）"), "{line}: {got}");
    }
}
