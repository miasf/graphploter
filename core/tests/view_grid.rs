//! 格子の漸化式（文書 25 の FV22）のテスト。中身は `core/src/views/grid.rs`。答えは手で計算した値。流すのは
//! `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(view_grid)' < /dev/null`
#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Act, Scene};
use view::Sheet;

/// 横の番号の範囲（と、2 次元なら縦の番号の範囲も同じに）・段の数
fn area(s: Sheet, lo: i64, hi: i64, steps: i64) -> Sheet {
    s.set("i0", lo).set("i1", hi).set("j0", lo).set("j1", hi).set("steps", steps)
}

/// 番号 (a, b) の升の値（1 次元は (i, n)、2 次元と表は (i, j)）。塗りの番号でなく、もとの値
fn at(s: &Scene, a: i64, b: i64) -> f64 {
    let c = s.cells.as_ref().expect("升の絵が無い");
    let ix = c.index.as_ref().unwrap();
    for y in 0..c.raster.h as i64 {
        for x in 0..c.raster.w as i64 {
            if [ix.first[0] + x * ix.right[0] + y * ix.up[0], ix.first[1] + x * ix.right[1] + y * ix.up[1]] == [a, b] {
                return shown(s, c.raster.data[(y * c.raster.w as i64 + x) as usize]);
            }
        }
    }
    panic!("升 ({a}, {b}) が無い");
}

/// 塗りの数 → 値
fn shown(s: &Scene, v: f32) -> f64 {
    let labels = &s.cells.as_ref().unwrap().raster.labels;
    // 値の大きさで塗る絵では、0 の升は塗らない（注の行に書いてある）
    if v.is_nan() && s.notes.iter().any(|n| n.contains("0 の升は塗っていません")) { 0.0 } else if v.is_nan() || labels.is_empty() { f64::from(v) } else { labels[v as usize].replace('−', "-").parse().unwrap() }
}

/// 2 次元の、コマ k の升の値（下の行から）
fn frame(s: &Scene, k: usize) -> Vec<f64> {
    let n = s.cells.as_ref().unwrap().raster.data.len();
    s.frames.as_ref().unwrap().tracks[0].data[k * n..(k + 1) * n].iter().map(|v| shown(s, *v as f32)).collect()
}

fn binomial(n: u64, k: u64) -> u64 {
    (0..k).fold(1, |c, j| c * (n - j) / (j + 1))
}

/// 1 行分の値（1 次元の n 段目）
fn line(s: &Scene, n: i64, lo: i64, hi: i64) -> Vec<f64> {
    (lo..=hi).map(|i| at(s, i, n)).collect()
}

const POINT: &str = "b_0(i)= max (0,1- abs(i))";

#[test]
fn parity_of_neighbours_is_the_parity_of_binomials() {
    let s = area(Sheet::new(&["b_(n+1)(i)= mod (b_(n)(i-1)+b_(n)(i+1),2)", POINT]), -32, 32, 32).scene(0);
    for n in 0..=32i64 {
        for i in -32..=32i64 {
            let want = if (n + i) % 2 == 0 && i.abs() <= n { binomial(n as u64, ((n + i) / 2) as u64) % 2 } else { 0 };
            assert_eq!(at(&s, i, n), want as f64, "n = {n}, i = {i}");
        }
    }
}

#[test]
fn a_rule_number_makes_the_same_pattern() {
    let rule = "b_(n+1)(i)= mod ( floor(((R)/(2^(4b_(n)(i-1)+2b_(n)(i)+b_(n)(i+1))))),2)";
    let s = area(Sheet::new(&[rule, POINT]).param("R", 30.0), -4, 4, 3);
    // 規則 30 を手で 3 段: 111, 11001, 1101111
    assert_eq!(line(&s.scene(0), 1, -4, 4), [0., 0., 0., 1., 1., 1., 0., 0., 0.]);
    assert_eq!(line(&s.scene(0), 2, -4, 4), [0., 0., 1., 1., 0., 0., 1., 0., 0.]);
    assert_eq!(line(&s.scene(0), 3, -4, 4), [0., 1., 1., 0., 1., 1., 1., 1., 0.]);
    // 規則 90 は両隣の和の偶奇
    let s = s.param("R", 90.0);
    assert_eq!(line(&s.scene(0), 3, -4, 4), [0., 1., 0., 1., 0., 1., 0., 1., 0.]);
    assert!(s.read(0).unwrap().used_params.contains(&"R".to_string()));
}

