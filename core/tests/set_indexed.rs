//! 番号・点ごとの集合（文書 26 の SN16）: 左辺に添字・引数のある集合の定義 F_a = {(x, y) ∣ y ≥ ax²}・A_n = [0, 1/n)・F(x) = [0, x]・
//! 切り口 S_x = {y ∣ (x, y) ∈ S} と、その 1 つ F_2・F(3)・S_{1/2}。答えは手計算。
//! （`set_family.rs` は、式の族 {方程式 ∣ 範囲} = SN10 のテスト）

#[path = "common/sets.rs"]
mod sets;

use sets::{Sets, Shape};
use std::f64::consts::PI;

const PARABOLAS: &str = "F_(a)=⦃(x,y)∣y>=ax^(2)⦄";
const DISK: &str = "S=⦃(x,y)∣x^(2)+y^(2)<=4⦄";

fn parabolas() -> Sets {
    Sets::new().def(PARABOLAS)
}

fn disk() -> Sets {
    Sets::new().def(DISK).def("S_(x)=⦃y∣(x,y)∈S⦄").def("S^(y)=⦃x∣(x,y)∈S⦄")
}

#[track_caller]
fn close(what: &str, got: f64, want: f64, rate: f64) {
    assert!((got - want).abs() <= rate * want.abs(), "{what}: {got} は {want} でない");
}

/// 描いた形がビットまで同じ
#[track_caller]
fn bits(s: &Sets, a: &str, b: &str) {
    let of = |row: &str| Shape { kind: String::new(), ..s.shape(row) };
    let (p, q) = (of(a), of(b));
    assert!(p == q, "{a} と {b} の図が違う\n  {p:?}\n  {q:?}");
}

/// 数の行の値（`MeshResult::values`: [形, 個数, 長さ, 数値か, 全部の個数, 実部, 虚部, …]）
#[track_caller]
fn value(s: &Sets, row: &str) -> f64 {
    let v = s.mesh(row).values();
    assert!(v.len() == 7, "{row} が数 1 つでない: {v:?}");
    v[5]
}

/// 主張の行の真偽
#[track_caller]
fn truth(s: &Sets, row: &str, want: bool) {
    let kind = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
    let word = if want { "成り立つ（真）" } else { "成り立たない（偽）" };
    assert!(kind.contains(word), "{row}: {kind}");
}

// ---- 作るもの 1: 定義と、1 つの集合 ----

/// 指示書の例: (1, 1) は y ≥ x² に入り、y ≥ 2x² に入らない
#[test]
fn the_example_of_the_plan() {
    let s = parabolas();
    s.member("F_1", &[(1.0, 1.0), (0.0, 0.0), (-2.0, 4.0)], &[(1.0, 0.9)]);
    s.member("F_2", &[(1.0, 2.0), (0.0, 0.0)], &[(1.0, 1.0)]);
    truth(&s, "(1,1)∉F_2", true);
}

/// 数を入れた 1 つは、数を書いた集合と同じ図
#[test]
fn one_member_is_drawn_like_the_written_set() {
    let s = parabolas();
    bits(&s, "F_2", "⦃(x,y)∣y>=2x^(2)⦄");
    s.same("F_(1/2)", "⦃(x,y)∣y>=x^(2)/2⦄");
    s.same("F_(((1)/(2)))", "⦃(x,y)∣y>=x^(2)/2⦄");
    s.same("F_(-1)", "⦃(x,y)∣y>=-x^(2)⦄");
    s.same("F_0", "⦃(x,y)∣y>=0⦄");
    // 箱 ±5 で、y ≥ 0 の半分は 50
    close("面積", s.shape("F_0").area, 50.0, 0.01);
}

/// スライダーを入れると、その値の集合。使ったスライダーと定義に数える
#[test]
fn a_member_at_a_slider() {
    for b in [0.5, 1.0, 3.0] {
        let s = parabolas().slider("b", b);
        s.same("F_(b)", &format!("⦃(x,y)∣y>={b}x^(2)⦄"));
        s.member("F_(b)", &[(1.0, b)], &[(1.0, b - 0.1)]);
        s.member("F_(b+1)", &[(1.0, b + 1.0)], &[(1.0, b + 0.9)]);
        let m = s.mesh("F_(b)");
        assert_eq!(m.used_params(), "b");
        assert!(m.used_defs().split(',').any(|n| n == "F"), "{}", m.used_defs());
    }
}

