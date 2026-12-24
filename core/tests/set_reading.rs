//! 有限集合・区間・数直線の行の読み（文書 26 の SN5。`core/src/views/lines.rs`）のテスト。答えは手計算。
//! 式は計算エンジンの文。新しい行の文（`A=(⦃1,2,3⦄)` など）は、`web/src/lib/latexSets.test.ts` が `latexToSetText` の出力として留めている
#[path = "common/sets.rs"]
mod sets;

use sets::{Sets, Shape, P3};

/// 新しく打った行（印 `view.line` のある行）
fn new_row() -> Sets {
    Sets::new().set("line=true")
}

fn on_line(xs: &[f64]) -> Vec<P3> {
    xs.iter().map(|x| [*x, 0.0, 0.0]).collect()
}

fn close(a: &[P3], b: &[P3]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(p, q)| p.iter().zip(q).all(|(x, y)| (x - y).abs() < 1e-5))
}

/// 数直線の図: 点・線の端（[始, 終] の組）・○
#[track_caller]
fn line(s: &Sets, row: &str, points: &[f64], spans: &[(f64, f64)], holes: &[f64]) -> Shape {
    let g = s.shape(row);
    // ○ をはさんで隣り合う 2 本の線は、つながった線の端として数えない
    let all: Vec<f64> = spans.iter().flat_map(|(a, b)| [*a, *b]).collect();
    let ends: Vec<f64> = all.iter().copied().filter(|v| all.iter().filter(|w| *w == v).count() == 1).collect();
    let long: f64 = spans.iter().map(|(a, b)| b - a).sum();
    assert!(close(&g.points, &on_line(points)), "{row} の点: {g:?}");
    assert!(close(&g.ends, &on_line(&ends)), "{row} の線の端: {g:?}");
    assert!(close(&g.holes, &on_line(holes)), "{row} の ○: {g:?}");
    assert!((g.solid - long).abs() < 1e-5 && g.triangles == 0, "{row} の長さ: {g:?}");
    g
}

#[test]
fn braces_are_points_on_the_line() {
    let s = new_row();
    let g = line(&s, "⦃1,2,3⦄", &[1.0, 2.0, 3.0], &[], &[]);
    assert!(g.kind.contains("3 個: 1, 2, 3"), "{}", g.kind);
    line(&s, "⦃2⦄", &[2.0], &[], &[]);
    line(&s, "⦃1,3⦄∪⦃5⦄", &[1.0, 3.0, 5.0], &[], &[]);
    line(&s, "⦃1,2,3,4⦄∖⦃2,4⦄", &[1.0, 3.0], &[], &[]);
    // 3D 表示でも同じ所
    line(&s.clone().solid(), "⦃1,2,3⦄", &[1.0, 2.0, 3.0], &[], &[]);
    // スライダー
    line(&s.clone().slider("a", 2.0), "⦃a,2a,-1⦄", &[-1.0, 2.0, 4.0], &[], &[]);
    // 並べる順・重なり
    s.same("⦃3,1,2⦄", "⦃1,2,3⦄");
    s.same("⦃1,1,2⦄", "⦃1,2⦄");
    assert!(s.read("⦃1,1,2⦄").unwrap().contains("2 個"));
    // 点の並び
    let g = s.shape("⦃(0,0),(1,0),(0,1),(1,0)⦄");
    assert_eq!(g.points, [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]]);
    assert!(g.kind.contains("3 個"), "{}", g.kind);
    assert_eq!(s.shape("⦃(0,0)⦄").points, [[0.0; 3]]);
}

