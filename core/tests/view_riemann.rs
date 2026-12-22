//! リーマン和（文書 28 の RL4。`core/src/views/riemann.rs`）のテスト。RL0 では、届く文が命令まで届くことと、今までの読みが変わらないことを見る
#[path = "common/view.rs"]
mod view;

use graph_core::parser::{parse_with, Expr};
use view::Sheet;

const F: &str = "f(x)=x^(2)";
const DELTA: &str = "{Delta} =[0,0.3,0.5,1]";

fn read(text: &str) -> (String, Vec<Expr>) {
    let names: Vec<String> = ["f", "g", "Delta%partition", "x%node"].iter().map(|n| n.to_string()).collect();
    match parse_with(text, &names).unwrap_or_else(|e| panic!("{text}: {e}")) {
        Expr::Op { op, args } => (op, args),
        Expr::Binder { op, var, args, body } => (op, std::iter::once(Expr::Var(var)).chain(args).chain([*body]).collect()),
        e => panic!("{text} は命令でない: {e:?}"),
    }
}

#[test]
fn every_notation_reaches_its_command() {
    for (text, want, n) in [
        ("R(f, {Delta} , {zeta} )", "rsum", 4),
        ("R(f, {Delta} )", "rsum", 3),
        ("R(f, {Delta} , {zeta} ;g)", "rsum", 5),
        ("S(f, {Delta} , {zeta} )", "rsum", 4),
        ("S(f, {Delta} )", "upsum", 3),
        ("U( sin , {Delta}_1 )", "upsum", 3),
        ("U(x^(2), {Delta}_(n) )", "upsum", 3),
        ("conj(S) (f, {Delta} )", "upsum", 3),
        ("L(f, {partition} ([0,1],4))", "downsum", 3),
        ("s(f, {Delta} )", "downsum", 3),
        ("{under_S} (f, {Delta} )", "downsum", 3),
        ("@upint(x,0,1)(x^(2))", "upint", 4),
        ("@lowint(x,0,1)(x,x^(2))", "lowint", 4),
        ("@infpart U(f, {Delta} )", "infpart", 1),
        ("@suppart L(f, {Delta} )", "suppart", 1),
        ("@stieltjes(x,0,1)(x,x^(2))", "stieltjes", 4),
        ("@int(g,0,1)(f)", "stieltjes", 4),
        ("@variation(f,0,1)", "variation", 3),
        ("V_0^(2 pi)( sin )", "variation", 3),
        ("V_(a)^(b)(f)", "variation", 3),
        ("{omega}_(f)([0,1])", "oscillation", 2),
        ("{omega}_(f)(x)", "oscillation", 2),
    ] {
        let (op, args) = read(text);
        assert_eq!((op.as_str(), args.len()), (want, n), "{text}");
    }
    // g だけを書いたときの代表点は空の文、sin は x の式
    assert!(matches!(&read("R(f, {Delta} ;g)").1[3], Expr::Text(t) if t.is_empty()));
    assert!(matches!(&read("U( sin , {Delta} )").1[1], Expr::Call(..)));
}

#[test]
fn unfinished_commands_say_so() {
    for text in ["R(f, {Delta} , {zeta} )", "U(f, {Delta} )", "@upint(x,0,1)(x)", "@stieltjes(x,0,1)(x,x^(2))", "V_0^(1)(f)", "{omega}_(f)([0,1])", "@infpart U(f, {Delta} )"] {
        let e = Sheet::new(&[F, DELTA, &format!("y={text}")]).error(2);
        assert!(e.contains("準備中"), "{text}: {e}");
    }
    // 分割の誤りが先
    assert!(Sheet::new(&[F, "{Delta} =[0,1,0.5]", "y=U(f, {Delta} )"]).error(2).contains("増えていません"));
}

#[test]
fn usual_readings_stay() {
    // 分割の無い図の R(1, 2)・L(3)・V_0^2(1 + 1) は掛け算
    let at = |t: &str, name: &str| Sheet::new(&[DELTA, t]).param(name, 2.0).graph(1, &[0.0])[0];
    assert_eq!(at("y=L(3)", "L"), 6.0);
    assert_eq!(at("y=V_0^(2)(1+1)", "V0"), 8.0);
    assert_eq!(at("y={omega} (3)", "omega"), 6.0);
    // 自分で決めた関数 U・R
    assert_eq!(Sheet::new(&["U(x)=x+1", DELTA, "y=U(2)"]).graph(2, &[0.0]), [3.0]);
    // 同じ名前の関数があっても、dx・ds の積分と、中身に文字がある ∫ g dg は今までどおり: 1/3・1/2
    let v = |rows: &[&str]| Sheet::new(rows).graph(rows.len() - 1, &[0.0])[0];
    assert!((v(&[F, "y=@int(x,0,1)(f(x))"]) - 1.0 / 3.0).abs() < 1e-12);
    assert!((v(&["g(x)=2x", "y=@int(g,0,1)(g)"]) - 0.5).abs() < 1e-12);
    // 共役
    assert_eq!(Sheet::new(&["y=conj(S)(3)"]).param("S", 2.0).graph(0, &[0.0]), [6.0]);
}