const PILE: &str = "a_(n+1)(i,j)=a_(n)(i,j)-4 @indicator( @cases(1, a_(n)(i,j)≥4; 0) )+ @indicator( @cases(1, a_(n)(i-1,j)≥4; 0) )+ @indicator( @cases(1, a_(n)(i+1,j)≥4; 0) )+ @indicator( @cases(1, a_(n)(i,j-1)≥4; 0) )+ @indicator( @cases(1, a_(n)(i,j+1)≥4; 0) )";

#[test]
fn a_sandpile_keeps_its_grains_on_a_torus() {
    let start = "a_0(i,j)=50 max (0,1- abs(i)- abs(j))";
    let pile = area(Sheet::new(&[PILE, start]), -2, 2, 60);
    let s = pile.clone().set("edge", "wrap").scene(0);
    let total = &s.graphs[0].series[0].ys;
    assert_eq!(total.len(), 61);
    assert!(total.iter().all(|t| *t == 50.0), "{total:?}");
    // 1 段目は、真ん中が 46 で 4 つの隣が 1 個ずつ
    assert_eq!(s.frames.as_ref().unwrap().times[1], 1.0);
    // 端が 0 なら、端からこぼれて減る
    let s = pile.scene(0);
    let total = &s.graphs[0].series[0].ys;
    assert!(total.windows(2).all(|w| w[1] <= w[0]) && total[60] < 50.0, "{total:?}");
}

#[test]
fn one_grain_too_many_topples_once() {
    let s = area(Sheet::new(&[PILE, "a_0(i,j)=5 max (0,1- abs(i)- abs(j))"]), -2, 2, 3).scene(0);
    let mut want = vec![0.0; 25];
    want[12] = 1.0;
    for k in [7, 11, 13, 17] {
        want[k] = 1.0;
    }
    assert_eq!(frame(&s, 1), want);
    assert_eq!(frame(&s, 3), want);
    assert!(s.notes.iter().any(|n| n.contains("n = 1 から変わりません")), "{:?}", s.notes);
}

#[test]
fn a_table_filled_from_its_edges_is_the_binomials() {
    let s = Sheet::new(&["D(i,j)=D(i-1,j)+D(i,j-1)", "D(i,0)=1", "D(0,j)=1"]).set("rows", 11).set("cols", 11);
    let scene = s.scene(0);
    for i in 0..=10 {
        for j in 0..=10 {
            assert_eq!(at(&scene, i, j), binomial((i + j) as u64, i as u64) as f64, "({i}, {j})");
        }
    }
    // ▶ は左上から（ななめの列 i + j ごと）
    let f = scene.frames.as_ref().unwrap();
    assert_eq!((f.times[0], f.times.len()), (0.0, 21));
    assert_eq!(f.tracks[0].data[..121].iter().filter(|v| v.is_finite()).count(), 1);
    assert_eq!(f.tracks[0].data[121..242].iter().filter(|v| v.is_finite()).count(), 3);
    // 色が桁の大きさでも、升の数は ▶ の間も元の値の字（左下の升は D(10, 0) = 1、右下は D(10, 10) = 184756）
    let scene = s.clone().set("color", "log").scene(0);
    let cells = scene.cells.as_ref().unwrap();
    assert!(scene.frames.is_some() && scene.notes.iter().any(|n| n.contains("桁の大きさ")), "{:?}", scene.notes);
    assert_eq!((cells.texts[0].as_str(), cells.texts[10].as_str()), ("1", "184756"));
    // 端の行は種類の文だけ
    assert!(s.kind(1).contains("端の行") && s.scene(1).cells.is_none());
}

