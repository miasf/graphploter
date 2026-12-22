//! 分割 Δ（文書 28 の RL0。`core/src/views/partition.rs`）のテスト。答えは手で計算したもの
#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Act, Part, Role, Scene, Write};
use view::{points, Sheet};

/// 行の値（`y = 式` の行にして読む）
fn value(rows: &[&str], text: &str) -> f64 {
    sheet(rows, text).graph(rows.len(), &[0.0])[0]
}

fn sheet(rows: &[&str], text: &str) -> Sheet {
    let y = format!("y={text}");
    let mut all = rows.to_vec();
    all.push(&y);
    Sheet::new(&all)
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-12, "{a} は {b} のはず");
}

/// 刻みの線（`Main` の 1 層目）の、横の位置
fn ticks(s: &Scene) -> Vec<f64> {
    points(&s.lines[0]).chunks(3).skip(1).map(|c| c[0][0]).collect()
}

const DELTA: &str = "{Delta} =[0,0.3,0.5,1]";

#[test]
fn widths_of_the_plan() {
    // 2.8 の答え: |Δ| = 0.5・Δx_2 = 0.2
    for m in ["abs( {Delta} )", "@norm({Delta})", "d( {Delta} )", "{mesh} ( {Delta} )", " @mesh(x) "] {
        close(value(&[DELTA], m), 0.5);
    }
    close(value(&[DELTA], "@lap x_2"), 0.2);
    close(value(&[DELTA], "@lap x_1"), 0.3);
    close(value(&[DELTA], "@lap x_(3)"), 0.5);
}

#[test]
fn numbers_start_at_zero() {
    for (k, v) in [0.0, 0.3, 0.5, 1.0].iter().enumerate() {
        close(value(&[DELTA], &format!("x_{k}")), *v);
        close(value(&[DELTA], &format!("x_({k})")), *v);
    }
    // 決めていない n は区間の数
    close(value(&[DELTA], "x_(n)"), 1.0);
    close(value(&[DELTA], "x_(n-1)"), 0.5);
    close(value(&[DELTA], "@lap x_(n)"), 0.5);
    let e = sheet(&[DELTA], "x_4").error(1);
    assert!(e.contains("x_0 から x_3") && e.contains("x_4 はありません"), "{e}");
    let e = sheet(&[DELTA], "@lap x_0").error(1);
    assert!(e.contains("Δx_1 から Δx_3"), "{e}");
    // 並び L の番号は 1 から（今までどおり）
    let l = "L=[1,2,3]";
    assert_eq!([value(&[l], "L_1"), value(&[l], "L_3")], [1.0, 3.0]);
    assert!(sheet(&[l], "L_0").error(1).contains("1 から"));
    // 分割と並びが同じ図にあっても
    assert_eq!([value(&[DELTA, l], "L_1"), value(&[DELTA, l], "x_1")], [1.0, 0.3]);
}

#[test]
fn sums_over_the_partition() {
    // 右端の和 0.3²·0.3 + 0.5²·0.2 + 1²·0.5 = 0.027 + 0.05 + 0.5 = 0.577、左端の和 0 + 0.09·0.2 + 0.25·0.5 = 0.143
    close(value(&[DELTA], "@sum(k,1,3) x_(k)^(2) @lap x_(k)"), 0.577);
    close(value(&[DELTA], "@sum(k,1,n) x_(k-1)^(2) @lap x_(k)"), 0.143);
    // 幅が先でも、幅だけに掛かる: Σ Δx_k x_k² = 0.577。Σ (Δx_k)² = 0.09 + 0.04 + 0.25 = 0.38
    close(value(&[DELTA], "@sum(k,1,n) @lap x_(k) x_(k)^(2)"), 0.577);
    close(value(&[DELTA], "@sum(k,1,n) @lap x_(k)^(2)"), 0.38);
    // 幅の和は b − a
    close(value(&["{Delta}=[-1,0.5,2,4]"], "@sum(k,1,n) @lap x_(k)"), 5.0);
    // 4 等分の右端の和 (1 + 4 + 9 + 16)/64 = 0.46875、真ん中の和 (1 + 9 + 25 + 49)/256 = 0.328125
    let four = "{Delta}= {partition} ([0,1],4)";
    close(value(&[four], "@sum(k,1,n) x_(k)^(2) @lap x_(k)"), 0.46875);
    close(value(&[four], "@sum(k,1,n) ((x_(k-1)+x_(k))/(2))^(2) @lap x_(k)"), 0.328125);
    // n のスライダーがあれば、そちら（初めの 2 つの区間だけ: 0.3 + 0.2）
    close(sheet(&[DELTA], "@sum(k,1,n) @lap x_(k)").param("n", 2.0).graph(1, &[0.0])[0], 0.5);
    // n で番号を付けた数列の n は、項の番号のまま: S_2 = 0.3 + 0.2
    close(value(&[DELTA, "S_(n)=@sum(k,1,n) @lap x_(k)"], "S_2"), 0.5);
}

