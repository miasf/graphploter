//! 集合の漸化式 C₀ = [0, 1]・Cₙ₊₁ = … Cₙ … と、平面の終わりの無い ⋃・⋂・上極限・下極限（文書 26 の SN17）。答えは手計算。

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;
use std::f64::consts::PI;

const THIRDS: &str = "C_(n+1)=((1)/(3))C_(n)∪(((2)/(3))+((1)/(3))C_(n))";

/// 真ん中の 1/3 を抜いていく集合。初めの段は、保存した行の文と、新しく打った行の文
fn thirds() -> [Sets; 2] {
    ["C_0=[0,1]", "C_0=⦃x∣x∈([0,1])⦄"].map(|first| Sets::new().def(first).def(THIRDS))
}

#[track_caller]
fn close(what: &str, got: f64, want: f64, rate: f64) {
    assert!((got - want).abs() <= rate * want.abs().max(1e-12), "{what}: {got} は {want} でない");
}

/// 数の行の値
#[track_caller]
fn value(s: &Sets, row: &str) -> f64 {
    let v = s.mesh(row).values();
    assert!(v.len() == 7, "{row} が数 1 つでない: {v:?}");
    v[5]
}

// ---- 漸化式（数直線） ----

/// 1 段目は [0, 1/3] ∪ [2/3, 1]、2 段目は 4 つの区間
#[test]
fn the_first_stages_of_thirds() {
    for s in thirds() {
        s.same("C_1", "⦃x∣0<=x<=1/3∨2/3<=x<=1⦄");
        s.member("C_2", &["0", "1/9", "2/9", "1/3", "2/3", "7/9", "8/9", "1"], &["1/6", "0.12", "1/2", "0.8", "-0.1", "1.1"]);
        assert_eq!(s.shape("C_3").ends.len(), 16);
        s.member("C_0", &["1/2"], &["3/2"]);
        // 1/4 は、どの段にも残る（1/4 = 0.020202…₍₃₎）
        s.member("C_6", &["1/4", "3/4"], &["1/2", "0.4"]);
    }
}

/// 長さは (2/3)ᵏ
#[test]
fn the_length_of_a_stage() {
    for s in thirds() {
        for k in [0, 1, 3, 8] {
            close("長さ", value(&s, &format!("{{lambda}} (C_{k})")), (2f64 / 3.0).powi(k), 1e-12);
        }
        let s = s.slider("k", 4.0);
        close("長さ", value(&s, "{lambda} (C_(k))"), 16.0 / 81.0, 1e-12);
        let m = s.mesh("{lambda} (C_(k))");
        assert_eq!(m.used_params(), "k");
        for name in ["C", "C0"] {
            assert!(m.used_defs().split(',').any(|n| n == name), "{name} が {} に無い", m.used_defs());
        }
    }
}

/// 番号のスライダー。図の説明に区間の数と長さ
#[test]
fn a_stage_at_a_slider() {
    for s in thirds() {
        for k in [0.0, 1.0, 2.0, 5.0] {
            let s = s.clone().slider("k", k).half(2.0);
            let g = s.shape("C_(k)");
            assert_eq!(g.ends.len(), 2 << k as usize, "k = {k}");
            close("実線", g.solid, (2f64 / 3.0).powf(k), 1e-3);
        }
        let s = s.slider("k", 2.0);
        s.member("C_(k+1)", &["1/27"], &["1/18"]);
        let kind = s.read("C_(k)").unwrap();
        assert!(kind.contains("C_2") && kind.contains("区間 4 個"), "{kind}");
        assert_eq!(s.mesh("C_(k)").used_params(), "k");
    }
}

/// 抜く割合を動かすスライダー: 残す長さ (2a)ᵏ
#[test]
fn a_ratio_slider() {
    for (a, k) in [(0.25, 3), (0.4, 2), (0.1, 4)] {
        let s = Sets::new().def("C_0=[0,1]").def("C_(n+1)=aC_(n)∪(1-a+aC_(n))").slider("a", a);
        close("長さ", value(&s, &format!("{{lambda}} (C_{k})")), (2.0 * a).powi(k), 1e-12);
        s.same("C_1", &format!("⦃x∣0<=x<={a}∨{}<=x<=1⦄", 1.0 - a));
        // 覚えた段を使っても、使ったスライダーに数える
        for _ in 0..2 {
            assert_eq!(s.mesh("C_2").used_params(), "a");
        }
    }
    // スライダーを動かせば、覚えた段は使わない
    let s = Sets::new().def("C_0=[0,1]").def("C_(n+1)=aC_(n)∪(1-a+aC_(n))");
    s.clone().slider("a", 0.25).member("C_1", &["1/4"], &["0.3"]);
    s.slider("a", 0.35).member("C_1", &["0.3"], &["0.4"]);
}