#[test]
fn elements_are_told_apart_before_rounding() {
    let s = new_row();
    for (row, n) in [("⦃2,2+10^(-18)⦄", 2), ("⦃1/3,2/6⦄", 1), ("⦃0.1+0.2,0.3⦄", 1), ("⦃0.1+0.2,0.3,3/10+10^(-20)⦄", 2)] {
        let k = s.read(row).unwrap();
        assert!(k.contains(&format!("{n} 個")), "{row}: {k}");
    }
    let g = s.shape("⦃2,2+10^(-18)⦄");
    assert_eq!((g.points, g.kind.contains("重なっています")), (on_line(&[2.0]), true));
    // 根号は有理数で読めないので、丸めの大きさの違いは同じとみなす
    assert!(s.read("⦃2^(1/2)*2^(1/2),2⦄").unwrap().contains("1 個"));
    // 定義の行でも
    let d = "S=(⦃2,2+10^(-18)⦄)";
    assert!(s.def(d).read(d).unwrap().contains("2 個"));
}

#[test]
fn intervals_and_operations() {
    let s = new_row();
    line(&s, "[0,1]", &[], &[(0.0, 1.0)], &[]);
    line(&s, "[0,1]∪[2,3]", &[], &[(0.0, 1.0), (2.0, 3.0)], &[]);
    line(&s, "[0,1)∪(1,2]", &[], &[(0.0, 1.0), (1.0, 2.0)], &[1.0]);
    line(&s, "[0,1)∪⦃1⦄", &[], &[(0.0, 1.0)], &[]);
    line(&s, "[0,1]∪⦃3⦄", &[3.0], &[(0.0, 1.0)], &[]);
    line(&s, "[2,2]", &[2.0], &[], &[]);
    for empty in ["(2,2]", "[3,1]", "⦃1⦄∩⦃2⦄", "[0,1]∩(1,2]"] {
        let g = line(&s, empty, &[], &[], &[]);
        assert!(g.kind.contains("空集合"), "{empty}: {}", g.kind);
    }
    let s = s.def("A=⦃x∣x∈([0,2])⦄").def("B=⦃x∣x∈([1,3])⦄");
    line(&s, "A∖B", &[], &[(0.0, 1.0)], &[1.0]);
    line(&s, "A△B", &[], &[(0.0, 1.0), (2.0, 3.0)], &[1.0, 2.0]);
    line(&s, "A∩B", &[], &[(1.0, 2.0)], &[]);
    line(&s, "A∪B", &[], &[(0.0, 3.0)], &[]);
    line(&s, "A∖⦃1⦄", &[], &[(0.0, 1.0), (1.0, 2.0)], &[1.0]);
    // 補集合は、書いた肩の c でも（箱 ±5 で切れた端に ○ は付かない）
    for row in ["Aᶜ", "A^(c)", "∁A"] {
        line(&s, row, &[], &[(-5.0, 0.0), (2.0, 5.0)], &[0.0, 2.0]);
    }
    line(&s, "⦃0,1⦄^(c)∩[0,2]", &[], &[(0.0, 1.0), (1.0, 2.0)], &[0.0, 1.0]);
    s.same("⦃0,1⦄ᶜ∩[0,2]", "[0,2]∖⦃0,1⦄");
    line(&s, "[1,2]^(c)∩A", &[], &[(0.0, 1.0)], &[1.0]);
    line(&s, "(Aᶜ)ᶜ", &[], &[(0.0, 2.0)], &[]);
    // ド・モルガン・並べる順
    s.same("(A∪B)ᶜ", "Aᶜ∩Bᶜ");
    s.same("(A∩B)ᶜ", "Aᶜ∪Bᶜ");
    s.same("A△B", "B△A");
    s.same("A△B", "(A∪B)∖(A∩B)");
}

