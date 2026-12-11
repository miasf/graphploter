//! 有限和の閉じた形（計画 `docs/plan-exact-areas.md` の DM1）。答えの形の表は `exact_cases/discrete.tsv`（`exact.rs`）。
//! ここでは表に入らないもの（閉じた形が無い・スライダーの端・数列の極限の中の和・今の道を壊していないこと）を確かめる

use graph_core::eval::Params;
use graph_core::exact::{evaluate, finite_sum, Outcome};
use num_complex::Complex64;

fn run(src: &str, params: &Params) -> graph_core::exact::Report {
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", params));
    evaluate(src, params)
}

fn found(src: &str) -> String {
    let r = run(src, &Params::new());
    match r.outcome {
        Outcome::Found(_) => r.latex,
        other => panic!("{src}: 見つからない（{other:?}）"),
    }
}

#[test]
fn completion_examples() {
    // 計画の完了の条件の例
    assert_eq!(found("@sum(k,1,n) k^2"), r"\frac{n\left(n+1\right)\left(2n+1\right)}{6}");
    assert_eq!(found("@sum(k,1,n) k 2^k"), r"\left(n-1\right)2^{n+1}+2");
    assert_eq!(found("@sum(k,0,n) k k!"), r"\left(n+1\right)!-1");
    assert_eq!(found("@sum(k,1,n) 1/(k(k+1))"), r"\frac{n}{n+1}");
    assert_eq!(found("@sum(k,0,n) nCr(n,k)"), "2^{n}");
}

#[test]
fn harmonic_has_no_closed_form() {
    // Σ 1/k は調和数 H_n のまま（閉じた形は見つからない。値も推定しない）
    let r = run("@sum(k,1,n) 1/k", &Params::new());
    match &r.outcome {
        Outcome::NotFound(why) => assert!(why.contains("H_n"), "{why}"),
        other => panic!("{other:?}"),
    }
    // Gosper のアルゴリズムで、超幾何項の不定和が無いと分かるもの
    for src in ["@sum(k,1,n) 1/(k^2+1)", "@sum(k,0,n) nCr(2k,k)", "@sum(k,1,n) k!"] {
        match run(src, &Params::new()).outcome {
            Outcome::NotFound(why) => assert!(why.contains("閉じた形は見つかりません"), "{src}: {why}"),
            other => panic!("{src}: {other:?}"),
        }
    }
    // 超幾何項でない項
    assert!(matches!(run("@sum(k,1,n) sin(k)", &Params::new()).outcome, Outcome::NotFound(_)));
}

#[test]
fn slider_bound_stays_a_letter() {
    // 端がスライダーでも、今の値を使わずに文字のまま答える。項の中のほかのスライダーは今の値
    let mut p = Params::new();
    p.insert("n".into(), Complex64::new(5.0, 0.0));
    p.insert("a".into(), Complex64::new(3.0, 0.0));
    let r = run("@sum(k,1,n) a k", &p);
    assert!(matches!(r.outcome, Outcome::Found(_)), "{:?}", r.outcome);
    assert_eq!(r.latex, r"\frac{3n\left(n+1\right)}{2}");
    assert!(r.approx.is_none());
}

#[test]
fn numeric_bounds_are_unchanged() {
    // 端が数の和は今までの道（項を 1 つずつ足す）
    let r = run("@sum(k,1,100) k^2", &Params::new());
    assert!(matches!(r.outcome, Outcome::Found(_)));
    assert_eq!(r.latex, "338350");
    // 座標の入った和の行は、この道では扱わない（今の道で描く）
    let r = run("@sum(k,0,n) x^k", &Params::new());
    assert!(!matches!(r.outcome, Outcome::Found(_)));
}

#[test]
fn sum_inside_a_sequence_limit() {
    // 数列の極限の中の Σ_{k=1}^{n} も閉じた形にしてから極限を取る（convert.rs の上端が文字の和）
    let r = run("@seqlim(n,∞) @sum(k,1,n) k^2/n^3", &Params::new());
    assert!(matches!(r.outcome, Outcome::Found(_)), "{:?}", r.outcome);
    assert_eq!(r.latex, r"\frac{1}{3}");
}

#[test]
fn closed_form_api() {
    use graph_core::exact::term::Term;
    use graph_core::exact::Budget;
    // Σ_{k=1}^{n} k^3 = (n(n+1)/2)^2 を直接呼んで、値を n = 1..30 で確かめる
    let k = Term::Sym("k".into());
    let n = Term::Sym("n".into());
    let t = graph_core::exact::term::pow(k, Term::int(3));
    let s = finite_sum::closed_form(&t, "k", &Term::one(), &n, &Budget::unlimited()).unwrap().unwrap();
    for v in 1..=30i64 {
        let got = graph_core::exact::diff::subst(&s, "n", &Term::int(v));
        let want = (v * (v + 1) / 2).pow(2);
        assert_eq!(got, Term::int(want), "n = {v}");
    }
    // 閉じた形が無いと示せたら Ok(None)
    let h = graph_core::exact::term::pow(Term::Sym("k".into()), Term::int(-1));
    assert_eq!(finite_sum::closed_form(&h, "k", &Term::one(), &n, &Budget::unlimited()), Ok(None));
}

#[test]
fn shifted_and_symbolic_ranges() {
    // 上端が n の式・下端が 0 で項が 0 で割る（初めの項を足して下端をずらす）
    assert_eq!(found("@sum(k,1,2n) k"), r"n\left(2n+1\right)");
    assert_eq!(found("@sum(k,1,n-1) k"), r"\frac{n\left(n-1\right)}{2}");
    // 係数に端の文字が入った多項式
    assert_eq!(found("@sum(k,1,n) (n-k)"), r"\frac{n\left(n-1\right)}{2}");
    // 等比 × 多項式（公比が 1/2・−1）
    assert_eq!(found("@sum(k,1,n) k/2^k"), r"2-\frac{n+2}{2^{n}}");
    assert_eq!(found("@sum(k,1,n) (-1)^k k"), r"\frac{\left(2n+1\right)\left(-1\right)^{n}-1}{4}");
}
