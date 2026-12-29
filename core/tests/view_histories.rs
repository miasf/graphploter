//! 順序と履歴を忘れない展開（`core/src/views/histories.rs`）: 道の反復積分・遅れの積・順番のある指数・遠くから見た電荷。
//! 計算の芯のテストは `core/fieldnum/src/{path_words,ordered,multipole}.rs`。流すのは
//! `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(view_histories)' < /dev/null`
#[path = "common/view.rs"]
mod view;

use graph_core::eval::Params;
use graph_core::exact::Outcome;
use graph_core::scene::{Act, Scene};
use view::{points, Sheet};

/// 図 `rows` の中での、最後の行の厳密値の LaTeX
fn exact(rows: &[&str]) -> String {
    let params = Params::new();
    let mut own = [rows[rows.len() - 1].to_string()];
    let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params).unwrap();
    let r = graph_core::exact::evaluate(&own[0], &params);
    match &r.outcome {
        Outcome::Found(_) => r.latex.clone(),
        o => panic!("{}: {o:?}", rows[rows.len() - 1]),
    }
}

/// 数の式の値（`y=0x+…` のグラフとして読む）
fn number(rows: &[&str], params: &[(&str, f64)], text: &str) -> f64 {
    let row = format!("y=0x+{text}");
    let rows: Vec<&str> = rows.iter().copied().chain([row.as_str()]).collect();
    params.iter().fold(Sheet::new(&rows), |s, (n, v)| s.param(n, *v)).graph(rows.len() - 1, &[1.0])[0]
}

fn near(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol, "{a} と {b}");
}

/// 主張の行の答え
fn claim(rows: &[&str]) -> String {
    Sheet::new(rows).kind(rows.len() - 1)
}

fn holds(rows: &[&str]) {
    let k = claim(rows);
    assert!(k.starts_with("成り立つ") || k.starts_with("成り立ちます"), "{}: {k}", rows[rows.len() - 1]);
}

fn fails(rows: &[&str]) {
    let k = claim(rows);
    assert!(k.starts_with("成り立たない") || k.starts_with("成り立ちません"), "{}: {k}", rows[rows.len() - 1]);
}

fn notes(s: &Scene) -> String {
    s.notes.join("\n")
}

const RIGHT_UP: &str = "X=[(0,0),(1,0),(1,1)]";
const UP_RIGHT: &str = "Y=[(0,0),(0,1),(1,1)]";
/// 3 成分の、分数の点の折れ線
const BENT: &str = "Z=[(0,1,0),(1/2,0,1),(2,1/3,-1),(-1,2,1/5)]";

// ---------------------------------------------------------------------------
// 1. 反復積分
// ---------------------------------------------------------------------------

#[test]
fn the_order_of_steps_changes_the_second_level() {
    for (row, right, up) in [("(@iterint(_,1))", "1", "1"), ("(@iterint(_,2))", "1", "1"), ("(@iterint(_,1,_,2))", "1", "0"), ("(@iterint(_,2,_,1))", "0", "1")] {
        assert_eq!(exact(&[RIGHT_UP, &row.replace('_', "X")]), right, "{row}");
        assert_eq!(exact(&[UP_RIGHT, &row.replace('_', "Y")]), up, "{row}");
    }
    assert_eq!(exact(&[RIGHT_UP, "((1)/(2))((@iterint(X,1,X,2))-(@iterint(X,2,X,1)))"]), r"\frac{1}{2}");
}

#[test]
fn polygon_values_are_fractions() {
    // 1 本の線 v = (2, 3) の 3 次は v₁v₂v₂/3! = 3
    assert_eq!(exact(&["Q=[(1,2),(3,5)]", "(@iterint(Q,1,Q,2,Q,2))"]), "3");
    // 手計算: Z の増えは (1/2,−1,1)・(3/2,1/3,−2)・(−3,5/3,6/5)。
    // S¹² = −1/4 + (1/2·1/3 + 1/4) + (2·5/3 − 5/2) = 1
    assert_eq!(exact(&[BENT, "(@iterint(Z,1,Z,2))"]), "1");
    // S¹S² = −1·1 = S¹² + S²¹ なので S²¹ = −2
    assert_eq!(exact(&[BENT, "(@iterint(Z,2,Z,1))"]), "-2");
}