#[test]
fn chains() {
    // 0 = x_0 < x_1 < x_2 < 1 は 3 等分（最後の 1 が x_3）
    let c = "0=x_0<x_1<x_2<1";
    close(value(&[c], "x_2"), 2.0 / 3.0);
    close(value(&[c], "abs( {Delta} )"), 1.0 / 3.0);
    // 途中の値を書いたもの: 幅は 1・4・1
    let c = "1=x_0<x_1=2<x_2=6<x_3=7";
    close(value(&[c], "@lap x_2"), 4.0);
    close(value(&[c], "abs( {Delta} )"), 4.0);
    // a = x_0 < … < x_n = b（a・b・n はスライダー）
    let c = "a=x_0<…<x_(n)=b";
    let s = |text: &str| sheet(&[c], text).param("a", 2.0).param("b", 8.0).param("n", 3.0).graph(1, &[0.0])[0];
    assert_eq!([s("x_1"), s("x_3"), s("abs( {Delta} )")], [4.0, 8.0, 2.0]);
    // 番号の決まりが別の行にあれば、それ: x_k = (k/4)²、幅は 1/16・3/16・5/16・7/16
    let rule = ["{Delta} :0=x_0<x_1<…<x_(4)=1", "x_(k)=((k)/(4))^(2)"];
    close(value(&rule, "x_3"), 9.0 / 16.0);
    close(value(&rule, "abs( {Delta} )"), 7.0 / 16.0);
    // 決まりと鎖の端が違えば誤り
    let e = Sheet::new(&["0=x_0<…<x_(4)=2", "x_(k)=k/4"]).error(0);
    assert!(e.contains("鎖では 2") && e.contains("1 です"), "{e}");
    // ほかの文字: 0 = y_0 < y_1 < 1 の y_1 = 1/2（x_1 は分割の点でない）
    close(value(&["0=y_0<y_1<1"], "y_1"), 0.5);
    // 縦の軸に置く
    let s = Sheet::new(&["0=y_0<y_1<1"]).scene(0);
    assert_eq!(points(&s.points[0]), [[0.0, 0.0, 0.0], [0.0, 0.5, 0.0], [0.0, 1.0, 0.0]]);
}

#[test]
fn indexed_points_and_named_partitions() {
    // {k²/9}, k = 0…3: 幅は 1/9・3/9・5/9
    let d = "{Delta} = @nodes(((k^(2))/(9)),k,0,3)";
    close(value(&[d], "abs( {Delta} )"), 5.0 / 9.0);
    let named = ["{Delta} = @nodes(x_(k),k,0,n)", "x_(k)=((k)/(n))"];
    close(sheet(&named, "abs( {Delta} )").param("n", 5.0).graph(2, &[0.0])[0], 0.2);
    // ほかの名前でも分割
    let p = "P= {partition} (0,0.3,1)";
    close(value(&[p], "abs(P)"), 0.7);
    close(value(&[p], "@norm(P)"), 0.7);
    close(value(&[p], "d(P)"), 0.7);
    close(value(&[p], "x_1"), 0.3);
    // 名前の無いまま: 5 等分の幅
    close(value(&[], "{mesh} ( {partition} ([0,2],5))"), 0.4);
    // 番号の付いた分割 Δ_1・Δ_2
    let two = ["{Delta}_1 =[0,1,3]", "{Delta}_2 =[0,4]"];
    assert_eq!([value(&two, "abs( {Delta}_1 )"), value(&two, "abs( {Delta}_2 )")], [2.0, 4.0]);
    // 点の文字は番号で決まる: Δ_1 は x、Δ_2 は y（文書 28 の RL9。前は x_1 が誤り）。ほかの名前が 2 つなら、決まらない
    assert_eq!([value(&two, "x_1"), value(&two, "y_1")], [1.0, 4.0]);
    let labels = |k: usize| Sheet::new(&two).scene(k).labels.iter().map(|l| (l.text.clone(), l.at[1] == 0.0)).collect::<Vec<_>>();
    assert_eq!((labels(0)[1].0.as_str(), labels(1)[1].0.as_str()), ("x₁", "y₁"));
    let e = sheet(&["P= {partition} (0,1)", "Q= {partition} (0,4)"], "x_1").error(2);
    assert!(e.contains("P・Q") && e.contains("決まりません"), "{e}");
    // 番号で変わる分割 Δ_n: |Δ_4| = 1/4
    let family = "{Delta}_(n) = {partition} ([0,1],n)";
    close(value(&[family], "abs( {Delta}_4 )"), 0.25);
    close(sheet(&[family], "abs( {Delta}_(n) )").param("n", 8.0).graph(1, &[0.0])[0], 0.125);
    let s = Sheet::new(&[family]).scene(0);
    let f = s.frames.unwrap();
    assert_eq!(f.times, [1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0]);
    assert!(f.tracks[0].part == Part::Shown && f.texts[2].contains("0.25"), "{:?}", f.texts);
}

