//! 文に名前を付ける定義（文書 31 の LF4）。答えは手計算
#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

const CONT: &str = "{Cont} (f,a):⇔ @forall({varepsilon}∈(0,∞)) @exists({delta}∈(0,∞)) @forall(x) abs(x-a)< {delta} ⇒ abs(f(x)-f(a))< {varepsilon}";
const INJ: &str = "{Inj} (f):⇔ @forall(x) @forall(y) f(x)=f(y)⇒x=y";
const OPEN: &str = "{Open} (A):⇔ @forall(a∈A) @exists(r∈(0,∞)) @forall(x) abs(x-a)<r⇒x∈A";

fn read(defs: &[&str], row: &str) -> String {
    let ctx = defs.iter().fold(Sets::new().set("line=true"), |s, d| s.def(d));
    format!("{:?}", ctx.read(row))
}

#[track_caller]
fn answers(defs: &[&str], rows: &[(&str, bool)]) {
    for (row, want) in rows {
        let got = read(defs, row);
        assert!(got.contains(if *want { "成り立つ（真）" } else { "成り立たない（偽）" }), "{row}: {got}");
    }
}

#[test]
fn a_named_statement_takes_functions_and_numbers() {
    let defs = [CONT, INJ, "g(x)=x^(2)", "h(x)= floor (x)"];
    answers(
        &defs,
        &[
            ("{Cont} (g,1)", true),
            // 画面は \mathrm の名前を、字のまま送る
            ("Cont (g,1)", true),
            ("{Cont} (h,1)", false),
            ("{Cont} (g,1)∧¬ {Cont} (h,1)", true),
            ("{Cont} (g,1)∧ {Cont} (h,1)", false),
            ("{Inj} (g)", false),
            ("{Inj} (x↦x^(3))", true),
            ("{Cont} (x↦2x+1,3)", true),
            // 渡した関数の中の、この場所だけの文字
            ("@forall(a) {Inj} (x↦x+a)", true),
            ("@forall(a) {Inj} (x↦a x)", false),
            // 渡した数の文字が、定義の中の束縛の文字と同じ名前
            ("@forall(x) {Cont} (g,x)", true),
            ("@forall({delta}) {Cont} (g, {delta} )", true),
        ],
    );
}

#[test]
fn a_named_statement_takes_sets_and_points() {
    answers(&[OPEN, "S= ⦃x∣0<x∧x<=1⦄"], &[("{Open} ((0,1))", true), ("{Open} ([0,1))", false), ("{Open} (S)", false)]);
    let near = "N(p,r):⇔ @forall(q∈[-∞,∞]×[-∞,∞]) @norm(q-p) <r⇒ @norm(q) <2";
    answers(&[near], &[("N((1,0),1)", true), ("N((1,0),2)", false)]);
}

#[test]
fn statements_without_arguments_and_without_quantifiers() {
    answers(&["P:⇔ @forall(x) x^(2)>=0", "Q(n):⇔n>3"], &[("P", true), ("¬P", false), ("Q(5)", true), ("Q(2)", false), ("P∧Q(2)", false), ("P⇒Q(4)", true)]);
    // 定義の中で、別の文の定義を使う
    answers(&["Q(n):⇔n>3", "R(n):⇔Q(n)∧n<6"], &[("R(5)", true), ("R(7)", false), ("@forall(n∈⦃4,5⦄) R(n)", true)]);
}

#[test]
fn a_plain_iff_defines_only_an_undefined_name() {
    answers(&["Q(n)⇔n>3"], &[("Q(5)", true)]);
}

#[test]
fn the_definition_row_says_what_it_takes() {
    let got = read(&[], CONT);
    assert!(got.contains("文 Cont(f, a) の定義（f に関数を渡して使います）"), "{got}");
    let got = read(&[], "P:⇔ @forall(x) x^(2)>=0");
    assert!(got.contains("P は成り立つ（真）"), "{got}");
    let got = read(&[], "P(x):⇔P(x)∧x>0");
    assert!(got.contains("の定義"), "{got}");
}

