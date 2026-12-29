//! 選んだ元（文書 28 の RL1。`core/src/views/choice.rs`）のテスト: 手で計算した答えと、今までの読みが変わらないこと
#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Act, Role, Scene, Write};
use view::{points, Sheet};

const DELTA: &str = "{Delta}=[0,0.3,0.5,1]";
const ZETA: &str = "{zeta}_(k)∈[x_(k-1),x_(k)]";
const F: &str = "f(x)=x^(2)";

/// 行 `row` に加えて、値を y = … のグラフで読む式 `e` の値
fn value(rows: &[&str], settings: &[(&str, &str)], e: &str) -> f64 {
    let y = format!("y={e}");
    let mut all = rows.to_vec();
    all.push(&y);
    let s = settings.iter().fold(Sheet::new(&all), |s, (k, v)| s.set(k, v));
    s.graph(all.len() - 1, &[0.0])[0]
}

fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9, "{a} と {b}");
}

/// 行 `k` の説明を 1 つの文に
fn notes(s: &Sheet, k: usize) -> String {
    text(&s.scene(k))
}

fn text(s: &Scene) -> String {
    s.notes.join(" / ")
}

/// ζ の選び方を決めた図
fn zeta(rows: &[&str], pick: &str) -> Sheet {
    let mut all = vec![DELTA, ZETA, F];
    all.extend(rows);
    Sheet::new(&all).set("@zeta pick", pick)
}

// ---------------------------------------------------------------- 行と選び方

#[test]
fn a_choice_is_one_point_of_the_set() {
    // 決めていない名前の c∈[0,1] は、まだ動かしていなければ真ん中
    let s = Sheet::new(&["c∈[0,1]", "c"]);
    let scene = s.scene(0);
    assert!(scene.kind.contains("選んだ元（手で動かす）"), "{}", scene.kind);
    assert_eq!(s.read(0).unwrap().def.as_deref(), Some("c"));
    near(value(&["c∈[0,1]"], &[], "c^(2)"), 0.25);
    // 同じ名前のスライダーにもできる
    assert!(scene.actions.iter().any(|a| a.what == Act::AddRows(vec!["c=0.5".into()])));
    // つかんだ所は、左端から右端までの割合で書き戻す
    assert_eq!(scene.handles.len(), 1);
    assert_eq!(scene.handles[0].write[0], Write::Share("at".into(), 0.0, 1.0));
}

#[test]
fn rules_pick_the_ends_and_the_middle() {
    // Σ ζ_k² Δx_k（Δ = [0, 0.3, 0.5, 1]）: 右端 0.09·0.3 + 0.25·0.2 + 1·0.5 = 0.577、左端 0.09·0.2 + 0.25·0.5 = 0.143、
    // 真ん中 0.0225·0.3 + 0.16·0.2 + 0.5625·0.5 = 0.32
    let rows = [DELTA, ZETA, F];
    for (pick, want) in [("right", 0.577), ("left", 0.143), ("middle", 0.32)] {
        near(value(&rows, &[("@zeta pick", pick)], "@sum(k,1,n) f({zeta}_(k)) @lap x_(k)"), want);
    }
    // 割合 1/4: ζ = (0.075, 0.35, 0.625)
    near(value(&rows, &[("@zeta pick", "share"), ("@zeta share", "0.25")], "{zeta}_(1)+{zeta}_(2)+{zeta}_(3)"), 1.05);
    // 自分で: ζ_1 = 0.1、ζ_2 = 0.4、ζ_3 = 0.9 で 0.44（文書 28 の 2.8）
    let hand = [("@zeta at.1", "0.3333333333333333"), ("@zeta at.2", "0.5"), ("@zeta at.3", "0.8")];
    near(value(&rows, &hand, "@sum(k,1,n) f({zeta}_(k)) @lap x_(k)"), 0.44);
}

#[test]
fn hand_picked_points_keep_their_share() {
    // 分割の点を 0.5 → 0.6 に動かすと、割合 0.5 の ζ_2 は 0.4 → 0.45
    let set = [("@zeta at.2", "0.5")];
    near(value(&[DELTA, ZETA], &set, "{zeta}_(2)"), 0.4);
    near(value(&["{Delta}=[0,0.3,0.6,1]", ZETA], &set, "{zeta}_(2)"), 0.45);
}

