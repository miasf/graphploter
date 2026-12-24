//! 掃き出し・基本行列・連立方程式・LU（文書 37 の LN3）。計算の芯のテストは `core/fieldnum/src/elimination.rs`。

#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Part, Scene, Target};
use view::Sheet;

fn yes(rows: &[&str]) {
    let k = Sheet::new(rows).kind(rows.len() - 1);
    assert!(k.starts_with("成り立つ（真）"), "{rows:?}: {k}");
}

fn no(rows: &[&str]) {
    let k = Sheet::new(rows).kind(rows.len() - 1);
    assert!(k.starts_with("成り立たない（偽）"), "{rows:?}: {k}");
}

const A: &str = "A=⟦2,1,1;4,-6,0;-2,7,2⟧";

#[test]
fn reduced_forms() {
    // 手計算: (1 2 1; 2 4 3) → (1 2 0; 0 0 1)
    let m = "B=⟦1,2,1;2,4,3⟧";
    yes(&[m, "{rref} (B)-⟦1,2,0;0,0,1⟧=0"]);
    no(&[m, "{rref} (B)-⟦1,2,1;0,0,1⟧=0"]);
    yes(&[m, "{echelon} (B)-⟦1,2,1;0,0,1⟧=0"]);
    no(&[m, "{echelon} (B)-⟦1,2,0;0,0,1⟧=0"]);
    // 括弧なし・式の中・名前を付けて
    yes(&[m, "{rref} B=⟦1,2,0;0,0,1⟧"]);
    yes(&[m, "R={rref} (B)", "2R=⟦2,4,0;0,0,2⟧"]);
    no(&[m, "R={rref} (B)", "2R=⟦2,4,0;0,0,1⟧"]);
    // 分数は分数のまま: (3 1; 1 1/3) は階数 1
    yes(&["M=⟦3,1;1,1/3⟧", "{rref} (M)-⟦1,1/3;0,0⟧=0"]);
    no(&["M=⟦3,1;1,0.3333333333⟧", "{rref} (M)-⟦1,1/3;0,0⟧=0"]);
    // √ の入った行列は小数で（近似）
    let k = Sheet::new(&["M=⟦sqrt(2),2;1,sqrt(2)⟧", "{rref} (M)-⟦1,sqrt(2);0,0⟧=0"]).kind(1);
    assert!(k.starts_with("成り立つ（真）（数値で確かめた）"), "{k}");
    // 自分で決めた rref は、そちら
    assert!(Sheet::new(&["{rref}(x)=x+1", "y={rref}(x)"]).kind(1).contains("y = f(x"));
}

#[test]
fn factors_are_defined_by_their_row() {
    // 手計算: L = (1 0 0; 2 1 0; −1 −1 1)、U = (2 1 1; 0 −8 −2; 0 0 1)
    for row in ["A=LU", "A = L U"] {
        yes(&[A, row, "L-⟦1,0,0;2,1,0;-1,-1,1⟧=0"]);
        yes(&[A, row, "U-⟦2,1,1;0,-8,-2;0,0,1⟧=0"]);
        no(&[A, row, "U-⟦2,1,1;0,-8,-2;0,0,2⟧=0"]);
        yes(&[A, row, "L U-A=0"]);
        no(&[A, row, "U L-A=0"]);
    }
    // 名前と番号を変えて
    yes(&["K_1=⟦0,2;3,4⟧", "QK_1=L_1U_1", "Q K_1-L_1 U_1=0"]);
    no(&["K_1=⟦0,2;3,4⟧", "QK_1=L_1U_1", "K_1-L_1 U_1=0"]);
    yes(&["S=⟦4,2;2,5⟧", "S=LDL^(T)", "L D L^(T)-S=0"]);
    yes(&["S=⟦4,2;2,5⟧", "S=LDL^(T)", "D-⟦4,0;0,4⟧=0"]);
    no(&["S=⟦4,2;2,5⟧", "S=LDL^(T)", "L D-S=0"]);
    yes(&["B=⟦1,2,1;2,4,3⟧", "B=CR", "C-⟦1,1;2,3⟧=0"]);
    yes(&["B=⟦1,2,1;2,4,3⟧", "B=CR", "R-{rref} (B)=0"]);
    no(&["B=⟦1,2,1;2,4,3⟧", "B=CR", "R-⟦1,2,1;0,0,1⟧=0"]);
    // 式の下の文も、行に書いた名前で
    let n = notes(&Sheet::new(&["K_1=⟦0,2;3,4⟧", "QK_1=L_1U_1"]).scene(1));
    assert!(n.contains("Q = (0, 1; 1, 0)") && n.contains("L₁ = (1, 0; 0, 1)") && n.contains("U₁ = (3, 4; 0, 2)"), "{n}");
    // 名前を並べた形（左辺の名前は何でも。もとは式でもよい）
    yes(&[A, "(X,Y,Z)={plu}(A+A)", "2X A-Y Z=0"]);
    yes(&[A, "(X,Y)={lu}(A)", "X Y=A"]);
    // 定義の順番が逆でも
    yes(&["A=LU", A, "L U-A=0"]);
    // 行列式の中でも
    yes(&[A, "PA=LU", "⟦@det(U),0;0,1⟧=⟦@det(P)@det(A),0;0,1⟧"]);
}

