//! 測度（文書 28 の RL2・RL5・RL7。`core/src/views/measure.rs`）のテスト。RL0 では、届く文が命令まで届くことと、今までの読みが変わらないことを見る
#[path = "common/view.rs"]
mod view;

use graph_core::parser::{parse_set, parse_with, Expr, Formula, SetE};
use view::Sheet;

const DISC: &str = "D=⦃(x,y)∣x^(2)+y^(2)<=1⦄";

fn error(rows: &[&str]) -> String {
    Sheet::new(rows).error(rows.len() - 1)
}

/// 読んだ命令の名前と、引数の数
fn op(text: &str, names: &[&str]) -> (String, usize) {
    let names: Vec<String> = names.iter().map(|n| n.to_string()).collect();
    match parse_with(text, &names).unwrap_or_else(|e| panic!("{text}: {e}")) {
        Expr::Op { op, args } => (op, args.len()),
        Expr::Binder { op, args, .. } => (op, args.len()),
        e => panic!("{text} は命令でない: {e:?}"),
    }
}

#[test]
fn every_notation_reaches_its_command() {
    for (text, want, n) in [
        ("mu ([0,2]∪[3,4])", "measure", 2),
        ("{lambda} (⦃x∣(x∈[0,2 pi ])∧(sin x>((1)/(2)))⦄)", "measure", 2),
        ("m ([0,1))", "measure", 2),
        ("mu ((0,1))", "measure", 2),
        ("mu (⦃0⦄)", "measure", 2),
        ("{count} (⦃1,2,5⦄)", "measure", 2),
        ("mu ( f^(-1)([1,4]) )", "measure", 2),
        ("mu ^(∗)([0,1])", "outermeasure", 2),
        ("{mu}_(*)([0,1])", "innermeasure", 2),
        ("conj(J) ([0,1])", "outercontent", 1),
        ("{under_J} ([0,1])", "innercontent", 1),
        ("{outercontent} (ℚ∩[0,1])", "outercontent", 1),
        ("{length} ([0,1]∪[2,3])", "length", 1),
        ("f_(*) {lambda}", "pushforward", 2),
        ("f_(*)( @restrict({lambda},[0,1]) )", "pushforward", 2),
        ("f_(*) {lambda} ([0,1])", "measure", 2),
        ("@pointmass((0,1))", "pointmass", 1),
        ("@lebint([0,1]; mu)(x^(2))", "lebint", 2),
        ("@lebint(ℕ; {count})(((1)/(n^(2))))", "lebint", 2),
        ("@lebint([0,1]∪[2,3]; {dx}; x)(x^(2))", "lebint", 2),
        ("@lpnorm(f,2)", "lpnorm", 2),
        ("@lpnormon(f,2,[0,1])", "lpnormon", 3),
        ("@esssup(f,[0,1])", "esssup", 2),
    ] {
        assert_eq!(op(text, &["f"]), (want.to_string(), n), "{text}");
    }
    // 動く文字: 書いたもの・中身の x・ただ 1 つの番号
    let var = |t: &str| match parse_with(t, &[]).unwrap() { Expr::Binder { var, .. } => var, e => panic!("{e:?}") };
    assert_eq!([var("@lebint([0,1]; mu; t)(t^(2))"), var("@lebint([0,1]; mu)(a x)"), var("@lebint(ℕ; {count})(1/n)")], ["t", "x", "n"]);
    // 測度と決めた名前（印）なら、括弧の中がいつも集合
    assert_eq!(op("Q(A)", &["Q%measure"]).0, "measure");
}

#[test]
fn unfinished_commands_say_so() {
    for text in ["mu ([0,2]∪[3,4])", "{lambda} ([0,1])", "@lebint([0,1]; mu)(x)", "@lpnorm(x,2)", "@esssup(x)", "{length} ([0,1])", "@pointmass(1)"] {
        assert!(error(&[&format!("y={text}")]).contains("準備中"), "{text}: {}", error(&[&format!("y={text}")]));
    }
    // 集合の記号のある値の行は、条件の行に回らない（= が無くても、+ の中でも）
    for text in ["mu ([0,2]∪[3,4])", "2 {lambda} (ℚ∩[0,1])+1", "mu (⦃x∣sin x>0⦄)", "{count} (⦃1,2,5⦄)", "@lebint([0,1]∪[2,3]; {dx}; x)(x^(2))"] {
        assert!(error(&[text]).contains("準備中"), "{text}: {}", error(&[text]));
    }
    // 区間の和の上の ∫ … dx は、測度の言葉を出さない
    let e = error(&["y=@lebint([0,1]∪[2,3]; {dx}; x)(x^(2))"]);
    assert!(e.contains("準備中") && !e.contains("μ"), "{e}");
    // 名前の集合
    assert!(error(&[DISC, "y=mu (D)"]).contains("準備中"));
    assert!(error(&[DISC, "y=abs(D)"]).contains("準備中"));
}