#[test]
fn random_picks_stay_inside_and_can_be_redrawn() {
    let at = |seed: &str, k: i64| value(&[DELTA, ZETA], &[("@zeta pick", "random"), ("@zeta seed", seed)], &format!("{{zeta}}_({k})"));
    for seed in ["1", "2", "3"] {
        for (k, a, b) in [(1, 0.0, 0.3), (2, 0.3, 0.5), (3, 0.5, 1.0)] {
            let v = at(seed, k);
            assert!(a < v && v < b, "種 {seed} の ζ_{k} = {v}");
        }
    }
    assert_eq!(at("1", 2), at("1", 2));
    assert_ne!(at("1", 2), at("2", 2));
    // 乱数のとき、ボタン「乱数」は種を進める
    let s = Sheet::new(&["c∈[0,1]"]).set("pick", "random").set("seed", 4).scene(0);
    assert!(s.actions.iter().any(|a| a.what == Act::Set("seed".into(), "5".into())));
}

#[test]
fn best_places_of_a_function() {
    // x² − x は [0, 1] の 1/2 で最小、端で最大（初めの端 0）。x³ − 3x は [−2, 1.5] の −1 で最大 2、左端 −2 で最小 −2（x = 1 と同じ値で、端が先）
    let g = "g(x)=x^(2)-x";
    near(value(&["c∈[0,1]", g], &[("@c pick", "min"), ("@c by", "g")], "c"), 0.5);
    near(value(&["c∈[0,1]", g], &[("@c pick", "max"), ("@c by", "g")], "c"), 0.0);
    near(value(&["c∈[-2,1.5]"], &[("@c pick", "max"), ("@c by", "x^(3)-3x")], "c"), -1.0);
    // 小区間ごとの x² の最大は右端
    near(value(&[DELTA, ZETA, F], &[("@zeta pick", "max"), ("@zeta by", "f")], "@sum(k,1,n) f({zeta}_(k)) @lap x_(k)"), 0.577);
    // 開いた端に近づくほど大きくなるなら、最大の所は無い
    let s = Sheet::new(&["c∈(0,1)", F]).set("pick", "max").set("by", "f").scene(0);
    assert!(s.problem.as_deref().unwrap_or("").contains("最大になる所がありません"), "{:?}", s.problem);
}

#[test]
fn rationals_have_the_smallest_denominator() {
    // (0, 0.3) の中で分母がいちばん小さいのは 1/4、(0.3, 0.5) は 1/3、(0.5, 1) は 2/3: 0.3/16 + 0.2/9 + 0.5·4/9 = 0.263194…
    let rows = [DELTA, ZETA, F];
    let q = [("@zeta pick", "rational")];
    near(value(&rows, &q, "@sum(k,1,n) f({zeta}_(k)) @lap x_(k)"), 0.3 / 16.0 + 0.2 / 9.0 + 2.0 / 9.0);
    near(value(&rows, &q, "{zeta}_(2)"), 1.0 / 3.0);
    // 有理数かどうかは、由来で決まる（小数では決めない）
    let one = "@indicator(@cases(1,({zeta}_(k))∈ℚ;0))";
    let sum = format!("@sum(k,1,n) {one} @lap x_(k)");
    near(value(&rows, &q, &sum), 1.0);
    near(value(&rows, &[("@zeta pick", "irrational")], &sum), 0.0);
    // 自分の例: [√2, 3/2] の有理数は 10/7 = 1.42857…（分母 1〜6 の分数は入らない）
    near(value(&["c∈[sqrt(2),3/2]"], &[("@c pick", "rational")], "c"), 10.0 / 7.0);
}

#[test]
fn sets_of_every_shape() {
    // 有限集合: 左端 1・右端 5・真ん中 2
    for (pick, want) in [("left", 1.0), ("right", 5.0), ("middle", 2.0)] {
        near(value(&["c∈⦃1,2,5⦄"], &[("@c pick", pick)], "c"), want);
    }
    // 区間の和: すき間は数えない。長さ 2 の割合 3/4 は 2.5
    near(value(&["c∈[0,1]∪[2,3]"], &[("@c pick", "share"), ("@c share", "0.75")], "c"), 2.5);
    // つかんですき間 1.8 へ動かすと、近いほうの端 2 で止まる
    near(value(&["c∈[0,1]∪[2,3]"], &[("@c at", "0.6")], "c"), 2.0);
    // 条件で書いた集合: x² = 2 の右端は √2、名前を付けた集合も
    near(value(&["c∈⦃x∣x^(2)=2⦄"], &[("@c pick", "right")], "c"), 2f64.sqrt());
    near(value(&["A=⦃x∣x^(2)<=4⦄", "c∈A"], &[("@c pick", "left")], "c"), -2.0);
    // 終わりの無い集合
    near(value(&["c∈ℝ"], &[], "c"), 0.0);
    near(value(&["c∈ℕ"], &[("@c pick", "left")], "c"), 1.0);
}

