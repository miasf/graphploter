//! 外積代数の行（文書 40 の EA1・EA2。`core/src/exterior.rs`）。答えは手計算。式は計算エンジンの文（latexToText の出力）
//!
//! 流すのは `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(exterior_algebra)' < /dev/null`

use graph_core::equation::{Plot, Space};
use graph_core::eval::Params;
use graph_core::scene::{Act, Scene, Write};
use graph_core::views::{look, Look};
use num_complex::Complex64;

/// 行の集まり（` ;; ` 区切り）と、スライダー
#[derive(Clone)]
struct Page {
    rows: Vec<String>,
    params: Params,
}

fn page(rows: &str) -> Page {
    Page { rows: rows.split(";;").map(|r| r.trim().to_string()).filter(|r| !r.is_empty()).collect(), params: Params::new() }
}

impl Page {
    fn with(mut self, name: &str, v: f64) -> Page {
        self.params.insert(name.into(), Complex64::new(v, 0.0));
        self
    }

    /// 画面と同じ入口で読む
    fn try_look(&self, row: &str) -> Result<Look, String> {
        let mut r = [row.to_string()];
        let mut rows = self.rows.clone();
        rows.push(row.to_string());
        let _d = graph_core::generic::install(&rows.join("\n"), &mut r, &self.params)?;
        look(&r[0], &self.params, &Space::standard(), [-6.0, 6.0, -6.0, 6.0, -6.0, 6.0], true, "")
    }

    #[track_caller]
    fn look(&self, row: &str) -> Look {
        self.try_look(row).unwrap_or_else(|e| panic!("{row}: {e}"))
    }

    #[track_caller]
    fn kind(&self, row: &str) -> String {
        self.look(row).kind
    }

    #[track_caller]
    fn scene(&self, row: &str) -> Scene {
        match self.look(row).plot {
            Plot::Scene(s) => *s,
            _ => panic!("{row} は絵でない"),
        }
    }

    /// 種類の文と注の全部
    #[track_caller]
    fn all(&self, row: &str) -> String {
        let l = self.look(row);
        let notes = if let Plot::Scene(s) = &l.plot { s.notes.join(" / ") } else { String::new() };
        format!("{} / {notes}", l.kind)
    }

    /// 厳密値（LaTeX）
    #[track_caller]
    fn exact(&self, row: &str) -> String {
        let names: Vec<String> = self.params.keys().cloned().collect();
        let values: Vec<f64> = names.iter().flat_map(|n| [self.params[n].re, 0.0]).collect();
        let mut rows = self.rows.clone();
        rows.push(row.to_string());
        let r = graph_core::exact_eval(row, &rows.join("\n"), &names.join(","), &values, "", 0.0);
        assert!(r.status() == 1, "{row} の厳密値が出ない: {}", r.reason());
        // 描く道でも読める
        self.look(row);
        r.latex().replace("\\left", "").replace("\\right", "").replace("\\,", "").replace("\\wedge ", "∧").replace("\\otimes ", "⊗").replace("e_{1}", "e1").replace("e_{2}", "e2").replace("e_{3}", "e3").replace("e_{4}", "e4").replace("e_{5}", "e5")
    }

    #[track_caller]
    fn holds(&self, row: &str) {
        let k = self.kind(row);
        assert!(k.starts_with("成り立つ（真）"), "{row}（{:?}）が真でない: {k}", self.rows);
    }

    #[track_caller]
    fn fails(&self, row: &str) {
        let k = self.kind(row);
        assert!(k.starts_with("成り立たない（偽）"), "{row}（{:?}）が偽でない: {k}", self.rows);
    }

    /// 条件で答える行
    #[track_caller]
    fn when(&self, row: &str, condition: &str) {
        let k = self.kind(row);
        assert!(k.contains(&format!("{condition} のときだけ成り立つ")), "{row}: 「{k}」に「{condition}」が無い");
    }

    #[track_caller]
    fn refused(&self, row: &str, part: &str) {
        match self.try_look(row) {
            Ok(l) => panic!("{row} は断るはず: {}", l.kind),
            Err(e) => has(&e, part),
        }
    }
}

#[track_caller]
fn has(text: &str, part: &str) {
    assert!(text.contains(part), "「{text}」に「{part}」が無い");
}

#[track_caller]
fn lacks(text: &str, part: &str) {
    assert!(!text.contains(part), "「{text}」に「{part}」がある");
}

// ---- 変えてはいけないもの（文書 40 の D3〜D5） ----

/// 外積の行が同じ一覧にあっても無くても、今までの読みのまま
#[test]
fn other_meanings_of_the_sign_stay() {
    // 文（種類の文の頭）は、外積を足す前の版で出たもの
    let rows = [
        ("", "p∧q", "命題論理の式（変数 p, q）"),
        ("", "p∧q⇒p", "命題論理の式（変数 p, q）"),
        ("", "x>0∧y>0", "不等式の領域（2 本）"),
        ("", "x>0∧y<x", "不等式の領域（2 本）"),
        ("", "x∧y", "命題論理の式（変数 x, y）"),
        ("", "u∧v", "命題論理の式（変数 u, v）"),
        ("A_(n)=[0,1/n]", "@bigcap(i; 1<=i<=3) A_(i)", "像集合（数直線・近似）"),
        ("", "dx∧dy", "2 次の微分形式 dx∧dy"),
        ("", "dy∧dx=-dx∧dy", "成り立つ（真）。どの点でも、係数の差が全部 0"),
        ("{omega} =x dy-y dx", "d {omega}", "2 次の微分形式 2 dx∧dy"),
        ("A=⟦1,2;3,4⟧", "A⊗A", "4×4 の行列"),
        ("", "E_12", "2×2 の行列"),
        ("", "y=e^(x)", "y = f(x, z)"),
        ("K=(⦃0,1⦄,∧,∨,¬,0,1)", "1∧0", "z = f(x, y)"),
        ("", "f(x,y)=x∧y", "f の定義（0・1 の値の 4 点（2 変数の立方体））"),
        ("A=⟦3,1;1,2⟧", "@det (A)=5", "成り立つ（真）"),
        ("{Lambda} (x)=x^(2)", "{Lambda} (3)", "z = f(x, y)"),
        ("{Lambda} =⟦1,0;0,2⟧", "{Lambda} ^(2)", "行列の列ベクトル"),
    ];
    for (defs, row, kind) in rows {
        assert_eq!(page(defs).kind(row), kind, "{row}");
        // 外積の行と並べても同じ（e_1 を決めた行は無い）
        assert_eq!(page(&format!("{defs};;{{eta}}=e_1∧e_2;;s=(1,2)")).kind(row), kind, "{row}（外積の行と並べて）");
    }
    // 記号の書き方の ⋁・⋀ と同じ名前の列
    assert_eq!(page("a_(n)=1/n").kind("a_1+a_2"), "z = f(x, y)");
}

/// 数のベクトルの u∧v は、平面で数・空間で 3 成分のまま（保存したグラフがある）
#[test]
fn numbers_from_two_vectors_stay() {
    let p = page("u=(3,1);;v=(1,2)");
    for (row, value) in [("u∧v", "5"), ("2 u∧v+1", "11"), ("v∧u", "-5"), ("(3,1)∧(1,2)", "5")] {
        assert_eq!(p.exact(row), value, "{row}");
        assert!(p.kind(row).starts_with("z = f(x, y)"), "{row}");
    }
    p.holds("u∧v=5");
    p.fails("u∧v=4");
    p.holds("u∧v=-v∧u");
    assert!(p.kind("c=u∧v").starts_with("c の定義"));
    assert!(p.kind("y=(u∧v) x").starts_with("y = f(x, z)"));
    let p = page("u=(1,2,3);;v=(4,5,6)");
    assert_eq!(p.exact("u∧v"), "(-3,6,-3)");
    assert!(p.kind("c=u∧v").starts_with("c の定義（ベクトル）"));
    let p = page("{vec_u}=(1,2);;{vec_v}=(3,4)");
    assert_eq!(p.exact("{vec_u} ∧ {vec_v}"), "-2");
    // 数のベクトルの ⊗ も、4 成分のまま
    assert_eq!(page("u=(1,2);;v=(3,4)").exact("u⊗v"), "(3,4,6,8)");
}

/// 値の行には、外積の形を書き足す
#[test]
fn the_shape_is_written_beside_the_number() {
    has(&page("u=(3,1);;v=(1,2)").kind("u∧v"), "5 e₁∧e₂");
    has(&page("u=(3,1);;v=(1,2)").kind("c=v∧u"), "−5 e₁∧e₂");
    let k = page("u=(1,2,3);;v=(4,5,6)").kind("u∧v");
    has(&k, "−3 e₁∧e₂ − 6 e₁∧e₃ − 3 e₂∧e₃");
    has(&k, "(e₂∧e₃, e₃∧e₁, e₁∧e₂)");
}

// ---- 元と ∧ の見分け（D3・D4） ----

