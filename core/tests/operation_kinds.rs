//! 自分で決めた演算の、くり返しの冪・組の台の名前・式から移る法則・反例（文書 43 の OP5・OP6）。答えは手で計算したもの
#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::Plot;
use graph_core::scene::Scene;
use sets::Sets;

/// `定義 ; 定義 ; 見る行`。`n=5` の形はスライダー、`:draw=graph` は ⚙
fn rows(text: &str) -> (Sets, String) {
    let mut parts: Vec<&str> = text.split(" ; ").collect();
    let row = parts.pop().unwrap().to_string();
    let mut c = Sets::new().set("line=true");
    for p in parts {
        c = match p.strip_prefix(':') {
            Some(set) => c.set(set),
            None => match p.split_once('=').and_then(|(n, v)| Some((n.trim(), v.trim().parse::<f64>().ok()?))) {
                Some((n, v)) if n.chars().all(char::is_alphanumeric) => c.slider(n, v),
                _ => c.def(p),
            },
        };
    }
    (c.def(&row), row)
}

#[track_caller]
fn kind(text: &str) -> String {
    let (c, row) = rows(text);
    c.read(&row).unwrap_or_else(|e| panic!("{text}: {e}"))
}

#[track_caller]
fn yes(text: &str) {
    let k = kind(text);
    assert!(k.contains("（真）"), "{text} は真のはず: {k}");
}

#[track_caller]
fn no(text: &str) {
    let k = kind(text);
    assert!(k.contains("（偽）"), "{text} は偽のはず: {k}");
}

#[track_caller]
fn error(text: &str, shown: &str) {
    let (c, row) = rows(text);
    let e = c.error(&row);
    assert!(e.contains(shown), "{text}: {e}");
}

/// 行の絵と注（行の上に重ねたものも）
#[track_caller]
fn scenes(text: &str) -> Vec<Scene> {
    let (c, row) = rows(text);
    let own = match c.plot(&row) {
        Ok(Plot::Scene(s)) => Some(*s),
        Ok(_) => None,
        Err(e) => panic!("{text}: {e}"),
    };
    own.into_iter().chain(c.over(&row)).collect()
}

fn notes(text: &str) -> Vec<String> {
    scenes(text).into_iter().flat_map(|s| s.notes).collect()
}

#[track_caller]
fn note(text: &str, part: &str) {
    let n = notes(text);
    assert!(n.iter().any(|n| n.contains(part)), "{text}: 「{part}」が無い: {n:#?}");
}

/// `good` の法則が ○、`bad` の法則が ×
#[track_caller]
fn laws(text: &str, head: &str, good: &[&str], bad: &[&str]) {
    let k = kind(text);
    let n = notes(text);
    assert!(k.starts_with(head), "{text}: {k}");
    for (mark, list) in [("○", good), ("×", bad)] {
        for g in list {
            assert!(n.iter().any(|n| n.starts_with(&format!("{mark} {g}"))), "{text}: {mark} {g} のはず: {n:#?}");
        }
    }
}

const NEAR: &str = "x⋆y=x+y+xy";

/// $a^{\star n}$ は、左から順に掛けた値
#[test]
fn powers_repeat_the_operation() {
    yes(&format!("{NEAR} ; 2^(⋆3)=26"));
    no(&format!("{NEAR} ; 2^(⋆3)=8"));
    yes("x⋆y=((x+y)/(2)) ; 3^(⋆2)=3");
    no("x⋆y=((x+y)/(2)) ; 3^(⋆2)=9");
    // 定義のとおりの行と同じ
    yes(&format!("{NEAR} ; 2^(⋆4)=((2⋆2)⋆2)⋆2"));
    yes(&format!("{NEAR} ; 2^(⋆1)=2"));
    // x − 2y: (1⋆1)⋆1 = −1 − 2 = −3、1⋆(1⋆1) = 1 + 2 = 3
    yes("x⋆y=x-2y ; 1^(⋆3)=-3");
    no("x⋆y=x-2y ; 1^(⋆3)=3");
    note("x⋆y=x-2y ; 1^(⋆3)=-3", "結合でないので、左から");
    // どの記号でも
    yes("x⊕y=x+y+1 ; 3^(⊕2)=7");
    yes("x {op} y=x+2y ; 3^({op}2)=9");
    yes("x⋆y=mod(x y,7) ; 3^(⋆6)=1");
    // 値の式の中・文字の底
    yes(&format!("{NEAR} ; 2^(⋆2)+1=9"));
    yes(&format!("{NEAR} ; @forall(a) a^(⋆2)=a^(2)+2a"));
    no(&format!("{NEAR} ; @forall(a) a^(⋆2)=a^(2)"));
}