#[test]
fn curves_agree_with_the_integrals() {
    // X = (t, t²): S¹² = ∫ t·2t = 2/3、S²¹ = ∫ t² = 1/3
    let x = "X(t)=(t,t^(2))";
    assert_eq!(exact(&[x, "(@iterint(X,1,X,2))"]), r"\frac{2}{3}");
    assert_eq!(exact(&[x, "(@iterintin(0,1,X,2,X,1))"]), r"\frac{1}{3}");
    // S¹²¹ = ∫₀¹ (2/3)t³ dt = 1/6
    assert_eq!(exact(&[x, "(@iterint(X,1,X,2,X,1))"]), r"\frac{1}{6}");
    // 半径 2 の円を 1 周: 面積 4π
    let c = "C(t)=(2cos(t),2sin(t)),0<=t<=2pi";
    near(number(&[c], &[], "(@iterint(C,1,C,2)-@iterint(C,2,C,1))/2"), 4.0 * std::f64::consts::PI, 1e-9);
    // 1 成分の道を 2 つ: x = t²、y = t³ で ∫ t²·3t² = 3/5
    assert_eq!(exact(&["x(t)=t^(2)", "y(t)=t^(3)", "(@iterint(x,0,y,0))"]), r"\frac{3}{5}");
    // 画面は、範囲つきの行を成分ごとの場合分けにして渡す
    let long = "X(t)=(@cases(t,0<=t<=2),@cases(t^(2),0<=t<=2))";
    assert_eq!(exact(&[long, "(@iterint(X,1,X,2))"]), r"\frac{16}{3}");
    fails(&[long, "(@iterint(X,1,X,2))=((2)/(3))"]);
    holds(&[long, "(@iterintin(0,1,X,1,X,2))=((2)/(3))"]);
    // 2 つの場合に分けた、右 → 上の道
    let turn = "X(t)=(@cases(t,0<=t<1;1,1<=t<=2),@cases(0,0<=t<1;t-1,1<=t<=2))";
    assert_eq!(exact(&[turn, "(@iterint(X,1,X,2))"]), "1");
    // 範囲の無い道は、0 ≤ t ≤ 1 としたことを言う
    assert!(claim(&[x, "(@iterint(X,1,X,2))"]).contains("0 ≤ t ≤ 1") && !claim(&[long, "(@iterint(X,1,X,2))"]).contains("0 ≤ t ≤ 1"));
    // 範囲を書いたほうが勝つ
    near(number(&[c], &[], "@iterintin(0,pi,C,2,C,1)"), -2.0 * std::f64::consts::PI, 1e-9);
}

#[test]
fn the_product_rule_and_joining() {
    holds(&[BENT, "(@iterint(Z,1))(@iterint(Z,2))=(@iterint(Z,1,Z,2))+(@iterint(Z,2,Z,1))"]);
    fails(&[BENT, "(@iterint(Z,1))(@iterint(Z,2))=(@iterint(Z,1,Z,2))-(@iterint(Z,2,Z,1))"]);
    holds(&[BENT, "(@iterint(Z,3))(@iterint(Z,1,Z,2))=(@iterint(Z,3,Z,1,Z,2))+(@iterint(Z,1,Z,3,Z,2))+(@iterint(Z,1,Z,2,Z,3))"]);
    fails(&[BENT, "(@iterint(Z,3))(@iterint(Z,1,Z,2))=(@iterint(Z,3,Z,1,Z,2))+(@iterint(Z,1,Z,3,Z,2))"]);
    // つなぐと S¹²(X∗Y) = S¹²(X) + S¹(X)S²(Y) + S¹²(Y)
    let both = [RIGHT_UP, UP_RIGHT];
    let join = "@iterint({concat}(X,Y),1,{concat}(X,Y),2)";
    holds(&[both[0], both[1], &format!("({join})=(@iterint(X,1,X,2))+(@iterint(X,1))(@iterint(Y,2))+(@iterint(Y,1,Y,2))")]);
    fails(&[both[0], both[1], &format!("({join})=(@iterint(X,1,X,2))+(@iterint(Y,1,Y,2))")]);
    // 戻ると打ち消す
    assert_eq!(exact(&[BENT, "(@iterint({concat}(Z,{reverse}(Z)),1,{concat}(Z,{reverse}(Z)),3))"]), "0");
    assert_eq!(exact(&[BENT, "(@iterint({reverse}(Z),1,{reverse}(Z),2))"]), "-2");
}