#[test]
fn elements_are_shown_in_order() {
    let p = page("{xi} =2e_1∧e_3-ke_2∧e_5");
    assert_eq!(p.exact("{xi} =2e_1∧e_3-ke_2∧e_5"), "2e1∧e3-ke2∧e5");
    // ξ∧ξ = 2·(2)(−k) e₁∧e₃∧e₂∧e₅ = 4k e₁∧e₂∧e₃∧e₅
    assert_eq!(p.exact("{xi} ∧ {xi}"), "4ke1∧e2∧e3∧e5");
    assert_eq!(p.exact("{xi} ^(∧2)"), "4ke1∧e2∧e3∧e5");
    for (row, want) in [
        ("e_1∧e_2", "e1∧e2"),
        ("e_4∧e_2", "-e2∧e4"),
        ("e_3∧e_1∧e_2", "e1∧e2∧e3"),
        ("e_2∧e_1∧e_2", "0"),
        ("(2e_1-e_3)∧(e_2+te_3)", "2e1∧e2+2te1∧e3+e2∧e3"),
        ("(e_1+e_2)∧(e_1-e_2)", "-2e1∧e2"),
        ("e_1∧-e_2", "-e1∧e2"),
        ("(2+e_1)∧(1+e_2)", "2+e1+2e2+e1∧e2"),
        ("(e_1+e_2)^(∧0)", "1"),
        ("((1)/(2))e_1∧e_2+((1)/(3))e_2∧e_1", "\\frac{1}{6}e1∧e2"),
        ("{vec_e}_1∧{vec_e}_2", "e1∧e2"),
        ("⟦3;1⟧ ∧ ⟦1;2⟧", "5e1∧e2"),
    ] {
        assert_eq!(page("").exact(row), want, "{row}");
    }
    // e₁₂ は 12 番目
    assert_eq!(page("").exact("e_12∧e_3"), "-e_{3}∧e_{12}".replace("e_{3}", "e3"));
}

#[test]
fn the_type_decides_the_sign() {
    // 決めた e_1 があれば、それ
    let own = page("e_1=(1,1);;e_2=(1,3)");
    assert_eq!(own.exact("e_1∧e_2"), "2");
    // 4 次元の数のベクトル
    let p = page("u=(1,2,3,4);;v=(4,5,6,7);;w=(1,0,0,0)");
    assert_eq!(p.exact("u∧v"), "-3e1∧e2-6e1∧e3-9e1∧e4-3e2∧e3-6e2∧e4-3e3∧e4");
    assert_eq!(p.exact("w∧w"), "0");
    assert_eq!(p.exact("w∧e_2"), "e1∧e2");
    // 空間の 3 本（値は det = −3）
    assert_eq!(page("u=(1,2,3);;v=(4,5,6);;w=(7,8,10)").exact("u∧v∧w"), "-3e1∧e2∧e3");
    // ベクトルと決めていない文字・形式・違う次元・無い基底
    page("u=(1,2)").refused("u∧s", "ベクトルなら");
    page("u=(1,2)").refused("u∧dx", "ベクトルと微分形式");
    page("u=(1,2);;v=(1,2,3,4)").refused("u∧v", "2 次元の空間の元と 4 次元");
    page("V=ℝ^(4)").refused("e_5∧e_1", "e₅ は、4 次元");
    // 束縛されていない文字は、スライダーを足せる
    let s = page("").scene("a e_1∧e_2");
    assert!(matches!(&s.actions[0].what, Act::AddRows(v) if v == &["a=1"]), "{:?}", s.actions);
    assert!(page("").with("a", 2.0).scene("a e_1∧e_2").actions.is_empty());
}

/// 決めていない写像を、数と思って掛けない。前から絵のある剰余の組は、そのまま
#[test]
fn unknown_maps_are_not_numbers() {
    let p = page("");
    p.refused("T(e_1)∧T(e_2)", "T が決まっていません");
    p.refused("Ae_1∧Ae_2", "A が決まっていません");
    p.refused("conj(f) (e_1∧e_2)", "f が決まっていません");
    // 小文字・スライダーは数
    assert_eq!(p.exact("ae_1∧be_2"), "a be1∧e2");
    assert_eq!(page("").with("A", 2.0).exact("Ae_1∧e_2"), "Ae1∧e2");
    has(&p.kind("(ℤ/2ℤ)^(2)"), "4 個の類");
}

#[test]
fn sliders_stay_letters_and_show_the_value_now() {
    let p = page("u=(a,1);;v=(1,b)").with("a", 3.0).with("b", 2.0);
    let all = p.all("u∧v+0 e_1∧e_2");
    has(&all, "(ab − 1) e₁∧e₂");
    has(&all, "今の値では 5 e₁∧e₂");
    // 使ったスライダーを数える（動かすと計算し直される）
    let used = p.look("u∧v+0 e_1∧e_2").used_params;
    assert_eq!(used, ["a", "b"]);
}

// ---- 等式の真偽（D9） ----

#[test]
fn equalities_are_decided() {
    let p = page("u=(3,1);;v=(1,2);;{xi} =e_1∧e_2+e_3∧e_4");
    for yes in [
        "e_4∧e_2=-e_2∧e_4",
        "u∧v=5 e_1∧e_2",
        "{xi} ^(∧2)=2e_1∧e_2∧e_3∧e_4",
        "{xi} ∧ {xi} ∧ {xi} =0",
        "(e_1+e_2)∧e_2=e_1∧e_2",
        "{xi} ≠0",
        "(ae_1+be_2)∧(ce_1+de_2)=(a d-b c)e_1∧e_2",
        "e_1∧e_2=0+e_1∧e_2=-e_2∧e_1",
        "u=3e_1+e_2",
        "0 e_1∧e_2=0",
    ] {
        p.holds(yes);
    }
    for no in [
        "e_4∧e_2=e_2∧e_4",
        "u∧v=4 e_1∧e_2",
        "{xi} ^(∧2)=0",
        "{xi} ∧ {xi} =e_1∧e_2∧e_3∧e_4",
        "(e_1+e_2)∧e_2=e_1",
        "e_1∧e_2≠-e_2∧e_1",
        "(ae_1+be_2)∧(ce_1+de_2)=(a d-b c)e_1∧e_2+e_1∧e_3",
        "e_1∧e_2=-e_2∧e_1=e_1∧e_3",
        "u=3e_1-e_2∧e_1",
        "e_1∧e_2=1",
    ] {
        p.fails(no);
    }
}

#[test]
fn letters_give_a_condition() {
    let p = page("");
    p.when("t e_1∧e_2=0", "t = 0");
    p.when("t e_1∧e_2=(2t+4) e_1∧e_2", "t = −4");
    p.when("t e_1∧e_2=t^(2)e_1∧e_2", "t² − t = 0");
    p.when("(ae_1+be_2)∧(ce_1+de_2)=(a d+b c)e_1∧e_2", "bc = 0");
    // 2 つの条件が両立する値は t = 1 だけ
    p.when("t^(2)e_1∧e_2+t e_1∧e_3=e_1∧e_2+e_1∧e_3", "t = 1");
    p.fails("t^(2)e_1∧e_2+t e_1∧e_3=e_1∧e_2+2e_1∧e_3");
    // どの実数でも 0 にならない
    p.fails("(t^(2)+1) e_1∧e_2=0");
    p.fails("(t^(2)+1) e_1∧e_2=t e_1∧e_2");
    // スライダーがあれば、今の値の答えも
    has(&page("").with("t", 0.0).kind("t e_1∧e_2=0"), "今の値（t = 0）では真");
    has(&page("").with("t", 2.0).kind("t e_1∧e_2=0"), "今の値（t = 2）では偽");
}

#[test]
fn roots_and_functions_in_the_coefficients() {
    let p = page("");
    p.holds("sqrt(2)e_1∧sqrt(2)e_2=2e_1∧e_2");
    p.fails("sqrt(2)e_1∧sqrt(3)e_2=3e_1∧e_2");
    p.holds("(cos(t)e_1+sin(t)e_2)∧(-sin(t)e_1+cos(t)e_2)=e_1∧e_2");
    p.fails("(cos(t)e_1+sin(t)e_2)∧(sin(t)e_1+cos(t)e_2)=e_1∧e_2");
    assert_eq!(p.exact("sqrt(2)e_1∧sqrt(8)e_2"), "4e1∧e2");
    // 0 になる項は出さない
    assert_eq!(p.exact("e_1∧e_2+(sqrt(2)^(2)-2)e_1∧e_3"), "e1∧e2");
}

/// 番号の文字は、どの番号でも
#[test]
fn letters_for_indices() {
    let p = page("");
    p.holds("e_(i)∧e_(j)=-e_(j)∧e_(i)");
    p.holds("e_(i)∧e_(i)=0");
    p.holds("e_(i)∧e_(j)∧e_(k)=e_(j)∧e_(k)∧e_(i)");
    p.fails("e_(i)∧e_(j)=e_(j)∧e_(i)");
    p.fails("e_(i)∧e_(j)=0");
    p.fails("e_(i)∧e_(j)∧e_(k)=e_(j)∧e_(i)∧e_(k)");
    // 番号 1 を含む式は、i = 1 だけが違う
    p.fails("e_1∧e_(i)=0");
}