/// 行の集合と、条件で書いた集合・区間を並べた集合の図が同じ（文書 26 の 2.5 の「書き方」・「端」）
#[test]
fn the_same_set_has_the_same_picture() {
    let s = new_row();
    for (range, lo_open, hi_open) in sets::openings("0", "1") {
        let (a, b) = (if lo_open { "<" } else { "<=" }, if hi_open { "<" } else { "<=" });
        // 丸括弧の組 (0,1) だけの行は点なので、空集合を足した形で
        let row = format!("{range}∪∅");
        s.same(&row, &format!("⦃x∣0{a}x{b}1⦄"));
        s.same(&row, &format!("⦃y∣y∈{range}⦄"));
        let g = s.shape(&row);
        assert_eq!((g.solid, g.holes.len()), (1.0, usize::from(lo_open) + usize::from(hi_open)), "{range}");
    }
    s.same("⦃1,2,3⦄", "⦃x∣x∈⦃1,2,3⦄⦄");
    s.same("⦃1,2,3⦄", "[1,3]∩ℤ");
    s.same("[0,2]∖[1,3]", "⦃x∣0<=x<1⦄");
    // 点を 1 つ足すと、点が 1 つ増えるだけ
    let (a, b) = (s.shape("[0,1]"), s.shape("[0,1]∪⦃3⦄"));
    assert_eq!((b.points.len(), a.ends, a.solid), (1, b.ends, b.solid));
    s.steady("[0,1)∪⦃3⦄");
}

#[test]
fn integers_and_infinite_ends() {
    let s = new_row();
    line(&s, "ℤ∖⦃0⦄", &[-5.0, -4.0, -3.0, -2.0, -1.0, 1.0, 2.0, 3.0, 4.0, 5.0], &[], &[]);
    line(&s, "ℕ∩[2,4)", &[2.0, 3.0], &[], &[]);
    line(&s, "ℝ∖⦃0⦄", &[], &[(-5.0, 0.0), (0.0, 5.0)], &[0.0]);
    line(&s, "(-∞,1]∪(3,∞)", &[], &[(-5.0, 1.0), (3.0, 5.0)], &[3.0]);
    line(&s, "ℝ∖ℤ∩[0,2]", &[], &[(-5.0, 0.0), (0.0, 1.0), (1.0, 2.0), (2.0, 5.0)], &[0.0, 1.0, 2.0]);
    // 画素より詰まった整数は線で代えて、そう書く。抜いた点は ○ のまま
    let g = s.half(1e6).shape("ℤ∖⦃0⦄");
    assert!(g.kind.contains("整数") && (g.solid - 2e6).abs() < 1.0 && g.holes == on_line(&[0.0]), "{g:?}");
}

#[test]
fn products_of_braces_and_intervals() {
    let s = new_row();
    let g = s.shape("⦃0,1⦄×⦃0,1,2⦄");
    assert_eq!(g.points, [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 2.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [1.0, 2.0, 0.0]]);
    // 3 つ組どうしも直積（外積にしない）
    let g = s.clone().half(10.0).shape("⦃1,2,3⦄×⦃4,5,6⦄");
    let nine: Vec<P3> = (1..=3).flat_map(|x| (4..=6).map(move |y| [f64::from(x), f64::from(y), 0.0])).collect();
    assert_eq!(g.points, nine);
    assert!(g.kind.contains("9 個"), "{}", g.kind);
    // 縦の線 2 本
    let g = s.shape("⦃0,2⦄×[0,1]");
    assert!(close(&g.ends, &[[0.0, 0.0, 0.0], [0.0, 1.0, 0.0], [2.0, 0.0, 0.0], [2.0, 1.0, 0.0]]) && g.solid == 2.0 && g.holes.is_empty(), "{g:?}");
    let g = s.shape("⦃0,2⦄×(0,1]");
    assert!(close(&g.holes, &[[0.0, 0.0, 0.0], [2.0, 0.0, 0.0]]), "{g:?}");
    // 左右を替えると横の線
    let g = s.shape("[0,1]×⦃0,2⦄");
    assert!(close(&g.ends, &[[0.0, 0.0, 0.0], [0.0, 2.0, 0.0], [1.0, 0.0, 0.0], [1.0, 2.0, 0.0]]) && g.solid == 2.0, "{g:?}");
    // 下の辺だけ破線の長方形
    let g = s.shape("[-1,1]×(0,3]");
    assert!((g.area - 6.0).abs() < 0.02 && (g.solid - 8.0).abs() < 0.02 && (g.dashed - 2.0).abs() < 0.02, "{g:?}");
    // 点の混ざった集合との積: 点と線
    let g = s.shape("([0,1]∪⦃3⦄)×⦃2⦄");
    assert!(close(&g.points, &[[3.0, 2.0, 0.0]]) && close(&g.ends, &[[0.0, 2.0, 0.0], [1.0, 2.0, 0.0]]), "{g:?}");
    // 3 つの積は空間の図形
    let g = s.clone().solid().shape("[-1,1]×(0,3]×⦃0⦄");
    assert!((g.area - 6.0).abs() < 1e-6 && g.kind.contains("破線の縁"), "{g:?}");
    assert_eq!(s.clone().solid().shape("⦃0,1⦄×⦃0,1⦄×⦃0,1⦄").points.len(), 8);
    // 定義と所属
    let d = "C=(⦃0,1⦄×⦃0,1,2⦄)";
    let s = s.def(d);
    s.member("C", &[(1.0, 2.0), (0.0, 0.0)], &[(2.0, 1.0), (0.5, 1.0)]);
    s.same("C", "⦃0,1⦄×⦃0,1,2⦄");
    assert_eq!(s.shape(d).points.len(), 6);
}