/// 番号を 1 つ前にした書き方、番号の文字の付け替え
#[test]
fn other_ways_to_write_the_index() {
    for (step, letter) in [("C_(n)=((1)/(3))C_(n-1)∪(((2)/(3))+((1)/(3))C_(n-1))", "n"), ("C_(k+1)=((1)/(3))C_(k)∪(((2)/(3))+((1)/(3))C_(k))", "k"), ("C_(i+1)=((1)/(3))C_(i)∪(((2)/(3))+((1)/(3))C_(i))", "i")] {
        let s = Sets::new().def("C_0=[0,1]").def(step);
        s.member("C_2", &["1/9", "8/9"], &["1/6"]);
        // 同じ名前のスライダーがあっても、番号は番号
        if letter != "i" {
            s.slider(letter, 5.0).same("C_1", "⦃x∣0<=x<=1/3∨2/3<=x<=1⦄");
        }
    }
    // 初めの段が 1 番
    let s = Sets::new().def("B_1=⦃x∣x∈([0,2])⦄").def("B_(m+1)=((1)/(2))B_(m)");
    s.same("B_3", "⦃x∣0<=x<=1/2⦄");
}

/// 割り算の書き方・写像の像・内包で書いた像も同じ集合
#[test]
fn other_ways_to_write_the_step() {
    let steps = ["C_(n+1)=((C_(n))/(3))∪(((C_(n)+2)/(3)))", "C_(n+1)=⦃((x)/(3))∣x∈C_(n)⦄∪⦃((x+2)/(3))∣x∈C_(n)⦄", "C_(n+1)=f(C_(n))∪g(C_(n))"];
    for step in steps {
        let s = Sets::new().def("C_0=⦃x∣x∈([0,1])⦄").def("f(x)=((x)/(3))").def("g(x)=((x+2)/(3))").def(step);
        s.member("C_3", &["1/27", "2/27", "26/27"], &["1/18", "1/2"]);
        close(step, value(&s, "{lambda} (C_4)"), 16.0 / 81.0, 1e-12);
    }
}

/// 端の開閉: 開いた区間から始めれば、どの段の端も開いている
#[test]
fn ends_keep_their_openness() {
    let s = Sets::new().def("C_0=(0,1)").def(THIRDS);
    s.member("C_1", &["0.1"], &["0", "1/3", "2/3", "1"]);
    let g = s.half(2.0).shape("C_1");
    assert_eq!(g.holes.len(), 4, "{g:?}");
    let s = Sets::new().def("H_0=[0,1)").def("H_(n+1)=((1)/(2))H_(n)∪(((1)/(2))+((1)/(2))H_(n))");
    // [0, 1/2) ∪ [1/2, 1) はつながって [0, 1)
    s.same("H_4", "⦃x∣0<=x<1⦄");
    // −1 倍で、開いた側が入れ替わる
    let s = Sets::new().def("H_0=[0,1)").def("H_(n+1)=-H_(n)∪∅");
    s.same("H_1", "⦃x∣-1<x<=0⦄");
    s.same("H_2", "⦃x∣0<=x<1⦄");
}

/// 抜いていく ∖・番号の入った端
#[test]
fn removing_a_gap_at_each_stage() {
    // C_1 = [0, 1] ∖ (1/2, 1)、C_2 はさらに (1/4, 1/2) を抜く
    let s = Sets::new().def("C_0=[0,1]").def("C_(n+1)=C_(n)∖((1)/(2^(n+1)),(1)/(2^(n)))");
    s.member("C_1", &["1/2", "1", "0.3"], &["0.75"]);
    s.same("C_3", "⦃x∣0<=x<=1/8∨x=1/4∨x=1/2∨x=1⦄");
    close("長さ", value(&s, "{lambda} (C_3)"), 0.125, 1e-12);
}