/// 引数で書いた族も、添字と同じ
#[test]
fn a_family_written_with_an_argument() {
    let s = Sets::new().def("F(a)=⦃(x,y)∣y>=ax^(2)⦄").slider("b", 2.0);
    s.member("F(1)", &[(1.0, 1.0)], &[(1.0, 0.5)]);
    s.member("F(2)", &[(1.0, 2.0)], &[(1.0, 1.0)]);
    bits(&s, "F(2)", "⦃(x,y)∣y>=2x^(2)⦄");
    s.same("F(b)", "⦃(x,y)∣y>=2x^(2)⦄");
}

/// 点ごとの区間 F(x) = [0, x]: 今までの文（関数の値の並び）と、新しく打った行の文（集合の印の括弧）の両方
#[test]
fn intervals_over_a_point() {
    for row in ["F(x)=[0,x]", "F(x)=([0,x])"] {
        let s = Sets::new().def(row).slider("b", 1.5);
        s.member("F(3)", &[0.0, 3.0, 1.0], &[-0.1, 3.1]);
        s.member("F(b)", &[1.5], &[1.6]);
        s.same("⦃(x,y)∣y∈F(x)⦄", "⦃(x,y)∣0<=y<=x⦄");
        // 三角形 0 ≤ y ≤ x ≤ 5
        close(row, s.shape("⦃(x,y)∣y∈F(x)⦄").area, 12.5, 0.01);
    }
    let s = Sets::new().def("F(x)=([0,x])");
    s.same("F(3)", "⦃x∣0<=x<=3⦄");
    let g = s.shape("F(3)");
    assert!((g.solid - 3.0).abs() < 1e-3 && g.holes.is_empty(), "{g:?}");
    // 半開は、前は誤りだった
    let s = Sets::new().def("F(x)=[0,x)");
    s.member("F(3)", &[0.0, 2.9], &[3.0]);
    assert_eq!(s.shape("F(3)").holes.len(), 1);
}

/// 番号つきの区間 A_n = [0, 1/n)（今ある道）
#[test]
fn numbered_intervals() {
    let s = Sets::new().def("A_(n)=[0,1/n)");
    s.member("A_2", &["0", "0.49"], &["1/2", "-0.1"]);
    s.same("A_2", "⦃x∣0<=x<1/2⦄");
    s.same("A_1∖A_2", "⦃x∣1/2<=x<1⦄");
    // 閉区間は、式の位置では今までどおり数の組。集合の位置では区間
    Sets::new().def("B_(n)=[0,1/n]").member("B_2", &["1/2"], &["0.51"]);
}

/// 同じ文字の F_a と F(x) は、付け方が違えば別の族
#[test]
fn the_same_letter_with_two_styles() {
    let s = parabolas().def("F(x)=([0,x])");
    s.member("F_2", &[(1.0, 2.0)], &[(1.0, 1.0)]);
    s.member("F(2)", &[1.0, 2.0], &[2.1]);
    assert!(s.read("F(x)=([0,x])").unwrap().starts_with("F(x) の定義"));
    assert!(s.read(PARABOLAS).unwrap().starts_with("F_a の定義"));
    // 画面は、自分の行を除いた定義を渡す
    assert!(parabolas().read("F(x)=([0,x])").unwrap().starts_with("F(x) の定義"));
    assert!(s.mesh("F(2)").used_defs().split(',').any(|n| n == "F"));
}