#[test]
fn three_kinds_of_edges() {
    let right = |edge: &str, start: &str| area(Sheet::new(&["b_(n+1)(i)=b_(n)(i-1)", start]), -2, 2, 2).set("edge", edge).scene(0);
    let last = "b_0(i)= @indicator( @cases(1, i=2; 0) )";
    assert_eq!(line(&right("zero", last), 1, -2, 2), [0., 0., 0., 0., 0.]);
    assert_eq!(line(&right("wrap", last), 1, -2, 2), [1., 0., 0., 0., 0.]);
    assert_eq!(line(&right("wrap", last), 2, -2, 2), [0., 1., 0., 0., 0.]);
    // 端の値を写すと、左の端の 1 が続けて入ってくる
    let first = "b_0(i)= @indicator( @cases(1, i=-2; 0) )";
    assert_eq!(line(&right("copy", first), 2, -2, 2), [1., 1., 1., 0., 0.]);
    assert_eq!(line(&right("zero", first), 2, -2, 2), [0., 0., 1., 0., 0.]);
}

#[test]
fn steps_update_all_cells_at_once_and_tables_fill_in_order() {
    // 同時の更新: 1 つだけが 1 つ進む（順に書き換えると、右の全部が 1 になる）
    let s = area(Sheet::new(&["b_(n+1)(i)=b_(n)(i-1)", POINT]), -3, 3, 2).scene(0);
    assert_eq!(line(&s, 1, -3, 3), [0., 0., 0., 0., 1., 0., 0.]);
    assert_eq!(line(&s, 2, -3, 3), [0., 0., 0., 0., 0., 1., 0.]);
    // 表は順に埋める: 左の値が行の終わりまで伝わる
    let s = Sheet::new(&["D(i,j)=D(i,j-1)", "D(i,0)=i+1"]).set("rows", 3).set("cols", 4).scene(0);
    for i in 0..3 {
        assert_eq!((0..4).map(|j| at(&s, i, j)).collect::<Vec<_>>(), [i as f64 + 1.0; 4]);
    }
}

#[test]
fn neighbour_numbers_point_the_right_way() {
    // 左の隣 i − 1 を写すと右へ、上の 2 つ先 j + 2 を写すと下へ
    let s = area(Sheet::new(&["a_(n+1)(i,j)=a_(n)(i-1,j+2)", "a_0(i,j)= max (0,1- abs(i)- abs(j))"]), -3, 3, 1).scene(0);
    for i in -3..=3 {
        for j in -3..=3 {
            assert_eq!(at(&s, i, j), f64::from((i, j) == (1, -2)), "({i}, {j})");
        }
    }
    // 升の中心は点 (i, j)
    assert_eq!(s.cells.unwrap().raster.rect, [-3.5, 3.5, -3.5, 3.5]);
    // 1 次元は、段が下へ積まれる
    let s = area(Sheet::new(&["b_(n+1)(i)=b_(n)(i+1)", POINT]), -3, 3, 2).scene(0);
    assert_eq!(line(&s, 2, -3, 3), [0., 1., 0., 0., 0., 0., 0.]);
    assert_eq!(s.cells.unwrap().raster.rect, [-3.5, 3.5, -2.5, 0.5]);
}

#[test]
fn any_index_expression_can_be_looked_at() {
    // 90 度の回転 (i, j) → (j, −i) を写す: (2, 1) の 1 は、次に j = 2, −i = 1 の升 (−1, 2) へ
    let s = area(Sheet::new(&["a_(n+1)(i,j)=a_(n)(j,-i)", "a_0(i,j)= @indicator( @cases(1, i=2, j=1; 0) )"]), -2, 2, 1).scene(0);
    assert_eq!(at(&s, -1, 2), 1.0);
    assert_eq!(s.graphs[0].series[0].ys, [1.0, 1.0]);
    // 番号の 2 倍: b₁(i) = b₀(2i)。b₀(i) = i² + 1 なら 4i² + 1
    let s = area(Sheet::new(&["b_(n+1)(i)=b_(n)(2i)", "b_0(i)=i^(2)+1"]), -4, 4, 1).scene(0);
    assert_eq!(line(&s, 1, -3, 3), [0., 17., 5., 1., 5., 17., 0.]);
}