#[test]
fn the_value_is_the_list_of_points() {
    // 名前は点の並び L=[0,0.3,0.5,1] と同じに使える
    let read = |row: &str, text: &str| Sheet::new(&[row, text]).read(1).unwrap();
    let (d, l) = (read(DELTA, "( {Delta} ,0)"), read("L=[0,0.3,0.5,1]", "(L,0)"));
    assert_eq!(d.kind, l.kind);
    assert!(d.kind.contains("× 4") && d.used.contains(&"Delta".to_string()), "{} {:?}", d.kind, d.used);
    // Σ の中の点ごとの値: 0.3² + 0.5² + 1² = 1.34
    close(value(&[DELTA], "@sum(k,0,n) x_(k)^(2)"), 1.34);
}

#[test]
fn wrong_orders_are_not_sorted() {
    let e = Sheet::new(&["{Delta} =[0,0.5,0.3,1]"]).error(0);
    assert!(e.contains("x_1 = 0.5 の次が 0.3") && e.contains("増えていません"), "{e}");
    let e = Sheet::new(&["{Delta} =[0,1,1]"]).error(0);
    assert!(e.contains("x_1 と x_2 がどちらも 1"), "{e}");
    // 使う行にも同じ理由
    assert!(sheet(&["{Delta} =[0,0.5,0.3,1]"], "abs( {Delta} )").error(1).contains("増えていません"));
    assert!(Sheet::new(&["{Delta} =[1]"]).error(0).contains("2 つ以上"));
    assert!(Sheet::new(&["{Delta} = {partition} ([1,0],3)"]).error(0).contains("左の端 1"));
    assert!(Sheet::new(&["{Delta} = {partition} ([0,1],2.5)"]).error(0).contains("整数"));
    assert!(Sheet::new(&["{Delta} = {partition} ([0,1])"]).error(0).contains("区間の数"));
    // 決めていない名前は、スライダーを足す案内になる今までの文
    assert!(Sheet::new(&["{Delta} = {partition} ([0,1],m)"]).error(0).starts_with("変数 'm'"));
}

#[test]
fn delta_without_a_row_is_an_error() {
    for t in ["abs( {Delta} )", "R(f, {Delta} , {zeta} )", "d( {Delta} )"] {
        let e = Sheet::new(&["f(x)=x^(2)", t]).error(1);
        assert!(e.contains("Δ を決める行がありません"), "{t}: {e}");
    }
    assert!(Sheet::new(&["{Delta} =3"]).error(0).contains("増える順の点の並び"));
    // ほかの分割があっても、Δ・Δ_2 を決める行が無ければ同じ（スライダーを足す案内にしない）
    let e = Sheet::new(&["{Delta}_1 =[0,1]", "abs( {Delta} )"]).error(1);
    assert!(e.starts_with("Δ を決める行がありません"), "{e}");
    assert!(Sheet::new(&["{Delta}_1 =[0,1]", "abs( {Delta}_2 )"]).error(1).starts_with("Δ_2 を決める行がありません"));
    // 番号で変わる分割を、番号無しで使ったとき
    let e = Sheet::new(&["{Delta}_(n) = {partition} ([0,1],n)", "abs( {Delta} )"]).error(1);
    assert!(e.contains("Δ_4 のように番号を付けて"), "{e}");
}