/// $n=0$ は単位元、負の $n$ は逆元があるときだけ
#[test]
fn powers_with_zero_and_negative_exponents() {
    yes(&format!("{NEAR} ; 2^(⋆0)=0"));
    no(&format!("{NEAR} ; 2^(⋆0)=1"));
    yes(&format!("{NEAR} ; 2^(⋆(-1))=-2/3"));
    yes(&format!("{NEAR} ; 2^(⋆-1)=-2/3"));
    yes(&format!("{NEAR} ; 2^(⋆(-2))⋆2^(⋆2)=0"));
    error(&format!("{NEAR} ; (-1)^(⋆(-1))=3"), "逆元");
    error("x⋆y=x-2y ; 3^(⋆0)=0", "単位元");
    error("x⋆y=x-2y ; 3^(⋆(-1))=0", "単位元");
    error(&format!("{NEAR} ; 2^(⋆(1/2))=3"), "整数");
}

/// 台を付けた演算・有限の台・スライダーの $n$
#[test]
fn powers_on_a_carrier() {
    let g = "G=⦃0,1,2,3⦄ ; x⋆_(G)y=mod(x+y,4)";
    yes(&format!("{g} ; 3^(⋆_(G)2)=2"));
    yes(&format!("{g} ; 3^(⋆2)=2"));
    yes(&format!("{g} ; 3^(⋆_(G)(-1))=1"));
    no(&format!("{g} ; 3^(⋆_(G)(-1))=3"));
    yes(&format!("{g} ; 3^(⋆_(G)0)=0"));
    let two = "x⋆_(G)y=x+y ; x⋆_(H)y=x y";
    yes(&format!("{two} ; 3^(⋆_(G)2)+3^(⋆_(H)2)=15"));
    error(&format!("{two} ; 3^(⋆2)=6"), "G・H");
    // 組の行の台で
    yes("x⋆y=mod(x y,5) ; M=(⦃1,2,3,4⦄,⋆) ; 2^(⋆(-1))=3");
    yes(&format!("n=3 ; {NEAR} ; 2^(⋆n)=26"));
    yes(&format!("k=-1 ; {NEAR} ; 2^(⋆k)=-2/3"));
    let (c, row) = rows(&format!("n=3 ; {NEAR} ; 2^(⋆n)=26"));
    assert!(c.used_sliders(&row).unwrap().contains(&"n".to_string()), "n を使ったと数える");
    assert!(c.used(&row).unwrap().contains(&"⋆".to_string()), "⋆ の行を使ったと数える: {:?}", c.used(&row));
}

/// 点・集合・行列の冪
#[test]
fn powers_of_other_things() {
    let p = "(a,b)⋆(c,d)=(ac,ad+b)";
    yes(&format!("{p} ; (2,1)^(⋆2)=(4,3)"));
    no(&format!("{p} ; (2,1)^(⋆2)=(4,1)"));
    yes(&format!("{p} ; (2,1)^(⋆(-1))=(1/2,-1/2)"));
    yes(&format!("{p} ; u=(2,1) ; u^(⋆3)=(8,7)"));
    let s = "A⋆B=(A∪B)∖(A∩B)";
    yes(&format!("{s} ; ⦃1,2⦄^(⋆3)=⦃1,2⦄"));
    no(&format!("{s} ; ⦃1,2⦄^(⋆2)=⦃1,2⦄"));
    let m = "A⋆B=AB+BA ; P=⟦1,1;0,1⟧";
    yes(&format!("{m} ; P^(⋆2)=⟦2,4;0,2⟧"));
}