#[test]
fn a_missing_first_step_is_asked_for() {
    let s = Sheet::new(&["b_(n+1)(i)=b_(n)(i-1)", "y=b_2(1)"]);
    let scene = s.scene(0);
    assert!(scene.problem.as_ref().unwrap().contains("初めの段"), "{:?}", scene.problem);
    let Act::AddRows(rows) = &scene.actions[0].what else { panic!("{:?}", scene.actions) };
    assert!(rows[0].starts_with("b_0\\left(i\\right)="), "{rows:?}");
    assert!(s.error(1).contains("初めの段"), "{}", s.error(1));
    // 2 段前を見るなら 2 行要る
    let scene = Sheet::new(&["u_(n+1)(k)=2u_(n)(k)-u_(n-1)(k)", "u_0(k)=k"]).scene(0);
    let Act::AddRows(rows) = &scene.actions[0].what else { panic!("{:?}", scene.actions) };
    assert!(rows.len() == 1 && rows[0].starts_with("u_1\\left(k\\right)="), "{rows:?}");
}

#[test]
fn a_right_side_that_ignores_the_previous_step() {
    // a_{n+1}(i) = 10n + i: m 段目は 10(m − 1) + i
    let s = area(Sheet::new(&["a_(n+1)(i)=10n+i", "a_0(i)=7"]), 0, 4, 3).set("color", "value").scene(0);
    assert_eq!(line(&s, 0, 0, 4), [7.0; 5]);
    assert_eq!(line(&s, 1, 0, 4), [0., 1., 2., 3., 4.]);
    assert_eq!(line(&s, 3, 0, 4), [20., 21., 22., 23., 24.]);
}

#[test]
fn two_steps_back() {
    // u_0 = i, u_1 = 1: u_2 = 1 + i, u_3 = 2 + i, u_4 = 3 + 2i
    for rule in ["u_(n+2)(i)=u_(n+1)(i)+u_(n)(i)", "u_(n+1)(i)=u_(n)(i)+u_(n-1)(i)"] {
        let s = area(Sheet::new(&[rule, "u_1(i)=1", "u_0(i)=i"]), 0, 3, 4).scene(0);
        assert_eq!(line(&s, 0, 0, 3), [0., 1., 2., 3.], "{rule}");
        assert_eq!(line(&s, 1, 0, 3), [1.; 4]);
        assert_eq!(line(&s, 2, 0, 3), [1., 2., 3., 4.]);
        assert_eq!(line(&s, 4, 0, 3), [3., 5., 7., 9.]);
    }
    // 1 から始まる
    let s = area(Sheet::new(&["b_(n+1)(i)=b_(n)(i)+n", "b_1(i)=0"]), 0, 1, 3).scene(0);
    // b_2 = 1, b_3 = 1 + 2, b_4 = 1 + 2 + 3
    assert_eq!((at(&s, 0, 2), at(&s, 0, 3), at(&s, 0, 4)), (1., 3., 6.));
}

#[test]
fn sums_over_neighbours_and_own_functions() {
    // 3 × 3 の和（自分も入る）: 1 点から、1 段目は 9 つが 1、2 段目の真ん中は 9
    let rule = "a_(n+1)(i,j)= @sum(p,-1,1) @sum(q,-1,1) a_(n)(i+p,j+q)";
    let s = area(Sheet::new(&[rule, "a_0(i,j)= max (0,1- abs(i)- abs(j))"]), -3, 3, 2).scene(0);
    assert_eq!((at(&s, 0, 0), at(&s, 2, 2), at(&s, 1, 0), at(&s, 3, 0)), (9., 1., 6., 0.));
    // 自分の関数と場所の関数
    let s = Sheet::new(&["b_(n+1)(i)=f(b_(n)(i-1))+c(i)", "b_0(i)=i", "f(x)=x^(2)", "c(i)=10i"]);
    let look = area(s, 0, 3, 1).set("color", "value");
    assert_eq!(line(&look.scene(0), 1, 0, 3), [0., 10., 21., 34.]);
    assert!(["f", "c", "b0"].iter().all(|n| look.read(0).unwrap().used.contains(&n.to_string())), "{:?}", look.read(0).unwrap().used);
}

