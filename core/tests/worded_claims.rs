//! 言葉と式の混ざった、教科書の文のままの主張の答え合わせ（`data/worded_claims.tsv`。読む段は `core/src/worded.rs` と `web/src/lib/wordedClaims.ts`）。
//!
//! 行の文は、同じ名前の `.txt`（web の `unseenTables.test.ts` が、画面の変換で作る）。「≠偽」「≠真」は、反対の答えを言わないことだけを見る

#[allow(dead_code)]
#[path = "../examples/row_table.rs"]
mod tool;

/// 種類の文の、言い切った真偽
fn said(kind: &str) -> &'static str {
    let yes = kind.find("（真）");
    let no = ["（偽）", "としては偽"].iter().filter_map(|w| kind.find(w)).min();
    match (yes, no) {
        (Some(a), Some(b)) => if a < b { "真" } else { "偽" },
        (Some(_), None) => "真",
        (None, Some(_)) => "偽",
        _ => "",
    }
}

fn answer(text: &str) -> [String; 4] {
    let text = text.to_string();
    // 前の行の覚え書きが残らないように、1 組ごとに新しいスレッドで
    let run = std::thread::Builder::new().stack_size(64 << 20).spawn(move || tool::answer("line all view=10", &text));
    run.expect("スレッド").join().unwrap_or_else(|_| ["止まった".into(), String::new(), String::new(), String::new()])
}

fn check(table: &str, texts: &str, part: usize, parts: usize) {
    let rows: Vec<Vec<&str>> = table.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).map(|l| l.split('\t').collect()).collect();
    let texts: Vec<&str> = texts.lines().collect();
    assert_eq!(rows.len(), texts.len(), "web の unseenTables.test.ts --write で .txt を作り直す");
    let bad: Vec<String> = rows
        .iter()
        .zip(&texts)
        .skip(part)
        .step_by(parts)
        .filter_map(|(c, text)| {
            let [end, kind, ..] = answer(text);
            let got = if end == "答えた" { said(&kind) } else { "" };
            let fine = match c[3] {
                "≠偽" => got != "偽",
                "≠真" => got != "真",
                want => got == want,
            };
            (!fine).then(|| format!("{} 番 {}\n    答え {}（{}）、判定 {end} {kind}", c[0], c[2], c[3], c[4]))
        })
        .collect();
    assert!(bad.is_empty(), "{} 個が違う:\n{}", bad.len(), bad.join("\n"));
}

macro_rules! parts {
    ($($name:ident $k:literal)*) => {$(
        #[test]
        fn $name() {
            check(include_str!("data/worded_claims.tsv"), include_str!("data/worded_claims.txt"), $k, 6);
        }
    )*};
}
parts! { worded_claims_1 0 worded_claims_2 1 worded_claims_3 2 worded_claims_4 3 worded_claims_5 4 worded_claims_6 5 }

/// 文の中の文字に、上の行かスライダーで値があれば、その値で読む。必要条件の文は、文字を動かして読む
#[test]
fn letters_with_values_keep_them() {
    let tree = |varies: &str| format!("$a=3 ; @worded⟪⟫⟪⟫L⟪{varies}a∈ℝ;x∈ℝ␟x>a⇒x>2␟x > a ⇒ x > 2⟫");
    assert_eq!(said(&answer(&tree(""))[1]), "真");
    assert_eq!(said(&answer(&tree("").replace("$a=3", "$a=1"))[1]), "偽");
    // どの文字にも値があるとき
    let fixed = "$a=1 ; @worded⟪⟫⟪⟫L⟪!a∈ℝ␟a^(2)=1⇒a=1␟a² = 1 ⇒ a = 1⟫";
    assert_eq!(said(&answer(fixed)[1]), "偽");
}

/// 下の行の条件として読むときは、今までの変換の文のまま（「f は単射」の行を、条件から落とさない）
#[test]
fn a_worded_row_above_is_still_a_condition() {
    let above = "@worded⟪f は単射⟫⟪⟫P⟪L⟪␟f は単射␟f は単射⟫⟫";
    assert_eq!(said(&answer(&format!("{above} ; f^(-1)(f(A))=A"))[1]), "真");
}

/// 部分が読めないときは、その部分を示して断る
#[test]
fn the_part_left_is_named() {
    let [end, kind, ..] = answer("@worded⟪⟫⟪f(x)=x^(2)⟫A⟪L⟪␟f は x=0 で連続␟f は x=0 で連続⟫L⟪␟f は x=0 でなめらか␟f は x=0 でなめらか⟫⟫");
    assert_eq!(end, "誤り");
    assert!(kind.contains("「f は x=0 でなめらか」の部分が読めません"), "{kind}");
    let [end, kind, ..] = answer("空集合はすべての集合の部分集合である");
    assert_eq!(end, "誤り");
    assert!(kind.contains("の部分が読めません"), "{kind}");
}

/// 「B のときに限り A」: A⇒B だけが成り立つときは、真とも偽とも言わない
#[test]
fn only_when_is_not_guessed() {
    let row = |a: &str, b: &str| format!("@worded⟪⟫⟪⟫W⟪L⟪!x∈ℝ␟{a}⇒{b}␟⟫L⟪!x∈ℝ␟{b}⇒{a}␟⟫⟫");
    assert_eq!(said(&answer(&row("x=1", "x^(2)=1"))[1]), "");
    assert_eq!(said(&answer(&row("x^(2)=1", "x=1"))[1]), "偽");
    assert_eq!(said(&answer(&row("x^(3)=1", "x=1"))[1]), "真");
}

/// 値の無い点・意味を決めていない名前は、反例にしない
#[test]
fn a_point_without_a_value_is_no_counterexample() {
    let [_, kind, ..] = answer("@worded⟪⟫⟪f(x)= tan x⟫L⟪␟@forall(x) f(x+ pi )=f(x)␟f(x+π) = f(x)⟫");
    assert_ne!(said(&kind), "偽", "{kind}");
}