#[test]
fn mean_value_theorem() {
    // f = x³、[0, 2]: 傾き 4 = 3c² で c = 2/√3
    let rows = ["f(x)=x^(3)", "c∈⦃x∣f'(x)=((f(2)-f(0))/(2-0)),0<x<2⦄"];
    near(value(&rows, &[], "c"), 2.0 / 3f64.sqrt());
}

#[test]
fn points_on_a_circle() {
    let rows = ["P∈⦃(x,y)∣x^(2)+y^(2)=1⦄", "P"];
    let s = Sheet::new(&rows);
    let scene = s.scene(0);
    assert_eq!(scene.handles[0].write[..2], [Write::Setting("px".into()), Write::Setting("py".into())]);
    // 動かしていなければ (1, 0)。(3, 4) へつかんで動かすと、いちばん近い円の上の点 (0.6, 0.8)
    let at = |s: &Sheet| points(s.scene(0).points.iter().find(|l| l.role == Role::Main).unwrap())[0];
    let p = at(&s);
    assert!((p[0] - 1.0).abs() < 1e-12 && p[1].abs() < 1e-12, "{p:?}");
    let q = at(&s.clone().set("px", 3).set("py", 4));
    assert!((q[0] - 0.6).abs() < 1e-9 && (q[1] - 0.8).abs() < 1e-9, "{q:?}");
    // 円板: 中の点はそのまま、外の点は縁へ
    let disk = Sheet::new(&["P∈⦃(x,y)∣x^(2)+y^(2)<=4⦄"]);
    let q = at(&disk.clone().set("px", 0.5).set("py", -0.25));
    assert_eq!(q, [0.5, -0.25, 0.0]);
    let q = at(&disk.set("px", 0).set("py", 5));
    assert!(q[0].abs() < 1e-6 && (q[1] - 2.0).abs() < 1e-6, "{q:?}");
    // 点として使える: |P| = 1
    let v = value(&["P∈⦃(x,y)∣x^(2)+y^(2)=1⦄"], &[("@P px", "3"), ("@P py", "4")], "abs(P)");
    near(v, 1.0);
}

#[test]
fn choices_that_do_not_exist_say_why() {
    let problem = |row: &str, pick: &str| Sheet::new(&[row]).set("pick", pick).scene(0).problem.unwrap_or_default();
    assert!(problem("c∈(0,1]", "left").contains("開いた端"));
    assert!(problem("c∈ℝ", "left").contains("左端がありません"));
    assert!(problem("c∈⦃1,2⦄", "irrational").contains("無理数がありません"));
    // ボタンは残る（ほかの選び方に戻せる）
    assert!(!Sheet::new(&["c∈(0,1]"]).set("pick", "left").scene(0).actions.is_empty());
    assert!(Sheet::new(&["c∈⦃x∣x^(2)=-1⦄"]).error(0).contains("空"));
}

// ---------------------------------------------------------------- 説明（2.5a の (a)）

#[test]
fn explanations_of_rules() {
    let note = |delta: &str, pick: &str| notes(&Sheet::new(&[delta, ZETA]).set("pick", pick), 1);
    assert!(note(DELTA, "left").contains(r"\zeta_{k}=x_{k-1}"), "{}", note(DELTA, "left"));
    assert!(note(DELTA, "middle").contains(r"\zeta_{k}=\frac{x_{k-1}+x_{k}}{2}"), "{}", note(DELTA, "middle"));
    // 等分なら k の式: [0, 1] の 4 等分の真ん中は (2k − 1)/8、右端は k/4
    let even = "{Delta}={partition}([0,1],4)";
    assert!(note(even, "middle").contains(r"=\frac{2k-1}{8}"), "{}", note(even, "middle"));
    assert!(note(even, "right").contains(r"=\frac{k}{4}"), "{}", note(even, "right"));
    // [1, 3] の 4 等分の真ん中: 1 + (2k − 1)/4
    let moved = note("{Delta}={partition}([1,3],4)", "middle");
    assert!(moved.contains(r"=1+\frac{2k-1}{4}"), "{moved}");
    // 手や乱数なら値の並び、有理数からなら集合と分数
    let hand = Sheet::new(&[DELTA, ZETA]).set("at.1", 1.0 / 3.0).set("at.3", 0.8);
    assert!(notes(&hand, 1).contains(r"\zeta=\left(0.1,0.4,0.9\right)"), "{}", notes(&hand, 1));
    let q = note(DELTA, "rational");
    assert!(q.contains(r"\in\mathbb{Q}\cap \left[x_{k-1},x_{k}\right]") && q.contains(r"\frac{1}{4},\frac{1}{3},\frac{2}{3}"), "{q}");
    assert!(note(DELTA, "any").contains("任意"));
}

