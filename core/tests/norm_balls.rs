//! 絶対値の和・最大・長さで囲まれた集合の上の、1 次式の最大・最小。頂点を並べないので、次元が大きくても値と所が出る。値は手計算

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn with(n: f64, defs: &[&str]) -> Sets {
    defs.iter().fold(Sets::new().slider("n", n), |s, d| s.def(d))
}

/// 行 `row` の値が `want`（数の式の文）に等しく、1 を足した値とは等しくない
#[track_caller]
fn is(s: &Sets, row: &str, want: &str) {
    for (want, sure) in [(want.to_string(), true), (format!("{want}+1"), false)] {
        let row = format!("{row}={want}");
        let k = s.read(&row).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!(k.contains(if sure { "成り立つ（真）" } else { "成り立たない（偽）" }), "{row}: {k}");
    }
}

/// 値の行 `row` が `want` に等しく、1 を足した値とは等しくない
#[track_caller]
fn worth(s: &Sets, row: &str, want: &str) {
    is(&s.clone().def(&format!("v(t)=t({})", row.trim())), "v(1)", want);
}

#[track_caller]
fn said(s: &Sets, row: &str, words: &[&str]) {
    let k = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}")).replace('−', "-");
    for w in words {
        assert!(k.contains(w), "{row}: {w} が無い: {k}");
    }
}

const A: &str = "a=(2,b,1,…,1)∈ℝ^(n)";
const M: &str = "m(b)= @choicemax(x∈D) a^(T)x";
const SIZES: [f64; 4] = [4.0, 6.0, 12.0, 64.0];

/// Σ|xᵢ| ≤ 1: max(2, |b|)。b = ±2 では 2 つの頂点を結ぶ辺の全部
#[test]
fn the_sum_of_absolute_values() {
    for n in SIZES {
        let s = with(n, &[A, "D= ⦃x∣(x∈ℝ^(n))∧(@sum(i,1,n) abs(x_(i))<=1)⦄", M]);
        for (b, want) in [("0", "2"), ("2", "2"), ("3", "3"), ("(-5)", "5")] {
            is(&s, &format!("m({b})"), want);
        }
        let zeros = |k: f64| if k <= 6.0 { vec!["0"; k as usize].join(", ") } else { format!("0, …, 0（{k} 個）") };
        let (first, second) = (format!("(1, 0, {})", zeros(n - 2.0)), format!("(0, 1, {})", zeros(n - 2.0)));
        if n < 9.0 {
            said(&s, M, &[&format!("-2 < b < 2 では {first} の 1 点だけ"), &format!("b = 2 では {second}・{first} を結ぶ辺の全部"), &format!("b > 2 では {second} の 1 点だけ")]);
        } else {
            said(&s, M, &["-2 < b < 2 では (1, 0, …, 0（", "b > 2 では (0, 1, 0, …, 0（", "を結ぶ辺の全部"]);
        }
    }
    // 中心と重み: Σ|x−1| ≤ 2 は a·1 + 2max(2,|b|)、|x|+2|y|+4|z| ≤ 4 は max(4|a₁|, 2|a₂|, |a₃|)
    let s = with(6.0, &[A, "D= ⦃x∣(x∈ℝ^(n))∧(@sum(i,1,n) abs(x_(i)-1)<=2)⦄", M]);
    is(&s, "m(1)", "11");
    is(&s, "m(-3)", "9");
    let s = with(3.0, &["W= ⦃(x,y,z)∣abs(x)+2abs(y)+4abs(z)<=4⦄"]);
    worth(&s, " @choicemax(p∈W) (1,3,5)*p", "6");
    worth(&s, " @choicemin(p∈W) (1,3,5)*p", "-6");
}

