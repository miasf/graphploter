//! 集合の組・置換の対の集合。個数は手計算:
//! - $\mathcal P(\{1,\dots,n\})$ の真の包含 $A\subsetneq B$ は $3^n-2^n$ 組、1 つだけ増える組は $n2^{n-1}$ 組、$A\cap B=\varnothing$ は $3^n$ 組
//! - $S_n$ の隣どうしの互換で移る組（向き無し）は $n!(n-1)/2$ 本、$S_3$ の可換な組は 位数 × 共役類の数 = 18 組
//!
//! 文は、新しく打った行（`latexToSetText`）と保存した行（`latexToText`。`\{A,B\}` は組 `(A,B)` で届く）の両方で試す

#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::Plot;
use graph_core::scene::Scene;
use sets::Sets;

const V: &str = "V= {cal_P} (⦃1,2,3⦄)";

fn with(defs: &[&str]) -> Sets {
    defs.iter().fold(Sets::new(), |s, d| s.def(d))
}

#[track_caller]
fn kind(s: &Sets, row: &str) -> String {
    s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"))
}

/// 種類の文に「（n 個」と出るか
#[track_caller]
fn counts(s: &Sets, rows: &[(&str, usize)]) {
    for (row, n) in rows {
        let k = kind(s, row);
        let found = if *n == 0 { k.contains("空集合") } else { k.contains(&format!("（{n} 個")) };
        assert!(found, "{row}: {n} 個のはず: {k}");
        // 式の一覧に自分の行が入っていても、等しさの主張でなく定義
        assert_eq!(kind(&s.clone().def(row), row), k, "{row}");
    }
}

#[track_caller]
fn holds(s: &Sets, rows: &[(&str, bool)]) {
    for (row, want) in rows {
        let k = kind(s, row);
        assert!(k.contains(if *want { "成り立つ（真）" } else { "成り立たない（偽）" }), "{row}: {want} のはず: {k}");
    }
}

#[track_caller]
fn scene(s: &Sets, row: &str) -> Scene {
    match s.plot(row) {
        Ok(Plot::Scene(s)) => *s,
        Ok(_) => panic!("{row}: 機能の絵のはず"),
        Err(e) => panic!("{row}: {e}"),
    }
}

fn segments(s: &Scene) -> usize {
    s.lines.iter().flat_map(|l| l.points.chunks_exact(3)).filter(|p| p[0].is_nan()).count()
}

fn dots(s: &Scene) -> usize {
    s.points.iter().map(|l| l.points.len() / 3).sum()
}

// ---------------------------------------------------------------------------
// 前から読めていた行（答えを変えない）
// ---------------------------------------------------------------------------

#[test]
fn old_answers_stay() {
    let s = Sets::new();
    for (row, want) in [
        ("E= ⦃(a,b)∣((a,b)∈⦃1,2,3⦄^(2))∧(a<b)⦄", "有限集合の点 3 個（すべての点 9 個を調べた）"),
        ("E= ⦃⦃a,b⦄∣a,b∈⦃1,2,3⦄, a<b⦄", "E の定義（集合の集合（3 個: {1, 2}, {1, 3}, {2, 3}））"),
        ("⦃⦃A,B⦄∣A,B∈ {cal_P} (⦃1,2⦄), A⊊B⦄", "集合の集合（5 個: {∅, {1}}, {∅, {2}}, {∅, {1, 2}}, {{1}, {1, 2}}, {{2}, {1, 2}}）"),
        ("S= ⦃(x,y)∣((x,y)∈⦃0,1⦄×[0,1])∧(x+y=1)⦄", "S の定義（有限集合（2 個: (0, 1), (1, 0)））"),
        ("S= ⦃(a,b,y)∣((a,b,y)∈⦃0,1⦄×⦃0,1⦄×[0,1])∧(a+b+y=1)⦄", "S の定義（有限集合（3 個: (0, 0, 1), (0, 1, 0), (1, 0, 0)））"),
        ("⦃⦃n,2n⦄∣n∈⦃1,2,3⦄⦄", "集合の集合（3 個: {1, 2}, {2, 4}, {3, 6}）"),
        ("V=S_3", "V の定義（S_3 の置換 6 個（偶置換 3 個・奇置換 3 個））"),
        ("(1 2)∘(2 3)", "置換 (2, 3, 1) = (1 2 3)。符号 1（偶置換）、転倒 2 個"),
        ("⦃X∣X⊆⦃1,2,3⦄,{count}(X)=2⦄", "集合の集合（3 個: {1, 2}, {1, 3}, {2, 3}）"),
    ] {
        assert_eq!(kind(&s, row), want, "{row}");
    }
}