#[test]
fn definitions_are_sets() {
    let s = new_row().def("A=⦃x∣x∈([0,1])⦄").def("B=([0,1]∪⦃3⦄)").def("C=(⦃2⦄)").def("D=(⦃1,2,3⦄)");
    s.member("A", &[0.0, 0.5, 1.0], &[-0.1, 1.1]);
    s.member("B", &[0.0, 1.0, 3.0], &[2.0]);
    s.member("C", &[2.0], &[3.0]);
    s.member("D", &[1.0, 2.0, 3.0], &[1.5, 4.0]);
    line(&s, "B=([0,1]∪⦃3⦄)", &[3.0], &[(0.0, 1.0)], &[]);
    // 名前だけの行は、定義の行に従う（自分の印は要らない）
    let mut plain = Sets::new();
    for (n, d) in [("B", "B=([0,1]∪⦃3⦄)"), ("D", "D=(⦃1,2,3⦄)")] {
        plain = plain.def(d).set(&format!("@{n} line=true"));
    }
    line(&plain, "B", &[3.0], &[(0.0, 1.0)], &[]);
    line(&plain, "D", &[1.0, 2.0, 3.0], &[], &[]);
    // [a, b] と {2} は、式の位置では今までどおり並びと数
    let y = s.shape("y=Cx");
    assert!(close(&y.ends, &[[-5.0, -10.0, 0.0], [5.0, 10.0, 0.0]]), "{y:?}");
    assert!(s.read("y=Ax").unwrap().contains("× 2"));
}