/// max|xᵢ| ≤ 1 = [−1,1]ⁿ: |2| + |b| + (n − 2)。b = 0 では、2 番目の成分だけが動く
#[test]
fn the_largest_absolute_value() {
    for n in SIZES {
        for d in ["D= ⦃x∣(x∈ℝ^(n))∧(@max(i∈ℤ∩[1,n]) abs(x_(i))<=1)⦄", "D=⦃x∣x∈[-1,1]^(n)⦄"] {
            let s = with(n, &[A, d, M]);
            for b in [0.0, 3.0, -5.0] {
                is(&s, &format!("m({b})"), &format!("{}", n + f64::abs(b)));
            }
            if n > 4.0 {
                said(&s, M, &["b < 0 では (1, -1, 1", "b = 0 では (1, -1, 1", "を結ぶ辺の全部", "b > 0 では (1, "]);
            }
        }
    }
    // 最大の下に、箱をそのまま書いた形
    for n in SIZES {
        let s = with(n, &[A, "m(b)= @choicemax(x∈⦃x∣x∈[-1,1]^(n)⦄) a^(T)x", "k(b)= @choicemin(x∈⦃x∣x∈[-1,1]^(n)⦄) a^(T)x"]);
        for b in [0.0, 3.0, -5.0] {
            is(&s, &format!("m({b})"), &format!("{}", n + f64::abs(b)));
            is(&s, &format!("k({b})"), &format!("{}", -n - f64::abs(b)));
        }
    }
    let s = with(12.0, &["c=(2,1,…,1)∈ℝ^(n)"]);
    worth(&s, " @choicesup(x∈⦃x∣x∈[0,3]^(12)⦄) c^(T)x", "39");
    worth(&s, " @choiceinf(x∈⦃x∣x∈[-1,3]^(n)⦄) c^(T)x", "-13");
    // 端の違う箱: 0 ≤ xᵢ ≤ 3 の上の Σxᵢ − 2x₁
    let s = with(7.0, &["D=⦃x∣x∈[0,3]^(n)⦄", "c=(-1,1,…,1)∈ℝ^(n)"]);
    worth(&s, " @choicemax(x∈D) c^(T)x", "18");
    worth(&s, " @choicemin(x∈D) c^(T)x", "-3");
    said(&s, " @choicemax(x∈D) x_1", &["(3, [0, 3], [0, 3], [0, 3], [0, 3], [0, 3], [0, 3]) の面の全部"]);
}

/// ‖x‖ ≤ r: r√(4 + b² + n − 2)。中心 c のずれは a·c
#[test]
fn the_length() {
    for n in SIZES {
        let s = with(n, &[A, "D= ⦃x∣(x∈ℝ^(n))∧(@norm(x) <=3)⦄", M]);
        for b in [1.0, -3.0] {
            is(&s, &format!("m({b})"), &format!("3*({})^(1/2)", 2.0 + n + b * b));
        }
        said(&s, M, &["縁の 1 点だけ"]);
        let s = with(n, &[A, "c=(1,…,1)∈ℝ^(n)", "D= ⦃x∣(x∈ℝ^(n))∧(@norm(x-c) <=3)⦄", M]);
        is(&s, "m(1)", &format!("{}+3*({})^(1/2)", n + 1.0, 3.0 + n));
    }
    // 楕円体 x² + 4y² + 9z² ≤ 36: √(36·1 + 9·4 + 4·9)
    let s = with(3.0, &["W= ⦃(x,y,z)∣x^(2)+4y^(2)+9z^(2)<=36⦄", "B= ⦃x∣(x∈ℝ^(3))∧(@norm(x) <=1)⦄"]);
    worth(&s, " @choicemax(p∈W) (1,2,3)*p", "108^(1/2)");
    worth(&s, " @choicemax(x∈B) (1,2,2)*x", "3");
    said(&s, " @choicemax(x∈B) (1,2,2)*x", &["(1/3, 2/3, 2/3) の 1 点だけ"]);
    worth(&s, " @choicemin(x∈B) (1,2,2)*x", "-3");
}

/// 式の文字が決まっていなければ、集合の形でなく、その文字のことを言う
#[test]
fn an_undecided_letter_is_named() {
    let d = "D=⦃x∣x∈[-1,1]^(n)⦄";
    // a の行がまだ無い
    let k = with(6.0, &[d]).error(M);
    assert!(k.starts_with("変数 'a' はここでは使えません"), "{k}");
    let k = with(6.0, &[d]).error(" @choicemax(x∈D) (c*x)");
    assert!(k.starts_with("変数 'c' はここでは使えません"), "{k}");
    // 決めれば値になる
    is(&with(6.0, &[A, d, M]), "m(3)", "9");
}

/// 当てはまらない集合・式
#[test]
fn other_sets_take_the_usual_way() {
    // 1 つの軸の条件が足りない・足されている
    let s = with(3.0, &["H= ⦃(x,y,z)∣abs(x)+abs(y)<=1⦄", "Q= ⦃(x,y,z)∣abs(x)+abs(y)+abs(z)<=1,x>=0⦄", "O= ⦃(x,y,z)∣abs(x)+abs(y)+abs(z)<1⦄"]);
    assert!(s.error("@choicemax(p∈H) (1,1,1)*p").contains("最大値は無い"));
    worth(&s, " @choicemin(p∈Q) (5,1,1)*p", "-1");
    if let Ok(k) = s.read("@choicemax(p∈O) (2,1,1)*p") {
        assert!(!k.contains("最大値になるのは"), "{k}");
    }
    // 4 次元からの、読めない集合・式には、できることを言う
    let s = with(5.0, &["D= ⦃x∣(x∈ℝ^(n))∧(@sum(i,1,n) x_(i)^(4)<=1)⦄", "B= ⦃x∣(x∈ℝ^(n))∧(@norm(x) <=1)⦄"]);
    assert!(s.error("@choicemax(x∈D) (1,2,2,1,1)*x").contains("5 次元の集合"));
    assert!(s.error("@choicemax(x∈B) (x*x)").contains("5 次元の集合"));
}
