//! 集合の包含と等しさ（文書 26 の SN12）: 数直線の集合は端の開閉まで正確に、点と整数・有理数の所属は所属の判定（SN6）で確かめる。
//! 行の全体が「集合 = 集合」なら、2 つの包含で確かめる主張として読む。答えは手計算

#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::{compile_with, Space};
use graph_core::eval::Params;
use graph_core::expand::{install, kind_label, notes, Defs};
use num_complex::Complex64;

/// 種類の文（注記つき）か、誤り
fn read(src: &str, defs: &str, sliders: &[(&str, f64)]) -> Result<String, String> {
    graph_core::mesh::set_fixed_timing(true);
    let params: Params = sliders.iter().map(|(n, v)| (n.to_string(), Complex64::new(*v, 0.0))).collect();
    let _d = install(Defs::parse(defs, &params));
    compile_with(src, &params, &Space::standard()).map(|p| {
        let mut k = kind_label().unwrap_or_else(|| p.kind_label());
        notes().iter().for_each(|n| k.push_str(&format!("（{n}）")));
        k
    })
}

const TRUE: &str = "成り立つ（真）";
const FALSE: &str = "成り立たない（偽）";
const NUMERIC: &str = "成り立つ（真）（端は数値で確かめました）";
const SEEN: &str = "成り立つ（真）（端は数値で確かめました）";
/// 等間隔の点は、見えている範囲でなく全部で（文書 34 の NS3）
const WHOLE: &str = "成り立つ（真）（どちらも等間隔の点（間 1））";