/// ∩・△・補集合・番号そのもの
#[test]
fn other_operations() {
    let s = Sets::new().def("A_0=⦃x∣x∈([0,8])⦄").def("A_(n+1)=A_(n)∩(A_(n)+1)").half(10.0);
    s.same("A_3", "⦃x∣3<=x<=8⦄");
    let s = Sets::new().def("A_0=⦃x∣x∈([0,1])⦄").def("A_(n+1)=A_(n)△[0,n+2]");
    // [0,1] △ [0,2] = (1,2]、(1,2] △ [0,3] = [0,1] ∪ (2,3]
    s.same("A_1", "⦃x∣1<x<=2⦄");
    s.same("A_2", "⦃x∣0<=x<=1∨2<x<=3⦄");
    let s = Sets::new().def("A_0=⦃x∣x∈([0,1])⦄").def("A_(n+1)=A_(n)^(c)∩[-4,4]");
    s.same("A_1", "⦃x∣-4<=x<0∨1<x<=4⦄");
}

/// 有限集合・空集合から
#[test]
fn finite_and_empty_starts() {
    let s = Sets::new().def("D_0=(⦃0,1⦄)").def("D_(n+1)=((1)/(3))D_(n)∪(((2)/(3))+((1)/(3))D_(n))");
    let xs = s.shape("D_1").xs();
    assert_eq!(xs.len(), 4);
    [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0].iter().zip(&xs).for_each(|(a, b)| assert!((a - b).abs() < 1e-6));
    s.member("D_4", &["1/81", "80/81"], &["1/80"]);
    // 1, 2, 4, … を足していく
    let s = Sets::new().def("P_0=(⦃0⦄)").def("P_(n+1)=P_(n)∪⦃2^(n)⦄");
    s.member("P_4", &[0.0, 1.0, 2.0, 4.0, 8.0], &[3.0, 16.0]);
    let s = Sets::new().def("E_0=∅").def("E_(n+1)=2E_(n)∪∅");
    assert!(s.read("E_3").unwrap().contains("空集合"));
}

/// 2 つ前の段も使う
#[test]
fn a_step_that_uses_two_stages() {
    let s = Sets::new().def("F_0=⦃x∣x∈([0,1])⦄").def("F_1=⦃x∣x∈([2,3])⦄").def("F_(n+2)=F_(n+1)∪(F_(n)+4)");
    // F_2 = [2,3] ∪ [4,5]、F_3 = [2,3] ∪ [4,5] ∪ [6,7]
    s.member("F_2", &[2.5, 4.5], &[0.5, 3.5]);
    s.member("F_3", &[2.5, 4.5, 6.5], &[5.5]);
}

/// ほかの行・演算の中
#[test]
fn stages_inside_other_rows() {
    for s in thirds() {
        s.same("C_1∩[0,1/2]", "⦃x∣0<=x<=1/3⦄");
        s.same("⦃x∣x∈(C_1∖C_2)⦄", "⦃x∣1/9<x<2/9∨7/9<x<8/9⦄");
        s.same("⦃(x,y)∣x∈C_1∧0<=y<=1⦄", "⦃(x,y)∣(0<=x<=1/3∨2/3<=x<=1)∧0<=y<=1⦄");
        s.member("C_1×C_1", &[(0.1, 0.9), (0.0, 0.0)], &[(0.5, 0.1)]);
        let d = s.clone().def("B=C_2∪[2,3]");
        d.member("B", &["1/9", "5/2"], &["1/6", "3/2"]);
        let k = s.clone().slider("k", 1.0).def("B=⦃x∣x∈(C_(k)∪[2,3])⦄");
        k.member("B", &["1/3", "5/2"], &["1/2"]);
        assert_eq!(k.mesh("B").used_params(), "k");
        assert!(s.read("C_2⊆C_1").unwrap().contains("成り立つ（真）"));
        assert!(s.read("C_1⊆C_2").unwrap().contains("成り立たない（偽）"));
        s.same("C_1+[0,1/3]", "⦃x∣0<=x<=4/3⦄");
        // ∫ x dx は [0, 1/3] で 1/18、[2/3, 1] で 5/18
        for (s, row) in [(s.clone(), "@intset((x,y),(x,y)∈C_1; {d_x})(x)"), (s.clone().slider("k", 1.0), "@intset((x,y),(x,y)∈C_(k); {d_x})(x)")] {
            close("積分", value(&s, row), 1.0 / 3.0, 1e-9);
        }
        close("指示関数", value(&s, "@indicator( @cases(1, 1/3∈C_2; 0) )"), 1.0, 1e-12);
        assert!(s.read("@supof(C_3)").unwrap().contains("sup S = 1"));
    }
}