#[test]
fn no_limit_on_the_number_of_intervals() {
    // 等分の点・幅は番号から直に出る
    let d = "{Delta} = {partition} ([0,1],1000000000)";
    close(value(&[d], "abs( {Delta} )") * 1e9, 1.0);
    close(value(&[d], "x_(250000000)"), 0.25);
    // 絵は、見える細かさまで
    let s = Sheet::new(&["{Delta} = {partition} ([0,1],1000000)"]).scene(0);
    assert!(s.kind.contains("1000000 個の区間"), "{}", s.kind);
    let t = ticks(&s);
    assert!(t.len() < 5000 && t[0] == 0.0 && *t.last().unwrap() == 1.0, "{}", t.len());
}

#[test]
fn the_picture() {
    let s = Sheet::new(&[DELTA]).scene(0);
    assert_eq!(s.kind, "分割（3 個の区間、一番広い幅 0.5）");
    assert_eq!(s.feature, "partition");
    assert_eq!(ticks(&s), [0.0, 0.3, 0.5, 1.0]);
    assert_eq!(s.labels.iter().map(|l| l.text.as_str()).collect::<Vec<_>>(), ["x₀", "x₁", "x₂", "x₃"]);
    let look = Sheet::new(&[DELTA]).read(0).unwrap();
    assert_eq!(look.def.as_deref(), Some("Delta"));
    // 幅の行は、値のまま、一番広い区間 [0.5, 1] を太く重ねる
    let over = Sheet::new(&[DELTA, "abs( {Delta} )"]).over(1);
    assert_eq!(over.lines[0].role, Role::Result);
    assert_eq!(points(&over.lines[0]), [[0.5, 0.0, 0.0], [1.0, 0.0, 0.0]]);
    // 名前だけの行でも同じ絵。区間の数の行 n
    assert_eq!(ticks(&Sheet::new(&[DELTA, "{Delta}"]).scene(1)), [0.0, 0.3, 0.5, 1.0]);
    let n = Sheet::new(&[DELTA, "n"]).read(1).unwrap();
    assert!(n.kind.contains("区間の数"), "{}", n.kind);
}

#[test]
fn points_are_dragged_between_their_neighbours() {
    let s = Sheet::new(&["{Delta} =[0,0.3,a,1]"]).param("a", 0.5).scene(0);
    let w: Vec<_> = s.handles.iter().map(|h| h.write[0].clone()).collect();
    assert_eq!(w, [Write::Number(0), Write::Number(1), Write::Param("a".into()), Write::Number(2)]);
    let range = |k: usize| s.handles[k].within.unwrap();
    // 0.3 は 0 と 0.5 の間だけ（隣には重ならない）
    // 刻みは表示範囲の幅 20 の 10⁻³ から 0.01
    assert_eq!((range(1), range(0), range(3)), ([0.01, 0.49], [f64::NEG_INFINITY, 0.29], [0.51, f64::INFINITY]));
    // 隣に寄せた後でも、範囲は同じ（つかんでいる間に端数が増えない）
    let near = Sheet::new(&["{Delta} =[0,0.49,0.5,1]"]).scene(0);
    assert_eq!(near.handles[1].within, Some([0.01, 0.49]));
    // 鎖と partition の端も
    let s = Sheet::new(&["0=x_0<x_1=0.4<1"]).scene(0);
    assert_eq!(s.handles.iter().map(|h| h.at[0]).collect::<Vec<_>>(), [0.0, 0.4, 1.0]);
    let s = Sheet::new(&["{Delta} = {partition} ([-1,2],3)"]).scene(0);
    assert_eq!(s.handles.iter().map(|h| (h.at[0], h.write[0].clone())).collect::<Vec<_>>(), [(-1.0, Write::Number(0)), (2.0, Write::Number(1))]);
}

#[test]
fn points_are_added_and_removed() {
    let acts = |s: &Scene| s.actions.iter().map(|a| a.what.clone()).collect::<Vec<_>>();
    // 一番広い [0.5, 1] の真ん中 0.75 を 3 番目に。消すのは、つなぐと一番狭い x_1（[0, 0.5]。x_2 なら [0.3, 1]）
    let s = Sheet::new(&[DELTA]).scene(0);
    assert_eq!(acts(&s), [Act::PutItem(3, "0.75".into()), Act::DropItem(1)]);
    // 両端だけなら消せない
    assert_eq!(acts(&Sheet::new(&["{Delta} =[0,1]"]).scene(0)), [Act::PutItem(1, "0.5".into())]);
    // 等分は、数で書いた個数（行の 0 から数えて 2 番目の数）。個数がスライダーなら、ボタンは出さない（スライダーを上書きしない）
    let s = Sheet::new(&["{Delta} = {partition} ([0,1],4)"]).scene(0);
    assert_eq!(acts(&s), [Act::Number(2, 5.0), Act::Number(2, 3.0)]);
    assert_eq!(acts(&Sheet::new(&["{Delta} = {partition} ([0,1],N)"]).param("N", 4.0).scene(0)), []);
    // ⚙ で刻み方を選んだ行は ⚙ の n
    let s = Sheet::new(&[DELTA]).set("split", "even").set("n", 4).scene(0);
    assert_eq!(acts(&s), [Act::Set("n".into(), "5".into()), Act::Set("n".into(), "3".into())]);
}

