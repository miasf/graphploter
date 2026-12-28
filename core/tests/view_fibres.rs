//! 像の 1 点に来る元の点の図（`core/src/views/fibres.rs`。⚙「元の点を見る」）。答えは手計算
#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Act, Layer, Role, Scene};
use view::{points, Sheet};

const X: &str = "X=(⦃-3,-2,-1,0,1,2,3⦄)";

/// 終わりの行を、⚙ を付けて見た、重ねた絵（機能の絵の行なら、その絵）
fn scene(rows: &[&str], settings: &[&str]) -> Scene {
    let s = settings.iter().fold(Sheet::new(rows), |s, l| { let (k, v) = l.split_once('=').unwrap(); s.set(k, v) });
    let k = rows.len() - 1;
    match s.read(k) {
        Ok(l) => match l.plot {
            graph_core::equation::Plot::Scene(s) => *s,
            _ => l.over.unwrap_or_default(),
        },
        Err(e) => panic!("{}: {e}", rows[k]),
    }
}

fn on(rows: &[&str], more: &[&str]) -> Scene {
    let all: Vec<&str> = ["fibre=true"].iter().chain(more).copied().collect();
    scene(rows, &all)
}

fn words(s: &Scene) -> Vec<String> {
    s.labels.iter().filter(|l| l.role == Role::Result).map(|l| l.text.clone()).collect()
}

fn button(s: &Scene) -> Option<String> {
    s.actions.iter().find(|a| matches!(&a.what, Act::Set(k, _) if k == "fibre")).map(|a| a.label.clone())
}

/// 役割と色の番号の層。行の凡例を増やさない（押したときに下の行が動く）ので、名前は無い
fn layer(list: &[Layer], role: Role, tone: u8) -> &Layer {
    list.iter().find(|l| l.role == role && l.tone == tone && l.name.is_empty()).unwrap_or_else(|| panic!("層 {role:?} {tone} が無い: {:?}", list.iter().map(|l| (l.role, l.tone, &l.name)).collect::<Vec<_>>()))
}

#[track_caller]
fn says(s: &Scene, want: &[&str]) {
    let got = words(s);
    assert!(want.iter().all(|w| got.iter().any(|g| g.contains(w))), "{want:?} のはず: {got:?} 注 {:?}", s.notes);
}

/// ボタンは、写像の像の行だけに付く。押す前は絵を足さない
#[test]
fn the_button_is_offered_for_images() {
    for rows in [
        vec![X, "g(x)=x^(2)-1", "g(X)"],
        vec![X, "g(x)=x^(2)-1", "⦃g(x)∣x∈X⦄"],
        vec!["⦃t^(2)∣t∈⦃-1,0,1⦄⦄"],
        vec!["⦃a+b∣a∈⦃1,2,3⦄,b∈⦃1,2⦄⦄"],
        vec!["⦃x^(2)∣x∈[-1,3]⦄"],
        vec!["X∼U(-1,3)", "Y=X^( 2)"],
        vec!["X∼U(-1,3)", "X^(2)"],
        vec!["R=(⦃(1,2),(1,4)⦄)", "S=(⦃(2,5),(4,5)⦄)", "S∘R"],
        vec!["X_0=(⦃1⦄)", "X_(n+1)=(X_(n)+1)∪2X_(n)", "X_3"],
    ] {
        let s = scene(&rows, &[]);
        assert_eq!(button(&s).as_deref(), Some("元の点を見る"), "{rows:?}");
        assert!(s.arrows.is_empty() && s.labels.is_empty(), "{rows:?}");
        assert_eq!(button(&on(&rows, &[])).as_deref(), Some("元の点をしまう"), "{rows:?}");
    }
    for rows in [vec![X, "X"], vec!["⦃x∣x^(2)<4⦄"], vec!["⦃(x,y)∣x^(2)+y^(2)<=1⦄"], vec!["y=x^(2)"], vec!["x^(2)+y^(2)=1"], vec!["g(x)=x^(2)", "g(3)"], vec!["X∼U(-1,3)", " @prob(@cases(1,X>1;0))"], vec!["2∈⦃1,2⦄"]] {
        assert_eq!(button(&scene(&rows, &[])), None, "{rows:?}");
    }
}

