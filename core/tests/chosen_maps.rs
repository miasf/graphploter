//! 写像を全部動かした値の集合 {(f(a),f(b)) ∣ f:X→Y}・有限の位相群・零因子・p 進の球・逆数で決める文字。
//! 文は画面が渡す形（答えは手計算。真と偽を対で）
#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn read(rows: &[&str]) -> String {
    let (row, defs) = rows.split_last().unwrap();
    defs.iter().fold(Sets::new(), |s, d| s.def(d)).read(row).unwrap_or_else(|e| format!("誤り: {e}"))
}

#[track_caller]
fn says(rows: &[&str], part: &str) {
    let got = read(rows);
    assert!(got.contains(part), "{rows:?}: {got}（「{part}」が入るはず）");
}

/// 写像は、始域の元ごとに終域の元を自由に選んだもの
#[test]
fn values_of_every_map() {
    says(&["X=(⦃a,b,c⦄)", "Y=(⦃0,1⦄)", "⦃(f(a),f(b),f(c))∣(f∈Y^(X))⦄"], "有限集合の点 8 個");
    says(&["Y=(⦃0,1⦄)", "⦃(p,q,r)∣(p∈Y)∧(q∈Y)∧(r∈Y)∧(p<=q)⦄"], "有限集合の点 6 個");
    says(&["X=(⦃a,b⦄)", "Y=(⦃0,1,2⦄)", "⦃(f(a),f(b))∣(f∈Y^(X))∧(f(a)≠f(b))⦄"], "6 個");
    says(&["X=(⦃1,2⦄)", "Y=(⦃0,1,2⦄)", "⦃(f(1),f(2))∣(f∈Y^(X))∧(f(1)<=f(2))⦄"], "6 個");
    says(&["⦃f(1)+2f(2)∣(f∈⦃0,1⦄^(⦃1,2⦄))⦄"], "点 4 個");
    // 終域は区間でもよい: [0,1] − [0,1] = [−1,1]
    let d = "D=⦃f(1)-f(2)∣(f∈([0,1])^(⦃1,2⦄))⦄";
    says(&[d, "-1∈D"], "（真）");
    says(&[d, "2∈D"], "（偽）");
    says(&["⦃f(3)∣(f∈⦃0,1⦄^(⦃1,2⦄))⦄"], "始域");
    // 番号の文字は、今までどおり動く文字
    says(&["f(x)=x^(2)", "⦃f(n)∣(n∈⦃1,2,3⦄)⦄"], "3 個");
}

#[test]
fn finite_topological_groups() {
    let g = "G=ℤ/2ℤ";
    says(&[g, "T=(⦃∅,⦃0⦄,G⦄)", "m(x,y)=mod((x+y),2)", "(G,m,T)"], "（偽）");
    says(&[g, "T=(⦃∅,⦃0⦄,⦃1⦄,G⦄)", "m(x,y)=mod((x+y),2)", "(G,m,T)"], "（真）");
    says(&[g, "T=(⦃∅,G⦄)", "(G,+,T)"], "（真）");
    // 開集合が部分群 {0,2} の剰余類なら位相群、{0,1} と {2,3} では違う
    says(&["G=ℤ/4ℤ", "T=(⦃∅,⦃0,2⦄,⦃1,3⦄,G⦄)", "(G,+,T)"], "（真）");
    says(&["G=ℤ/4ℤ", "T=(⦃∅,⦃0,1⦄,⦃2,3⦄,G⦄)", "(G,T,+)"], "（偽）");
    // 群でないもの
    says(&["G=(⦃0,1⦄)", "T=(⦃∅,⦃0⦄,⦃1⦄,G⦄)", "m(x,y)=xy", "(G,m,T)"], "0 の逆元がありません");
    // 空間だけの行は、今までどおり
    says(&[g, "T=(⦃∅,⦃0⦄,G⦄)", "(G,T)"], "開集合 3 個");
}

/// 開集合 {1} から決まる順序は 0 ≼ 1（逆は無い）。空間の行が無くても、族が台を並べていれば読む
#[test]
fn order_by_closures_of_points() {
    says(&["X=(⦃0,1⦄)", "T=(⦃∅,⦃1⦄,X⦄)", "x≼y⇔x∈ @cl(⦃y⦄)"], "1 組");
    says(&["X=(⦃0,1⦄)", "T=(⦃∅,⦃0⦄,⦃1⦄,X⦄)", "x≼y⇔x∈ @cl(⦃y⦄)"], "0 組");
}

#[test]
fn zero_divisors() {
    says(&["R=ℤ/6ℤ", "Z_(div)(R)"], "2, 3, 4");
    says(&["Z_(div)(ℤ/7ℤ)"], "空集合");
}

#[test]
fn balls_of_the_padic_distance() {
    let d = "d(x,y)= @padicabs(3,x-y)";
    says(&[d, "3∈B_(d)(0,1)"], "（真）");
    says(&[d, "4∈B_(d)(0,1)"], "（偽）");
    says(&[d, "4∈B_(d)(1,1)"], "（真）");
}

/// 決めていない文字の逆数は、その文字を決める行。決めてある文字と座標は、そのまま
#[test]
fn letters_given_by_their_reciprocal() {
    for row in ["((1)/(R))=4", "R^(-1)=4", "4=((1)/(R))", "((1)/(R))= @limsup(n,∞) abs(((1)/(2^(n))))^(1/n)"] {
        says(&[row], "パラメータ");
    }
    says(&["((1)/(x))=3"], "陰関数");
    // 分布で決めた U の逆数 V = 1/U は、V の定義（P(1/U ≤ 2) = P(U ≥ 1/2) = 1/2）
    says(&["U∼U(0,1)", "V=((1)/(U))", "@prob(@cases(1,V<=2;0)) =((1)/(2))"], "左辺: 値 0.5");
    says(&["U∼U(0,1)", "V=((1)/(U))", "@prob(@cases(1,V<=4;0)) =((1)/(2))"], "（偽）。左辺: 値 0.75");
    let given = |r: f64| Sets::new().slider("R", r).read("((1)/(R))=((1)/(2))").unwrap_or_else(|e| e);
    assert!(given(2.0).contains("（真）"), "{}", given(2.0));
    assert!(given(3.0).contains("（偽）"), "{}", given(3.0));
}

/// 括弧で始まる数の上極限も、数の値。区間の列の上極限は集合
#[test]
fn numeric_upper_limits_can_be_named() {
    says(&["L=@limsup(n,∞) (-1)^(n)"], "パラメータ");
    says(&["L=@liminf(n,∞) ((1)/(n))"], "パラメータ");
    says(&["A=@limsup(n,∞) (0,1+(1)/(n))"], "A の定義");
}
