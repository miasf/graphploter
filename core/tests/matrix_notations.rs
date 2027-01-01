//! 行列・ベクトルの教科書の書き方（行で決めていないときの意味）: 交換子 [A,B]・転置の A'・一般逆行列 A⁺・行列の名前 T・回転の行列 R(θ)・
//! 写像 g_a・条件を掛けた行列式・点 A(1,2)・平行・行列の指数関数。正しい行と、少しだけ違う行の対は `data/matrix_notations.txt`

#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn kind(rows: &[&str]) -> String {
    // 打ち切りの時間は、組み立ての設定（最適化の無い版）で変わる
    graph_core::mesh::set_fixed_timing(true);
    let sheet = Sheet::new(rows).set("line", true);
    match sheet.read(rows.len() - 1) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

fn table(want: &str, holds: impl Fn(&str) -> bool) {
    let mut seen = 0;
    let mut bad = Vec::new();
    for line in include_str!("data/matrix_notations.txt").lines().filter(|l| !l.starts_with('#')) {
        let Some((answer, rows)) = line.split_once('|') else { continue };
        if answer != want {
            continue;
        }
        seen += 1;
        let rows: Vec<&str> = rows.split(" ; ").collect();
        let k = kind(&rows);
        if !holds(&k) {
            bad.push(format!("{rows:?}\n    {k}"));
        }
    }
    assert!(seen > 100, "表を読めていない: {seen}");
    assert!(bad.is_empty(), "{want} でない行が {} 個:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn rows_that_hold() {
    table("真", |k| k.contains("成り立つ（真）"));
}

#[test]
fn rows_that_fail() {
    table("偽", |k| k.contains("（偽）") || k.contains("いつも成り立つ式ではありません"));
}

/// 同じ字でも、行列の記号でない行は今までの読み方のまま
#[test]
fn other_readings_stay() {
    for (rows, want) in [
        // 導関数の '
        (&["A'=-A"][..], "微分方程式の系"),
        (&["(FG)'=F'G+FG'"][..], "必要な回数だけ微分できる関数なら"),
        (&["(AB)'=A'B+AB'"][..], "成り立つ（真）"),
        // 決めていない関数の等式・関数の値
        (&["R(x+y)=R(x)R(y)"][..], "R の性質（関数の等式）"),
        (&["A(x,y)=x+y", "A(1,2)"][..], "z = f(x, y)"),
        // 完全楕円積分の K'・E'、線形写像の T
        (&["EK'+E'K-KK'=((pi)/(2))"][..], "完全楕円積分"),
        (&["U= @span((1,1,0),(0,0,1))", "@spacemap(T;U;ℝ;x,y,z;x-y+z)", "@dim @ker T=2"][..], "左辺は 1、右辺は 2"),
        // ベータ関数の値・2 階の微分の値・テンソルの値・台と演算の組
        (&["B(2,3)"][..], "z = f(x, y)"),
        (&["f(X)=X^(3)", "D^(2)f(X)[H,K]=HKX+KHX+HXK+KXH+XHK+XKH"][..], "成り立つ（真）"),
        (&["u=(1,2)", "v=(3,4)", "w=(5,6)", "T_(ijk)=u_(i)v_(j)w_(k)", "T(u,v,w)=7625"][..], "成り立つ（真）"),
        (&["Q∈O(2)", "A= ⟦1,2;3,4⟧", "@norm(QAQ^(T)) = @norm(A)"][..], "成り立つ（真）"),
        // 漸化式で決めた関数の列（写像として、自分の中へ開き続けない）
        (&["G_1(t)=t", "G_(k)(s)=G_(k-1)(s)+k", "y=G_4(x)"][..], ""),
        // 群の交換子群・関係を決めた R の値
        (&["A_4=[S_4,S_4]"][..], "成り立つ（真）"),
        (&["R(x,y):⇔3∣x-y", "R(7,1)"][..], "（真）"),
        // 点の並びの行と、括弧積を決める行は、真偽を言わない
        (&["A(1,2),B(4,6)"][..], "点 × 2"),
        (&["A(a,b),B(c,d)"][..], "点 A、B を決める行"),
        (&["[A,B]=AB+BA"][..], "括弧積 [A, B] の定義"),
        // 条件だけの平行の行
        (&["{vec_a} ∥ {vec_b}"][..], "いつも成り立つ式ではありません"),
    ] {
        let k = kind(rows);
        assert!(k.contains(want), "{rows:?}: {k}");
    }
}

/// 決めた行があれば、教科書の意味でなく、その行で読む
#[test]
fn rows_win_over_the_usual_meaning() {
    for (rows, want) in [
        (&["[A,B]=AB+BA", "[A,B]=[B,A]"][..], true),
        (&["[A,B]=[B,A]"][..], false),
        (&["R(theta)= ⟦1,theta;0,1⟧", "R(theta)^(T)=R(-theta)"][..], false),
        (&["R(theta)^(T)=R(-theta)"][..], true),
        (&["A^(+)=(A^(T)A)^(-1)A^(T)", "A^(+)A=E"][..], true),
        (&["A^(+)A=E"][..], false),
    ] {
        let k = kind(rows);
        assert_eq!(k.contains("（真）"), want, "{rows:?}: {k}");
        assert!(want || k.contains("（偽）") || k.contains("いつも成り立つ式ではありません"), "{rows:?}: {k}");
    }
}
