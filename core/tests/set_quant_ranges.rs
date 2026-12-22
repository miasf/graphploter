//! 量化の範囲の種類（文書 26 の SN7）: 有限集合・区間の和・整数・名前の集合・組・端が式の範囲。答えは手計算: 点ごとの所属と、描いた形で見る。

#[path = "common/sets.rs"]
mod sets;

use sets::{same_points, Sets, Shape};
use std::f64::consts::{PI, TAU};

/// a から b までの整数の有限集合（画面の … は `latex.ts` が並べて渡す）
fn upto(a: i32, b: i32) -> String {
    format!("⦃{}⦄", (a..=b).map(|k| k.to_string()).collect::<Vec<_>>().join(","))
}

/// 数直線の集合: 入る点・入らない点
#[track_caller]
fn line(set: &str, yes: &[f64], no: &[f64]) {
    Sets::new().member(set, yes, no);
}

/// 平面の集合: 入る点・入らない点
#[track_caller]
fn plane(set: &str, yes: &[(f64, f64)], no: &[(f64, f64)]) {
    Sets::new().member(set, yes, no);
}

/// 数直線の 2 つの集合が、箱の中（|x| ≤ 4）で同じ形（箱の縁を越えて描く長さは、条件の書き方で変わる）
#[track_caller]
fn rays(s: &Sets, a: &str, b: &str) {
    let cut = |set: &str| {
        let cond = set.strip_prefix("⦃x∣").and_then(|r| r.strip_suffix('⦄')).unwrap();
        if cond.starts_with('@') { format!("⦃x∣-4<=x<=4∧{cond}⦄") } else { format!("⦃x∣-4<=x<=4∧({cond})⦄") }
    };
    s.same(&cut(a), &cut(b));
}

/// 点だけの図で、横の座標が `xs`
#[track_caller]
fn dots(g: &Shape, xs: &[f64]) {
    let want: Vec<[f64; 3]> = xs.iter().map(|&x| [x, 0.0, 0.0]).collect();
    assert!(same_points(&g.points, &want) && g.solid + g.dashed + g.area == 0.0, "{xs:?} でない: {g:?}");
}

/// 節の表
#[test]
fn table() {
    let s = Sets::new();
    // 1. 円板 3 つ
    for row in ["⦃(x,y)∣@exists(k∈⦃0,1,2⦄) (x-k)^2+y^2<=1/16⦄", "@exists(k∈⦃0,1,2⦄) (x-k)^2+y^2<=1/16"] {
        let g = s.shape(row);
        assert!((g.area - 3.0 * PI / 16.0).abs() < 0.02 && (g.solid - 1.5 * PI).abs() < 0.02 && g.dashed == 0.0, "{row}: {g:?}");
    }
    plane("⦃(x,y)∣@exists(k∈⦃0,1,2⦄) (x-k)^2+y^2<=1/16⦄", &[(0.0, 0.0), (1.25, 0.0), (2.0, -0.25)], &[(0.5, 0.0), (3.0, 0.0)]);
    // 2. 区間の和
    s.same("⦃x∣@exists(t∈[0,1]∪[2,3]) x=2t⦄", "⦃x∣0<=x<=2∨4<=x<=6⦄");
    line("⦃x∣@exists(t∈[0,1]∪[2,3]) x=2t⦄", &[0.0, 2.0, 4.0, 6.0], &[3.0, -0.1, 6.1]);
    // 3. 奇数
    dots(&s.shape("⦃x∣@exists(n∈ℤ) x=2n+1⦄"), &[-5.0, -3.0, -1.0, 1.0, 3.0, 5.0]);
    line("⦃x∣@exists(n∈ℤ) x=2n+1⦄", &[1.0, -3.0, 101.0], &[0.0, 2.0, 1.5]);
    // 4. 端が式
    s.same("⦃(x,y)∣@exists(t∈[0,2x]) y=t⦄", "⦃(x,y)∣0<=y<=2x⦄");
    plane("⦃(x,y)∣@exists(t∈[0,2x]) y=t⦄", &[(1.0, 2.0), (0.0, 0.0)], &[(1.0, 2.1), (-1.0, -1.0)]);
    // 5. 名前の集合
    let a = Sets::new().def("A=⦃1,4⦄");
    dots(&a.shape("⦃x∣@exists(a∈A) x^2=a⦄"), &[-2.0, -1.0, 1.0, 2.0]);
    a.member("⦃x∣@exists(a∈A) x^2=a⦄", &[1.0, -2.0], &[4.0, 0.0]);
    // 6. ∀ と有限集合
    s.same("⦃x∣@forall(k∈⦃1,2,3⦄) x>=k/(k+1)⦄", "⦃x∣x>=3/4⦄");
    // 7. 半直線
    s.same("⦃x∣@exists(t∈(0,∞)) x=t/(1+t)⦄", "⦃x∣0<x<1⦄");
    line("⦃x∣@exists(t∈(0,∞)) x=t/(1+t)⦄", &[0.5, 0.99], &[0.0, 1.0, 2.0]);
    // 8. 組
    s.same("⦃x∣@exists((a,b)∈[0,1]×[0,1]) x=a+b⦄", "⦃x∣0<=x<=2⦄");
    // 9. 範囲の吸い上げ
    s.same("⦃x∣@exists(t) 0<=t<=pi∧x=sin(t)⦄", "⦃x∣0<=x<=1⦄");
    // 10. 名前 2 つ
    let g = s.shape("⦃(x,y)∣@exists(a∈⦃0,1,2⦄) @exists(b∈⦃0,1,2⦄) (x,y)=(a,b)⦄");
    let nine: Vec<[f64; 3]> = (0..9).map(|k| [(k / 3) as f64, (k % 3) as f64, 0.0]).collect();
    assert!(same_points(&g.points, &nine) && g.solid == 0.0, "{g:?}");
    // 11. 空
    assert!(s.shape("⦃x∣@exists(k∈∅) x=k⦄").is_empty());
    let all = s.shape("⦃x∣@forall(k∈∅) x>k⦄");
    assert!(all.solid > 10.0 && all.holes.is_empty() && all.points.is_empty(), "{all:?}");
    // 12. 200 点
    dots(&s.shape(&format!("⦃x∣@exists(k∈{}) x=k/100⦄", upto(1, 200))), &(1..=200).map(|k| k as f64 / 100.0).collect::<Vec<_>>());
}