#[test]
fn many_points_need_no_list() {
    // 区間が 10⁹ 個でも、番号から直に計算する: 右端の ζ_k = k/10⁹
    let rows = ["{Delta}={partition}([0,1],1000000000)", ZETA];
    near(value(&rows, &[("@zeta pick", "right")], "{zeta}_(500000000)"), 0.5);
    let s = Sheet::new(&rows).set("pick", "right").scene(1);
    assert!(s.kind.contains("1000000000 個"), "{}", s.kind);
}

// ---------------------------------------------------------------- 余った番号（2.3）

/// 行 k が描く点（⚙ を通った、画面と同じ入口）
fn drawn(s: &Sheet, k: usize) -> Vec<Vec<f64>> {
    let kind = s.kind(k);
    assert!(kind.contains("点 × "), "{kind}");
    let n: usize = kind.split("点 × ").nth(1).unwrap().split(|c: char| !c.is_ascii_digit()).next().unwrap().parse().unwrap();
    vec![Vec::new(); n]
}

#[test]
fn free_indices_run_over_all_numbers() {
    let s = zeta(&["f({zeta}_(k))", "({zeta}_(k),f({zeta}_(k)))", "[x_(k-1),x_(k)]", "(x_(k),0)", "x={zeta}_(k)"], "left");
    // f(ζ_k) は 3 つ、点は 3 つ、分割の点は 0 からなので 4 つ
    assert!(s.kind(3).contains("× 3") && s.kind(3).contains("k = 1〜3"), "{}", s.kind(3));
    assert_eq!(drawn(&s, 4).len(), 3);
    assert_eq!(drawn(&s, 6).len(), 4);
    let i = s.scene(5);
    assert!(i.kind.contains("3 個") && text(&i).contains("[0, 0.3], [0.3, 0.5], [0.5, 1]"), "{} {}", i.kind, text(&i));
    // 縦の線が 3 本
    assert!(s.kind(7).contains("× 3"), "{}", s.kind(7));
}

#[test]
fn lists_and_sequences_use_the_same_rule() {
    let s = Sheet::new(&["L=[1,2,4]", "(L_(k),k)", "a_(n)=1/n", "(m,a_(m))", "(L_(k),a_(k))", "{interp}((L_(k),k))(x)", "L_(k+1)-L_(k)"]);
    assert_eq!(drawn(&s, 1).len(), 3);
    // 数列には終わりが無いので、表示範囲の右の端（10）まで
    assert_eq!(drawn(&s, 3).len(), 10);
    assert!(s.kind(3).contains("この先も続きます"), "{}", s.kind(3));
    // 並びと一緒なら、番号の合う 3 つ
    assert_eq!(drawn(&s, 4).len(), 3);
    // 3 点 (1, 1), (2, 2), (4, 3) を通る 2 次式の x = 0 の値: 1·(8/3) − 2·2 + 3·(1/3) = −1/3
    let y = Sheet::new(&["L=[1,2,4]", "y={interp}((L_(k),k))(x)"]).graph(1, &[0.0])[0];
    near(y, -1.0 / 3.0);
    // 差は番号 1〜2 の 2 つ
    assert!(s.kind(6).contains("× 2"), "{}", s.kind(6));
}

#[test]
fn a_decided_index_stays_single() {
    // k のスライダーがあれば、その 1 つ（今までの道）
    let s = Sheet::new(&[DELTA, "x_(k)", "y=x_(k)"]).param("k", 2.0);
    assert!(!s.kind(1).contains("並べて"), "{}", s.kind(1));
    near(s.graph(2, &[0.0])[0], 0.5);
    // Σ が束縛する k は、余った文字ではない
    near(value(&[DELTA], &[], "@sum(k,1,3) x_(k)"), 1.8);
}

