//! 担当 ka3: 集合・論理・位相・関係の文の、教科書の書き方のままの行が、正しい真偽になること。
//!
//! 文の答えは `data/sets_logic_topology.tsv`（番号・分野・行（LaTeX）・答え・理由）。`data/sets_logic_topology.txt` は、その行を画面が
//! 計算エンジンの文に直したもの（同じ順。web の `latexSetsLogicTopology.test.ts` が、今の変換と同じかを見る）。
//! 答えの `真?`・`偽?` は、まだ決められない行（反対の答えを言わないことだけを見る）
use graph_core::equation::{Plot, Space};
use graph_core::eval::Params;
use num_complex::Complex64;

const WIDE: [f64; 6] = [-30.0, 30.0, -30.0, 30.0, -30.0, 30.0];

/// 最後の行の答えの文と、図の注
fn answer(rows: &[&str], sliders: &[(&str, f64)]) -> String {
    graph_core::mesh::set_fixed_timing(true);
    let params: Params = sliders.iter().map(|(n, v)| (n.to_string(), Complex64::new(*v, 0.0))).collect();
    let (row, defs) = rows.split_last().unwrap();
    let mut own = [row.to_string()];
    let opened = graph_core::generic::install(&defs.join("\n"), &mut own, &params);
    if let Err(e) = &opened {
        return format!("誤り: {e}");
    }
    match graph_core::views::look(&own[0], &params, &Space::standard(), WIDE, true, "line=true") {
        Ok(l) => match &l.plot {
            Plot::Scene(s) => format!("{} ‖ {}", l.kind, s.notes.join(" / ")),
            _ => l.kind,
        },
        Err(e) => format!("誤り: {e}"),
    }
}

