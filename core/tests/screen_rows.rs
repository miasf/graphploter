//! 画面に打ったときに、計算エンジンへ実際に届く行だけで、表の答えになるか（ほかの表のテストは、上の行を全部渡している）。
//! 答えは手計算で決めた `data/screen_rows.tsv`、届く行は `data/screen_rows.txt`（web の `screenRows.test.ts` が、今の画面の渡し方と同じかを見る）

#[allow(dead_code)]
#[path = "../examples/row_table.rs"]
mod tool;

struct Row {
    name: String,
    want: &'static str,
    how: &'static str,
    /// スライダーと、一緒に渡す行
    given: Vec<&'static str>,
    text: &'static str,
}

fn rows() -> Vec<Row> {
    let table: Vec<Vec<&str>> = include_str!("data/screen_rows.tsv").lines().filter(|l| !l.starts_with('#') && !l.is_empty()).map(|l| l.split('\t').collect()).collect();
    let sent: Vec<&str> = include_str!("data/screen_rows.txt").lines().filter(|l| !l.is_empty()).collect();
    assert_eq!(table.len(), sent.len(), "表と、画面の渡す行の数が違う");
    table
        .iter()
        .zip(sent)
        .map(|(t, s)| {
            let (mark, rest) = s.split_once('\t').expect("印 TAB 行");
            let mut given: Vec<&str> = rest.split(" ; ").collect();
            let text = given.pop().expect("行");
            Row { name: format!("{} 番 {}", t[0], t[2]), want: t[3], how: if mark == "line" { "line view=10" } else { "view=10" }, given, text }
        })
        .collect()
}

/// 画面と同じく、1 行ごとに新しいスレッドで
fn kind(how: &'static str, given: &[&str], text: &str) -> String {
    let line = given.iter().copied().chain([text]).collect::<Vec<_>>().join(" ; ");
    let [end, kind, ..] = std::thread::Builder::new().stack_size(64 << 20).spawn(move || tool::answer(how, &line)).unwrap().join().expect("落ちた");
    format!("{end} {kind}")
}

#[test]
fn rows_sent_by_the_screen_give_the_answers() {
    let rows = rows();
    let (yes, no) = (rows.iter().filter(|r| r.want == "真").count(), rows.iter().filter(|r| r.want == "偽").count());
    assert!(yes >= 15 && no >= 15, "真 {yes}・偽 {no}");
    let wrong: Vec<String> = rows
        .iter()
        .filter_map(|r| {
            let got = kind(r.how, &r.given, r.text);
            let other = if r.want == "真" { "（偽）" } else { "（真）" };
            (!got.contains(&format!("（{}）", r.want)) || got.contains(other)).then(|| format!("{}\n    答え {}、判定 {got}", r.name, r.want))
        })
        .collect();
    assert!(wrong.is_empty(), "{} 個が違う:\n{}", wrong.len(), wrong.join("\n"));
}

/// 上の行を 1 つ消した途中の状態: 条件のある所で偽の文は、条件が減っても真にならない（反例は反例のまま）。
/// 文字がどの集合の元かの行 a∈R を消すと、a は数の文字になり、別の文なので見ない
#[test]
fn false_rows_stay_untrue_when_a_row_above_is_missing() {
    let mut wrong = Vec::new();
    for r in rows().iter().filter(|r| r.want == "偽") {
        for k in (0..r.given.len()).filter(|k| !r.given[*k].contains('∈')) {
            let less: Vec<&str> = r.given.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, g)| *g).collect();
            let got = kind(r.how, &less, r.text);
            if got.contains("（真）") {
                wrong.push(format!("{}\n    「{}」を消すと {got}", r.name, r.given[k]));
            }
        }
    }
    assert!(wrong.is_empty(), "{} 個が違う:\n{}", wrong.len(), wrong.join("\n"));
}