fn exactly(rows: &[(&str, &str)]) {
    let wrong: Vec<String> = rows
        .iter()
        .filter_map(|(src, want)| match read(src, "", &[]) {
            Ok(k) if k == *want => None,
            r => Some(format!("{src}: {r:?}（期待: {want}）")),
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// 偽で、文に反例 `want` が出る
fn refuted(rows: &[(&str, &str)]) {
    let wrong: Vec<String> = rows
        .iter()
        .filter_map(|(src, want)| match read(src, "", &[]) {
            Ok(k) if k.starts_with(FALSE) && k.contains(want) => None,
            r => Some(format!("{src}: {r:?}（期待: 偽・{want}）")),
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// 節の表
#[test]
fn table_true() {
    exactly(&[
        ("⦃t^2∣t∈[-1,1]⦄=[0,1]", TRUE),
        ("⦃x∣x^2<4⦄=(-2,2)", TRUE),
        ("⦃0⦄∪(0,1)=[0,1)", TRUE),
        ("⦃x∣x^2=4⦄⊆ℤ", TRUE),
        ("⦃x∣x∈ℤ∧x^2≤2⦄=⦃-1,0,1⦄", TRUE),
        ("⦃2k∣k∈ℤ⦄⊆ℤ", TRUE),
        ("[0,1)⊆[0,1]", TRUE),
        ("∅⊆[0,1]", TRUE),
        ("⦃x∣cos(x)=0⦄⊆⦃x∣(sin(x))^2=1⦄", SEEN),
    ]);
}

#[test]
fn table_false() {
    refuted(&[
        ("(-2,2)=[-2,2]", "2 は右にあって左にありません"),
        ("⦃x∣x^2=2⦄⊆ℤ", "1.414"),
        ("ℤ⊆⦃2k∣k∈ℤ⦄", ": 1 は左にあって右にありません"),
    ]);
}

/// 名前 1 文字の左辺は定義のまま
#[test]
fn definitions_stay() {
    for (row, name) in [("A=⦃1,2⦄", "A"), ("A=[0,1]", "A"), ("A=⦃x∣x^2<4⦄", "A"), ("B_1=⦃x∣x>0⦄", "B_1"), ("ℕ=⦃0,1,2⦄", "ℕ"), ("ℝ=⦃x∣x≠0⦄", "ℝ")] {
        let k = read(row, row, &[]);
        assert!(!k.as_ref().is_ok_and(|k| k.contains("成り立")), "{name}: {k:?}");
    }
    // 定義した名前どうしの包含
    assert_eq!(read("A⊆B", "A=⦃1,2⦄\nB=⦃x∣x^2<5⦄", &[]).unwrap(), TRUE);
}

/// 曲線・方程式・ベクトルの等式の行は、主張にならない
#[test]
fn other_equations_stay() {
    for row in ["y=x^2", "(x,y)=(cos(t),sin(t))", "x^2+y^2=1", "[x,y]=[1,2]", "f(x)=[0,1]"] {
        let k = read(row, "", &[]);
        assert!(!k.as_ref().is_ok_and(|k| k.contains("左にあって") || k.contains("右にあって")), "{row}: {k:?}");
    }
    exactly(&[("[0,1]=[0,1]", TRUE)]);
}

/// 文字の名前を替えても同じ
#[test]
fn names_do_not_matter() {
    for v in ["t", "s", "k", "a", "y"] {
        assert_eq!(read(&format!("⦃{v}^2∣{v}∈[-1,2)⦄=[0,4)"), "", &[]).unwrap(), TRUE, "{v}");
        let k = read(&format!("⦃{v}^2∣{v}∈[-1,2)⦄=[0,4]"), "", &[]).unwrap();
        assert!(k.starts_with(FALSE) && k.contains("4 は右にあって"), "{v}: {k}");
    }
    // 同じ名前のスライダーがあっても同じ
    assert_eq!(read("⦃t^2∣t∈[-1,2)⦄=[0,4)", "", &[("t", 7.0)]).unwrap(), TRUE);
}

/// 左右を入れ替えた = は同じ答え。A ⊆ B かつ B ⊆ A なら、そのときだけ A = B
#[test]
fn equality_is_two_inclusions() {
    let pairs = [
        ("⦃x∣x^2<4⦄", "(-2,2)", true),
        ("(-2,2)", "[-2,2]", false),
        ("⦃t^2∣t∈[-1,1]⦄", "[0,1]", true),
        ("⦃x∣x∈ℤ∧x>0⦄", "ℕ∪∅", true),
        ("⦃x∣x∈ℤ∧x≥0⦄", "ℕ∪∅", false),
        ("⦃x∣0<x<1∨x=3⦄", "(0,1)∪⦃3⦄", true),
        ("⦃x∣x^2>0⦄", "(-∞,0)∪(0,∞)", true),
        ("ℤ∩[0,3]", "⦃0,1,2,3⦄", true),
        ("[0,2]∖⦃1⦄", "[0,1)∪(1,2]", true),
        ("[0,2]∖⦃1⦄", "[0,2]", false),
    ];
    let holds = |s: String| {
        let k = read(&s, "", &[]).unwrap_or_else(|e| panic!("{s}: {e}"));
        // 等間隔の点には、短い理由が付く
        let sure = k == TRUE || k.starts_with(&format!("{TRUE}（どちらも"));
        assert!(sure || k.starts_with(FALSE), "{s}: {k}");
        sure
    };
    for (a, b, same) in pairs {
        assert_eq!(holds(format!("{a}={b}")), same, "{a} = {b}");
        assert_eq!(holds(format!("{b}={a}")), same, "{b} = {a}");
        assert_eq!(holds(format!("{a}⊆{b}")) && holds(format!("{b}⊆{a}")), same, "{a} と {b}");
    }
}

/// 両辺に同じ集合を ∪ しても ⊆ は保たれる
#[test]
fn union_keeps_inclusion() {
    for c in ["⦃7⦄", "(3,5]", "ℤ", "⦃x∣x^2>9⦄", "∅"] {
        for (a, b) in [("[0,1)", "[0,1]"), ("⦃t^2∣t∈[0,1]⦄", "[0,2)"), ("⦃1,2⦄", "ℕ")] {
            let k = read(&format!("{a}∪{c}⊆{b}∪{c}"), "", &[]);
            assert_eq!(k.as_deref(), Ok(TRUE), "{a} ⊆ {b} に {c}");
        }
    }
}

/// 端が 1 点だけ違う・孤立した点が 1 つ多い・空集合どうし
#[test]
fn one_point_apart() {
    refuted(&[
        ("[0,1]⊆[0,1)", "1 は左にあって"),
        ("⦃x∣x^2≤4⦄=(-2,2]", "−2 は左にあって"),
        ("⦃x∣0≤x≤1∨x=3⦄=[0,1]", "3 は左にあって"),
        ("⦃t^2∣t∈(-1,1)⦄=[0,1]", "1 は右にあって"),
        ("⦃t^2∣t∈(0,1)⦄=[0,1)", "0 は右にあって"),
        ("[0,1]=⦃0⦄", "は左にあって"),
        ("∅=⦃0⦄", "0 は右にあって"),
        ("⦃x∣x≠0⦄=ℝ", "0 は右にあって"),
        ("⦃x∣x^2<4⦄⊆ℤ", "は左にあって"),
    ]);
    exactly(&[
        ("∅=∅", TRUE),
        ("⦃x∣x^2<0⦄=∅", TRUE),
        ("⦃x∣x^2<0⦄⊆⦃x∣x^2<-1⦄", TRUE),
        ("(1,1)∪∅=∅", TRUE),
    ]);
}

/// 端が √2 のような数なら、数値で確かめたと書く。離れていれば偽
#[test]
fn irrational_ends() {
    // 有理数の係数の 2 次の条件は、端を式のまま比べる（文書 34 の NS3）。次数の高いものは数値で
    exactly(&[("⦃x∣x^2≤2⦄=[-sqrt(2),sqrt(2)]", TRUE), ("⦃x∣x^2<2⦄⊆⦃x∣x^2≤2⦄", TRUE), ("⦃x∣x^4≤2⦄=[-2^(1/4),2^(1/4)]", NUMERIC)]);
    refuted(&[("⦃x∣x^2≤2⦄⊆⦃x∣x^2<2⦄", "1.414"), ("⦃x∣x^2≤2⦄=[-1.4142,1.4142]", "は左にあって")]);
}

/// 取られない端・解く範囲の外の点で、間違った「真」を出さない
#[test]
fn ends_not_taken_and_far_points() {
    exactly(&[
        ("⦃t/sqrt(1+t^2)∣t∈ℝ⦄=(-1,1)", TRUE),
        ("⦃e^t∣t∈ℝ⦄=(0,∞)", TRUE),
        ("⦃0,1⦄×⦃0,1⦄=⦃(0,0),(0,1),(1,0),(1,1)⦄", TRUE),
        ("⦃2k∣k∈ℤ⦄∪⦃2k+1∣k∈ℤ⦄=ℤ", WHOLE),
    ]);
    refuted(&[("⦃1⦄⊆⦃t/sqrt(1+t^2)∣t∈ℝ⦄", "1 は左にあって"), ("⦃t/sqrt(1+t^2)∣t∈ℝ⦄=[-1,1]", "1 は右にあって"), ("ℤ⊆⦃x∣x>-100⦄", "−100 は左にあって"), ("⦃1/n∣n∈ℕ⦄=(0,1]", "は右にあって")]);
    for row in ["⦃x∣x=10^(20)⦄=∅", "⦃x∣ln(x)=50⦄=∅", "⦃x∣ln(x)<50⦄=(0,∞)"] {
        let k = read(row, "", &[]);
        assert!(k.as_deref() != Ok(TRUE), "{row}: {k:?}");
    }
}

/// 有理数の所属は、小数の近さでなく式で
#[test]
fn rational_members() {
    exactly(&[
        ("⦃x∣4x^2=1⦄⊆ℚ", TRUE),
        ("⦃a/b∣a∈ℤ,b∈ℕ⦄⊆ℚ", TRUE),
        ("⦃n^2∣n∈ℕ⦄⊆ℕ", TRUE),
        ("⦃1/3,2/7⦄⊆ℚ", TRUE),
    ]);
    refuted(&[("⦃x∣x^2=2⦄⊆ℚ", "1.414"), ("⦃1,sqrt(2)⦄⊆ℚ", "1.414"), ("ℚ⊆⦃x∣x≠0⦄", "0 は左にあって")]);
    // 分母に限りの無い整数の探しは、見つからなくても「偽」「真」と言わない
    let k = read("⦃e⦄⊆⦃a+b*pi∣a∈ℤ,b∈ℕ⦄", "", &[]).unwrap();
    assert!(k.starts_with("真偽は決められません"), "{k}");
    // √2 が分数でないことは、式の種類から分かる
    refuted(&[("⦃sqrt(2)⦄⊆⦃a/b∣a∈ℤ,b∈ℕ⦄", "1.414")]);
    // 1・√2・√3 は、有理数の係数で 1 次独立
    refuted(&[("⦃sqrt(2)⦄⊆⦃a+b*sqrt(3)∣a∈ℤ,b∈ℕ⦄", "1.414")]);
}

/// スライダーを端に含む集合: 値を動かすと真偽が入れ替わる
#[test]
fn sliders_at_the_ends() {
    let row = "⦃t^2∣t∈[-1,a]⦄=[0,4]";
    for (a, want) in [(1.5, false), (2.0, true), (2.5, false)] {
        let k = read(row, "", &[("a", a)]).unwrap();
        assert_eq!(k == TRUE, want, "a = {a}: {k}");
        assert_eq!(k.starts_with(FALSE), !want, "a = {a}: {k}");
    }
    let k = read("(0,a)⊆(0,a]", "", &[("a", 0.7)]).unwrap();
    assert_eq!(k, TRUE);
}

/// 平面: 有限集合・像の点を調べに足す。式の族の和
#[test]
fn plane() {
    let disk = "⦃(x,y)∣x^2+y^2≤1⦄";
    for (src, want) in [
        (format!("⦃(cos(t),sin(t))∣t∈[0,2*pi]⦄⊆{disk}"), TRUE),
        (format!("⦃(a,b)∣a∈⦃0,1⦄,b∈⦃0,1⦄⦄⊆{disk}"), FALSE),
        (format!("⦃(2cos(t),sin(t))∣t∈[0,2*pi]⦄⊆{disk}"), FALSE),
        (format!("⦃(t,t^2)∣t∈[0,1]⦄⊆⦃(x,y)∣y=x^2⦄"), TRUE),
        (format!("⦃(x,y)∣y=x^2⦄⊆⦃(t,t^2)∣t∈[0,1]⦄"), FALSE),
        ("⦃(0,0),(1,1)⦄=⦃(1,1),(0,0)⦄".to_string(), TRUE),
        (format!("{disk}=⦃(x,y)∣x^2+y^2<1⦄"), FALSE),
    ] {
        let k = read(&src, "", &[]).unwrap_or_else(|e| panic!("{src}: {e}"));
        assert!(k.starts_with(want), "{src}: {k}");
        // 真は、文字を動かした文で全部の点を覆ったときだけ
        assert!(!want.starts_with(TRUE) || k == TRUE, "{src}: {k}");
    }
}

/// 式の族の和（2D 表示）: 直線 y = ax（1 ≤ a ≤ 2）の和は、2 つのくさび
#[test]
fn families() {
    let s = sets::Sets::new();
    let family = "⦃y=a*x∣a∈[1,2]⦄";
    let wedge = "⦃(x,y)∣(x≤y∧y≤2x)∨(2x≤y∧y≤x)⦄";
    for (row, want) in [
        (format!("{family}⊆⦃(x,y)∣x*y≥0⦄"), TRUE),
        (format!("⦃(x,y)∣x*y≥0⦄⊆{family}"), FALSE),
        (format!("{family}={wedge}"), TRUE),
        (format!("{wedge}={family}"), TRUE),
        (format!("⦃y=a*x∣a∈(1,2]⦄={wedge}"), FALSE),
    ] {
        let k = s.read(&row).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!(k.starts_with(want), "{row}: {k}");
    }
}

/// 主張の行は、使ったスライダーを数える（動かすと計算し直す）。定義の中のスライダーも
#[test]
fn sliders_are_noted() {
    let disk = "⦃(x,y)∣x^2+y^2≤r^2⦄";
    for (row, defs) in [
        (format!("{disk}⊆⦃(x,y)∣abs(x)+abs(y)≤2⦄"), String::new()),
        ("D⊆⦃(x,y)∣abs(x)+abs(y)≤2⦄".to_string(), format!("D={disk}")),
        ("E=[0,r]".replace("E", "⦃x∣0≤x≤r⦄"), String::new()),
        ("⦃(r*cos(t),r*sin(t))∣t∈[0,6]⦄⊆⦃(x,y)∣x^2+y^2≤2⦄".to_string(), String::new()),
    ] {
        read(&row, &defs, &[("r", 1.2)]).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!(graph_core::expand::used_params().iter().any(|p| p == "r"), "{row}");
    }
    let at = |r: f64| read(&format!("{disk}⊆⦃(x,y)∣abs(x)+abs(y)≤2⦄"), "", &[("r", r)]).unwrap();
    assert!(at(1.4).starts_with(TRUE) && at(1.5).starts_with(FALSE));
}

/// 新しく打った行（印 `line`）でも、波括弧の案内の誤りにならず、主張として読む
#[test]
fn typed_rows_are_claims() {
    for (row, want) in [("⦃0⦄=[0,0]", TRUE), ("⦃x∣(x∈ℤ)∧(x^(2)<=2)⦄=⦃-1,0,1⦄", TRUE), ("⦃1,2⦄=⦃2,1⦄", TRUE), ("[0,1]=⦃0⦄", FALSE)] {
        let k = sets::Sets::new().set("line=true").read(row);
        assert!(k.as_ref().is_ok_and(|k| k.starts_with(want)), "{row}: {k:?}");
    }
}

/// `A = B`: どちらも決めてある集合の名前なら、等しさの主張。片方が集合でなければ今までのまま
#[test]
fn two_names() {
    let defs = "A=⦃x∣0≤x<4⦄\nB=⦃p^2∣p∈(-2,2)⦄\nC=⦃x∣0≤x≤4⦄\nk=3";
    for (row, want) in [("A=B", TRUE), ("B=A", TRUE), ("A=C", FALSE), ("A=B=C", FALSE), ("A=A", TRUE)] {
        let got = read(row, defs, &[]).unwrap_or_else(|e| e);
        assert!(got.starts_with(want), "{row}: {got}");
    }
    assert!(read("A=k", defs, &[]).map_or(true, |k| !k.starts_with("成り立")));
}
