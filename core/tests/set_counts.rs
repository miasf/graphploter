//! 集合の個数・等しさ・所属の、黙って違う答えにならないこと（文書 33 の「集合の個数と等しさの直し」）。答えは手計算。
//!
//! 文は、保存した行（`latexToText`）と新しく打った行（`latexToSetText`。並べた集合の定義が `D=(⦃1,2⦄)`）の両方の形で試す。
//! LaTeX からこの文になることは `web/src/lib/latexSetCounts.test.ts`

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn sheet(defs: &[&str]) -> Sets {
    defs.iter().fold(Sets::new().set("line=true"), |s, d| s.def(d))
}

/// 定義の行の両方の形（新しい行・保存した行）
fn forms(defs: &[&str]) -> [Sets; 2] {
    let old: Vec<String> = defs.iter().map(|d| if d.contains("=(⦃") { d.replace("=(⦃", "=⦃").replace("⦄)", "⦄") } else { d.to_string() }).collect();
    [sheet(defs), old.iter().fold(Sets::new(), |s, d| s.def(d))]
}

/// 数の行の値
#[track_caller]
fn value(s: &Sets, row: &str) -> f64 {
    let v = s.mesh(row).values();
    assert!(v.len() == 7 && v[6] == 0.0, "{row}: 数 1 つの行でない {v:?}");
    v[5]
}

#[track_caller]
fn values(defs: &[&str], rows: &[(&str, f64)]) {
    for s in forms(defs) {
        for (row, want) in rows {
            let got = value(&s, row);
            assert!(got == *want || (got - want).abs() < 1e-9, "{defs:?} ; {row}: {got}（正しくは {want}）");
        }
    }
}

fn answer(s: &Sets, row: &str) -> &'static str {
    match s.read(row) {
        Ok(k) if k.starts_with("成り立つ（真）") => "真",
        Ok(k) if k.starts_with("成り立たない（偽）") => "偽",
        Ok(k) if k.contains("決められません") => "?",
        Ok(k) => panic!("{row}: 文の答えでない: {k}"),
        Err(e) => panic!("{row}: {e}"),
    }
}

#[track_caller]
fn truths(defs: &[&str], rows: &[(&str, bool)]) {
    for s in forms(defs) {
        for (row, want) in rows {
            assert_eq!(answer(&s, row), if *want { "真" } else { "偽" }, "{defs:?} ; {row}");
        }
    }
}

// ---------------------------------------------------------------- S1 個数

#[test]
fn differences_are_counted() {
    values(&["D=(⦃1,2,3,4,5,6⦄)", "E=(⦃3,6⦄)"], &[("abs(D∖E)", 4.0), ("abs(D△E)", 4.0), ("abs(E∖D)", 0.0), ("abs(D∩E)", 2.0), ("{count} (D△E)", 4.0)]);
    values(&["P=(⦃1,2,3⦄)", "Q=(⦃2,3,4⦄)"], &[("abs(P△Q)", 2.0), ("abs(P△P)", 0.0), ("abs((P△Q)∪Q)", 4.0)]);
    values(&["P=(⦃1,2,3⦄)"], &[("abs(P∖[2,3])", 1.0), ("abs(P∩(1,3])", 2.0), ("abs(P∖ℤ)", 0.0)]);
}

#[test]
fn chosen_pairs_and_images_are_counted() {
    values(&["D=(⦃1,2,3,4,5,6⦄)"], &[("abs(⦃(a,b)∣((a,b)∈D^(2))∧(a+b=5)⦄)", 4.0), ("abs(⦃(a,b)∣((a,b)∈D×D)∧(a+b=5)⦄)", 4.0), ("{count} (⦃(p,q)∣((p,q)∈D^(2))∧(p<q)⦄)", 15.0)]);
    values(
        &[],
        &[
            ("abs(⦃a+b∣a∈⦃1,2,3⦄, b∈⦃5,6⦄⦄)", 4.0),
            ("abs(⦃a b∣a∈⦃1,2⦄, b∈⦃1,2,3⦄⦄)", 5.0),
            ("abs(⦃s^(2)∣s∈⦃-2,-1,0,1,2⦄⦄)", 3.0),
            ("abs(⦃(a,k)∣a∈⦃1,2,3⦄, k∈ℤ, 0<=k<a⦄)", 6.0),
        ],
    );
    let f = sheet(&["f(x)=x^(2)", "D=(⦃-1,0,1,2⦄)"]);
    assert_eq!(value(&f, "abs(f(D))"), 3.0);
    assert_eq!(value(&sheet(&["D=(⦃1,2,3⦄)"]), "abs(D^(2))"), 9.0);
}