#[test]
fn wrong_references_are_explained() {
    let e = |rule: &str| Sheet::new(&[rule, "a_0(i,j)=1"]).error(0);
    assert!(e("a_(n+1)(i,j)=a_(n+1)(i-1,j)").contains("前の段"), "{}", e("a_(n+1)(i,j)=a_(n+1)(i-1,j)"));
    assert!(e("a_(n+1)(i,j)=a_(n)(i)").contains("番号は 2 つ"), "{}", e("a_(n+1)(i,j)=a_(n)(i)"));
    let s = Sheet::new(&["D(i,j)=D(i+1,j)+1", "D(0,j)=0"]);
    assert!(s.error(0).contains("まだ決まっていません"), "{}", s.error(0));
    let s = Sheet::new(&["D(i,j)=D(i,j)+1", "D(0,j)=0"]);
    assert!(s.error(0).contains("まだ決まっていません"), "{}", s.error(0));
}

#[test]
fn a_missing_edge_is_asked_for() {
    let scene = Sheet::new(&["D(i,j)=D(i-1,j)+D(i,j-1)", "D(i,0)=1"]).scene(0);
    assert!(scene.problem.as_ref().unwrap().contains("端の行"), "{:?}", scene.problem);
    let Act::AddRows(rows) = &scene.actions[0].what else { panic!("{:?}", scene.actions) };
    assert_eq!(rows, &["D\\left(0,j\\right)=1"]);
    // 端の行が 1 つも無ければ、2 つをまとめて
    let scene = Sheet::new(&["D(i,j)=D(i-1,j)+D(i,j-1)"]).scene(0);
    let Act::AddRows(rows) = &scene.actions[0].what else { panic!("{:?}", scene.actions) };
    assert_eq!(rows, &["D\\left(0,j\\right)=1", "D\\left(i,0\\right)=1"]);
}

#[test]
fn tables_look_up_and_to_the_right() {
    // D(i, j) = D(i−1, j+1) は、上の行の右隣。D(0, j) = j なら D(i, j) = i + j（表の右端の外も要る）
    let s = Sheet::new(&["D(i,j)=D(i-1,j+1)", "D(0,j)=j"]).set("rows", 5).set("cols", 4).set("color", "value").scene(0);
    for i in 0..5 {
        for j in 0..4 {
            assert_eq!(at(&s, i, j), (i + j) as f64);
        }
    }
}

#[test]
fn edges_can_be_recurrences_too() {
    // いちばん安い道: 重み c(i, j) = i + j + 1 の 3 × 3。端は一方からだけ来る
    // 上の端 1, 3, 6・左の端 1, 3, 6・D(1,1) = 3 + 3 = 6・D(1,2) = 6 + 4 = 10・D(2,2) = 10 + 5 = 15
    let rows = ["D(i,j)= min (D(i-1,j),D(i,j-1))+c(i,j)", "D(i,0)=D(i-1,0)+c(i,0)", "D(0,j)=D(0,j-1)+c(0,j)", "D(0,0)=c(0,0)", "c(i,j)=i+j+1"];
    let s = Sheet::new(&rows).set("rows", 3).set("cols", 3).scene(0);
    let got: Vec<f64> = (0..3).flat_map(|i| (0..3).map(move |j| (i, j))).map(|(i, j)| at(&s, i, j)).collect();
    assert_eq!(got, [1., 3., 6., 3., 6., 10., 6., 10., 15.]);
}