/// 区間の多い段を使う集合の行も描ける（条件で書くと「または」が多すぎる）
#[test]
fn many_pieces_inside_other_rows() {
    let [s, _] = thirds();
    let s = s.half(2.0);
    // 6 段目の区間は 64 個
    for (row, count) in [("C_6∪[2,3]", 65), ("⦃x∣x∈C_6⦄", 64), ("D=C_6∪(⦃-1⦄)", 65), ("C_7∩[0,1/3]", 64)] {
        let kind = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        let points = if row.contains("-1") { "区間 64 個と点 1 個".to_string() } else { format!("区間 {count} 個") };
        assert!(kind.contains(&points), "{row}: {kind}");
    }
    assert!(s.read("D=C_6∪(⦃-1⦄)").unwrap().starts_with("D の定義"));
    // 8 × 8 個の升。面積は (8/27)²
    let g = s.shape("C_3×C_3");
    close("面積", g.area, (8f64 / 27.0).powi(2), 1e-6);
}

/// 番号に束縛の文字: 有限個の合併・共通部分・和
#[test]
fn a_bound_index() {
    for s in thirds() {
        for s in [s.clone(), s.slider("n", 7.0)] {
            s.same("⦃x∣@bigcap(n; 0<=n<=2) x∈C_(n)⦄", "C_2");
            s.member("@bigcup(n; 1<=n<=3) C_(n)", &["1/3"], &["1/2"]);
            // 1 + 2/3 + 4/9 = 19/9
            close("Σ", value(&s, "@sum(n,0,2) {lambda} (C_(n))"), 19.0 / 9.0, 1e-9);
        }
    }
}

/// 終わりの無い共通部分: 調べた段までの図と知らせ
#[test]
fn an_endless_intersection_of_stages() {
    for s in thirds() {
        for row in ["@bigcap(n; 1<=n<=∞) C_(n)", "@bigcap(n; n∈ℕ) C_(n)"] {
            let kind = s.read(row).unwrap();
            assert!(kind.contains("まで調べた図"), "{kind}");
        }
        s.member("@bigcap(n; 1<=n<=∞) C_(n)", &[] as &[f64], &[0.5, 2.0]);
        // どの段にも入る点は、逆の写像をたどるとくり返しになる（文書 42 の ST9。前は「決められません」）
        let kind = s.read("1/4∈@bigcap(n; 1<=n<=∞) C_(n)").unwrap();
        assert!(kind.contains("（真）") && kind.contains("1/4 → 3/4 → 1/4"), "{kind}");
        s.member("@bigcup(n; 1<=n<=∞) C_(n)", &["1/3"], &[] as &[&str]);
        // 縮まない列の ⋃ は、決まらないと言う
        assert!(s.read("@bigcup(n; 1<=n<=∞) C_(n)").is_err());
    }
}

/// 深い段も、画素の細かさにまとめて描く
#[test]
fn deep_stages() {
    let [s, _] = thirds();
    let kind = s.read("C_12").unwrap();
    assert!(kind.contains("区間 4096 個"), "{kind}");
    assert!(!s.shape("C_12").is_empty());
    s.member("C_12", &["1/4"], &["1/2"]);
}

/// 記憶に入らない段は、計算できた所までを描いて、そう言う
#[test]
fn stages_too_large_to_list() {
    let s = Sets::new().def("T_0=⦃(x,y)∣0<=x<=1,0<=y<=1⦄").def("T_(n+1)=((1)/(4))T_(n)∪(((1)/(4))T_(n)+((3)/(4),0))∪(((1)/(4))T_(n)+(0,(3)/(4)))∪(((1)/(4))T_(n)+((3)/(4),(3)/(4)))");
    // 4⁸ = 65,536 個までで、4⁹ 個は並べない
    let kind = s.read("T_9").unwrap();
    assert!(kind.contains("T_8: 図形 65536 個"), "{kind}");
    assert!(s.error("(0,0)∈T_9").contains("多すぎる"));
}