/// 円板の切り口: S_x は縦、S^y は横。|x| ≤ 2 で長さ 2√(4 − x²)
#[test]
fn sections_of_a_disk() {
    let s = disk();
    let half = 3f64.sqrt();
    s.member("S_1", &[0.0, half - 1e-6, -half + 1e-6], &[half + 1e-6, 2.0]);
    s.member("S^(1)", &[0.0, half - 1e-6], &[half + 1e-6]);
    s.member("S_(0.5)", &[1.9], &[1.95]);
    s.member("S_2", &[0.0], &[0.1]);
    // 切り口が空
    s.member("S_3", &[], &[0.0, 1.0]);
    let g = s.shape("S^(1)");
    close("長さ", g.solid, 2.0 * half, 1e-3);
    close("縦の長さ", s.shape("S_1").solid, 2.0 * half, 1e-3);
    // S^2 は、S の直積でなく y = 2 の切り口（S^y の定義があるとき）: 1 点 0
    s.member("S^2", &[0.0], &[0.5]);
    // もとの S・ほかの集合の冪・補集合は変わらない
    s.member("S", &[(0.0, 2.0)], &[(2.0, 2.0)]);
    s.member("S^(c)", &[(2.0, 2.0)], &[(0.0, 2.0)]);
}

/// 円板でない集合の切り口（形が 2 つに分かれる輪）
#[test]
fn sections_of_a_ring() {
    let s = Sets::new().def("R=⦃(x,y)∣1<=x^(2)+y^(2)<=4⦄").def("R_(x)=⦃y∣(x,y)∈R⦄");
    s.member("R_0", &[1.0, -1.0, 2.0, 1.5], &[0.0, 0.9, 2.1]);
    close("長さ", s.shape("R_0").solid, 2.0, 1e-3);
}

/// 文字が 2 つ
#[test]
fn two_letters() {
    for s in [Sets::new().def("F_(a,b)=⦃x∣a<=x<=b⦄"), Sets::new().def("F_(a,b)=([a,b])")] {
        s.member("F_(1,3)", &[1.0, 3.0], &[0.9, 3.1]);
    }
    let s = Sets::new().def("D(p,q)=⦃(x,y)∣(x-p)^(2)+(y-q)^(2)<=1⦄");
    s.member("D(1,2)", &[(1.0, 2.0), (2.0, 2.0)], &[(0.0, 0.0)]);
    close("面積", s.shape("D(1,2)").area, PI, 0.01);
    assert!(s.error("D(1)").contains("2 個"), "{}", s.error("D(1)"));
}

/// ギリシャ文字の添字（字句では 1 つの名前 F_alpha）
#[test]
fn a_greek_index() {
    let s = Sets::new().def("{F_alpha} = ⦃x∣x>= {alpha}⦄");
    s.member("F_2", &[2.0, 3.0], &[1.9]);
    s.slider("alpha", 1.0).member("{F_alpha}", &[1.0], &[0.9]);
}

/// 有限集合の族（新しい行の文）
#[test]
fn finite_sets() {
    let s = Sets::new().def("P(a)=⦃a,2a⦄");
    s.member("P(2)", &[2.0, 4.0], &[3.0]);
    assert_eq!(s.shape("P(2)").xs(), [2.0, 4.0]);
}

/// 集合の演算・位相・補集合の中
#[test]
fn inside_other_sets() {
    let s = parabolas().def(DISK).slider("b", 2.0);
    s.same("S∪F_2", "⦃(x,y)∣x^(2)+y^(2)<=4∨y>=2x^(2)⦄");
    s.same("S∩F_(b)", "⦃(x,y)∣x^(2)+y^(2)<=4∧y>=2x^(2)⦄");
    s.member("F_1∖F_2", &[(1.0, 1.0)], &[(1.0, 2.0), (1.0, 0.0)]);
    s.same("F_2^(c)", "⦃(x,y)∣y<2x^(2)⦄");
    s.same("∂F_1", "∂⦃(x,y)∣y>=x^(2)⦄");
    s.same("conj(F_1)", "⦃(x,y)∣y>=x^(2)⦄");
    let s = Sets::new().def("F(a)=⦃x∣0<x<a⦄");
    s.member("F(1)∪F(3)", &[2.0], &[0.0, 3.0]);
    s.same("F(1)∪F(3)", "⦃x∣0<x<3⦄");
}

