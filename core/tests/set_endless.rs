//! 終わりの無い ⋃・⋂ で作った数の集合を、名前にして使う（文書 34 の NS2）。答えは手計算。式は計算エンジンの文（latexToText の出力）

#[path = "common/sets.rs"]
mod sets;
use sets::Sets;

/// 行の答え（決められない・誤りは None）
fn answer(s: &Sets, row: &str) -> (Option<bool>, String) {
    let kind = s.read(row).unwrap_or_else(|e| format!("誤り: {e}"));
    let t = if kind.contains("成り立たない（偽") { Some(false) } else if kind.contains("成り立つ（真") { Some(true) } else { None };
    (t, kind)
}

#[track_caller]
fn check(s: &Sets, yes: &[&str], no: &[&str]) {
    let mut wrong = Vec::new();
    // 保存した行と、新しく打った行（行の印 `line`）の両方
    for (s, typed) in [(s.clone(), ""), (s.clone().set("line=true"), "（新しい行）")] {
        for (rows, want) in [(yes, true), (no, false)] {
            for row in rows {
                let (got, kind) = answer(&s, row);
                if got != Some(want) {
                    wrong.push(format!("{row}{typed} → {kind}（正しくは {want}）"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

fn named(def: &str) -> Sets {
    Sets::new().def(def)
}

// ---------------------------------------------------------------- A: ⋃ の中身の読み方

#[test]
fn bodies_are_sets_of_numbers() {
    // 括弧つき・括弧なし・下と上の端・1 つの番号の範囲の書き方
    for (row, yes, no) in [
        ("@bigcup(m; m>=1) (ℤ∩[1,m])", ["5", "1"], ["0", "((5)/(2))"]),
        ("@bigcup(m; 1<=m<=∞) (ℤ∩[1,m])", ["5", "1"], ["0", "((5)/(2))"]),
        ("@bigcup(m; m>=1) ℤ∩[1,m]", ["5", "1"], ["0", "((5)/(2))"]),
        ("@bigcup(m; m>=1) (ℕ∩[0,m])", ["5", "1"], ["0", "-1"]),
        ("@bigcup(m; m∈ℕ) ⦃k∣(k∈ℤ)∧(abs(k)<=m)⦄", ["-7", "0"], ["1/2", "sqrt(2)"]),
        ("@bigcap(m; m>=1) (ℤ∩[-((1)/(m)),3+((1)/(m))])", ["0", "3"], ["4", "-1"]),
        ("@bigcup(q; q>=1) ⦃((p)/(q))∣p∈ℤ⦄", ["((3)/(7))", "-2"], ["sqrt(5)", "pi"]),
        ("@bigcup(q; 1<=q<=∞) ((1)/(q))ℤ", ["((3)/(7))", "0"], ["sqrt(5)", "e"]),
        ("@bigcup(n; n>=0) ⦃((k)/(2^(n)))∣k∈ℤ⦄", ["((3)/(8))", "6"], ["((1)/(3))", "sqrt(2)"]),
        ("@bigcup(q; q>=1) @bigcup(p; p∈ℤ) ⦃((p)/(q))⦄", ["((3)/(7))", "-1"], ["sqrt(5)", "pi"]),
        // 保存した行の {p/q} は小数部分の字句で届く
        ("@bigcup(q; q>=1) @bigcup(p; p∈ℤ) @fracpart(((p)/(q)))", ["((3)/(7))", "-1"], ["sqrt(5)", "pi"]),
        ("@bigcup(m; m∈ℤ) ⦃2m,2m+1⦄", ["-3", "8"], ["1/2", "sqrt(2)"]),
    ] {
        let s = named(&format!("A= {row}"));
        for p in yes {
            check(&s, &[&format!("{p}∈ {row}"), &format!("{p}∈A")], &[]);
        }
        for p in no {
            check(&s, &[], &[&format!("{p}∈ {row}"), &format!("{p}∈A")]);
        }
    }
}

/// 番号を消した集合の所属が、番号を 60 までで切って並べた集合の所属と同じ（小さい数は、60 までで決まる）
#[test]
fn erasing_the_index_agrees_with_listing_it() {
    let points = ["-3", "-1", "0", "1", "2", "4", "5", "1/2", "1/3", "3/4", "5/2", "-7/5", "sqrt(2)"];
    let bodies = [
        "(ℤ∩[1,m])", "(ℤ∩[-m,m))", "(ℕ∩(m,20))", "(ℤ∩[1/m,4-1/m])", "(ℤ∩(1/m,4+1/m))", "(ℚ∩[1/m,3-1/m])", "(ℚ∩(0,m/(m+1)))",
        "⦃x∣x∈ℤ ∧ x^2<=m⦄", "⦃x∣x∈ℤ ∧ m*x>=3⦄", "⦃x∣x∈ℤ ∧ x<=(m-4)^2⦄", "⦃x∣x∈ℚ ∧ x>2^(-m)⦄", "⦃p/m∣p∈ℤ⦄", "⦃p/m∣p∈ℕ⦄", "⦃p/m∣p∈ℤ, 0<p<=m⦄",
        "⦃p/m∣p∈ℤ, p<0⦄", "⦃p/2^m∣p∈ℤ⦄", "⦃p/2^m∣p∈ℤ, 0<=p<2^m⦄", "⦃p/6^m∣p∈ℤ, p≠0⦄", "⦃3p/2^m∣p∈ℤ⦄", "⦃2p/m∣p∈ℤ⦄", "⦃m⦄", "⦃m,-m⦄", "⦃2m+1⦄", "⦃m p∣p∈ℤ⦄", "⦃p/(m^2+m)∣p∈ℤ⦄", "⦃p/(2m+1)∣p∈ℤ⦄", "⦃p*2^m∣p∈ℤ⦄", "⦃p/2^m∣p∈ℕ⦄",
        "(ℤ∩[m,m+1])", "(ℚ∩[m,m+1))", "(ℤ∖[-m,m])", "((ℤ∩[2,m])∪⦃0⦄)", "⦃x∣x*m∈ℤ⦄",
    ];
    let mut wrong = Vec::new();
    let mut settled = 0;
    let s = Sets::new();
    for body in bodies {
        for big in ["@bigcup", "@bigcap"] {
            for from in [1, 2] {
                for p in points {
                    let (all, kind) = answer(&s, &format!("{p}∈ {big}(m; m>={from}) {body}"));
                    let (few, listed) = answer(&s, &format!("{p}∈ {big}(m; {from}<=m<=60) {body}"));
                    let Some(few) = few else { panic!("{p}∈ {big} {body}: {listed}") };
                    settled += usize::from(all.is_some());
                    if all.is_some_and(|a| a != few) {
                        wrong.push(format!("{p}∈ {big}(m>={from}) {body} → {kind}（60 まででは {few}）"));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    let count = bodies.len() * 4 * points.len();
    assert!(settled * 10 >= count * 9, "決まったのは {settled}/{count}");
}

/// どの番号の集合にも入る数。大きい番号で 2ᵐ が計算できなくなっても、「入らない」と言わない
#[test]
fn numbers_in_every_set() {
    check(
        &Sets::new(),
        &["1∈ @bigcap(m; m>=1) ⦃p/2^m∣p∈ℤ⦄", "1/2∈ @bigcap(m; m>=1) ⦃p/(m^2+m)∣p∈ℤ⦄", "0∈ @bigcap(m; m>=1) ⦃p*m∣p∈ℤ⦄", "1/2∈ @bigcap(m; m>=1) ⦃p/2^m∣p∈ℤ, 0<p<=2^m⦄", "@bigcap(m; m>=1) ⦃p/m∣p∈ℤ⦄=ℤ"],
        &["1/4∈ @bigcap(m; m>=1) ⦃p/2^m∣p∈ℤ⦄", "1/4∈ @bigcap(m; m>=1) ⦃p/(m^2+m)∣p∈ℤ⦄", "2^100∈ @bigcap(m; m>=1) ⦃p*2^m∣p∈ℤ⦄", "0∈ @bigcap(m; m>=1) ⦃p/2^m∣p∈ℤ, 0<p<=2^m⦄", "@bigcap(m; m>=1) ⦃p/m∣p∈ℤ⦄=ℚ"],
    );
    assert_ne!(answer(&Sets::new(), "1∈⦃x∣@forall(m∈ℕ) x*2^m∈ℤ⦄").0, Some(false));
}

// ---------------------------------------------------------------- B: 名前にして使う

#[test]
fn a_growing_part_of_the_integers() {
    let s = named("A= @bigcup(m; m>=1) (ℤ∩[1,m])");
    check(
        &s,
        &["@forall(x∈A) x+1∈A", "@forall(x∈A) 2x∈A", "@exists(x∈A) x^(2)=9", "A⊆ℕ", "ℕ⊆A", "@forall(x∈A) @forall(y∈A) x+y∈A", "@exists(x∈A) x>100", "A⊊ℤ", "A∪⦃0⦄=ℤ∩[0,∞)"],
        &["@forall(x∈A) x-1∈A", "@exists(x∈A) x^(2)=7", "A⊆[0,100]", "@forall(x∈A) x>1", "ℤ⊆A", "@forall(x∈A) @forall(y∈A) x-y∈A", "ℕ⊊A", "⦃0,1⦄⊆A", "@exists(x∈A) x<1"],
    );
    assert!(answer(&s, "@exists(x∈A) x^(2)=9").1.contains('3'));
    assert!(answer(&s, "@forall(x∈A) x-1∈A").1.contains("= 1"));
    // 名前にしない行も同じ
    check(
        &Sets::new(),
        &["@bigcup(m; m>=1) (ℤ∩[1,m])=ℕ", "@forall(x∈ @bigcup(m; m>=1) (ℤ∩[1,m])) x>0", "@bigcup(m; m>=1) (ℤ∩[1,m])⊆ℕ"],
        &["@bigcup(m; m>=1) (ℤ∩[1,m])=ℤ", "@forall(x∈ @bigcup(m; m>=1) (ℤ∩[1,m])) x>1", "@bigcup(m; m>=1) (ℤ∩[1,m])⊆[0,100]"],
    );
}

#[test]
fn all_the_integers_and_a_shrinking_part() {
    check(
        &named("B= @bigcup(j; j∈ℕ) ⦃k∣(k∈ℤ)∧(abs(k)<=j)⦄"),
        &["ℤ⊆B", "B⊆ℤ", "@forall(n∈B) n-1∈B", "@forall(n∈B) -n∈B"],
        &["B⊆ℕ", "@forall(n∈B) n/2∈B", "@exists(n∈B) 2n=1", "B⊆[-9,9]"],
    );
    check(
        &named("K= @bigcap(m; m>=1) (ℤ∩[-((1)/(m)),3+((1)/(m))])"),
        &["⦃0,1,2,3⦄=K", "K⊆[0,3]", "@forall(x∈K) 3-x∈K", "@exists(x∈K) x^2=9"],
        &["@forall(x∈K) x+1∈K", "K⊆[0,2]", "⦃3,4⦄⊆K", "@exists(x∈K) x^2=5"],
    );
    // 番号が増えると空になる
    check(&Sets::new(), &["@bigcap(m; m>=1) (ℤ∩[m,∞))=∅"], &["@bigcap(m; m>=1) (ℤ∩[m,∞))=ℕ"]);
}

#[test]
fn every_denominator_gives_the_rationals() {
    for def in ["B= @bigcup(q; q>=1) ⦃((p)/(q))∣p∈ℤ⦄", "B= @bigcup(q; 1<=q<=∞) ((1)/(q))ℤ", "B= @bigcup(q; q>=1) @bigcup(p; p∈ℤ) ⦃((p)/(q))⦄", "B=⦃((p)/(q))∣p∈ℤ, q∈ℕ⦄"] {
        check(
            &named(def),
            &["((3)/(7))∈B", "@forall(x∈B) @forall(y∈B) x+y∈B", "@forall(x∈B) x≠0⇒((1)/(x))∈B", "ℚ∩B=ℚ", "ℚ⊆B", "B⊆ℚ", "@exists(x∈B) 7x=3"],
            &["sqrt(5)∈B", "@exists(x∈B) x^(2)=5", "ℝ⊆B", "B⊆ℤ", "@forall(x∈B) x∈ℤ", "[0,1]⊆B"],
        );
    }
    // 分子と分母の条件
    check(
        &Sets::new(),
        &[
            "⦃p/q∣p∈ℕ, q∈ℕ⦄=ℚ∩(0,∞)",
            "⦃p/q∣p∈ℤ, q∈ℤ, q≠0⦄=ℚ",
            "⦃p/q∣p∈ℕ, q∈ℤ, q≠0⦄=ℚ∖⦃0⦄",
            "⦃p/q∣p∈ℤ, q∈ℕ, gcd(p,q)=1⦄=ℚ",
            "@bigcup(q; q>=1) ⦃((p)/(q))∣p∈ℤ, 0<=p<=q⦄=ℚ∩[0,1]",
            "⦃p/q^2∣p∈ℤ, q∈ℕ⦄=ℚ",
        ],
        &[
            "⦃p/q∣p∈ℕ, q∈ℕ⦄=ℚ∩[0,∞)",
            "⦃p/q∣p∈ℕ, q∈ℤ, q≠0⦄=ℚ",
            "@bigcup(q; q>=1) ⦃((p)/(q))∣p∈ℤ, 0<=p<q⦄=ℚ∩[0,1]",
            "@bigcup(q; q>=1) ⦃((p)/(q))∣p∈ℤ, 0<=p<=q⦄=[0,1]",
        ],
    );
}

#[test]
fn sliders_move_the_ends() {
    let s = |a: f64| named("A= @bigcup(m; m>=1) (ℤ∩[a,m])").slider("a", a);
    check(&s(3.0), &["3∈A", "A⊆ℕ"], &["2∈A", "ℕ⊆A"]);
    check(&s(-1.0), &["-1∈A", "ℕ⊆A"], &["-2∈A", "A⊆ℕ"]);
    // 番号と同じ名前のスライダー
    check(&named("A= @bigcup(m; m>=1) (ℤ∩[1,m])").slider("m", 2.0).slider("x", 7.0), &["5∈A", "A⊆ℕ"], &["0∈A"]);
}

/// 消せない番号は、的外れの文（Σ・Π の添字）でなく、何が足りないかを言う
#[test]
fn an_index_that_stays_is_explained() {
    let s = named("A= @bigcup(m; m>=1) (ℤ∩[sin(m),m])");
    for row in ["A⊆ℕ", "@forall(x∈A) x>0", "A"] {
        let (t, kind) = answer(&s, row);
        assert!(t.is_none() && kind.contains("決められません") && kind.contains("番号 m") && !kind.contains("Σ・Π"), "{row}: {kind}");
    }
    // 終わりの値が決まっていないだけの番号を「終わりが無い」と言わない
    let (t, kind) = answer(&Sets::new(), "@bigcup(k; 1<=k<=w) (ℤ∩[1,k])=ℕ");
    assert!(t.is_none() && !kind.contains("終わりの無い"), "{kind}");
}

// ---------------------------------------------------------------- C: 分母が限りなく増える分数

#[test]
fn powers_in_the_denominator() {
    for def in ["A=⦃((p)/(10^(n)))∣p∈ℤ, n∈ℕ⦄", "A= @bigcup(n; n>=1) ⦃((k)/(10^(n)))∣k∈ℤ⦄", "A=⦃p/(2^m 5^n)∣p∈ℤ, m∈ℕ, n∈ℕ⦄"] {
        check(
            &named(def),
            &["((1)/(8))∈A", "A⊆ℚ", "ℤ⊆A", "@forall(x∈A) @forall(y∈A) x+y∈A", "@forall(x∈A) @forall(y∈A) x y∈A", "@forall(x∈A) x/5∈A", "@exists(x∈A) 8x=1", "@forall(x∈A) 3x≠1", "@exists(x∈A) x^2=1/4", "⦃1/8,-7/50⦄⊆A"],
            &["((1)/(3))∈A", "sqrt(2)∈A", "ℚ⊆A", "A⊆ℤ", "@forall(x∈A) x/3∈A", "@forall(x∈A) x≠0⇒((1)/(x))∈A", "@exists(x∈A) 3x=1", "@exists(x∈A) x^2=2", "@exists(x∈A) x^2=1/9", "⦃1/8,1/3⦄⊆A", "A⊆[0,1]"],
        );
    }
    let s = named("A=⦃((p)/(10^(n)))∣p∈ℤ, n∈ℕ⦄");
    assert!(answer(&s, "ℚ⊆A").1.contains("1/3 は左にあって右にありません"));
    let l = |b: u32| format!("⦃p/{b}^n∣p∈ℤ, n∈ℕ⦄");
    let (two, three, four, five, six, ten) = (l(2), l(3), l(4), l(5), l(6), l(10));
    check(
        &Sets::new(),
        &[&format!("{two}={four}"), &format!("{two}⊊{six}"), &format!("{two}∩{three}=ℤ"), &format!("{ten}∩{six}={two}"), &format!("⦃3p/2^n∣p∈ℤ, n∈ℕ⦄⊊{two}")],
        &[&format!("{two}={three}"), &format!("{six}⊆{two}"), &format!("{two}∪{five}={ten}"), &format!("{ten}∩{six}=ℤ"), &format!("{two}⊆⦃3p/2^n∣p∈ℤ, n∈ℕ⦄")],
    );
}

// ---------------------------------------------------------------- D: ℚ を条件に使う集合の包含

#[test]
fn rationals_with_conditions() {
    check(
        &named("A=⦃x∣(x∈ℚ)∧(x^(2)<2)⦄").def("C=⦃x∣(x∈ℚ)∧(0<=x<1)⦄"),
        &["A⊆ℚ", "A⊆[-2,2]", "⦃0,1⦄⊆A", "@forall(x∈A) -x∈A", "C⊆A", "A⊊ℚ", "ℤ∩A=⦃-1,0,1⦄", "A∪ℤ⊆ℚ", "C⊆[0,1)"],
        &["[-1,1]⊆A", "ℚ⊆A", "A⊆[-1,1]", "A⊆ℤ", "⦃0,2⦄⊆A", "A⊆C", "[0,1)=C", "C⊆(0,1)", "A∖ℤ=∅"],
    );
    check(
        &Sets::new(),
        &["⦃x∣x∈ℚ∧x^2<=2⦄=⦃x∣x∈ℚ∧x^2<2⦄", "⦃x∣x∈ℚ∧x^2=2⦄=∅", "⦃x∣x∈ℚ∧x^2<=4⦄⊆[-2,2]", "⦃x∣2x∈ℤ⦄⊆ℚ", "ℝ∖ℚ⊈ℚ", "(ℝ∖ℚ)∪ℚ=ℝ"],
        &["⦃x∣x^2<=2⦄=⦃x∣x^2<2⦄", "⦃x∣x∈ℚ∧x^2=4⦄=∅", "⦃x∣x∈ℚ∧x^2<=4⦄⊆(-2,2)", "⦃x∣x/2∈ℚ⦄⊆ℤ", "[0,1]⊆ℚ", "(ℝ∖ℚ)∩[0,1]=∅"],
    );
}

/// 図: 番号を消した集合の図と同じ
#[test]
fn pictures_of_erased_unions() {
    let s = Sets::new().set("line=true");
    for (row, plain) in [("@bigcup(m; m>=1) (ℤ∩[1,m])", "⦃x∣x∈ℤ, 1<=x⦄"), ("@bigcap(m; m>=1) (ℤ∩[-((1)/(m)),3+((1)/(m))])", "⦃x∣x∈ℤ, 0<=x<=3⦄")] {
        assert!(!s.shape(plain).points.is_empty());
        assert_eq!(s.shape(row).points, s.shape(plain).points, "{row}");
        assert_eq!(s.clone().def(&format!("A= {row}")).shape("A").points, s.shape(plain).points, "{row}（名前）");
    }
}