/// 段の行の説明と、誤りの文
#[test]
fn definition_rows_and_errors() {
    for s in thirds() {
        let kind = s.read(THIRDS).unwrap();
        assert!(kind.starts_with("C_{n+1} の定義（集合の漸化式）"), "{kind}");
        let head = s.mesh(THIRDS).scene_head();
        assert!(head.contains("C_{k}") && head.contains("k=3"), "{head}");
    }
    // 初めの段が無い
    let s = Sets::new().def(THIRDS);
    assert!(s.mesh(THIRDS).scene_head().contains("初めの段がありません"));
    assert!(s.error("C_2").contains("初めの段がありません"), "{}", s.error("C_2"));
    let s = Sets::new().def("C_2=[0,1]").def(THIRDS);
    assert!(s.error("C_1").contains("初めの段は C_2"), "{}", s.error("C_1"));
    // 番号の値が決まらない
    let [s, _] = thirds();
    // 長さは、番号の式で答える（集合の書き方。`set_writings.rs`）
    assert!(s.read("{lambda} (C_(m))").unwrap().starts_with("λ(C_m) = (2/3)^(m)"));
    for row in ["C_(m)", "1/2∈C_(m)", "C_(m)∪[2,3]"] {
        assert!(s.error(row).contains("変数 'm' はここでは使えません"), "{row}: {}", s.error(row));
    }
    // 自分に戻る定義（ほかの行を通っても、終わらなくならない）
    let s = Sets::new().def("C_0=⦃x∣x∈(A)⦄").def("A=⦃x∣x∈(C_1)⦄").def(THIRDS);
    assert!(s.read("C_1").is_err());
}

/// 数・ベクトルの漸化式は今までどおり
#[test]
fn recurrences_of_numbers_stay() {
    let s = Sets::new().slider("a1", 1.0).def("a_(n+1)=((1)/(2))a_(n)");
    assert_eq!(value(&s, "a_4"), 0.125);
    let s = Sets::new().def("a_0=[0,1]").def("a_(n+1)=((1)/(2))a_(n)");
    assert!(!s.read("a_(n+1)=((1)/(2))a_(n)").unwrap_or_default().contains("集合"));
}

/// table(C, 5) は初めの段から
#[test]
fn the_table_of_stages() {
    for s in thirds() {
        let kind = s.read("{table} (C,5)").unwrap();
        // 1 + 2 + 4 + 8 + 16
        assert!(kind.contains("5 段") && kind.contains("帯 31 本"), "{kind}");
        let kind = s.set("zero=true").read("{table} (C,3)").unwrap();
        assert!(kind.contains("帯 7 本"), "{kind}");
    }
}

// ---- 漸化式（平面） ----

/// 縮めた写しを 3 つ: 直角三角形の面積は (3/4)ᵏ ずつ減る
#[test]
fn copies_of_a_triangle() {
    let s = Sets::new().def("T_0=⦃(x,y)∣x>=0∧y>=0∧x+y<=1⦄").def("T_(n+1)=((1)/(2))T_(n)∪(((1)/(2))T_(n)+((1)/(2),0))∪(((1)/(2))T_(n)+(0,(1)/(2)))").half(1.0);
    for k in 0..6 {
        close(&format!("{k} 段の面積"), s.shape(&format!("T_{k}")).area, 0.5 * 0.75f64.powi(k), 0.03);
    }
    s.member("T_2", &[(0.0, 0.0), (0.5, 0.5), (0.25, 0.0)], &[(0.3, 0.3), (0.2, 0.2)]);
    let kind = s.read("T_4").unwrap();
    assert!(kind.contains("図形 81 個"), "{kind}");
}