// ---------------------------------------------------------------------------
// 集合の組
// ---------------------------------------------------------------------------

#[test]
fn pairs_of_subsets() {
    let s = with(&[V]);
    counts(&s, &[
        ("E= ⦃(A,B)∣((A,B)∈V^(2))∧(A⊊B, {count} (B) = {count} (A) +1)⦄", 12),
        ("E= ⦃(A,B)∣A∈V, B∈V, A⊊B⦄", 19),
        ("E= ⦃(A,B)∣A,B∈V, A⊊B⦄", 19),
        ("E= ⦃(A,B)∣((A,B)∈V×V)∧(A⊊B)⦄", 19),
        // 名前・向きを変える
        ("R= ⦃(X,Y)∣X∈V, Y∈V, Y⊋X⦄", 19),
        ("R= ⦃(P,Q)∣((P,Q)∈V^(2))∧(Q⊊P)⦄", 19),
        ("E= ⦃(A,B)∣((A,B)∈V^(2))∧(A⊆B)⦄", 27),
        ("E= ⦃(A,B)∣((A,B)∈V×V)∧(A∩B=∅)⦄", 27),
        ("E= ⦃(A,B)∣((A,B)∈V^(2))∧(A⊂B, abs(B∖A)=1)⦄", 12),
        ("E= ⦃(A,B)∣((A,B)∈V^(2))∧(@exists(x∈⦃1,2,3⦄) B=A∪⦃x⦄ ∧ x∉A)⦄", 12),
        // 名前の無い行・𝒫 を直に
        ("⦃(A,B)∣((A,B)∈ {cal_P} (⦃1,2⦄)× {cal_P} (⦃1,2⦄))∧(A⊊B)⦄", 5),
        // 3 つ組の鎖: 4^3 − 2·3^3 + 2^3
        ("F= ⦃(A,B,C)∣((A,B,C)∈V^(3))∧(A⊊B⊊C)⦄", 18),
        // 集合と数の組
        ("⦃(A,x)∣A∈V, x∈A⦄", 12),
        ("W= ⦃(A, abs(A))∣A∈V⦄", 8),
        ("W=V×V", 64),
        ("W=V^( 2)", 64),
        // 1 つも無い
        ("E= ⦃(A,B)∣((A,B)∈V^(2))∧(A⊊B, B⊊A)⦄", 0),
        ("E= ⦃(A,B)∣A∈V, B∈V, A⊊B, abs(A)=3⦄", 0),
    ]);
}

#[test]
fn the_name_of_a_slider_does_not_leak_in() {
    // 同じ名前のスライダー・集合があっても、束縛した文字が勝つ
    let s = with(&[V, "A=(⦃5⦄)"]);
    counts(&s, &[("E= ⦃(A,B)∣((A,B)∈V^(2))∧(A⊊B)⦄", 19), ("E= ⦃(A,B)∣A∈V, B∈V, A⊊B⦄", 19)]);
    // もとの集合をスライダーで変える: n=2 で 5、n=4 で 81 − 16
    for (n, want) in [(2.0, 5), (4.0, 65)] {
        let s = with(&["X=⦃k∣k∈ℤ, 1<=k<=n⦄", "V= {cal_P} (X)"]).slider("n", n);
        counts(&s, &[("E= ⦃(A,B)∣((A,B)∈V^(2))∧(A⊊B)⦄", want)]);
    }
}

#[test]
fn belonging_and_size_of_pairs() {
    let s = with(&[V, "E= ⦃(A,B)∣((A,B)∈V^(2))∧(A⊊B, {count} (B) = {count} (A) +1)⦄"]);
    holds(&s, &[
        ("(∅, @fracpart(1) )∈E", true),
        ("(∅,⦃1⦄)∈E", true),
        ("(⦃1⦄,⦃1,2⦄)∈E", true),
        ("( @fracpart(1) ,⦃1,2⦄)∈E", true),
        ("(⦃1⦄,∅)∈E", false),
        ("(⦃1⦄,∅)∉E", true),
        ("(∅,⦃1,2⦄)∈E", false),
        ("( @fracpart(1) , @fracpart(2) )∈E", false),
        ("(⦃1⦄,⦃2,3⦄)∈E", false),
        ("E= ⦃(A,B)∣((A,B)∈V×V)∧(A⊂B, abs(B∖A)=1)⦄", true),
        ("E⊆V^(2)", true),
        ("V^(2)⊆E", false),
    ]);
    assert!(kind(&s, "E").contains("12 個"));
    assert_eq!(graph_core_value(&s, "{count} (E)"), 12.0);
    assert_eq!(graph_core_value(&s, "abs(E)"), 12.0);
    assert_eq!(graph_core_value(&s, "{count} (⦃(A,B)∣((A,B)∈V^(2))∧(A⊊B)⦄)"), 19.0);
}