/// 決まりの行の無い記号
#[test]
fn undeclared_signs_are_named() {
    error("2⋄3", "⋄ の決まりの行 x ⋄ y = … がありません");
    error("2⊘3=1", "⊘ の決まりの行 x ⊘ y = … がありません");
    error("2^(⋆3)", "⋆ の決まりの行 x ⋆ y = … がありません");
    yes("x⋄y=x+2y ; 2⋄3=8");
}

/// 組の台の名前 $S=\mathbb R\times\mathbb R$
#[test]
fn a_named_set_of_pairs_is_a_carrier() {
    let affine = "(a,b)⋆(c,d)=(ac,ad+b)";
    for s in ["ℝ×ℝ", "ℝ^(2)"] {
        laws(&format!("{affine} ; S={s} ; M=(S,⋆)"), "構造 M（元は無限個", &["閉じている", "結合", "単位元 (1, 0)"], &["逆元", "交換"]);
    }
    laws(&format!("{affine} ; T=(ℝ∖⦃0⦄)×ℝ ; M=(T,⋆)"), "群 M（元は無限個", &["結合", "逆元"], &["交換"]);
    laws("(a,b)⋆(c,d)=(a+c,b-d) ; S=ℝ×ℝ ; M=(S,⋆)", "構造 M", &["閉じている"], &["結合"]);
}

/// $x^y$ の反例
#[test]
fn counterexamples_with_small_integers() {
    laws("x⋆y=x^(y) ; M=((0,∞),⋆)", "構造 M", &["閉じている"], &["結合", "交換"]);
    laws("x⋆y=x^(2y) ; M=((0,∞),⋆)", "構造 M", &[], &["結合", "交換"]);
    laws("x⋆y=x*exp(y) ; M=(ℝ,⋆)", "構造 M", &[], &["結合", "交換"]);
    // 見つからないだけなら、偽と言わない。x^{ln y} = e^{ln x ln y} は、ln で掛け算に移る（1 には逆元が無い）
    laws("x⋆y=x^(ln(y)) ; M=((0,∞),⋆)", "構造 M", &["結合", "交換", "単位元 e"], &[]);
}

/// $\varphi^{-1}(\varphi(x)+\varphi(y))$ の形なら、足し算の法則が移る
#[test]
fn laws_carried_over_by_an_injective_map() {
    laws("x⋆y= surd(x^(3)+y^(3),3) ; M=(ℝ,⋆)", "可換群 M", &["結合", "交換", "単位元 0", "逆元"], &[]);
    note("x⋆y= surd(x^(3)+y^(3),3) ; M=(ℝ,⋆)", "φ(x ⋆ y) = φ(x) + φ(y)");
    laws("x⋆y= surd(x^(5)+y^(5),5) ; M=(ℝ,⋆)", "可換群 M", &["結合", "単位元 0", "逆元 a⁻¹ = −a（"], &[]);
    laws("x⋆y= surd(x^(3)+y^(3)+1,3) ; M=(ℝ,⋆)", "可換群 M", &["結合", "単位元 −1"], &[]);
    laws("x⋆y= sqrt(x^(2)+y^(2)) ; M=([0,∞),⋆)", "構造 M", &["結合", "交換", "単位元 0"], &["逆元"]);
    // φ が 1 対 1 でない台・φ がそろっていない式では、移らない: √(x²+y²) は ℝ で単位元が無い
    laws("x⋆y= sqrt(x^(2)+y^(2)) ; M=(ℝ,⋆)", "構造 M", &["交換"], &["単位元"]);
    laws("x⋆y= surd(x^(3)+2y^(3),3) ; M=(ℝ,⋆)", "構造 M", &[], &["結合", "交換"]);
    laws("x⋆y= surd(x^(3)-y^(3),3) ; M=(ℝ,⋆)", "構造 M", &[], &["結合", "交換"]);
}