#[test]
fn rows_with_every_name_known_are_checked() {
    let l = "L=⟦1,0;2,1⟧";
    yes(&["A=⟦2,1;4,5⟧", l, "U=⟦2,1;0,3⟧", "A=LU"]);
    no(&["A=⟦2,1;4,5⟧", l, "U=⟦2,1;0,4⟧", "A=LU"]);
    yes(&["A=⟦2,1;4,5⟧", "P=⟦0,1;1,0⟧", "L=⟦1,0;1/2,1⟧", "U=⟦4,5;0,-3/2⟧", "PA=LU"]);
    // A はもとの行列のまま
    yes(&["A=⟦2,1;4,5⟧", l, "U=⟦2,1;0,4⟧", "A=LU", "A-⟦2,1;4,5⟧=0"]);
}

#[test]
fn factors_that_do_not_exist_say_why() {
    let e = |rows: &[&str]| Sheet::new(rows).error(rows.len() - 1);
    assert!(e(&["A=⟦0,1;4,5⟧", "A=LU"]).contains("PA = LU ならできます"));
    // 使う行も、同じ理由
    assert!(e(&["A=⟦0,1;4,5⟧", "A=LU", "2U"]).contains("PA = LU ならできます"));
    assert!(e(&["A=⟦1,2;3,4⟧", "A=LDL^(T)"]).contains("対称"));
    assert!(e(&["A=⟦0,1;1,0⟧", "A=LDL^(T)"]).contains("対角が 0"));
    assert!(e(&["A=⟦0,0;0,0⟧", "A=CR"]).contains("零行列"));
    assert!(e(&["A=⟦1,2;2,4;1,2⟧", "{linv}(A)"]).contains("左逆行列はありません"));
    assert!(e(&["A=⟦1,2,3;2,4,6⟧", "{rinv}(A)"]).contains("右逆行列はありません"));
    // 対角に 0 があっても、できるものはできる
    assert!(Sheet::new(&["A=⟦0,1;0,2⟧", "A=LU"]).kind(1).contains("A = LU"));
    // A が無ければ、分解の行ではない
    assert!(Sheet::new(&["A=LU"]).read(0).is_err());
}

#[test]
fn one_sided_inverses() {
    yes(&["T=⟦1,0;1,1;0,2⟧", "{linv} (T)T=⟦1,0;0,1⟧"]);
    no(&["T=⟦1,0;1,1;0,2⟧", "T{linv} (T)=⟦1,0,0;0,1,0;0,0,1⟧"]);
    yes(&["W=⟦1,1,0;0,1,2⟧", "W{rinv} (W)=⟦1,0;0,1⟧"]);
}

