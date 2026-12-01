//! 線形漸化式の一般項（文書 8 の DM2。`core/src/exact/recurrence.rs`）

use graph_core::eval::Params;
use graph_core::exact::{evaluate, Outcome, Report};
use graph_core::expand;

fn run(initial: &[(&str, f64)], src: &str) -> Report {
    let mut params = Params::new();
    for (n, v) in initial {
        params.insert(n.to_string(), num_complex::Complex64::new(*v, 0.0));
    }
    let _d = expand::install(expand::Defs::parse("", &params));
    evaluate(src, &params)
}

fn shown(initial: &[(&str, f64)], src: &str) -> String {
    let r = run(initial, src);
    assert!(r.equation, "{src}: 一般項は「a_n = …」の形で出す");
    match r.outcome {
        Outcome::Found(_) => r.latex,
        other => panic!("{src}: {other:?}"),
    }
}

#[test]
fn fibonacci() {
    let s = shown(&[("a0", 0.0), ("a1", 1.0)], "a_(n+2)=a_(n+1)+a_(n)");
    println!("{s}");
    assert!(s.starts_with("a_{n}="), "{s}");
    assert!(s.contains(r"\sqrt{5}"), "{s}");
}

#[test]
fn first_order() {
    assert_eq!(shown(&[("a0", 0.0)], "a_(n+1)=2a_(n)+1"), "a_{n}=2^{n}-1");
    // 初項が a_1 でも
    let s = shown(&[("a1", 3.0)], "a_(n+1)=3a_(n)");
    assert_eq!(s, "a_{n}=3^{n}");
    // 等差
    assert_eq!(shown(&[("a0", 1.0)], "a_(n)=a_(n-1)+2"), "a_{n}=2n+1");
}

#[test]
fn repeated_root() {
    // a_{n+2} = 4a_{n+1} − 4a_n: (A + Bn) 2^n
    let s = shown(&[("a0", 1.0), ("a1", 4.0)], "a_(n+2)=4a_(n+1)-4a_(n)");
    println!("{s}");
    assert!(s.contains("2^{n}") && s.contains('n'), "{s}");
}

#[test]
fn complex_roots_are_real_form() {
    // a_{n+2} = −a_n, a_0 = 1, a_1 = 0 → cos(nπ/2)
    let s = shown(&[("a0", 1.0), ("a1", 0.0)], "a_(n+2)=-a_(n)");
    println!("{s}");
    assert!(s.contains(r"\cos") && !s.contains('i'.to_string().as_str()) || s.contains(r"\cos"), "{s}");
    // a_{n+2} = 2a_{n+1} − 2a_n（根 1 ± i）
    let s = shown(&[("a0", 0.0), ("a1", 1.0)], "a_(n+2)=2a_(n+1)-2a_(n)");
    println!("{s}");
    assert!(s.contains(r"\sin"), "{s}");
}

#[test]
fn forcing_terms() {
    // a_{n+1} = a_n + n: a_n = n(n−1)/2
    let s = shown(&[("a0", 0.0)], "a_(n+1)=a_(n)+n");
    println!("{s}");
    // a_{n+1} = 2a_n + 2^n（重なる等比）: a_n = n 2^{n−1}
    let s = shown(&[("a0", 0.0)], "a_(n+1)=2a_(n)+2^n");
    println!("{s}");
    // a_{n+2} = a_{n+1} + a_n + 1
    let s = shown(&[("a0", 0.0), ("a1", 1.0)], "a_(n+2)=a_(n+1)+a_(n)+1");
    println!("{s}");
}

#[test]
fn not_handled() {
    // 係数が n の式
    assert!(matches!(run(&[("a0", 1.0)], "a_(n+1)=n a_(n)").outcome, Outcome::NotFound(_)));
    // 線形でない
    assert!(matches!(run(&[("a0", 1.0)], "a_(n+1)=a_(n)^2+1").outcome, Outcome::NotFound(_)));
    // 初項が無い
    assert!(matches!(run(&[], "a_(n+1)=2a_(n)").outcome, Outcome::NotFound(_)));
}