/// 測度・積分・上限
#[test]
fn measures_integrals_and_suprema() {
    let s = Sets::new().def("F(a)=⦃x∣0<x<a⦄").slider("b", 1.5);
    assert!((value(&s, "{lambda} (F(2))") - 2.0).abs() < 1e-9);
    assert!((value(&s, "{lambda} (F(b))") - 1.5).abs() < 1e-9);
    let d = disk();
    close("切り口の長さ", value(&d, "{lambda} (S_1)"), 2.0 * 3f64.sqrt(), 1e-6);
    close("切り口の長さ", value(&d, "{lambda} (S^(1))"), 2.0 * 3f64.sqrt(), 1e-6);
    // ∫_{0<x<2} x dx = 2
    assert!((value(&s, "@lebint(F(2); {lambda})(x)") - 2.0).abs() < 1e-6);
    let sup = s.read("@supof(F(2))").unwrap();
    assert!(sup.contains("= 2"), "{sup}");
    let sup = Sets::new().def("F(x)=[0,x]").read("@supof(F(2))").unwrap();
    assert!(sup.contains("= 2"), "{sup}");
    // \\sup F(2) は、この形で届く
    let sup = s.read("@supof(F) (2)").unwrap();
    assert!(sup.contains("= 2"), "{sup}");
    let sup = d.read("@supof(S)^(1)").unwrap();
    assert!(sup.contains("1.732051"), "{sup}");
    // 数直線の範囲の積分 ∫_{F(2)} x dx
    assert!((value(&s, "@intset((x,y),(x,y)∈F(2); {d_x})(x)") - 2.0).abs() < 1e-6);
    // 平面の族の積分: 円板と y ≥ 0 の交わりの面積 2π
    let s = parabolas().def(DISK);
    close("面積", value(&s, "@intset((x,y),(x,y)∈F_0∩S; {d_A})(1)"), 2.0 * PI, 1e-3);
}

/// 族の 1 つの名前 B = F_2、族を使う別の族
#[test]
fn definitions_that_use_a_member() {
    let s = parabolas().def("B=F_2").def("C=B∩⦃(x,y)∣x>=0⦄").def("G_(a)=F_(a)∖F_(a+1)");
    s.member("B", &[(1.0, 2.0)], &[(1.0, 1.0)]);
    s.same("B", "⦃(x,y)∣y>=2x^(2)⦄");
    s.same("B=F_2", "⦃(x,y)∣y>=2x^(2)⦄");
    s.member("C", &[(1.0, 2.0)], &[(-1.0, 2.0)]);
    // x² ≤ y < 2x²
    s.member("G_1", &[(1.0, 1.0), (1.0, 1.9)], &[(1.0, 2.0), (1.0, 0.9)]);
}

/// 入れる式と束縛の名前がぶつかっても、取り込まない
#[test]
fn values_do_not_get_captured() {
    // F(a) = {x ∣ x ≤ a} の a に x を入れる: y ≤ x
    let s = Sets::new().def("F(a)=⦃x∣x<=a⦄");
    s.same("⦃(x,y)∣y∈F(x)⦄", "⦃(x,y)∣y<=x⦄");
    // ⋃ の番号 k と同じ名前のスライダー
    for set in ["@bigcup(k;k∈⦃0,2⦄) ⦃x∣a+k<=x<=a+k+1⦄", "⦃x∣@exists(k∈⦃0,2⦄) a+k<=x<=a+k+1⦄"] {
        let s = Sets::new().def(&format!("H(a)={set}")).slider("k", 1.0);
        s.member("H(k)", &[1.0, 2.0, 3.5, 4.0], &[0.5, 2.5, 4.5]);
    }
}

/// 名前のスライダーがあっても、族の文字が勝つ（族の 1 つは、値を入れた集合）
#[test]
fn a_slider_named_like_the_letter() {
    for a in [0.0, 5.0] {
        let s = parabolas().slider("a", a);
        s.member("F_1", &[(1.0, 1.0)], &[(1.0, 0.9)]);
        bits(&s, "F_1", "⦃(x,y)∣y>=1x^(2)⦄");
    }
}

// ---- 作るもの 2: 定義の行 ----