/// 像の点 1 つへ来る元が全部光り、個数・確率・重みの和が出る
#[test]
fn chosen_point_lights_every_source() {
    let rows = [X, "g(x)=x^(2)-1", "g(X)"];
    // 像は小さい順に −1, 0, 3, 8
    says(&on(&rows, &["fibat=2"]), &["3 ← −2, 2", "2 個（等確率なら 2/7）"]);
    says(&on(&rows, &["fibat=0"]), &["−1 ← 0", "1 個（等確率なら 1/7）"]);
    let s = on(&rows, &["fibat=2"]);
    assert_eq!(s.arrows.len(), 2);
    assert_eq!(points(layer(&s.points, Role::Main, 1)).len(), 7);
    assert_eq!(points(layer(&s.points, Role::Closed, 0)).len(), 4);
    assert_eq!(layer(&s.points, Role::Closed, 0).pick, "fibat");
    // 重み x の和は 0。でも来る点は 2 つ
    says(&on(&rows, &["fibat=2", "fibw=x"]), &["重み x の和 0（0 でも、来る点はある）", "2 個"]);
    says(&on(&rows, &["fibat=2", "fibw=x^(2)"]), &["の和 8"]);
    says(&on(&rows, &["fibat=3", "fibw=((x)/(6))"]), &["の和 0"]);
    says(&on(&rows, &["fibat=0", "fibw=x"]), &["の和 0"]);
}

/// 名前・式・元の数を替えても
#[test]
fn other_maps() {
    says(&on(&["⦃a+b∣a∈⦃1,2,3⦄,b∈⦃1,2⦄⦄"], &["fibat=1"]), &["3 ← (1, 2), (2, 1)", "2 個（等確率なら 1/3）"]);
    says(&on(&["⦃a+b∣a∈⦃1,2,3⦄,b∈⦃1,2⦄⦄"], &["fibat=1", "fibw=a-b"]), &["の和 0"]);
    says(&on(&["⦃ mod (k^(2),7)∣k∈ℤ,0<=k<7⦄"], &["fibat=2"]), &["2 ← 3, 4"]);
    // 分数・根号: 近い値でなく、同じ値だけを 1 点に
    says(&on(&["⦃s^(2)∣s∈⦃-((1)/(2)),((1)/(2)), sqrt(2),- sqrt(2)⦄⦄"], &["fibat=0"]), &["0.25 ← −0.5, 0.5"]);
    assert_eq!(on(&["⦃s^(2)∣s∈⦃-((1)/(2)),((1)/(2)), sqrt(2),- sqrt(2)⦄⦄"], &["fibat=1"]).arrows.len(), 2);
    // 平面の点への写像
    says(&on(&["⦃(x+y,xy)∣x∈⦃1,2,3⦄,y∈⦃1,2,3⦄⦄"], &["fibat=1"]), &["(3, 2) ← (1, 2), (2, 1)"]);
    // 1 対 1 なら、どこも 1 個
    let s = on(&["⦃t^(3)∣t∈⦃-1,0,2⦄⦄"], &[]);
    assert_eq!(s.arrows.len(), 1);
}

/// 個数・重みの和の関数の行
#[test]
fn count_functions() {
    let s = on(&[X, "g(x)=x^(2)-1", "n(y)= abs( ⦃x∣(x∈X)∧(g(x)=y)⦄ )"], &["fibat=2"]);
    says(&s, &["3 ← −2, 2"]);
    let s = on(&[X, "g(x)=x^(2)-1", "W(y)= @sumset(x; x∈X,g(x)=y) x"], &["fibat=2"]);
    says(&s, &["3 ← −2, 2", "の和 0（0 でも、来る点はある）"]);
}