#[test]
fn settings_choose_how_to_cut() {
    let own = |key: &str, v: &str, n: usize| Sheet::new(&["{Delta} =[0,0.3,0.5,1]"]).set("split", key).set("n", n).set(v.split('=').next().unwrap(), v.split('=').nth(1).unwrap_or("")).scene(0);
    let near = |a: Vec<f64>, b: &[f64]| assert!(a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-12), "{a:?} は {b:?} のはず");
    near(ticks(&own("even", "", 4)), &[0.0, 0.25, 0.5, 0.75, 1.0]);
    // 等比（比 2 の 3 個）: 幅 1:2:4 → 1/7・3/7
    near(ticks(&own("geometric", "ratio=2", 3)), &[0.0, 1.0 / 7.0, 3.0 / 7.0, 1.0]);
    near(ticks(&own("geometric", "ratio=0.5", 2)), &[0.0, 2.0 / 3.0, 1.0]);
    // 片寄せ（強さ 2）: (k/n)²
    near(ticks(&own("lean", "power=2", 4)), &[0.0, 1.0 / 16.0, 0.25, 9.0 / 16.0, 1.0]);
    // 端が正なら、点が等比数列: [1, 8] を 3 個 → 1, 2, 4, 8
    near(ticks(&Sheet::new(&["{Delta} =[1,8]"]).set("split", "geometric").set("n", 3).scene(0)), &[1.0, 2.0, 4.0, 8.0]);
    // 乱数: 同じ種なら同じ、増える順、端はそのまま
    let (a, b) = (ticks(&own("random", "seed=3", 6)), ticks(&own("random", "seed=4", 6)));
    assert_eq!(a, ticks(&own("random", "seed=3", 6)));
    assert!(a != b && a.len() == 7 && a[0] == 0.0 && a[6] == 1.0 && a.windows(2).all(|w| w[0] < w[1]), "{a:?}");
    // 使う行にも、分割の行の ⚙ が届く
    let s = sheet(&[DELTA], "abs( {Delta} )").set("@Delta split", "even").set("@Delta n", 10);
    close(s.graph(1, &[0.0])[0], 0.1);
}

#[test]
fn usual_readings_stay() {
    // 差分 Δ_x f・ラプラシアン・勾配・逆関数・並びの点の番号・x_1 のスライダー
    let f = "f(x)=x^(2)";
    assert_eq!(value(&[f, DELTA], "@fdiff(x) f(x)"), 1.0);
    assert_eq!(Sheet::new(&[f, DELTA, "y=@fdiff(x) f(x)"]).graph(2, &[0.0, 3.0]), [1.0, 7.0]);
    let lap = |rows: &[&str]| Sheet::new(rows).solid().kind(rows.len() - 1);
    assert_eq!(lap(&["z=@lap (x^(2)+y^(2))"]), lap(&[DELTA, "z=@lap (x^(2)+y^(2))"]));
    assert_eq!(lap(&["@grad (x^(2)+y^(2))"]), lap(&[DELTA, "@grad (x^(2)+y^(2))"]));
    let g = "g(x)=2x+1";
    assert_eq!(Sheet::new(&[g, "y=g^(-1)(x)"]).kind(1), Sheet::new(&[g, DELTA, "y=g^(-1)(x)"]).kind(2));
    // スライダー x_1 があれば、分割の点より先
    assert_eq!(sheet(&[DELTA], "x_1").param("x1", 7.0).graph(1, &[0.0])[0], 7.0);
    // 分割の無い図の x_k は、今までの誤りのまま
    assert_eq!(sheet(&[], "x_(2)").read(0).is_err(), true);
    // 所属の真偽
    assert_eq!(Sheet::new(&["x∈[0,1]"]).kind(0), Sheet::new(&["x∈[0,1]", DELTA]).kind(0));
}
