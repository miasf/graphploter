//! 包含・等しいの主張が、孤立した点・有限集合・曲線だけの部分・端・角を見落として「真」と出さないこと（#387 の 2）。
//! 前は表示範囲の格子の点だけで調べていたので、$A \cup \{(2,0)\} \subseteq A$ のような主張が「成り立つ（真）」になった

use graph_core::equation::{compile_with, Space};
use graph_core::eval::Params;
use graph_core::expand::{install, kind_label, Defs};

const DEFS: &str = "A = ⦃(x,y)∣x^2+y^2≤1⦄\nO = ⦃(x,y)∣x^2+y^2<1⦄\nR = ⦃(x,y)∣x^2+y^2≤2⦄\nQ = ⦃(x,y)∣x^2+y^2<2⦄\nI = ⦃x∣0≤x≤5⦄\nP = (2.03,0.07)";

fn kind(src: &str) -> Result<String, String> {
    let params = Params::new();
    let _d = install(Defs::parse(DEFS, &params));
    compile_with(src, &params, &Space::standard()).map(|p| kind_label().unwrap_or_else(|| p.kind_label()))
}

const PROVED: &str = "成り立つ（真）";
/// 成り立つが、式のままの判定（多項式）では決められない主張
const WAVES: &str = "⦃(x,y)∣sin(x)+y^2≤0.4,0≤x≤1⦄⊆⦃(x,y)∣x≤0.5⦄";
const SAMPLED: &str = "成り立つ（真）（表示範囲の格子で確かめました。反例は見つからなかったが、証明ではない）";