/// 条件に、関数・点の成分があっても
#[test]
fn conditions_with_definitions_are_counted() {
    values(&["D=(⦃1,2,3,4,5,6⦄)", "X(w)=w^(2)"], &[("abs(⦃w∣(w∈D)∧(X(w)>20)⦄)", 2.0), ("abs(⦃w∣(w∈D)∧(w^(2)>20)⦄)", 2.0), ("abs(⦃X(w)∣w∈D⦄)", 6.0)]);
    values(&["u=(1,0,1,1)", "v=(1,1,0,1)"], &[("abs(⦃k∣(k∈⦃1,2,3,4⦄)∧(u_(k)≠v_(k))⦄)", 2.0), ("abs(⦃k∣(k∈⦃1,2,3,4⦄)∧(u_(k)=v_(k))⦄)", 2.0)]);
}

/// 定義の引数の入った個数は、引数の値が決まってから数える
#[test]
fn counts_with_an_argument() {
    let one = "a(n)=abs(⦃k∣(k∈ℕ)∧(1<=k<=n, gcd (k,n)=1)⦄)";
    values(&[one], &[("a(10)", 4.0), ("a(6)", 2.0), ("a(7)", 6.0), ("a(1)", 1.0)]);
    values(&["r(n)=abs(⦃(a,b)∣((a,b)∈ℤ×ℤ)∧(a^(2)+b^(2)=n)⦄)"], &[("r(5)", 8.0), ("r(25)", 12.0), ("r(3)", 0.0), ("r(0)", 1.0)]);
    values(&["g(m)=abs(⦃k∣(k∈ℤ)∧(k^(2)<=m)⦄)"], &[("g(4)", 5.0), ("g(0)", 1.0)]);
    values(&["h(a,b)=abs(ℤ∩[a,b])"], &[("h(2,4)", 3.0)]);
    values(&["w(a)=abs([0,a]∪[3,4])"], &[("w(1.5)", 2.5)]);
    // スライダーでも同じ
    assert_eq!(value(&sheet(&[]).slider("n", 10.0), "abs(⦃k∣(k∈ℕ)∧(1<=k<=n, gcd (k,n)=1)⦄)"), 4.0);
}

#[test]
fn numbers_in_an_interval_and_roots() {
    values(&[], &[("abs(ℤ∩[2,9])", 8.0), ("{count} (ℤ∩[2,9])", 8.0), ("abs(ℕ∩[0,4])", 4.0), ("abs(ℤ∩(2,6))", 3.0)]);
    values(&[], &[("abs(⦃z∣(z∈ℂ)∧(z^(5)=1)⦄)", 5.0), ("abs(⦃z∣(z∈ℂ)∧(z^(3)=8)⦄)", 3.0), ("{count} (⦃z∣(z∈ℂ)∧(z^(2)=-1)⦄)", 2.0), ("abs(⦃z∣(z∈ℂ)∧(z=2i)⦄)", 1.0)]);
}

/// 同じ数の違う書き方は 1 つ、近いだけの数は別
#[test]
fn equal_numbers_count_once() {
    values(&[], &[("abs(⦃((1)/(10))+((2)/(10)),((3)/(10))⦄)", 1.0), ("abs(⦃sqrt(8),2 sqrt(2),3⦄)", 2.0), ("abs(⦃1,1+10^(-20)⦄)", 2.0)]);
}

/// 長さ・面積は今までどおり
#[test]
fn sizes_stay_sizes() {
    values(&[], &[("abs([0,2]∖[1,3])", 1.0), ("abs(⦃(x,y)∣x^(2)+y^(2)<=1⦄)", std::f64::consts::PI), ("abs(∅)", 0.0), ("abs(⦃x∣x^(2)=-1⦄)", 0.0)]);
    values(&[], &[("abs(ℤ)", f64::INFINITY), ("abs(ℚ∩[0,1])", f64::INFINITY)]);
}