/// 写像の像（回して縮める）と、線分から始める図形
#[test]
fn images_under_affine_maps() {
    // 45° 回して 1/√2 倍: (x, y) ↦ ((x − y)/2, (x + y)/2)
    let s = Sets::new()
        .def("L_0=⦃(t,0)∣0<=t<=1⦄")
        .def("f(x,y)=(((x-y)/(2)),((x+y)/(2)))")
        .def("g(x,y)=(1-((x+y)/(2)),((x-y)/(2)))")
        .def("L_(n+1)=f(L_(n))∪g(L_(n))");
    // 1 段目は (0,0)–(1/2,1/2)–(1,0)
    s.member("L_1", &[(0.0, 0.0), (0.5, 0.5), (0.25, 0.25), (0.75, 0.25)], &[(0.5, 0.0), (0.5, 0.4)]);
    for k in 1..7 {
        close(&format!("{k} 段の長さ"), s.shape(&format!("L_{k}")).solid, 2f64.powf(0.5 * k as f64), 1e-3);
    }
}

/// 写像の像をずらす・倍にする
#[test]
fn shifted_images() {
    let s = Sets::new()
        .def("T_0=⦃(x,y)∣x>=0∧y>=0∧x+y<=4⦄")
        .def("f(x,y)=(((x)/(2)),((y)/(2)))")
        .def("T_(n+1)=f(T_(n))∪(f(T_(n))+(2,0))∪(f(T_(n))+(0,2))");
    for k in [1, 3, 5] {
        close(&format!("{k} 段の面積"), s.shape(&format!("T_{k}")).area, 8.0 * 0.75f64.powi(k), 0.03);
    }
    assert!(s.read("T_5").unwrap().contains("図形 243 個"));
    s.member("T_1", &[(2.0, 2.0), (1.0, 1.0), (4.0, 0.0)], &[(1.5, 1.5)]);
    s.member("f(T_1)+(2,0)", &[(4.0, 0.0), (3.0, 1.0)], &[(1.0, 0.0)]);
    let s = Sets::new().def("C_0=[0,1]").def("g(x)=((x)/(3))").def("C_(n+1)=g(C_(n))∪(g(C_(n))+((2)/(3)))");
    close("長さ", value(&s, "{lambda} (C_3)"), 8.0 / 27.0, 1e-12);
}

/// 円板と、開いた縁
#[test]
fn copies_of_a_disk() {
    let s = Sets::new().def("D_0=⦃(x,y)∣x^(2)+y^(2)<1⦄").def("D_(n+1)=((1)/(2))D_(n)-((1)/(2),0)∪((1)/(2))D_(n)+((1)/(2),0)").half(1.0);
    close("面積", s.shape("D_4").area, PI / 16.0, 0.03);
    s.member("D_1", &[(0.5, 0.0), (0.9, 0.0)], &[(1.0, 0.0), (0.0, 0.0), (0.5, 0.5)]);
}

/// 条件だけの領域（形に直せないもの）も、書き直した集合のまま次の段へ
#[test]
fn regions_without_a_shape() {
    let s = Sets::new().def("E_0=⦃(x,y)∣y>=x^(2)⦄").def("E_(n+1)=E_(n)∩(E_(n)+(1,0))");
    s.member("E_1", &[(0.0, 1.0), (1.0, 1.0)], &[(0.0, 0.5), (2.0, 3.0)]);
}

// ---- 平面の終わりの無い ⋃・⋂ ----

/// 指示の例: ⋂ {x² + y² ≤ 1 + 1/n} と ⋂ {< 1 + 1/n} は閉じた円板、⋃ {≤ 1 − 1/n} は開いた円板
#[test]
fn shrinking_and_growing_disks() {
    let s = Sets::new();
    for sign in ["<=", "<"] {
        for range in ["1<=n<=∞", "n∈ℕ"] {
            let set = format!("@bigcap(n; {range}) ⦃(x,y)∣x^(2)+y^(2){sign}1+((1)/(n))⦄");
            s.member(&set, &[(1.0, 0.0), (0.6, 0.8), (0.0, 0.0)], &[(1.001, 0.0), (1.0, 0.1)]);
            s.same(&set, "⦃(x,y)∣x^(2)+y^(2)<=1⦄");
        }
    }
    let grow = "@bigcup(n; 1<=n<=∞) ⦃(x,y)∣x^(2)+y^(2)<=1-((1)/(n))⦄";
    s.member(grow, &[(0.0, 0.0), (0.999, 0.0)], &[(1.0, 0.0), (0.6, 0.8), (1.1, 0.0)]);
    s.same(grow, "⦃(x,y)∣x^(2)+y^(2)<1⦄");
}

