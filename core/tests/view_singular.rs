//! 特異点・接錐・判別式の族・ほどき・絡み目（`core/src/views/singular.rs`）。式は計算エンジンの文、答えは手計算

#[path = "common/view.rs"]
mod view;

use graph_core::equation::Plot;
use view::{points, Sheet};

/// 行の説明に出る文の全部（種類・図の注・重ねた図の注）
fn told(s: &Sheet, k: usize) -> String {
    let l = s.read(k).unwrap_or_else(|e| format_error(&e));
    let own = if let Plot::Scene(s) = &l.plot { s.notes.clone() } else { Vec::new() };
    let over = l.over.iter().flat_map(|s| s.notes.clone());
    std::iter::once(l.kind.clone()).chain(own).chain(over).collect::<Vec<_>>().join("\n")
}

fn format_error(e: &str) -> graph_core::views::Look {
    panic!("読めない: {e}")
}

fn last(rows: &[&str]) -> String {
    told(&Sheet::new(rows), rows.len() - 1)
}

/// 文に、どれも入っていること
fn has(rows: &[&str], words: &[&str]) {
    let t = last(rows);
    for w in words {
        assert!(t.contains(w), "{rows:?} に「{w}」が無い:\n{t}");
    }
}

/// 文に、どれも入っていないこと
fn lacks(rows: &[&str], words: &[&str]) {
    let t = last(rows);
    for w in words {
        assert!(!t.contains(w), "{rows:?} に「{w}」がある:\n{t}");
    }
}

#[test]
fn plane_curves() {
    for (row, words) in [
        ("y^(2)=x^(3)", &["特異点は 1 個: (0, 0)", "尖点", "階数 1", "y² = 0"][..]),
        ("y^(2)=x^(3)+x^(2)", &["1 個: (0, 0)", "節点", "正 1・負 1"]),
        ("x^(2)+y^(2)=0", &["1 個: (0, 0)", "孤立点", "正 2・負 0", "x² + y² = 0"]),
        ("xy=0", &["節点", "xy = 0"]),
        ("y^(2)=x^(4)", &["実の枝 2 本が接する点", "x⁴"]),
        ("y^(2)+x^(4)=0", &["孤立点", "階数 1"]),
        ("y^(2)=x^(5)", &["尖り", "x⁵"]),
        // 3 重点: x(x − √3y)(x + √3y)
        ("x^(3)-3xy^(2)=0", &["3 重点", "階数 0", "3 本（うち実の向き 3 本）", "x³ − 3xy² = 0"]),
        // x³ + xy² は、実の向きが 1 つだけ
        ("x^(3)+xy^(2)=0", &["3 重点", "3 本（うち実の向き 1 本）"]),
        ("x^(4)+y^(4)=0", &["4 重点", "孤立点"]),
        // 点をずらした尖点
        ("(x-1)^(2)=(y+2)^(3)", &["1 個: (1, −2)", "尖点", "(x − 1)² = 0"]),
        // 2 次の無理数の点
        ("(x^(2)-2)^(2)+y^(2)=0", &["2 個: (−√2, 0), (√2, 0)", "孤立点", "正 2・負 0"]),
        ("(x^(2)-1)(y^(2)-1)=0", &["4 個", "(−1, −1)", "(1, 1)", "節点"]),
        // 平方根で書けない点は、近似と書く
        ("y^(2)=(x^(3)-2)^(2)", &["近似で 1 個: (1.25992, 0)", "退化した特異点が無い"]),
    ] {
        has(&[row], words);
    }
    // なめらかな曲線には、何も書かない
    for row in ["x^(2)+y^(2)=1", "y=x^(2)", "xy=1", "y^(2)=x^(3)+1", "y^(2)=x^(3)-x"] {
        lacks(&[row], &["特異点"]);
    }
    // 型の取り違えが無い
    lacks(&["y^(2)=x^(3)"], &["節点", "孤立点"]);
    lacks(&["y^(2)=x^(3)+x^(2)"], &["尖点", "孤立点"]);
    lacks(&["y^(2)+x^(4)=0"], &["接する"]);
}