/// 並べられない・決まらない個数は、0 と言わない
#[test]
fn unknown_counts_are_errors() {
    let s = sheet(&[]);
    // 交わりの点を全部、式のまま数えられるもの
    for (row, n) in [("abs(⦃(x,y)∣x^(2)+y^(2)=1, y=x⦄)", 2.0), ("abs(⦃(x,y)∣x^(3)+y=1, y^(3)=x⦄)", 1.0), ("abs(⦃(x,y)∣x^(3)+y=1, y=e^(x)⦄)", 1.0), ("abs(⦃(x,y)∣x^(3)-x=y, y=0⦄)", 3.0)] {
        assert_eq!(value(&s, row), n, "{row}");
    }
    for row in ["abs(⦃(x,y)∣x^(2)+y^(2)=1, y=sin(x)⦄)", "abs(⦃(x,y)∣y=2^(x), y=x^(2)⦄)", "abs(⦃(x,y)∣y=sin(x), y=0⦄)"] {
        assert!(s.error(row).contains("個数を決められません"), "{row}: {}", s.error(row));
    }
}

// ---------------------------------------------------------------- S2 要素の名前が i・e

#[test]
fn elements_named_i_and_e() {
    let mut rows: Vec<(String, f64)> = Vec::new();
    for v in ["i", "e", "k"] {
        for (row, want) in [
            ("abs(⦃$∣($∈⦃1,2,3,4⦄)∧($≠3)⦄)", 3.0),
            ("abs(⦃($,j)∣(($,j)∈⦃1,2,3⦄^(2))∧($<j)⦄)", 3.0),
            ("abs(⦃$^(2)∣$∈⦃1,2⦄⦄)", 2.0),
            ("{lambda} (⦃$∣($∈[0,5])∧($>=2)⦄)", 3.0),
            ("abs(⦃$∣($∈ℤ)∧($^(2)<4)⦄∪⦃7⦄)", 4.0),
        ] {
            rows.push((row.replace('$', v), want));
        }
    }
    values(&[], &rows.iter().map(|(r, w)| (r.as_str(), *w)).collect::<Vec<_>>());
    truths(&[], &[("⦃i∣(i∈ℕ)∧(i<=3)⦄=⦃1,2,3⦄", true), ("⦃e∣(e∈⦃1,2,3⦄)∧(e>1)⦄=⦃2,3⦄", true), ("2∈⦃e∣(e∈ℕ)∧(e<3)⦄", true), ("3∈⦃i∣(i∈ℕ)∧(i<3)⦄", false)]);
    truths(&[], &[("@forall(e∈⦃1,2⦄) e<3", true), ("@exists(i∈⦃1,2⦄) i=2", true), ("@forall(e∈⦃1,2⦄) e<2", false)]);
    let s = sheet(&[]);
    assert!(s.read("max ⦃i∣(i∈⦃1,2,3⦄)∧(i≠3)⦄").unwrap().contains("max S = 2"));
    assert!(s.read("min ⦃e∣(e∈⦃1,2,3⦄)∧(e≠1)⦄").unwrap().contains("min S = 2"));
}

/// 番号ごとの集合の番号も
#[test]
fn indexed_families_named_i() {
    for v in ["i", "k", "n"] {
        let defs = [format!("A_({v})=⦃{v},{v}+2⦄"), format!("B_({v})=([{v},{v}+1])")];
        let s = sheet(&[&defs[0], &defs[1]]);
        assert_eq!(value(&s, &format!("abs( @bigcup({v}; 1<={v}<=3) A_({v}))")), 5.0, "{v}");
        assert_eq!(value(&s, &format!("{{lambda}} ( @bigcup({v}; 1<={v}<=3) B_({v}))")), 3.0, "{v}");
    }
}

/// 宣言していない i・e は、虚数単位とネイピア数のまま
#[test]
fn constants_stay_constants() {
    let s = sheet(&[]);
    assert!(s.read("⦃z∣(z∈ℂ)∧(z=2i)⦄").unwrap().contains("2i"));
    let p = s.shape("⦃x∣x=e⦄").points;
    assert!(p.len() == 1 && (p[0][0] - std::f64::consts::E).abs() < 1e-6, "{p:?}");
    truths(&[], &[("e^(2)∈⦃e^(t)∣t∈[0,3]⦄", true), ("e∈⦃x∣(x∈ℝ)∧(x<e)⦄", false)]);
}

// ---------------------------------------------------------------- S3 集合の ≠