/// 文字が決まっていない定義の行は、図を描かずに「F_a の定義」と、スライダーのボタン
#[test]
fn a_definition_without_a_value() {
    for (row, kind) in [
        (PARABOLAS, "F_a の定義（a ごとの集合）"),
        ("F(a)=⦃(x,y)∣y>=ax^(2)⦄", "F(a) の定義（a ごとの集合）"),
        ("F(x)=([0,x])", "F(x) の定義（x ごとの集合）"),
        ("F_(a,b)=⦃x∣a<=x<=b⦄", "F_{a, b} の定義（a, b ごとの集合）"),
    ] {
        let s = Sets::new();
        assert_eq!(s.read(row).unwrap().split('\n').next().unwrap(), kind);
        assert!(s.shape(row).is_empty(), "{row}");
    }
    let s = Sets::new().def(DISK);
    assert!(s.read("S_(x)=⦃y∣(x,y)∈S⦄").unwrap().starts_with("S_x の定義（x ごとの集合）"));
    assert!(s.read("S^(y)=⦃x∣(x,y)∈S⦄").unwrap().starts_with("S^y の定義（y ごとの集合）"));
}

fn actions(s: &Sets, row: &str) -> String {
    s.mesh(row).scene_head()
}

/// ボタンの中身: a = 1 の行を足す。座標の文字は、別の文字で 1 つを描く
#[test]
fn the_button_of_a_definition() {
    let text = actions(&Sets::new(), PARABOLAS);
    assert!(text.contains("a をスライダーにして描く") && text.contains("a=1"), "{text}");
    let text = actions(&Sets::new().def(DISK), "S_(x)=⦃y∣(x,y)∈S⦄");
    assert!(text.contains("b=1") && text.contains("S_{b}"), "{text}");
    // 新しい名前は、もう使っている名前を避ける
    let text = actions(&Sets::new().def(DISK).slider("b", 1.0), "S_(x)=⦃y∣(x,y)∈S⦄");
    assert!(text.contains("c=1") && text.contains("S_{c}"), "{text}");
}

/// 文字がスライダーなら、その値の集合を描く
#[test]
fn a_definition_with_its_slider() {
    let s = Sets::new().slider("a", 2.0);
    let g = s.shape(PARABOLAS);
    assert!(g.kind.starts_with("F の定義") || g.kind.starts_with("F_a の定義"), "{}", g.kind);
    let plain = s.shape("⦃(x,y)∣y>=2x^(2)⦄");
    assert!(g.differs(&plain).is_none(), "{g:?}\n{plain:?}");
    assert_eq!(s.mesh(PARABOLAS).used_params(), "a");
    s.same("F(a)=⦃x∣0<=x<=a⦄", "⦃x∣0<=x<=2⦄");
    s.same("F_(a)=[0,a)", "⦃x∣0<=x<2⦄");
}

// ---- 作るもの 3: グラフ・合併・共通部分 ----

/// 族のグラフ {(x, y) ∣ y ∈ F(x)}・切り口から元の集合に戻る
#[test]
fn graphs_of_families() {
    let s = Sets::new().def("F(x)=⦃y∣x^(2)<=y<=1⦄");
    s.same("⦃(x,y)∣y∈F(x)⦄", "⦃(x,y)∣x^(2)<=y<=1⦄");
    // 放物線と y = 1 の間: 4/3
    close("面積", s.shape("⦃(x,y)∣y∈F(x)⦄").area, 4.0 / 3.0, 0.02);
    disk().same("⦃(x,y)∣y∈S_(x)⦄", DISK.trim_start_matches("S="));
    disk().same("⦃(x,y)∣x∈S^(y)⦄", DISK.trim_start_matches("S="));
}

