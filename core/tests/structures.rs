//! 構造（文書 31 の LF6）: 演算・距離・関係・集合の族・作用の組の行、法則の検査、短い書き方と定義の行の対、図。答えは手で計算したもの
#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::Plot;
use graph_core::scene::{Role, Scene};
use sets::Sets;

/// `定義 ; 定義 ; 見る行`。`n=5` の形はスライダー、`:draw=graph` は ⚙
fn rows(text: &str) -> (Sets, String) {
    let mut parts: Vec<&str> = text.split(" ; ").collect();
    let row = parts.pop().unwrap().to_string();
    let mut c = Sets::new().set("line=true");
    for p in parts {
        c = match p.strip_prefix(':') {
            Some(set) => c.set(set),
            None => match p.split_once("=").filter(|(n, _)| n.trim().chars().all(char::is_alphanumeric)).and_then(|(n, v)| Some((n.trim(), v.trim().parse::<f64>().ok()?))) {
                Some((n, v)) => c.slider(n, v),
                None => c.def(p),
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
fn scene(text: &str) -> Scene {
    let (c, row) = rows(text);
    match c.plot(&row) {
        Ok(Plot::Scene(s)) => *s,
        Ok(_) => panic!("{text}: 構造の絵でない"),
        Err(e) => panic!("{text}: {e}"),
    }
}

/// 種類の文の頭が `head`、`good` の法則が全部 ○、`bad` の法則が反例つきで ×（どちらにも無い法則は見ない）
#[track_caller]
fn laws(text: &str, head: &str, good: &[&str], bad: &[(&str, &str)]) {
    let s = scene(text);
    assert!(s.kind.starts_with(head), "{text}: {}", s.kind);
    for g in good {
        assert!(s.notes.iter().any(|n| n.starts_with(&format!("○ {g}"))), "{text}: {g} は成り立つはず: {:#?}", s.notes);
    }
    for (b, why) in bad {
        assert!(s.notes.iter().any(|n| n.starts_with(&format!("× {b}")) && n.contains(why)), "{text}: {b} は壊れているはず（{why}）: {:#?}", s.notes);
    }
}

#[track_caller]
fn note(text: &str, part: &str) {
    let s = scene(text);
    assert!(s.notes.iter().any(|n| n.contains(part)), "{text}: 「{part}」が無い: {:#?}", s.notes);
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
fn error(text: &str, part: &str) {
    let (c, row) = rows(text);
    let e = c.error(&row);
    assert!(e.contains(part), "{text}: {e}");
}

/// 数の行の値
#[track_caller]
fn value(text: &str, want: f64) {
    let (c, row) = rows(text);
    let v = c.mesh(&row).values();
    let got = *v.get(5).unwrap_or_else(|| panic!("{text}: 値が無い"));
    assert!((f64::from(got) - want).abs() < 1e-5, "{text}: {got}（{want} のはず）");
}

/// 2 つの書き方の行の、描いた形が同じ
#[track_caller]
fn pair(defs: &str, short: &str, long: &str) {
    let (c, _) = rows(&format!("{defs} ; {short}"));
    let c = c.half(12.0);
    c.same(short, long);
    assert!(!c.shape(short).is_empty(), "{short}: 何も描いていない");
}

const GROUP: &[&str] = &["閉じている", "結合", "単位元", "逆元"];
/// 四角形の回転（a 回）と裏返し（s 回）
const SQUARE: &str = "D=(⦃0,1,2,3⦄×⦃0,1⦄,((a,s),(b,t))↦(mod(a+(-1)^(s)b,4),mod(s+t,2)))";
const Z6: &str = "G=(ℤ/6ℤ,+)";

#[test]
fn groups() {
    laws(Z6, "可換群 G（元 6 個", &["閉じている（36 組の全部", "結合（216 組の全部", "単位元 0", "逆元", "交換"], &[]);
    laws("a⋆b=mod(a+b,6) ; G=(⦃0,1,2,3,4,5⦄,⋆)", "可換群 G（元 6 個", GROUP, &[]);
    laws("G=(⦃1,2,3,4⦄,(a,b)↦mod(ab,5))", "可換群 G（元 4 個", &["単位元 1"], &[]);
    laws("G=(⦃1,3,5,7⦄,(a,b)↦mod(ab,8))", "可換群 G（元 4 個", GROUP, &[]);
    laws("G=(⦃1,-1⦄,×)", "可換群 G（元 2 個", GROUP, &[]);
    laws("G=(⦃(0,0),(1,0),(0,1),(1,1)⦄,(p,q)↦(mod(p_1+q_1,2),mod(p_2+q_2,2)))", "可換群 G（元 4 個", GROUP, &[]);
    laws(SQUARE, "群 D（元 8 個", GROUP, &[("交換", "(0, 1) ∘ (1, 0) = (3, 1)")]);
    laws("(a,s)⋆(b,t)=(mod(a+(-1)^(s)b,4),mod(s+t,2)) ; D=(⦃0,1,2,3⦄×⦃0,1⦄,⋆)", "群 D（元 8 個", GROUP, &[("交換", "(0, 1) ⋆ (1, 0)")]);
    // 1 個だけの群
    laws("G=(⦃0⦄,+)", "可換群 G（元 1 個", GROUP, &[]);
    laws("G=(ℤ/1ℤ,+)", "可換群 G（元 1 個", GROUP, &[]);
    // 書いた単位元
    laws("G=(ℤ/6ℤ,+,0)", "可換群 G", GROUP, &[]);
    // スライダー
    for n in [1, 2, 5, 12] {
        laws(&format!("n={n} ; G=(ℤ/nℤ,+)"), &format!("可換群 G（元 {n} 個"), GROUP, &[]);
    }
    error("n=2.5 ; G=(ℤ/nℤ,+)", "1 以上の整数にしてください（今は 2.5）");
    error("n=0 ; G=(ℤ/nℤ,+)", "1 以上の整数にしてください（今は 0）");
}

#[test]
fn one_law_is_broken() {
    // 逆元だけ
    laws("G=(ℤ/6ℤ,×)", "構造 G（元 6 個", &["閉じている", "結合", "単位元 1", "交換"], &[("逆元", "a = 0: a × b = b × a = 1 となる b がない")]);
    laws("G=(⦃0,1,2⦄,max)", "構造 G", &["閉じている", "結合", "単位元 0", "交換"], &[("逆元", "a = 1")]);
    // 結合だけ: 1∘1 = 2 と 2∘2 = 1 のほかは、0 が単位元で、どの元も自分の逆元でない組が 0 になる
    laws("d(a,b)=a+b ; G=(⦃0,1,2⦄,(a,b)↦abs(a-b))", "構造 G（元 3 個", &["閉じている", "単位元 0", "逆元", "交換"], &[("結合", "a = 1, b = 1, c = 2: (1 ∘ 1) ∘ 2 = 2、1 ∘ (1 ∘ 2) = 0")]);
    // 単位元だけが無い（結合と交換はある）
    laws("G=(⦃1,2,3⦄,(a,b)↦1)", "構造 G", &["閉じている", "結合", "交換"], &[("単位元", "どの元 e にも")]);
    note("G=(⦃1,2,3⦄,(a,b)↦1)", "？ 逆元（単位元が無いので");
    // 書いた単位元が違う
    laws("G=(ℤ/6ℤ,+,1)", "構造 G", &["結合"], &[("単位元", "e = 1, a = 0: 1 + 0 = 1")]);
    // 引き算
    laws("G=(ℤ/6ℤ,-)", "構造 G", &["閉じている"], &[("結合", "a = 0, b = 0, c = 1: (0 − 0) − 1 = 5、0 − (0 − 1) = 1"), ("交換", "0 − 1 = 5")]);
}

/// 演算が台の外に出る・値が決まらない組は、法則の反例にしないで「閉じていない」と言う
#[test]
fn not_closed() {
    let text = "G=(⦃0,1,2⦄,-)";
    // 台の中だけで済む反例は (2−1)−1 = 0、2−(1−1) = 2
    laws(text, "構造 G（元 3 個", &[], &[("閉じている", "0 − 1 = -1 が台に入りません"), ("結合", "(2 − 1) − 1 = 0、2 − (1 − 1) = 2")]);
    note(text, "囲んだ升は「閉じている」の反例");
    let text = "G=(⦃0,1,2,3,4,5⦄,+)";
    laws(text, "構造 G（元 6 個", &["単位元 0"], &[("閉じている", "1 + 5 = 6 が台に入りません")]);
    note(text, "？ 結合（台の外に出る組が");
    laws("G=(⦃0,1,2⦄,(a,b)↦a/b)", "構造 G", &[], &[("閉じている", "が台に入りません")]);
    laws("G=(⦃0,1⦄,(a,b)↦a/b)", "構造 G", &[], &[("閉じている", "0 ∘ 0 の値が決まりません")]);
    error("G=(⦃⦄,+)", "台に元がありません");
    // 使う行では、今までどおり誤り
    error("G=(⦃0,1,2,3,4,5⦄,+) ; @forall(a∈G) a⋆_(G)a=0", "台に入りません");
}

#[test]
fn rings() {
    let all = &["和が閉じている", "和の結合", "和の交換", "和の単位元 0", "和の逆元", "積が閉じている", "積の結合", "積の単位元 1", "分配", "積の交換"];
    laws("F=(ℤ/5ℤ,+,×)", "体 F（元 5 個、演算 2 つ", all, &[]);
    laws("F=(ℤ/5ℤ,+,*)", "体 F", &["0 以外の逆元"], &[]);
    // 2·3 = 0 なので、2 に逆元が無い
    laws("R=(ℤ/6ℤ,+,×)", "可換環 R（元 6 個", all, &[("0 以外の逆元", "a = 2")]);
    laws("F=(⦃0,1⦄,⊕,∧)", "体 F（元 2 個", all, &[]);
    laws("R=(⦃0,1,2,3⦄,(a,b)↦mod(a+b,4),(a,b)↦mod(ab,4))", "可換環 R", all, &[("0 以外の逆元", "a = 2")]);
    // 分配だけが壊れる: 積を max にすると max(1, 1+2) = 1、max(1,1)+max(1,2) = 1+2 = 0
    let s = scene("R=(ℤ/3ℤ,+,(a,b)↦max(a,b))");
    assert!(s.kind.starts_with("構造 R") && s.notes.iter().any(|n| n.starts_with("× 分配")), "{:#?}", s.notes);
    assert!(s.notes.iter().any(|n| n.starts_with("○ 積の結合")), "{:#?}", s.notes);
    // 束は、今までどおり代数
    assert!(kind("K=(⦃1,2,3,6⦄,gcd,lcm)").starts_with("代数 K"));
    // 和と積の演算
    value("R=(ℤ/6ℤ,+,×) ; 2*_(R)4+_(R)1", 3.0);
    value("R=(ℤ/6ℤ,+,×) ; 1+_(R)2*_(R)4", 3.0);
    pair("R=(ℤ/6ℤ,+,×)", "⦃x∣(x∈R)∧(x*_(R)x=x)⦄", "⦃0,1,3,4⦄");
}

/// 台が無限なら、式の計算で決まったものだけ「確かめた」
#[test]
fn endless_carriers() {
    laws("G=(ℤ,+)", "可換群 G（元は無限個", &["結合（式の計算で", "単位元 0", "逆元 a⁻¹ = −a", "交換"], &[]);
    laws("G=(ℝ,×)", "構造 G（元は無限個", &["結合", "単位元 1"], &[("逆元", "a = 0")]);
    laws("G=(ℝ,-)", "構造 G（元は無限個", &["閉じている"], &[("結合", "c = 1"), ("単位元", "")]);
    laws("F=(ℝ,+,×)", "体 F（元は無限個", &["分配", "0 以外の逆元"], &[]);
    laws("F=(ℤ,+,×)", "可換環 F（元は無限個", &["分配"], &[("0 以外の逆元", "a = 2")]);
    value("G=(ℤ,+) ; {e}_(G)+3", 3.0);
    value("G=(ℝ,×) ; {e_G}+3", 4.0);
}

/// 自分で決めた演算（文書 43 の OP4）: 単位元と逆元を解いて式で出す。逆元の無い元・片側の単位元・名前の無い行
#[test]
fn units_and_inverses_are_solved() {
    let near = "x⋆y=x+y+xy";
    laws(&format!("{near} ; M=(ℝ,⋆)"), "構造 M（元は無限個", &["閉じている", "結合", "単位元 0", "交換"], &[("逆元", "a = −1 には無い")]);
    note(&format!("{near} ; M=(ℝ,⋆)"), "ℝ ∖ {−1} なら、この演算で可換群");
    note(&format!("{near} ; M=(ℝ,⋆)"), "φ(x) = x + 1 とおくと φ(x ⋆ y) = φ(x)·φ(y)");
    laws(&format!("{near} ; M=(ℝ∖⦃-1⦄,⋆)"), "可換群 M（元は無限個", &["逆元 a⁻¹ = "], &[]);
    laws(&format!("{near} ; M=((-1,∞),⋆)"), "可換群 M", &["単位元 0"], &[]);
    laws(&format!("{near} ; G=ℝ∖⦃-1⦄ ; M=(G,⋆)"), "可換群 M", &["単位元 0"], &[]);
    // 2 倍の重みの引き算: 右からの単位元だけ
    laws("x⋆y=x-2y ; M=(ℝ,⋆)", "構造 M", &["閉じている"], &[("結合", "反例"), ("単位元", "右からの単位元 0 だけ"), ("交換", "反例")]);
    // 整数の上で 1 つずらした足し算・有理数の上の半分の積
    laws("x⋆y=x+y-1 ; M=(ℤ,⋆)", "可換群 M", &["単位元 1", "逆元 a⁻¹ = 2 − a"], &[]);
    laws("x⋆y=xy/2 ; M=(ℚ∖⦃0⦄,⋆)", "可換群 M", &["単位元 2", "逆元 a⁻¹ = 4/a"], &[]);
    note("x⋆y=xy/2 ; M=(ℚ∖⦃0⦄,⋆)", "φ(x) = x/2 とおくと φ(x ⋆ y) = φ(x)·φ(y)");
    // 滑らかにした「大きい方」
    laws("x⋆y=ln(exp(x)+exp(y)) ; M=(ℝ,⋆)", "構造 M", &["結合", "交換"], &[("単位元", "u が無い")]);
    laws("x⋆y=xy/2 ; M=(ℚ,⋆)", "構造 M", &["単位元 2"], &[("逆元", "a = 0 には無い")]);
    // 群でないもの: 平均・大きい方
    laws("x⋆y=(x+y)/2 ; M=(ℝ,⋆)", "構造 M", &["閉じている", "交換"], &[("結合", "反例"), ("単位元", "")]);
    laws("x⋆y=max(x,y) ; M=([0,∞),⋆)", "構造 M", &["結合", "単位元 0"], &[("逆元", "")]);
    // 光の速さを 1 とする速さの足し算。画面の印の空白 `( -1,1)` は、開区間
    laws("x⋆y=(x+y)/(1+xy) ; M=(( -1,1),⋆)", "可換群 M（元は無限個", &["単位元 0", "逆元 a⁻¹ = −a"], &[]);
    laws("x⋆y=xy ; M=((-1,1),⋆)", "可換群 M（元 2 個", &[], &[]);
    // 名前の無い行
    laws("x⋆y=x+y+3 ; (ℝ,⋆)", "可換群 (ℝ, ⋆)（元は無限個", &["単位元 −3"], &[]);
    laws("(ℤ,+)", "可換群 (ℤ, +)", &[], &[]);
    laws("(ℝ∖⦃0⦄,*)", "可換群 (ℝ∖{0}, ·)", &["逆元 a⁻¹ = 1/a"], &[]);
    laws("(⦃0,1⦄,*)", "構造 ({0, 1}, ·)", &["単位元 1"], &[("逆元", "a = 0")]);
    laws("(ℤ,*)", "構造 (ℤ, ·)", &["単位元 1"], &[("逆元", "a = 0 には無い")]);
    assert!(!kind("(1,2)").contains("群"));
    // 式で出た逆元は、短い書き方でも
    value(&format!("{near} ; M=((-1,∞),⋆) ; {{inv_M}}(3)"), -0.75);
    error(&format!("{near} ; M=(ℝ,⋆) ; {{inv_M}}(3)"), "逆元の式が決まりません");
}

/// 組の元の、無限の台
#[test]
fn pairs_on_endless_carriers() {
    let affine = "(a,b)⋆(c,d)=(ac,ad+b)";
    laws(&format!("{affine} ; M=((ℝ∖⦃0⦄)×ℝ,⋆)"), "群 M（元は無限個", &["閉じている", "結合", "単位元 (1, 0)", "逆元 (a, b)⁻¹ = (1/a, "], &[("交換", "反例")]);
    laws(&format!("{affine} ; M=(ℝ^(2),⋆)"), "構造 M", &["結合", "単位元 (1, 0)"], &[("逆元", "（a = 0 となる元には無い")]);
    laws("(a,b)⋆(c,d)=(a+c,b+d+ac) ; M=(ℝ^(2),⋆)", "可換群 M", &["単位元 (0, 0)"], &[]);
    laws("(a,b)⋆(c,d)=(a+c,b-d) ; M=(ℝ^(2),⋆)", "構造 M", &["閉じている"], &[("結合", "反例"), ("単位元", "右からの単位元 (0, 0) だけ")]);
}

#[test]
fn short_names_and_plain_definitions_agree() {
    // 単位元・逆元・位数
    value(&format!("{Z6} ; {{e_G}}"), 0.0);
    value(&format!("{Z6} ; {{inv_G}}(2)"), 4.0);
    for (a, n) in [(0, 1), (1, 6), (2, 3), (3, 2), (4, 3), (5, 6)] {
        value(&format!("{Z6} ; {{ord_G}}({a})"), f64::from(n));
        value(&format!("0+min ⦃k∣(k∈⦃1,2,3,4,5,6⦄)∧(mod (k*{a},6)=0)⦄"), f64::from(n));
    }
    // ℤ/4ℤ の位数は 1, 4, 2, 4
    for (a, n) in [(0, 1), (1, 4), (2, 2), (3, 4)] {
        value(&format!("H=(ℤ/4ℤ,+) ; {{ord_H}}({a})"), f64::from(n));
    }
    // 1, 3, 5, 7 の積は、どの元も 2 乗が 1
    yes("G=(⦃1,3,5,7⦄,(a,b)↦mod(ab,8)) ; @forall(a∈G) a⋆_(G)a=1");
    no("G=(⦃1,2,3,4⦄,(a,b)↦mod(ab,5)) ; @forall(a∈G) a⋆_(G)a=1");
    pair(Z6, "⦃x∣(x∈G)∧({ord_G}(x)=3)⦄", "⦃2,4⦄");
    // 名前だけの行は、台の集合
    pair(Z6, "G", "⦃x∣x∈⦃0,1,2,3,4,5⦄⦄");
    // 部分群・剰余類
    pair(Z6, "{gen_G}(2)", "⦃mod(2k,6)∣k∈⦃1,2,3,4,5,6⦄⦄");
    pair(&format!("a=4 ; {Z6}"), "{gen_G}(a)", "⦃0,2,4⦄");
    pair(&format!("{Z6} ; H=⦃0,3⦄"), "2⋆_(G)H", "⦃mod(2+h,6)∣h∈⦃0,3⦄⦄");
    pair(&format!("{Z6} ; H=⦃0,3⦄"), "H+_(G)5", "⦃2,5⦄");
    pair(Z6, "1⋆_(G)⦃0,2,4⦄", "⦃1,3,5⦄");
    // 演算の添字は、どの記号でもその構造の演算
    value(&format!("{Z6} ; 4⋆_(G)5"), 3.0);
    value(&format!("{Z6} ; 4+_(G)5"), 3.0);
    value(&format!("G=(ℤ/6ℤ,×) ; H=(ℤ/7ℤ,×) ; 4*_(H)5"), 6.0);
    // 組の元
    assert!(kind(&format!("{SQUARE} ; {{ord_D}}((1,0))")).starts_with("値は 4"));
    assert!(kind(&format!("{SQUARE} ; {{ord_D}}((1,1))")).starts_with("値は 2"));
    assert!(kind(&format!("{SQUARE} ; {{gen_D}}((1,0))")).contains("(4 個)") || kind(&format!("{SQUARE} ; {{gen_D}}((1,0))")).contains("（4 個）"));
    assert!(kind(&format!("{SQUARE} ; {{inv_D}}((1,0))")).starts_with("値は (3, 0)"));
    // 誤り
    error("G=(ℤ/6ℤ,-) ; {e_G}", "単位元がありません");
    error(&format!("{Z6} ; {{ord_G}}(1,2)"), "ord_G(a) の形で");
    error(&format!("{Z6} ; {{gen_G}}(7)"), "台の元ではありません");
}

#[test]
fn cosets() {
    let k = |t: &str| scene(t);
    let s = k(&format!("{Z6} ; G/⦃0,3⦄"));
    assert!(s.kind.starts_with("剰余類 G/{0,3}（3 個。1 つに元 2 個"), "{}", s.kind);
    assert!(s.notes[0].contains("{0, 3}、{1, 4}、{2, 5}") && s.notes[1].contains("正規部分群"), "{:#?}", s.notes);
    // 裏返しの作る部分群は正規でない・半回転は正規
    let s = k(&format!("{SQUARE} ; D/⦃(0,0),(0,1)⦄"));
    assert!(s.kind.contains("（4 個") && s.notes[1].contains("a = (1, 0): a ∘ H = {(1, 0), (1, 1)}、H ∘ a = {(1, 0), (3, 1)}"), "{:#?}", s.notes);
    let s = k(&format!("{SQUARE} ; D/⦃(0,0),(2,0)⦄"));
    assert!(s.kind.contains("（4 個") && s.notes[1].contains("正規部分群"), "{:#?}", s.notes);
    assert!(k(&format!("{Z6} ; G/{{gen_G}}(2)")).kind.starts_with("剰余類 G/⟨2⟩（2 個"));
    // 保存した行では、波括弧が丸括弧で届く
    assert!(k(&format!("{SQUARE} ; D/((0,0),(2,0))")).kind.contains("（4 個"));
    assert!(k(&format!("{Z6} ; G/(0,3)")).kind.contains("（3 個"));
    error(&format!("{Z6} ; G/⦃0,2⦄"), "2 + 2 = 4 が入っていません");
    error(&format!("{Z6} ; G/⦃1⦄"), "部分群ではありません");
    error("G=(ℤ/6ℤ,×) ; G/⦃1,5⦄", "群のときに使えます");
}

/// 準同型: 値は余りにそろえ、保つかを全部の組で
#[test]
fn maps_between_structures() {
    let double = "@arrow f=⦃(x,y)∣((x,y)∈ℤ/6ℤ×ℤ/6ℤ)∧(y=2x)⦄";
    assert!(kind(double).contains("○ 演算を保つ: f(a + b) = f(a) + f(b)（36 組の全部"), "{}", kind(double));
    let shift = "@arrow f=⦃(x,y)∣((x,y)∈ℤ/6ℤ×ℤ/6ℤ)∧(y=x+1)⦄";
    // f(0+0) = 1、f(0)+f(0) = 2
    assert!(kind(shift).contains("× 演算を保たない（反例 a = 0, b = 0: f(a + b) = 1、f(a) + f(b) = 2"), "{}", kind(shift));
    let named = format!("{Z6} ; H=(⦃1,-1⦄,×) ; @arrow f=⦃(x,y)∣((x,y)∈G×H)∧(y=(-1)^(x))⦄");
    assert!(kind(&named).contains("○ 演算を保つ: f(a + b) = f(a) × f(b)") && kind(&named).contains("全部の元に届く"), "{}", kind(&named));
    let onto = "@arrow f=⦃(x,y)∣((x,y)∈ℤ/6ℤ×ℤ/6ℤ)∧(y=5x)⦄";
    assert!(kind(onto).contains("同型"), "{}", kind(onto));
    // 5 個から 3 個へ余りを取ると、保たない: f(1+4) = 0、f(1)+f(4) = 2
    assert!(kind("@arrow f=⦃(x,y)∣((x,y)∈ℤ/5ℤ×ℤ/3ℤ)∧(y=x)⦄").contains("× 演算を保たない"));
    // 核と像
    pair(double, "@ker f", "⦃0,3⦄");
    pair(double, "Im f", "⦃0,2,4⦄");
    pair(&format!("{Z6} ; @arrow g=⦃(x,y)∣((x,y)∈G×G)∧(y=2x)⦄"), "@ker (g)", "⦃x∣(x∈G)∧(g(x)={e_G})⦄");
    pair(&format!("{Z6} ; @arrow g=⦃(x,y)∣((x,y)∈G×G)∧(y=2x)⦄"), "Im (g)", "⦃0,2,4⦄");
    // 構造でない集合の間の矢印は、今までどおり
    let plain = "A=⦃0,1,2⦄ ; @arrow f=⦃(x,y)∣((x,y)∈A×A)∧(y=x)⦄";
    assert!(!kind(plain).contains("演算を保"), "{}", kind(plain));
}

/// 「群である」は定義の行で書く。構造を引数に渡せる
#[test]
fn definitions_take_structures() {
    let group = "{Gr}(G):⇔(@forall(a∈G) @forall(b∈G) @forall(c∈G) (a⋆_(G)b)⋆_(G)c=a⋆_(G)(b⋆_(G)c))∧(@exists(u∈G) @forall(a∈G) (u⋆_(G)a=a∧a⋆_(G)u=a∧@exists(b∈G) a⋆_(G)b=u))";
    yes(&format!("{group} ; {Z6} ; {{Gr}}(G)"));
    no(&format!("{group} ; M=(ℤ/6ℤ,×) ; {{Gr}}(M)"));
    yes(&format!("{group} ; M=(⦃1,2,3,4⦄,(a,b)↦mod(ab,5)) ; {{Gr}}(M)"));
    // どの条件が壊れたか
    let (c, row) = rows(&format!("{group} ; M=(ℤ/6ℤ,×) ; {{Gr}}(M)"));
    let over = c.over(&row).expect("条件ごとの答え");
    assert!(over.notes[0].starts_with("○ 1 つ目の条件") && over.notes[1].starts_with("× 2 つ目の条件"), "{:#?}", over.notes);
    let hom = "{Hom}(f,G,H):⇔@forall(a∈G) @forall(b∈G) f(a⋆_(G)b)=f(a)⋆_(H)f(b)";
    yes(&format!("{hom} ; {Z6} ; g(x)=mod(2x,6) ; {{Hom}}(g,G,G)"));
    no(&format!("{hom} ; {Z6} ; g(x)=mod(x+1,6) ; {{Hom}}(g,G,G)"));
    // 名前 e も、量化した文字なら使える
    yes(&format!("{Z6} ; @exists(e∈G) @forall(a∈G) a⋆_(G)e=a"));
    // 組の行を、名前と組の行の無い文で書いたものと同じ
    yes("⋄=1 ; a⋆b=mod(a+b,6) ; S=⦃0,1,2,3,4,5⦄ ; @forall(a∈S) @forall(b∈S) a⋆b=b⋆a".trim_start_matches("⋄=1 ; "));
}

#[test]
fn distances() {
    let four = &["値が 0 以上", "0 になるのは同じ点だけ", "対称", "三角不等式"];
    laws("d(a,b)=abs(a-b) ; X=(⦃0,1,2⦄,d)", "構造 X（距離。点 3 個", four, &[]);
    // 三角不等式だけ
    laws("d(a,b)=(a-b)^(2) ; X=(⦃0,1,2⦄,d)", "構造 X（距離。点 3 個", &four[..3], &[("三角不等式", "x = 0, y = 1, z = 2: d(x, z) = 4 > d(x, y) + d(y, z) = 1 + 1")]);
    // 対称だけ: 上りは 2 倍
    laws("d(a,b)=max(2(b-a),a-b) ; X=(⦃0,1,2⦄,d)", "構造 X", &["値が 0 以上", "0 になる", "三角不等式"], &[("対称", "d(0, 1) = 2、d(1, 0) = 1")]);
    // 0 になる所だけ
    laws("d(a,b)=abs(a^(2)-b^(2)) ; X=(⦃-1,0,1⦄,d)", "構造 X", &["値が 0 以上", "対称", "三角不等式"], &[("0 になるのは同じ点だけ", "d(-1, 1) = 0")]);
    laws("d(a,b)=a-b ; X=(⦃0,1⦄,d)", "構造 X", &[], &[("値が 0 以上", "d(0, 1) = -1")]);
    // 数直線は式の計算で、平面は探しただけ
    laws("d(a,b)=abs(a-b) ; X=(ℝ,d)", "構造 X（距離。点は無限個", &["三角不等式（式の計算で"], &[]);
    laws("d(a,b)=(a-b)^(2) ; X=(ℝ,d)", "構造 X（距離。点は無限個", &["対称"], &[("三角不等式", "")]);
    let city = "d(p,q)=abs(p_1-q_1)+abs(p_2-q_2) ; X=(ℝ^(2),d)";
    let s = scene(city);
    assert!(s.notes.iter().any(|n| n.starts_with("？ 三角不等式（反例を探した: 46,656 組")) && !s.notes.iter().any(|n| n.starts_with('○')), "{:#?}", s.notes);
    laws("d(p,q)=(p_1-q_1)^(2)+(p_2-q_2)^(2) ; X=(ℝ^(2),d)", "構造 X", &[], &[("三角不等式", "> d(x, y) + d(y, z)")]);
    // 根号は小数なので、反例が無くても「確かめた」と言わない
    let s = scene("d(p,q)=sqrt((p_1-q_1)^(2)+(p_2-q_2)^(2)) ; X=(⦃(0,0),(1,0),(0,1)⦄,d)");
    assert!(s.notes.iter().any(|n| n.starts_with("？ 三角不等式（27 組の全部を小数で計算して、反例なし")), "{:#?}", s.notes);
    // 球と、定義の行の球
    pair(city, "B_(X)((1,0),2)", "⦃(x,y)∣abs(x-1)+abs(y)<2⦄");
    pair("d(a,b)=abs(a-b) ; X=(ℝ,d)", "{bar_B_X}(1,2)", "⦃x∣-1<=x<=3⦄");
    pair("d(a,b)=abs(a-b) ; X=(⦃0,1,2,5⦄,d) ; r=2", "B_(X)(1,r)", "⦃0,1,2⦄");
    value(&format!("{city} ; d_(X)((0,0),(1,3))"), 4.0);
    value(&format!("{city} ; P=(1,1) ; d_(X)((0,0),P)"), 2.0);
    error(&format!("{city} ; B_(X)(1,2)"), "点の名前で書いてください");
    error(&format!("{city} ; B_(X)((1,0))"), "中心と半径を書いてください");
}

#[test]
fn relations() {
    laws("a∼b⇔2∣a-b ; P=(⦃1,2,3,6⦄,∼)", "構造 P（関係。元 4 個", &["反射", "対称", "推移"], &[("反対称", "1 ∼ 3 かつ 3 ∼ 1")]);
    note("a∼b⇔2∣a-b ; P=(⦃1,2,3,6⦄,∼)", "類は 2 個: {1, 3}、{2, 6}");
    // 半順序は、順序だけで決めた代数（ハッセ図。文書 32 の BA5）
    assert!(kind("P=(⦃1,2,3,6⦄,∣)").starts_with("ブール代数 P（元 4 個、順序 ∣ から"));
    note("P=(⦃1,2,3,6⦄,∣)", "反射・反対称・推移がそろう（半順序）。比べられない組がある");
    note("P=(⦃2,3,6⦄,∣)", "反射・反対称・推移がそろう（半順序）。比べられない組がある");
    note("P=(⦃1,2,3,6⦄,<=)", "全順序");
    note("a≼b⇔a∣b ; P=(⦃1,2,3,6⦄,≼)", "（半順序）");
    // 順序の記号でも、半順序でなければ壊れた法則を言う
    laws("a≼b⇔abs(a)<=abs(b) ; P=(⦃-1,1,2⦄,≼)", "構造 P（関係。元 3 個", &["反射", "推移"], &[("反対称", "-1 ≼ 1 かつ 1 ≼ -1")]);
    // 推移だけが壊れる（同値関係の 3 つのうち）
    laws("a∼b⇔abs(a-b)<=1 ; P=(⦃1,2,3⦄,∼)", "構造 P", &["反射", "対称"], &[("推移", "1 ∼ 2 と 2 ∼ 3 だが、1 ∼ 3 でない")]);
    // 反射だけ
    laws("P=(⦃1,2⦄,⦃(1,1)⦄)", "構造 P", &["対称", "反対称", "推移"], &[("反射", "a = 2")]);
    laws("P=(⦃1,2,3⦄,<)", "構造 P", &["反対称", "推移"], &[("反射", "a = 1")]);
    // 札の元・名前を付けた組の集まり
    laws("P=(⦃a,b,c⦄,⦃(a,b),(b,c)⦄)", "構造 P", &["反対称"], &[("推移", "a R b と b R c だが、a R c でない")]);
    laws("R=⦃(1,1),(1,2),(2,3)⦄ ; P=(⦃1,2,3⦄,R)", "構造 P", &["反対称"], &[("推移", "1 R 2 と 2 R 3")]);
    error("P=(⦃1,2⦄,∼)", "a ∼ b ⇔ … の行を書いてください");
    error("a∼b⇔2∣a-b ; P=(ℤ,∼)", "有限個の集合にしてください");
}

#[test]
fn families() {
    let three = &["∅ と全体が入る", "2 つの和集合が入る", "2 つの共通部分が入る"];
    laws("T=(⦃1,2,3⦄,⦃∅,⦃1⦄,⦃1,2⦄,⦃1,2,3⦄⦄)", "構造 T（集合の族。点 3 個・集合 4 個", three, &[]);
    laws("O=⦃∅,⦃1⦄,⦃2⦄,⦃1,2,3⦄⦄ ; T=(⦃1,2,3⦄,O)", "構造 T", &[three[0], three[2]], &[(three[1], "{1} ∪ {2} = {1, 2} が入っていない")]);
    laws("T=(⦃1,2,3⦄,⦃∅,⦃1,2⦄,⦃2,3⦄,⦃1,2,3⦄⦄)", "構造 T", &three[..2], &[(three[2], "{1, 2} ∩ {2, 3} = {2} が入っていない")]);
    laws("T=(⦃1,2,3⦄,⦃⦃1⦄,⦃1,2,3⦄⦄)", "構造 T", &three[1..], &[(three[0], "∅ が入っていない")]);
    laws("T=(⦃1,2⦄,⦃∅,⦃1⦄⦄)", "構造 T", &three[1..], &[(three[0], "全体 {1, 2} が入っていない")]);
    laws("X=⦃1,2,3⦄ ; T=(X,{cal_P}(X))", "構造 T（集合の族。点 3 個・集合 8 個", three, &[]);
    note("X=⦃1,2,3⦄ ; T=(X,{cal_P}(X))", "補集合もいつも入る");
    error("T=(⦃1,2⦄,⦃∅,⦃3⦄⦄)", "台に無い点 3");
}

#[test]
fn actions() {
    let laws3 = &["X に閉じている", "単位元は動かさない", "続けて動かす"];
    laws("G=(ℤ/4ℤ,+) ; A=(G,⦃0,1,2,3⦄,(g,x)↦mod(x+g,4))", "構造 A（作用。元 4 個が、4 個の点を動かす", laws3, &[]);
    laws(&format!("{SQUARE} ; A=(D,⦃0,1,2,3⦄,((a,s),k)↦mod(a+(-1)^(s)k,4))"), "構造 A（作用。元 8 個", laws3, &[]);
    // 半回転だけなら、軌道は 2 つ
    note("G=(ℤ/2ℤ,+) ; A=(G,⦃0,1,2,3⦄,(g,x)↦mod(x+2g,4))", "軌道は 2 個: {0, 2}、{1, 3}");
    // 台が ℤ/4ℤ なら余りにそろえる。g を足すのは、2 回で 2 ずれるので ℤ/2ℤ の作用でない
    laws("G=(ℤ/2ℤ,+) ; A=(G,ℤ/4ℤ,(g,x)↦x+g)", "構造 A", &laws3[..2], &[("続けて動かす", "g = 1, h = 1, x = 0")]);
    laws("G=(ℤ/2ℤ,+) ; A=(G,⦃0,1⦄,(g,x)↦1-x)", "構造 A", &[laws3[0]], &[(laws3[1], "e = 0, x = 0")]);
    laws("G=(ℤ/2ℤ,+) ; A=(G,⦃0,1⦄,(g,x)↦x+g)", "構造 A", &[laws3[1]], &[(laws3[0], "1 ・ 1 = 2 が X に入りません")]);
}

/// 図: 反例の升・矢印だけが注意の色。▶ は生成元の道
#[test]
fn pictures() {
    let warn = |s: &Scene| s.lines.iter().filter(|l| l.role == Role::Warn).count();
    let s = scene("G=(ℤ/6ℤ,×)");
    assert_eq!(s.cells.as_ref().map(|c| (c.raster.w, c.raster.h)), Some((6, 6)));
    // 0 の行の 6 升（1 升は 5 点と切れ目）
    assert_eq!((warn(&s), s.lines[0].len()), (1, 36));
    assert_eq!(warn(&scene(Z6)), 0);
    // 台の外の値も、字で見える
    let s = scene("G=(⦃0,1,2⦄,-)");
    assert!(s.cells.as_ref().is_some_and(|c| c.texts.contains(&"-1".to_string()) && c.raster.labels.contains(&"台の外".to_string())));
    // ケイリーの図: 生成元 1 なら 6 本、▶ は 7 コマで 0 に戻る
    let s = scene(&format!(":draw=graph ; :gens=1 ; {Z6}"));
    assert_eq!((s.arrows.len(), s.frames.as_ref().map(|f| f.times.len())), (6, Some(7)));
    assert_eq!(s.frames.as_ref().and_then(|f| f.texts.last().cloned()), Some("5 + 1 = 0".to_string()));
    // 2 と 3: 2 の矢印が 6 本、3 は 2 回で戻るので線 1 層
    let s = scene(&format!(":draw=graph ; :gens=2,3 ; {Z6}"));
    assert_eq!((s.arrows.len(), s.lines.iter().filter(|l| l.role == Role::Main).count()), (6, 1));
    // 2 だけでは 3 個にしか行けない
    note(&format!(":draw=graph ; :gens=2 ; {Z6}"), "行けるのは 3 個（全部は 6 個）");
    // 四角形: 回転の輪が 2 つ
    let s = scene(&format!(":draw=graph ; {SQUARE}"));
    assert_eq!((s.arrows.len(), s.labels.len()), (8, 8));
    // 描かない: 法則の答えだけ
    let s = scene(":draw=none ; G=(ℤ/6ℤ,×)");
    assert!(s.cells.is_none() && s.lines.is_empty() && s.notes.iter().any(|n| n.starts_with("× 逆元")));
    // 関係: 足りない矢印は破線、光る矢印は 2 本
    let s = scene("a∼b⇔abs(a-b)<=1 ; P=(⦃1,2,3⦄,∼)");
    assert_eq!((warn(&s), s.arrows.iter().filter(|a| a.role == Role::Warn).count()), (1, 2));
    // 両向きの組は 1 本の線: 1-2・2-3・1-3 の 3 本と、輪 3 つ
    let s = scene("P=(⦃1,2,3⦄,⦃(1,1),(2,2),(3,3),(1,2),(2,1),(2,3),(3,2),(1,3),(3,1)⦄)");
    assert_eq!((s.arrows.len(), s.lines.len()), (0, 6));
    // 段の図は、間の線を省く: 1-2, 1-3, 2-6, 3-6
    let s = scene("P=(⦃1,2,3,6⦄,∣)");
    assert_eq!((s.arrows.len(), s.lines[0].len()), (0, 12));
    // 集合の族: 囲みは集合の数、足りない集合は破線
    let s = scene("T=(⦃1,2,3⦄,⦃∅,⦃1⦄,⦃2⦄,⦃1,2,3⦄⦄)");
    assert_eq!((s.lines.len(), warn(&s)), (5, 1));
    // 距離: 平面の点は、点と線と距離
    let s = scene("d(p,q)=(p_1-q_1)^(2)+(p_2-q_2)^(2) ; X=(⦃(0,0),(1,0),(2,0)⦄,d)");
    assert_eq!((s.lines.len(), warn(&s)), (3, 1));
}

/// 作用する行の名前（変えたら計算し直す）と、組の行の無いグラフの ⋆・×
#[test]
fn used_rows_and_old_readings() {
    let (c, row) = rows("d(a,b)=abs(a-b) ; S=⦃0,1,2⦄ ; X=(S,d) ; B_(X)(0,2)");
    let used = c.used(&row).unwrap();
    for n in ["X", "S", "d"] {
        assert!(used.contains(&n.to_string()), "{n}: {used:?}");
    }
    let (c, row) = rows("a∼b⇔2∣a-b ; P=(⦃1,2⦄,∼)");
    assert!(c.used(&row).unwrap().iter().any(|n| n.contains('∼')), "{:?}", c.used(&row));
    value("2⋆3", 6.0);
    value("2×3", 6.0);
    assert!(kind("P=(1,2)").starts_with("P の定義") || kind("P=(1,2)").contains("点"));
    assert!(kind("ℤ/6ℤ").starts_with("ℤ/6ℤ（6 個の類"));
}

/// スライダーを動かしても、画素ごとに描く式（GLSL）は変わらない
#[test]
fn sliders_do_not_rebuild_the_shader() {
    let defs = "d(p,q)=abs(p_1-q_1)+abs(p_2-q_2)\nX=(ℝ^(2),d)\nG=(ℤ/nℤ,+)";
    let at = |src: &str, name: &str, v: f64| {
        graph_core::definitions(defs);
        let names = format!("{name},{}", if name == "n" { "r" } else { "n" });
        graph_core::plot(src, &[-4.0, 4.0, -4.0, 4.0, -4.0, 4.0], 60, 40, "t", &[0.0, 5.0], &names, &[v, 0.0, 3.0, 0.0], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0)
            .unwrap_or_else(|_| panic!("{src} が描けない"))
    };
    for (src, name, values) in [("B_(X)((1,0),r)", "r", [0.5, 1.0, 1.3, 2.0, 3.7]), ("B_(X)((r,1),2)", "r", [0.5, 1.0, 1.3, 2.0, 3.7]), ("⦃(x,y)∣x+_(G)y<2⦄", "n", [2.0, 3.0, 5.0, 6.0, 7.0])] {
        let first = at(src, name, 4.0);
        assert!(!first.gpu2d_glsl().is_empty(), "{src}");
        for v in values {
            let g = at(src, name, v);
            assert!(g.gpu2d_glsl() == first.gpu2d_glsl(), "{src}: {name} = {v} で GLSL が変わる\n{}\n{}", g.gpu2d_glsl(), first.gpu2d_glsl());
            assert_ne!(g.gpu2d_values(), first.gpu2d_values(), "{src}: {name} の値が渡っていない");
        }
    }
}