#[test]
fn a_list_can_give_the_letters() {
    // 並び 1,2,3,4 と 2,4,4 の編集の手間: 1 を消し、3 を 4 に替える（2 回）
    let rows = [
        "D(i,j)= min (D(i-1,j)+1,D(i,j-1)+1,D(i-1,j-1)+ @indicator( @cases(1, s_(i)≠q_(j); 0) ))",
        "D(i,0)=i",
        "D(0,j)=j",
        "s=(1,2,3,4)",
        "q=(2,4,4)",
        "y=D(4,3)",
    ];
    let s = Sheet::new(&rows).set("rows", 5).set("cols", 4);
    let scene = s.scene(0);
    assert_eq!((at(&scene, 4, 3), at(&scene, 1, 1), at(&scene, 2, 1), at(&scene, 3, 2)), (2., 1., 1., 2.));
    assert_eq!(s.graph(5, &[0.0]), [2.0]);
    // 並びが無ければ、全部を「等しい」とせずに知らせる
    let e = Sheet::new(&rows[..3]).error(0);
    assert!(e.contains("定義されていません"), "{e}");
}

#[test]
fn a_table_can_jump_by_a_computed_number() {
    // 重さ w = 1, 2, 3・値打ち 6, 10, 12 の荷物を、容量 5 まで詰める: 22（2 と 3）
    let rows = [
        "D(i,j)= max (D(i-1,j), @cases(D(i-1,j-g(i))+h(i), j≥g(i); 0))",
        "D(0,j)=0",
        "g(i)=i",
        "h(i)= @cases(6, i=1; 10, i=2; 12)",
        "y=D(3,5)",
    ];
    let s = Sheet::new(&rows).set("rows", 4).set("cols", 6).set("color", "value");
    let scene = s.scene(0);
    assert_eq!((0..6).map(|j| at(&scene, 2, j)).collect::<Vec<_>>(), [0., 6., 10., 16., 16., 16.]);
    assert_eq!((0..6).map(|j| at(&scene, 3, j)).collect::<Vec<_>>(), [0., 6., 10., 16., 18., 22.]);
    assert_eq!(s.graph(4, &[0.0]), [22.0]);
}

#[test]
fn other_rows_use_the_values() {
    let rows = ["a_(n+1)(i,j)=a_(n)(i-1,j)+a_(n)(i,j-1)", "a_0(i,j)= max (0,1- abs(i)- abs(j))", "y=a_5(2,3)+x", "y=a_(m)(1,1)", "y=x", "{table}(a_4(i,j),3,3)", "y=a_5(200,3)"];
    let s = area(Sheet::new(&rows), -10, 10, 5).param("m", 2.0);
    // 原点から右と上への道の数: C(5, 2) = 10、C(2, 1) = 2
    assert_eq!(s.graph(2, &[0.0, 1.0]), [10.0, 11.0]);
    assert_eq!(s.graph(3, &[0.0]), [2.0]);
    assert_eq!(s.clone().param("m", 3.0).graph(3, &[0.0]), [0.0]);
    let used = s.read(2).unwrap().used;
    assert!(used.contains(&"a".into()) && used.contains(&"a0".into()), "{used:?}");
    // a_4(1, 3) = 4、a_4(2, 2) = 6
    let t = s.scene(5);
    assert_eq!((at(&t, 1, 3), at(&t, 2, 2), at(&t, 1, 1)), (4., 6., 0.));
    assert!(s.error(6).contains("広さ"), "{}", s.error(6));
}

#[test]
fn two_grids_feed_each_other() {
    // a と b が入れ替わりながら動く: a は b の左隣、b は a の値。b₀ = 1 点
    let rows = ["a_(n+1)(i)=b_(n)(i-1)", "b_(n+1)(i)=a_(n)(i)", "a_0(i)=0", POINT];
    let s = area(Sheet::new(&rows), -3, 3, 4);
    let (a, b) = (s.scene(0), s.scene(1));
    assert_eq!((at(&a, 1, 1), at(&b, 1, 2), at(&a, 2, 3), at(&b, 2, 4)), (1., 1., 1., 1.));
    assert_eq!(a.graphs[0].series[0].ys, [0., 1., 0., 1., 0.]);
}