#[test]
fn not_isolated_points_are_not_counted() {
    for (row, place) in [("xy^(2)=0", "y = 0"), ("(x^(2)+y^(2)-1)^(2)=0", "x² + y² − 1 = 0"), ("y^(2)-2xy+x^(2)=0", "x − y = 0")] {
        has(&[row], &["孤立していません", place, "個数は言えません"]);
        lacks(&[row], &["1 個", "すべて）", "2 個"]);
    }
    // 複素数まで広げると孤立しないが、実の点は 1 つだけ
    has(&["(x^(2)+y^(2))^(2)=0"], &["1 個: (0, 0)", "4 重点"]);
    lacks(&["(x^(2)+y^(2))^(2)=0"], &["孤立していません"]);
    // 実の点が 1 つだけだが、平方の和の形でないので、そう言い切らない
    has(&["(x^(2)+xy+y^(2))^(2)=0"], &["決められません"]);
}

#[test]
fn surfaces() {
    has(&["x^(2)+y^(2)-z^(2)=0"], &["1 個: (0, 0, 0)", "円錐の先", "階数 3（正 2・負 1）", "x² + y² − z² = 0"]);
    has(&["x^(2)+y^(2)+z^(2)=0"], &["孤立点", "正 3・負 0"]);
    has(&["x^(2)+y^(2)=z^(3)"], &["階数 2", "A_2 型"]);
    has(&["x^(2)=y^(2)*z"], &["孤立していません", "x = 0", "y = 0"]);
    has(&["x*y*z=0"], &["孤立していません"]);
    // 4 つの円錐の先を持つ 3 次曲面 1/x+1/y+1/z+1/(1-x-y-z) … の代わりに、手で確かめやすい (x²−1)²+(y²−1)²=z²: (±1, ±1, 0)
    has(&["(x^(2)-1)^(2)+(y^(2)-1)^(2)=z^(2)"], &["特異点は", "円錐の先", "(1, 1, 0)"]);
    lacks(&["x^(2)+y^(2)+z^(2)=1"], &["特異点"]);
}

#[test]
fn complex_curves() {
    // 図は 4 次元が要る。4 次元なら、今までの図に文が付く
    let row = "z^(2)+w^(3)=0";
    assert!(Sheet::new(&["(z,w)∈ℂ^(2)", row]).read(1).is_err());
    let four = |row: &str| {
        let params = graph_core::eval::Params::new();
        let mut own = [row.to_string()];
        let _defs = graph_core::generic::install(&format!("(z,w)∈ℂ^(2)\n{row}"), &mut own, &params).unwrap();
        let space = graph_core::equation::Space::basic(4, [0, 1, 2], vec![0.0; 4]);
        graph_core::views::look(&own[0], &params, &space, [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], false, "").unwrap()
    };
    let notes = |row: &str| four(row).over.map_or(String::new(), |s| s.notes.join("\n"));
    assert!(notes(row).contains("複素数の特異点は 1 個: (0, 0)") && notes(row).contains("尖点"), "{}", notes(row));
    assert_eq!(notes("z^(2)+w^(2)=1"), "");
    // 絡み目の行も、4 次元では今までの図のまま、文だけ
    let look = four("z^(2)+w^(3)=0, abs(z)^(2)+abs(w)^(2)=1");
    assert!(!matches!(look.plot, Plot::Scene(_)) && look.over.is_some_and(|s| s.lines.is_empty() && s.notes.iter().any(|n| n.contains("三つ葉"))));
    has(&["⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(3)=0)⦄"], &["複素数の特異点は 1 個: (0, 0)", "尖点", "z² = 0"]);
    // z² + 1 = 0 の上の点: 実の点は無い
    has(&["⦃(z,w)∣((z,w)∈ℂ^(2))∧(w^(2)=(z^(2)+1)^(2))⦄"], &["2 個: (−i, 0), (i, 0)", "節点"]);
    lacks(&["⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(2)=1)⦄"], &["特異点は"]);
}

