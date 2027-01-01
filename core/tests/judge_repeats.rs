//! 判定の中の同じ計算のくり返しを省いても（`docs/perf/judge.md`）、正しい主張は真、数や向きを変えた主張は偽のままであること。答えは手計算。
//!
//! 1 本のスレッドで続けて読み、逆の順でも読む（前の行の計算の答えを、形の似た次の行に使っていれば、どれかが落ちる）

#[path = "common/rows.rs"]
mod rows;

/// 定義・正しい主張・間違った主張
const PAIRS: [(&str, &str, &str); 20] = [
    // 強めても弱めても同じ文（実数の多項式だけ）: (p − q)² ≥ 0。4pq > (p + q)² は成り立たない
    ("", "@forall(p∈ℝ) @forall(q∈ℝ) p^(2)+q^(2)>=2p q", "@forall(p∈ℝ) @forall(q∈ℝ) p^(2)+q^(2)>2p q"),
    ("", "@forall(s∈ℝ) @exists(t∈ℝ) t^(2)=s^(2)+1", "@forall(s∈ℝ) @exists(t∈ℝ) t^(2)=s^(2)-1"),
    // x² − 6x + 10 = (x − 3)² + 1
    ("", "@forall(x∈ℝ) x^(2)-6x+10>0", "@forall(x∈ℝ) x^(2)-6x+9>0"),
    // 重なった因子の割り算: x³ − 3x + 2 = (x − 1)²(x + 2)
    ("", "@forall(x∈ℝ) x>=-2⇒x^(3)-3x+2>=0", "@forall(x∈ℝ) x>=-3⇒x^(3)-3x+2>=0"),
    // 約数と公約数の大きい桁: 12x² − 7x + 1 = (3x − 1)(4x − 1) は、1/4 と 1/3 の間で負
    ("", "@forall(x∈ℝ) 12x^(2)-7x+1<0⇒x<1/3", "@forall(x∈ℝ) 12x^(2)-7x+1<0⇒x<3/10"),
    // 同次の不等式（対数平均は 2 つの平均の間）
    ("", "@forall(a∈ℝ) @forall(b∈ℝ) 0<a<b⇒sqrt(a b)<(b-a)/(ln b-ln a)", "@forall(a∈ℝ) @forall(b∈ℝ) 0<a<b⇒(b-a)/(ln b-ln a)<sqrt(a b)"),
    ("", "@forall(s∈ℝ) @forall(t∈ℝ) 0<s<t⇒(t-s)/(ln t-ln s)<(s+t)/2", "@forall(s∈ℝ) @forall(t∈ℝ) 0<s<t⇒(t-s)/(ln t-ln s)>(s+t)/2"),
    // 範囲の空になる整数: 5y = 2 は無い、5y = 20 は y = 4
    ("", "@exists(y∈ℕ) 5y=20", "@exists(y∈ℕ) 5y=2"),
    ("", "@exists(m∈ℤ) 7m=-21", "@exists(m∈ℤ) 7m=-20"),
    // 64 − 7·9 = 1
    ("", "@exists(x∈ℕ) @exists(y∈ℕ) x<=8∧x^(2)-7y^(2)=1", "@exists(x∈ℕ) @exists(y∈ℕ) x<=7∧x^(2)-7y^(2)=1"),
    // 整数と割り切る関係（軽い調べ方と全部の調べ方で、計算の変わる文）
    ("", "@forall(n∈ℤ) 2∣(n^(2)+n)", "@forall(n∈ℤ) 3∣(n^(2)+n)"),
    ("", "@forall(a∈ℕ) @forall(b∈ℕ) (a∣b)∧(b∣a)⇒a=b", "@forall(a∈ℕ) @forall(b∈ℕ) (a∣b)⇒a=b"),
    // 恒等式で開く読み方・長さの読み方のある文（木が読み方で変わる）
    ("", "@forall(t∈ℝ) cos(t)^(2)+sin(t)^(2)=1", "@forall(t∈ℝ) cos(t)^(2)-sin(t)^(2)=1"),
    ("", "@forall(s∈ℝ) @forall(t∈ℝ) sin(s+t)=sin(s)cos(t)+cos(s)sin(t)", "@forall(s∈ℝ) @forall(t∈ℝ) sin(s+t)=sin(s)cos(t)-cos(s)sin(t)"),
    ("", "@forall(p∈ℝ×ℝ) @forall(q∈ℝ×ℝ) abs(p+q)<=abs(p)+abs(q)", "@forall(p∈ℝ×ℝ) @forall(q∈ℝ×ℝ) abs(p+q)>=abs(p)+abs(q)"),
    // 決めた関数の導関数の中の数: f'' = 12x² − 12 は ±1 の外で 0 以上
    ("f(x)=x^(4)-6x^(2)", "@forall(x∈ℝ) f(x)>=-9", "@forall(x∈ℝ) f(x)>=-8"),
    // e^x は 1 + x の上、2 + x の上ではない
    ("", "@forall(x∈ℝ) e^(x)>=1+x", "@forall(x∈ℝ) e^(x)>=2+x"),
    // 差がちょうど 0 の数・わずかに違う数
    ("", "sqrt(3+2sqrt(2))=1+sqrt(2)", "sqrt(3+2sqrt(2))=1+sqrt(2)+10^(-30)"),
    ("", "cos(pi/5)-cos(2pi/5)=1/2", "cos(pi/5)-cos(2pi/5)=1/2+10^(-40)"),
    // スライダーの値で変わる文
    ("$a=2", "@forall(x∈ℝ) x^(2)+a x+1>=0", "@forall(x∈ℝ) x^(2)+a x+1>0"),
];

#[test]
fn right_and_wrong_claims_stay_apart() {
    let all: Vec<(&str, &str, &str)> = PAIRS.iter().flat_map(|(defs, yes, no)| [(*defs, *yes, "真"), (*defs, *no, "偽")]).collect();
    let back: Vec<_> = all.iter().rev().copied().collect();
    let bad: Vec<String> = all.iter().chain(&back).filter_map(|(defs, row, want)| rows::wrong(defs, row, want).map(|e| format!("[{defs}] {row}: {want} のはずが {e}"))).collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// いちばん小さい自然数: 途中の数で、範囲の空になる文字（3y = 1 の y）があっても見つける
#[test]
fn the_least_number_skips_empty_ranges() {
    let kind = |row: &str| rows::Sets::new().set("line=true").read(row).unwrap();
    // 7² − 3·4² = 1 だが、2² − 3·1² = 1 が先。9² − 5·4² = 1。1 + 4y ≥ 10 の初めは 13
    for (row, want) in [
        ("min ⦃x∣(x∈ℕ)∧(@exists(y∈ℕ) x=6y)⦄", "min S = 6"),
        ("min ⦃x∣(x∈ℕ)∧(@exists(y∈ℕ) x^(2)-3y^(2)=1)⦄", "min S = 2"),
        ("min ⦃x∣(x∈ℕ)∧(@exists(y∈ℕ) x^(2)-5y^(2)=1)⦄", "min S = 9"),
        ("min ⦃x∣(x∈ℕ)∧(x>=10, @exists(y∈ℕ) x=4y+1)⦄", "min S = 13"),
    ] {
        let got = kind(row);
        assert!(got.contains(want), "{row}: {got}");
    }
}