/// 表を分けて流す（1 つのテストが長くならないように）
fn table(part: usize) {
    const PARTS: usize = 12;
    let pick = |t: &'static str| t.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).skip(part).step_by(PARTS).collect::<Vec<&str>>();
    let (want, rows) = (pick(include_str!("data/sets_logic_topology.tsv")), pick(include_str!("data/sets_logic_topology.txt")));
    assert_eq!(want.len(), rows.len(), "表と、直した行の数が違う");
    // 名前の表はスレッドごとなので、行ごとに新しいスレッドで読む（スタックも大きくする）
    let wrong: Vec<String> = want.iter().zip(rows).filter_map(|(w, line)| {
        let w: Vec<&str> = w.split('\t').collect();
        let got = std::thread::Builder::new().stack_size(64 << 20).spawn(move || answer(&line.split(" ; ").collect::<Vec<_>>(), &[])).unwrap().join().unwrap_or("落ちた".into());
        let (truth, open) = (w[3].starts_with('真'), w[3].ends_with('?'));
        let (own, other) = if truth { ("（真）", "（偽）") } else { ("（偽）", "（真）") };
        (got.contains(other) || !open && !got.contains(own)).then(|| format!("{} 番 {}\n    答え {}（{}）、判定 {got}", w[0], w[2], w[3], w[4]))
    }).collect();
    assert!(wrong.is_empty(), "{} 個が違う:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn textbook_rows_get_the_right_answer_01() {
    table(0);
}

#[test]
fn textbook_rows_get_the_right_answer_02() {
    table(1);
}

#[test]
fn textbook_rows_get_the_right_answer_03() {
    table(2);
}

#[test]
fn textbook_rows_get_the_right_answer_04() {
    table(3);
}

#[test]
fn textbook_rows_get_the_right_answer_05() {
    table(4);
}

#[test]
fn textbook_rows_get_the_right_answer_06() {
    table(5);
}

#[test]
fn textbook_rows_get_the_right_answer_07() {
    table(6);
}

#[test]
fn textbook_rows_get_the_right_answer_08() {
    table(7);
}

#[test]
fn textbook_rows_get_the_right_answer_09() {
    table(8);
}

#[test]
fn textbook_rows_get_the_right_answer_10() {
    table(9);
}

#[test]
fn textbook_rows_get_the_right_answer_11() {
    table(10);
}

#[test]
fn textbook_rows_get_the_right_answer_12() {
    table(11);
}

#[track_caller]
fn says(rows: &[&str], words: &[&str]) {
    let k = answer(rows, &[]);
    for w in words {
        assert!(k.contains(w), "{rows:?}: 「{w}」が無い: {k}");
    }
}

/// 偽には、確かめられる反例が付く
#[test]
fn counterexamples_are_shown() {
    says(&["@interior (A∪B)=@interior A∪@interior B"], &["（偽）", "反例（ℝ の部分集合）", "A = ", "B = "]);
    says(&["∂(∂A)=∂A"], &["（偽）", "A = ℚ"]);
    says(&["f:X→Y", "f(A∩B)=f(A)∩f(B)"], &["（偽）", "f(1) = 1", "f(2) = 1"]);
    says(&["S∘R=R∘S"], &["（偽）", "S = {", "R = {"]);
    says(&["(@forall(x) (P(x)∨Q(x)))⇒(@forall(x) P(x))∨(@forall(x) Q(x))"], &["（偽）", "元が 1・2 の世界", "P(", "Q("]);
    says(&["@supof(A)<=@supof(B)⇒A⊆B"], &["（偽）", "A = {", "B = {"]);
    says(&["¬(P∧Q)⇔¬P∧¬Q"], &["（偽）", "P = ", "Q = "]);
}

/// 上線は、閉包としてだけ成り立つなら閉包、補集合としてだけ成り立つなら補集合。どちらで読んだかを書く
#[test]
fn a_bar_says_how_it_is_read() {
    says(&["@cl(A∪B)=conj(A)∪conj(B)"], &["（真）", "上線は閉包と読みました", "補集合と読むと成り立ちません"]);
    says(&["@cl(A∪B)=conj(A)∩conj(B)"], &["（真）", "上線は補集合と読みました"]);
    says(&["@cl(A∩B)=conj(A)∩conj(B)"], &["（偽）", "反例"]);
    // 補集合の別の記号があれば、上線は閉包
    says(&["conj(A^(c))=(conj(A))^(c)"], &["（偽）", "上線は閉包と読みました"]);
}

/// 決めた名前のある行は、その集合・写像の話のまま
#[test]
fn defined_names_keep_their_meaning() {
    // どの集合でもの文なら偽だが、この A・B では真
    says(&["A=(0,1)", "B=(2,3)", "@interior(A∪B)=@interior(A)∪@interior(B)"], &["（真）"]);
    says(&["f(x)=2x+1", "f([0,1])=[1,3]"], &["（真）"]);
    says(&["f(x)=x^(2)", "f^(-1)([1,4])=[1,2]"], &["（偽）"]);
    // 1 つだけ決めた行は、ここでは答えない
    let k = answer(&["A=(0,1)", "@interior(A∪B)=@interior(A)∪@interior(B)"], &[]);
    assert!(!k.contains("どの集合"), "{k}");
    // 名前を決める行は、定義のまま
    let k = answer(&["B=f(A)"], &[]);
    assert!(!k.contains("（真）") && !k.contains("（偽）"), "{k}");
}

/// 決めていない文字でも、ほかの読み方のある行は、どの集合でもの文にしない
#[test]
fn other_readings_are_left_alone() {
    // 縁の無い図形・個数・行列の逆
    for row in ["∂M=∅", "∂(∂M)=∅", "n(A∪B)=n(A)", "A^(-1)=B", "mu(A∪B)=mu(A)"] {
        let k = answer(&[row], &[]);
        assert!(!k.contains("（偽）") && !k.contains("（真）"), "{row}: {k}");
    }
    // 決めた集合 X の上の類は X の部分集合。整数の全体の類と読まない
    let k = answer(&["X=(⦃1,2,3,4,5,6⦄)", "x∼y⇔mod((x)-(y),3)=0", "@gauss(2)=⦃2,5⦄"], &[]);
    assert!(!k.contains("（偽）"), "{k}");
    // 宣言があれば、どの文字でも写像
    says(&["n:X→Y", "n(A∪B)=n(A)∪n(B)"], &["（真）"]);
}

/// ℝ の連結性を使う文は、全体を ℝ と書いたときだけ真と言う
#[test]
fn connected_spaces_are_named() {
    says(&["∂A=∅⇔A=∅∨A=ℝ"], &["（真）", "ℝ が連結"]);
    let k = answer(&["∂A=∅⇔A=∅∨A=X"], &[]);
    assert!(!k.contains("（真）") && !k.contains("（偽）") && k.contains("連結でない空間"), "{k}");
}

/// 複素数の円板の最大: 値の行も、複素数を動かした値
#[test]
fn values_on_complex_discs() {
    for (row, want) in [
        ("@max(z; abs(z)<=1) abs(sin z)", 1.0f64.sinh()),
        ("@max(z; abs(z)<=1) abs(cos z)", 1.0f64.cosh()),
        ("@max(z; abs(z)<=2) abs(e^(z))", 2.0f64.exp()),
        ("@max(z; abs(z)<=1) abs(z-sin z)", 1.0f64.sinh() - 1.0),
        ("@max(z; abs(z)=1) abs(z^(2)-z-1)", 5.0f64.sqrt()),
        ("@min(z; abs(z)=1) abs(z^(2)+3)", 2.0),
        ("@max(z; abs(z)<=1) Im(e^(z))", 0.7088),
        // 実数の円
        ("@max(x; abs(x)<=1) abs(x^(2)-1)", 1.0),
    ] {
        let mut own = [row.to_string()];
        let _defs = graph_core::generic::install("", &mut own, &Params::new()).unwrap();
        let v = graph_core::equation::eval_constant_with(&own[0], &Params::new()).unwrap_or_else(|e| panic!("{row}: 値が無い（{}。{e:?}）", own[0])).0;
        // Im e^z の最大は e^{cos t} sin(sin t) の最大（t を細かく並べて求めた値）
        let want = if row.contains("Im(e") { (0..100_000).map(|k| f64::from(k) * 1e-4).map(|t| t.cos().exp() * t.sin().sin()).fold(0.0, f64::max) } else { want };
        assert!((v - want).abs() < 1e-6 * want.max(1.0), "{row}: {v}（正しくは {want}）");
    }
}

/// スライダーの値で決まる半径・端でも、同じ道
#[test]
fn sliders_in_the_rows() {
    let k = answer(&["@bigcap(n; n∈ℕ) (a-((1)/(n)),a+((1)/(n)))=⦃a⦄"], &[("a", 1.5)]);
    assert!(k.contains("（真）"), "{k}");
    // 決めていない a は、どの a でも
    says(&["@bigcap(n; n∈ℕ) (a-((1)/(n)),a+((1)/(n)))=⦃a⦄"], &["（真）", "a は、どの実数でもよい"]);
    let k = answer(&["⦃xy∣x^(2)+y^(2)<=c⦄=[-1,1]"], &[("c", 2.0)]);
    assert!(!k.contains("（偽）"), "{k}");
}

/// 命題論理の式: 主張の形のときだけ、恒真かを言う
#[test]
fn propositional_claims() {
    says(&["(P⇒Q)⇔(¬Q⇒¬P)"], &["命題論理の式（変数 P, Q）", "（真）", "恒真"]);
    for row in ["P∧Q", "P⇒Q", "P∧Q⇒P"] {
        let k = answer(&[row], &[]);
        assert!(k.contains("命題論理の式") && !k.contains("成り立"), "{row}: {k}");
    }
}