// ---- 𝔽_p ----

#[test]
fn finite_fields() {
    let two = page("V={vec_F}_2^(3);;u=(1,1,0);;v=(0,1,1)");
    has(&two.kind("V={vec_F}_2^(3)"), "3 次元の空間 𝔽₂³");
    // 入れ替えても同じなのに、自乗は 0
    two.holds("e_1∧e_2=e_2∧e_1");
    two.holds("(e_1+e_2)∧(e_1+e_2)=0");
    two.holds("e_1∧e_2+e_1∧e_2=0");
    two.holds("@forall(a∈V) @forall(b∈V) a∧b=b∧a");
    assert_eq!(two.exact("u∧v"), "e1∧e2+e1∧e3+e2∧e3");
    two.fails("e_1∧e_2=0");
    two.fails("e_1∧e_2=e_1∧e_3");
    two.fails("@forall(a∈V) @forall(b∈V) a∧b=0");
    // 次数と番号は、2 で割った余りにしない
    assert_eq!(two.exact("@dim {Lambda} ^(2)V"), "3");
    assert_eq!(two.exact("e_2∧e_3"), "e2∧e3");
    // 文字は 𝔽₂ の元を動く: t² = t
    two.holds("t^(2)e_1∧e_2=t e_1∧e_2");
    let five = page("V={vec_F}_5^(3)");
    five.holds("3e_1∧e_2+2e_1∧e_2=0");
    five.holds("((1)/(2))e_1∧e_2=3e_1∧e_2");
    five.fails("3e_1∧e_2+3e_1∧e_2=0");
    five.fails("e_1∧e_2=e_2∧e_1");
    five.when("t^(2)e_1∧e_2=t e_1∧e_2", "t = 0・1");
    five.when("t^(2)e_1∧e_2=4e_1∧e_2", "t = 2・3");
    five.fails("t^(2)e_1∧e_2=2e_1∧e_2");
    page("V=(ℤ/5ℤ)^(3)").holds("3e_1∧e_2+2e_1∧e_2=0");
    page("V={vec_F}_2^(3)").refused("((1)/(2))e_1∧e_2", "0 では割れません");
}

#[test]
fn only_prime_fields() {
    page("").refused("V={vec_F}_6^(3)", "素数");
    page("").refused("V={vec_F}_4^(2)", "素数");
}

// ---- 重ねた ∧・次元・所属・⊗ ----

#[test]
fn repeated_products() {
    let p = page("v_1=(1,0,0);;v_2=(1,1,0);;v_3=(1,1,2)");
    for row in ["@bigcap(i; 1<=i<=3) v_(i)", "v_1∧v_2∧…∧v_(3)", "v_1∧…∧v_3", "v_1∧v_2∧v_3", "@bigcap(i; i∈⦃1,2,3⦄) v_(i)"] {
        assert_eq!(p.exact(row), "2e1∧e2∧e3", "{row}");
    }
    assert_eq!(p.exact("@bigcap(i; i∈⦃2,1,3⦄) v_(i)"), "-2e1∧e2∧e3");
    // 0 個の外積は 1
    assert_eq!(p.exact("@bigcap(i; 1<=i<=0) v_(i)"), "1");
    assert_eq!(p.clone().with("n", 2.0).exact("v_1∧…∧v_(n)"), "e1∧e2");
    assert_eq!(p.clone().with("n", 3.0).exact("@bigcap(i; 1<=i<=n) v_(i)"), "2e1∧e2∧e3");
    p.refused("@bigcap(i; 1<=i<=n) v_(i)", "n の値を決めて");
    p.refused("v_1∧…∧v_(n)", "n の値を決めて");
    // 数列で決めたベクトル: 列 (1,1,1)・(2,1,4)・(3,1,9) の行列式は 5 − 16 + 9 = −2
    let seq = page("v_(n)=(n,1,n^(2))");
    assert_eq!(seq.exact("@bigcap(i; 1<=i<=3) v_(i)"), "-2e1∧e2∧e3");
    // 写像の値の並び
    let t = page("A=⟦3,1;1,2⟧;;T(v)=A v");
    assert_eq!(t.exact("@bigcap(i; 1<=i<=2) T e_(i)"), "5e1∧e2");
}

#[test]
fn dimensions() {
    let p = page("V=ℝ^(4)");
    for (row, want) in [
        ("@dim {Lambda} ^(2)ℝ^(7)", "21"),
        ("@dim {Lambda} ^(3)(ℝ^(7))", "35"),
        ("@dim {Lambda} (ℝ^(3))", "8"),
        ("@dim {Lambda} V", "16"),
        ("@dim ( {Lambda} ^(2)V)", "6"),
        ("@dim @wedgepow(2) V", "6"),
        ("@dim {Lambda} ^(5)V", "0"),
        ("@dim {Lambda} ^(0)V", "1"),
        ("@dim V^(⊗3)", "64"),
        ("@dim V⊗V", "16"),
        ("@dim V", "4"),
        ("2 @dim {Lambda} ^(2)V+1", "13"),
        // 桁があふれない: 2^100
        ("@dim {Lambda} (ℝ^(100))", "1267650600228229401496703205376"),
    ] {
        assert_eq!(p.exact(row), want, "{row}");
    }
    p.holds("@dim {Lambda} V=16");
    p.holds("@dim {Lambda} ^(2)V=@dim {Lambda} ^(2)V");
    p.fails("@dim {Lambda} V=8");
    p.fails("@dim {Lambda} ^(1)V=@dim {Lambda} ^(2)V");
    assert_eq!(page("V=ℝ^(n)").with("n", 5.0).exact("@dim {Lambda} ^(2)V"), "10");
    p.refused("@dim T(V)", "無限次元");
}

#[test]
fn membership() {
    let p = page("V=ℝ^(4);;{xi} =e_1∧e_2+e_3∧e_4;;u=(1,2,3,4)");
    for yes in ["{xi} ∈ {Lambda} ^(2)V", "{xi} ∈ {Lambda} V", "u∈ {Lambda} ^(1)V", "0∈ {Lambda} ^(3)V", "2+e_1∈ {Lambda} V", "{xi} ∉ {Lambda} ^(3)V", "u⊗u∈V⊗V", "e_1⊗e_2∈V^(⊗2)", "{xi} ∈ {Lambda} ^(2)ℝ^(4)"] {
        p.holds(yes);
    }
    for no in ["{xi} ∈ {Lambda} ^(3)V", "{xi} ∈ {Lambda} ^(2)ℝ^(3)", "2+e_1∈ {Lambda} ^(1)V", "u∈ {Lambda} ^(2)V", "u⊗u∈ {Lambda} ^(2)V", "u⊗u∈V^(⊗3)", "{xi} ∉ {Lambda} ^(2)V", "{xi} ∈V⊗V", "u∈ {Lambda} ^(1)ℝ^(3)"] {
        p.fails(no);
    }
    p.when("t+e_1∈ {Lambda} ^(1)V", "t = 0");
}

#[test]
fn tensors_are_not_wedges() {
    let p = page("u=(1,2);;v=(3,4);;V=ℝ^(2)");
    // u⊗v の成分は今までのまま。⊗ の形を書き足す
    has(&p.kind("u⊗v"), "3 e₁⊗e₁ + 4 e₁⊗e₂ + 6 e₂⊗e₁ + 8 e₂⊗e₂");
    assert_eq!(p.exact("e_1⊗e_2-e_2⊗e_1"), "e1⊗e2-e2⊗e1");
    p.holds("e_1⊗(e_1+e_2)=e_1⊗e_1+e_1⊗e_2");
    p.holds("u⊗u≠0+0 e_1⊗e_1");
    p.fails("e_1⊗e_2=e_2⊗e_1");
    p.fails("u⊗u=0 e_1⊗e_1");
    p.refused("e_1⊗e_2=e_1∧e_2", "別の空間");
}

// ---- 縦のベクトルと、行列で書いた写像 ----

#[test]
fn columns_and_maps_written_with_a_matrix() {
    let arrow = |body: &str, sizes: &str| format!("@arrow T= ⦃(v,y)∣((v,y)∈{sizes})∧(y={body})⦄");
    let r = "[-∞,∞]";
    let plane = format!("{r}×{r}×{r}×{r}");
    for t in [arrow("A v", &plane), arrow("A v", "V×V"), "T(v)=A v".into()] {
        let p = page(&format!("V=ℝ^(2);;A=⟦1,2;3,4⟧;;{t};;u=(3,1)^(T);;w=(3,1)"));
        for row in ["T(u)", "T(w)", "A u", "T((3,1))"] {
            assert_eq!(p.exact(row), "(5,13)", "{row}（{t}）");
            assert!(p.kind(row).starts_with("点"), "{row}（{t}）: {}", p.kind(row));
        }
        assert!(p.kind(&t).starts_with("T の定義"), "{t}");
    }
    assert!(page("").kind("u=(3,1)^(T)").starts_with("u の定義（ベクトル）"));
    // 行き先の次元が違う矢印
    page("A=⟦1,2;3,4⟧").refused(&arrow("A v", &format!("{r}×{r}×{r}")), "2 次元から 2 次元");
    let wide = page(&format!("A=⟦1,0,2;0,1,3⟧;;{}", arrow("A v", &format!("{plane}×{r}"))));
    assert_eq!(wide.exact("T((1,1,1))"), "(3,4)");
    // 数の関数の矢印は、今までのまま
    let old = format!("@arrow f= ⦃(x,y)∣((x,y)∈{r}×{r})∧(y=2x)⦄");
    assert!(!page("").kind(&old).contains("線型写像"), "{}", page("").kind(&old));
}