#[test]
fn sets_differ() {
    truths(&[], &[("⦃1⦄≠⦃2⦄", true), ("⦃1,2⦄≠⦃2,1⦄", false), ("[0,1]≠[0,1)", true), ("⦃x∣x^(2)<=1⦄≠[-1,1]", false), ("ℕ≠ℤ", true), ("[0,1]≠[0,1+10^(-20)]", true)]);
    let s = sheet(&["A=(⦃1,2⦄)", "B=(⦃3⦄)", "C=(⦃2,1⦄)"]);
    for (row, want) in [("A×B≠B×A", "真"), ("A×B≠C×B", "偽"), ("A∪B≠C", "真"), ("A≠B", "真"), ("A≠C", "偽"), ("A≠⦃1,2,3⦄", "真"), ("A∪C≠A", "偽")] {
        assert_eq!(answer(&s, row), want, "{row}");
    }
    // = と ≠ は反対の答え
    for row in ["A×B~B×A", "A∪B~C", "A∪C~A", "[0,1]~[0,2]"] {
        assert_ne!(answer(&s, &row.replace('~', "=")), answer(&s, &row.replace('~', "≠")), "{row}");
    }
    // S ≠ ∅ は今までの道（例を言う）
    assert!(s.read("A≠∅").unwrap().contains("例"));
    // 式を移項しただけの 2 つの円板は、式のまま同じと決まる
    assert_eq!(answer(&s, "⦃(x,y)∣x^(2)+y^(2)<=1⦄≠⦃(x,y)∣y^(2)<=1-x^(2)⦄"), "偽");
    // 見えている点では同じだけの 2 つの集合は、違うとも同じとも言わない
    assert_eq!(answer(&s, "⦃(x,y)∣sin(x)+y^(2)<=0.4∧0<=x<=1⦄≠⦃(x,y)∣x<=arcsin(0.4-y^(2))∧0<=x<=1⦄"), "?");
}

// ---------------------------------------------------------------- S4 引数に書いた集合

#[test]
fn listed_sets_as_arguments() {
    let s = sheet(&["M(E)=((abs(E))/(4))", "I(E,F)⇔M(E∩F)=M(E)M(F)", "N(E,F)=abs(E∪F)", "K(E)=abs(E)", "S=(⦃2,3,4⦄)", "d(p)=abs(p)"]);
    for (row, want) in [("M(⦃2,3,4⦄)", 0.75), ("M(⦃5,7⦄)", 0.5), ("M(⦃9⦄)", 0.25), ("M(S)", 0.75), ("N(⦃1,2⦄,⦃2,3⦄)", 3.0), ("K(⦃(1,2),(3,4)⦄)", 2.0), ("K([1,3])", 2.0), ("d((3,4))", 5.0)] {
        assert_eq!(value(&s, row), want, "{row}");
    }
    assert_eq!(answer(&s, "I(⦃1,2⦄,⦃2,3⦄)"), "真");
    assert_eq!(answer(&s, "I(⦃1,2⦄,⦃1,2⦄)"), "偽");
}

// ---------------------------------------------------------------- S5 複素数の有限集合

#[test]
fn finite_sets_of_complex_numbers() {
    truths(
        &["G=(⦃1,-1,i,-i⦄)"],
        &[
            ("@forall(z∈G) @forall(w∈G) zw∈G", true),
            ("@forall(z∈G) @exists(w∈G) zw=1", true),
            ("@forall(z∈G) z^(4)=1", true),
            ("@exists(z∈G) z^(2)=-1", true),
            ("@forall(z∈G) z^(2)=1", false),
            ("@forall(z∈G) conj(z) ∈G", true),
            ("@forall(z∈G) abs(z)=1", true),
            ("@forall(z∈G) z+1∈G", false),
            ("i∈G", true),
        ],
    );
    truths(&["H=(⦃1,i⦄)"], &[("@forall(z∈H) @forall(w∈H) zw∈H", false)]);
    truths(&["H=(⦃1,-1,i⦄)"], &[("@forall(z∈H) @forall(w∈H) zw∈H", false)]);
    truths(&["H=(⦃1,-1⦄)"], &[("@forall(z∈H) @forall(w∈H) zw∈H", true)]);
}

// ---------------------------------------------------------------- S6 丸めで「真」にしない