/// 絵の線の層の名前
fn lines(text: &str) -> Vec<String> {
    scenes(text).into_iter().flat_map(|s| s.lines).map(|l| l.name).filter(|n| !n.is_empty()).collect()
}

/// 層の点（切れ目を除く）
fn layer(text: &str, name: &str) -> Vec<[f64; 3]> {
    let l = scenes(text).into_iter().flat_map(|s| s.lines).find(|l| l.name.contains(name)).unwrap_or_else(|| panic!("{text}: {name} が無い"));
    l.points.chunks_exact(3).map(|p| [p[0], p[1], p[2]]).filter(|p| p[0].is_finite()).collect()
}

/// 図: 等高線・折り返しの線・単位元の線・打ち消し合う曲線
#[test]
fn the_picture_shows_the_mirror_the_unit_and_inverses() {
    let m = format!("{NEAR} ; M=(ℝ,⋆)");
    let names = lines(&m);
    for n in ["y = x", "単位元 0 の線", "打ち消し合う"] {
        assert!(names.iter().any(|l| l.contains(n)), "{n}: {names:?}");
    }
    // x ⋆ y = 0 の曲線の点は、(1 + x)(1 + y) = 1
    let curve = layer(&m, "打ち消し合う");
    assert!(curve.len() > 50);
    assert!(curve.iter().all(|p| ((1.0 + p[0]) * (1.0 + p[1]) - 1.0).abs() < 0.1), "{curve:?}");
    // 台が (−1, 1) なら、線も箱 (−1, 1)² の中
    let v = "x⋆y=(x+y)/(1+xy) ; M=(( -1,1),⋆)";
    assert!(layer(v, "打ち消し合う").iter().all(|p| p[0].abs() <= 1.0 && p[1].abs() <= 1.0 && (p[0] + p[1]).abs() < 0.05));
    assert!(layer(v, "単位元").iter().all(|p| p[0].abs() <= 1.0 && p[1].abs() <= 1.0));
    // 単位元の無い演算に、単位元の線は無い
    assert!(!lines("x⋆y=x-2y ; M=(ℝ,⋆)").iter().any(|l| l.contains("単位元") || l.contains("打ち消し合う")));
    // 描かない
    assert!(scenes(&format!("{NEAR} ; :draw=none ; M=(ℝ,⋆)")).iter().all(|s| s.lines.is_empty()));
}

/// 図の反例の点: 交換の反例は、y = x で折り返した 2 点
#[test]
fn counterexamples_are_points_of_the_picture() {
    let marks = |t: &str| scenes(t).into_iter().flat_map(|s| s.points).find(|l| l.role == graph_core::scene::Role::Warn).map(|l| l.points);
    let p = marks("x⋆y=x-2y ; M=(ℝ,⋆)").unwrap();
    assert!(p.len() == 6 && p[0] == p[4] && p[1] == p[3] && p[0] != p[1], "{p:?}");
    // (x + y)/2 は交換できて、結合でない
    note("x⋆y=(x+y)/2 ; M=(ℝ,⋆)", "「結合」の反例");
    assert!(marks("x⋆y=(x+y)/2 ; M=(ℝ,⋆)").is_some());
    assert!(marks(&format!("{NEAR} ; M=(ℝ,⋆)")).is_none());
}