/// 定義の式のまま書いた集合・名前だけの f, f_x・Sing(f) が、同じ点になる
#[test]
fn definitions_give_the_same_points() {
    let f = "f(x,y)=y^(2)-x^(3)";
    for row in [
        "⦃(x,y)∣f(x,y)=0, f_(x)(x,y)=0, f_(y)(x,y)=0⦄",
        "⦃(x,y)∣f=0, f_(x)=0, f_(y)=0⦄",
        "⦃(x,y)∣f=0∧f_(x)=0∧f_(y)=0⦄",
        "⦃(x,y)∣(f_(y)=0)∧(f=0)∧(f_(x)=0)⦄",
        "⦃(x,y)∣f(x,y)=0, @grad f(x,y)=0⦄",
        "⦃(x,y)∣f(x,y)=0, @grad f(x,y)=(0,0)⦄",
        "⦃(x,y)∣f= @diff(x) f = @diff(y) f =0⦄",
        "{Sing} (f)",
        "{Sing} (f(x,y))",
        "{Sing} (y^(2)-x^(3))",
        "{Sing} (y^(2)=x^(3))",
    ] {
        has(&[f, row], &["有限集合（1 個: (0, 0)）", "特異点は 1 個: (0, 0)", "尖点"]);
    }
    has(&[f, "f=0, f_(x)=0, f_(y)=0"], &["連立方程式の点", "特異点は 1 個: (0, 0)"]);
    // 名前・文字の違う関数
    has(&["g(x,y)=(x-1)*(y-2)", "⦃(x,y)∣g=0, g_(x)=0, g_(y)=0⦄"], &["1 個: (1, 2)", "節点"]);
    has(&["h(x,y,z)=x^(2)+y^(2)-z^(2)", "⦃(x,y,z)∣h=0, h_(x)=0, h_(y)=0, h_(z)=0⦄"], &["1 個: (0, 0, 0)", "円錐の先"]);
    has(&["f(z,w)=z^(2)+w^(3)", "⦃(z,w)∣((z,w)∈ℂ^(2))∧(f=0, f_(z)=0, f_(w)=0)⦄"], &["有限集合（1 個: (0, 0)）", "尖点"]);
    // 特異点が無い・孤立していない
    has(&["{Sing} (x^(2)+y^(2)-1)"], &["空集合", "特異点は無い"]);
    has(&["f(x,y)=xy^(2)", "⦃(x,y)∣f=0, f_(x)=0, f_(y)=0⦄"], &["孤立していません", "y = 0"]);
}