/// 条件の行をまだ打ち終えていない途中の状態: 決めていない関数・行列を、定数や数と読んで「真」と言わない
#[test]
fn unread_names_are_not_called_true() {
    for (given, text) in [
        (&[][..], "@forall(x) @forall(y) @forall(t,0,1) F((1-t)x+ty)<=(1-t)F(x)+tF(y)"),
        (&[], "@forall(x) @forall(y) @lap u(x,y)=0"),
        (&[], "@exists({lambda}) @exists(v∈[-∞,∞]×[-∞,∞]) v≠(0,0)∧Av= {lambda} v"),
        (&[], "(3,2)∈ ⦃(x,y)∣@lap g(x,y)=0⦄"),
        (&["c(t)=( cos t, sin t)"], "@int(t,0,2 pi)(F(c(t))*c'(t)) =0"),
        (&["B= ⟦1,1;0,2⟧"], "(A⊗I)(I⊗B)=B⊗A"),
        (&["A= ⟦1,0;0,2⟧", "B= ⟦-1,0;0,-2⟧"], "AX+XB=O"),
        (&["N= ⟦O,A;A,O⟧"], "N^(T)=N"),
    ] {
        let got = kind("view=10", given, text);
        assert!(!got.contains("（真）") && !got.contains("（偽）"), "{given:?} の下の {text}: {got}");
    }
    // 名前が決まれば答える。括弧の付かない使い方もある h は、今までどおり定数
    for (given, text, want) in [
        (&["A= ⟦1,2;3,5⟧", "B= ⟦1,1;0,2⟧"][..], "(A⊗I)(I⊗B)=A⊗B", "（真）"),
        (&["A= ⟦1,2;3,5⟧", "B= ⟦1,1;0,2⟧"], "(A⊗I)(I⊗B)=B⊗A", "（偽）"),
        (&["F(x)=x^(2)"], "@forall(x) @forall(y) @forall(t,0,1) F((1-t)x+ty)<=(1-t)F(x)+tF(y)", "（真）"),
        (&["F(x)=-x^(2)"], "@forall(x) @forall(y) @forall(t,0,1) F((1-t)x+ty)<=(1-t)F(x)+tF(y)", "（偽）"),
        (&[], "@forall(a) @forall(b) h(a+b)=ha+hb", "（真）"),
    ] {
        let got = kind("view=10", given, text);
        assert!(got.contains(want), "{given:?} の下の {text}: {got}");
    }
}

/// 零ベクトルなら成り立つベクトルの等式を、「どの値でも成り立たない」と言わない
#[test]
fn vector_equations_name_a_counterexample() {
    for text in ["{vec_AB} = {vec_b}", "{vec_OC} = {vec_OA} + {vec_OB}", "{vec_AB} + {vec_BC} = {vec_CA}", "{vec_a} + {vec_b} = {vec_c}"] {
        let got = kind("view=10", &[], text);
        assert!(got.contains("（偽）。反例があります") && got.contains("(1, 0)"), "{text}: {got}");
    }
    assert!(kind("view=10", &[], "{vec_AB} + {vec_BC} = {vec_AC}").contains("（真）"));
    assert!(kind("view=10", &[], "{vec_a} = {vec_a} +(1,0)").contains("でも成り立ちません"));
}

/// 条件の行をまだ打ち終えていない途中の状態: n の値の行が無い間は、要素を「無限個」と言わない
#[test]
fn sets_with_an_open_letter_are_not_called_infinite() {
    let a = "A= ⦃k∣(k∈ℤ)∧(1<=k<=n)⦄";
    for (given, text) in [(&[a][..], "{cal_P} (A)"), (&[a], "abs( {cal_P} (A))=2^(n)"), (&["S= ⦃x∣x^(2)=c⦄"], "{cal_P} (S)")] {
        let got = kind("view=10", given, text);
        assert!(!got.contains("無限個") && got.contains("決められません"), "{given:?} の下の {text}: {got}");
    }
    assert!(kind("view=10", &["$n=3", a], "{cal_P} (A)").contains("8 個"));
    assert!(kind("view=10", &[], "{cal_P} (ℝ)").contains("無限個"));
}

/// 条件の行をまだ打ち終えていない途中の状態: 1 点の値だけの関数・決めていない関数の文を「真」と言わない
#[test]
fn unsettled_functions_are_not_called_true() {
    for (given, text) in [
        (&["g(c)=0"][..], "@lim(x,c) ((g(x))/((x-c)^(2)))=g''(c)"),
        (&["h(a)=0"], "@lim(x,a) ((h(x))/((x-a)^(3)))=h'''(a)"),
        (&[], "@max(z; abs(z)<=1) abs(f(z)) = @max(z; abs(z)=1) abs(f(z))"),
    ] {
        let got = kind("view=10", given, text);
        assert!(!got.contains("（真）"), "{given:?} の下の {text}: {got}");
    }
    // 条件がそろえば答える
    let got = kind("view=10", &["g(c)=0"], "@lim(x,c) ((g(x))/(x-c))=g'(c)");
    assert!(got.contains("（真）"), "{got}");
}