/// 基本のベクトルの行き先で決めた写像
#[test]
fn a_map_given_by_images() {
    let p = page("T(e_1)=3e_1+e_2;;T(e_2)=e_1+2e_2");
    assert_eq!(p.exact("T((1,1))"), "(4,3)");
    assert_eq!(p.exact("( {Lambda} ^(2)T)(e_1∧e_2)"), "5e1∧e2");
    has(&p.kind("T(e_1)=3e_1+e_2"), "行き先");
    has(&p.kind("T(e_2)=e_1+2e_2"), "[3, 1; 1, 2]");
    page("T(e_1)=(1,0);;T(e_3)=(0,1)").refused("( {Lambda} ^(2)T)(e_1∧e_3)", "全部は決まっていません");
}

// ---- 誘導写像と行列式 ----

#[test]
fn induced_maps() {
    let p = page("A=⟦3,1;1,2⟧;;T(v)=A v;;B=⟦1,4;0,2⟧;;S(v)=B v;;u=(3,1);;v=(1,2)");
    for row in ["( {Lambda} ^(2)T)(e_1∧e_2)", "( {Lambda} ^(2)A)(e_1∧e_2)", "{Lambda} ^(2)T(e_1∧e_2)", "( @wedgepow(2) T)(e_1∧e_2)", "T(e_1)∧T(e_2)", "Te_1∧Te_2", "( {Lambda} T)(e_1∧e_2)"] {
        assert_eq!(p.exact(row), "5e1∧e2", "{row}");
    }
    // det T · (u∧v) = 5·5
    assert_eq!(p.exact("( {Lambda} ^(2)T)(u∧v)"), "25e1∧e2");
    for yes in [
        "( {Lambda} ^(2)T)(e_1∧e_2)=5e_1∧e_2",
        "( {Lambda} ^(2)T)(u∧v)=T(u)∧T(v)",
        "( {Lambda} ^(2)T)(e_1∧e_2)=@det (A) e_1∧e_2",
        "{Lambda} ^(2)T=5 {id}",
        "{Lambda} ^(2)(S∘T)= {Lambda} ^(2)S∘ {Lambda} ^(2)T",
        "{Lambda} ^(2)(ST)=( {Lambda} ^(2)S)( {Lambda} ^(2)T)",
        "( {Lambda} ^(2)S)(( {Lambda} ^(2)T)(e_1∧e_2))=( {Lambda} ^(2)(S∘T))(e_1∧e_2)",
        "( {Lambda} ^(0)T)(1)=1",
    ] {
        p.holds(yes);
    }
    for no in [
        "( {Lambda} ^(2)T)(e_1∧e_2)=4e_1∧e_2",
        "( {Lambda} ^(2)T)(u∧v)=T(u)∧v",
        "( {Lambda} ^(2)T)(e_1∧e_2)=@det (B) e_1∧e_2",
        "{Lambda} ^(2)T=6 {id}",
        "{Lambda} ^(2)(S∘T)= {Lambda} ^(2)S",
        "( {Lambda} ^(1)T)(e_1)=5e_1",
    ] {
        p.fails(no);
    }
    p.refused("( {Lambda} ^(2)T)(e_1)", "2 次の元に使います");
    p.refused("T(e_1∧e_2)", "ベクトルに使います");
}

/// 正方でない行列・3 次元（小行列式は手計算）
#[test]
fn induced_maps_between_different_spaces() {
    let p = page("A=⟦3,1,0;1,2,5⟧");
    // 列 (1,2)=5、(1,3)=15、(2,3)=5
    assert_eq!(p.exact("{Lambda} ^(2)A"), "\\begin{pmatrix}5 & 15 & 5\\end{pmatrix}");
    assert_eq!(p.exact("( {Lambda} ^(2)A)(e_1∧e_3)"), "15e1∧e2");
    assert_eq!(p.exact("( {Lambda} ^(2)A)(e_1∧e_2-e_2∧e_3)"), "0");
    p.refused("( {Lambda} ^(2)A)(e_1∧e_4)", "3 次元");
    let tall = page("A=⟦3,1;1,2;0,5⟧");
    assert_eq!(tall.exact("( {Lambda} ^(2)A)(e_1∧e_2)"), "5e1∧e2+15e1∧e3+5e2∧e3");
    has(&tall.kind("{Lambda} ^(2)A"), "3×1 の行列");
    // 次数が大きすぎれば 0
    has(&p.all("{Lambda} ^(3)A"), "0 次元");
    // 文字の行列
    assert_eq!(page("A=⟦a,b;c,d⟧").exact("( {Lambda} ^(2)A)(e_1∧e_2)"), "(ad-bc)e1∧e2".replace("ad-bc", "a d-b c"));
}

/// 倍率の計算規則: 積・転置・相似・三角行列（文書 40 の EA2）
#[test]
fn rules_for_the_multiplier() {
    let p = page("Ae_1∧Ae_2=D(A) e_1∧e_2;;A=⟦3,1;1,2⟧;;B=⟦1,4;0,2⟧;;P=⟦1,1;1,2⟧");
    for yes in ["D(AB)=D(A)D(B)", "D(A^(T))=D(A)", "D(P^(-1)AP)=D(A)", "D(B)=1*2", "D(2A)=4D(A)", "D(A^(2))=D(A)^(2)", "D(P^(-1))=1/D(P)", "( {Lambda} ^(2)(A^(T)))(e_1∧e_2)=( {Lambda} ^(2)A)(e_1∧e_2)"] {
        p.holds(yes);
    }
    for no in ["D(AB)=D(A)+D(B)", "D(A^(T))=-D(A)", "D(P^(-1)A)=2D(A)", "D(B)=1+2", "D(2A)=2D(A)", "D(A+B)=D(A)+D(B)", "D(A^(-1))=D(A)"] {
        p.fails(no);
    }
    page("Ae_1∧Ae_2=D(A) e_1∧e_2;;A=⟦1,2;2,4⟧").refused("D(A^(-1))=1", "逆行列はありません");
}

/// 行列式を、最高次の倍率として自分で定義する
#[test]
fn the_determinant_as_a_multiplier() {
    let p = page("V=ℝ^(2);;A=⟦3,1;1,2⟧;;T(v)=A v");
    for set in [
        "D=⦃a∣@forall(z∈{Lambda} ^(2)V) ( {Lambda} ^(2)T)z=az⦄",
        "D=⦃a∣(a∈ℝ)∧(@forall(z∈{Lambda} ^(2)V) ( {Lambda} ^(2)T)(z)=az)⦄",
        "D=⦃c∣{Lambda} ^(2)T=c* {id}⦄",
        "D=⦃c∣( {Lambda} ^(2)T)(e_1∧e_2)=c e_1∧e_2⦄",
    ] {
        has(&p.kind(set), "ただ 1 つ: ");
        has(&p.kind(set), "= 5。D = {5}");
        // ほかの行からも使える集合
        let q = page(&format!("V=ℝ^(2);;A=⟦3,1;1,2⟧;;T(v)=A v;;{set}"));
        assert!(q.kind("5∈D").starts_with("成り立つ"), "{set}: {}", q.kind("5∈D"));
        assert!(q.kind("4∈D").starts_with("成り立たない"), "{set}");
    }
    // 次数が最高次でなければ、倍率は無い
    let q = page("V=ℝ^(3);;A=⟦3,1,0;1,2,0;0,0,2⟧;;T(v)=A v");
    has(&q.kind("D=⦃a∣@forall(z∈{Lambda} ^(2)V) ( {Lambda} ^(2)T)(z)=az⦄"), "ありません");
    has(&q.kind("D=⦃a∣@forall(z∈{Lambda} ^(3)V) ( {Lambda} ^(3)T)(z)=az⦄"), "a = 10");
    // Λ⁴ℝ³ = 0 では、どの数でもよい
    has(&q.kind("D=⦃a∣@forall(z∈{Lambda} ^(4)V) ( {Lambda} ^(4)T)(z)=az⦄"), "1 つに決まりません");
    // 文字の行列でも
    has(&page("V=ℝ^(2);;A=⟦p,q;r,s⟧;;T(v)=A v").kind("D=⦃c∣{Lambda} ^(2)T=c* {id}⦄"), "c = ps − qr");
    has(&page("V={vec_F}_2^(2);;A=⟦1,1;1,0⟧;;T(v)=A v").kind("D=⦃c∣{Lambda} ^(2)T=c* {id}⦄"), "c = 1");
}