#[test]
fn mistakes_are_named() {
    assert!(read(&[INJ, "g(x)=x"], "{Inj} (g,1)").contains("引数は 1 個"), "{}", read(&[INJ, "g(x)=x"], "{Inj} (g,1)"));
    assert!(read(&["P(x):⇔P(x)∧x>0"], "P(1)").contains("自分自身"), "{}", read(&["P(x):⇔P(x)∧x>0"], "P(1)"));
}

/// 文の定義を条件に使った集合は、中身を書いた集合と同じ図になる
#[test]
fn a_set_uses_a_named_statement() {
    let s = Sets::new().set("line=true").def("P(x):⇔0<x∧x<=1");
    s.same("⦃x∣P(x)⦄", "⦃x∣0<x∧x<=1⦄");
}

/// 文を条件にした集合は、近似でなく正確（答えは手計算）
#[test]
fn sets_of_points_where_a_statement_holds_are_exact() {
    let interior = "{Inn} (A,a):⇔ @exists(r∈(0,∞)) @forall(x) abs(x-a)<r⇒x∈A";
    let step = "s(x)= @cases(1, x>0; 0, x<=0)";
    let ctx = [CONT, interior, step, "q(x)=((1)/(x))"].iter().fold(Sets::new().set("line=true"), |s, d| s.def(d));
    for (a, b) in [
        // 内部・場合分けの関数の連続な点・式の決まらない点
        ("⦃a∣ {Inn} ([0,1),a)⦄", "⦃a∣0<a∧a<1⦄"),
        ("⦃a∣ {Cont} (s,a)⦄", "⦃a∣a<0∨a>0⦄"),
        ("⦃a∣ {Cont} (q,a)⦄", "⦃a∣a<0∨a>0⦄"),
        ("⦃a∣ {Cont} ( sin ,a)⦄", "⦃a∣a>=0∨a<0⦄"),
        // 終わりの無い範囲の ∀・∃ は、表示範囲で切らない
        ("⦃a∣ @forall(x) x^(2)+ax+1>0⦄", "⦃a∣-2<a∧a<2⦄"),
        ("⦃a∣ @exists(x) x^(2)+ax+1<=0⦄", "⦃a∣a<=-2∨2<=a⦄"),
        ("⦃a∣ @forall(x) x^(2)+100000>=a⦄", "⦃a∣a<=100000⦄"),
    ] {
        ctx.same(a, b);
    }
}

/// 番号の式で決まる数列・場合分けの関数・偶関数
#[test]
fn sequences_and_piecewise_functions_in_statements() {
    let conv = "{Conv} (a,L):⇔ @forall({varepsilon}∈(0,∞)) @exists(N∈ℕ) @forall(n∈ℤ∩[N,∞)) abs(a_(n)-L)< {varepsilon}";
    let step = "s(x)= @cases(1, x>0; 0, x<=0)";
    let glued = "g(x)= @cases(x^(2), x<1; 2x-1, x>=1)";
    let slope = "D(f,a,m):⇔ @forall({varepsilon}∈(0,∞)) @exists({delta}∈(0,∞)) @forall(h) 0< abs(h)< {delta} ⇒ abs(((f(a+h)-f(a))/(h))-m)< {varepsilon}";
    answers(
        &["a_(n)=((1)/(n))", "b_(n)=((n+1)/(n))", conv, step, glued, slope, CONT, "{Even} (f):⇔ @forall(x) f(-x)=f(x)"],
        &[
            ("{Conv} (a,0)", true),
            ("{Conv} (a,1)", false),
            ("{Conv} (b,1)", true),
            ("{Conv} (n↦((1)/(n)),0)", true),
            ("{Cont} (s,0)", false),
            ("{Cont} (s,1)", true),
            // x² と 2x − 1 は、x = 1 で値も傾きもそろう
            ("{Cont} (g,1)", true),
            ("D(g,1,2)", true),
            ("D(s,1,0)", true),
            ("D(s,0,0)", false),
            ("{Even} ( cos )", true),
            ("{Even} ( sin )", false),
            ("{Even} (s)", false),
        ],
    );
}