/// 性質「書き方」: 範囲を名前の集合にしても、直に書いても、中身の条件にしても同じ
#[test]
fn ways_of_writing() {
    let ranges = ["⦃0,1,2⦄", "[0,1]∪[2,3]", "[0,1)∪⦃2⦄", "(0,1]", "⦃t∣t^2<2⦄", "[0,3]∖[1,2)", "⦃-1,1/2⦄∪⦃2⦄", "ℤ∩[-2,3)", "[-1,2]∩(0,5)", "∅"];
    for range in ranges {
        let s = Sets::new().def(&if range.starts_with("⦃0") { format!("S={range}") } else { format!("S=⦃u∣u∈{range}⦄") });
        for body in ["x=3t-1", "x=t^2", "x=t^2-t", "x>=t+1"] {
            let direct = format!("⦃x∣@exists(t∈{range}) {body}⦄");
            rays(&s, &direct, &format!("⦃x∣@exists(t) (t∈{range}∧{body})⦄"));
            rays(&s, &direct, &format!("⦃x∣@exists(t∈⦃u∣u∈{range}⦄) {body}⦄"));
            rays(&s, &direct, &format!("⦃x∣@exists(t∈S) {body}⦄"));
        }
        // ∀t ∈ S, φ は ¬∃t ∈ S, ¬φ
        let points = [-3.0, -1.0, -0.5, 0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 4.0];
        s.same_at(&format!("⦃x∣@forall(t∈{range}) x>t⦄"), &format!("⦃x∣¬(@exists(t∈{range}) x<=t)⦄"), &points);
    }
    // 名前の集合（定義の行で集合になる形）
    let s = Sets::new().def("A=⦃0,1,2⦄").def("B=⦃x∣0<=x<=1∨2<x<3⦄").def("E=⦃n∣n∈ℤ∧0<=n<=3⦄");
    for (name, range) in [("A", "⦃0,1,2⦄"), ("B", "[0,1]∪(2,3)"), ("E", "ℤ∩[0,3]"), ("A∪B", "[0,1]∪[2,3)")] {
        for (sym, body) in [("exists", "x=3t-1"), ("exists", "x=t^2"), ("exists", "x>t"), ("forall", "x>t"), ("forall", "x>=t^2-2t")] {
            rays(&s, &format!("⦃x∣@{sym}(t∈{name}) {body}⦄"), &format!("⦃x∣@{sym}(t∈{range}) {body}⦄"));
        }
    }
    // 行の先頭と、集合の中
    for (head, body) in [("@exists(k∈⦃0,1⦄)", "(x-k)^2+y^2<=1/4"), ("@exists(t∈[0,1]∪[2,3])", "x^2+y^2=t"), ("@forall(k∈⦃0,1⦄)", "y>=k x"), ("@exists(n∈ℤ)", "(x-n)^2+y^2<=1/16")] {
        s.same(&format!("{head} {body}"), &format!("⦃(x,y)∣{head} {body}⦄"));
    }
}