/// ⋃ と ⋂: 傾きの範囲・有限個・区間の列
#[test]
fn unions_and_intersections() {
    let s = parabolas();
    // y ≥ ax²（0 ≤ a ≤ 1）の合併は a = 0 の y ≥ 0、共通部分は a = 1
    s.same("@bigcup(a; a∈[0,1]) F_(a)", "⦃(x,y)∣y>=0⦄");
    s.same_at("@bigcap(a; a∈[0,1]) F_(a)", "⦃(x,y)∣y>=x^(2)⦄", &[(1.0, 1.0), (1.0, 0.5), (0.0, 0.0), (2.0, 5.0)]);
    s.same_at("@bigcap(a; a∈⦃1,2,3⦄) F_(a)", "⦃(x,y)∣y>=3x^(2)⦄", &[(1.0, 3.0), (1.0, 2.9), (0.0, 0.0)]);
    s.same_at("@bigcup(n; 1<=n<=3) F_(n)", "⦃(x,y)∣y>=x^(2)⦄", &[(1.0, 1.0), (1.0, 0.9), (0.0, 0.0)]);
    close("面積", s.shape("@bigcup(n; 1<=n<=3) F_(n)").area, s.shape("F_1").area, 0.01);
    // 引数の族
    let s = Sets::new().def("F(a)=⦃x∣a<=x<=a+1⦄");
    s.same_at("@bigcup(a; a∈[0,1]) F(a)", "⦃x∣0<=x<=2⦄", &[0.0, 2.0, 2.1, -0.1, 1.5]);
    s.same_at("@bigcap(a; a∈[0,1]) F(a)", "⦃x∣x=1⦄", &[1.0, 0.9, 1.1]);
    // 端の開いた区間の列
    let s = Sets::new().def("A_(n)=[0,1/n)");
    s.same("@bigcup(n; 1<=n<=∞) A_(n)", "⦃x∣0<=x<1⦄");
    let g = s.shape("@bigcap(n; 1<=n<=∞) A_(n)");
    assert!(g.xs() == [0.0] && g.solid == 0.0, "{g:?}");
}

/// 番号が数の範囲を動く ⋃ は、間の値も全部（番号を整数と読まない）: y = ax（0 ≤ a ≤ 1）は扇形
#[test]
fn unions_run_over_all_numbers_of_an_interval() {
    let s = Sets::new().def("L_(a)=⦃(x,y)∣y=a x⦄").def(DISK);
    let row = "@bigcup(a; a∈[0,1]) L_(a)";
    s.member(row, &[(1.0, 0.5), (1.0, 0.0), (1.0, 1.0), (-2.0, -0.5)], &[(1.0, 1.1), (1.0, -0.1)]);
    s.same(row, "⦃y=a x∣a∈[0,1]⦄");
    // 箱 ±5 で、0 ≤ y ≤ x の三角形 2 つ
    close("面積", s.shape(row).area, 25.0, 0.01);
    s.member(&format!("S∩({row})"), &[(1.0, 0.5)], &[(3.0, 0.5), (1.0, 1.5)]);
    // 端の開いた範囲・終わりの無い範囲
    s.member("@bigcup(a; a∈(0,1)) L_(a)", &[(1.0, 0.5)], &[(1.0, 1.0), (1.0, 0.0)]);
    s.member("@bigcup(a; a∈(0,∞)) L_(a)", &[(1.0, 7.0), (0.0, 0.0)], &[(1.0, 0.0), (1.0, -1.0)]);
    // 名前で決めた有限集合の番号は、その要素だけ
    let s = s.def("N=⦃0,2⦄");
    s.member("@bigcup(a; a∈N) L_(a)", &[(1.0, 0.0), (1.0, 2.0)], &[(1.0, 1.0)]);
}

/// 平面の族の、終わりの無い番号
#[test]
fn endless_plane_families() {
    // 中心 (n, 0)・半径 1/3 の円板（n ≥ 1）: 見えている所は円板 5 つ（箱 ±5 の右端の円板は半分）
    let s = Sets::new().def("D_(n)=⦃(x,y)∣(x-n)^(2)+y^(2)<=1/9⦄");
    let row = "@bigcup(n; 1<=n<=∞) D_(n)";
    s.member(row, &[(1.0, 0.0), (40.0, 0.2)], &[(0.0, 0.0), (1.5, 0.0)]);
    close("面積", s.shape(row).area, 4.5 * PI / 9.0, 0.02);
    // 共通部分: y ≥ −1/n の全部は y ≥ 0
    let s = Sets::new().def("H_(n)=⦃(x,y)∣y>=-1/n⦄");
    // 入る点は、全部の番号を調べきれないので「決められません」（途中までの調べで真と言わない）
    s.member("@bigcap(n; 1<=n<=∞) H_(n)", &[], &[(0.0, -0.1), (3.0, -1.5)]);
    let kind = s.read("(0,0)∈@bigcap(n; 1<=n<=∞) H_(n)").unwrap();
    assert!(kind.contains("成り立つ（真）") || kind.contains("決められません"), "{kind}");
}