/// 要素が文字 1 つの集合: 数としてだけ使える文字は数直線、点の長さだけなら平面。数直線の開閉・長さは、平面の集合に付けない
#[test]
fn one_letter_sets_are_read_as_numbers_or_points() {
    let ctx = Sets::new().set("line=true");
    let kind = |s: &str| ctx.read(s).unwrap_or_else(|e| panic!("{s}: {e}"));
    for s in ["⦃a∣ sin (a)>0⦄", "⦃a∣e^(a)>2⦄", "⦃a∣ @exists(t) abs(a-t^(2))<1⦄"] {
        assert!(kind(s).starts_with("像集合（数直線"), "{s}: {}", kind(s));
    }
    assert_eq!(kind("⦃a∣-2<a∧a<2⦄"), "像集合（数直線）（ℝ の開集合・長さ 4）");
    assert_eq!(kind("⦃P∣ abs(P)<1⦄"), "不等式の領域");
}

/// 量化を消した後の領域は、境目を分けずに 1 つの不等式で。決まっていない文字のある条件は、描かずに誤り
#[test]
fn exact_regions_are_short_and_have_no_unknown_letters() {
    let ctx = Sets::new();
    for (row, simple) in [
        ("⦃(x,y)∣@exists(s,-2,2) 1<=x^(2)+y^(2)+s^(2)<=4⦄", "x^(2)+y^(2)<=4"),
        ("@exists(t,0,1) x^(2)+y^(2)<=t", "x^(2)+y^(2)<=1"),
        ("@exists(a) y>(x-a)^(2)+1", "y>1"),
    ] {
        ctx.same(row, simple);
        assert_eq!(ctx.read(row).unwrap(), ctx.read(simple).unwrap(), "{row}");
    }
    for row in ["⦃y=a x∣a∈[1,b]⦄", "⦃(x,y)∣@exists(a) a>b∧y=a x⦄"] {
        assert!(ctx.error(row).contains('b'), "{row}: {}", ctx.error(row));
    }
}

/// 関数の所に渡した式は、x（引数が 2 つなら x と y）の関数。数列の所なら n の式。答えは手計算
#[test]
fn an_expression_is_passed_as_a_function() {
    let inc = "{Inc} (f):⇔ @forall(x) @forall(y) x<y⇒f(x)<f(y)";
    let comm = "{Comm} (f):⇔ @forall(x) @forall(y) f(x,y)=f(y,x)";
    let conv = "{Conv} (a,L):⇔ @forall({varepsilon}∈(0,∞)) @exists(N∈ℕ) @forall(n∈ℤ∩[N,∞)) abs(a_(n)-L)< {varepsilon}";
    // f を、別の文の定義に渡すだけの定義
    let both = "{Both} (f,p):⇔ {Inj} (f)∧ {Cont} (f,p)";
    let max = "{Top} (u,a):⇔ @forall(x) u(x)<=u(a)";
    // p はよくある関数の文字ではないが、p(k) と、文字を括弧に入れている。1/4 は k·(1/4)·k でなく、一様な分布
    let mean = "{Mean} (p,m):⇔ @sum(k,0,3) k p(k)=m";
    answers(
        &[mean, INJ, CONT, inc, comm, conv, both, max, "g(x)=x^(2)"],
        &[
            ("{Inj} (x^(3))", true),
            ("{Inj} (x^(2))", false),
            ("{Inj} (x)", true),
            ("{Inj} (2t+1)", true),
            ("{Inj} (t^(2))", false),
            ("{Inj} (g(x))", false),
            ("{Inj} (g(x)+1)", false),
            ("{Inc} (x^(3)+x)", true),
            ("{Inc} (-x)", false),
            ("{Cont} (x^(2),1)", true),
            ("{Cont} ( floor (x),2)", false),
            // 定数は、定数の関数（3·(x) ではない）
            ("{Inj} (3)", false),
            ("{Inc} (3)", false),
            ("{Cont} (3,1)", true),
            ("{Mean} (((1)/(4)),((3)/(2)))", true),
            ("{Mean} (((1)/(4)),((7)/(2)))", false),
            ("@exists(c) {Mean} (c,3)", true),
            // 2 つの引数
            ("{Comm} (x+y)", true),
            ("{Comm} (x-y)", false),
            ("{Comm} (xy)", true),
            ("{Comm} (x)", false),
            // 外の ∀ の文字が入った式。x は、その ∀ の外なら関数の文字
            ("@forall(a) {Inj} (x+a)", true),
            ("@forall(a) {Inj} (a x)", false),
            ("( @forall(x) x^(2)>=0)∧ {Inj} (x^(3))", true),
            ("( @forall(x) x^(2)>=0)∧ {Inj} (x^(2))", false),
            // 数列
            ("{Conv} (((1)/(n)),0)", true),
            ("{Conv} (((1)/(n)),1)", false),
            ("{Conv} (((k+1)/(k)),1)", true),
            // 定義から定義へ渡す
            ("{Both} (2x+1,1)", true),
            ("{Both} (x^(2),1)", false),
            ("{Both} ( floor (x),1)", false),
            // 関数によく使う文字でなくても、x の式なら関数
            ("{Top} (-x^(2),0)", true),
            ("{Top} (-x^(2),1)", false),
        ],
    );
}