/// 性質「名前」「細かさ」
#[test]
fn names_and_fineness() {
    let s = Sets::new();
    for row in [
        "⦃x∣@exists($∈⦃0,1,2⦄) x=$^2⦄",
        "⦃x∣@exists($∈ℤ) x=2$+1⦄",
        "⦃x∣@exists($∈[0,1]∪[2,3]) x=2$⦄",
        "⦃(x,y)∣@exists($∈[0,2x]) y=$⦄",
        "⦃x∣@forall($∈⦃1,2,3⦄) x>=$/($+1)⦄",
        "⦃(x,y)∣@exists($∈⦃0,1⦄) (x-$)^2+y^2<=1/16⦄",
    ] {
        s.names(row, &["t", "s", "k", "n", "a"]);
        // 同じ名前のスライダーがあっても同じ
        for name in if row.contains("(x,y)") { ["t", "b"] } else { ["t", "y"] } {
            Sets::new().slider("t", 7.0).same(&row.replace('$', name), &row.replace('$', "k"));
        }
        s.steady(&row.replace('$', "k"));
    }
}

/// 空の範囲: ∃ は偽、∀ は真
#[test]
fn empty_ranges() {
    let s = Sets::new().def("E=∅").slider("a", -1.0);
    for empty in ["∅", "⦃1⦄∩⦃2⦄", "[2,1]", "(1,1)∪[3,2]", "ℤ∩(0,1)", "[0,1]∩[2,3]", "⦃t∣t^2<0⦄", "E", "[0,a]", "[0,1]∖[0,2]", "ℕ∩[-3,0]"] {
        assert!(s.shape(&format!("⦃x∣@exists(t∈{empty}) x=t⦄")).is_empty(), "{empty}");
        assert!(s.shape(&format!("@exists(t∈{empty}) x^2+y^2<=1")).is_empty(), "{empty}");
        s.member(&format!("⦃x∣@forall(t∈{empty}) x>t⦄"), &[-9.0, 0.0, 9.0], &[]);
        s.member(&format!("⦃x∣@exists(t∈{empty}) x<t∨x>=t⦄"), &[], &[0.0, 3.0]);
    }
}