#[test]
fn a_column_beside_a_matrix() {
    let (a, b) = ("A=⟦1,2;2,4⟧", "b=(1,3)");
    let rank = |s: &Sheet, k: usize| s.kind(k);
    let s = Sheet::new(&[a, b, "c=(1,2)", "@rank A", "@rank [A∣b]", "@rank [A∣c]"]);
    assert!(rank(&s, 3).contains("rank = 1") && rank(&s, 4).contains("rank = 2") && rank(&s, 5).contains("rank = 1"));
    yes(&[a, b, "[A∣b]=⟦1,2,1;2,4,3⟧"]);
    no(&[a, b, "[A∣b]=⟦1,2,1;2,4,2⟧"]);
    yes(&[a, "[A∣I]=⟦1,2,1,0;2,4,0,1⟧"]);
    yes(&[a, b, "[A∣b∣A]=⟦1,2,1,1,2;2,4,3,2,4⟧"]);
    assert!(Sheet::new(&[a, "d=(1,2,3)", "[A∣d]"]).error(2).contains("行の数"));
    // 数の並び・集合の内包は、今までどおり
    assert!(Sheet::new(&["L=[1,2,4]"]).kind(0).contains("数の並び"));
    assert!(Sheet::new(&["[x∣x>0]"]).read(0).is_err());
}

fn notes(s: &Scene) -> String {
    s.notes.join("\n")
}

#[test]
fn systems_have_one_many_or_no_solutions() {
    let solve = |a: &str, b: &str| notes(&Sheet::new(&[a, b, "[A∣b]"]).scene(2));
    let n = solve("A=⟦2,1;4,5⟧", "b=(1,2)");
    assert!(n.contains("解は 1 つ: x = (1/2, 0)") && n.contains("rank A = rank [A∣b] = 2"), "{n}");
    let n = solve("A=⟦1,2;2,4⟧", "b=(1,2)");
    assert!(n.contains("解は無数（自由な変数 1 つ）: x = (1, 0) + s(−2, 1)"), "{n}");
    let n = solve("A=⟦1,2;2,4⟧", "b=(1,3)");
    assert!(n.contains("解なし: ② − 2×① が 0 = 1 になる") && n.contains("rank A = 1 < rank [A∣b] = 2"), "{n}");
    // 右辺が 0 なら、核だけ
    let n = solve("A=⟦1,2,3;2,4,7⟧", "b=(0,0)");
    assert!(n.contains("x = s(−2, 1, 0)"), "{n}");
    // 小数の成分も分数で。√ は近似と書く
    assert!(solve("A=⟦0.1,0.2;0.3,0.6⟧", "b=(0.1,0.3)").contains("解は無数"));
    let n = solve("A=⟦sqrt(2),0;0,1⟧", "b=(2,1)");
    assert!(n.contains("x ≈") && n.contains("近似"), "{n}");
}

#[test]
fn an_identity_beside_gives_the_inverse() {
    let n = notes(&Sheet::new(&["A=⟦2,1;4,5⟧", "[A∣I]"]).scene(1));
    assert!(n.contains("右側が逆行列: A⁻¹ = (5/6, −1/6; −2/3, 1/3)"), "{n}");
    let n = notes(&Sheet::new(&["A=⟦1,2;2,4⟧", "[A∣I]"]).scene(1));
    assert!(n.contains("逆行列はない"), "{n}");
    // ⚙ で並べたものも同じ
    let s = Sheet::new(&["A=⟦2,1;4,5⟧"]).set("linalg", "elim").set("elimbeside", "I");
    assert!(notes(&s.scene(0)).contains("A⁻¹ = (5/6, −1/6; −2/3, 1/3)"));
}

/// コマ k の、線の層 i の 2 点
fn line_at(s: &Scene, i: usize, k: usize) -> Vec<f64> {
    let t = s.frames.as_ref().unwrap().tracks.iter().find(|t| t.target == Target::Lines(i) && t.part == Part::All).unwrap();
    let n = s.lines[i].points.len();
    t.data[k * n..(k + 1) * n].to_vec()
}

#[test]
fn the_solution_is_written_as_fractions() {
    let s = Sheet::new(&["A=⟦1,1/2;1/2,1⟧", "b=(1,1)", "[A∣b]"]).scene(2);
    assert_eq!(s.labels.iter().map(|l| l.text.as_str()).collect::<Vec<_>>(), ["解 (2/3, 2/3)"]);
}