/// 数になる行の値
#[track_caller]
fn graph_core_value(s: &Sets, row: &str) -> f64 {
    let m = s.clone().half(200.0).solid().mesh(row);
    let p = m.positions();
    let z: Vec<f32> = p.chunks_exact(3).map(|c| c[2]).filter(|z| z.is_finite()).collect();
    assert!(!z.is_empty() && z.iter().all(|v| *v == z[0]), "{row}: 1 つの値のはず");
    f64::from(z[0])
}

#[test]
fn directed_picture() {
    let s = with(&[V]);
    // 立方体の辺 12 本: 段に並ぶ（どの矢印も上へ）
    let g = scene(&s, "E= ⦃(A,B)∣((A,B)∈V^(2))∧(A⊊B, {count} (B) = {count} (A) +1)⦄");
    assert_eq!((g.arrows.len(), dots(&g)), (12, 8));
    assert!(g.arrows.iter().all(|a| a.to[1] > a.from[1]));
    // 段を飛ばす組があれば、円の上（中心を通らない 2 点が重ならない）
    let g = scene(&s, "E= ⦃(A,B)∣A∈V, B∈V, A⊊B⦄");
    assert_eq!((g.arrows.len(), dots(&g)), (19, 8));
    // 向きを逆にすると、矢印も逆
    let g = scene(&s, "E= ⦃(A,B)∣((A,B)∈V^(2))∧(B⊊A, {count} (A) = {count} (B) +1)⦄");
    let low = |p: [f64; 3]| (p[1] * 1e6).round();
    assert!(g.arrows.iter().all(|a| low(a.to) > low(a.from)), "段は辺の向きに上がる");
    // 自分への組は輪
    let g = scene(&s, "⦃(A,B)∣((A,B)∈V^(2))∧(A=B)⦄");
    assert_eq!((g.arrows.len(), segments(&g), dots(&g)), (0, 8, 8));
}

#[test]
fn undirected_picture() {
    let s = with(&[V]);
    let g = scene(&s, "E= ⦃⦃A,B⦄∣A,B∈V, A⊊B⦄");
    assert!(g.kind.contains("集合の集合（19 個"), "{}", g.kind);
    assert_eq!((g.arrows.len(), segments(&g), dots(&g)), (0, 19, 8));
    let g = scene(&s, "E= ⦃⦃A,B⦄∣A,B∈V, A⊊B, abs(B)=abs(A)+1⦄");
    assert_eq!((segments(&g), dots(&g)), (12, 8));
    // 数の組 {1, 2} は、今までどおり 1 つずつの点
    let g = scene(&s, "E= ⦃⦃a,b⦄∣a,b∈⦃1,2,3⦄, a<b⦄");
    assert_eq!((segments(&g), dots(&g)), (0, 3));
}

// ---------------------------------------------------------------------------
// 置換の対
// ---------------------------------------------------------------------------