/// 倍率の性質（行列式の計算規則）を、Λ で確かめる
#[test]
fn rules_of_the_determinant_from_the_wedge() {
    let p = page("u=(3,1);;v=(1,2);;c=4");
    for yes in ["v∧u+0 e_1∧e_2=-(u∧v)", "(c u)∧v+0 e_1∧e_2=c (u∧v)", "(u+c v)∧v+0 e_1∧e_2=u∧v", "u∧u+0 e_1∧e_2=0"] {
        p.holds(yes);
    }
    for no in ["v∧u+0 e_1∧e_2=u∧v", "(c u)∧(c v)+0 e_1∧e_2=c (u∧v)", "(u+c v)∧v+0 e_1∧e_2=c (u∧v)", "u∧v+0 e_1∧e_2=0"] {
        p.fails(no);
    }
}

// ---- 商・生成元と関係式・普遍性 ----

const QUOTIENT: &str = "V=ℝ^(3);;T(V)=@bigoplus(r,0,∞) V^(⊗r);;I={ideal}(v⊗v∣v∈V);;{Lambda} (V)=T(V)/I;;u=(1,2,3);;v=(4,5,6)";

#[test]
fn the_exterior_algebra_as_a_quotient() {
    let p = page(QUOTIENT);
    has(&p.kind("T(V)=@bigoplus(r,0,∞) V^(⊗r)"), "無限次元");
    has(&p.kind("{Lambda} (V)=T(V)/I"), "Λ(ℝ³)（8 次元）");
    for yes in ["@gauss(u⊗v) =u∧v", "@gauss(u⊗v) =-@gauss(v⊗u)", "@gauss(u⊗u) =0", "@gauss(u⊗v⊗u) =0", "@gauss(e_1⊗e_2+e_2⊗e_1) =0", "@dim {Lambda} (V)=8"] {
        p.holds(yes);
    }
    for no in ["@gauss(u⊗v) =v∧u", "@gauss(u⊗v) =@gauss(v⊗u)", "@gauss(u⊗v) =0", "@gauss(e_1⊗e_2) =@gauss(e_1⊗e_3)", "@gauss(e_1⊗e_2-e_2⊗e_1) =e_1∧e_2", "@dim {Lambda} (V)=9"] {
        p.fails(no);
    }
    assert_eq!(p.exact("[u⊗v]"), p.exact("u∧v+0 e_1∧e_2"));
    // 割る関係が無ければ、類は決まらない
    page("u=(1,2);;v=(3,4)").refused("[u⊗v]", "割る関係");
}

/// 関係が違えば、別の代数
#[test]
fn other_ideals_give_other_quotients() {
    let sym = page("V=ℝ^(3);;I={ideal}(u⊗v-v⊗u∣u,v∈V);;S(V)=T(V)/I;;a=(1,2,3);;b=(4,5,6)");
    has(&sym.kind("S(V)=T(V)/I"), "1, 3, 6, 10");
    sym.holds("@gauss(a⊗b) =@gauss(b⊗a)");
    sym.fails("@gauss(a⊗b) =-@gauss(b⊗a)");
    sym.fails("@gauss(a⊗a) =0");
    // u⊗v+v⊗u だけでも、標数 2 でなければ外積代数。𝔽₂ では足りない
    let rows = "I={ideal}(u⊗v+v⊗u∣u,v∈V);;E=T(V)/I";
    has(&page(&format!("V=ℝ^(3);;{rows}")).kind("E=T(V)/I"), "8 次元");
    has(&page(&format!("V={{vec_F}}_2^(3);;{rows}")).kind("E=T(V)/I"), "外積代数ではない");
    has(&page("V={vec_F}_2^(3);;I={ideal}(v⊗v∣v∈V);;E=T(V)/I").kind("E=T(V)/I"), "Λ(𝔽₂³)（8 次元）");
    page("V=ℝ^(3)").refused("I={ideal}(v⊗v-1∣v∈V)", "次数のそろった");
}

#[test]
fn generators_and_relations() {
    let p = page("e_(i)^(2)=0;;e_(i)e_(j)=-e_(j)e_(i)");
    has(&p.all("e_(i)e_(j)=-e_(j)e_(i)"), "外積代数");
    p.holds("e_1e_2=-e_2e_1");
    p.holds("(e_1+e_2)^(2)=0");
    p.fails("e_1e_2=e_2e_1");
    p.fails("(e_1+e_2)(e_1-e_2)=0");
    assert_eq!(p.exact("(2e_1+e_2)(e_1-e_2)"), "-3e1∧e2");
    // 片方の決まりだけでは足りない
    let half = page("e_(i)e_(j)=e_(j)e_(i)");
    has(&half.all("e_(i)e_(j)=e_(j)e_(i)"), "外積代数になりません");
    let one = page("e_(i)^(2)=0");
    has(&one.all("e_(i)^(2)=0"), "外積代数になりません");
    // 1 行で
    let e = page("E={freealgebra}(e_1,e_2)/{ideal}(e_1^(2),e_2^(2),e_1e_2+e_2e_1)");
    has(&e.kind("E={freealgebra}(e_1,e_2)/{ideal}(e_1^(2),e_2^(2),e_1e_2+e_2e_1)"), "4 次元");
    has(&page("").kind("E={freealgebra}(e_1,e_2)/{ideal}(e_1^(2),e_1e_2+e_2e_1)"), "外積代数ではない");
}

/// 普遍性: 交代な f から f̄。交代でなければ、破れる組を言う
#[test]
fn alternating_maps_factor_through_the_wedge() {
    let p = page("f(u,v)=u_1v_2-u_2v_1;;a=(3,1);;b=(1,2)");
    for row in ["conj(f) (a∧b)", "{tilde_f} (a∧b)", "{hat_f} (a∧b)"] {
        assert_eq!(p.exact(row), "5", "{row}");
    }
    assert_eq!(p.exact("conj(f) (2e_1∧e_2)"), "2");
    let k = p.all("conj(f) (u∧v)=f(u,v)");
    has(&k, "Λ² からの線型写像");
    has(&k, "ただ 1 つ");
    p.holds("conj(f) (a∧b)=f(a,b)");
    p.fails("conj(f) (a∧b)=f(b,a)");
    // 名前を付けた写像
    let g = page("f(u,v)=3(u_1v_2-u_2v_1);;g(u∧v)=f(u,v)");
    assert_eq!(g.exact("g(e_2∧e_1)"), "-3");
    // 3 本・値がベクトル
    let t = page("f(u,v,w)=@det (u,v,w)");
    assert_eq!(t.exact("conj(f) (e_2∧e_1∧e_3)"), "-1");
    let c = page("f(u,v)=(u_2v_3-u_3v_2,u_3v_1-u_1v_3,u_1v_2-u_2v_1)");
    assert_eq!(c.exact("conj(f) (e_1∧e_2)"), "(0,0,1)");
    // 交代でない
    for (f, part) in [
        ("f(u,v)=u_1v_1+u_2v_2", "f(e₁, e₁) = 1"),
        ("f(u,v)=@dot(u,v)", "f(e₁, e₁) = 1"),
        ("f(u,v)=u_1v_2+u_2v_1", "f(e₁, e₂) = 1、f(e₂, e₁) = 1"),
        ("f(u,v)=u_1v_2", "f(e₁, e₂) = 1、f(e₂, e₁) = 0"),
    ] {
        let q = page(f);
        q.refused("conj(f) (e_1∧e_2)", part);
        q.fails("conj(f) (u∧v)=f(u,v)");
        has(&q.kind("conj(f) (u∧v)=f(u,v)"), part);
    }
    page("f(u,v)=u_1^(2)v_2").refused("conj(f) (e_1∧e_2)", "1 次でない");
    // 𝔽₂: 入れ替えて同じでも、対角が残れば交代でない（D8）
    page("V={vec_F}_2^(2);;f(u,v)=u_1v_2+u_2v_1").holds("conj(f) (e_1∧e_2)=1");
    page("V={vec_F}_2^(2);;f(u,v)=u_1v_1").refused("conj(f) (e_1∧e_2)", "交代ではありません");
}

/// 性質だけで決めた交代の写像（文書 35 の DT3）から、行列式が出る
#[test]
fn a_map_known_only_by_its_properties() {
    let p = page("D(au+bv,w)=aD(u,w)+bD(v,w);;D(u,v)=-D(v,u);;D(e_1,e_2)=1;;A=⟦3,1;1,2⟧");
    assert_eq!(p.exact("conj(D) (( {Lambda} ^(2)A)(e_1∧e_2))"), "5");
}