#[test]
fn arithmetic_is_done_for_each_element() {
    let s = new_row().def("A=(⦃1,2,3⦄)").def("I=([0,1]∪⦃3⦄)").def("B=A+1").def("f(x)=x^2").def("P=(⦃(0,0),(1,0)⦄)").half(10.0);
    line(&s, "A+1", &[2.0, 3.0, 4.0], &[], &[]);
    line(&s, "2A-1", &[1.0, 3.0, 5.0], &[], &[]);
    line(&s, "(A-2)^2", &[0.0, 1.0], &[], &[]);
    line(&s, "f(A)", &[1.0, 4.0, 9.0], &[], &[]);
    line(&s, "f(A)+1", &[2.0, 5.0, 10.0], &[], &[]);
    line(&s, "⦃1,2,3⦄+1", &[2.0, 3.0, 4.0], &[], &[]);
    line(&s, "-I/2", &[-1.5], &[(-0.5, 0.0)], &[]);
    // 1/3 は丸める前の値で計算する（3 · 1/3 = 1）
    assert!(s.read("3⦃1/3,1/3+10^(-18)⦄").unwrap().contains("2 個"));
    // 点の集合の平行移動
    assert_eq!(s.shape("P+(1,1)").points, [[1.0, 1.0, 0.0], [2.0, 1.0, 0.0]]);
    // 集合を引数に取る命令は、要素ごとの計算にしない（印の有無・定義の書き方によらない）
    for d in ["S=⦃x∣0<=x<1⦄", "S=(⦃0,1/2⦄)", "S=⦃x∣x∈([0,1])⦄"] {
        for s in [Sets::new().def(d), new_row().def(d)] {
            assert!(s.read("@supof(S)").unwrap().contains("sup S"), "{d}");
            assert!(s.read("@ub(S)").is_ok(), "{d}");
        }
    }
    assert!(s.read("@sumset(n; n∈A) n^2").is_ok());
    // 定義 B = A + 1 も集合
    line(&s, "B", &[2.0, 3.0, 4.0], &[], &[]);
    s.member("B", &[2.0, 4.0], &[1.0]);
    line(&s, "B∪A", &[1.0, 2.0, 3.0, 4.0], &[], &[]);
    // 値の無い要素は除いて、そう書く
    let g = line(&s, "1/(A-1)", &[0.5, 1.0], &[], &[]);
    assert!(g.kind.contains("値の無い要素 1 個"), "{}", g.kind);
}

#[test]
fn vectors_are_written_with_parentheses() {
    let s = new_row().def("A=(⦃1,2,3⦄)");
    for row in ["A·(1,0,0)", "A*(1,0,0)", "A+(1,0,0)", "⦃1,2,3⦄·(1,0,0)", "⦃1,2,3⦄×(1,0,0)", "y=⦃1,2,3⦄x", "f(x)=⦃1,2⦄", "y=A·(x,1,0)", "{vec_v}=⦃1,2,3⦄"] {
        let e = s.error(row);
        assert!(e.contains("波括弧は集合です。ベクトルは (1, 2, 3) と書いてください"), "{row}: {e}");
    }
    // |A| は要素の数（文書 28 の 2.6。前は「まだ計算できません」の誤りだった）
    assert!(s.read("abs(A)").is_ok_and(|k| k.contains("個数")));
    // 集合の集合（前は「点の図にできません」の誤りだった。文書 26 の SN21 から包含の図）
    for (row, count) in [("{cal_P}(A)", "2³ = 8 個"), ("{cal_P} (⦃1,2⦄)", "2² = 4 個"), ("C={cal_P}(A)", "2³ = 8 個")] {
        assert!(s.read(row).is_ok_and(|k| k.contains(count)), "{row}");
    }
}

#[test]
fn a_pair_is_a_point_until_interval_is_chosen() {
    let point = new_row().shape("(0,1)");
    assert_eq!((point.points, point.solid), (vec![[0.0, 1.0, 0.0]], 0.0));
    let s = Sets::new().set("read=interval");
    let g = line(&s, "⦃x∣x∈(0,1)⦄", &[], &[(0.0, 1.0)], &[0.0, 1.0]);
    assert!(g.kind.contains("(0, 1)"), "{}", g.kind);
    let g = line(&s, "⦃x∣x∈(3,1)⦄", &[], &[], &[]);
    assert!(g.kind.contains("空集合（左の端 3 ≥ 右の端 1）"), "{}", g.kind);
    let s = s.def("A=⦃x∣x∈((0,1))⦄");
    s.member("A", &[0.5], &[0.0, 1.0]);
    line(&s, "A", &[], &[(0.0, 1.0)], &[0.0, 1.0]);
    // 選ばない定義の行は点のまま。∈ の右のように集合と決まる所で使った行の中だけ、区間と読む（文書 32 の BA10）
    let s = Sets::new().def("A=(0,1)");
    assert_eq!(s.read("A").unwrap(), "点");
    s.member("A", &[0.5], &[0.0, 1.0]);
}