#[test]
fn neighbours_in_the_symmetric_group() {
    let s = with(&["V=S_4"]);
    counts(&s, &[
        ("E= ⦃⦃sigma , sigma ∘(i i+1)⦄∣sigma ∈S_4, 1<=i<4⦄", 36),
        ("E= ⦃⦃sigma , sigma ∘(i,i+1)⦄∣sigma ∈S_4, 1<=i<4⦄", 36),
        ("E= ⦃⦃sigma , sigma (i i+1)⦄∣sigma ∈S_4, i∈⦃1,2,3⦄⦄", 36),
        ("E= ⦃⦃rho , (j j+1)∘ rho⦄∣rho ∈V, 1<=j<=3⦄", 36),
        // 保存した行（向きのある組）
        ("E= ⦃( sigma , sigma ∘(i i+1))∣sigma ∈S_4, 1<=i<4⦄", 72),
        // 互換の全部: 24·6/2
        ("E= ⦃⦃sigma , sigma ∘(i j)⦄∣sigma ∈S_4, 1<=i<j<=4⦄", 72),
        ("E= ⦃⦃sigma , sigma ∘(i j)⦄∣sigma ∈S_3, 1<=i<j<=3⦄", 9),

        // 3 つの巡回で移る組は、向きを付けると 6 つ
        ("E= ⦃(sigma , sigma ∘(1 2 3))∣sigma ∈S_3⦄", 6),
        ("E= ⦃⦃sigma ,(i j)∘ sigma⦄∣sigma ∈ {frak_S}_3,1<=i<j<=3⦄", 9),
        // 範囲が空
        ("E= ⦃⦃sigma , sigma ∘(i i+1)⦄∣sigma ∈S_4, 4<=i<4⦄", 0),
    ]);
    // 前から群の道が答えていた形
    assert!(kind(&s, "E= ⦃⦃sigma , sigma s⦄∣sigma ∈S_3, s∈⦃(1 2),(2 3)⦄⦄").starts_with("E = 6 個"));
    // 段は隣どうしの互換の数（転倒の数）: 0〜6
    let g = scene(&s, "E= ⦃⦃sigma , sigma ∘(i i+1)⦄∣sigma ∈S_4, 1<=i<4⦄");
    assert_eq!((segments(&g), dots(&g)), (36, 24));
    let mut rows: Vec<i64> = g.points[0].points.chunks_exact(3).map(|p| (p[1] * 1e6).round() as i64).collect();
    rows.sort_unstable();
    let sizes: Vec<usize> = rows.chunk_by(|a, b| a == b).map(<[i64]>::len).collect();
    assert_eq!(sizes, [1, 3, 5, 6, 5, 3, 1]);
}

#[test]
fn the_size_of_the_group_is_a_slider() {
    // n!(n−1)/2
    for (n, want) in [(2.0, 1), (3.0, 6), (4.0, 36), (5.0, 240)] {
        let s = with(&["V=S_(n)"]).slider("n", n);
        for row in ["E= ⦃⦃sigma , sigma ∘(i i+1)⦄∣sigma ∈S_(n), 1<=i<n⦄", "E= ⦃⦃sigma , sigma ∘(i i+1)⦄∣sigma ∈V, 1<=i<n⦄"] {
            counts(&s, &[(row, want)]);
            assert!(s.used_sliders(row).unwrap().contains(&"n".to_string()), "{row}");
        }
    }
    assert!(Sets::new().error("E= ⦃⦃sigma , sigma ∘(i i+1)⦄∣sigma ∈S_(n), 1<=i<4⦄").contains("n の値が決まっていません"));
    assert!(Sets::new().slider("n", 2.5).error("E= ⦃⦃sigma , sigma ∘(1 2)⦄∣sigma ∈S_(n)⦄").contains("整数"));
}

#[test]
fn conditions_on_permutations() {
    let s = Sets::new();
    counts(&s, &[
        ("E= ⦃( sigma , tau )∣sigma , tau ∈S_3, sigma ∘ tau = tau ∘ sigma⦄", 18),
        ("E= ⦃( sigma , tau )∣sigma , tau ∈S_3, sigma ∘ tau ≠ tau ∘ sigma⦄", 18),
        ("E= ⦃⦃sigma , tau⦄∣sigma , tau ∈S_3, sigma ≠ tau , sign ( sigma )= sign ( tau )⦄", 6),
        ("E= ⦃( sigma , tau )∣(( sigma , tau )∈S_3^(2))∧(sigma ^(-1)∘ tau =(1 2))⦄", 6),
        ("E= ⦃( sigma , tau )∣(( sigma , tau )∈S_3×S_3)∧(sigma (1)= tau (1), sigma ≠ tau)⦄", 6),
        ("E= ⦃( sigma , sigma ^(2))∣sigma ∈S_3⦄", 6),
        ("E= ⦃( sigma , sigma (1))∣sigma ∈S_3⦄", 6),
        ("E= ⦃( sigma , tau )∣sigma , tau ∈S_3, sigma = tau, sigma ≠ tau⦄", 0),
    ]);
}

#[test]
fn belonging_of_pairs_of_permutations() {
    let s = with(&["E= ⦃⦃sigma , sigma ∘(i i+1)⦄∣sigma ∈S_4, 1<=i<4⦄", "F= ⦃(sigma , sigma ∘(1 2 3))∣sigma ∈S_3⦄"]);
    holds(&s, &[
        ("⦃id ,(1 2)⦄∈E", true),
        ("⦃(1 2),id⦄∈E", true),
        ("⦃id ,(1 3)⦄∈E", false),
        ("⦃(1 2),(3 4)⦄∈E", false),
        ("( id ,(1 2 3))∈F", true),
        ("((1 2 3), id)∈F", false),
        ("((1 2 3),(1 3 2))∈F", true),
        ("( id ,(1 2))∈F", false),
    ]);
    assert_eq!(graph_core_value(&s, "{count} (E)"), 36.0);
}