#[test]
fn the_shoulder_notation_is_the_same_value() {
    assert_eq!(exact(&[RIGHT_UP, "S^(12)(X)"]), "1");
    assert_eq!(exact(&[RIGHT_UP, UP_RIGHT, "S^(12)(X*Y)"]), "2");
    holds(&[BENT, "S^(1)(Z)S^(2)(Z)=S^(12)(Z)+S^(21)(Z)"]);
    fails(&[BENT, "S^(1)(Z)S^(2)(Z)=S^(12)(Z)+S^(12)(Z)"]);
    assert_eq!(exact(&[RIGHT_UP, "{sig}_(12)(X)"]), "1");
    // 前に数を掛けたもの: S¹S¹² = 2S¹¹² + S¹²¹
    holds(&["X(t)=(t,t^(2))", "S^(1)(X)S^(12)(X)=2S^(112)(X)+S^(121)(X)"]);
    fails(&["X(t)=(t,t^(2))", "S^(1)(X)S^(12)(X)=2S^(112)(X)+2S^(121)(X)"]);
    // 自分で決めた S は、今までどおり
    near(number(&["S(t)=t+1"], &[("X", 3.0)], "S^(2)(X)"), 16.0, 1e-12);
}

#[test]
fn sliders_move_the_corner() {
    let p = "P=[(0,0),(a,b),(1,1)]";
    for (a, b) in [(1.0, 0.0), (0.0, 1.0), (0.3, 0.8), (-2.0, 0.5)] {
        // S¹² = ab/2 + a(1−b) + (1−a)(1−b)/2、面積 = (a − b)/2
        let v = number(&[p], &[("a", a), ("b", b)], "@iterint(P,1,P,2)");
        near(v, a * b / 2.0 + a * (1.0 - b) + (1.0 - a) * (1.0 - b) / 2.0, 1e-12);
        near(number(&[p], &[("a", a), ("b", b)], "(@iterint(P,1,P,2)-@iterint(P,2,P,1))/2"), (a - b) / 2.0, 1e-12);
    }
}

#[test]
fn wrong_paths_say_what_is_missing() {
    let error = |rows: &[&str]| Sheet::new(rows).error(rows.len() - 1);
    assert!(error(&[RIGHT_UP, "y=0x+@iterint(X,1,X,3)"]).contains("3 番目の成分はありません"));
    assert!(error(&[RIGHT_UP, "y=0x+@iterintin(0,1/2,X,1,X,2)"]).contains("時刻の決め方"));
    assert!(error(&["J(t)=(floor(2t),t)", "y=0x+@iterint(J,1,J,2)"]).contains("跳ぶ"));
}

#[test]
fn the_picture_of_a_path() {
    let s = |show: &str, n: usize| Sheet::new(&[RIGHT_UP, "{sig}(X)"]).set("exshow", show).set("exn", n).scene(1);
    let term = s("term", 2);
    assert!(notes(&term).contains("0.5000"), "{}", notes(&term));
    assert_eq!(term.fills.len(), 1);
    // 1 次は、始点から終点への矢印だけ
    assert_eq!(s("term", 1).arrows.len(), 1);
    // 足した所まで: 2 次まで同じ、簡単な道（右へ折れる三角形。頂点は (1, 0)）
    let sum = s("sum", 2);
    let simple = sum.lines.iter().find(|l| l.name.contains("簡単な道")).unwrap();
    let p = points(simple);
    assert_eq!(p.len(), 3);
    near(p[1][0], 1.0, 1e-12);
    near(p[1][1], 0.0, 1e-12);
    // 注の数は、見方・次数で変わらない（3 次の行だけ、3 次を選んだとき）
    assert_eq!(term.notes.len(), sum.notes.len());
    assert_eq!(s("whole", 1).notes.len(), s("rest", 2).notes.len());
}

// ---------------------------------------------------------------------------
// 2. 遅れの積
// ---------------------------------------------------------------------------

const U: &str = "U=[1,2,-1,3]";
const LAGGED: &str = "y_(t)=@sum(i,1,2) h_(i)U_(t-i)+@sum(i,1,2)@sum(j,1,2) H_(ij)U_(t-i)U_(t-j)";