/// 同じ数が、5 通りの別々の書き方から出る（文書 40 の 1 章の、測り方の 2 つを除く分と、定義の 4 つの入り口）
#[test]
fn every_way_gives_the_same_number() {
    // (u, v) = (3,1)・(1,2) → 5、(2,-1)・(4,3) → 10、(1,2)・(2,4) → 0
    for (u, v, n) in [((3, 1), (1, 2), 5), ((2, -1), (4, 3), 10), ((1, 2), (2, 4), 0)] {
        let base = format!("V=ℝ^(2);;u=({},{});;v=({},{});;A=⟦{},{};{},{}⟧;;T(x)=A x;;I={{ideal}}(x⊗x∣x∈V);;{{Lambda}} (V)=T(V)/I;;f(p,q)=p_1q_2-p_2q_1", u.0, u.1, v.0, v.1, u.0, v.0, u.1, v.1);
        // 写像の T と、テンソル代数の T(V) が、同じ一覧にあってよい
        let p = page(&base);
        let want = format!("{n} e_1∧e_2");
        for left in ["u∧v+0 e_1∧e_2", "( {Lambda} ^(2)T)(e_1∧e_2)", "T(e_1)∧T(e_2)", "@det (A) e_1∧e_2", "conj(f) (u∧v) e_1∧e_2"] {
            p.holds(&format!("{left}={want}"));
            p.fails(&format!("{left}={} e_1∧e_2", n + 1));
        }
        p.holds(&format!("@gauss(u⊗v) ={want}"));
        p.fails(&format!("@gauss(u⊗v) ={} e_1∧e_2", n - 1));
        has(&p.kind("D=⦃c∣{Lambda} ^(2)T=c* {id}⦄"), &format!("c = {n}。"));
    }
}

/// 平面の 2 本の外積の絵: 平行四辺形は正か負の片方の層だけが開く
#[test]
fn the_parallelogram_shows_the_orientation() {
    let p = page("T(e_1)=3e_1+e_2;;T(e_2)=e_1+2e_2");
    // 三角形の面積の和
    let wide = |s: &Scene, k: usize| s.fills[k].points.chunks(9).map(|t| ((t[3] - t[0]) * (t[7] - t[1]) - (t[4] - t[1]) * (t[6] - t[0])).abs() / 2.0).sum::<f64>();
    let s = p.scene("( {Lambda} ^(2)T)(e_1∧e_2)");
    assert!((wide(&s, 0) - 5.0).abs() < 1e-9 && wide(&s, 1) == 0.0);
    assert_eq!(s.labels[0].text, "+5 e₁∧e₂");
    let t = p.scene("( {Lambda} ^(2)T)(e_2∧e_1)");
    assert!(wide(&t, 0) == 0.0 && (wide(&t, 1) - 5.0).abs() < 1e-9);
    assert_eq!(t.labels[0].text, "−5 e₁∧e₂");
    assert_eq!((s.lines.len(), s.arrows.len()), (t.lines.len(), t.arrows.len()));
    // 和には、張る 2 本が無いので描かない
    assert!(p.scene("( {Lambda} ^(2)T)(e_1∧e_2)+e_1∧e_2").fills.is_empty());
    assert!(page("").scene("e_1∧e_2+e_1∧e_3").fills.is_empty());
}

/// 大きすぎる計算は、途中の答えを言わずに断る
#[test]
fn too_large_is_said() {
    page("").refused("@bigcap(i; 1<=i<=40) (e_(i)+e_(i+1)+a e_(i+2)+b e_(i+3))", "大きすぎ");
    page("V=ℝ^(20);;I={ideal}(v⊗v∣v∈V)").refused("E=T(V)/I", "大きすぎ");
    lacks(&page("").kind("e_1∧e_90"), "大きすぎ");
}

// ---- 外積で表した行列式 ----

#[test]
fn the_determinant_written_with_the_wedge() {
    let p = page("A=⟦3,1;1,2⟧;;T(x)=Ax");
    assert_eq!(p.exact("T(e_1)∧T(e_2)"), "5e1∧e2");
    p.holds("( {Lambda} ^(2)T)(e_1∧e_2)=@det (A) e_1∧e_2");
    let wrong = p.kind("( {Lambda} ^(2)T)(e_1∧e_2)=4 e_1∧e_2");
    has(&wrong, "成り立たない（偽）");
    has(&wrong, "正しい倍率は 5");
    p.fails("T(e_1)∧T(e_2)=@det (A) e_2∧e_1");
    // 3 次: 列 (2,0,1)・(1,3,-1)・(0,5,4) → 2(12+5) − 1(0−5) + 0 = 39
    let q = page("A=⟦2,1,0;0,3,5;1,-1,4⟧");
    q.holds("Ae_1∧Ae_2∧Ae_3=@det (A) e_1∧e_2∧e_3");
    q.holds("Ae_1∧Ae_2∧Ae_3=39 e_1∧e_2∧e_3");
    q.holds("Ae_2∧Ae_1∧Ae_3=-@det (A) e_1∧e_2∧e_3");
    q.fails("Ae_1∧Ae_2∧Ae_3=38 e_1∧e_2∧e_3");
    q.fails("Ae_2∧Ae_1∧Ae_3=@det (A) e_1∧e_2∧e_3");
    // 文字の成分
    let l = page("A=⟦a,b;c,d⟧");
    l.holds("Ae_1∧Ae_2=(a d-b c) e_1∧e_2");
    l.fails("Ae_1∧Ae_2=(a d-b c+1) e_1∧e_2");
    l.when("Ae_1∧Ae_2=(a d+b c) e_1∧e_2", "bc = 0");
}

/// $\det$ を 1 度も書かずに、倍率 D を自分で決める
#[test]
fn a_determinant_of_ones_own() {
    let define = "T(e_1)∧T(e_2)=D(T) e_1∧e_2";
    // (列 1, 列 2, 値)
    for (a, n) in [("⟦3,1;1,2⟧", 5), ("⟦0,1;1,0⟧", -1), ("⟦1,2;2,4⟧", 0), ("⟦2,-1;4,3⟧", 10)] {
        let p = page(&format!("A={a};;T(x)=A x;;{define};;B=⟦1,4;0,2⟧;;G(x)=B x"));
        has(&p.kind(define), &format!("D(T) = {}", n.to_string().replace('-', "−")));
        assert_eq!(p.exact(define), format!("D(T)={n}"));
        // ほかの行で数として
        assert_eq!(p.exact("D(T)"), n.to_string());
        assert_eq!(p.exact("2D(T)+1"), (2 * n + 1).to_string());
        assert_eq!(p.exact("c=D(T)"), n.to_string());
        assert!(p.kind("y=D(T) x").starts_with("y = f(x"), "{}", p.kind("y=D(T) x"));
        p.holds(&format!("D(T)={n}"));
        p.fails(&format!("D(T)={}", n + 1));
        // ほかの写像・行列にも
        assert_eq!(p.exact("D(B)"), "2");
        p.holds("D(G∘T)=D(G)D(T)");
        p.fails("D(G∘T)=D(G)D(T)+1");
        // 置換の和で書いた行と同じ値
        let sum = "@sumset(sigma; sigma ∈S_2) sign ( sigma ) @prod(i,1,2) A_(i, sigma (i))";
        assert!(p.kind(&format!("{sum}=D(T)")).starts_with("成り立つ"), "{}", p.kind(&format!("{sum}=D(T)")));
        assert!(p.kind(&format!("{sum}=D(T)+1")).starts_with("成り立たない"));
        // 数として決めた名前も、ほかの行で使える
        assert_eq!(page(&format!("A={a};;T(x)=A x;;{define};;c=D(T)")).exact("2c+1"), (2 * n + 1).to_string());
        p.holds("D(A)=@det (A)");
        p.fails("D(A)=@det (A)+1");
    }
    // 書き方を変えて（行列のまま・Λ²・3 次）
    let q = page("A=⟦2,1,0;0,3,5;1,-1,4⟧;;Ae_1∧Ae_2∧Ae_3=V(A) e_1∧e_2∧e_3");
    assert_eq!(q.exact("V(A)"), "39");
    let r = page("A=⟦3,1;1,2⟧;;T(x)=A x;;( {Lambda} ^(2)T)(e_1∧e_2)=d_1(T) e_1∧e_2");
    assert_eq!(r.exact("d_1(T)"), "5");
    // 文字の行列
    let s = page(&format!("A=⟦a,1;1,b⟧;;T(x)=A x;;{define}")).with("a", 3.0).with("b", 2.0);
    has(&s.kind(define), "D(T) = ab − 1");
    assert_eq!(s.exact("D(T)"), "5");
    assert_eq!(s.look(define).used_params, ["a", "b"]);
    // 2 行目からは、確かめる等式
    let two = page("A=⟦3,1;1,2⟧;;Ae_1∧Ae_2=D(A) e_1∧e_2;;Ae_2∧Ae_1=-D(A) e_1∧e_2");
    has(&two.kind("Ae_1∧Ae_2=D(A) e_1∧e_2"), "の定義");
    two.holds("Ae_2∧Ae_1=-D(A) e_1∧e_2");
    two.fails("Ae_2∧Ae_1=D(A) e_1∧e_2");
    // T がまだ無い
    has(&page("").kind(define), "決めると、倍率が決まります");
    // 決まらない式
    page("A=⟦3,1;1,2⟧;;T(x)=A x").refused("T(e_1)∧T(e_2)=D(T) e_1∧e_1", "決める式");
    // ふつうの関数 D(a)=2a は、そのまま
    let f = page("D(a)=2a;;A=⟦3,1;1,2⟧;;T(x)=A x");
    assert_eq!(f.exact("D(3)"), "6");
}