/// 整数・自然数の範囲
#[test]
fn integers() {
    let s = Sets::new();
    line("⦃x∣@exists(n∈ℕ) x=n^2⦄", &[1.0, 4.0, 10000.0], &[0.0, 2.0, -1.0]);
    dots(&s.shape("⦃x∣@exists(n∈ℕ) x=n^2⦄"), &[1.0, 4.0]);
    dots(&s.shape("⦃x∣@exists(n∈ℤ) x=n/2∧0<x⦄"), &(1..=10).map(|k| k as f64 / 2.0).collect::<Vec<_>>());
    // 補集合: 整数を抜いた直線。箱 ±5 の端の 2 つも入れて ○ が 11 個
    line("⦃x∣@forall(n∈ℤ) x≠n⦄", &[0.5, 100.5], &[0.0, 7.0]);
    line("⦃x∣¬(@exists(n∈ℤ) x=3n)⦄", &[1.0, 100.0], &[0.0, -3.0, 99.0]);
    // 円板の列: n = −5..5 の 11 個で、両端の 2 つは半分だけ箱に入る
    let g = s.shape("⦃(x,y)∣@exists(n∈ℤ) (x-n)^2+y^2<=1/16⦄");
    assert!((g.area - 10.0 * PI / 16.0).abs() < 0.05, "{g:?}");
    plane("⦃(x,y)∣@exists(n∈ℤ) (x-n)^2+y^2<=1/16⦄", &[(0.0, 0.0), (300.25, 0.0)], &[(0.5, 0.0), (300.5, 0.0)]);
    // 直線の族 y = nx（箱 ±5）。原点はどの n でも通る
    plane("⦃(x,y)∣@exists(n∈ℤ) y=n x⦄", &[(1.0, 3.0), (0.5, -2.0), (0.0, 0.0)], &[(1.0, 2.5), (0.0, 1.0)]);
    // 箱の外の整数も数える: 平行移動した所属・像
    let a = Sets::new().def("A=⦃x∣@exists(n∈ℤ) x=2n+1⦄");
    a.member("⦃x∣x+100∈A⦄", &[1.0, -3.0], &[0.0, 0.5]);
    dots(&a.shape("⦃x∣x+100∈A⦄"), &[-5.0, -3.0, -1.0, 1.0, 3.0, 5.0]);
    // 範囲の片側
    dots(&s.shape("⦃x∣@exists(n∈ℤ∩[2,∞)) x=n⦄"), &[2.0, 3.0, 4.0, 5.0]);
    dots(&s.shape("⦃x∣@exists(n∈ℤ) (n^2<=4∧x=n)⦄"), &[-2.0, -1.0, 0.0, 1.0, 2.0]);
    // 2 つの整数
    let g = Sets::new().half(2.0).shape("⦃(x,y)∣@exists(m∈ℤ) @exists(n∈ℤ) (x,y)=(m,n)⦄");
    assert_eq!(g.points.len(), 25, "{g:?}");
    line("⦃x∣@exists(m∈ℤ) @exists(n∈ℤ) x=2m+4n+1⦄", &[1.0, 3.0, -7.0], &[0.0, 2.0]);
    dots(&s.shape("⦃x∣@exists(m∈ℤ) @exists(n∈ℤ) x=2m+4n+1⦄"), &[-5.0, -3.0, -1.0, 1.0, 3.0, 5.0]);
    // 像の入力の整数の条件
    dots(&s.shape("⦃2x∣@exists(n∈ℤ) x=2n+1⦄"), &[-2.0, 2.0]);
    dots(&s.shape("⦃x^2∣@exists(n∈ℤ) x=n⦄"), &[0.0, 1.0, 4.0]);
    let g = s.shape("⦃cos(x)∣@exists(n∈ℤ) x=n⦄");
    assert!(g.points.len() > 1000 && g.points.iter().all(|p| p[0].abs() <= 1.0 && p[1] == 0.0) && g.kind.contains("まで"), "{}", g.kind);
    // 区間の列
    s.same("⦃x∣@exists(t∈[0,1]) @exists(n∈ℤ) x=4n+t⦄", "⦃x∣-4<=x<=-3∨0<=x<=1∨4<=x<=5⦄");
    // 終わりの無い範囲は、調べた所までを知らせる
    let g = s.shape("⦃x∣@exists(n∈ℕ) x=1/n⦄");
    assert!(g.points.len() > 100 && g.kind.contains("n は 1 から") && g.kind.contains("まで"), "{}", g.kind);
    let g = s.shape("@exists(n∈ℤ) y=n x");
    assert!(g.kind.contains("n は −48 から 48 まで"), "{}", g.kind);
}

