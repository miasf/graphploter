//! 集合の極限を、記号でも、⋂⋃・⋃⋂ の定義どおりでも、∀∃ でも書く（文書 34 の「集合の極限の書き方」）。
//! 答えは手計算: 点 x が、限り無く多くの番号（いくらでも近い t）で入るか・ある番号から先（ある近さから）ずっと入るかを 1 点ずつ見た。
//! 式は計算エンジンの文（latexToText の出力）

#[path = "common/sets.rs"]
mod sets;
use sets::Sets;

fn answer(s: &Sets, row: &str) -> (Option<bool>, String) {
    let kind = s.read(row).unwrap_or_else(|e| format!("誤り: {e}"));
    let sure = !kind.contains("証明ではない") && !kind.contains("見えている範囲");
    let t = if !sure { None } else if kind.contains("成り立たない（偽") { Some(false) } else if kind.contains("成り立つ（真") { Some(true) } else { None };
    (t, kind)
}

#[track_caller]
fn check(def: &str, yes: &[&str], no: &[&str]) {
    let mut wrong = Vec::new();
    let base = if def.is_empty() { Sets::new() } else { def.split(";;").fold(Sets::new(), |s, d| s.def(d)) };
    // 保存した行と、新しく打った行の両方
    for (s, typed) in [(base.clone(), ""), (base.clone().set("line=true"), "（新しい行）")] {
        for (rows, want) in [(yes, true), (no, false)] {
            for row in rows {
                let (got, kind) = answer(&s, row);
                if got != Some(want) {
                    wrong.push(format!("{def} ; {row}{typed} → {kind}（正しくは {want}）"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[track_caller]
fn no_limit(def: &str, row: &str, says: &[&str]) {
    for s in [Sets::new().def(def), Sets::new().def(def).set("line=true")] {
        let e = s.read(row).expect_err(row);
        assert!(e.contains("極限はありません") && says.iter().all(|w| e.contains(w)), "{def} ; {row} → {e}");
    }
}

// ---------------------------------------------------------------- 番号

const SUP: &str = "@bigcap(n; 1<=n<=∞) @bigcup(k; n<=k<=∞) A_(k)";
const INF: &str = "@bigcup(n; 1<=n<=∞) @bigcap(k; n<=k<=∞) A_(k)";

/// 番号の列ごとに、上極限・下極限・定義の形・∀∃ の全部が、手計算の集合と等しく、少し違う集合とは等しくない
#[test]
fn every_way_of_writing_gives_the_same_set() {
    // 定義・上極限・下極限・どちらとも違う集合
    for (def, upper, lower, other) in [
        // 入れ替わる列
        ("A_(n)=[0,1+(((-1)^(n))/(2))]", "[0,((3)/(2))]", "[0,((1)/(2))]", "[0,1]"),
        ("A_(n)=[0,1+(((-1)^(n))/(2)))", "[0,((3)/(2)))", "[0,((1)/(2)))", "[0,1)"),
        ("A_(n)=⦃x∣(-1)^(n)<=x<=2+(-1)^(n)⦄", "[-1,3]", "⦃1⦄", "[-1,1]"),
        // 縮む列・増える列（端の開閉）
        ("A_(n)=[0,1+((1)/(n)))", "[0,1]", "[0,1]", "[0,1)"),
        ("A_(n)=[0,1-((1)/(n))]", "[0,1)", "[0,1)", "[0,1]"),
        ("A_(n)=(0,1+((1)/(n))]", "(0,1]", "(0,1]", "[0,1]"),
        ("A_(n)=⦃x∣-((1)/(n))<x<((1)/(n))⦄", "⦃0⦄", "⦃0⦄", "[0,1]"),
        ("A_(n)=⦃x∣0<x<((1)/(n))⦄", "∅", "∅", "⦃0⦄"),
        ("A_(n)=⦃x∣2-((3)/(n^(2)))<=x<5-2^(-n)⦄", "[2,5)", "[2,5)", "(2,5)"),
        // 端が無限へ
        ("A_(n)=⦃x∣1/n<x<n⦄", "(0,∞)", "(0,∞)", "[0,∞)"),
        // 2 つの部分
        ("A_(n)=⦃x∣0<=x<=((1)/(n))⦄∪[2,3)", "⦃0⦄∪[2,3)", "⦃0⦄∪[2,3)", "[2,3)"),
    ] {
        let forall = "⦃x∣@forall(n∈ℕ) @exists(k∈ℤ∩[n,∞)) x∈A_(k)⦄";
        let exists = "⦃x∣@exists(n∈ℕ) @forall(k∈ℤ∩[n,∞)) x∈A_(k)⦄";
        let (sup, inf) = ("@limsup(n,∞) A_(n)", "@liminf(n,∞) A_(n)");
        let ge = ("@bigcap(n; n>=1) @bigcup(k; k>=n) A_(k)", "@bigcup(n; n>=1) @bigcap(k; k>=n) A_(k)");
        let mut yes = Vec::new();
        let mut no = Vec::new();
        for (forms, want) in [([sup, SUP, ge.0, forall], upper), ([inf, INF, ge.1, exists], lower)] {
            for f in forms {
                yes.push(format!("{f}={want}"));
                no.push(format!("{f}={other}"));
            }
            // 左右を入れ替えても、定義の形どうしでも
            yes.push(format!("{want}={}", forms[1]));
            yes.push(format!("{}={}", forms[0], forms[1]));
            yes.push(format!("{}={}", forms[1], forms[0]));
        }
        let same = if upper == lower { &mut yes } else { &mut no };
        same.push(format!("{SUP}={INF}"));
        same.push(format!("{sup}={inf}"));
        same.push(format!("{INF}={sup}"));
        let refs = |v: &[String]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let (yes, no) = (refs(&yes), refs(&no));
        check(def, &yes.iter().map(String::as_str).collect::<Vec<_>>(), &no.iter().map(String::as_str).collect::<Vec<_>>());
    }
}

#[test]
fn other_letters_and_starts_of_the_index() {
    check(
        "B_(m)=[0,1+(((-1)^(m))/(2))]",
        &[
            "@bigcap(N; N∈ℕ) @bigcup(m; m>=N) B_(m)=[0,((3)/(2))]",
            // 外側の番号を途中から始めても、内側を n + 3・2n から始めても同じ
            "@bigcap(n; n>=7) @bigcup(k; k>n) B_(k)=[0,((3)/(2))]",
            "@bigcap(n; n>=1) @bigcup(k; k>=n+3) B_(k)=[0,((3)/(2))]",
            "@bigcup(n; n>=1) @bigcap(k; k>=2n) B_(k)=[0,((1)/(2))]",
        ],
        &["@bigcap(N; N∈ℕ) @bigcup(m; m>=N) B_(m)=[0,((1)/(2))]", "@bigcap(n; n>=7) @bigcup(k; k>n) B_(k)=[0,((3)/(2)))", "@bigcup(n; n>=1) @bigcap(k; k>=2n) B_(k)=[0,1]"],
    );
}

/// 名前を付けても、所属・包含・∀∃ で使っても同じ
#[test]
fn limits_are_sets_for_other_rows() {
    let def = "A_(n)=[0,1+(((-1)^(n))/(2))];;S= @bigcap(n; 1<=n<=∞) @bigcup(k; n<=k<=∞) A_(k);;I= @bigcup(n; 1<=n<=∞) @bigcap(k; n<=k<=∞) A_(k)";
    check(
        def,
        &["((3)/(2))∈S", "((1)/(2))∈I", "I⊆S", "[0,((3)/(2))]=S", "1∈S", "S∖I=(((1)/(2)),((3)/(2))]", "1∈ @limsup(n,∞) A_(n)"],
        &["((8)/(5))∈S", "((3)/(5))∈I", "S⊆I", "I=S", "1∈I", "1∈ @liminf(n,∞) A_(n)"],
    );
}

/// 端の近づく側は、番号をいくらか調べた値では決まらない（10⁹ 番目までは 1 より大きいが、その先は 1 より小さい）
#[test]
fn sides_are_not_guessed_from_samples() {
    check("A_(n)=[0,1+((1)/(n^(2)))-((10^(-9))/(n))]", &["@limsup(n,∞) A_(n)=[0,1)"], &["@limsup(n,∞) A_(n)=[0,1]"]);
    check("A_(n)=[0,1+e^(-1000n))", &["@limsup(n,∞) A_(n)=[0,1]"], &["@limsup(n,∞) A_(n)=[0,1)"]);
    check("A_(n)=[-1,floor(((500)/(n))))", &["@limsup(n,∞) A_(n)=[-1,0)"], &["@limsup(n,∞) A_(n)=[-1,0]"]);
    // 決まらない列は、真とも偽とも言わない
    let s = Sets::new().def("A_(n)=[0,2+sin(n)]");
    assert_eq!(answer(&s, "@limsup(n,∞) A_(n)=[0,3]").0, None);
    assert_eq!(answer(&s, "@limsup(n,∞) A_(n)=[0,2]").0, None);
}

// ---------------------------------------------------------------- 分数の点の集合

#[test]
fn points_with_the_index_in_the_denominator() {
    // k/n（0 ≤ k ≤ n）: 有理数は、番号がその分母の倍数のときだけ入る。0 と 1 はいつも入る
    check(
        "A_(n)=⦃((k)/(n))∣(k∈ℤ)∧(0<=k<=n)⦄",
        &[
            "@limsup(n,∞) A_(n)=ℚ∩[0,1]",
            "@liminf(n,∞) A_(n)=⦃0,1⦄",
            "@bigcap(n; n>=1) @bigcup(k; k>=n) A_(k)=ℚ∩[0,1]",
            "@bigcup(n; n>=1) @bigcap(k; k>=n) A_(k)=⦃0,1⦄",
            "((3)/(7))∈ @limsup(n,∞) A_(n)",
            "1∈ @liminf(n,∞) A_(n)",
        ],
        &[
            "@limsup(n,∞) A_(n)=[0,1]",
            "@liminf(n,∞) A_(n)=ℚ∩[0,1]",
            "@limsup(n,∞) A_(n)= @liminf(n,∞) A_(n)",
            "((3)/(7))∈ @liminf(n,∞) A_(n)",
            "sqrt(2)/2∈ @limsup(n,∞) A_(n)",
            "((9)/(7))∈ @limsup(n,∞) A_(n)",
        ],
    );
    no_limit("A_(n)=⦃((k)/(n))∣(k∈ℤ)∧(0<=k<=n)⦄", "@lim(n,∞) A_(n)", &[]);
    // 前の集合を含んで細かくなる ℤ/2ⁿ には極限がある
    check(
        "A_(n)=⦃((k)/(2^(n)))∣k∈ℤ⦄",
        &["@limsup(n,∞) A_(n)= @liminf(n,∞) A_(n)", "((5)/(8))∈ @liminf(n,∞) A_(n)", "@liminf(n,∞) A_(n)⊆ℚ"],
        &["((1)/(3))∈ @limsup(n,∞) A_(n)", "@limsup(n,∞) A_(n)=ℚ", "@limsup(n,∞) A_(n)=ℤ"],
    );
    // 間が広がる nℤ に残るのは 0 だけ
    check("A_(n)=⦃n*k∣k∈ℤ⦄", &["@limsup(n,∞) A_(n)=⦃0⦄", "@liminf(n,∞) A_(n)=⦃0⦄"], &["@limsup(n,∞) A_(n)=ℤ", "@liminf(n,∞) A_(n)=∅"]);
    // 整数の一部
    check("A_(n)=⦃k∣(k∈ℤ)∧(-n<=k<=5)⦄", &["@limsup(n,∞) A_(n)=ℤ∩(-∞,5]"], &["@limsup(n,∞) A_(n)=ℤ"]);
}

// ---------------------------------------------------------------- 点とも区間とも読める列

#[test]
fn round_brackets_are_read_by_how_they_are_used() {
    check(
        "A_(n)=(0,1+((1)/(n)))",
        &[
            "@lim(n,∞) A_(n)=(0,1]",
            "(0,1]= @lim(n,∞) A_(n)",
            "@limsup(n,∞) A_(n)=(0,1]",
            "@liminf(n,∞) A_(n)=(0,1]",
            "1∈ @lim(n,∞) A_(n)",
            "@lim(n,∞) A_(n)= @bigcap(n; n>=1) @bigcup(k; k>=n) A_(k)",
            "@lim(n,∞) A_(n)⊆[0,1]",
        ],
        &["@lim(n,∞) A_(n)=[0,1]", "@lim(n,∞) A_(n)=(0,1]∪⦃2⦄", "0∈ @lim(n,∞) A_(n)"],
    );
    // 右辺が点とも読める (0, 1) なら、点の列の極限のまま
    check("P_(n)=(((1)/(n)),1+((1)/(n)))", &["@lim(n,∞) P_(n)=(0,1)"], &["@lim(n,∞) P_(n)=(0,2)"]);
    // 値が組の関数も、使う側で
    check("F(t)=(t,1+t)", &["@lim(t,0,1) F(t)=(0,1)", "@lim(t,0,1) F(t)=(0,1]"], &["@lim(t,0,1) F(t)=(0,2)", "@lim(t,0,1) F(t)=[0,1]"]);
    check("", &["@lim(n,∞) (((1)/(n)),1+((1)/(n)))=(0,1)"], &["@lim(n,∞) (((1)/(n)),1+((1)/(n)))=(1,1)"]);
}

// ---------------------------------------------------------------- 実数の文字

const RIGHT: [&str; 2] = ["@bigcap(r; r>0) @bigcup(t; 0<t<r) A_(t)", "@bigcup(r; r>0) @bigcap(t; 0<t<r) A_(t)"];
const LEFT: [&str; 2] = ["@bigcap(r; r>0) @bigcup(t; -r<t<0) A_(t)", "@bigcup(r; r>0) @bigcap(t; -r<t<0) A_(t)"];

#[test]
fn one_sided_limits_of_a_real_letter() {
    let def = "A_(t)=[0,1+t)";
    let mut yes: Vec<String> = Vec::new();
    let mut no: Vec<String> = Vec::new();
    for (forms, side, want, other) in [(RIGHT, "1", "[0,1]", "[0,1)"), (LEFT, "-1", "[0,1)", "[0,1]")] {
        let ops = ["lim", "limsup", "liminf"].map(|o| format!("@{o}(t,0,{side}) A_(t)"));
        for f in ops.iter().map(String::as_str).chain(forms) {
            yes.push(format!("{f}={want}"));
            yes.push(format!("{want}={f}"));
            no.push(format!("{f}={other}"));
            no.push(format!("{other}={f}"));
        }
        yes.push(format!("{}={}", ops[0], forms[0]));
        yes.push(format!("{}={}", forms[1], ops[0]));
    }
    // 両側: 上極限は右と左の和、下極限は共通部分
    let near = ["@bigcap(r; r>0) @bigcup(t; 0<abs(t)<r) A_(t)", "@bigcup(r; r>0) @bigcap(t; 0<abs(t)<r) A_(t)"];
    for (f, want, other) in [("@limsup(t,0) A_(t)", "[0,1]", "[0,1)"), (near[0], "[0,1]", "[0,1)"), ("@liminf(t,0) A_(t)", "[0,1)", "[0,1]"), (near[1], "[0,1)", "[0,1]")] {
        yes.push(format!("{f}={want}"));
        no.push(format!("{f}={other}"));
    }
    no.push(format!("{}={}", RIGHT[0], LEFT[0]));
    check(def, &yes.iter().map(String::as_str).collect::<Vec<_>>(), &no.iter().map(String::as_str).collect::<Vec<_>>());
    no_limit(def, "@lim(t,0) A_(t)", &["右からの極限は [0,1]", "左からの極限は [0,1)"]);
    // A(t) と書いた族も
    check("A(t)=[0,1+t)", &["@lim(t,0,1) A(t)=[0,1]", "@bigcap(r; r>0) @bigcup(t; -r<t<0) A(t)=[0,1)", "@limsup(t,0) A(t)=[0,1]"], &["@lim(t,0,1) A(t)=[0,1)", "@liminf(t,0) A(t)=[0,1]"]);
}

#[test]
fn other_points_letters_and_ends() {
    // 近づく先が 0 でない・半径の文字がほか・範囲の書き方
    check(
        "F_(s)=⦃x∣s<x<=s^(2)⦄",
        &[
            "@lim(s,2,1) F_(s)=(2,4]",
            "@lim(s,2,-1) F_(s)=[2,4)",
            "@limsup(s,2) F_(s)=[2,4]",
            "@liminf(s,2) F_(s)=(2,4)",
            "@bigcap(h; h>0) @bigcup(s; 2<s<2+h) F_(s)=(2,4]",
            "@bigcap(h; h>0) @bigcup(s; s∈(2,2+h)) F_(s)=(2,4]",
            "@bigcap(h; h>0) @bigcup(s; 0<abs(s-2)<h) F_(s)=[2,4]",
            "@bigcup(h; h>0) @bigcap(s; 0<abs(s-2)<h) F_(s)=(2,4)",
            // 半径を 1/n・2h で小さくしても、初めを限っても同じ
            "@bigcap(n; n>=1) @bigcup(s; 2<s<2+((1)/(n))) F_(s)=(2,4]",
            "@bigcap(h; 0<h<1) @bigcup(s; 2-3h<s<2) F_(s)=[2,4)",
        ],
        &["@lim(s,2,1) F_(s)=[2,4]", "@lim(s,2,-1) F_(s)=(2,4)", "@limsup(s,2) F_(s)=(2,4]", "@bigcap(h; h>0) @bigcup(s; 0<abs(s-2)<h) F_(s)=(2,4]", "@bigcup(h; h>0) @bigcap(s; 0<abs(s-2)<h) F_(s)=[2,4]"],
    );
    // 近づく先そのものも入る範囲 |t| < r は、A_0 も足す・掛ける
    check(
        "A_(t)=⦃x∣0<x<abs(t)⦄∪⦃x∣5<=x<=6-abs(t)⦄",
        &["@bigcap(r; r>0) @bigcup(t; abs(t)<r) A_(t)=[5,6]", "@bigcap(r; r>0) @bigcup(t; 0<abs(t)<r) A_(t)=[5,6)", "@lim(t,0) A_(t)=[5,6)", "@bigcup(r; r>0) @bigcap(t; abs(t)<r) A_(t)=[5,6)"],
        &["@bigcap(r; r>0) @bigcup(t; abs(t)<r) A_(t)=[5,6)", "@bigcap(r; r>0) @bigcup(t; 0<abs(t)<r) A_(t)=[5,6]", "@lim(t,0) A_(t)=[5,6]"],
    );
    // t → ±∞
    check(
        "A_(t)=[0,1+((1)/(t))]",
        &["@lim(t,∞) A_(t)=[0,1]", "@lim(t,-∞) A_(t)=[0,1)", "@bigcap(r; r>0) @bigcup(t; t>r) A_(t)=[0,1]", "@bigcap(r; r>0) @bigcup(t; t<-r) A_(t)=[0,1)", "@lim(t,0,1) A_(t)=[0,∞)", "@lim(t,0,-1) A_(t)=∅"],
        &["@lim(t,∞) A_(t)=[0,1)", "@lim(t,-∞) A_(t)=[0,1]", "@lim(t,0,1) A_(t)=[0,1]"],
    );
    // 段のある端・振動しながら縮む端・消える集合
    check("A_(t)=[floor(t),1)", &["@lim(t,0,1) A_(t)=[0,1)", "@lim(t,0,-1) A_(t)=[-1,1)"], &["@lim(t,0,-1) A_(t)=[0,1)", "@limsup(t,0) A_(t)=[0,1)"]);
    check("A_(t)=⦃x∣-t<x<t⦄", &["@lim(t,0,1) A_(t)=⦃0⦄", "@lim(t,0,-1) A_(t)=∅", "@limsup(t,0) A_(t)=⦃0⦄"], &["@lim(t,0,1) A_(t)=∅", "@liminf(t,0) A_(t)=⦃0⦄"]);
    let s = Sets::new().def("A_(t)=[0,2+sin(1/t)]");
    assert_eq!(answer(&s, "@limsup(t,0,1) A_(t)=[0,3]").0, None);
}

#[test]
fn sliders_in_the_target_and_in_the_ends() {
    for (a, yes, no) in [(1.5, "@lim(s,a,1) F_(s)=[0,((3)/(2))]", "@lim(s,a,1) F_(s)=[0,((3)/(2)))"), (-2.0, "@lim(s,a,1) F_(s)=∅", "@lim(s,a,1) F_(s)=⦃0⦄")] {
        let s = Sets::new().def("F_(s)=[0,s)").slider("a", a);
        assert_eq!(answer(&s, yes).0, Some(true), "{a}: {}", answer(&s, yes).1);
        assert_eq!(answer(&s, no).0, Some(false), "{a}: {}", answer(&s, no).1);
    }
}

// ---------------------------------------------------------------- 平面

#[test]
fn regions_of_the_plane() {
    let disc = |r: &str| Sets::new().def(&format!("D_(n)= ⦃(x,y)∣x^(2)+y^(2)<={r}⦄"));
    let sup = "@bigcap(n; n>=1) @bigcup(k; k>=n) D_(k)";
    disc("1+((1)/(n))").same(sup, "⦃(x,y)∣x^(2)+y^(2)<=1⦄");
    disc("1-((1)/(n))").same(sup, "⦃(x,y)∣x^(2)+y^(2)<1⦄");
    let s = Sets::new().def("D_(s)= ⦃(x,y)∣x^(2)+y^(2)<(1+s)^(2)⦄");
    let (closed, open) = ("⦃(x,y)∣x^(2)+y^(2)<=1⦄", "⦃(x,y)∣x^(2)+y^(2)<1⦄");
    for (row, want) in [
        ("@lim(s,0,1) D_(s)", closed),
        ("@lim(s,0,-1) D_(s)", open),
        ("@bigcap(h; h>0) @bigcup(s; 0<s<h) D_(s)", closed),
        ("@bigcup(h; h>0) @bigcap(s; -h<s<0) D_(s)", open),
        ("@limsup(s,0) D_(s)", closed),
        ("@liminf(s,0) D_(s)", open),
    ] {
        s.same(row, want);
        s.member(row, &[(0.5, 0.5), (0.0, 0.0)], &[(1.0, 0.5)]);
        s.member(row, if want == closed { &[(1.0, 0.0)] } else { &[] }, if want == closed { &[] } else { &[(1.0, 0.0)] });
    }
    // 中心の動く円板: 右へ動くと、縁の右半分だけが残る
    let s = Sets::new().def("D_(s)= ⦃(x,y)∣(x-s)^(2)+y^(2)<=1⦄");
    s.member("@lim(s,0,1) D_(s)", &[(1.0, 0.0), (0.6, 0.8), (0.0, 0.0)], &[(-1.0, 0.0), (0.0, 1.0), (-0.6, 0.8), (1.1, 0.0)]);
    s.member("@lim(s,0,-1) D_(s)", &[(-1.0, 0.0), (-0.6, 0.8)], &[(1.0, 0.0), (0.0, 1.0)]);
    let e = s.read("@lim(s,0) D_(s)").unwrap_err();
    assert!(e.contains("極限はありません"), "{e}");
}

// ---------------------------------------------------------------- 数の列

const LIMSUP_ROWS: [(&str, bool); 4] = [
    ("@inf(n∈ℤ∩[1,∞)) @sup(k∈ℤ∩[n,∞)) (-1)^(k)(1+((1)/(k)))=1", true),
    ("@sup(n∈ℤ∩[1,∞)) @inf(k∈ℤ∩[n,∞)) (-1)^(k)(1+((1)/(k)))=-1", true),
    ("@inf(n∈ℤ∩[1,∞)) @sup(k∈ℤ∩[n,∞)) (-1)^(k)(1+((1)/(k)))=2", false),
    ("@inf(n∈ℕ) @sup(k∈ℤ∩[n,∞)) ((k+1)/(k))=1", true),
];

/// 値は合う。ちょうど等しいかは、上極限を数値で求めているので言い切らない（誤った真偽を出さない）
#[test]
fn numbers_by_the_definition() {
    let s = Sets::new();
    for (row, want) in LIMSUP_ROWS {
        let (got, text) = answer(&s, row);
        assert!(got == Some(want) || got.is_none() && want, "{row}: {text}");
    }
    for (row, want) in [("@inf(n∈ℤ∩[1,∞)) @sup(k∈ℤ∩[n,∞)) (-1)^(k)(1+((1)/(k)))", 1.0), ("@sup(n∈ℤ∩[1,∞)) @inf(k∈ℤ∩[n,∞)) (-1)^(k)(1+((1)/(k)))", -1.0)] {
        let v = s.mesh(row).values()[5];
        assert!((v - want).abs() < 1e-9, "{row}: {v}");
    }
}

#[test]
#[ignore = "#390: 数の列の上極限を、番号の類に分けて正確に求める"]
fn limsup_of_numbers_is_decided() {
    let s = Sets::new();
    for (row, want) in LIMSUP_ROWS {
        assert_eq!(answer(&s, row).0, Some(want), "{row}: {}", answer(&s, row).1);
    }
}

// ---------------------------------------------------------------- 図・説明

/// 1 行に書いた極限は、数直線の集合・分数の点の集合として描ける。決まらなければ、そう言う
#[test]
fn rows_with_only_a_limit() {
    let new = || Sets::new().set("line=true");
    let s = new().def("A_(t)=[0,1+t)");
    for f in ["@lim(t,0,1) A_(t)", "@bigcap(r; r>0) @bigcup(t; 0<t<r) A_(t)", "@bigcup(r; r>0) @bigcap(t; 0<t<r) A_(t)", "@limsup(t,0) A_(t)"] {
        s.same(f, "([0,1])");
        assert!(!s.read(f).unwrap().contains("近似"), "{f}: {}", s.read(f).unwrap());
    }
    // 点とも区間とも読める (t, 1 + t)
    let s = new().def("A_(t)=(t,1+t)");
    s.same("@bigcap(r; r>0) @bigcup(t; 0<t<r) A_(t)", "(0,1]");
    s.same("@lim(t,0,1) A_(t)", "(0,1]");
    assert!(s.read("@lim(t,0,1) A_(t)").unwrap().contains("開区間"));
    // 分母に番号のある点の集合
    let s = new().def("A_(n)=⦃((k)/(n))∣(k∈ℤ)∧(0<=k<=n)⦄");
    s.same("@liminf(n,∞) A_(n)", "⦃0,1⦄");
    assert!(s.read("@limsup(n,∞) A_(n)").is_ok(), "{:?}", s.read("@limsup(n,∞) A_(n)"));
    // 振動する端は、決まらないと言う
    let e = new().def("A_(n)=([0,2+sin(n)])").read("@lim(n,∞) A_(n)").unwrap_err();
    assert!(e.contains("決められません"), "{e}");
}

/// ⋂_{r>0}・⋃_{0<t<1} は、r・t が実数のとき（整数だけを数えると、[0, 2]・空集合になっていた）
#[test]
fn a_real_letter_is_not_counted_by_integers() {
    check(
        "",
        &[
            "@bigcap(r; r>0) [0,1+r]=[0,1]",
            "@bigcup(t; 0<t<1) [0,t]=[0,1)",
            "((1)/(2))∈ ⦃x∣@bigcup(t; 0<t<1) (0<=x<=t)⦄",
            "1∈ ⦃x∣@bigcap(r; r>0) (0<=x<=1+r)⦄",
            // 番号の文字は、今までどおり整数
            "@bigcup(k; 0<k<3) [0,k]=[0,2]",
        ],
        &["@bigcap(r; r>0) [0,1+r]=[0,2]", "((3)/(2))∈ ⦃x∣@bigcap(r; r>0) (0<=x<=1+r)⦄", "@bigcup(t; 0<t<1) [0,t]=∅", "1∈ ⦃x∣@bigcup(t; 0<t<1) (0<=x<=t)⦄", "@bigcup(k; 0<k<3) [0,k]=[0,3)"],
    );
}

/// 中で束縛した文字と、極限の番号がぶつからない
#[test]
fn bound_letters_do_not_clash() {
    for (k, r) in [("k", "r"), ("j", "s"), ("m", "h")] {
        let def = format!("A_(n)=⦃(({k})/(n))∣({k}∈ℤ)∧(0<={k}<=2n)⦄;;B_(t)=⦃x∣@exists({r},0,1) x={r}+t⦄");
        check(
            &def,
            &["@liminf(n,∞) A_(n)=⦃0,1,2⦄", "((3)/(2))∈ @limsup(n,∞) A_(n)"],
            &["@liminf(n,∞) A_(n)=⦃0,1⦄", "((3)/(2))∈ @liminf(n,∞) A_(n)"],
        );
    }
}

/// 同じ名前のスライダーがあっても、⋃・⋂・lim で動く文字は、そのスライダーの値ではない
#[test]
fn sliders_with_the_same_name_do_not_matter() {
    let mut s = Sets::new().def("A_(t)=[0,1+t)").def("B_(n)=[0,1+(((-1)^(n))/(2))]");
    for (name, value) in [("t", 0.7), ("r", -2.0), ("n", 3.0), ("k", 5.0), ("s", 1.0), ("h", 0.0)] {
        s = s.slider(name, value);
    }
    for (row, want) in [
        ("@lim(t,0,1) A_(t)=[0,1]", true),
        ("@lim(t,0,-1) A_(t)=[0,1]", false),
        ("@bigcap(r; r>0) @bigcup(t; 0<t<r) A_(t)=[0,1]", true),
        ("@bigcup(h; h>0) @bigcap(t; -h<t<0) A_(t)=[0,1)", true),
        ("@limsup(n,∞) B_(n)=[0,((3)/(2))]", true),
        ("@bigcup(n; n>=1) @bigcap(k; k>=n) B_(k)=[0,((3)/(2))]", false),
    ] {
        assert_eq!(answer(&s, row).0, Some(want), "{row}: {}", answer(&s, row).1);
    }
}