#[test]
fn recurrences_are_still_definitions() {
    // = 0 の形の漸化式（番号 n を並べる行ではない）
    let s = Sheet::new(&["a_(n+2)-5a_(n+1)+6a_(n)=0"]).param("a0", 0.0).param("a1", 1.0);
    assert_eq!(s.read(0).unwrap().def.as_deref(), Some("a"), "{}", s.kind(0));
    // 有理数かどうかの真偽も、選んだ値の式で決まる: [0, 1] の真ん中 1/2
    assert!(Sheet::new(&["c∈[0,1]", "c∈ℚ"]).kind(1).contains("成り立つ（真）"));
}

#[test]
fn a_rule_written_as_a_row() {
    // ζ_k = (x_{k−1} + x_k)/2 と行で書いたもの: 番号は 1 から 3
    let s = Sheet::new(&[DELTA, "{zeta}_(k)=(x_(k-1)+x_(k))/2", "{zeta}_(k)"]);
    assert!(text(&s.scene(1)).contains("0.15, 0.4, 0.75"), "{}", text(&s.scene(1)));
    assert_eq!(s.read(1).unwrap().def.as_deref(), Some("zeta"));
    assert!(s.kind(2).contains("× 3"), "{}", s.kind(2));
}

#[test]
fn many_numbers_are_drawn_as_points() {
    let s = Sheet::new(&["{Delta}={partition}([0,1],5000)", "(x_(k),k/5000)"]).scene(1);
    assert_eq!(points(&s.points[0]).len(), 5001);
}

// ---------------------------------------------------------------- 任意（2.3a）

/// 任意の c を使う行の説明
fn any(rows: &[&str], names: &[&str]) -> String {
    let s = names.iter().fold(Sheet::new(rows), |s, n| s.set(&format!("@{n} pick"), "any"));
    // 時計を止めて読む（混んだ機械では 1 区切りで終わらず、途中の説明になる）
    graph_core::timing::with_test_clock(0.0, || notes(&s, rows.len() - 1))
}

#[test]
fn arbitrary_values_have_a_range() {
    let c = "c∈[0,1]";
    assert!(any(&[c, "c^(2)-c"], &["c"]).contains(r"-0.25\le c^{2}-c\le 0"), "{}", any(&[c, "c^(2)-c"], &["c"]));
    // 開いた端は取らない
    let open = any(&["c∈(0,1)", "c"], &["c"]);
    assert!(open.contains("0<c<1"), "{open}");
    // 同じ名前は同じ元、違う名前は別々に動く
    assert!(any(&[c, "c-c"], &["c"]).contains("=0") && any(&[c, "c-c"], &["c"]).contains("どの選び方でも"));
    let two = any(&[c, "d∈[0,1]", F, "abs(f(c)-f(d))"], &["c", "d"]);
    assert!(two.contains(r"0\le ") && two.contains(r"\le 1") && !two.contains("標本"), "{two}");
    // 定数の関数は、どの選び方でも同じ
    let five = any(&[DELTA, ZETA, "g(x)=5+0x", "@sum(k,1,n) g({zeta}_(k)) @lap x_(k)"], &["zeta"]);
    assert!(five.contains("=5") && five.contains("どの選び方でも"), "{five}");
}

#[test]
fn arbitrary_sums_lie_between_lower_and_upper() {
    let s = any(&[DELTA, ZETA, F, "@sum(k,1,n) f({zeta}_(k)) @lap x_(k)"], &["zeta"]);
    assert!(s.contains(r"0.143\le ") && s.contains(r"\le 0.577") && !s.contains("標本"), "{s}");
    assert!(s.contains(r"\Delta x_{k}"), "{s}");
    // x の n 等分は 1/2 ∓ 1/(2n): n = 40 で 0.4875 から 0.5125（項が多いときの道）
    let s = any(&["{Delta}={partition}([0,1],40)", ZETA, "@sum(k,1,n) {zeta}_(k) @lap x_(k)"], &["zeta"]);
    assert!(s.contains(r"0.4875\le ") && s.contains(r"\le 0.5125"), "{s}");
}