fn all(rows: &[(&str, &str)], test: fn(&str, &str) -> bool) {
    let wrong: Vec<String> = rows
        .iter()
        .filter_map(|(src, want)| match kind(src) {
            Ok(k) if test(&k, want) => None,
            r => Some(format!("{src}: {r:?}（{want}）")),
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// 偽になる主張と、文に出る反例
#[test]
fn missed_points_refute() {
    all(
        &[
            // issue の例と、有限集合・名前の点・等しい・逆向き・鎖
            ("A∪⦃(2,0)⦄⊆A", "(2, 0) は左にあって"),
            ("A∪⦃(2.03,0.07)⦄⊆A", "(2.03, 0.07) は左にあって"),
            ("A∪⦃P⦄⊆A", "(2.03, 0.07)"),
            ("A⊆A∪⦃(2.03,0)⦄=A", "2 つ目の = が成り立ちません（(2.03, 0) は左にあって"),
            ("O⊆A=A∪⦃(2.03,0)⦄", "2 つ目の = が成り立ちません（(2.03, 0) は右にあって"),
            ("A⊇A∪⦃(2.03,0)⦄", "(2.03, 0) は右にあって"),
            ("O⊆A∪⦃(2.03,0)⦄⊆A", "2 つ目の ⊆"),
            // 条件で書いた孤立した点
            ("⦃(x,y)∣x^2+y^2≤1∨(x=2.03∧y=0.07)⦄⊆A", "(2.03, 0.07)"),
            ("⦃(x,y)∣x^2+y^2≤1∨(x-2.03)^2+(y-0.07)^2=0⦄⊆A", "(2.03, 0.07)"),
            ("⦃(x,y)∣x^2+y^2≤1∨(x-2.03)^2+(y-0.07)^2≤0⦄⊆A", "(2.03, 0.07)"),
            // 格子のマスより小さい円板・小さい円
            ("⦃(x,y)∣x^2+y^2≤1∨(x-3.03)^2+(y-0.07)^2≤0.0001⦄⊆A", "は左にあって"),
            ("⦃(x,y)∣x^2+y^2≤1∨(x-3.03)^2+(y-0.07)^2=0.0001⦄⊆A", "は左にあって"),
            // 線分・曲線だけの部分（端を含まない線分も）
            ("A∪⦃(x,y)∣y=0.07,2.01≤x≤2.05⦄⊆A", "0.07) は左にあって"),
            ("⦃(x,y)∣x^2+y^2≤1∨(y=0.07∧2.01<x∧x<2.05)⦄⊆A", "(2.03, 0.07)"),
            ("A∪⦃(x,y)∣x^2+y^2=1.21⦄⊆A", "は左にあって"),
            ("⦃(x,y)∣x^2+y^2=2.0449⦄⊆A", "は左にあって"),
            // 除いた 1 点・除いた線
            ("A⊆A∖⦃(0.05,0.07)⦄", "(0.05, 0.07)"),
            ("A⊆⦃(x,y)∣x^2+y^2≤1,x≠0.05⦄", "(0.05,"),
            // 端: 閉じた円板と開いた円板（半径 √2 は格子の点を通らない）
            ("R⊆Q", "は左にあって"),
            ("Q⊆R=Q", "は左にあって"),
            // 角だけがはみ出す
            ("⦃(x,y)∣0≤x≤1.03,0≤y≤1.03⦄⊆⦃(x,y)∣x+y<2.06⦄", "(1.03, 1.03)"),
            // 1 次元: 端・孤立した点・狭い開区間
            ("⦃x∣x^2≤2⦄⊆⦃x∣x^2<2⦄", "1.414"),
            ("⦃x∣0≤x≤1∨x=2.0301⦄⊆[0,1]", "2.0301"),
            ("⦃x∣0≤x≤1∨(2.0301<x∧x<2.0303)⦄⊆[0,1]", "2.0302"),
            ("I∪⦃7.0001⦄⊆I", "7.0001"),
        ],
        |k, want| k.starts_with("成り立たない（偽）") && k.contains(want),
    );
}

/// 3 次元の孤立した点・曲線
#[test]
fn missed_points_in_space() {
    let ball = "⦃(x,y,z)∣x^2+y^2+z^2≤1⦄";
    for extra in ["⦃(2.03,0,0.07)⦄", "⦃(x,y,z)∣x=2.03,y=0.01,z=0.07⦄", "⦃(x,y,z)∣x^2+y^2=1.3,z=0.07⦄"] {
        let k = kind(&format!("{ball}∪{extra}⊆{ball}")).unwrap();
        assert!(k.starts_with("成り立たない（偽）"), "{extra}: {k}");
    }
}

/// 式の形・有限集合・区間で証明できる主張は、何も付けない「真」
#[test]
fn proved_claims_stay_strong() {
    all(
        &[
            ("A⊆A", PROVED),
            ("A⊆A=A", PROVED),
            ("A⊆A∪⦃(2,0)⦄", PROVED),
            ("A∩R⊆A", PROVED),
            ("A∖R⊆A", PROVED),
            ("A∪⦃(0.5,0)⦄⊆A", PROVED),
            ("A⊆A∪⦃(0.5,0)⦄=A", PROVED),
            ("A∩R⊆R∪O", PROVED),
            ("∅⊆A", PROVED),
            ("⦃1,2⦄⊆I", PROVED),
            ("⦃1,2⦄∪⦃3⦄⊆⦃1,2,3⦄", PROVED),
            ("[0,1]⊊[0,2]", PROVED),
            ("ℕ⊆ℤ⊆ℝ", PROVED),
            ("⦃1,2⦄⊄⦃1⦄", PROVED),
        ],
        |k, want| k == want,
    );
}

/// 本当に成り立つ主張に、数値の誤差で偽の反例を出さない。多項式の条件は式のまま証明し、証明できていないものは、そう書く
#[test]
fn true_claims_are_not_refuted() {
    all(
        &[
            ("O⊆A", PROVED),
            ("A⊆R", PROVED),
            ("Q⊆R", PROVED),
            // 数直線の集合は、格子でなく端で比べる（文書 26 の SN12）
            ("⦃x∣x^2≤2⦄⊆⦃x∣abs(x)≤sqrt(2)⦄⊆⦃x∣x^2≤2⦄", PROVED),
            ("⦃x∣x^2<2⦄⊆⦃x∣abs(x)<sqrt(2)⦄⊆⦃x∣x^2<2⦄", PROVED),
            ("⦃(x,y)∣y=x^2⦄⊆⦃(x,y)∣y≥0⦄", PROVED),
            // 境目の値が 0 からほとんど動かない式（2 乗・4 乗）
            ("⦃(x,y)∣(x^2+y^2-1)^2≤0⦄⊆⦃(x,y)∣x^2+y^2=1⦄", PROVED),
            ("⦃(x,y)∣(x^2+y^2-2)^4≤0⦄⊆⦃(x,y)∣x^2+y^2=2⦄", PROVED),
            ("⦃(x,y)∣x^2+y^2=2⦄⊆⦃(x,y)∣(x^2+y^2-2)^2=0⦄⊆⦃(x,y)∣x^2+y^2=2⦄", PROVED),
            // 角が同じ所にある 2 通りの書き方
            ("⦃(x,y)∣abs(x)+abs(y)≤sqrt(3)⦄⊆⦃(x,y)∣x+y≤sqrt(3)⦄", PROVED),
            ("⦃(x,y)∣max(abs(x),abs(y))≤sqrt(3)⦄⊆⦃(x,y)∣-sqrt(3)≤x≤sqrt(3),-sqrt(3)≤y≤sqrt(3)⦄", PROVED),
            // 接する円
            ("⦃(x,y)∣(x-0.5)^2+y^2≤0.25⦄⊆A", PROVED),
            // 式のまま決められないもの
            (WAVES, SAMPLED),
        ],
        |k, want| k == want,
    );
}

/// 点がまったく見つからない左の集合は、今までどおり確かめない。曲線だけの集合は、曲線の上の点で確かめる
#[test]
fn nothing_to_check() {
    let e = kind("⦃(x,y)∣x*ln(x)≥100⦄⊆⦃(x,y)∣x>29⦄").unwrap_err();
    assert!(e.contains("確かめられません"), "{e}");
    // 表示範囲に点が無くても、式のまま偽と決まる
    assert!(kind("⦃(x,y)∣x>100⦄⊆A").unwrap().starts_with("成り立たない（偽）"));
    // 空の集合だと式のまま分かれば、真
    assert_eq!(kind("⦃(x,y)∣x^2+y^2≤-1⦄⊆A").unwrap(), PROVED);
    assert_eq!(kind("⦃(x,y)∣x^2+y^2=1.9⦄⊆R").unwrap(), PROVED);
    // 和集合の一部だけ見つからないときは、その事を書く
    let k = kind("O∪⦃(x,y)∣x*ln(x)≥100⦄⊆⦃(x,y)∣x^2+y^2≤1∨x>29⦄").unwrap();
    assert!(k.contains("左の集合の一部は、表示範囲に点が見つからず調べていません") && k.contains("証明ではない"), "{k}");
}

/// ⊄・⊊ の文: 反例が見つかって真なら「証明ではない」と書かない。標本だけで偽なら書く
#[test]
fn negated_relations() {
    let k = kind("A⊄O").unwrap();
    assert!(k.starts_with("成り立つ（真）") && !k.contains("証明ではない"), "{k}");
    assert_eq!(kind("O⊄A").unwrap(), "成り立たない（偽）: 左は右に含まれます");
    let k = kind(&WAVES.replace('⊆', "⊄")).unwrap();
    assert!(k.starts_with("成り立たない（偽）: 左は右に含まれます") && k.contains("証明ではない"), "{k}");
    let k = kind("A⊊A∪⦃(2.03,0)⦄").unwrap();
    assert_eq!(k, PROVED);
    let k = kind("A⊊A").unwrap();
    assert_eq!(k, "成り立たない（偽）: 左と右が等しい集合です（真部分集合ではありません）");
}

/// 主張の行は打つたびに計算するので、点を足しても短い時間で終わる
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間だけを測る（--features timing）")]
fn searching_is_fast() {
    for src in ["O⊆A", "⦃(x,y,z)∣x^2+y^2+z^2≤1,x+y≤1,z≥0⦄⊆⦃(x,y,z)∣abs(x)≤1,abs(y)≤1,abs(z)≤1⦄"] {
        let t = std::time::Instant::now();
        kind(src).unwrap();
        let ms = t.elapsed().as_secs_f64() * 1e3;
        println!("{src}: {ms:.1} ms");
        assert!(ms < 1500.0, "{src}: {ms:.1} ms");
    }
}

/// 同じ点の集合を別の式で書いたもの。小数で比べると、境目のすぐそばの点が 0 に見える（$(x^2+y^2-4)^6$ は円から 0.01 離れても $10^{-12}$）
#[test]
fn same_set_by_another_equation() {
    let never_false = [
        "⦃(x,y)∣(x^2+y^2-4)^6=0⦄=⦃(x,y)∣x^2+y^2=4⦄",
        "⦃(x,y)∣x^2+y^2=4⦄=⦃(x,y)∣(x^2+y^2-4)^6=0⦄",
        "⦃(x,y)∣(x-y)^8=0⦄⊆⦃(x,y)∣x=y⦄",
        "⦃(x,y)∣(x^2+y^2-1)^4≤0⦄⊆⦃(x,y)∣x^2+y^2≤1⦄",
        "⦃(x,y)∣x^2+y^2<0⦄=∅",
        "⦃(x,y)∣e^(x+y)=0⦄=∅",
    ];
    let bad: Vec<String> = never_false.iter().map(|s| (s, kind(s))).filter(|(_, k)| !matches!(k, Ok(k) if k.contains("真"))).map(|(s, k)| format!("{s}: {k:?}")).collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    // 本当に違うもの
    all(
        &[
            ("⦃(x,y)∣(x^2+y^2-4)^6=0⦄=⦃(x,y)∣x^2+y^2=1⦄", "偽"),
            ("⦃(x,y)∣(x^2+y^2-4)^6≤0.0001⦄⊆⦃(x,y)∣x^2+y^2=4⦄", "偽"),
            ("⦃(x,y)∣x^2+y^2≤0⦄=∅", "偽"),
            ("⦃(x,y)∣e^(x+y)=1⦄=∅", "偽"),
            ("⦃(x,y)∣(x-y)^8=0⦄⊆⦃(x,y)∣x=2y⦄", "偽"),
        ],
        |k, want| k.contains(want),
    );
}

/// ほんの少しだけはみ出す（格子では見つからない）主張を、証明つきの「真」にしない
#[test]
fn near_misses_are_not_proved() {
    for src in [
        "A⊆⦃(x,y)∣x^2+y^2≤0.999999999⦄",
        "⦃(x,y)∣x^2+y^2≤1.000000001⦄⊆A",
        "⦃(x,y)∣x^2+y^2≤1⦄⊆⦃(x,y)∣x+y≤1.4142135⦄",
        "⦃(x,y)∣(x^2+y^2-4)^6≤10^(-30)⦄⊆⦃(x,y)∣x^2+y^2=4⦄",
        "⦃(x,y)∣x^2+y^2=1⦄⊆⦃(x,y)∣(x-0.6)^2+(y-0.8)^2>0⦄",
        "⦃(x,y)∣x^2+y^2≤0.000001⦄=⦃(0,0)⦄",
        // 値の無い点は入らない
        "A⊆⦃(x,y)∣x/x=1⦄",
        "A⊆⦃(x,y)∣1/x≠0⦄",
        "A⊆⦃(x,y)∣1/abs(x)≥0⦄",
        "A⊆⦃(x,y)∣sqrt(x)≥0⦄",
        "A⊆⦃(x,y)∣ln(x^2)<5⦄",
        "A⊆⦃(x,y)∣0*ln(x)=0⦄",
        "A⊆⦃(x,y)∣(x^2-y^2)/(x-y)=x+y⦄",
    ] {
        let k = kind(src);
        assert!(!matches!(&k, Ok(k) if k == PROVED), "{src}: {k:?}");
        println!("{src}: {k:?}");
    }
}
