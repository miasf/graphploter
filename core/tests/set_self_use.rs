//! 自分自身を（直接・互いに）使う集合の定義（#387）: 計算エンジンが落ちず（前はスタックがあふれ、ページ全体が止まった）、
//! 定義の行と使う行に「自分を使っている」と分かる誤りを出し、輪に入っていない行は今までどおり描く。
//! スタックがあふれるとプロセスごと落ちるので、1 つの図を 1 つのテストにする（nextest は 1 テスト 1 プロセス）

use graph_core::equation::{compile_with, Space};
use graph_core::eval::Params;
use graph_core::expand::{install, kind_label, Defs};

/// 図（行の並び）の 1 行を読む: 種類の文か誤り
fn row(line: &str, defs: &str, space: &Space) -> Result<String, String> {
    let params = Params::new();
    let _d = install(Defs::parse(defs, &params));
    compile_with(line, &params, space).map(|p| kind_label().unwrap_or_else(|| p.kind_label()))
}

const ALIVE: &str = "D = ⦃(x,y)∣x^2+y^2≤1⦄";

/// `lines` を図にして、`bad` の番号の行は「自分を使っている」誤り、ほかの行は誤りなし。生きている行 D はいつも描ける
fn check(lines: &[&str], bad: &[usize]) {
    let mut all = lines.to_vec();
    all.push(ALIVE);
    let defs = all.join("\n");
    let mut wrong = Vec::new();
    for space in [Space::standard(), Space::basic(2, [0, 1, 2], vec![0.0; 3])] {
        for (k, line) in all.iter().enumerate() {
            let r = row(line, &defs, &space);
            let ok = match &r {
                Ok(_) => !bad.contains(&k),
                Err(e) => bad.contains(&k) && e.contains("自分") && e.contains("使って"),
            };
            if !ok {
                wrong.push(format!("{line}: {r:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

macro_rules! cases {
    ($($name:ident: $lines:expr => $bad:expr;)*) => { $(#[test] fn $name() { check(&$lines, &$bad); })* };
}

cases! {
    // 集合の演算
    union: ["A = A∪⦃(x,y)∣y=0⦄"] => [0];
    union_twice: ["A = A∪A"] => [0];
    inter: ["A = A∩⦃(x,y)∣y=0⦄"] => [0];
    minus: ["C = ⦃(x,y)∣y>0⦄", "A = A∖C"] => [1];
    minus_right: ["C = ⦃(x,y)∣y>0⦄", "A = C∖A"] => [1];
    sym_diff: ["C = ⦃(x,y)∣y>0⦄", "A = A△C"] => [1];
    complement: ["A = Aᶜ"] => [0];
    not_in: ["A = ⦃(x,y)∣(x,y)∉A⦄"] => [0];
    // 内包・互いに・3 つ以上・後の行
    builder: ["A = ⦃(x,y)∣(x,y)∈A⦄"] => [0];
    builder_shifted: ["A = ⦃(x,y)∣(x-1,y)∈A⦄"] => [0];
    mutual: ["A = ⦃(x,y)∣(x,y)∈B⦄", "B = ⦃(x,y)∣(x,y)∈A⦄"] => [0, 1];
    mutual_union: ["A = B∪D", "B = A∩D"] => [0, 1];
    three: ["A = B∪D", "B = C∪D", "C = A∪D"] => [0, 1, 2];
    four: ["A = B∪D", "B = C∪D", "C = E∖D", "E = ⦃(x,y)∣(x,y)∈A, x>0⦄"] => [0, 1, 2, 3];
    later_uses_earlier: ["B = A∪D", "A = ⦃(x,y)∣(x,y)∈B, x>0⦄"] => [0, 1];
    numbered: ["A_1 = A_2∪D", "A_2 = A_1∩D"] => [0, 1];
    one_dimensional: ["A = ⦃x∣x∈A⦄"] => [0];
    interval_union: ["A = ⦃x∣x∈[0,1]∪A⦄"] => [0];
    // 直積・冪
    product: ["A = ⦃(x,y)∣(x,y)∈A×ℝ⦄"] => [0];
    product_exists: ["A = ⦃x∣(x,1)∈A×[0,1]⦄"] => [0];
    // 像・逆像・逆関係・合成・関係
    image: ["f(x,y) = (y,x)", "A = f[A]∪D"] => [1];
    preimage: ["f(x) = x+1", "A = ⦃x∣x∈f^(-1)[A]⦄"] => [1];
    inverse_mutual: ["B = A^(-1)", "A = B∪D"] => [0, 1];
    compose_mutual: ["B = A∘D", "A = B∪D"] => [0, 1];
    relation: ["R = ⦃(x,y)∣(y,x)∈R⦄"] => [0];
    class: ["R = ⦃(x,y)∣x∈@class(1,R)⦄"] => [0];
    // 位相の演算
    boundary: ["A = ∂A∪D"] => [0];
    closure_mutual: ["B = @cl(A)", "A = B∪D"] => [0, 1];
    // ∃・∀ の範囲と中身
    exists_body: ["A = ⦃(x,y)∣@exists(a,0,1) (x-a,y)∈A⦄"] => [0];
    forall_body: ["A = ⦃(x,y)∣@forall(a,0,1) (a x,y)∈A⦄"] => [0];
    // 番号つきの和集合
    big_union: ["A = ⦃(x,y)∣@bigcup(k; 0<=k<=2) (x-k,y)∈A⦄"] => [0];
    // 順序の集合
    upper_bounds: ["A = ⦃x∣x∈@ub(A)⦄"] => [0];
    supremum: ["A = ⦃x∣x<@supof(A)⦄"] => [0];
    // 関数・数列の定義の中の集合を通る輪
    through_function: ["f(x) = @cases(1, (x∈A); 0)", "A = ⦃x∣f(x)>0⦄"] => [0, 1];
    through_two_functions: ["f(x) = g(x)+1", "g(x) = @cases(1, (x∈A); 0)", "A = ⦃x∣f(x)>0⦄"] => [0, 1, 2];
    // 使う行も、理由の文
    used_by_rows: ["A = A∪D", "(1,0)∈A", "(x,y)∈A", "A⊆D", "D⊆A", "A∩D", "B = A∖D", "(x,y)∈B", "A"] => [0, 1, 2, 3, 4, 5, 6, 7, 8];
    // 書いている途中: A を定義した図に A = A∖C を足した瞬間。前の行の絵は今までどおり
    while_typing: ["A = ⦃(x,y)∣x^2+y^2≤4⦄", "C = ⦃(x,y)∣y>0⦄", "A = A∖C"] => [2];
}

/// 数列を通る輪は、番号が違えば輪でない（A が a_5 を使い、a_n が n ∈ A を使っても、a_1 は決まる）。項の守りに任せる今の動きのまま
#[test]
fn sequences_are_not_nodes() {
    let defs = "a_(n) = @cases(1, (n∈A); 0)\nA = ⦃1,2,a_(5)⦄∪∅";
    let sp = Space::standard();
    assert!(row("y = a_(1)", defs, &sp).is_ok());
    assert!(row("y = a_(5)", defs, &sp).unwrap_err().contains("数列の参照が循環しています"));
}

/// 誤りの文: どの名前をどう通って戻るかを書く
#[test]
fn message_names_the_loop() {
    let sp = Space::basic(2, [0, 1, 2], vec![0.0; 3]);
    let one = "A = A∪⦃(x,y)∣y=0⦄";
    let e = row(one, one, &sp).unwrap_err();
    assert!(e.contains("集合 A の定義が、自分（A）を使っています"), "{e}");
    let defs = "A = B∪D\nB = C∪D\nC = A∪D\nD = ⦃(x,y)∣x>0⦄";
    let e = row("B = C∪D", defs, &sp).unwrap_err();
    assert!(e.contains("集合 B の定義") && e.contains("B → C → A → B"), "{e}");
}

/// 輪でない深い鎖（50 段）は、最後まで正しく読める
#[test]
fn deep_chain_is_fine() {
    let mut lines = vec!["A_0 = ⦃(x,y)∣x^2+y^2≤4⦄".to_string()];
    for k in 1..=50 {
        lines.push(match k % 2 {
            0 => format!("A_{k} = ⦃(x,y)∣(x,y)∈A_{}⦄", k - 1),
            _ => format!("A_{k} = A_{}∩⦃(x,y)∣y<3⦄", k - 1),
        });
    }
    let defs = lines.join("\n");
    let sp = Space::basic(2, [0, 1, 2], vec![0.0; 3]);
    for line in &lines {
        let r = row(line, &defs, &sp);
        assert!(r.is_ok(), "{line}: {r:?}");
    }
    assert_eq!(row("(1,0)∈A_50", &defs, &sp).unwrap(), "成り立つ（真）");
    assert_eq!(row("(3,0)∈A_50", &defs, &sp).unwrap(), "成り立たない（偽）");
    // ∃・逆関係を鎖の底に置いても（深さの上限で黙って読み落とさない）
    for bottom in ["A_0 = ⦃(x,y)∣@exists(a,0,1) x=a+y⦄", "A_0 = ⦃(x,y)∣(y,x)∈D^(-1)⦄"] {
        let mut l = vec![ALIVE.to_string(), bottom.to_string()];
        l.extend((1..=50).map(|k| format!("A_{k} = A_{}∩⦃(x,y)∣y<3⦄", k - 1)));
        let r = row(l.last().unwrap(), &l.join("\n"), &sp);
        assert!(r.is_ok(), "{bottom}: {r:?}");
    }
}

/// とても深い入れ子は、スタックがあふれる前に理由の文で止める（200 段までは読める）
#[test]
fn very_deep_chain_stops_with_a_reason() {
    let mut lines = vec!["A_0 = ⦃(x,y)∣x^2+y^2≤4⦄".to_string()];
    lines.extend((1..=400).map(|k| format!("A_{k} = A_{}∩⦃(x,y)∣y<3⦄", k - 1)));
    let defs = lines.join("\n");
    let sp = Space::standard();
    assert_eq!(row("(1,0)∈A_200", &defs, &sp).unwrap(), "成り立つ（真）");
    let e = row("(1,0)∈A_400", &defs, &sp).unwrap_err();
    assert!(e.contains("入れ子が深すぎます"), "{e}");
}

/// A を 2 度定義した図の動きは変えない: それぞれの行は自分の右辺を描き、使う行は後の定義
#[test]
fn defined_twice_is_unchanged() {
    let sp = Space::basic(2, [0, 1, 2], vec![0.0; 3]);
    let defs = "A = ⦃(x,y)∣x>0⦄\nA = ⦃(x,y)∣y>5⦄";
    for l in defs.lines() {
        row(l, defs, &sp).unwrap();
    }
    assert_eq!(row("(1,0)∈A", defs, &sp).unwrap(), "成り立たない（偽）");
    // 自分を使う行が先にあり、後の行が普通の定義なら、名前 A は後の行（定義の表では後の行が勝つ。今までどおり）
    let defs = "A = A∖⦃(x,y)∣y>1⦄\nA = ⦃(x,y)∣x>0⦄";
    for l in defs.lines() {
        row(l, defs, &sp).unwrap();
    }
    assert_eq!(row("(1,0)∈A", defs, &sp).unwrap(), "成り立つ（真）");
}

/// 束縛した変数の名前が集合と同じでも、輪とまちがえない
#[test]
fn bound_names_are_not_self_use() {
    let sp = Space::basic(2, [0, 1, 2], vec![0.0; 3]);
    for l in ["S = ⦃(S,y)∣S>y⦄", "S = ⦃(x,y)∣@exists(S,0,1) x=S+y⦄"] {
        let r = row(l, l, &sp);
        assert!(r.as_ref().err().is_none_or(|e| !e.contains("自分")), "{l}: {r:?}");
    }
}