/// 座標の文字を番号にした ⋃: 0 ≤ x ≤ 1 の F(x) = [0, x] の合併は [0, 1]
#[test]
fn unions_over_a_coordinate_letter() {
    for row in ["F(x)=[0,x]", "F(x)=([0,x])"] {
        let s = Sets::new().def(row);
        s.member("@bigcup(x; x∈[0,1]) F(x)", &[0.0, 1.0, 0.5], &[1.1, -0.1]);
        s.same("@bigcup(x; x∈[0,1]) F(x)", "⦃x∣0<=x<=1⦄");
    }
}

// ---- 誤り・輪 ----

/// 自分を使う定義・輪は、落ちずに誤り
#[test]
fn loops_are_errors() {
    let itself = "が、自分（";
    let row = "F_(a)=F_(a)∪⦃(0,0)⦄";
    for r in [row, "F_2", "(0,0)∈F_1", "S∪F_1"] {
        let e = Sets::new().def(row).def(DISK).error(r);
        assert!(e.contains(itself), "{r}: {e}");
    }
    // 番号をずらしても、初めの集合が無いので終わらない
    assert!(Sets::new().def("F(n)=F(n-1)∪⦃n⦄").error("F(3)").contains(itself));
    // 族どうしの輪
    let s = Sets::new().def("F_(a)=G_(a)∪⦃0⦄").def("G_(a)=F_(a)∪⦃1⦄");
    for r in ["F_1", "G_2", "0∈F_1", "F_(a)=G_(a)∪⦃0⦄"] {
        assert!(s.error(r).contains(itself), "{r}");
    }
    // ふつうの集合を通る輪
    let s = Sets::new().def("F_(a)=B∪⦃x∣x>=a⦄").def("B=D∪⦃0⦄").def("D=F_2");
    for r in ["F_1", "B", "D", "0∈B", "0∈D", "0∈F_1", "@bigcup(a; a∈[0,1]) F_(a)"] {
        assert!(s.error(r).contains(itself), "{r}: {}", s.error(r));
    }
}

/// 読めない右辺・無い名前は、理由を言う
#[test]
fn unreadable_members_say_why() {
    let e = Sets::new().def("F_(a)=⦃(x,y)∣(x,y)∈Q⦄").error("F_1");
    assert!(e.contains('Q'), "{e}");
    // 前は「使えるのは数の集合だけ」の誤りだった、番号つきの平面の集合
    assert!(Sets::new().read("C_(n)=⦃(x,y)∣x>n⦄").unwrap().starts_with("C_n の定義（n ごとの集合）"));
    let e = Sets::new().def("F_(a)=⦃(x,y)∣y>=⦄").error("(1,1)∈F_1");
    assert!(e.contains("F_a の右辺"), "{e}");
}

// ---- 今までの読み方は変わらない ----

/// 族の定義が無ければ、F_2 はスライダー、F(3) は積・関数
#[test]
fn names_without_a_family() {
    let s = Sets::new().slider("F2", 3.0).slider("F", 2.0);
    assert_eq!(value(&s, "F_2+1"), 4.0);
    assert_eq!(value(&s, "F(3)"), 6.0);
    assert!(Sets::new().error("F_2").contains("変数 'F2'"));
    // 数列・関数・番号つきの式
    let s = Sets::new().def("a_(n)=n^(2)").def("f(x)=x^(2)+1").def("G(x)=(cos(x),sin(x))");
    assert_eq!(value(&s, "a_3"), 9.0);
    assert_eq!(value(&s, "f(3)"), 10.0);
    assert!(s.read("G(x)=(cos(x),sin(x))").unwrap().starts_with("G の定義"));
    // ℝ²・補集合は、族の上の添字と読まない
    let s = Sets::new().def("A=⦃x∣0<=x<=1⦄").def("A_(n)=[0,1/n)");
    s.member("ℝ^(2)", &[(1.0, 1.0)], &[]);
    s.member("A^(c)", &[2.0], &[1.0]);
    // 集合 A と族 A_n は、別の名前
    s.member("A", &[1.0], &[2.0]);
    s.member("A_2", &[0.0], &[1.0]);
}