#[test]
fn rounding_does_not_make_members() {
    for b in [2, 3, 10] {
        let s = format!("S= @bigcup(n; n>=1) ⦃((k)/({b}^(n)))∣k∈ℤ⦄");
        truths(&[&s], &[("((1)/(7))∈S", false), ("((5)/(7))∈S", false)]);
    }
    truths(&["S= @bigcup(n; n>=1) ⦃((k)/(2^(n)))∣k∈ℤ⦄"], &[("((1)/(5))∈S", false), ("((3)/(8))∈S", true), ("((1)/(3))∈S", false)]);
    truths(
        &[],
        &[
            ("sqrt(3)∈⦃((floor(10^(n) sqrt(3)))/(10^(n)))∣n∈ℕ⦄", false),
            ("sqrt(2)∈⦃((floor(2^(n) sqrt(2)))/(2^(n)))∣n∈ℕ⦄", false),
            ("((3)/(2))∈⦃((floor(10^(n)((3)/(2))))/(10^(n)))∣n∈ℕ⦄", true),
            ("1∈⦃tanh n∣n∈ℕ⦄", false),
            ("0∈⦃tanh n∣n∈ℤ⦄", true),
            ("0∈⦃e^(-n)∣n∈ℕ⦄", false),
            ("1∈⦃((n)/(n+1))∣n∈ℕ⦄", false),
            ("1∈⦃1-2^(-n)∣n∈ℕ⦄", false),
            ("π∈⦃k/(2^n+1)∣n∈ℕ, k∈ℤ⦄", false),
        ],
    );
    // 見つからなかっただけのものは、偽と言わない
    let s = sheet(&[]);
    for row in ["sqrt(2)∈⦃a+b*sqrt(3)∣a∈ℤ, b∈ℤ⦄", "1/3∈⦃k/(n^2+1)∣n∈ℕ, k∈ℤ⦄"] {
        assert_eq!(answer(&s, row), "?", "{row}");
    }
}

#[test]
fn close_ends_are_compared_as_written() {
    truths(
        &[],
        &[
            ("[0,1]=[0,1+10^(-20)]", false),
            ("[0,1+10^(-20)]⊆[0,1]", false),
            ("[0,1]⊆[0,1+10^(-20)]", true),
            ("[10^(-20),1]=[0,1]", false),
            ("⦃1⦄=⦃1+10^(-20)⦄", false),
            ("[0, sqrt(8)]=[0,2 sqrt(2)]", true),
            ("[0, sqrt(4)]=[0,2]", true),
            ("⦃x∣x^(2)<=3⦄=[-1.7320508075688,1.7320508075688]", false),
            ("⦃x∣x^(2)<=2⦄=[-1.41421356237309,1.41421356237309]", false),
            ("⦃x∣x^(2)<=3⦄=[- sqrt(3), sqrt(3)]", true),
            ("⦃x∣x^(2)<=3⦄⊆[-1.7320508075689,1.7320508075689]", true),
        ],
    );
}

// ---------------------------------------------------------------- S8 割り切る