/// φ の図: 上の 2 点を ⚙ の値で動かす。下では足し算
#[test]
fn rulers_turn_the_operation_into_addition() {
    let cube = "x⋆y= surd(x^(3)+y^(3),3) ; :draw=line";
    let labels = |t: &str, want: [&str; 3]| {
        let all: Vec<String> = scenes(t).into_iter().flat_map(|s| s.labels).map(|l| l.text).collect();
        for w in want {
            assert!(all.iter().any(|l| l == w), "{t}: 「{w}」が無い: {all:?}");
        }
    };
    note(&format!("{cube} ; M=(ℝ,⋆)"), "φ(a ⋆ b) = φ(a) + φ(b)");
    labels(&format!("{cube} ; M=(ℝ,⋆)"), ["φ(a) = 1", "φ(b) = 8", "φ(a ⋆ b) = 9"]);
    labels(&format!("{cube} ; :opa=2 ; :opb=-1 ; M=(ℝ,⋆)"), ["φ(a) = 8", "φ(b) = −1", "φ(a ⋆ b) = 7"]);
    let s = scenes(&format!("{cube} ; M=(ℝ,⋆)"));
    assert_eq!(s[0].handles.len(), 2);
    // (−1, 1) の速さの足し算: φ(0.5) = 3、φ(−0.5) = 1/3
    labels("x⋆y=(x+y)/(1+xy) ; :draw=line ; :opa=0.5 ; :opb=-0.5 ; M=(( -1,1),⋆)", ["φ(a) = 3", "φ(b) = 0.33", "φ(a ⋆ b) = 1"]);
    // φ の無い演算は、ふつうの図
    note("x⋆y=x-2y ; :draw=line ; M=(ℝ,⋆)", "φ が見つからない");
}

/// 有限の台: 押した行の元を掛けたときの、元の動き
#[test]
fn a_tapped_row_shows_how_elements_move() {
    let g = "x⋆y=mod(x+y,4)";
    let row = "G=(⦃0,1,2,3⦄,⋆)";
    assert!(scenes(&format!("{g} ; {row}"))[0].arrows.is_empty());
    // 上から 2 行目（元 1）: 4 本の矢印
    let s = &scenes(&format!("{g} ; :opy=-1.5 ; {row}"))[0];
    assert_eq!(s.arrows.len(), 4);
    assert!(s.notes.iter().any(|n| n.contains("a = 1") && n.contains("並べ替え）")), "{:?}", s.notes);
    note(&format!("x⋆y=mod(x y,4) ; :opy=-2.5 ; {row}"), "並べ替えではない");
}

/// 小さい群の名前と、対応
#[test]
fn small_groups_are_named() {
    note("x⋆y=mod(x+y,6) ; G=(⦃0,1,2,3,4,5⦄,⋆)", "ℤ/6ℤ と同じ形");
    // 2 を何回か掛けた 1, 2, 4, 3
    note("x⋆y=mod(x y,5) ; G=(⦃1,2,3,4⦄,⋆)", "ℤ/4ℤ と同じ形（同型）。対応の 1 つ: 1 ↦ 0、2 ↦ 1、3 ↦ 3、4 ↦ 2");
    note("x⋆y=mod(x y,8) ; G=(⦃1,3,5,7⦄,⋆)", "ℤ/2ℤ × ℤ/2ℤ と同じ形");
    let turns = |m: usize| format!("(a,s)⋆(b,t)=(mod(a+(-1)^(s)b,{m}),mod(s+t,2)) ; D=(⦃{}⦄×⦃0,1⦄,⋆)", (0..m).map(|k| k.to_string()).collect::<Vec<_>>().join(","));
    note(&turns(3), "S₃（3 つの物の並べ替え） と同じ形");
    note(&turns(4), "D₄");
    note(&turns(2), "ℤ/2ℤ × ℤ/2ℤ と同じ形");
    // 群でないものには、名前を言わない。書いたままの ℤ/6ℤ にも
    for t in ["x⋆y=mod(x y,6) ; G=(⦃0,1,2,3,4,5⦄,⋆)", "G=(ℤ/6ℤ,+)"] {
        assert!(!notes(t).iter().any(|n| n.contains("同じ形")), "{t}");
    }
}