#[test]
fn the_common_point_does_not_move() {
    // 解 (2, −1)
    let s = Sheet::new(&["A=⟦1,3;2,5⟧", "b=(-1,-1)", "[A∣b]"]).scene(2);
    let f = s.frames.as_ref().unwrap();
    assert_eq!(s.lines.len(), 2);
    for k in 0..f.times.len() {
        for i in 0..2 {
            let p = line_at(&s, i, k);
            let cross = (p[3] - p[0]) * (-1.0 - p[1]) - (p[4] - p[1]) * (2.0 - p[0]);
            let size = (p[3] - p[0]).hypot(p[4] - p[1]);
            assert!(size > 5.0 && (cross / size).abs() < 1e-9, "コマ {k} の線 {i}: {p:?}");
        }
    }
    // 終わりは x = 2 と y = −1
    let last = f.times.len() - 1;
    assert!(line_at(&s, 0, last)[0] == 2.0 && line_at(&s, 0, last)[3] == 2.0 && line_at(&s, 1, last)[1] == -1.0);
    // 入れ替え（1 を先に取る）の途中でも交わりは同じ。2 本が重なることも無い
    let s = Sheet::new(&["A=⟦2,5;1,3⟧", "b=(-1,-1)", "[A∣b]"]).scene(2);
    for k in 0..=12 {
        let (p, q) = (line_at(&s, 0, k), line_at(&s, 1, k));
        let cross = (p[3] - p[0]) * (-1.0 - p[1]) - (p[4] - p[1]) * (2.0 - p[0]);
        assert!(cross.abs() < 1e-6);
        assert!(((p[3] - p[0]) * (q[4] - q[1]) - (p[4] - p[1]) * (q[3] - q[0])).abs() > 1.0);
    }
}

#[test]
fn a_vanished_row_has_no_line() {
    let s = Sheet::new(&["A=⟦1,2;2,4⟧", "b=(1,3)", "[A∣b]"]).scene(2);
    let f = s.frames.as_ref().unwrap();
    assert!(line_at(&s, 1, f.times.len() - 1).iter().all(|v| v.is_nan()));
    assert!(f.texts.iter().any(|t| t.contains("（0 = 1。矛盾）")), "{:?}", f.texts.last());
}

#[test]
fn a_finished_matrix_keeps_the_bar() {
    // スライダーで手が 0 になっても、▶ の棒と段の文は残る（下の行が動かない）
    let at = |a: f64| Sheet::new(&["A=⟦1,a;a,1⟧", "b=(1,1)", "[A∣b]"]).param("a", a).scene(2);
    let s = at(0.0);
    let f = s.frames.as_ref().unwrap();
    assert!(s.kind.ends_with("（0 手）"));
    assert!(f.times.len() == 2 && f.texts[1].contains("もう終わっている形") && s.lines.len() == at(0.5).lines.len());
}

#[test]
fn planes_keep_their_common_line() {
    // x + y + z = 1、x − y = 0 …の 3 枚が 1 本の線を通る
    let s = Sheet::new(&["A=⟦1,1,1;1,-1,0;2,0,1⟧", "b=(1,0,1)", "[A∣b]"]).solid().scene(2);
    assert_eq!(s.fills.len(), 3);
    let line = s.lines.iter().find(|l| l.name == "解の全部").unwrap();
    // (0, 0, 1) と向き (1, 1, −2)
    let p = &line.points;
    assert!((p[0] - p[1]).abs() < 1e-9 && (2.0 * p[0] + p[2] - 1.0).abs() < 1e-9 && (p[3] - p[4]).abs() < 1e-9);
    // 2D の表示では、理由を書いて手順だけ
    let s = Sheet::new(&["A=⟦1,1,1;1,-1,0;2,0,1⟧", "b=(1,0,1)", "[A∣b]"]).scene(2);
    assert!(s.fills.is_empty() && notes(&s).contains("3D 表示") && s.frames.is_some());
}

#[test]
fn adding_a_row_keeps_the_area() {
    let s = Sheet::new(&["A=⟦3,1;1,2⟧"]).set("linalg", "elim").set("elimgoal", "echelon").scene(0);
    let f = s.frames.as_ref().unwrap();
    let t = f.tracks.iter().find(|t| t.target == Target::Arrows).unwrap();
    // 1 手目は入れ替え（1 が 2 行目にある）: 面積は 5 → −5、2 手目は足すだけ
    let area = |k: usize| { let v = &t.data[12 * k..12 * (k + 1)]; v[3] * v[10] - v[4] * v[9] };
    assert_eq!(f.times.len(), 25);
    assert!((area(0) - 5.0).abs() < 1e-12 && area(6).abs() < 1e-12);
    assert!((12..25).all(|k| (area(k) + 5.0).abs() < 1e-9));
}