/// 中心と半径が一緒に動く: 原点で触れ合う円板 (x − c)² + y² ≤ c²、c = 1 − 1/n は、x² + y² < 2x と、いつも入る原点
#[test]
fn disks_touching_at_a_point() {
    let s = Sets::new();
    for set in ["@bigcup(n; 1<=n<=∞) ⦃(x,y)∣(x-(1-((1)/(n))))^(2)+y^(2)<=(1-((1)/(n)))^(2)⦄", "@bigcup(n; 1<=n<=∞) ⦃(x,y)∣x^(2)+y^(2)<=2(1-((1)/(n)))x⦄"] {
        s.member(set, &[(0.0, 0.0), (1.0, 0.0), (1.99, 0.0), (0.01, 0.0)], &[(2.0, 0.0), (1.0, 1.0), (-0.1, 0.0), (0.0, 0.1)]);
        close("面積", s.shape(set).area, PI, 0.01);
    }
    // 中心だけが動く帯は分けられないが、点ごとの所属は決まる: (x − 1/n)² + y² ≤ 1 の共通部分
    let moving = "@bigcap(n; 1<=n<=∞) ⦃(x,y)∣(x-((1)/(n)))^(2)+y^(2)<=1⦄";
    s.member(moving, &[(1.0, 0.0), (0.5, 0.5), (0.0, 0.0)], &[(-0.5, 0.0), (1.1, 0.0)]);
    // 図は、調べた番号までと知らせる: 2 つの円板（中心 (1, 0) と (0, 0)）の重なり 2π/3 − √3/2
    let g = s.shape(moving);
    close("重なりの面積", g.area, 2.0 * PI / 3.0 - 0.75f64.sqrt(), 0.04);
    assert!(g.kind.contains("調べた"), "{}", g.kind);
}

/// 族の名前・集合の名前・スライダーを通しても同じ
#[test]
fn the_same_through_names() {
    let s = Sets::new().def("D_(n)=⦃(x,y)∣x^(2)+y^(2)<=1+((1)/(n))⦄").def("A=@bigcap(n; 1<=n<=∞) D_(n)").def("B=@bigcap(n; 1<=n<=∞) ⦃(x,y)∣x^(2)+y^(2)<=1+((1)/(n))⦄");
    for set in ["@bigcap(n; 1<=n<=∞) D_(n)", "@bigcap(n; n∈ℕ) D_(n)", "A", "B"] {
        s.member(set, &[(1.0, 0.0), (0.6, 0.8)], &[(1.01, 0.0)]);
        s.same(set, "⦃(x,y)∣x^(2)+y^(2)<=1⦄");
    }
    s.same("A∩⦃(x,y)∣x>=0⦄", "⦃(x,y)∣x^(2)+y^(2)<=1∧x>=0⦄");
    for r in [1.0, 2.0] {
        // 同じ名前のスライダー n があっても
        let s = Sets::new().slider("r", r).slider("n", 3.0);
        let set = "@bigcap(n; 1<=n<=∞) ⦃(x,y)∣x^(2)+y^(2)<=r^(2)+((1)/(n))⦄";
        s.same(set, &format!("⦃(x,y)∣x^(2)+y^(2)<={}⦄", r * r));
        assert_eq!(s.mesh(set).used_params(), "r");
    }
}