#[test]
fn rational_or_not_is_decided_by_the_formula() {
    let one = |v: &str| format!("@indicator(@cases(1,({v})∈ℚ;0))");
    let c = any(&["c∈[0,1]", &one("c")], &["c"]);
    assert!(c.contains(r"0\le ") && c.contains(r"\le 1"), "{c}");
    // Σ 1_ℚ(ζ_k) Δx_k は 0 から 1（区間が 40 個でも）
    for delta in [DELTA, "{Delta}={partition}([0,1],40)"] {
        let s = any(&[delta, ZETA, &format!("@sum(k,1,n) {} @lap x_(k)", one("{zeta}_(k)"))], &["zeta"]);
        assert!(s.contains(r"0\le ") && s.contains(r"\le 1"), "{s}");
    }
    // 番号ごとの行・1 つだけの行でも、値として読む
    let row = one("{zeta}_(k)");
    let s = Sheet::new(&[DELTA, ZETA, &row, &one("{zeta}_(2)")]).set("@zeta pick", "rational");
    assert!(s.kind(2).contains("× 3"), "{}", s.kind(2));
    s.kind(3);
    assert!(any(&[DELTA, ZETA, &row], &["zeta"]).contains("k=1 の値"));
    // x·1_ℚ(x) を [0, √2] で: 上限 √2 は無理数なので取らない
    let g = format!("g(x)=x {}", one("x"));
    let s = any(&["c∈[0,sqrt(2)]", &g, "g(c)"], &["c"]);
    assert!(s.contains(r"0\le ") && s.contains("<1.41421"), "{s}");
}

#[test]
fn products_and_shared_choices() {
    let two = ["c∈[-1,2]", "d∈[-3,1]"];
    // c d の角は 3, −1, −6, 2。c² + d は 0〜4 と −3〜1 の和
    let s = any(&[two[0], two[1], "c d"], &["c", "d"]);
    assert!(s.contains(r"-6\le ") && s.contains(r"\le 3") && !s.contains("標本"), "{s}");
    let s = any(&[two[0], two[1], "c^(2)+d"], &["c", "d"]);
    assert!(s.contains(r"-3\le ") && s.contains(r"\le 5"), "{s}");
    // c d + c = c (d + 1) は、c が 2 か所にある。d + 1 は −2〜2 なので −4〜4。分けられないので標本
    let s = any(&[two[0], two[1], "c d+c"], &["c", "d"]);
    assert!(s.contains(r"-4\le ") && s.contains(r"\le 4") && s.contains("標本で確かめた範囲"), "{s}");
    // 1/c は 0 の近くで限りが無く、−1〜1/2 の間は取らない
    let s = any(&[two[0], "1/c"], &["c"]);
    assert!(s.contains(r"-\infty<") && s.contains("∪"), "{s}");
}

#[test]
fn values_with_gaps_and_finite_sets() {
    let s = any(&["c∈[0,1]∪[2,3]", "c^(2)"], &["c"]);
    assert!(s.contains(r"0\le c^{2}\le 9") && s.contains("[0, 1] ∪ [4, 9]"), "{s}");
    let s = any(&["c∈⦃1,2,5⦄", "c^(2)-6c"], &["c"]);
    // 1 − 6 = −5、4 − 12 = −8、25 − 30 = −5
    assert!(s.contains(r"-8\le ") && s.contains(r"\le -5"), "{s}");
}

#[test]
fn points_of_a_circle_are_sampled() {
    // 円の上の x + 2y は −√5 から √5。式の形では分けられないので、標本と書く
    let s = any(&["P∈⦃(x,y)∣x^(2)+y^(2)=1⦄", "g(x,y)=x+2y", "g(P)"], &["P"]);
    assert!(s.contains("-2.23607") && s.contains("標本で確かめた範囲"), "{s}");
}

#[test]
fn numbered_rows_give_a_range_each() {
    let s = any(&[DELTA, ZETA, F, "f({zeta}_(k))"], &["zeta"]);
    assert!(s.contains(r"0\le ") && s.contains(r"\le 0.09") && s.contains(r"0.25\le ") && s.contains(r"\le 1"), "{s}");
}