#[test]
fn a_broken_cycle_is_refused() {
    // (i i) は巡回でない
    let e = Sets::new().error("E= ⦃⦃sigma , sigma ∘(i j)⦄∣sigma ∈S_3, 1<=i<=j<=3⦄");
    assert!(e.contains("2 度"), "{e}");
    // 動く範囲を書いていない番号
    assert!(Sets::new().read("E= ⦃⦃sigma , sigma ∘(j j+1)⦄∣sigma ∈S_3⦄").is_err());
}

/// 画面と同じ入り口（時間で区切る頼み）で 1 行を読む。返り値は種類の文と、途中の知らせ（図の説明つき）
fn asked(rows: &[&str], k: usize, n: f64) -> (String, String, f64) {
    graph_core::mesh::set_fixed_timing(false);
    let others: Vec<&str> = rows.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, r)| *r).collect();
    graph_core::definitions(&others.join("\n"));
    let start = std::time::Instant::now();
    let nan = [f64::NAN; 6];
    let out = graph_core::plot(rows[k], &[-6.0, 6.0, -6.0, 6.0, -6.0, 6.0], 40, 24, "t", &[0.0, 5.0], "n", &[n, 0.0], "", 3, &[0, 1, 2], &[0.0; 3], &nan, "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0);
    let m = out.unwrap_or_else(|_| panic!("{} が読めない（n = {n}）", rows[k]));
    (m.kind(), format!("{} {}", m.unfinished(), m.scene_head()), start.elapsed().as_secs_f64())
}

/// 元の多い対称群の行も、時間で区切った途中の答えをすぐ返す（$S_{10}$ の 3 628 800 個を、行を読むだけで全部並べていた）
#[test]
fn large_groups_answer_at_once() {
    let rows = ["V=S_(n)", "E= ⦃⦃sigma , sigma ∘(i i+1)⦄∣sigma ∈S_(n), 1<=i<n⦄", "W= ⦃⦃sigma , sigma ∘(i i+1)⦄∣sigma ∈V, 1<=i<n⦄"];
    let size = |n: usize| kind(&Sets::new(), &format!("V=S_{n}"));
    let (kind, _, took) = asked(&rows, 0, 10.0);
    assert!(kind.contains("V の定義"), "{kind}");
    assert!(took < 20.0, "{took:.1} 秒");
    assert!(size(10).contains("S_10 の置換 3628800 個（偶置換 1814400 個・奇置換 1814400 個）"), "{}", size(10));
    for k in [1, 2] {
        let (kind, rest, took) = asked(&rows, k, 10.0);
        assert!(kind.contains("調べている途中") && rest.contains("個のうち"), "{kind} / {rest}");
        // 図の説明が、途中の点と辺の数を全部の数のように言わない
        assert!(rest.contains("見つかった分だけの図"), "{rest}");
        assert!(took < 20.0, "{took:.1} 秒");
    }
    let (_, rest, _) = asked(&rows, 1, 4.0);
    assert!(!rest.contains("見つかった分だけの図") && rest.contains("点 24 個・辺 36 本"), "{rest}");
    // 並べる道と同じ数・同じ図の始め
    assert!(size(7).contains("S_7 の置換 5040 個（偶置換 2520 個・奇置換 2520 個）"), "{}", size(7));
    assert!(size(8).contains("S_8 の置換 40320 個（偶置換 20160 個・奇置換 20160 個）"), "{}", size(8));
}

/// 冪集合どうしの組も、大きくなったら途中の答えを返し、終わらない大きさは理由を言って断る
#[test]
fn pairs_of_large_power_sets_answer_at_once() {
    let rows = ["V= {cal_P} (⦃j∣(j∈ℤ)∧(1<=j<=n)⦄)", "E= ⦃(A,B)∣((A,B)∈V^(2))∧(A⊊B, {count} (B) = {count} (A) +1)⦄"];
    let (kind, rest, took) = asked(&rows, 1, 14.0);
    assert!(kind.contains("調べている途中") && rest.contains("個のうち"), "{kind} / {rest}");
    assert!(took < 20.0, "{took:.1} 秒");
    let why = Sets::new().def(rows[0]).slider("n", 24.0).read(rows[1]).expect_err("2²⁴ 個どうしの組");
    assert!(why.contains("1 つずつは調べられません") && !why.contains("無限個"), "{why}");
}