fn lagged(h: &str, t: i64, show: &str, n: usize) -> Scene {
    Sheet::new(&["h=[2,5]", U, h, LAGGED]).set("exopen", true).set("exshow", show).set("exn", n).set("exat", t).scene(3)
}

#[test]
fn the_pairs_that_made_one_output() {
    // t = 4: U₃ = −1、U₂ = 2。2 次 = 1·1 + 3·(−2) + 1·(−2) + 2·4 = 1、1 次 = −2 + 10 = 8
    let s = lagged("H=⟦1,3;1,2⟧", 4, "term", 2);
    let c = s.cells.as_ref().unwrap();
    assert_eq!((c.raster.w, c.raster.h), (2, 2));
    assert_eq!(c.raster.data, vec![1.0, -2.0, -6.0, 8.0]);
    assert_eq!(c.index.as_ref().unwrap().first, [1, 1]);
    assert!(notes(&s).contains("9.0000") && notes(&s).contains("8.0000"), "{}", notes(&s));
    // 始め: t = 2 では U₀ = 0 なので、(1, 1) の組だけ
    let first = lagged("H=⟦1,3;1,2⟧", 2, "term", 2);
    assert_eq!(first.cells.unwrap().raster.data, vec![1.0, 0.0, 0.0, 0.0]);
}

#[test]
fn a_symmetric_table_gives_the_same_output() {
    let values = |h: &str| points(&lagged(h, 4, "whole", 2).points[0]);
    assert_eq!(values("H=⟦1,3;1,2⟧"), values("H=⟦1,2;2,2⟧"));
    assert_ne!(values("H=⟦1,3;1,2⟧"), values("H=⟦1,3;2,2⟧"));
    let all = values("H=⟦1,3;1,2⟧");
    // y₁ = 0、y₂ = 2 + 1、y₃ = 4 + 5 + (4 + 3·2 + 2 + 2)、y₄ = 9、y₅ = 1 + (9 − 9 − 3 + 2)
    assert_eq!(all.iter().map(|p| p[1]).collect::<Vec<_>>(), vec![0.0, 3.0, 23.0, 9.0, 0.0]);
    // 1 次まで足した所と、元との差
    let line = |show: &str| points(lagged("H=⟦1,3;1,2⟧", 4, show, 1).points.last().unwrap()).iter().map(|p| p[1]).collect::<Vec<_>>();
    assert_eq!(line("sum"), vec![0.0, 2.0, 9.0, 8.0, 1.0]);
    assert_eq!(line("rest"), vec![0.0, 1.0, 14.0, 1.0, -1.0]);
}

#[test]
fn the_output_is_a_sequence_from_the_first_time() {
    // 入力の名前が座標と同じ x でも、始めの時刻から値が決まる
    for u in ["U", "x", "u"] {
        let (list, row) = (U.replace('U', u), LAGGED.replace('U', u));
        for (t, want) in [(1, "0"), (2, "3"), (3, "23"), (4, "9")] {
            assert_eq!(exact(&["h=[2,5]", &list, "H=⟦1,3;1,2⟧", &row, &format!("y_{t}")]), want, "{u} {t}");
        }
    }
}

#[test]
fn feedback_rows_are_left_alone() {
    let s = Sheet::new(&["a_(n)=@sum(k,1,2) a_(n-k),a_1=1,a_2=1"]);
    assert!(s.read(0).map(|l| l.over.is_none_or(|o| o.feature != "histories")).unwrap_or(true));
}

// ---------------------------------------------------------------------------
// 3. 順番のある指数と、行列のべき
// ---------------------------------------------------------------------------

#[test]
fn the_series_with_dots_is_the_ordered_exponential() {
    let a = "A(s)=⟦s,-1;1,-s⟧";
    let row = "I+@int(s,0,1)(A(s))+@int(s,0,1)(@int(r,0,s)(A(s)A(r)))+…";
    let (k, want) = (claim(&[a, row]), claim(&[a, "(@pexp(s,0,1)(A(s)))"]));
    assert!(k.starts_with(&want) && k.contains("後の時刻が左"), "{k}");
    fails(&[a, &format!("{row}=e^(@int(s,0,1)(A(s)))")]);
    // 順が逆（後の時刻が右）の級数は、そう読まない
    let wrong = "I+@int(s,0,1)(A(s))+@int(s,0,1)(@int(r,0,s)(A(r)A(s)))+…";
    assert!(Sheet::new(&[a, wrong]).read(1).map(|l| !l.kind.starts_with(&want)).unwrap_or(true));
}