#[test]
fn statements_about_the_singular_set() {
    let f = "f(x,y)=y^(2)-x^(3)";
    let g = "g(x,y)=y^(2)-x^(2)*(x+1)";
    for (rows, truth) in [
        (vec![f, "{Sing} (f)=⦃(0,0)⦄"], true),
        (vec![f, "{Sing} (f)=((0,0))"], true),
        (vec![f, "{Sing} (f)=⦃(1,0)⦄"], false),
        (vec![f, "(0,0)∈{Sing} (f)"], true),
        (vec![f, "(1,1)∈{Sing} (f)"], false),
        (vec![g, "⦃(x,y)∣g=0, g_(x)=0, g_(y)=0⦄=⦃(0,0)⦄"], true),
        (vec![g, "⦃(x,y)∣g=0, g_(x)=0, g_(y)=0⦄=⦃(-1,0)⦄"], false),
        (vec!["{Sing} (x^(2)+y^(2)-1)=∅"], true),
        (vec!["{Sing} (x^(2)+y^(2))=∅"], false),
        (vec![f, "S=⦃(x,y)∣f=0, f_(x)=0, f_(y)=0⦄", "(0,0)∈S"], true),
        (vec![f, "S={Sing} (f)", "(1,1)∈S"], false),
    ] {
        let t = last(&rows);
        assert!(t.starts_with(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{rows:?}: {t}");
    }
}

/// 同じ形の行を、正しい主張と間違った主張の対で
#[test]
fn right_and_wrong_claims() {
    let f = "f(x,s)=sx^(2)+2x+1";
    let q = "q(x,a)=x^(3)+ax+2";
    let h = "h(x,y,z)=x^(2)+y^(2)-z^(2)";
    let c = "f(z,w)=z^(2)+w^(3)";
    let ch = "⦃(z,w)∣((z,w)∈ℂ^(2))∧(f=0,f_(z)=0,f_(w)=0)⦄";
    let sh = "⦃(x,y,z)∣h=0,h_(x)=0,h_(y)=0,h_(z)=0⦄";
    for (def, right, wrong) in [
        (f, "{disc}_(x)(f)=4-4s".to_string(), "{disc}_(x)(f)=4+4s".to_string()),
        (f, "⦃s∣{disc}_(x)(f)=0⦄=⦃1⦄".into(), "⦃s∣{disc}_(x)(f)=0⦄=⦃0,1⦄".into()),
        (f, "⦃s∣@resultant(f;f_(x);x)=0⦄=⦃0,1⦄".into(), "⦃s∣@resultant(f;f_(x);x)=0⦄=⦃1⦄".into()),
        (q, "{disc}_(x)(q)=-4a^(3)-108".into(), "{disc}_(x)(q)=4a^(3)+108".into()),
        (h, format!("(0,0,0)∈{sh}"), format!("(1,0,1)∈{sh}")),
        (h, "{Sing} ((x^(2)-1)^(2)+y^(2))=⦃(1,0),(-1,0)⦄".into(), "{Sing} ((x^(2)-1)^(2)+y^(2))=⦃(1,0)⦄".into()),
        ("g(x,y)=x^(2)-y^(2)", "⦃(x,y)∣g=0,g_(x)=0,g_(y)=0⦄⊆⦃(x,y)∣x=0⦄".into(), "⦃(x,y)∣g=0,g_(x)=0,g_(y)=0⦄=∅".into()),
        (c, format!("(0,0)∈{ch}"), format!("(1,0)∈{ch}")),
    ] {
        let (r, w) = (last(&[def, &right]), last(&[def, &wrong]));
        assert!(r.starts_with("成り立つ（真）"), "{right}: {r}");
        assert!(w.starts_with("成り立たない（偽）"), "{wrong}: {w}");
    }
}

/// 2D 表示で等式が 3 本以上の行は、今までは「等式は 2 本まで」の誤り。解いた点か、少ない等式の図に
#[test]
fn many_equations_in_the_plane_are_drawn() {
    let f = "f(x,y)=(x^(2)-1)*(y-2)";
    for row in ["⦃(x,y)∣f=0,f_(x)=0,f_(y)=0⦄", "S=⦃(x,y)∣f=0,f_(x)=0,f_(y)=0⦄", "f=0,f_(x)=0,f_(y)=0"] {
        let s = Sheet::new(&[f, row]).scene(1);
        let mut at = points(&s.points[0]);
        at.sort_by(|a, b| a[0].total_cmp(&b[0]));
        assert_eq!(at, [[-1.0, 2.0, 0.0], [1.0, 2.0, 0.0]], "{row}");
    }
    has(&[f, "S=⦃(x,y)∣f=0,f_(x)=0,f_(y)=0⦄"], &["S の定義（有限集合（2 個: (−1, 2), (1, 2)）"]);
    // 特異点の式でない連立・解の無い連立
    has(&["x^(2)+y^(2)=25,x*y=12,x-y=1"], &["連立方程式の点（2 個: (−3, −4), (4, 3)）"]);
    has(&["⦃(x,y)∣x+y=1,x-y=1,x*y=1⦄"], &["空集合"]);
    // 無限個なら、少ない等式の曲線
    let l = Sheet::new(&["⦃(x,y)∣x*y^(2)=0,y^(2)=0,2x*y=0⦄"]).read(0).unwrap();
    assert!(!matches!(l.plot, Plot::Scene(_)) && l.over.is_some_and(|s| s.notes[0].contains("孤立していません: y = 0")));
}

/// 関数を渡す定義の中の、名前だけの関数は、今までの道のまま
#[test]
fn functions_passed_by_name_are_untouched() {
    let rows = ["P(x,y)=-y", "Q(x,y)=x", "K(P,Q)(x,y)= @diff(x) Q - @diff(y) P", "K(P,Q)(0,0)"];
    let s = Sheet::new(&rows);
    assert!(told(&s, 2).contains("K(P, Q)(x, y) の定義"));
    assert!(s.read(3).is_ok());
    // 余微分 δf と f の等式・連立の中の恒等式・ほかの機能の行の「使った名前」も、前のまま
    lacks(&["f(x,y,z)=x^(2)y+z^(3)", "{delta} f=f"], &["陰関数"]);
    has(&["y=x, x+0=x, 2x=1"], &["恒等式: x+0 = x"]);
    let used = Sheet::new(&["f(s)=s-s^3", "u_(t)=a u_(xx)+f(u),u(x,0)=0.5"]).param("a", 0.1).read(1).unwrap().used;
    assert_eq!(used, ["f"]);
    // 段を重ねた関数のグラフの、使った名前
    let used = Sheet::new(&["F_0(x)=((1)/(1+x^(2)))", "F_(n+1)(x)=((F_(n)(x-1)+F_(n)(x+1))/(2))", "y=F_7(x)"]).read(2).unwrap().used;
    assert!(["F", "F0"].iter().all(|n| used.iter().any(|u| u == n)), "{used:?}");
    // 名前だけの f の等式は読める
    has(&["f(x,y)=y^(2)-x^(3)", "f=0"], &["陰関数", "尖点"]);
}

/// 式に開いた関数を直したら、行が計算し直されるように、使った名前に数える
#[test]
fn opened_functions_are_used() {
    let s = Sheet::new(&["f(x,y)=y^(2)-x^(3)", "S=⦃(x,y)∣f=0, f_(x)=0, f_(y)=0⦄", "(0,0)∈S"]);
    for k in [1, 2] {
        assert!(s.read(k).unwrap().used.iter().any(|n| n == "f"), "{k}");
    }
}

#[test]
fn families_of_polynomials() {
    let meet = "根が重なる s（判別式 = 0、先頭の係数 ≠ 0）: s = 1（重なる根 x = −1）";
    let gone = "根が無限遠へ行く s（先頭の係数 = 0）: s = 0（次数が 2 から 1 に下がり、根が 1 個無限遠へ行く）";
    for rows in [
        vec!["{disc}_(x)(sx^(2)+2x+1)"],
        vec!["{disc}_(x)(sx^(2)+2x+1)=0"],
        vec!["f(x,s)=sx^(2)+2x+1", "{disc}_(x)(f)"],
        vec!["f(x,s)=sx^(2)+2x+1", "{disc}_(x)(f(x,s))=0"],
    ] {
        has(&rows, &[meet, gone]);
    }
    // 終結式の定義は、両方の s で 0
    for rows in [
        vec!["@resultant(sx^(2)+2x+1;2sx+2;x)"],
        vec!["f(x,s)=sx^(2)+2x+1", "@resultant(f;f_(x);x)"],
        vec!["f(x,s)=sx^(2)+2x+1", "@resultant(f;f_(x);x) =0"],
        vec!["f(x)=sx^(2)+2x+1", "@resultant(f;f')"],
    ] {
        has(&rows, &[meet, gone, "±（先頭の係数）×（判別式）"]);
    }
    has(&["f(x,s)=sx^(2)+2x+1", "⦃s∣{disc}_(x)(f)=0⦄"], &["有限集合（1 個: 1）"]);
    has(&["f(x,s)=sx^(2)+2x+1", "⦃s∣@resultant(f;f_(x);x)=0⦄"], &["有限集合（2 個: 0, 1）"]);
    // 先頭の係数がいつも 0 でない族
    has(&["{disc}_(x)(x^(2)+sx+1)"], &["s = −2（重なる根 x = 1）、s = 2（重なる根 x = −1）", "無限遠へ行きません"]);
    // x⁴ + sx² + 1: s = 2 で重なるのは x = ±i、s = −2 では ±1
    has(&["{disc}_(x)(x^(4)+sx^(2)+1)=0"], &["s = −2（重なる根 x = −1, 1）", "s = 2（重なるのは、実数でない x）"]);
    // 3 次: 判別式 108s² − 27s³… = s·27(4 − s)
    has(&["{disc}_(x)(sx^(3)-3x+1)"], &["s = 4（重なる根 x = 1/2）", "s = 0（次数が 3 から 1 に下がり、根が 2 個無限遠へ行く）"]);
    // s = 0 で、根が 1 つ無限遠へ行き、残りの (x − 1)² も重なる
    has(&["{disc}_(x)(sx^(3)+(x-1)^(2))"], &["s = 0（次数が 3 から 2 に下がり、根が 1 個無限遠へ行く。残りの根も重なる）"]);
    // 無理数の s
    has(&["{disc}_(x)((s^(2)-2)*x^(2)+x+1)"], &["s = −3/2", "s = 3/2", "s = −√2", "s = √2"]);
    // 文字が 2 つなら、族とは読まない
    lacks(&["{disc}_(x)(x^(2)+ax+b)"], &["根が重なる"]);
    // s がスライダーでも、同じ文
    let s = |v: f64| told(&Sheet::new(&["{disc}_(x)(sx^(2)+2x+1)=0"]).param("s", v), 0);
    assert!(s(1.0).contains(meet) && s(3.0).contains(gone) && s(1.0).starts_with("成り立つ（真）") && s(3.0).starts_with("成り立たない"));
}

/// 3D 表示の 2 文字の式は、平面の曲線として見たことを書く
#[test]
fn plane_curves_in_space() {
    let mut s = Sheet::new(&["y^(2)=x^(3)"]);
    s.flat = false;
    let t = told(&s, 0);
    assert!(t.contains("(x, y) 平面の曲線として見ると、特異点は 1 個: (0, 0)"), "{t}");
    assert!(s.over(0).points.is_empty());
}

/// 並べた行 f = 0 と f = ε
#[test]
fn smoothings() {
    let say = |center: &str, row: &str, e: f64, solid: bool| {
        let mut s = Sheet::new(&[center, row]).param("varepsilon", e);
        s.flat = !solid;
        let t = told(&s, 1);
        let over = s.over(1);
        (t, over)
    };
    let circle = ("x^(2)+y^(2)=0", "x^(2)+y^(2)={varepsilon}");
    // 2π√(1/4) = π
    let (t, _) = say(circle.0, circle.1, 0.25, false);
    assert!(t.contains("孤立点") && t.contains("今の輪の長さは ≈3.14159") && t.contains("消える輪は 1 本"), "{t}");
    let (t, _) = say(circle.0, circle.1, -0.25, false);
    assert!(t.contains("この点の近くに実の点は無い") && !t.contains("長さは"), "{t}");
    let (t, _) = say(circle.0, circle.1, 0.0, false);
    assert!(t.contains("輪の長さ 0"), "{t}");
    // 尖点は、つながり方が変わらない。複素数の輪は 2 本
    for e in [0.5, -0.5] {
        let (t, _) = say("y^(2)=x^(3)", "y^(2)=x^(3)+{varepsilon}", e, false);
        assert!(t.contains("尖りが丸まって") && t.contains("消える輪は 2 本"), "{t}");
    }
    let (t, _) = say("xy=0", "xy={varepsilon}", 0.5, false);
    assert!(t.contains("つながる相手が替わる"), "{t}");
    // 円錐: 首の輪の長さ 2π·(1/2)
    let cone = ("x^(2)+y^(2)-z^(2)=0", "x^(2)+y^(2)-z^(2)={varepsilon}");
    let (t, over) = say(cone.0, cone.1, 0.25, true);
    assert!(t.contains("首の輪の長さは ≈3.14159") && !t.contains("近似）"), "{t}");
    let ring = over.lines.iter().find(|l| l.name == "消える輪").expect("首の輪の線");
    assert!(points(ring).iter().all(|p| (p[0].hypot(p[1]) - 0.5).abs() < 1e-9 && p[2].abs() < 1e-9));
    let (t, over) = say(cone.0, cone.1, -0.25, true);
    assert!(t.contains("今は 2 枚で、その間の最小の距離は ≈1") && over.lines.is_empty(), "{t}");
    // 楕円の首: x² + 4y² = z² + 1 は 4E(3/4)
    let (t, _) = say("x^(2)+4y^(2)-z^(2)=0", "x^(2)+4y^(2)-z^(2)={varepsilon}", 1.0, true);
    assert!(t.contains("≈4.84422"), "{t}");
    // 定数のずれでない行・特異点の無い行には、付かない
    lacks(&["x^(2)+y^(2)=0", "x^(2)+2y^(2)=1"], &["ほどけ"]);
    lacks(&["x^(2)+y^(2)=1", "x^(2)+y^(2)=4"], &["ほどけ"]);
}

/// スライダーを動かしても、行の数が変わらない
#[test]
fn the_number_of_lines_does_not_change() {
    let count = |rows: &[&str], name: &str, v: f64| told(&Sheet::new(rows).param(name, v), rows.len() - 1).lines().count();
    for (rows, name) in [
        (&["x^(2)+y^(2)=0", "x^(2)+y^(2)={varepsilon}"][..], "varepsilon"),
        (&["y^(2)=x^(2)*(x-1)", "y^(2)=x^(2)*(x-1)+a"], "a"),
        (&["x^(2)+y^(2)={varepsilon}"], "varepsilon"),
        (&["y^(2)=x^(3)+a*x^(2)"], "a"),
        (&["{Sing} (y^(2)-x^(3)-a*x^(2))"], "a"),
        (&["{Sing} (y^(2)-x^(3)-a)"], "a"),
        (&["⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(2)=0, abs(z)^(2)+abs(w)^(2)=a)⦄"], "a"),
        (&["{disc}_(x)(a*x^(2)+2x+1)"], "a"),
    ] {
        let n = count(rows, name, 0.7);
        for v in [-1.0, -0.3, 0.0, 0.01, 1.0, 2.5] {
            assert_eq!(count(rows, name, v), n, "{rows:?} {name}={v}: {}", told(&Sheet::new(rows).param(name, v), rows.len() - 1));
        }
    }
}

fn link(row: &str, solid: bool) -> (String, graph_core::scene::Scene) {
    let mut s = Sheet::new(&["(z,w)∈ℂ^(2)", row]);
    s.flat = !solid;
    (told(&s, 1), s.scene(1))
}

#[test]
fn links_of_singularities() {
    let ball = "abs(z)^(2)+ abs(w)^(2)=1";
    for (f, n, words) in [
        ("z^(2)+w^(3)=0", 1, &["gcd(2, 3) = 1 と同じ", "三つ葉", "成分が 1 本なので"][..]),
        ("z^(2)+w^(2)=0", 2, &["gcd(2, 2) = 2 と同じ", "絡み数: 1（"]),
        ("z^(3)=w^(3)", 3, &["どの 2 本の間も 1"]),
        ("z^(4)+w^(6)=0", 2, &["gcd(4, 6) = 2 と同じ", "絡み数: 6（"]),
        ("z^(2)=w^(5)", 1, &["(2, 5) 型のトーラス結び目"]),
        ("z^(5)+w=0", 1, &["ほどける輪"]),
        ("w=z^(2)", 1, &["ほどける輪"]),
        ("z*w=0", 2, &["絡み数: 1（"]),
        // 接する 2 本: 交わりの重なり 2
        ("w*(w-z^(2))=0", 2, &["絡み数: 2（"]),
        // 重なった成分は 1 本
        ("z^(2)*w=0", 2, &["絡み数: 1（"]),
    ] {
        let (t, s) = link(&format!("{f}, {ball}"), true);
        assert!(t.contains(&format!("成分の数: {n} 本")), "{f}: {t}");
        assert_eq!(s.lines.len(), n, "{f}");
        words.iter().for_each(|w| assert!(t.contains(w), "{f} に「{w}」が無い: {t}"));
        // 輪は閉じている
        for l in &s.lines {
            let p = points(l);
            assert_eq!(p[0], p[p.len() - 1]);
        }
    }
    // 三つ葉でないものを三つ葉と言わない
    assert!(!link(&format!("z^(2)=w^(5), {ball}"), true).0.contains("三つ葉"));
    // 書く順・半径・球面の書き方・集合の形
    for row in [
        "abs(z)^(2)+abs(w)^(2)=4, z^(2)+w^(3)=0",
        "z^(2)=-w^(3), abs(w)^(2)=1/100-abs(z)^(2)",
    ] {
        assert!(link(row, true).0.contains("三つ葉"), "{row}");
    }
    for rows in [
        vec!["⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(3)=0, abs(z)^(2)+abs(w)^(2)=1)⦄"],
        vec!["⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(3)=0)⦄ ∩ ⦃(z,w)∣((z,w)∈ℂ^(2))∧(abs(z)^(2)+abs(w)^(2)=1)⦄"],
        vec!["V=⦃(z,w)∣((z,w)∈ℂ^(2))∧(z^(2)+w^(3)=0)⦄", "S=⦃(z,w)∣((z,w)∈ℂ^(2))∧(abs(z)^(2)+abs(w)^(2)=1)⦄", "V∩S"],
        vec!["z,w∈ℂ", "z^(2)+w^(3)=0, abs(z)^(2)+abs(w)^(2)=1"],
    ] {
        has(&rows, &["成分の数: 1 本", "三つ葉"]);
    }
    // w² = z²(z + 1): 小さい球では節点の 2 本、大きい球では 1 本
    assert!(link("w^(2)=z^(2)*(z+1), abs(z)^(2)+abs(w)^(2)=0.1", true).0.contains("成分の数: 2 本"));
    let (t, _) = link("w^(2)=z^(2)*(z+1), abs(z)^(2)+abs(w)^(2)=9", true);
    assert!(t.contains("成分の数: 1 本") && t.contains("見落として"), "{t}");
    // 円柱 |z|² = 1 は球面ではない（4 次元が要る、今までの誤り）
    assert!(Sheet::new(&["(z,w)∈ℂ^(2)", "z^(2)+w^(3)=0, abs(z)^(2)=1"]).read(1).is_err());
}