/// 節に無い例: 和・差・孤立点のある範囲
#[test]
fn mixed_ranges() {
    let s = Sets::new();
    // 区間と点: [0, 1] と 2 → 塗りの円板と、円周 x² + y² = 4 でなく円板 r² ≤ 2
    s.same("⦃x∣@exists(t∈[0,1)∪⦃3⦄) x=t⦄", "⦃x∣0<=x<1∨x=3⦄");
    s.same("⦃x∣@exists(t∈[0,2]∖⦃1⦄) x=t⦄", "⦃x∣0<=x<1∨1<x<=2⦄");
    line("⦃x∣@exists(t∈ℝ∖⦃0⦄) x=1/t⦄", &[0.01, -3.0, 100.0], &[0.0]);
    line("⦃x∣@exists(t∈ℝ∖⦃0,1⦄) x=1/t⦄", &[0.01, -3.0], &[0.0, 1.0]);
    s.same("⦃x∣@exists(t∈[-2,2]∖[-1,1]) x=t^2⦄", "⦃x∣1<x<=4⦄");
    s.same("⦃x∣@forall(t∈[0,1]∪⦃3⦄) x>t⦄", "⦃x∣x>3⦄");
    s.same("⦃x∣@forall(t∈[0,1]∪[2,3)) x>t⦄", "⦃x∣x>=3⦄");
    // 円周の輪 2 つ: 1 ≤ r² ≤ 2 と 4 ≤ r² ≤ 9 → 面積 π + 5π
    let g = s.shape("⦃(x,y)∣@exists(t∈[1,2]∪[4,9]) x^2+y^2=t⦄");
    assert!((g.area - 6.0 * PI).abs() < 0.1 && (g.solid - TAU * (6.0 + 2f64.sqrt())).abs() < 0.1 && g.dashed == 0.0, "{g:?}");
    // 端がスライダー
    let b = Sets::new().slider("b", 2.0);
    b.same("⦃x∣@exists(t∈[0,1]∪[b,b+1]) x=2t⦄", "⦃x∣0<=x<=2∨4<=x<=6⦄");
    dots(&b.shape("⦃x∣@exists(k∈⦃0,b,2b⦄) x=k⦄"), &[0.0, 2.0, 4.0]);
    b.same("⦃x∣@exists(t) 0<=t∧t<=b∧x=2t⦄", "⦃x∣0<=x<=4⦄");
    b.same("⦃(x,y)∣@exists(t) 0<=t∧t<=b∧x^2+y^2<=t⦄", "⦃(x,y)∣x^2+y^2<=2⦄");
    assert!(Sets::new().slider("b", -1.0).shape("⦃(x,y)∣@exists(t) 0<=t∧t<=b∧x^2+y^2<=t⦄").is_empty());
    // 集合の条件の範囲
    s.same("⦃x∣@exists(t∈⦃u∣abs(u)<=1⦄) x=t+1⦄", "⦃x∣0<=x<=2⦄");
    s.same("⦃x∣@exists(t∈⦃u∣u^2>=1∧u<=2⦄) x=t⦄", "⦃x∣x<=-1∨1<=x<=2⦄");
}

/// 端が式の範囲
#[test]
fn ends_in_coordinates() {
    let s = Sets::new();
    s.same("⦃(x,y)∣@exists(t∈(0,x]) y=t⦄", "⦃(x,y)∣0<y<=x⦄");
    s.same("⦃(x,y)∣@exists(t∈[-x,x]) y=t+1⦄", "⦃(x,y)∣1-x<=y<=1+x⦄");
    s.same("⦃(x,y)∣@forall(t∈[0,x]) y>=t⦄", "⦃(x,y)∣x<0∨y>=x⦄");
    plane("⦃(x,y)∣@forall(t∈[0,x]) y>=t⦄", &[(-1.0, -4.0), (1.0, 1.0), (0.0, 0.0)], &[(0.0, -1.0), (1.0, 0.5)]);
    // 三角形 0 ≤ s ≤ t ≤ 1 の和 s + t ∈ [0, 2]、差 t − s ∈ [0, 1]
    s.same("⦃x∣@exists(t∈[0,1]) @exists(s∈[0,t]) x=t+s⦄", "⦃x∣0<=x<=2⦄");
    s.same("⦃x∣@exists(t∈[0,1]) @exists(s∈[0,t)) x=t-s⦄", "⦃x∣0<x<=1⦄");
    // 円板 (u − t)² + y² ≤ 1（t ∈ [0, x]）を u = x で切った形: t = x とすれば |y| ≤ 1 なので、x ≥ 0 ∧ |y| ≤ 1
    let g = s.shape("⦃(x,y)∣@exists(t∈[0,x]) (x-t)^2+y^2<=1⦄");
    assert!((g.area - 10.0).abs() < 0.05 && (g.solid - 12.0).abs() < 0.05 && !g.kind.contains("近似"), "{g:?}");
    // 行の先頭
    s.same("@exists(t∈[0,x]) y=t", "0<=y<=x");
    // 有限集合の要素が式
    let g = s.shape("⦃(x,y)∣@exists(t∈⦃x,-x⦄) y=t⦄");
    assert!((28.2..30.0).contains(&g.solid) && g.ends.len() == 4 && g.area == 0.0, "{g:?}");
}