#[test]
fn random_numbers_by_cell_and_step() {
    // 感染: 0 → 1 → 2。うつる確率 1 なら n 段目の縁は |i| + |j| = n、確率 0 なら広がらない
    let rule = "a_(n+1)(i,j)= @cases( min (2,2a_(n)(i,j)), a_(n)(i,j)>0; 1,  @indicator( @cases(1, a_(n)(i-1,j)=1; 0) )+ @indicator( @cases(1, a_(n)(i+1,j)=1; 0) )+ @indicator( @cases(1, a_(n)(i,j-1)=1; 0) )+ @indicator( @cases(1, a_(n)(i,j+1)=1; 0) )>0,X_(i,j+100n)<p; 0)";
    let s = area(Sheet::new(&[rule, "a_0(i,j)= max (0,1- abs(i)- abs(j))", "X_(i,j)∼U(0,1)"]), -6, 6, 4);
    let all = s.clone().param("p", 1.0).scene(0);
    for i in -6..=6i64 {
        for j in -6..=6i64 {
            let r = i.abs() + j.abs();
            assert_eq!(at(&all, i, j), if r < 4 { 2.0 } else { f64::from(r == 4) }, "({i}, {j})");
        }
    }
    let none = s.clone().param("p", 0.0).scene(0);
    assert_eq!(none.graphs[0].series[0].ys, [1., 2., 2., 2., 2.]);
    // 同じ種なら、いつも同じ絵
    let half = s.param("p", 0.5);
    let ys = |s: Scene| s.graphs[0].series[0].ys.clone();
    assert_eq!(ys(half.scene(0)), ys(half.scene(0)));
    assert!(half.read(0).unwrap().used.contains(&"X".to_string()));
    // 宣言が上の行にあっても同じ（乱数の機能が、段の行を先に見る）
    let rows = [rule, "a_0(i,j)= max (0,1- abs(i)- abs(j))"];
    let above = area(Sheet::new(&["X_(i,j)∼U(0,1)", rows[0], rows[1]]), -6, 6, 4).param("p", 0.5);
    assert_eq!(ys(above.scene(1)), ys(half.scene(0)));
    let above = area(Sheet::new(&["X_(k)∼U(0,1)", "b_(n+1)(i)=b_(n)(i)+X_(i)", "b_0(i)=X_(i)"]), 0, 2, 2).scene(1);
    let (a, b) = (at(&above, 1, 0), at(&above, 1, 2));
    assert!(a > 0.0 && (b - 3.0 * a).abs() < 1e-6, "{a} {b}");
    // 表は、宣言が下の行のときだけ（上なら、そう知らせる）
    let rows = ["X_(i,j)∼U(0,1)", "D(i,j)= max (D(i-1,j),D(i,j-1))+X_(i,j)", "D(i,0)=0", "D(0,j)=0"];
    let e = Sheet::new(&rows).error(1);
    assert!(e.contains("より下に書いてください"), "{e}");
    let table = Sheet::new(&[rows[1], rows[2], rows[3], rows[0]]).set("rows", 4).set("cols", 4).scene(0);
    assert!(at(&table, 1, 1) > 0.0 && at(&table, 3, 3) > at(&table, 2, 3));
    // 宣言が無ければ、X が無いと言う
    let e = Sheet::new(&["a_(n+1)(i,j)=X_(i,j)", "a_0(i,j)=0"]).error(0);
    assert!(e.contains('X') && e.contains("定義"), "{e}");
}

#[test]
fn it_stops_when_nothing_changes() {
    // 隣が 1 なら 1 になる: −4..4 が全部 1 になるのは 4 段目。5 段目で変わらないと分かる
    let rule = "b_(n+1)(i)= max (b_(n)(i-1),b_(n)(i),b_(n)(i+1))";
    let s = area(Sheet::new(&[rule, POINT]), -4, 4, 2).set("settle", true).scene(0);
    assert_eq!(s.cells.as_ref().unwrap().raster.h, 6);
    assert!(s.notes.iter().any(|n| n.contains("n = 4 から変わりません")), "{:?}", s.notes);
    // 繰り返すものは周期を知らせて止まる
    let s = area(Sheet::new(&["b_(n+1)(i)=b_(n)(i-1)", POINT]), -1, 1, 2).set("settle", true).set("edge", "wrap").scene(0);
    assert!(s.notes.iter().any(|n| n.contains("3 段ごと")), "{:?}", s.notes);
}