const SEMI: &str = "(a⋆b)⋆c=a⋆(b⋆c)";

/// 公理だけの演算: 公理の行と、小さい表の個数（初めの公理の行に出る）
#[test]
fn axioms_alone_declare_an_operation() {
    assert!(kind(SEMI).starts_with("公理 1: 演算 ⋆（結合）"));
    note(SEMI, "元 1 個なら 1 通り、元 2 個なら 5 通り、元 3 個なら 24 通り、元 4 個なら 188 通り");
    // 群: 名前と記号を変えても
    for (first, rest) in [
        (SEMI, "a⋆e=a ; a⋆a^(-1)=e"),
        ("(p⋄q)⋄r=p⋄(q⋄r)", "p⋄e=p ; p⋄p^(-1)=e"),
        ("(x⋆y)⋆z=x⋆(y⋆z)", "x⋆e=x ; x⋆x^(-1)=e"),
        ("@forall(a) @forall(b) c (a⋆b)⋆c=a⋆(b⋆c)", "a⋆e=a ; a⋆a^(-1)=e"),
        ("(a {op} b) {op} c=a {op} (b {op} c)", "a {op} e=a ; a {op} a^(-1)=e"),
    ] {
        let last = kind(&format!("{first} ; {rest}"));
        assert!(last.starts_with("公理 3: 演算"), "{first}: {last}");
        let g = format!("{first} ; {rest} ; {first}");
        note(&g, "公理 3 つを");
        note(&g, "元 1 個なら 1 通り、元 2 個なら 1 通り、元 3 個なら 1 通り、元 4 個なら 2 通り");
    }
    // 式の無い宣言の行があっても同じ
    let group = format!("@op(⋆;G×G;G) ; {SEMI} ; a⋆e=a ; a⋆a^(-1)=e");
    note(&format!("{group} ; {SEMI}"), "元 4 個なら 2 通り");
    yes(&format!("{group} ; e⋆a=a"));
    assert!(kind(&format!("{SEMI} ; a⋆e=a ; @op(⋆;G×G;G)")).starts_with("演算 ⋆ の宣言（公理の行 2 つ"));
    // 図: 表が並ぶ
    assert!(scenes(SEMI)[0].cells.is_some());
    let (c, row) = rows(&format!("{SEMI} ; a⋆e=a"));
    assert!(c.used(&row).unwrap().contains(&"⋆".to_string()));
}

/// 聞いた文: 書きかえで示せたら真、反例の表があれば偽、どちらでもなければ言わない
#[test]
fn statements_are_asked_of_the_axioms() {
    let group = format!("{SEMI} ; a⋆e=a ; a⋆a^(-1)=e");
    for good in ["e⋆a=a", "a^(-1)⋆a=e", "(a^(-1))^(-1)=a", "(a⋆b)^(-1)=b^(-1)⋆a^(-1)", "(a⋆b)⋆(c⋆d)=a⋆((b⋆c)⋆d)", "a^(⋆3)=a⋆(a⋆a)"] {
        yes(&format!("{group} ; {good}"));
    }
    for bad in ["a⋆b=b⋆a", "a⋆a=a", "a⋆a=e", "a^(-1)=a", "(a⋆b)^(-1)=a^(-1)⋆b^(-1)"] {
        no(&format!("{group} ; {bad}"));
        note(&format!("{group} ; {bad}"), "成り立たない表");
    }
    // 群の交換の反例は、いちばん小さくて元 6 個
    note(&format!("{group} ; a⋆b=b⋆a"), "（元 6 個）");
    // 右の単位元だけでは、左の単位元にならない
    no(&format!("{SEMI} ; a⋆e=a ; e⋆a=a"));
    no(&format!("{SEMI} ; a⋆b=b⋆a"));
    // 反例の升を囲む
    assert!(!scenes(&format!("{SEMI} ; a⋆b=b⋆a"))[0].lines.is_empty());
}