/// 図: もとの正方形・4 枚に分ける ▶・段の式。符号は色と字と回る矢印
#[test]
fn the_unfolding_of_a_wedge() {
    let p = page("A=⟦a,b;c,d⟧;;T(x)=A x").with("a", 3.0).with("b", 1.0).with("c", 1.0).with("d", 2.0);
    let s = p.scene("T(e_1)∧T(e_2)");
    let f = s.frames.as_ref().unwrap();
    for (part, n) in [("(3 e₁ + e₂)∧(e₁ + 2 e₂)", 0), ("3 e₁∧e₁ + 6 e₁∧e₂ + e₂∧e₁ + 2 e₂∧e₂", 0), ("つぶれる", 0), ("裏返る", 0), ("(6 − 1) e₁∧e₂", 0), ("5 倍、向きは同じ", 0)] {
        assert!(f.texts.iter().any(|t| t.contains(part)), "{part}（{n}）");
        // 図の中にも、同じ式
        assert!(s.arrows.iter().any(|a| a.tag.contains(part)), "{part}");
    }
    assert_eq!(s.labels[0].text, "+5 e₁∧e₂");
    // 札は、太い平行四辺形では中、細いときは右の外
    let near = |s: &Scene| s.labels[0].at[0];
    assert!(near(&s) > 0.0 && near(&s) < 2.0);
    let thin = p.clone().with("d", 0.5).scene("T(e_1)∧T(e_2)");
    assert!(near(&thin) > 4.0, "{:?}", thin.labels);
    // 矢印の先の札は、下付きの字
    assert!(s.arrows.iter().any(|a| a.tag == "T(e₁)") && s.arrows.iter().any(|a| a.tag == "T(e₂)"));
    // T e₁ = (a, c)・T e₂ = (b, d) をつかむ
    assert_eq!(s.handles.len(), 2);
    assert_eq!(s.handles[0].write[..2], [Write::Param("a".into()), Write::Param("c".into())]);
    // 物の数は、つぶれても裏返っても同じ
    let count = |s: &Scene| (s.fills.len(), s.lines.len(), s.arrows.len(), s.labels.len(), s.notes.len());
    let flat = p.clone().with("d", 1.0 / 3.0).scene("T(e_1)∧T(e_2)");
    let turned = p.clone().with("d", -2.0).scene("T(e_1)∧T(e_2)");
    assert_eq!(count(&s), count(&turned));
    assert_eq!((s.fills.len(), s.arrows.len()), (flat.fills.len(), flat.arrows.len()));
    assert_eq!(turned.labels[0].text, "−7 e₁∧e₂");
    assert_eq!(p.clone().with("b", 6.0).scene("T(e_1)∧T(e_2)").labels[0].text, "0（1 次従属）");
    // 等式と定義の行にも同じ絵
    for row in ["T(e_1)∧T(e_2)=D(T) e_1∧e_2", "( {Lambda} ^(2)T)(e_1∧e_2)=5 e_1∧e_2"] {
        assert_eq!(count(&p.scene(row)).0, s.fills.len(), "{row}");
    }
}

#[test]
fn six_terms_of_a_solid() {
    let s = page("A=⟦2,1,0;0,3,5;1,-1,4⟧").scene("Ae_1∧Ae_2∧Ae_3");
    let f = s.frames.as_ref().unwrap();
    // 全体・6 項・まとめ
    assert_eq!(f.texts.len(), 8);
    has(&f.texts[0], "27 項");
    has(&f.texts[6], "ここまでの和 39");
    has(&f.texts[7], "39 倍");
    assert_eq!(s.graphs[0].series[0].ys.last(), Some(&39.0));
    assert_eq!(s.labels[0].text, "+39 e₁∧e₂∧e₃");
    // サンプルの行列: 8 − 1 + s − 2 − 2 + 2s = 3 + 3s
    let p = page("A=⟦2,1,1;1,2,-1;1,s,2⟧");
    for (v, text) in [(1.0, "+6 e₁∧e₂∧e₃"), (-1.0, "0（1 次従属）"), (-2.0, "−3 e₁∧e₂∧e₃")] {
        assert_eq!(p.clone().with("s", v).scene("Ae_1∧Ae_2∧Ae_3").labels[0].text, text);
    }
    p.holds("Ae_1∧Ae_2∧Ae_3=(3+3s) e_1∧e_2∧e_3");
}

// ---- 双対・直和・文字の次元 ----

#[test]
fn dual_spaces_and_direct_sums() {
    let p = page("V=ℝ^(4);;m=4");
    has(&p.kind("V^(∗)"), "4 次元の空間 (ℝ⁴)*");
    has(&p.kind("{Lambda} V^(∗)"), "Λ((ℝ⁴)*)（16 次元）");
    has(&p.kind("{Lambda} ^(2)(V^(∗))"), "6 次元");
    let q = page("V=ℝ^(3)").with("m", 3.0);
    for yes in [
        "{Lambda} V^(∗)= @bigoplus(k,0,m) {Lambda} ^(k)V^(∗)",
        "{Lambda} V^(∗)= @bigoplus(k,0,3) @wedgepow(k) V^(∗)",
        "{Lambda} V= @bigoplus(j,0,∞) {Lambda} ^(j)V",
        // 次数 4 は 0 次元なので、足しても同じ
        "{Lambda} V= @bigoplus(j,0,4) {Lambda} ^(j)V",
        "V^(**)=V",
        "{Lambda} ^(1)V=V",
        "@dim V^(∗)=3",
        "@dim {Lambda} V^(∗)=2^(3)",
        "@sum(k,0,3) @dim {Lambda} ^(k)V=8",
        "@dim ( @bigoplus(k,1,2) {Lambda} ^(k)V)=6",
        "V≅V^(∗)",
    ] {
        q.holds(yes);
    }
    for no in [
        "{Lambda} V^(∗)= @bigoplus(k,0,2) {Lambda} ^(k)V^(∗)",
        "{Lambda} V^(∗)= @bigoplus(k,1,3) {Lambda} ^(k)V^(∗)",
        "{Lambda} V= @bigoplus(k,0,m) {Lambda} ^(k)V^(∗)",
        "V=V^(∗)",
        "{Lambda} ^(1)V={Lambda} ^(2)V",
        "@dim V^(∗)=4",
        "@dim {Lambda} V^(∗)=2^(2)",
        "@sum(k,0,2) @dim {Lambda} ^(k)V=8",
        "e_1∧e_2∈ {Lambda} ^(2)V^(∗)",
        "V≅{Lambda} V",
    ] {
        q.fails(no);
    }
    has(&q.kind("V=V^(∗)"), "次元が同じでも別の空間");
    // 数・行列の * と、集合族の ⋀ は、今までのまま
    for (defs, row) in [("A=⟦1,2;3,4⟧", "A^(∗)"), ("A=⟦1,2;3,4⟧", "A^(∗)A"), ("a=3+4i", "a^(∗)")] {
        let read = |defs: &str| page(defs).try_look(row).map(|l| l.kind);
        assert_eq!(read(defs), read(&format!("{defs};;{{eta}}=e_1∧e_2;;V=ℝ^(3)")), "{row}");
    }
    assert_eq!(page("A_(n)=[0,1/n]").kind("@bigcap(i; 1<=i<=3) A_(i)"), "像集合（数直線・近似）");
}