#[test]
fn long_runs_go_on_in_slices() {
    let rows = ["a_(n+1)(i,j)=a_(n)(i-1,j)+1", "a_0(i,j)=0"];
    let sheet = area(Sheet::new(&rows), -40, 40, 3000).set("edge", "wrap").set("color", "value");
    graph_core::timing::forget_all();
    graph_core::timing::set_work_slice(5.0);
    let mut tries = 0;
    let scene = loop {
        let _slice = graph_core::timing::begin_slice();
        let s = sheet.scene(0);
        tries += 1;
        if graph_core::timing::take_unfinished().is_empty() {
            break s;
        }
        assert!(tries < 100_000);
    };
    graph_core::timing::set_work_slice(0.0);
    assert!(tries > 1);
    assert_eq!(at(&scene, 0, 0), 3000.0);
    assert_eq!(scene.graphs[0].xs.len(), 3001);
    // コマは間引いても、初めと終わりが入る
    let f = scene.frames.unwrap();
    assert_eq!((f.times[0], *f.times.last().unwrap()), (0.0, 3000.0));
}

#[test]
fn zeros_are_pale_and_big_piles_do_not_hide_small_ones() {
    // 種類 0 が「0」なら、画面は薄い灰で塗る
    let s = area(Sheet::new(&[PILE, "a_0(i,j)=1000 max (0,1- abs(i)- abs(j))"]), -8, 8, 20).scene(0);
    let r = &s.cells.as_ref().unwrap().raster;
    assert_eq!(r.labels[0], "0");
    assert!(r.labels.last().unwrap().contains("以上") && r.labels.len() <= 13, "{:?}", r.labels);
    // 値の大きさで塗るときは、0 の升を塗らない
    let s = area(Sheet::new(&["b_(n+1)(i)=((b_(n)(i-1)+b_(n)(i+1))/(2))", POINT]), -4, 4, 2).scene(0);
    assert_eq!(s.cells.as_ref().unwrap().raster.data.iter().filter(|v| v.is_nan()).count(), 27 - 6);
    assert!(s.notes.iter().any(|n| n.contains("0 の升は塗っていません")));
    assert_eq!(at(&s, 1, 2), 0.0);
    assert_eq!((at(&s, 0, 2), at(&s, 2, 2)), (0.5, 0.25));
}

#[test]
fn sequences_and_escape_pictures_stay() {
    let s = Sheet::new(&["a_(n+1)=2a_(n)+1", "y=a_(3)"]).param("a1", 1.0);
    assert_eq!(s.graph(1, &[0.0]), [7.0]);
    for rows in [
        &["a_(n+1)=2a_(n)+1", "a_1=1"][..],
        &["z_(n+1)=z_(n)^(2)+(x+iy)", "z_0=0"],
        &["F_(n+1)(x)=F_(n)(x)^(2)", "F_0(x)=x"],
        &["f(k)=k^(2)"],
        &["c(i,j)=i+j"],
        &["a_0(i)=i"],
    ] {
        if let Ok(look) = Sheet::new(rows).read(0) {
            assert!(!look.kind.contains("格子") && !look.kind.contains("埋めた表"), "{}: {}", rows[0], look.kind);
        }
    }
}

/// 256² の升 100 段
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間だけを測る")]
fn grid_time() {
    let s = area(Sheet::new(&[PILE, "a_0(i,j)=30000 max (0,1- abs(i)- abs(j))"]), -128, 127, 100);
    let start = std::time::Instant::now();
    let scene = s.scene(0);
    let ms = start.elapsed().as_secs_f64() * 1e3;
    println!("256 × 256・100 段: {ms:.0} ms、コマ {}", scene.frames.unwrap().times.len());
    assert!(ms < 6000.0);
}