#[test]
fn divides_with_any_integer() {
    truths(&[], &[("-3∣9", true), ("0∣0", true), ("0∣5", false), ("3∣12", true), ("5∣12", false), ("3∣0", true), ("6∣3", false), ("-2∣-4", true)]);
    values(
        &[],
        &[
            ("{count} (⦃x∣(x∈ℤ)∧(x∣10)⦄)", 8.0),
            ("{count} (⦃x∣(x∈ℕ)∧(x∣10)⦄)", 4.0),
            ("abs(⦃d∣(d∈ℤ)∧(d∣12)⦄)", 12.0),
            ("abs(⦃d∣(d∈ℕ)∧(d∣12)⦄)", 6.0),
            ("abs(⦃d∣(d∈ℤ)∧(0∣d)⦄)", 1.0),
            ("@sumset(d; d∣10) d", 18.0),
            ("@prodset(d; d∣10) d", 100.0),
            ("@sumset(d; d∣6) 1", 4.0),
        ],
    );
    let s = sheet(&[]);
    s.member("⦃x∣(x∈ℤ)∧(x∣10)⦄", &[-10.0, -5.0, 1.0, 2.0], &[0.0, 3.0, -4.0]);
    s.member("⦃x∣(x∈ℤ)∧(3∣x)⦄", &[-3.0, 0.0, 6.0], &[1.0, -2.0]);
    assert_eq!(s.shape("⦃x∣(x∈ℤ)∧(x∣4)⦄").xs(), [-4.0, -2.0, -1.0, 1.0, 2.0, 4.0]);
    assert_eq!(answer(&s.clone().slider("a", 5.0), "a∣15"), "真");
    assert_eq!(answer(&s.clone().slider("a", 0.0), "a∣15"), "偽");
    // 決めていない文字の約数は、描かずに誤り（文字を「= 0」の宣言と読まない）
    assert!(s.read("⦃n∣(n∈ℤ)∧(n∣c)⦄").is_err());
    // 割り切るを条件に使う関係の定義は、今までどおり関係
    let hasse = sheet(&["D=(⦃1,2,3,4⦄)", "a H b⇔(a,b)∈D×D∧a∣b"]);
    assert!(hasse.read("a H b⇔(a,b)∈D×D∧a∣b").unwrap().contains("点 8 個"));
    // 決まらないことはあっても、偽とは言わない
    for row in ["@forall(n∈ℤ) 1∣n", "@forall(n∈ℤ) n∣0", "@forall(n∈ℤ) n∣n^(2)"] {
        assert_ne!(answer(&s, row), "偽", "{row}");
    }
    truths(&[], &[("@forall(n∈ℤ) n∣n^(2)+1", false)]);
}

// ---------------------------------------------------------------- S9 関係の閉包

#[test]
fn closures_of_finite_relations() {
    values(&["R=(⦃(1,2),(2,3)⦄)"], &[("abs(R^(∗))", 6.0), ("abs(R^(+))", 3.0), ("{count} (R^(∗))", 6.0)]);
    values(&["R=(⦃(1,2),(2,3),(3,4)⦄)"], &[("abs(R^(∗))", 10.0), ("abs(R^(+))", 6.0)]);
    values(&["Q=(⦃(1,2),(2,3),(3,1)⦄)"], &[("abs(Q^(+))", 9.0), ("abs(Q^(∗))", 9.0)]);
    truths(&["R=(⦃(1,2),(2,3)⦄)"], &[("(1,3)∈R^(∗)", true), ("(1,1)∈R^(∗)", true), ("(1,1)∈R^(+)", false), ("(3,1)∈R^(∗)", false), ("R⊆R^(+)", true), ("R^(+)⊆R^(∗)", true), ("R^(∗)⊆R^(+)", false)]);
    let s = sheet(&["R=(⦃(1,2),(2,3)⦄)"]);
    assert_eq!(answer(&s, "R^(+)=⦃(1,2),(2,3),(1,3)⦄"), "真");
    assert_eq!(s.shape("R^(∗)").points.len(), 6);
    assert_eq!(s.shape("R^(+)").points.len(), 3);
    let t = s.def("T=R^(+)");
    assert_eq!(value(&t, "abs(T)"), 3.0);
    assert_eq!(t.shape("T=R^(+)").points.len(), 3);
    // 台を書いた関係は、台の元の全部に (a, a)
    let s = sheet(&["D=(⦃1,2,3,4⦄)", "R=⦃(a,b)∣((a,b)∈D×D)∧(b=a+1)∧(a<3)⦄"]);
    assert_eq!(value(&s, "abs(R^(+))"), 3.0);
    assert_eq!(value(&s, "abs(R^(∗))"), 7.0);
}

/// 名前をつけた集合の交わりの個数 $\#(A\cap B)$。座標の名前が違う定義（u, v）も、場所で合わせる
#[test]
fn meetings_of_named_sets_are_counted() {
    let s = ["A=⦃(x,y)∣x^(2)+y^(2)=1⦄", "B=⦃(x,y)∣y=x⦄", "D=⦃(u,v)∣u^(3)-u=v⦄", "E=⦃(x,y)∣y=0⦄"].iter().fold(Sets::new(), |s, d| s.def(d));
    for (row, n) in [("A∩B", 2), ("D∩E", 3), ("A∩B∩E", 0), ("B∩E", 1)] {
        let yes = s.read(&format!("abs({row})={n}")).unwrap();
        let no = s.read(&format!("abs({row})={}", n + 1)).unwrap();
        assert!(yes.starts_with("成り立つ（真）") && no.starts_with("成り立たない（偽）"), "{row}: {yes} / {no}");
    }
}