#[test]
fn dimensions_with_letters() {
    let p = page("V=ℝ^(n)");
    has(&p.kind("V=ℝ^(n)"), "ℝ^(n)");
    assert_eq!(p.exact("@dim {Lambda} ^(k)V"), "\\binom{n}{k}");
    for yes in [
        "@dim {Lambda} ^(k)V^(∗)= nCr(n,k)",
        "@dim @wedgepow(k) V^(∗)= nCr(n,k)",
        "@dim {Lambda} ^(k)V= nCr(n,n-k)",
        "@dim {Lambda} ^(k)V= nCr(n-1,k)+nCr(n-1,k-1)",
        "@dim {Lambda} ^(k)ℝ^(n+2)= nCr(n,k)+2nCr(n,k-1)+nCr(n,k-2)",
        "@dim {Lambda} ^(2)V=(n(n-1))/(2)",
        "@dim {Lambda} V=2^(n)",
        "@dim {Lambda} V^(∗)=2*2^(n-1)",
        "@sum(k,0,n) @dim {Lambda} ^(k)V=2^(n)",
        "@dim V^(∗)=n",
        "@dim {Lambda} ^(n)V=1",
        "@dim {Lambda} ^(n+1)V=0",
        "{Lambda} V^(∗)= @bigoplus(k,0,n) {Lambda} ^(k)V^(∗)",
        "@dim ( @bigoplus(k,0,n-1) {Lambda} ^(k)V)=2^(n)-1",
    ] {
        p.holds(yes);
    }
    for no in [
        "@dim {Lambda} ^(k)V^(∗)= nCr(n,k-1)",
        "@dim @wedgepow(k) V^(∗)= nCr(n+1,k)",
        "@dim {Lambda} ^(k)V= nCr(n,n-k+1)",
        "@dim {Lambda} ^(k)V= nCr(n-1,k)+nCr(n-1,k-2)",
        "@dim {Lambda} ^(k)ℝ^(n+2)= nCr(n,k)+nCr(n,k-1)+nCr(n,k-2)",
        "@dim {Lambda} ^(2)V=(n(n+1))/(2)",
        "@dim {Lambda} V=2^(n+1)",
        "@dim {Lambda} V^(∗)=n^(2)",
        "@sum(k,0,n) @dim {Lambda} ^(k)V=2^(n)-1",
        "@dim V^(∗)=n+1",
        "@dim {Lambda} ^(n)V=0",
        "@dim {Lambda} ^(n-1)V=1",
        "{Lambda} V^(∗)= @bigoplus(k,0,n-1) {Lambda} ^(k)V^(∗)",
        "{Lambda} V^(∗)= @bigoplus(k,0,n) {Lambda} ^(k)V",
    ] {
        let k = p.kind(no);
        assert!(k.starts_with("成り立たない（偽）") || k.contains("のときだけ成り立つ"), "{no}: {k}");
    }
    // 外れる組を言う
    has(&p.kind("@dim {Lambda} ^(k)V^(∗)= nCr(n,k-1)"), "のとき、差");
    // 係数の式で書いた関係（(k+1)C(n,k+1)=(n−k)C(n,k)）は、整理しても 0 にならないので、真とも偽とも言わない
    has(&p.kind("(k+1)@dim {Lambda} ^(k+1)V=(n-k) nCr(n,k)"), "決められません");
    // n がスライダーなら、数
    let s = page("V=ℝ^(n)").with("n", 5.0);
    s.holds("@dim {Lambda} ^(2)V= nCr(5,2)");
    s.fails("@dim {Lambda} ^(2)V= nCr(5,3)+1");
    s.holds("@dim {Lambda} ^(7)V=0");
    p.refused("e_1∈V", "n の値を決めて");
}

/// ほかの名前・読みとぶつかる書き方
#[test]
fn names_that_look_like_something_else() {
    // R e₁ は、実部 Re と読まない。回転の倍率は 1
    let r = page("R=⟦cos(t),-sin(t);sin(t),cos(t)⟧;;Re_1∧Re_2=D(R)e_1∧e_2");
    r.holds("Re_1∧Re_2=e_1∧e_2");
    r.holds("D(R)=1");
    r.fails("D(R)=2");
    // 形式の名前とベクトル
    page("{omega}=x dy").refused("e_1∧{omega}", "ベクトルと微分形式");
    page("{omega}=x dy").holds("{omega}∧dx=-x dx∧dy");
    // 平面の u∧v に付けた名前は、係数として数
    let c = page("u=(3,1);;v=(1,2);;c=u∧v");
    c.holds("c e_1∧e_2=u∧v+0 e_1∧e_2");
    c.fails("c e_1∧e_2=2(u∧v)+0 e_1∧e_2");
    assert_eq!(c.exact("2c+1"), "11");
    // 決めていない空間・1×1 の行列・外積の無い一覧の T(e₁)
    page("").refused("@forall(u∈V) u∧u=0", "V が決まっていません");
    page("A=⟦2⟧").holds("( {Lambda} ^(1)A)(e_1)=2e_1");
    assert_eq!(page("A=⟦0,1;1,0⟧;;T(v)=A v").exact("T(e_1)"), "(0,1)");
    // 自分を使う定義
    page("").refused("{xi}={xi}∧e_1", "自分自身");
    // 0 でない 2 次の元の自乗は、3 次元までなら 0、4 次元では 0 とは限らない
    page("V=ℝ^(3)").holds("@forall(z∈{Lambda} ^(2)V) z∧z=0");
    page("V=ℝ^(4)").fails("@forall(z∈{Lambda} ^(2)V) z∧z=0");
    // 1 次どうしは入れ替えで −、1 次と 2 次は同じ
    page("{alpha}=e_1;;{beta}=e_2∧e_3").holds("{alpha}∧{beta}={beta}∧{alpha}");
    let k = page("{alpha}=e_1;;{beta}=e_2").kind("{alpha}∧{beta}={beta}∧{alpha}");
    has(&k, "成り立たない");
    lacks(&k, "正しい倍率");
}

/// 値の行・真偽の行は、面も線も描かない（平行六面体を隠す板 z = 6 や、横線 y = 5 を出さない）
#[test]
fn values_and_verdicts_draw_nothing() {
    let drawn = |defs: &str, row: &str, flat: bool| -> usize {
        graph_core::definitions(&defs.replace(";;", "\n"));
        let mut m = graph_core::plot(
            row, &[-15.0, 15.0, -15.0, 15.0, -15.0, 15.0], 40, 24, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10],
            &[0.0; 5], 0.0, 0, false, flat, 1, false, 0,
        )
        .unwrap_or_else(|_| panic!("描けない: {row}"));
        m.positions().len() + m.take_scene_data().len()
    };
    let solid = "A=⟦2,1,1;1,2,-1;1,1,2⟧;;Ae_1∧Ae_2∧Ae_3=D(A) e_1∧e_2∧e_3";
    let plane = "A=⟦3,1;1,2⟧;;T(x)=A x;;T(e_1)∧T(e_2)=D(T) e_1∧e_2";
    for flat in [false, true] {
        for row in ["D(A)=@det (A)", "D(A)=7", "D(A)", "2D(A)+1", "@dim {Lambda} ^(2)(ℝ^(4))"] {
            assert_eq!(drawn(solid, row, flat), 0, "{row}");
        }
        for row in ["D(T)=3*2-1*1", "D(T)=4", "D(T)"] {
            assert_eq!(drawn(plane, row, flat), 0, "{row}");
        }
        // 図の行と、面・線を頼んだ行は描く
        assert!(drawn(plane, "T(e_1)∧T(e_2)=D(T) e_1∧e_2", flat) > 0);
        assert!(drawn(plane, "y=D(T) x", flat) > 0);
    }
    assert!(drawn(solid, "z=D(A)", false) > 0);
}

/// 論理の値・集合の宇宙の ∧ は、外積の行に取られない（ほかに外積の行があっても）
#[test]
fn functions_with_a_logical_and_stay() {
    for more in ["", ";;e_1∧e_2"] {
        let p = page(&format!("f(x)=x∧x;;g(x,y)=x∧¬y{more}"));
        assert!(!p.kind("f(x)=x∧x").contains("倍率"), "{}", p.kind("f(x)=x∧x"));
        assert_eq!(p.exact("f(1)+2"), "3");
        assert_eq!(p.exact("g(1,0)+2"), "3");
        assert_eq!(p.exact("g(1,1)+2"), "2");
        let law = page(more.trim_start_matches(";;")).try_look("@forall(a∈V_2) @forall(b∈V_2) ⦃a,b⦄=⦃a⦄⇔a=b∧b=a");
        assert!(law.map_or_else(|e| !e.contains("ベクトルの空間"), |l| l.kind.contains("成り立")), "{more}");
    }
    // ℝ⁴ の名前は、外積の行があれば空間
    assert!(page("").try_look("A=ℝ^(4)").is_err());
    has(&page("e_1∧e_2").kind("A=ℝ^(4)"), "4 次元の空間");
    page("A=ℝ^(4)").holds("(1,2,3,4)∈A");
}

/// 添字が e₁ の行は、方向微分のまま
#[test]
fn a_direction_as_a_subscript() {
    let p = page("f(x,y)=x∧y");
    let read = |p: &Page| p.try_look("D_(e_1) f").map(|l| l.kind);
    assert!(!read(&p).is_err_and(|e| e.contains("番号")), "{:?}", read(&p));
    assert_eq!(read(&p), read(&page("f(x,y)=x∧y;;{xi}=e_1∧e_2")));
}

/// 偽の等式の説明: 両辺は、合わなかった番号のもの。正しい倍率は、書いた基底の倍
#[test]
fn reasons_of_false_rows() {
    let p = page("");
    let k = p.kind("e_(i)∧e_(j)=e_(j)∧e_(i)");
    has(&k, "i = 1, j = 2 のとき");
    has(&k, "左は e₁∧e₂、右は −e₁∧e₂");
    lacks(&k, "正しい倍率");
    has(&p.kind("e_(i)∧e_(j)=0"), "左は e₁∧e₂、右は 0");
    lacks(&p.kind("e_1∧e_2=e_2∧e_1"), "正しい倍率");
    has(&p.kind("e_2∧e_1=3e_1∧e_2"), "正しい倍率は −1");
    has(&p.kind("(2e_1)∧(3e_2)=5e_1∧e_2"), "正しい倍率は 6");
}