/// 関係の合成: 選んだ組の、間の点の全部
#[test]
fn compositions_show_every_middle() {
    let rows = ["R=(⦃(1,2),(2,3),(1,4)⦄)", "S=(⦃(2,5),(4,5),(3,6)⦄)", "S∘R"];
    let s = on(&rows, &[]);
    says(&s, &["(1, 5) の間の点: 2, 4", "2 通り"]);
    assert_eq!(s.arrows.len(), 4);
    says(&on(&rows, &["fibat=1"]), &["(2, 6) の間の点: 3", "1 通り"]);
    // 条件で書いた合成も同じ
    let written = ["R=(⦃(1,2),(2,3),(1,4)⦄)", "S=(⦃(2,5),(4,5),(3,6)⦄)", "⦃(x,z)∣@exists(y) (x,y)∈R∧(y,z)∈S⦄"];
    assert_eq!(words(&on(&written, &[])), words(&s));
    // 大小: 1 < y < 4 の y は 2 と 3
    let less = ["A=(⦃1,2,3,4⦄)", "R=⦃(x,y)∣((x,y)∈A×A)∧(x<y)⦄", "R∘R"];
    says(&on(&less, &[]), &["(1, 4) の間の点: 2, 3"]);
    // 同値関係なら、間の点は類の全部
    let same = ["A=(⦃1,2,3,4,5,6⦄)", "R=⦃(x,y)∣((x,y)∈A×A)∧( mod (x-y,3)=0)⦄", "R∘R"];
    says(&on(&same, &["fibat=0"]), &["(1, 1) の間の点: 1, 4", "2 通り"]);
}

/// 集合の漸化式: 同じ点へ合流した道
#[test]
fn stages_show_merging_paths() {
    let rows = ["f(x)=x+1", "g(x)=2x", "X_0=(⦃1⦄)", "X_(n+1)=f(X_(n))∪g(X_(n))", "X_3"];
    // X₁ = {2}（2 通り）、X₂ = {3, 4}、X₃ = {4, 5, 6, 8}。どの点へも、X₁ への 2 通りがそのまま残る
    for k in 0..4 {
        says(&on(&rows, &[&format!("fibat={k}")]), &["へ来る道 2 本", "X_0 から: 1"]);
    }
    // 3 歩の行き来: 0 から 1 へは 3 通り
    let walk = ["X_0=(⦃0⦄)", "X_(n+1)=(X_(n)+1)∪(X_(n)-1)", "X_3"];
    says(&on(&walk, &["fibat=2"]), &["1 へ来る道 3 本"]);
    says(&on(&walk, &["fibat=0"]), &["−3 へ来る道 1 本"]);
}

/// 区間からの写像: 来る点の個数と、密度と、P(Y ≤ y)
#[test]
fn densities_and_counts() {
    // X は [−1, 3] で一様。0 < y < 1 では 2 つ来て 1/(4√y)、1 < y < 9 では 1 つで 1/(8√y)
    for rows in [vec!["X∼U(-1,3)", "Y=X^( 2)"], vec!["X∼U(-1,3)", "Y=X^( 2)", "f_(Y)(x)"], vec!["⦃x^(2)∣x∈[-1,3]⦄"]] {
        let s = on(&rows, &["fiby=0.25"]);
        says(&s, &["y = 0.25 ← −0.5, 0.5（2 個）", "密度 0.5", "確率 0.25", "P(Y = y) = 0"]);
        assert_eq!(s.arrows.len(), 2);
        says(&on(&rows, &["fiby=4"]), &["y = 4 ← 2（1 個）", "密度 0.0625", "確率 0.75"]);
        says(&on(&rows, &["fiby=0"]), &["y = 0 ← 0（1 個）", "密度は限りなく大きい", "確率 0", "P(Y = y) = 0"]);
        // 個数の段は 2 と 1。密度は同じ所で段にならない（個数だけでは決まらない）
        let steps: Vec<f64> = points(layer(&s.lines, Role::Aux, 2)).iter().filter(|p| p[0].is_finite()).map(|p| p[1]).collect();
        assert_eq!(steps, [2.0, 2.0, 1.0, 1.0]);
        let curve = points(layer(&s.lines, Role::Main, 0));
        for p in curve.iter().filter(|p| p[0].is_finite() && p[0] > 1e-6) {
            let want = if p[0] < 1.0 { 0.25 } else { 0.125 } / p[0].sqrt();
            assert!((p[1] - want).abs() < 1e-6 * want, "{p:?} は {want}");
        }
    }
}

/// 描けないときは、ボタンを残して理由を言う
#[test]
fn reasons_are_told() {
    let s = on(&["⦃x^(2)∣x∈[-1,3]⦄"], &["fibw=q"]);
    assert_eq!(button(&s).as_deref(), Some("元の点をしまう"));
    let s = on(&[X, "g(X)", "g(x)=x^(2)-1", "g(X)"], &["fibw=q"]);
    assert!(s.notes.iter().any(|n| n.contains("重み")), "{:?}", s.notes);
}
