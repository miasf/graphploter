//! 積分の書き方の一覧（文書 39 の WF2b）: 積分を「範囲 × 形式か密度」の 1 つにする前の版の答えを、`data/integral_rows.tsv` に固定した。
//! 欄は、行（`;;` 区切り。最後が見る行）・値・厳密値の LaTeX・種類の文（空の欄は見ない）。書き方を足しても、ここの答えは変えない。
//! 答えが前から正しくなかった行を直したときだけ、その行の欄を書き直す。
//! mi1 で 13 行の種類の文を書き直した: 条件を積分の変数の範囲に直して原始関数で求めるようになり、「近似です」の注が当てはまらない（値は同じ）。
//! 関数の列 $F_{n+1}(x)=1+\int_0^xF_n$ の行も同じ（多項式の段は分数のまま積分するので「近似です」が当てはまらない）。
//! 端の動く積分の等式 3 行は、確かめ方の注が付いた（真偽は同じ）。$\int_{10^6}^{10^6+10^{-4}}\ln(x-10^6)\,dx$ は、点の位置の丸めで 5 桁目からずれるので、誤差の注が付いた。
//! $\int_{0\le t\le x}$ の $x<0$ は、範囲が空なので 0（前は逆向きの積分の値）。値は `many_integrals.rs` が確かめる
//! 決めていない関数の $\int_{-1}^1f(x)\,dx=0$ は、前の「真」が誤り（$f=x^2$ で $\frac23$）なので「偽」に。$\lim_{x\to\infty}\int_{-\infty}^xe^{-t^2}dt=\sqrt\pi$ の 2 行は、確かめ方の注が付いた

use graph_core::equation::Space;
use graph_core::eval::Params;

/// 行を `parts` に分けた `part` 番目（並べて流すため）
fn check(part: usize, parts: usize) {
    graph_core::mesh::set_fixed_timing(true);
    let params = Params::new();
    let mut wrong = Vec::new();
    for line in include_str!("data/integral_rows.tsv").lines().skip(part).step_by(parts) {
        let [rows, value, exact, kind] = line.split('\t').collect::<Vec<_>>()[..] else { panic!("欄の数が違う: {line}") };
        let rows: Vec<&str> = rows.split(";;").collect();
        let mut own = [rows[rows.len() - 1].to_string()];
        let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params).unwrap();
        if let Ok(want) = value.parse::<f64>() {
            let got = graph_core::equation::eval_constant(&own[0]);
            if !got.as_ref().is_ok_and(|v| (v - want).abs() <= 1e-7 * (1.0 + want.abs())) {
                wrong.push(format!("{rows:?}\n    値 {got:?}（前は {want}）"));
            }
        }
        if !exact.is_empty() {
            let got = graph_core::exact::evaluate(&own[0], &params).latex;
            if got != exact {
                wrong.push(format!("{rows:?}\n    厳密値 {got}（前は {exact}）"));
            }
        }
        if !kind.is_empty() {
            let got = graph_core::views::look(&own[0], &params, &Space::standard(), [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, "").map(|l| l.kind);
            // 偽の説明の「左 −0.003…」は桁落ちした数値で、機械の込み具合でも変わる。真偽だけを比べる
            let verdict = |k: &str| k.split("（左 ").next().unwrap_or_default().to_string();
            if got.as_deref().map(verdict) != Ok(verdict(kind)) {
                wrong.push(format!("{rows:?}\n    種類 {got:?}（前は {kind}）"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} 個の答えが変わった\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn old_integrals_keep_their_answers_1() {
    check(0, 8);
}

#[test]
fn old_integrals_keep_their_answers_2() {
    check(1, 8);
}

#[test]
fn old_integrals_keep_their_answers_3() {
    check(2, 8);
}

#[test]
fn old_integrals_keep_their_answers_4() {
    check(3, 8);
}

#[test]
fn old_integrals_keep_their_answers_5() {
    check(4, 8);
}

#[test]
fn old_integrals_keep_their_answers_6() {
    check(5, 8);
}

#[test]
fn old_integrals_keep_their_answers_7() {
    check(6, 8);
}

#[test]
fn old_integrals_keep_their_answers_8() {
    check(7, 8);
}