/// 何の関数か分からない式は、黙って積と読まずに、言う
#[test]
fn an_unclear_function_is_an_error() {
    for (row, word) in [
        // ∀x の中の x は、もう決まった数
        ("@forall(x) {Inj} (x^(2))", "↦"),
        // q は決まっていない
        ("{Inj} (qx)", "q"),
        ("{Inj} (q)", "q"),
        ("{Inj} (xy)", "y"),
    ] {
        let got = read(&[INJ], row);
        assert!(got.starts_with("Err") && got.contains(word), "{row}: {got}");
    }
}

/// 数にかける文字は、今までどおり積
#[test]
fn a_number_times_a_bracket_stays_a_product() {
    answers(&["Q(a):⇔ @forall(x) a(x^(2)+1)>0"], &[("Q(2)", true), ("Q(-1)", false), ("@exists(b) Q(b)", true), ("@forall(b) Q(b)", false)]);
}

/// 定義の棚（文書 31 の LF8）: 63 個の定義の、成り立つ例・成り立たない例と、同じ文を名前を付けずに直に書いた行
#[test]
fn the_shelf_of_definitions_gets_the_right_answers() {
    sets::check_table(include_str!("data/definitions.tsv"), include_str!("data/definitions.txt"));
}

/// 文の答えの行は、使ったスライダーを届ける（届けないと、画面はスライダーを動かしても計算し直さない）。定義・数列・集合・行列の中のスライダーも
#[test]
fn statements_report_the_sliders_they_use() {
    let conv = "{Conv} (a,L):⇔ @forall({varepsilon}∈(0,∞)) @exists(N∈ℕ) @forall(n∈ℤ∩[N,∞)) abs(a_(n)-L)< {varepsilon}";
    let positive = "{Pos} (A):⇔ @forall(v∈[-∞,∞]×[-∞,∞]) @norm(v) >0⇒v*(Av)>0";
    let ctx = [INJ, CONT, OPEN, conv, positive, "g(x)=x^(2)+cx", "h(x)=g(x)+1", "p_(n)=((c)/(n))", "S= ⦃x∣0<x∧x<c⦄", "M=⟦2,c;c,2⟧", "P:⇔ @forall(x) x^(2)+c>0"]
        .iter()
        .fold(Sets::new().set("line=true").slider("a", 1.0).slider("c", 1.0).slider("b", 2.0), |s, d| s.def(d));
    for (row, want) in [
        // 名前を付けない文
        ("@forall(x) x^(2)+a>0", "a"),
        ("@forall(x) abs(x)<c⇒x<b", "b,c"),
        ("@forall(a) a^(2)+b>0", "b"),
        // 名前を付けた文
        ("{Cont} (g,a)", "a,c"),
        ("{Cont} (x^(2),a)", "a"),
        ("{Inj} (g)", "c"),
        ("{Inj} (h)", "c"),
        ("{Inj} (x^(3))", ""),
        ("{Conv} (p,0)", "c"),
        ("{Conv} (((1)/(n)),b)", "b"),
        ("{Open} (S)", "c"),
        ("{Open} ((0,b))", "b"),
        ("{Pos} (M)", "c"),
        ("P", "c"),
        ("P:⇔ @forall(x) x^(2)+c>0", "c"),
    ] {
        let used = ctx.mesh(row).used_params();
        let mut used: Vec<&str> = used.split(',').collect();
        used.sort();
        assert_eq!(used.join(","), want, "{row}: {}", ctx.read(row).unwrap());
    }
}