fn ordered(show: &str, n: usize) -> Scene {
    Sheet::new(&["A(s)=⟦0,1;s,0⟧", "(@pexp(s,0,1)(A(s)))"]).set("exopen", true).set("exshow", show).set("exn", n).scene(1)
}

#[test]
fn terms_of_the_ordered_exponential() {
    // D₂ = (1/6, 0; 0, 1/3)、½(∫A)² = (1/4, 0; 0, 1/4)
    let s = ordered("term", 2);
    assert!(notes(&s).contains("0.1667") && notes(&s).contains("0.3333"), "{}", notes(&s));
    assert!(notes(&s).contains("½(∫A)² との差は最大 \u{2007}0.0833"), "{}", notes(&s));
    let tip = |s: &Scene, k: usize| s.arrows[k].to;
    near(tip(&s, 0)[0], 1.0 / 6.0, 1e-9);
    near(tip(&s, 1)[1], 1.0 / 3.0, 1e-9);
    // 足した所まで + 元との差 = 元
    let (whole, sum, rest) = (ordered("whole", 3), ordered("sum", 3), ordered("rest", 3));
    for k in 0..2 {
        for c in 0..2 {
            near(tip(&sum, k)[c] + tip(&rest, k)[c], tip(&whole, k)[c], 1e-9);
        }
    }
    // 次数を上げると 0 に近づく
    assert!(ordered("rest", 12).arrows.iter().all(|a| a.to[0].abs() + a.to[1].abs() < 1e-9));
}

#[test]
fn a_sum_that_leaves_and_an_inverse_that_stays() {
    // K の固有値は ±1/√2。λ = 2 では和は発散、逆行列は (−1, −2; −1, −1)
    let look = |l: &str, show: &str| Sheet::new(&["K=⟦0,1;((1)/(2)),0⟧", &format!("(I-{l}K)^(-1)")]).set("exopen", true).set("exshow", show).set("exn", 6).scene(1);
    let away = look("2", "whole");
    assert!(notes(&away).contains("発散") && notes(&away).contains("無限個の和の値ではありません"), "{}", notes(&away));
    assert!(!notes(&away).contains("収束中"));
    assert!(away.arrows.iter().any(|a| (a.to[0] + 1.0).abs() < 1e-12 && (a.to[1] + 1.0).abs() < 1e-12));
    let close = look("((1)/(2))", "rest");
    assert!(notes(&close).contains("収束して"), "{}", notes(&close));
    assert_eq!(away.notes.len(), close.notes.len());
    // 発散する無限個の和の行は、値が無いと言って、展開のボタンを出す
    let sum = Sheet::new(&["K=⟦0,1;((1)/(2)),0⟧", "@sum(n,0,∞) 2^(n)K^(n)"]).scene(1);
    assert!(sum.problem.as_ref().is_some_and(|p| p.contains("値がありません") && p.contains("発散")) && sum.actions.len() == 1);
    // 逆行列の無い所（λK の固有値が 1）
    let none = Sheet::new(&["(I-⟦1,0;0,((1)/(2))⟧)^(-1)"]);
    assert!(none.read(0).is_err() || !none.kind(0).contains("収束して"));
}