/// 公理か聞いた文かは、行の頭の印で替えられる
#[test]
fn a_row_can_be_made_an_axiom() {
    let ring = format!("{SEMI} ; @law(axiom)a⋆b=b⋆a");
    assert!(kind(&ring).starts_with("公理 2: 演算 ⋆（交換）"), "{}", kind(&ring));
    // 交換できる半群は 1, 3, 12, 58
    note(&format!("{ring} ; {SEMI}"), "元 2 個なら 3 通り、元 3 個なら 12 通り、元 4 個なら 58 通り");
    yes(&format!("{ring} ; (a⋆b)⋆c=(c⋆b)⋆a"));
    // 結合を公理から外して聞く
    no("a⋆e=a ; @law(ask)(a⋆b)⋆c=a⋆(b⋆c)");
    // 印の付いた行が、公理の行でなくなっても読める
    assert!(!kind("@law(axiom)y=x^(2)").contains("公理"));
}

/// 決まりの行のある演算・ほかの意味の記号では、今までどおり
#[test]
fn declared_operations_are_not_axioms() {
    yes(&format!("{NEAR} ; @forall(a) @forall(b) a⋆b=b⋆a"));
    yes(&format!("a=2 ; b=3 ; {NEAR} ; a⋆b=b⋆a"));
    assert!(!kind("x⋆y=1").contains("公理"));
    assert!(!kind("x⋆y=y⋆x").contains("公理"));
    assert!(!kind(&format!("{NEAR} ; x⋆y=0")).contains("公理"));
}

/// 関数を受ける演算: 名前だけの行 h = u ⋆ v と、関数どうしの等式
#[test]
fn operations_on_functions_give_functions() {
    let c = "f⋆g=@int(t,0,x)(f(t)g(x-t)) ; u(x)=x ; v(x)=x^(2)";
    yes(&format!("{c} ; u⋆v=v⋆u"));
    yes(&format!("{c} ; (u⋆v)=(v⋆u)"));
    no(&format!("{c} ; u⋆v=u⋆u"));
    no(&format!("{c} ; u⋆v≠v⋆u"));
    yes(&format!("{c} ; u⋆v≠u⋆u"));
    // 定義のとおりの行と同じ
    yes(&format!("{c} ; @forall(x) @int(t,0,x)(u(t)v(x-t))=@int(t,0,x)(v(t)u(x-t))"));
    // 名前を付けて使う: u ⋆ v = x⁴/12
    yes(&format!("{c} ; h=u⋆v ; @forall(x) h(x)=x^(4)/12"));
    // 名前を付けた行そのものは、曲線 y = h(x)
    assert!(kind(&format!("{c} ; h=u⋆v")).starts_with("h の定義（y = h(x)）"), "{}", kind(&format!("{c} ; h=u⋆v")));
    no(&format!("{c} ; h=u⋆v ; @forall(x) h(x)=x^(4)/10"));
    yes(&format!("{c} ; w(x)=x^(4)/12 ; u⋆v=w"));
    no(&format!("{c} ; w(x)=x^(4)/10 ; w=u⋆v"));
    // ほかの演算・名前: 合成は交換できない
    let o = "f⋆g=f(g(x)) ; p(x)=x+1 ; q(x)=x^(2)";
    no(&format!("{o} ; p⋆q=q⋆p"));
    yes(&format!("{o} ; (p⋆q)⋆p=p⋆(q⋆p)"));
    no("f⋆g=f(x)+2g(x) ; p(x)=x+1 ; q(x)=x^(2) ; p⋆q=q⋆p");
    yes("f⋆g=f(x)+g(x)+1 ; p(x)=x+1 ; q(x)=x^(2) ; p⋆q=q⋆p");
}