#[test]
fn mixed_unions() {
    let s = new_row();
    // 条件で書いた集合との和も数直線
    line(&s, "[0,1]∪⦃x∣x^2=4⦄", &[-2.0, 2.0], &[(0.0, 1.0)], &[]);
    line(&s, "⦃x∣x^2<4⦄∩[0,5]", &[], &[(0.0, 2.0)], &[2.0]);
    // 平面の領域と孤立点は、左右を替えても同じ
    s.same("⦃(0,0)⦄∪⦃(x,y)∣(x-2)^2+y^2<1⦄", "⦃(x,y)∣(x-2)^2+y^2<1⦄∪⦃(0,0)⦄");
    // 並べた所属と ∧（latex.ts が m∈S∧n∈S∧… にする）
    let g = s.shape("⦃(m,n)∣m∈⦃0,1,2⦄∧n∈⦃0,1,2⦄∧m≠n⦄");
    assert_eq!(g.points.len(), 6);
    s.names("⦃$∣$∈[0,1]∪⦃3⦄⦄", &["x", "t", "s", "k", "a"]);
}

/// 点の並びで書いた関係は、新しい定義の文でも関係として使える
#[test]
fn relations_from_new_definitions() {
    let old = Sets::new().def("R=⦃(0,1),(1,2),(2,3)⦄");
    let new = Sets::new().def("R=(⦃(0,1),(1,2),(2,3)⦄)");
    for row in ["R∘R", "R^(-1)"] {
        let (a, b) = (old.shape(row), new.shape(row));
        assert!(a.points == b.points && !a.points.is_empty(), "{row}: {a:?} {b:?}");
    }
    new.member("R", &[(1.0, 2.0)], &[(2.0, 1.0)]);
}

/// 保存した行（印の無い行）は、今までの絵のまま（文書 26 の D1・D2）。文は、画面が今までどおりの `latexToText` で送る
#[test]
fn saved_rows_keep_their_pictures() {
    let s = Sets::new();
    let at = |row: &str| s.shape(row);
    // 並びはベクトル（点）・外積・リスト
    assert_eq!(at("(1,2,3)").points, [[1.0, 2.0, 0.0]]);
    assert_eq!(Sets::new().half(10.0).shape("(1,2,3)×(4,5,6)").points, [[-3.0, 6.0, 0.0]]);
    let d = "A=⦃1,2,3⦄";
    let v = s.clone().def(d);
    assert!(v.read(d).unwrap().contains("ベクトル") && v.shape(d).solid > 1.0);
    assert_eq!(v.shape("2A").points, [[2.0, 4.0, 0.0]]);
    assert!(s.clone().def("A=[0,2]").read("A=[0,2]").unwrap().contains("数の並び"));
    // 括弧でくくった保存した定義と、名前だけの行（印が無いので帯のまま）
    let g = s.clone().def("A=⦃x∣0<=x<=2⦄").def("S=(A∪⦃x∣x>=3⦄)").shape("S");
    assert_eq!(g.kind, s.clone().def("A=⦃x∣0<=x<=2⦄").def("S=A∪⦃x∣x>=3⦄").shape("S").kind);
    assert!(!g.kind.contains("数直線の集合"), "{}", g.kind);
    // 平面の帯・縦線
    let band = s.clone().def("A=⦃x∣0<=x<=2⦄").def("B=⦃x∣1<=x<=3⦄");
    let g = band.shape("A∖B");
    assert!((g.area - 10.0).abs() < 0.01 && g.dashed > 9.9, "{g:?}");
    assert!((at("⦃1,3⦄∪⦃5⦄").solid - 30.0).abs() < 1e-6);
    assert!((at("ℝ∖⦃0⦄").area - 100.0).abs() < 0.01);
    // 描けなかった行は、誤りのまま
    for row in ["[0,1]∪[2,3]", "⦃0,2⦄×[0,1]", "A+1"] {
        assert!(v.read(row).is_err(), "{row}");
    }
}