/// 正しい主張と、少しだけ違う間違った主張の対（行の並び, 正しい, 間違い）
const PAIRS: &[(&[&str], &str, &str)] = &[
    // 半径 1 の円を 1 周: 1 次は 0、面積は π
    (&["C(t)=(@cases(cos(t),0<=t<=2pi),@cases(sin(t),0<=t<=2pi))"], "((1)/(2))(S^(12)(C)-S^(21)(C))=pi", "((1)/(2))(S^(12)(C)-S^(21)(C))=2pi"),
    (&["C(t)=(@cases(cos(t),0<=t<=2pi),@cases(sin(t),0<=t<=2pi))"], "S^(1)(C)=0", "S^(12)(C)=0"),
    // 半周なら ½(S¹² − S²¹) = π/2（まっすぐ閉じる線は中心を通る）
    (&["C(t)=(@cases(cos(t),0<=t<=pi),@cases(sin(t),0<=t<=pi))"], "S^(12)(C)-S^(21)(C)=pi", "S^(12)(C)-S^(21)(C)=0"),
    (&["X(t)=(e^(t),sin(t))"], "S^(1)(X)S^(2)(X)=S^(12)(X)+S^(21)(X)", "S^(1)(X)S^(2)(X)=S^(12)(X)-S^(21)(X)"),
    // ∫ (2/3)s³·3s² ds = 1/3
    (&["X(t)=(t,t^(2),t^(3))"], "(@iterint(X,1,X,2,X,3))=((1)/(3))", "(@iterint(X,1,X,2,X,3))=((1)/(4))"),
    (&["X=[(0,0),(sqrt(2),1),(3,pi)]"], "S^(1)(X)S^(2)(X)=S^(12)(X)+S^(21)(X)", "S^(1)(X)S^(2)(X)=S^(12)(X)+2S^(21)(X)"),
    // つなぐ順を替えると、1 次は同じで 2 次が違う。始点の場所は効かない
    (&["X=[(0,0),(2,1),(3,-1)]", "Y=[(5,5),(6,7)]"], "S^(1)(X*Y)=S^(1)(Y*X)", "S^(12)(X*Y)=S^(12)(Y*X)"),
    (&["X=[(0,0),(2,1),(3,-1)]", "Y=[(5,5),(6,7)]"], "S^(12)(X*Y)=S^(12)(X)+S^(1)(X)S^(2)(Y)+S^(12)(Y)", "S^(12)(X*Y)=S^(12)(X)+S^(2)(X)S^(1)(Y)+S^(12)(Y)"),
    (&[RIGHT_UP], "{sig}_12({concat}(X,X))=2{sig}_12(X)+1", "{sig}_12({concat}(X,X))=2{sig}_12(X)"),
    // 逆向きの道は、語を逆に読む（偶数の長さは同じ符号、奇数は逆の符号）
    (&[RIGHT_UP], "{sig}_21({reverse}(X))={sig}_12(X)", "{sig}_12({reverse}(X))={sig}_12(X)"),
    (&[BENT], "{sig}_321({reverse}(Z))=-{sig}_123(Z)", "{sig}_321({reverse}(Z))={sig}_123(Z)"),
    // 遅れの積: 表を対称にしても同じ・過去が無い所は 0
    (&[U, "H=⟦1,3;1,2⟧", "G=⟦1,2;2,2⟧", "y_(t)=@sum(i,1,2)@sum(j,1,2) H_(ij)U_(t-i)U_(t-j)", "p_(t)=@sum(i,1,2)@sum(j,1,2) G_(ij)U_(t-i)U_(t-j)"], "y_4-p_4=0", "y_4-p_3=0"),
    (&[U, "y_(t)=@sum(i,1,2) U_(t-i)"], "2y_1+1=1", "2y_1+1=2"),
    // 級数・順を忘れた指数
    (&["B(s)=⟦0,s;1,0⟧"], "I+@int(s,0,2)(B(s))+@int(s,0,2)(@int(r,0,s)(B(s)B(r)))+…=(@pexp(s,0,2)(B(s)))", "I+@int(s,0,2)(B(s))+@int(s,0,2)(@int(r,0,s)(B(s)B(r)))+…=e^(@int(s,0,2)(B(s)))"),
    // 有限個の和は、収束しない λ = 2 でも、いつでもこの等式になる
    (&["K=⟦0,1;((1)/(2)),0⟧"], "(I-2K)@sum(n,0,4) 2^(n)K^(n)=I-2^(5)K^(5)", "(I-2K)@sum(n,0,4) 2^(n)K^(n)=I"),
];

#[test]
fn right_claims_hold_and_near_misses_fail() {
    for (rows, right, wrong) in PAIRS {
        holds(&[*rows, &[*right]].concat());
        fails(&[*rows, &[*wrong]].concat());
    }
}

// ---------------------------------------------------------------------------
// 4. 遠くから見た電荷
// ---------------------------------------------------------------------------

