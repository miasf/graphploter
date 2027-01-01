//! 極限・級数・不等式・微積分の公式を、教科書に書いてあるとおりに入れた行の真偽。表は `data/analysis_formulas.tsv`
//! （1 列目: T = 真、F = 偽、? = 真か偽かを言わない。2 列目: 計算エンジンの文。前の行は ` ; ` で区切り、`$a1=1` はスライダー。3 列目: LaTeX）。
//! 答えは手計算。LaTeX から 2 列目の文になることは `web/src/lib/analysisFormulas.test.ts` が確かめる。
//!
//! 読む段: 決めていない数列の定理（textbook/sequence_laws.rs）・関数の性質の含意（textbook/function_laws.rs）・平均値の定理と積分の不等式
//! （textbook/mean_values.rs）・べき級数（derivatives/formal_series.rs）・階数が文字の公式（derivatives/any_order.rs）・収束の言葉
//! （limits_state/convergence_words.rs）・∀ を省いた番号の文（judge/unsaid_index.rs）・端で接する不等式と階乗（judge/ladder.rs）・
//! 後ろに書いた範囲（views/ranged_claims.rs）・log は自然対数（second_reading.rs）

#[path = "common/view.rs"]
mod view;

use view::Sheet;

const TABLE: &str = include_str!("data/analysis_formulas.tsv");