#[test]
fn sets_in_the_place_of_sets() {
    let set = |t: &str| parse_set(t, &["f".to_string()]).unwrap_or_else(|e| panic!("{t}: {e}"));
    // 逆像は、区間の丸括弧でも
    assert!(matches!(set("f^(-1)([1,4])"), SetE::Preimage(f, s) if f == "f" && matches!(*s, SetE::Interval { .. })));
    assert!(matches!(set("f^(-1)[ [1,4] ]"), SetE::Preimage(..)));
    // 不連続点の集合は、名前で運ぶ
    assert!(matches!(set("{disc} (f)"), SetE::Named(n) if n == "disc of f"));
    assert!(matches!(set("D_(f)"), SetE::Named(n) if n == "disc of f"));
    // 上極限は ⋂_n ⋃_{k≥n}
    let SetE::Builder { cond, .. } = set("@limsup(n,∞) [0,1+((-1)^(n))/(2)]") else { panic!() };
    let Formula::Big { or: false, body, .. } = *cond else { panic!("{cond:?}") };
    assert!(format!("{body:?}").contains("or: true"), "{body:?}");
    let SetE::Builder { cond, .. } = set("@liminf(n,∞) [0,1/n]") else { panic!() };
    assert!(matches!(*cond, Formula::Big { or: true, .. }));
}

#[test]
fn usual_readings_stay() {
    // 平面の集合の上の d\mu は面積（印 {by_mu} は、測度 μ を決めた行が無ければ何も変えない）
    let area = Sheet::new(&["@intset((x,y),x^(2)+y^(2)<=1; {d_A})(1)"]).kind(0);
    assert_eq!(Sheet::new(&["@intset((x,y),x^(2)+y^(2)<=1; {d_A},{by_mu})(1)"]).kind(0), area);
    assert_eq!(Sheet::new(&[DISC, "@intset((x,y),(x,y)∈D; {d_A},{by_mu})(1)"]).kind(1), Sheet::new(&[DISC, "@intset((x,y),(x,y)∈D; {d_A})(1)"]).kind(1));
    // μ・λ・m のスライダーは、今までどおり掛け算: 2·(3 + 1) = 8・2·[1, 3] は 2 と 6
    let at = |t: &str, name: &str| Sheet::new(&[t]).param(name, 2.0).graph(0, &[0.0])[0];
    assert_eq!([at("y=mu (3+1)", "mu"), at("y={lambda} (3+1)", "lambda"), at("y=m(3+1)", "m")], [8.0, 8.0, 8.0]);
    assert_eq!(Sheet::new(&["(mu ([1,3]),0)"]).param("mu", 2.0).kind(0), Sheet::new(&["(a([1,3]),0)"]).param("a", 2.0).kind(0));
    // 同じ名前の関数の定義
    assert_eq!(Sheet::new(&["m(x)=x+1", "y=m(2)"]).graph(1, &[0.0]), [3.0]);
    // クロネッカーの添字・差分・逆関数・所属・波括弧の並びの大きさ |A| = |(3, 4)| = 5
    assert_eq!(Sheet::new(&["g(x)=2x+1", "y=@cdiff(x) g(x)"]).graph(1, &[0.0]), [2.0]);
    assert_eq!(Sheet::new(&["A=⦃3,4⦄", "y=abs(A)"]).read(1).map(|l| l.kind).map_err(|e| e.contains("準備中")), Sheet::new(&["A=(3,4)", "y=abs(A)"]).read(1).map(|l| l.kind).map_err(|_| false));
    // 数の引数の area(…) は、決めていない名前のまま
    assert!(!error(&["y={area} (3)"]).contains("準備中"));
}