const PAIR: &str = "z=((1)/(sqrt((x-((1)/(2)))^(2)+y^(2))))+((1)/(sqrt((x+((1)/(2)))^(2)+y^(2))))";
const DIPOLE: &str = "z=((1)/(sqrt((x-((1)/(2)))^(2)+y^(2))))-((1)/(sqrt((x+((1)/(2)))^(2)+y^(2))))";

fn far(row: &str, show: &str, n: usize) -> Scene {
    Sheet::new(&[row]).set("exopen", true).set("exshow", show).set("exn", n).scene(0)
}

#[test]
fn a_button_opens_the_expansion() {
    let s = Sheet::new(&[PAIR]).over(0);
    assert!(s.actions.iter().any(|a| a.what == Act::Set("exopen".into(), "true".into())));
    let open = far(PAIR, "sum", 2);
    assert!(open.actions.iter().any(|a| a.what == Act::Set("exopen".into(), "false".into())));
}

#[test]
fn charges_are_read_from_the_formula() {
    let (same, opposite) = (far(PAIR, "sum", 2), far(DIPOLE, "sum", 2));
    assert!(notes(&same).contains("Q = \u{2007}2.0000") && notes(&same).contains("0 次（単極）"), "{}", notes(&same));
    assert!(notes(&opposite).contains("Q = \u{2007}0.0000、双極 (\u{2007}1.0000") && notes(&opposite).contains("1 次（双極）"), "{}", notes(&opposite));
    // 同じ電荷の、別の書き方
    let by_sum = Sheet::new(&["V(x,y)=@sum(k,0,1) ((1)/(sqrt((x-k+((1)/(2)))^(2)+y^(2))))", "z=V(x,y)"]).set("exopen", true).set("exn", 2).scene(1);
    assert_eq!(by_sum.notes, same.notes);
    let by_power = far("z=((x-0.5)^(2)+y^(2))^(-0.5)+((x+0.5)^(2)+y^(2))^(-0.5)", "sum", 2);
    assert_eq!(by_power.notes, same.notes);
}

#[test]
fn outside_it_approaches_and_inside_it_leaves() {
    let gaps = |n: usize| {
        let s = far(PAIR, "rest", n);
        let g = &s.graphs[0];
        (g.series[0].ys[n], g.series[1].ys[n])
    };
    let (a, b) = (gaps(2), gaps(12));
    assert!(b.0 < 1e-3 * a.0 && b.1 > a.1, "{a:?} {b:?}");
    let s = far(PAIR, "sum", 4);
    assert!(s.labels.iter().any(|l| l.text == "範囲の外") && s.lines.iter().any(|l| l.name == "電荷のある半径"));
    assert!(notes(&s).contains("格子で見た数") && notes(&s).contains("証明できる値"));
}

#[test]
fn the_four_looks_share_the_range_and_add_up() {
    let look = |show: &str| far(PAIR, show, 3);
    let (whole, sum, rest) = (look("whole"), look("sum"), look("rest"));
    for s in [&sum, &rest] {
        assert_eq!(s.cell_style.range, whole.cell_style.range);
        assert_eq!(s.notes.len(), whole.notes.len());
    }
    let data = |s: &Scene| s.cells.as_ref().unwrap().raster.data.clone();
    for ((a, b), c) in data(&whole).iter().zip(data(&sum)).zip(data(&rest)) {
        assert!((a - b - c).abs() <= 1e-3 * (1.0 + a.abs() + b.abs()), "{a} {b} {c}");
    }
}

#[test]
fn other_formulas_get_no_button() {
    for row in ["z=((1)/(sqrt(x^(2)+2y^(2))))", "z=((1)/(x))+((1)/(sqrt(x^(2)+y^(2))))", "z=x^(2)+y^(2)", "z=((1)/(sqrt(x^(2)+y^(2))))+x", "y=((1)/(x-1))+((1)/(x+1))"] {
        let l = Sheet::new(&[row]).read(0).unwrap();
        assert!(l.over.is_none_or(|o| o.feature != "histories"), "{row}");
    }
}

#[test]
fn a_moved_centre_changes_the_dipole() {
    let s = Sheet::new(&[PAIR]).set("exopen", true).set("excx", 0.5).scene(0);
    assert!(notes(&s).contains("双極 (−1.0000"), "{}", notes(&s));
}