#[test]
fn upper_and_lower_bounds_over_choices() {
    let rows = [DELTA, ZETA, F];
    let sum = "(@sum(k,1,n) f({zeta}_(k)) @lap x_(k))";
    // 行の選び方が何でも（ここでは真ん中）、全部の選び方の上限・下限
    near(value(&rows, &[], &format!("@choicesup({{zeta}}) {sum}")), 0.577);
    near(value(&rows, &[], &format!("@choiceinf({{zeta}}) {sum}")), 0.143);
    near(value(&rows, &[], &format!("@choicesup({{zeta}}_(k)∈[x_(k-1),x_(k)]) {sum}")), 0.577);
    near(value(&["c∈(0,1)"], &[], "@choicesup(c) (c^(2))"), 1.0);
    // 取られない最大は無い
    let e = Sheet::new(&["c∈(0,1)", "@choicemax(c) (c^(2))"]).error(1);
    assert!(e.contains("最大値は無い") && e.contains("取られない"), "{e}");
    // 集合を下に書けば、行は要らない: A = [−1, 0] ∪ {3}
    near(value(&["A=⦃x∣x∈[-1,0]∪⦃3⦄⦄"], &[], "@choicemax(c∈A) (c^(2)-c)"), 6.0);
    // 座標を使う式: max_c (2cx − c²) = x²（0 ≤ x ≤ 1）
    let y = Sheet::new(&["c∈[0,1]", "y=@choicemax(c) (2c x-c^(2))"]).graph(1, &[0.5])[0];
    assert!((y - 0.25).abs() < 1e-3, "{y}");
    assert!(Sheet::new(&["@choicesup(c) (c^(2))"]).error(0).contains("選ぶ集合が分かりません"));
}

#[test]
fn a_curve_of_choices() {
    // (c, f(c)) の取る点の全部は、放物線の一部
    let s = Sheet::new(&["c∈[0,1]", F, "(c,f(c))"]).set("@c pick", "any").scene(2);
    let l = points(s.lines.iter().find(|l| l.role == Role::Result).unwrap());
    assert!(l.len() > 100 && l.iter().filter(|p| !p[0].is_nan()).all(|p| (p[1] - p[0] * p[0]).abs() < 1e-9));
}

// ---------------------------------------------------------------- 今までの読み

#[test]
fn usual_readings_stay() {
    // 決めてある名前・座標の所属は、今までの行のまま（分割の行があっても同じ）
    for (row, name) in [("c∈[0,1]", "c"), ("x∈[0,1]", ""), ("(x,y)∈⦃(x,y)∣x<y⦄", ""), ("3∈[0,1]", ""), ("t∈[0,1]", "")] {
        let kind = |rows: &[&str]| {
            let s = Sheet::new(rows);
            if name.is_empty() { s } else { s.param(name, 0.5) }.read(0).map(|l| l.kind)
        };
        assert_eq!(kind(&[row]), kind(&[row, DELTA]), "{row}");
        assert!(!kind(&[row]).unwrap_or_default().contains("選んだ元"), "{row}");
    }
    assert!(Sheet::new(&["3∈[0,1]"]).kind(0).contains("成り立たない"));
    // 行で決めてある点の所属は、真偽の行（行の順によらない）
    for rows in [["P=(1,0)", "P∈⦃(x,y)∣x^(2)+y^(2)=1⦄"], ["P∈⦃(x,y)∣x^(2)+y^(2)=1⦄", "P=(1,0)"]] {
        let k = rows.iter().position(|r| r.contains('∈')).unwrap();
        assert!(Sheet::new(&rows).kind(k).contains("成り立つ（真）"), "{:?}", Sheet::new(&rows).kind(k));
    }
    // 選んだ元の 2 つ目の ∈ の行は、その元の真偽
    let s = Sheet::new(&["c∈[0,1]", "c∈[0.6,2]"]);
    assert!(s.kind(1).contains("成り立たない"), "{}", s.kind(1));
    // 手で書いた代表点の並びは、数の並び（番号は 1 から）。0.1²·0.3 + 0.4²·0.2 + 0.9²·0.5 = 0.44
    let rows = ["{zeta}=[0.1,0.4,0.9]", DELTA, "y=@sum(k,1,3) {zeta}_(k)^(2) @lap x_(k)"];
    near(Sheet::new(&rows).graph(2, &[0.0])[0], 0.44);
    near(Sheet::new(&["L=[1,2,3]", "y=L_(1)"]).graph(1, &[0.0])[0], 1.0);
}