/// 組の範囲・直積・関係
#[test]
fn pairs() {
    let s = Sets::new().def("R=⦃(1,2),(3,1)⦄").def("D=⦃(x,y)∣x^2+y^2<=1⦄");
    dots(&s.shape("⦃x∣@exists((a,b)∈R) x=a+b⦄"), &[3.0, 4.0]);
    dots(&s.shape("⦃x∣@exists((a,b)∈⦃0,1⦄×⦃0,3⦄) x=a+b⦄"), &[0.0, 1.0, 3.0, 4.0]);
    s.same("⦃x∣@exists((a,b)∈⦃0,3⦄×[0,1]) x=a+b⦄", "⦃x∣0<=x<=1∨3<=x<=4⦄");
    s.same("⦃x∣@forall((a,b)∈R) x>=a-b⦄", "⦃x∣x>=2⦄");
    // 単位円板の横の影
    s.member("⦃x∣@exists((a,b)∈D) x=a⦄", &[0.0, 1.0, -1.0], &[1.1]);
}

/// 範囲の吸い上げ: 中身の、量化した名前だけの条件
#[test]
fn conditions_become_ranges() {
    let s = Sets::new();
    s.same("⦃x∣@exists(t) abs(t)<=1∧x=t^2⦄", "⦃x∣0<=x<=1⦄");
    s.same("⦃x∣@exists(t) (t∈[0,1)∧x=e^t)⦄", "⦃x∣1<=x<e⦄");
    s.same("⦃x∣@exists(t) 0<t<pi∧x=sin(t)⦄", "⦃x∣0<x<=1⦄");
    s.same("⦃x∣@exists(t∈[0,4]) t^2<=4∧x=t^3+t⦄", "⦃x∣0<=x<=10⦄");
    s.same("⦃x∣@exists(t) (0<=t<=1∨2<=t<=3)∧x=t^3+t⦄", "⦃x∣0<=x<=2∨10<=x<=30⦄");
    s.same("⦃(x,y)∣@exists(t) 0<=t<=1∧(x-t)^2+y^2<=1⦄", "⦃(x,y)∣@exists(t,0,1) (x-t)^2+y^2<=1⦄");
    rays(&s, "⦃x∣@forall(t) (0<=t<=1⇒x>=t^2-t)⦄", "⦃x∣x>=0⦄");
}

/// 数の多い範囲（束ねる上限の 64・128 を超える）は、誤りにしない
#[test]
fn many_values() {
    let s = Sets::new();
    // 放物線の上の 201 点
    let g = s.shape(&format!("⦃(x,y)∣@exists(k∈{}) x=k/50∧y=k^2/2500⦄", upto(-100, 100)));
    assert!(g.points.len() == 201 && g.solid == 0.0 && g.points.iter().all(|p| (p[1] - p[0] * p[0]).abs() < 1e-6), "{} 点", g.points.len());
    line(&format!("⦃x∣@exists(k∈{}) x=k/100⦄", upto(1, 200)), &[0.01, 1.37, 2.0], &[0.0, 0.015, 2.01]);
    // 重なる区間 [k/50, k/50 + 1/25] の和は [1/50, 2 + 1/25]
    s.same(&format!("⦃x∣@exists(k∈{}) k/50<=x<=k/50+1/25⦄", upto(1, 100)), "⦃x∣0.02<=x<=2.04⦄");
    // 整数と区間の共通部分で書いても、終わりまで
    let g = s.shape("⦃(x,y)∣@exists(k∈ℤ∩[1,200]) y=k/50⦄");
    assert!(g.ends.len() == 400 && !g.kind.contains("まで"), "{} {}", g.ends.len(), g.kind);
    // ∀ は「かつ」: 上限が 1 つに決まる
    s.same(&format!("⦃x∣@forall(k∈{}) x>=k/(k+1)⦄", upto(1, 200)), "⦃x∣x>=200/201⦄");
    // 横線 81 本
    let one = s.shape("⦃(x,y)∣y=0⦄").solid;
    let g = s.shape(&format!("⦃(x,y)∣@exists(k∈{}) y=k/10⦄", upto(-40, 40)));
    assert!((g.solid - 81.0 * one).abs() < 1.0 && one >= 10.0 && g.area == 0.0, "{} {}", g.solid, g.area);
}