/// 関数の値が並び F(x) = [0, x] の行・値は、今までどおり（集合の印の無い行）
#[test]
fn a_function_with_a_list_value_stays_a_function() {
    let s = Sets::new().def("F(x)=[0,x]");
    assert!(s.read("F(x)=[0,x]").unwrap().starts_with("F の定義（y = F(x)）"));
    // 小文字の名前は、集合の位置でも区間と読まない
    assert!(Sets::new().def("f(x)=[0,x]").read("1∈f(3)").is_err());
}

/// 番号つきの集合の、説明の文・段の絵の案内は、今までどおり
#[test]
fn the_row_of_numbered_sets_is_unchanged() {
    let s = Sets::new();
    assert!(s.read("C_(n)=⦃x∣mod(x,n)<1/2⦄").unwrap().starts_with("C の定義（番号つきの集合）"));
    assert!(s.def("C_(n)=⦃x∣mod(x,n)<1/2⦄").read("{table}(C,3)").unwrap().contains("3 段"));
}

/// F_1 = F_2 は、定義でなく等しさの主張
#[test]
fn two_members_can_be_compared() {
    let s = parabolas();
    truth(&s, "F_2=F_1", false);
    truth(&s, "F_1=F_1", true);
    truth(&s, "F_1⊆F_2", false);
    // 番号の 1 つを別に決めた行 F_2 = {…} は、その集合が勝つ
    s.def("F_2=⦃(x,y)∣y>=0⦄").member("F_2", &[(1.0, 0.0)], &[(1.0, -0.1)]);
}

/// 新しく打った行の閉区間 A_n = [0, 1/n]（集合の印）は、1 つだけの行も区間。段に積む絵にも使える
#[test]
fn typed_closed_intervals() {
    let s = Sets::new().def("B_(n)=([0,1/n])");
    s.same("B_2", "⦃x∣0<=x<=1/2⦄");
    assert!(s.read("B_(n)=([0,1/n])").unwrap().starts_with("B の定義（番号つきの集合）"));
    assert!(s.read("{table}(B,3)").unwrap().contains("3 段"));
}

/// 書き方・名前・細かさで変わらない（文書 26 の 2.5）
#[test]
fn letters_and_fineness_do_not_matter() {
    let first = parabolas().shape("F_2");
    for l in ["b", "k", "s", "t", "c", "i"] {
        let other = Sets::new().def(&format!("F_({l})=⦃(x,y)∣y>={l} x^(2)⦄")).shape("F_2");
        assert!(first.differs(&other).is_none(), "文字 {l}");
    }
    disk().steady("S_1");
    disk().steady("S^(1)");
}

/// 族でない中身の ⋃・⋂ も、番号が実数の区間を動く（整数の 0・1 だけを数えて直線 2 本・開いた範囲で空集合になっていた）
#[test]
fn a_real_index_without_a_family() {
    let s = Sets::new();
    s.member("@bigcup(a; a∈[0,1]) ⦃(x,y)∣y=a*x⦄", &[(1.0, 0.5), (1.0, 1.0), (-1.0, -0.25), (0.0, 0.0)], &[(1.0, 1.5), (1.0, -0.5)]);
    s.member("@bigcup(a; a∈(0,1)) ⦃(x,y)∣y=a*x⦄", &[(1.0, 0.5)], &[(1.0, 1.0), (1.0, 0.0)]);
    s.same("@bigcup(a; a∈[0,1]) [a,a+1]", "⦃x∣0<=x<=2⦄");
    s.same("@bigcap(a; a∈[0,1]) [a-1,a+1]", "⦃x∣0<=x<=1⦄");
    s.member("@bigcap(a; a∈[0,1]) ⦃(x,y)∣y>=a*x⦄", &[(1.0, 1.0), (-1.0, 0.0)], &[(1.0, 0.9), (-1.0, -0.1)]);
    // 整数・有限集合・ふつうの番号は今までどおり
    s.same_at("@bigcup(a; a∈⦃0,1⦄) [a,a+1/2]", "⦃x∣0<=x<=1/2∨1<=x<=3/2⦄", &[0.2, 0.7, 1.2, 1.7]);
    s.same_at("@bigcup(n; 1<=n<=3) [n,n+1/2]", "⦃x∣1<=x<=3/2∨2<=x<=5/2∨3<=x<=7/2⦄", &[0.7, 1.2, 1.7, 2.2, 3.2, 3.7]);
}