#[test]
fn bound_letters_are_not_the_choice() {
    // c∈[0,1] の行があっても、∫_0^1 c² dc・Σ_c・関数の引数の c は別のもの
    near(value(&["c∈[0,1]"], &[], "@int(c,0,1) c^(2)"), 1.0 / 3.0);
    near(value(&["c∈[0,1]"], &[], "@sum(c,1,3) c"), 6.0);
    near(value(&["c∈[0,1]", "g(c)=c^(2)"], &[], "g(3)"), 9.0);
}

#[test]
fn the_index_that_a_limit_moves_is_not_left_over() {
    // lim_{a_n→0} の n は極限が動かす番号で、n = 1, 2, … と並べない
    let s = Sheet::new(&["a_(n)=(((-1)^(n))/(n))", "@mlim((a_(n)),(0)) (1+a_(n))^(((1)/(a_(n))))"]);
    assert!(s.kind(1).starts_with("極限 ≈ 2.718282"), "{}", s.kind(1));
    // 選んだ元の番号 k は、極限の中身にあれば、そのまま並べる
    let s = Sheet::new(&["a_(n)=((1)/(n))", "L=[1,2,3]", "@mlim((a_(n)),(0)) (L_(k)+a_(n))"]);
    let look = s.read(2).unwrap();
    assert!(look.kind.contains("番号 k = 1〜3"), "{}", look.kind);
}

/// 番号つきの代表点を別の行の式が決めていれば、選ぶ行は、決まっている所と、集合に入っているかを言う（前は「変数 'k' は使えません」）
#[test]
fn a_rule_row_settles_the_choice() {
    let s = Sheet::new(&[DELTA, ZETA, "{zeta}_(k)=(x_(k-1)+x_(k))/(2)"]);
    let scene = s.scene(1);
    assert!(scene.kind.contains("ζ は別の行で決まっています"), "{}", scene.kind);
    // 並びには「自分で決める」だけ（画面は、それを塗って、ほかを薄くする）
    assert_eq!(scene.actions.iter().map(|a| a.label.as_str()).collect::<Vec<_>>(), ["自分で決める"]);
    assert!(text(&scene).contains("k = 1〜3 の全部が、この集合に入っています"), "{}", text(&scene));
    let s = Sheet::new(&[DELTA, ZETA, "{zeta}_(k)=x_(k)^(2)"]);
    assert!(notes(&s, 1).contains("入っていない点があります: k = 1 の 0.09") || notes(&s, 1).contains("k = 2 の 0.25"), "{}", notes(&s, 1));
}

/// 「自分で決める」: 定義の行が無いうちは誤りで書き方を示し、式があれば、ボタンに関係なく式のとおり（2026-12-23 の利用者の依頼）
#[test]
fn deciding_it_yourself_waits_for_a_definition() {
    let s = zeta(&["y=x+f({zeta}_(1))"], "own");
    // ζ を使う行も、同じことを言う
    let told = s.read(3).map(|l| l.kind);
    assert!(matches!(&told, Err(e) if e.contains("ζ_k の取り方がまだ決まっていません")), "{told:?}");
    // 選ぶ行そのものには、⚙ の値が名前なしで届く
    let scene = Sheet::new(&[DELTA, ZETA]).set("pick", "own").scene(1);
    let problem = scene.problem.clone().unwrap_or_default();
    assert!(problem.starts_with("ζ_k の取り方がまだ決まっていません") && problem.contains("(x_(k-1) + x_k)/2"), "{problem}");
    // ほかのボタンは残り、書き出しの行を足せる
    assert!(scene.actions.iter().any(|a| a.label == "左端"));
    let row = scene.actions.iter().find(|a| a.label == "定義の行を足す").map(|a| format!("{:?}", a.what)).unwrap_or_default();
    assert!(row.contains("zeta_{k}=") && row.contains("frac{x_{k-1}+x_{k}}{2}"), "{row}");
    // 式を書くと、選んだボタンが何でも、式のとおり
    for pick in ["own", "left"] {
        let s = Sheet::new(&[DELTA, ZETA, "{zeta}_(k)=(x_(k-1)+x_(k))/(2)"]).set("pick", pick);
        assert!(s.scene(1).problem.is_none());
        assert!(s.scene(1).kind.contains("ζ は別の行で決まっています"));
    }
    // 番号の無い元
    let s = Sheet::new(&["c∈[0,1]"]).set("pick", "own");
    assert!(s.scene(0).problem.unwrap_or_default().starts_with("c の値がまだ決まっていません"));
}