/// 画面が頼む、手順の表（JSON の文）
fn table(rows: &[&str], k: usize, settings: &str, params: &[(&str, f64)]) -> String {
    graph_core::definitions(&rows.join("\n"));
    graph_core::view_settings(settings);
    let names: Vec<&str> = params.iter().map(|p| p.0).collect();
    let values: Vec<f64> = params.iter().flat_map(|p| [p.1, 0.0]).collect();
    let out = graph_core::view_answer("elimination", "", rows[k], &names.join(","), &values);
    graph_core::definitions("");
    out.unwrap().head
}

#[test]
fn the_table_of_steps() {
    let t = table(&["A=⟦2,1;4,5⟧", "[A∣I]"], 1, "", &[]);
    assert!(t.contains("\"say\":\"② ← ② − 2×①\"") && t.contains("\"elementary\":[\"1\",\"0\",\"−2\",\"1\"]"), "{t}");
    assert!(t.contains("\"det\":\"6\"") && t.contains("\"total\":\"1/6\""), "{t}");
    // 最後の積 E_k⋯E_1 は逆行列
    assert!(t.contains("\"product\":[\"5/6\",\"−1/6\",\"−2/3\",\"1/3\"]"), "{t}");
    assert!(t.contains("\"cases\":null,\"casesProblem\":null"));
}

#[test]
fn chosen_steps_come_first() {
    let t = table(&["A=⟦2,1;4,5⟧"], 0, "linalg=elim\nelimops=s0,1;m0,1/4", &[]);
    assert!(t.contains("\"own\":2") && t.contains("\"say\":\"① ↔ ②\"") && t.contains("\"say\":\"① ← 1/4×①\""), "{t}");
    // 続きは自動で、行き着く先は同じ
    let s = Sheet::new(&["A=⟦2,1;4,5⟧"]).set("linalg", "elim").set("elimops", "s0,1;m0,1/4").set("elimat", 2).scene(0);
    let f = s.frames.as_ref().unwrap();
    assert_eq!(f.times[f.at], 2.0);
    // できない手
    let e = |ops: &str| Sheet::new(&["A=⟦2,1;4,5⟧"]).set("linalg", "elim").set("elimops", ops).error(0);
    assert!(e("m0,0").contains("0 倍"));
    for ops in ["s0,0", "a1,1,2", "s0,5", "m1,x", "z1", "a0,1"] {
        assert!(e(ops).contains("使えません"), "{ops}");
    }
}

#[test]
fn sliders_make_cases() {
    let rows = ["A=⟦1,a;a,1⟧", "b=(1,1)", "[A∣b]"];
    let t = table(&rows, 2, "", &[("a", 1.0)]);
    // a ≠ ±1 は 1 つ、a = 1 は無数、a = −1 は無し。今は a = 1
    assert!(t.contains("\"conditions\":[\"a = 1\"],") && t.contains("\"conditions\":[\"a = −1\"],"), "{t}");
    assert!(t.contains("解は 1 つ: x = (1/(a + 1), 1/(a + 1))"), "{t}");
    assert!(t.contains("解は無数: x = (1, 0) + s(−1, 1)\",\"result\":[\"1\",\"1\",\"1\",\"0\",\"0\",\"0\"],\"now\":true"), "{t}");
    assert!(t.contains("\"verdict\":\"解なし\",\"result\":[],\"now\":false"), "{t}");
    // 行の答えは、今の値で
    let at = |a: f64| notes(&Sheet::new(&rows).param("a", a).scene(2));
    assert!(at(1.0).contains("解は無数") && at(-1.0).contains("解なし") && at(3.0).contains("x = (1/4, 1/4)"));
    // 分母の文字は、初めから 0 でない
    let t = table(&["A=⟦1/(a-1),1;1,1⟧"], 0, "linalg=elim", &[("a", 3.0)]);
    assert!(t.contains("a ≠ 1") && t.contains("a = 2") && !t.contains("\"a = 1\""), "{t}");
    // √ の中の文字は、表を出さない
    let t = table(&["A=⟦sqrt(a),1;1,1⟧"], 0, "linalg=elim", &[("a", 3.0)]);
    assert!(t.contains("\"cases\":null,\"casesProblem\":\"成分が"), "{t}");
}