/// 入れ子・否定
#[test]
fn nested() {
    let s = Sets::new();
    s.same("⦃x∣@forall(k∈⦃1,2⦄) @exists(t∈[0,1]) x=k t⦄", "⦃x∣0<=x<=1⦄");
    rays(&s, "⦃x∣@exists(k∈⦃1,2⦄) @forall(t∈[0,1]) x>k+t⦄", "⦃x∣x>2⦄");
    s.same("⦃x∣@exists(k∈⦃0,2⦄) @exists(t∈[0,1]) x=k+t⦄", "⦃x∣0<=x<=1∨2<=x<=3⦄");
    s.same("⦃x∣¬(@exists(k∈⦃0,1⦄) x=k)⦄", "⦃x∣x≠0∧x≠1⦄");
    // 全部の k で等しい x は、k が 1 つのときだけ
    assert!(s.shape("⦃x∣@forall(k∈⦃0,1,2⦄) x=k⦄").is_empty());
    dots(&s.shape("⦃x∣@forall(k∈⦃2⦄) x=k⦄"), &[2.0]);
    // ε と δ: どの s > 0 でも x < d < s となる d がある x は、x ≤ 0
    line("⦃x∣@forall(s∈(0,∞)) @exists(d∈(0,∞)) d<s∧x<d⦄", &[0.0, -1.0], &[0.1]);
    line("⦃x∣@exists(m∈⦃1,2⦄) @forall(n∈ℕ) x<=m n⦄", &[2.0, -3.0], &[2.1]);
}

/// 範囲・条件のスライダーは、数になって式から消えても「使った」に数える（動いたら計算し直す）
#[test]
fn sliders_in_ranges_are_used() {
    let s = Sets::new().slider("b", 2.0).slider("c", 7.0);
    for row in [
        "⦃x∣@exists(t∈[0,1]∪[b,b+1]) x=2t⦄",
        "⦃x∣@exists(k∈⦃0,b⦄) x=k⦄",
        "⦃x∣@exists(t) 0<=t∧t<=b∧x=t^3+t⦄",
        "⦃x∣@exists(k∈⦃0,1,2⦄) x=k∧k<b⦄",
        "⦃x∣@exists(n∈ℤ) x=n∧n<=b⦄",
        "⦃(x,y)∣@exists(t) 0<=t∧t<=b∧x^2+y^2<=t⦄",
        "@forall(t) (0<=t<=b⇒y>=t x)",
    ] {
        assert_eq!(s.mesh(row).used_params(), "b", "{row}");
    }
}

/// 3D 表示でも同じ集合
#[test]
fn solid_view() {
    let s = Sets::new().solid();
    // 球 5 つ（z = −4, −2, …, 4）
    let g = s.shape("@exists(n∈ℤ) x^2+y^2+(z-2n)^2<=1/4");
    assert!((g.area - 5.0 * PI).abs() < 0.5, "{g:?}");
    let g = s.shape(&format!("⦃(x,y,z)∣@exists(k∈{}) (x,y,z)=(k/50,0,k/100)⦄", upto(1, 100)));
    assert!(g.points.len() == 100 && g.triangles == 0, "{} {}", g.points.len(), g.kind);
    let g = s.shape(&format!("⦃(x,y)∣@exists(k∈{}) y=k/50⦄", upto(1, 100)));
    assert!(g.ends.len() == 200 && g.points.is_empty(), "{} {}", g.ends.len(), g.kind);
}

/// ∃t ∈ [0, k] を消した式の数（k の今の値）は GLSL に入れず uniform で渡す: k を動かしてもシェーダーを組み立て直さない
/// （▶ の 6 秒で 32 回組み立て直し、1 コマが 0.1〜1 秒止まっていた）
#[test]
fn the_ends_of_a_range_do_not_rebuild_the_shader() {
    let at = |src: &str, k: f64| {
        graph_core::definitions("");
        graph_core::plot(src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 60, 40, "t", &[0.0, 5.0], "k", &[k, 0.0], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0)
            .unwrap_or_else(|_| panic!("{src} が描けない"))
    };
    for src in ["⦃(x,y)∣@exists(t∈[0,k]) (x-t)^2+y^2<=1⦄", "⦃(x,y)∣@forall(t∈[0,k]) (x-t)^2+y^2<=9⦄", "⦃(x,y)∣@forall(t∈[-k,k]) t*x+y<=k⦄"] {
        let (a, b) = (at(src, 1.1), at(src, 1.7));
        assert!(!a.gpu2d_glsl().is_empty(), "{src}");
        assert_eq!(a.gpu2d_glsl(), b.gpu2d_glsl(), "{src}: k で GLSL が変わる");
        let (n, m) = (a.gpu2d_params().split(',').count(), a.gpu2d_values());
        assert_eq!(n, m.len(), "{src}");
        assert_ne!(m, b.gpu2d_values(), "{src}: k の値が渡っていない");
        assert!(m.contains(&1.1) && b.gpu2d_values().contains(&1.7), "{src}: {m:?}");
    }
}
