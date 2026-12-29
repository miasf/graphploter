//! 足した番号を開いて見る行（`views/opened.rs`）と、番号の範囲を省いた縮約の読み（`textbook/contracted.rs`）。
//! 分野ごとに、(1) 短い書き方 (2) 定義の式そのまま (3) 名前・大きさ・数を変えた例 が同じ答えになることを、真の行と偽の行の対で確かめる
#[path = "common/view.rs"]
mod view;
use graph_core::scene::Scene;
use view::Sheet;

fn kind(lines: &[&str]) -> String {
    match Sheet::new(lines).read(lines.len() - 1) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

fn judged(truth: bool, lines: &[&str]) {
    let k = kind(lines);
    let want = if truth { "成り立つ（真）" } else { "成り立たない（偽）" };
    assert!(k.starts_with(want), "{lines:?}: {k}");
}

/// 厳密値の答え（LaTeX）
fn exact(lines: &[&str]) -> String {
    let (row, defs) = lines.split_last().unwrap();
    graph_core::exact_eval(row, &defs.join("\n"), "", &[], "", 0.0).latex()
}

fn open(lines: &[&str], set: &[(&str, &str)]) -> Scene {
    set.iter().fold(Sheet::new(lines).set("opensum", true), |s, (k, v)| s.set(k, v)).scene(lines.len() - 1)
}

/// 1 つ目の文（見ている成分の式と、答えを決めた番号）
fn told(lines: &[&str], set: &[(&str, &str)]) -> String {
    open(lines, set).notes[0].clone()
}

const A: &str = "A=⟦1,2;3,4⟧";
const B: &str = "B=⟦5,6;7,8⟧";
const P: &str = "P=(1/3,2/3)";
const Q: &str = "Q=⟦1/2,1/2;1/4,3/4⟧";

// ---------------------------------------------------------------------------
// 読み: 範囲を省いた最大・最小と、番号の残った行
// ---------------------------------------------------------------------------

#[test]
fn extremes_without_a_range() {
    assert_eq!(exact(&[P, Q, "@choicemax(k) P_(k)Q_(k1)"]), r"\frac{1}{6}");
    assert_eq!(exact(&[P, Q, "@max(k∈ℤ∩[1,2]) P_(k)Q_(k1)"]), r"\frac{1}{6}");
    let (c, d) = ("c=(1,4)", "d=⟦5,2;1,3⟧");
    judged(true, &[c, d, "@choicemin(k) (c_(k)+d_(k1))=5"]);
    judged(false, &[c, d, "@choicemin(k) (c_(k)+d_(k1))=6"]);
    // 名前と大きさを変えて
    let (w, e) = ("w=(2,1,7)", "E=⟦1,4;9,2;0,0⟧");
    judged(true, &["g=(2,1,7)", e, "@choicemin(m) (g_(m)+E_(m2))=3"]);
    judged(true, &["g=(2,1,7)", e, "@choicemax(m) g_(m)E_(m1)=9"]);
    judged(false, &["g=(2,1,7)", e, "@choicemax(m) g_(m)E_(m1)=7"]);
    let _ = w;
}

/// 番号 j が残った行は、j の順に並べる
#[test]
fn a_loose_index_lists_the_answers() {
    assert_eq!(exact(&[P, Q, "@sumset(k; ⊤) P_(k)Q_(kj)"]), r"\left(\frac{1}{3},\frac{2}{3}\right)");
    assert_eq!(exact(&[P, Q, "@choicemax(k) P_(k)Q_(kj)"]), r"\left(\frac{1}{6},\frac{1}{2}\right)");
    assert_eq!(exact(&["c=(1,4)", "d=⟦5,2;1,3⟧", "@choicemin(k) (c_(k)+d_(kj))"]), r"\left(5,3\right)");
    // 短い書き方 PQ と同じ
    judged(true, &[P, Q, "PQ=@sumset(k; ⊤) P_(k)Q_(kj)"]);
    // 番号 2 つなら行列
    let c = exact(&[A, B, "@sumset(k; ⊤) A_(ik)B_(kj)"]);
    assert_eq!(c, exact(&[A, B, "AB"]));
    assert!(c.contains("19 & 22"), "{c}");
}

#[test]
fn definitions_with_one_index() {
    let r = "R_(j)=@sumset(k; ⊤) P_(k)Q_(kj)";
    judged(true, &[P, Q, r, "R_1=1/3"]);
    judged(true, &[P, Q, r, "R_2=2/3"]);
    judged(false, &[P, Q, r, "R_2=1/3"]);
    let m = "M_(j)=@choicemax(k) P_(k)Q_(kj)";
    judged(true, &[P, Q, m, "M_1=1/6"]);
    judged(false, &[P, Q, m, "M_2=1/6"]);
    // 範囲を書いても、最大を並べた組は集合でなく数の組
    judged(true, &[P, Q, "M_(j)=@choicemax(k∈⦃1,2⦄) P_(k)Q_(kj)", "1/6=M_1"]);
    // 決めた並びの番号も、範囲を省ける
    judged(true, &[P, Q, "M_(j)=@choicemax(k) P_(k)Q_(kj)", "@choicemax(j) M_(j)=1/2"]);
    // ∞ は最小に関わらない。全部 ∞ なら ∞
    let e = "E=⟦5,∞;1,∞⟧";
    judged(true, &["c=(1,4)", e, "@choicemin(k) (c_(k)+E_(k1))=5"]);
    judged(true, &["c=(1,4)", "E=⟦5,∞;1,3⟧", "@choicemin(k) (c_(k)+E_(k2))=7"]);
    judged(false, &["c=(1,4)", "E=⟦5,∞;1,3⟧", "@choicemin(k) (c_(k)+E_(k2))=1"]);
    judged(false, &["c=(1,4)", e, "@choicemin(k) (c_(k)+E_(k2))=0"]);
    // 縦の並び b = Au
    let b = "b_(i)=@sumset(k; ⊤) A_(ik)u_(k)";
    let u = "u=(1,2)";
    assert!(!kind(&[A, u, b]).starts_with("誤り"), "{}", kind(&[A, u, b]));
    judged(true, &[A, u, b, "b_2=11"]);
    judged(false, &[A, u, b, "b_2=5"]);
    // 座標と同じ字の y_j も
    let y = "y_(j)=@sumset(k; ⊤) P_(k)Q_(kj)";
    assert!(kind(&[P, Q, y]).starts_with("y_j の定義"), "{}", kind(&[P, Q, y]));
    judged(true, &[P, Q, y, "y_2=2/3"]);
    judged(false, &[P, Q, y, "y_2=1/3"]);
}

/// 番号の残った等式は、番号の組の全部で
#[test]
fn claims_for_every_index() {
    judged(true, &[A, B, "@falling(AB,ij)=@sumset(k; ⊤) A_(ik)B_(kj)"]);
    judged(false, &[A, B, "@falling(AB,ij)=@sumset(k; ⊤) A_(ik)B_(jk)"]);
    judged(true, &[A, B, "@forall(i∈⦃1,2⦄) @forall(j∈⦃1,2⦄) @falling(AB,ij)=@sum(k,1,2) A_(ik)B_(kj)"]);
    judged(false, &[A, B, "@forall(i∈⦃1,2⦄) @forall(j∈⦃1,2⦄) @falling(BA,ij)=@sum(k,1,2) A_(ik)B_(kj)"]);
    judged(true, &[A, B, "A_(ij)<=B_(ij)"]);
    judged(false, &[A, B, "A_(ij)<=B_(ij)-5"]);
    judged(true, &[A, "@forall(i∈⦃1,2⦄) @sum(k,1,2) A_(ik)=4i-1"]);
    judged(false, &[A, "@forall(i∈⦃1,2⦄) @sum(k,1,2) A_(ik)=3i"]);
    // 番号の無い側が行列なら、行列どうしで
    judged(true, &[A, B, "AB=@sumset(k; ⊤) A_(ik)B_(kj)"]);
    judged(false, &[A, B, "BA=@sumset(k; ⊤) A_(ik)B_(kj)"]);
    judged(true, &[A, B, "AB=@sumset(k; ⊤) @submat(A,0,k) @submat(B,k,0)"]);
    judged(false, &[A, B, "BA=@sumset(k; ⊤) @submat(A,0,k) @submat(B,k,0)"]);
    judged(true, &[A, "@sumset(k; ⊤) A_(ik)=(3,7)"]);
    judged(false, &[A, "@sumset(k; ⊤) A_(ik)=3"]);
    // 1 つでもあれば
    judged(true, &[A, "@exists(k∈ℤ) A_(kk)=4"]);
    judged(false, &[A, "@exists(k∈ℤ) A_(kk)=2"]);
}

/// 最大と和の順番は替えられない（単位行列で 1 と 2）
#[test]
fn maximum_of_sums_and_sum_of_maxima() {
    let i = "A=⟦1,0;0,1⟧";
    judged(true, &[i, "@choicemax(i) @sumset(j; ⊤) A_(ij)=1"]);
    judged(true, &[i, "@sumset(j; ⊤) @choicemax(i) A_(ij)=2"]);
    judged(false, &[i, "@choicemax(i) @sumset(j; ⊤) A_(ij)=@sumset(j; ⊤) @choicemax(i) A_(ij)"]);
    let ones = "A=⟦1,1;1,1⟧";
    judged(true, &[ones, "@choicemax(i) @sumset(j; ⊤) A_(ij)=@sumset(j; ⊤) @choicemax(i) A_(ij)"]);
    // max min ≤ min max。じゃんけん型の表では等しくない
    let g = "G=⟦1,-1;-1,1⟧";
    judged(true, &[g, "@choicemax(i) @choicemin(j) G_(ij)=-1"]);
    judged(true, &[g, "@choicemin(j) @choicemax(i) G_(ij)=1"]);
    judged(false, &[g, "@choicemax(i) @choicemin(j) G_(ij)=@choicemin(j) @choicemax(i) G_(ij)"]);
    judged(true, &[A, "@choicemax(i) @choicemax(k) A_(ik)=4"]);
}

/// 開いた図でも、中の最大・和は分数のまま（1 + 1 = 2 に「約」を付けない）
#[test]
fn nested_folds_open_exactly() {
    let m = "M=⟦1,a;a,1⟧";
    let open = |row: &str| Sheet::new(&[m, row]).param("a", 0.5).set("opensum", true).scene(1).notes[0].clone();
    assert_eq!(open("@sumset(j; ⊤) @choicemax(i) M_(ij)"), "答え = 1 + 1 = 2");
    assert_eq!(open("@choicemax(i) @sumset(j; ⊤) M_(ij)"), "答え = max(3/2, 3/2) = 3/2。決めた番号は i = 1 と i = 2（同点）");
}

/// 0 と 1 の表の「または・かつ」
#[test]
fn truth_tables() {
    let (r, s) = ("R=⟦1,0;1,1⟧", "S=⟦0,1;1,0⟧");
    // R∧S をつなぐと ⟦0,1;1,1⟧（1→1→2、2→2→1、2→1→2）
    let t = "@bigcup(k; ⊤) (R_(ik)∧S_(kj))";
    judged(true, &[r, s, &format!("{t}=⟦0,1;1,1⟧")]);
    judged(false, &[r, s, &format!("{t}=⟦0,0;1,1⟧")]);
    judged(true, &[r, s, "T_(ij)=@bigcup(k; ⊤) (R_(ik)∧S_(kj))", "T_(12)=1"]);
    judged(true, &[r, s, "T_(ij)=@bigcup(k; ⊤) (R_(ik)∧S_(kj))", "T_(11)=0"]);
    judged(true, &[r, s, "@bigcup(k; 1<=k<=2) (R_(1k)∧S_(k2))=1"]);
    judged(true, &[r, s, "@bigcap(k; ⊤) (R_(1k)∨S_(k2))=0"]);
    judged(true, &[r, s, "(R_(11)∧S_(12))∨(R_(12)∧S_(22))=1"]);
    judged(true, &[r, s, "@exists(k∈ℤ) (R_(1k)∧S_(k2))"]);
    judged(false, &[r, s, "@exists(k∈ℤ) (R_(1k)∧S_(k1))"]);
    // = は ∃ の届く中身の側。∃k (φ_k=0) は「∃k φ_k が偽」とは違うので、そうは読まない
    judged(true, &[r, s, "@exists(k∈ℤ) (R_(1k)∧S_(k2))=1"]);
    let k = kind(&[r, s, "@exists(k∈ℤ) (R_(1k)∧S_(k2))=0"]);
    assert!(!k.starts_with("成り立たない"), "{k}");
    judged(false, &[r, "@forall(k∈ℤ) R_(kk)=0"]);
    judged(false, &[r, "@exists(k∈ℤ) R_(kk)=0"]);
    // 届くかは、本数が 1 以上かと同じ（本数の表とは値が違う）
    let two = "E=⟦1,1;1,1⟧";
    judged(true, &[two, "@bigcup(k; ⊤) (E_(1k)∧E_(k1))=1"]);
    judged(true, &[two, "@sumset(k; ⊤) E_(1k)E_(k1)=2"]);
    // 0・1 でない表は、真偽と読まない
    let k = kind(&[A, B, "@bigcup(k; ⊤) (A_(1k)∧B_(k2))"]);
    assert!(k.starts_with("誤り") && k.contains("0・1 ではない"), "{k}");
}

/// 項が 1 つも無いとき
#[test]
fn nothing_to_fold() {
    judged(true, &["@sumset(k; k∈∅) k=0"]);
    judged(false, &["@sumset(k; k∈∅) k=1"]);
    judged(true, &["@prodset(k; k∈∅) k=1"]);
    judged(false, &["@prodset(k; k∈∅) k=0"]);
    judged(true, &["@forall(k∈∅) k>1"]);
    judged(false, &["@exists(k∈∅) k>1"]);
    let r = "R=⟦1,0;1,1⟧";
    judged(true, &[r, "@bigcup(k; 1<=k<=0) (R_(1k)∧R_(k1))=0"]);
    judged(true, &[r, "@bigcap(k; 1<=k<=0) (R_(1k)∧R_(k1))=1"]);
    // 最大・最小は、0 でも 1 でもなく、値なし
    for row in ["@choicemax(k∈∅) k", "@choicemin(k∈∅) k", "max ∅", "min ∅", "@choicemax(k∈∅) k=0"] {
        let k = kind(&[row]);
        assert!(k.starts_with("誤り") && k.contains("空集合に最"), "{row}: {k}");
    }
}

/// 合わない大きさは、どの表が何個かを言って断る
#[test]
fn sizes_that_do_not_match() {
    let k = kind(&["c=(1,4,2)", Q, "@choicemin(k) (c_(k)+Q_(k1))"]);
    assert!(k.contains("c では 3 個") && k.contains("Q では 2 個"), "{k}");
}

/// 条件の確率が 0 なら、条件つきの確率は値なし（0 と言わない）
#[test]
fn conditioning_on_nothing() {
    let e = "E=(0,0)";
    let k = kind(&[P, e, "P_1E_1/(@sum(k,1,2) P_(k)E_(k))"]);
    assert!(k.contains("値は決まりません"), "{k}");
    judged(true, &[P, "E=(1/2,1/4)", "P_1E_1/(@sum(k,1,2) P_(k)E_(k))=1/2"]);
    judged(false, &[P, "E=(1/2,1/4)", "P_1E_1/(@sum(k,1,2) P_(k)E_(k))=1/3"]);
}

/// 教科書の式を画面が送る文のまま並べた表（T 真・F 偽・E 値なしか、合わない大きさで断る）。前の行は ` ; ` で区切る
#[test]
fn textbook_lines() {
    let table = include_str!("data/opened_truth.txt");
    for line in table.lines() {
        let (want, rows) = line.split_once('|').unwrap();
        // 新しく打った行の印（T_{12}=1 は、2 つ目の定義でなく主張）
        let lines: Vec<&str> = rows.split(" ; ").collect();
        let k = match Sheet::new(&lines).set("line", true).read(lines.len() - 1) {
            Ok(l) => l.kind,
            Err(e) => format!("誤り: {e}"),
        };
        let got = if k.starts_with("成り立つ") { "T" } else if k.starts_with("成り立たない") { "F" } else { "E" };
        assert_eq!(got, want, "{rows}: {k}");
        assert!(want != "E" || k.starts_with("誤り"), "{rows}: {k}");
    }
}

/// 今までの読みを変えない: 関係の合成・範囲を書いた族・大きさの分からない番号
#[test]
fn earlier_readings_stay() {
    assert!(kind(&[A, B, "C_(ij)=@choicemax(k) min(A_(ik),B_(kj))"]).starts_with("関係の合成"));
    assert!(kind(&[P, Q, "R_(j)=@sumset(k; ⊤) P_(k)Q_(kj),1<=j<=2"]).starts_with("R_j の定義（番号の付いた数の族"));
    assert!(kind(&[A, B, "C=AB"]).starts_with("C の定義（行列"));
    assert!(kind(&["@sumset(k; ⊤) a_(k)"]).starts_with("誤り"));
}

// ---------------------------------------------------------------------------
// 開いた図
// ---------------------------------------------------------------------------

/// 短い書き方・定義の式・名前を変えた式が、同じ項に開く
#[test]
fn a_product_opens_the_same_way_however_it_is_written() {
    let want = "C₁₂ = 6 + 16 = 22";
    let c12 = [("opcell", "1")];
    assert_eq!(told(&[A, B, "C=AB"], &c12), want);
    assert_eq!(told(&[A, B, "C_(ij)=@sumset(k; ⊤) A_(ik)B_(kj)"], &c12), want);
    assert_eq!(told(&[A, B, "C_(ij)=@sum(k,1,2) A_(ik)B_(kj)"], &c12), want);
    assert_eq!(told(&[A, B, "C_(ij)=@sumset(k; ⊤) A_(ik)B_(kj),1<=i<=2,1<=j<=2"], &c12), want);
    assert_eq!(told(&[A, B, "C=AB", "C"], &c12), want);
    assert_eq!(told(&[A, B, "@falling(AB,12)"], &[]), "(AB)₁₂ = 6 + 16 = 22");
    assert_eq!(told(&[A, B, "@sumset(k; ⊤) A_(1k)B_(k2)"], &[]), "答え = 6 + 16 = 22");
    // 名前・大きさを変えて
    let (g, h) = ("G=⟦1,0,2;0,3,1⟧", "H=⟦1,1;2,0;0,5⟧");
    assert_eq!(told(&[g, h, "D=GH"], &[("opcell", "1")]), "D₁₂ = 1 + 0 + 10 = 11");
    assert_eq!(told(&[g, h, "D_(pq)=@sumset(m; ⊤) G_(pm)H_(mq)"], &[("opcell", "1")]), "D₁₂ = 1 + 0 + 10 = 11");
    // 累乗・行列とベクトル
    assert_eq!(told(&[A, "A^(2)"], &[("opcell", "2")]), "(AA)₂₁ = 3 + 12 = 15");
    assert_eq!(told(&[A, "u=(1,2)", "b_(i)=@sumset(k; ⊤) A_(ik)u_(k)"], &[("opcell", "1")]), "b₂ = 3 + 8 = 11");
}

/// 番号を 1 つ止めれば列 × 行の 1 枚、全部足せば C
#[test]
fn one_layer_and_the_sum_of_layers() {
    let rows = [A, B, "C=AB"];
    let texts = |set: &[(&str, &str)]| {
        let s = open(&rows, set);
        let c = s.cells.unwrap();
        // 答えの表は、右下の 2 × 2（下の行から並ぶ）
        let w = c.raster.w;
        [w + w - 2, w + w - 1, w - 2, w - 1].map(|k| c.texts[k].parse::<i64>().unwrap())
    };
    let (one, two, all) = (texts(&[("opk", "0")]), texts(&[("opk", "1")]), texts(&[]));
    assert_eq!(one, [5, 6, 15, 18]);
    assert_eq!(two, [14, 16, 28, 32]);
    assert_eq!(all, [19, 22, 43, 50]);
    // 5 つの升目: 左の表・右の表の数
    let s = open(&rows, &[]);
    assert_eq!(s.cells.as_ref().map(|c| (c.raster.w, c.raster.h)), Some((5, 5)));
    assert!(s.notes[1].contains("C₂₁ = 43"), "{:?}", s.notes);
}

/// 同じ表で、足し方と掛け方だけを替える
#[test]
fn five_ways_through_the_middle() {
    let rows = [P, Q, "R_(j)=@sumset(k; ⊤) P_(k)Q_(kj)"];
    let way = |w: &str, j: &str| told(&rows, &[("opway", w), ("opcell", j)]);
    assert_eq!(way("chance", "0"), "R₁ = 1/6 + 1/6 = 1/3");
    assert_eq!(way("chance", "1"), "R₂ = 1/6 + 1/2 = 2/3");
    assert_eq!(way("best", "0"), "R₁ = max(1/6, 1/6) = 1/6。決めた番号は k = 1 と k = 2（同点）");
    assert_eq!(way("best", "1"), "R₂ = max(1/6, 1/2) = 1/2。決めた番号は k = 2");
    assert_eq!(way("count", "0"), "R₁ = 1 + 1 = 2");
    assert_eq!(way("reach", "0"), "R₁ = 真 ∨ 真 = 真。真になる番号は k = 1 と k = 2");
    // 1/3 + 1/2 = 5/6、2/3 + 1/4 = 11/12
    assert_eq!(way("cheap", "0"), "R₁ = min(5/6, 11/12) = 5/6。決めた番号は k = 1");
    // 書いたままの式と同じ答え
    assert_eq!(told(&[P, Q, "M_(j)=@choicemax(k) P_(k)Q_(kj)"], &[]), way("best", "0").replace('R', "M"));
    assert_eq!(told(&[P, Q, "M_(j)=@choicemin(k) (P_(k)+Q_(kj))"], &[]), way("cheap", "0").replace('R', "M"));
    // 始点が 1 つなら、初めから道の図
    let s = open(&rows, &[]);
    assert!(s.cells.is_none() && s.kind.contains("中間の点 2 個"), "{}", s.kind);
    assert!(s.labels.iter().any(|l| l.text == "終点 j"));
    assert!(open(&rows, &[("opview", "table")]).cells.is_some());
}

/// 辺が無いこと: 確率・個数は 0、届くかは偽、費用は +∞
#[test]
fn a_missing_edge() {
    let rows = ["P=(1/2,1/2)", "Q=⟦1,0;0,0⟧", "R_(j)=@sumset(k; ⊤) P_(k)Q_(kj)"];
    let way = |w: &str, j: &str| told(&rows, &[("opway", w), ("opcell", j)]);
    // 終点 1 へは k = 1 だけ、終点 2 へは道が無い
    assert_eq!(way("cheap", "0"), "R₁ = min(3/2, ∞) = 3/2。決めた番号は k = 1");
    assert_eq!(way("cheap", "1"), "R₂ = +∞（通れる道がありません）");
    assert_eq!(way("reach", "1"), "R₂ = 偽（通れる道がありません）");
    assert_eq!(way("chance", "1"), "R₂ = 0（通れる道がありません）");
    assert_eq!(way("count", "1"), "R₂ = 0 + 0 = 0");
    assert_eq!(way("best", "1"), "R₂ = 0（通れる道がありません）");
    // 打ち消し合って 0 になるのは、道が無いのとは違う
    let zero = ["P=(1,1)", "Q=⟦1,1;-1,1⟧", "R_(j)=@sumset(k; ⊤) P_(k)Q_(kj)"];
    assert_eq!(told(&zero, &[]), "R₁ = 1 + (−1) = 0");
    // 費用の表に書いた ∞ は、確率にすると 0
    let cost = ["c=(1,4)", "d=⟦5,∞;1,3⟧", "@choicemin(k) (c_(k)+d_(k2))"];
    assert_eq!(told(&cost, &[]), "答え = min(∞, 7) = 7。決めた番号は k = 2");
    assert_eq!(told(&cost, &[("opway", "reach")]), "答え = 偽 ∨ 真 = 真。真になる番号は k = 2");
    // 費用 0 の辺はある
    let free = ["c=(0,4)", "d=⟦0,1;1,3⟧", "@choicemin(k) (c_(k)+d_(k1))"];
    assert_eq!(told(&free, &[]), "答え = min(0, 5) = 0。決めた番号は k = 1");
    assert_eq!(told(&free, &[("opway", "count")]), "答え = 1 + 1 = 2");
}

/// 途中が 2 段ある道: 1 段ずつやり直す。負の数のある積・最大は、順番を替えられないので断る
#[test]
fn two_steps_in_the_middle() {
    // 1→{1,2}→{1,2}→1: 0.5·0.2·1, 0.5·0.8·0.5, 0.5·0.9·1, 0.5·0.1·0.5
    let rows = ["A=⟦0.5,0.5;0,1⟧", "B=⟦0.2,0.8;0.9,0.1⟧", "D=⟦1,0;0.5,0.5⟧", "ABD"];
    let best = told(&rows, &[("opway", "best")]);
    assert!(best.contains("max(9/20, 1/5) = 9/20") && best.ends_with("k = 1"), "{best}");
    let sum = told(&rows, &[]);
    assert!(sum.contains("11/20 + 9/40 = 31/40"), "{sum}");
    let minus = open(&["A=⟦-1,1;0,1⟧", B, "D=⟦1,-2;1,1⟧", "ABD"], &[("opway", "best")]);
    assert!(minus.notes.iter().any(|n| n.contains("分配しません")), "{:?}", minus.notes);
    assert!(minus.notes[0].contains(" + "), "{:?}", minus.notes);
}

/// Σ・Π・max のどの行でも、番号ごとの項を開く
#[test]
fn any_row_with_a_sum() {
    assert_eq!(told(&["@sum(k,1,5) k^(2)"], &[]), "答え = 1 + 4 + 9 + 16 + 25 = 55");
    assert_eq!(told(&["@prod(k,1,4) k"], &[]), "答え = 1·2·3·4 = 24");
    assert_eq!(told(&["@sumset(k; k∈⦃2,3,7⦄) 1/k"], &[]), "答え = 1/2 + 1/3 + 1/7 = 41/42");
    assert_eq!(told(&["@max(k∈ℤ∩[1,4]) k(5-k)"], &[]), "答え = max(4, 6, 6, 4) = 6。決めた番号は k = 2 と k = 3（同点）");
    assert_eq!(told(&["@sum(k,1,3) (-1)^(k)/k"], &[]), "答え = (−1) + 1/2 + (−1/3) = −5/6");
    // 式の一部の和
    let part = open(&["2@sum(k,1,3) k+1"], &[]);
    assert_eq!(part.notes[0], "答え = 1 + 2 + 3 = 6");
    assert!(part.notes[1].contains("和を使った式の値"), "{:?}", part.notes);
    // 項が 1 つも無い
    assert_eq!(told(&["@sum(k,1,0) k"], &[]), "答え = 0（項が 1 つも無いとき、Σ は 0）");
    assert_eq!(told(&["@prod(k,1,0) k"], &[]), "答え = 1（項が 1 つも無いとき、Π は 1）");
    // 終わりの無い和は、途中までと言う
    let endless = open(&["@sum(k,1,∞) 1/k^(2)"], &[("opn", "3")]);
    assert_eq!(endless.notes[0], "答え: 初めの 3 個で 49/36（途中までの値。終わりの無い和の値ではありません）");
    // 変数の残った関数は、⚙ の値で
    let f = open(&["f(x)=@sum(k,0,3) x^(k)"], &[("opat0", "2")]);
    assert_eq!(f.notes[0], "f = 1 + 2 + 4 + 8 = 15");
    assert!(f.notes[2].starts_with("x = 2 での項"), "{:?}", f.notes);
}

/// スライダーで動かしても、文の数は変わらない
#[test]
fn the_number_of_notes_is_steady() {
    let rows = [P, Q, "R_(j)=@sumset(k; ⊤) P_(k)Q_(kj)"];
    for w in ["reach", "count", "chance", "best", "cheap"] {
        for k in ["", "0", "1"] {
            assert_eq!(open(&rows, &[("opway", w), ("opk", k)]).notes.len(), 3, "{w} {k}");
        }
    }
    for n in 0..6 {
        let s = Sheet::new(&["@sum(k,1,n) k-2"]).param("n", f64::from(n)).set("opensum", true).scene(0);
        assert_eq!(s.notes.len(), 3, "n = {n}: {:?}", s.notes);
    }
}

/// 数だけの表からは、もとの表 2 枚を当てない
#[test]
fn a_table_of_numbers_cannot_be_opened() {
    let look = Sheet::new(&["C=⟦19,22;43,50⟧"]).set("opensum", true).read(0).unwrap();
    assert!(look.kind.contains("番号ごとの項には開けません"), "{}", look.kind);
    // 切ってあれば、今までどおり
    assert!(!Sheet::new(&["C=⟦19,22;43,50⟧"]).kind(0).contains("開けません"));
}

/// 大きい表では、見ている成分の項だけ
#[test]
fn a_big_table_computes_only_what_is_seen() {
    let rows = ["A_(ij)=1/(i+j),1<=i<=512,1<=j<=512", "B_(ij)=i-j,1<=i<=512,1<=j<=512", "C_(ij)=@sumset(k; ⊤) A_(ik)B_(kj),1<=i<=512,1<=j<=512"];
    let s = open(&rows, &[("opcell", &(2 * 512 + 6).to_string())]);
    assert!(s.cells.is_none());
    assert!(s.notes[1].contains("項 512 個だけを計算しました"), "{:?}", s.notes);
    // C_{3,7} = Σ (k − 7)/(3 + k)
    let want: f64 = (1..=512).map(|k| f64::from(k - 7) / f64::from(3 + k)).sum();
    let shown = s.labels.iter().find(|l| l.text.starts_with("C₃₇ = ")).unwrap();
    let got: f64 = shown.text["C₃₇ = ".len()..].parse().unwrap();
    assert!((got - want).abs() < 1e-3 * want.abs(), "{got} {want}");
    assert_eq!(s.fills[0].pieces.len(), 512);
}

/// たたいて選ぶ層の番号が、番号とそろっている
#[test]
fn picks_line_up_with_the_index() {
    let s = open(&[P, Q, "R_(j)=@sumset(k; ⊤) P_(k)Q_(kj)"], &[]);
    for l in s.fills.iter().filter(|l| l.pick == "opk") {
        assert_eq!(l.pieces.len(), 2);
    }
    let s = open(&[A, B, "C=AB"], &[]);
    let cells = s.fills.iter().find(|l| l.pick == "opcell").unwrap();
    assert_eq!(cells.tags, ["C₁₁ = 19", "C₁₂ = 22", "C₂₁ = 43", "C₂₂ = 50"]);
    // 図は、今の表示範囲（−10〜10。余白の 1.6 倍を除く）に収まり、置き場所を覚える
    assert!(s.keep.iter().any(|k| k.0 == "opframe"));
    assert!(s.fills.iter().flat_map(view::points).all(|p| p[0].abs() < 6.3 && p[1].abs() < 6.3));
}