#[test]
fn written_systems_and_vector_equations() {
    let s = Sheet::new(&["x+2y=3,2x-y=1"]).set("linalg", "elim").scene(0);
    assert!(notes(&s).contains("x = (1, 1)") && s.lines.len() == 2, "{:?}", s.notes);
    // 右辺に文字があっても、両辺に散っていても
    let s = Sheet::new(&["x-1=2y,3=2x-y+4"]).set("linalg", "elim").scene(0);
    assert!(notes(&s).contains("x = (−1, −1)"), "{:?}", s.notes);
    // 1 次でない連立は、今までの図
    assert!(Sheet::new(&["x^2+y=3,x-y=1"]).set("linalg", "elim").kind(0).contains("連立"));
    let rows = ["A=⟦2,1;4,5⟧", "b=(1,2)", "Ax=b"];
    let before = Sheet::new(&rows).kind(2);
    assert_eq!(before, "Ax = b の解 x = (0.5, 0)");
    let s = Sheet::new(&rows).set("linalg", "elim").scene(2);
    assert!(s.kind.starts_with("[A∣b] の掃き出し") && notes(&s).contains("x = (1/2, 0)"));
}

#[test]
fn ordinary_rows_are_left_alone() {
    // ⚙ を入れなければ、行列・連立の行は今までどおり
    assert_eq!(Sheet::new(&["A=⟦2,1;4,5⟧"]).kind(0), "A の定義（列ベクトル）");
    assert_eq!(Sheet::new(&["x+2y=3,2x-y=1"]).kind(0), "連立方程式の曲線");
    // L・U・C・R がスライダーなら、A = LU は数の積
    let s = Sheet::new(&["A=LU"]).param("L", 2.0).param("U", 3.0);
    assert!(!s.kind(0).contains("分解"));
    // A が 2 度決められていても、分解の形でなければ触らない
    assert!(!Sheet::new(&["A=⟦2,1;4,5⟧", "A=⟦1,0;0,1⟧"]).kind(1).contains("分解"));
}

#[test]
fn eigenvalues_are_not_read_from_the_echelon_form() {
    let s = Sheet::new(&["A=⟦2,1;4,5⟧"]).set("linalg", "elim").scene(0);
    assert!(notes(&s).contains("対角は固有値ではない"));
    let n = notes(&Sheet::new(&["A=⟦1,2,1;2,4,3⟧"]).set("linalg", "elim").solid().scene(0));
    assert!(n.contains("行空間 span{(1, 2, 0), (0, 0, 1)}、核 span{(−2, 1, 0)}") && n.contains("列空間 span{(1, 2), (1, 3)}、左の核 {0}"), "{n}");
}

#[test]
fn exact_values_of_factors() {
    let at = |rows: &[&str]| {
        let params = graph_core::eval::Params::new();
        let _d = graph_core::expand::install(graph_core::expand::Defs::parse(&rows.join("\n"), &params));
        graph_core::exact::evaluate(rows[rows.len() - 1], &params).latex
    };
    assert_eq!(at(&["A=⟦2,1;4,5⟧", "PA=LU", "U"]), r"\begin{pmatrix}2 & 1\\0 & 3\end{pmatrix}");
    assert_eq!(at(&["M=⟦sqrt(2),2;1,sqrt(2)⟧", "{rref} (M)"]), r"\begin{pmatrix}1 & \sqrt{2}\\0 & 0\end{pmatrix}");
    assert_eq!(at(&["A=⟦3,1;1,1⟧", "b=(1,0)", "{rref} ([A∣b])"]), r"\begin{pmatrix}1 & 0 & \frac{1}{2}\\0 & 1 & -\frac{1}{2}\end{pmatrix}");
}