fn kind(text: &str) -> String {
    let (sliders, rows): (Vec<&str>, Vec<&str>) = text.split(" ; ").partition(|r| r.starts_with('$'));
    let sheet = sliders.iter().fold(Sheet::new(&rows), |s, p| {
        let (n, v) = p[1..].split_once('=').expect("スライダー");
        s.param(n, v.parse().expect("スライダーの値"))
    });
    match sheet.set("line", true).read(rows.len() - 1) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

/// 種類の文が言っている真偽（図のまま、注で言うものも）
fn said(k: &str) -> char {
    if k.starts_with("成り立つ（真）") || k.contains("でも成り立つ（真）") {
        'T'
    } else if k.starts_with("成り立たない（偽）") || k.starts_with("一般には成り立たない（偽）") || k.contains("としては偽") {
        'F'
    } else {
        '?'
    }
}

/// `part` 番目（8 つに分けて並べて流す）
fn check(part: usize) {
    let mut bad = Vec::new();
    for l in TABLE.lines().filter(|l| !l.starts_with('#') && !l.is_empty()).skip(part).step_by(8) {
        let mut cells = l.split('\t');
        let (Some(want), Some(text)) = (cells.next().and_then(|w| w.chars().next()), cells.next()) else { panic!("表の行: {l}") };
        let k = kind(text);
        if said(&k) != want {
            bad.push(format!("{want} {text}\n    {k}"));
        }
    }
    assert!(bad.is_empty(), "{} 行:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn rows_0() {
    check(0);
}

#[test]
fn rows_1() {
    check(1);
}

#[test]
fn rows_2() {
    check(2);
}

#[test]
fn rows_3() {
    check(3);
}

#[test]
fn rows_4() {
    check(4);
}

#[test]
fn rows_5() {
    check(5);
}

#[test]
fn rows_6() {
    check(6);
}

#[test]
fn rows_7() {
    check(7);
}

/// 条件として書いた行・1 つの数列や関数を決める行には、真偽を言わない
#[test]
fn conditions_are_not_judged() {
    for text in [
        "@lim(n,∞) a_(n)= {alpha}",
        "@sum(n,1,∞) a_(n) は収束",
        "b^(2)<4ac",
        "a+b>c",
        "@int(x,0,1)(f(x)) =1",
        "0<=a_(n)<=b_(n)",
        "a>0",
    ] {
        let k = kind(text);
        assert_eq!(said(&k), '?', "{text}: {k}");
    }
}

/// 底 10 の log の答えは、そのまま
#[test]
fn common_logarithms_stay() {
    for (text, want) in [("log 100=2", 'T'), ("log 100=3", 'F'), ("log 2+ log 5=1", 'T'), ("ln x= log x", '?')] {
        let k = kind(text);
        assert_eq!(said(&k), want, "{text}: {k}");
        assert!(!k.contains("自然対数"), "{text}: {k}");
    }
}

/// ほかの行に関数 $h(x)$ があっても、$\lim_{h\to0}$ の $h$ は極限の変数
#[test]
fn a_bound_letter_is_not_the_function() {
    for (own, want) in [
        ("@lim(h,0) ((f(a+h)-f(a-h))/(2h))=f'(a)", 'T'),
        ("@lim(h,0) ((f(a+h)-f(a-h))/(h))=f'(a)", 'F'),
        ("f'(x)= @lim(h,0) ((f(x+h)-f(x))/(h))", 'T'),
    ] {
        for other in ["h(x)=x^(5)", "h(x)= cos x"] {
            let k = kind(&format!("{other} ; {own}"));
            assert_eq!(said(&k), want, "{other} ; {own}: {k}");
        }
    }
}

/// $X_k\sim N(0,1)$ は分布で、漸近の主張ではない。その下の平均の行にも、真偽を言わない
#[test]
fn distributions_are_not_asymptotics() {
    for text in ["$n=6 ; X_(k)∼N(0,1)", "$n=6 ; X_(k)∼N(0,1) ; M=((1)/(n)) @sum(k,1,n) X_(k)"] {
        let k = kind(text);
        assert!(k.contains("の定義"), "{text}: {k}");
    }
}

/// 真にも偽にもできない log の行は、底 10 で成り立たなくても偽と言わない
#[test]
fn undecided_logarithms_are_not_false() {
    let k = kind("log ((1+x)/(1-x))=2(x+((x^(3))/(3))+((x^(5))/(5))+…), abs(x)<1");
    assert!(said(&k) != 'F' && k.contains("自然対数"), "{k}");
}

/// 遠い項が計算できない漸化式の行は、誤りのまま（定義の式を「どの n でも成り立つ」と言わない）
#[test]
fn a_recurrence_is_not_a_claim() {
    use graph_core::eval::Params;
    let params: Params = [("r", 3.99), ("x1", 0.2)].into_iter().map(|(n, v)| (n.to_string(), num_complex::Complex64::new(v, 0.0))).collect();
    let row = "x_(n+1)=rx_(n)(1-x_(n))";
    let mut own = [row.to_string()];
    let _defs = graph_core::generic::install(row, &mut own, &params).expect("一覧");
    let far = [20_000.0, 20_100.0, -1.0, 1.0, -1.0, 1.0];
    match graph_core::views::look(&own[0], &params, &graph_core::equation::Space::standard(), far, true, "line=true") {
        Ok(l) => assert!(!l.kind.contains("（真）"), "{}", l.kind),
        Err(e) => assert!(e.contains("初項の丸め"), "{e}"),
    }
}

/// 初項の無い漸化式の行と、その下の等式で、項を深くさかのぼって止まらない（スタックの小さいスレッドで）
#[test]
fn recurrences_without_first_terms_do_not_overflow() {
    let rows = ["a_(n+2)-5a_(n+1)+6a_(n)=0", "a_(n+2)=5a_(n+1)-6a_(n) ; a_(n+1)a_(n-1)-a_(n)^(2)=6^(n)", "2a_(n+1)=a_(n)+a_(n+2) ; a_(n+3)-a_(n+2)=a_(n+1)-a_(n)"];
    for text in rows {
        let k = std::thread::Builder::new().stack_size(2 << 20).spawn(move || kind(text)).expect("スレッド").join().expect("止まらない");
        // 2 行目の等式は、始めの項によらずには成り立たない（a_1 = 1、a_2 = 2 なら左辺は 0）
        assert!(said(&k) != 'F' || text.contains("6^(n)") && k.starts_with("一般には"), "{text}: {k}");
    }
}