/// 限りなく大きくなる・小さくなる・動かない条件
#[test]
fn limits_of_other_conditions() {
    let s = Sets::new();
    // 円板が平面の全部に広がる・点 1 つに縮む
    s.member("@bigcup(n; 1<=n<=∞) ⦃(x,y)∣x^(2)+y^(2)<=n⦄", &[(100.0, 0.0)], &[]);
    s.member("@bigcap(n; 1<=n<=∞) ⦃(x,y)∣x^(2)+y^(2)<=((1)/(n))⦄", &[(0.0, 0.0)], &[(0.01, 0.0)]);
    s.member("@bigcap(n; 1<=n<=∞) ⦃(x,y)∣x^(2)+y^(2)<((1)/(n))⦄", &[(0.0, 0.0)], &[(0.01, 0.0)]);
    // 帯 0 < y < 1/n は、どの点も最後には外れる
    s.member("@bigcap(n; 1<=n<=∞) ⦃(x,y)∣0<y<((1)/(n))⦄", &[], &[(0.0, 0.0), (0.0, 0.001)]);
    // 番号の無い条件が混ざる
    let half = "@bigcap(n; 1<=n<=∞) ⦃(x,y)∣x>0∧x^(2)+y^(2)<=1+((1)/(n))⦄";
    s.member(half, &[(1.0, 0.0)], &[(0.0, 0.0)]);
    s.same(half, "⦃(x,y)∣x>0∧x^(2)+y^(2)<=1⦄");
    // 初めの番号・狭くなる放物線の器 y ≥ n x²（極限は半直線 x = 0, y ≥ 0）
    s.member("@bigcap(n; 1<=n<=∞) ⦃(x,y)∣y>=nx^(2)⦄", &[(0.0, 0.0), (0.0, 3.0)], &[(0.1, 1.0), (0.0, -1.0)]);
    s.same("@bigcap(n; 1<=n<=∞) ⦃(x,y)∣x^(2)+y^(2)<=n⦄", "⦃(x,y)∣x^(2)+y^(2)<=1⦄");
    s.same("@bigcup(n; 2<=n<=∞) ⦃(x,y)∣x^(2)+y^(2)<=((4)/(n))⦄", "⦃(x,y)∣x^(2)+y^(2)<=2⦄");
}

/// 標本の間にだけ山のある条件を、「偽」と言わない（n = 5000 だけで成り立つ）
#[test]
fn a_narrow_bump_is_not_denied() {
    let s = Sets::new();
    for row in ["1/2∈⦃x∣@exists(n∈ℕ) x<e^(-(n-5000)^(2))⦄", "(1/2,0)∈@bigcup(n; 1<=n<=∞) ⦃(x,y)∣x^(2)+y^(2)<e^(-(n-5000)^(2))⦄"] {
        let kind = s.read(row).unwrap();
        assert!(!kind.contains("成り立たない（偽）"), "{row}: {kind}");
    }
    // 行き来するだけの条件は決まる: 半径² が 1 と 3 の ⋂・⋃
    let set = "⦃(x,y)∣x^(2)+y^(2)<=2+(-1)^(n)⦄";
    s.same(&format!("@bigcap(n; 1<=n<=∞) {set}"), "⦃(x,y)∣x^(2)+y^(2)<=1⦄");
    s.same(&format!("@bigcup(n; 1<=n<=∞) {set}"), "⦃(x,y)∣x^(2)+y^(2)<=3⦄");
}

/// 上極限・下極限
#[test]
fn upper_and_lower_limits() {
    let s = Sets::new().def("D_(n)=⦃(x,y)∣x^(2)+y^(2)<=2+(-1)^(n)⦄");
    // 半径² が 1 と 3 を行き来する
    s.same("@limsup(n,∞) D_(n)", "⦃(x,y)∣x^(2)+y^(2)<=3⦄");
    s.same("@liminf(n,∞) D_(n)", "⦃(x,y)∣x^(2)+y^(2)<=1⦄");
    let s = Sets::new();
    s.member("@limsup(n,∞) ⦃(x,y)∣x^(2)+y^(2)<=1+((1)/(n))⦄", &[(1.0, 0.0)], &[(1.01, 0.0)]);
    s.member("@liminf(n,∞) ⦃(x,y)∣x^(2)+y^(2)<=1-((1)/(n))⦄", &[(0.99, 0.0)], &[(1.0, 0.0)]);
}

/// 伸ばした数の集合を番号に使う線の族
#[test]
fn lines_with_scaled_indices() {
    let s = Sets::new();
    // 傾きが偶数の直線
    for set in ["⦃y=nx∣n∈2ℤ⦄"] {
        s.member(set, &[(1.0, 2.0), (1.0, -4.0), (0.0, 0.0), (0.5, 1.0)], &[(1.0, 1.0), (0.0, 1.0)]);
        let g = s.shape(set);
        assert!(g.solid > 40.0 && g.kind.contains("n ∈ 2ℤ のすべての和"), "{set}: {g:?}");
    }
}
